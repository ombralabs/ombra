"""Tests for launch option validation and Ombra engine CLI switch mapping."""

from __future__ import annotations

import asyncio
import logging
from pathlib import Path

import pytest

from ombrabrowser import build_launch_options
from ombrabrowser.errors import InvalidOptionError, OmbraError, redact_secrets
from ombrabrowser.options import build_engine_args, validate_launch_options
from ombrabrowser.proxy import parse_proxy
from conftest import make_fake_engine


@pytest.mark.parametrize("captcha", [True, False, {}, {"solve": False}, None])
def test_rejects_removed_captcha_launch_option(tmp_path: Path, captcha):
    engine = make_fake_engine(tmp_path / "engine")
    with pytest.raises(InvalidOptionError, match="Unknown launch option.*captcha"):
        build_launch_options(binary_path=engine, captcha=captcha)


@pytest.mark.parametrize("captcha", [False, None])
@pytest.mark.parametrize("asynchronous", [False, True])
def test_context_rejects_removed_captcha_before_launch(monkeypatch, captcha, asynchronous):
    from ombrabrowser import launcher

    def unexpected_launch(**kwargs):
        pytest.fail("Context validation must run before launching the engine")

    monkeypatch.setattr(launcher, "launch", unexpected_launch)
    monkeypatch.setattr(launcher, "launch_async", unexpected_launch)
    with pytest.raises(InvalidOptionError, match="captcha"):
        if asynchronous:
            asyncio.run(launcher.launch_context_async(captcha=captcha))
        else:
            launcher.launch_context(captcha=captcha)


def test_rejects_unknown_top_level_options():
    with pytest.raises(InvalidOptionError) as exc_info:
        validate_launch_options(extra_unknown_kwargs={"stealth_mode": True, "bogus": 1})
    assert exc_info.value.kind == "InvalidOption"
    assert "bogus" in str(exc_info.value)


def test_profile_and_user_data_dir_are_mutually_exclusive(tmp_path: Path):
    with pytest.raises(InvalidOptionError) as exc_info:
        validate_launch_options(profile="main", user_data_dir=tmp_path)
    assert exc_info.value.kind == "InvalidOption"


def test_rejects_unknown_nested_keys():
    with pytest.raises(InvalidOptionError):
        validate_launch_options(fingerprint={"seed": 1, "canvas_hack": True})
    with pytest.raises(InvalidOptionError):
        validate_launch_options(humanize={"preset": "default", "speed": 99})


@pytest.mark.parametrize(
    "env",
    [{"": "x"}, {"A=B": "x"}, {"A\x00B": "x"}, {"A": "x\x00y"}],
)
def test_rejects_env_entries_that_cannot_reach_child_process(env):
    with pytest.raises(InvalidOptionError, match="env names must be non-empty"):
        validate_launch_options(env=env)


def test_accepts_valid_env_entries_including_empty_value():
    opts = validate_launch_options(env={"OMBRA_EXAMPLE": "", "A_B": "1"})
    assert opts.env == {"OMBRA_EXAMPLE": "", "A_B": "1"}


def test_validates_fingerprint_ranges_and_enums():
    with pytest.raises(InvalidOptionError):
        validate_launch_options(fingerprint={"seed": -1})
    with pytest.raises(InvalidOptionError):
        validate_launch_options(fingerprint={"seed": True})
    with pytest.raises(InvalidOptionError):
        validate_launch_options(fingerprint={"os": "android"})
    with pytest.raises(InvalidOptionError):
        validate_launch_options(fingerprint={"screen": {"width": 100, "height": 800}})
    with pytest.raises(InvalidOptionError):
        validate_launch_options(fingerprint={"hardware_concurrency": 0})
    with pytest.raises(InvalidOptionError):
        validate_launch_options(fingerprint={"device_memory": 0})
    with pytest.raises(InvalidOptionError):
        validate_launch_options(fingerprint={"noise": "yes"})


def test_validates_humanize_options():
    with pytest.raises(InvalidOptionError):
        validate_launch_options(humanize={"preset": "turbo"})
    opts = validate_launch_options(humanize={"preset": "careful"})
    assert opts.humanize == {"preset": "careful"}


def test_timeout_precedence_and_bounds(monkeypatch: pytest.MonkeyPatch):
    assert validate_launch_options().timeout_ms == 30_000
    monkeypatch.setenv("OMBRA_TIMEOUT_MS", "45000")
    assert validate_launch_options().timeout_ms == 45_000
    assert validate_launch_options(timeout_ms=12_000).timeout_ms == 12_000

    with pytest.raises(InvalidOptionError):
        validate_launch_options(timeout_ms=500)
    with pytest.raises(InvalidOptionError):
        validate_launch_options(timeout_ms=700_000)


def test_build_engine_args_maps_all_contract_options(tmp_path: Path):
    opts = validate_launch_options(
        headless=True,
        profile="Pricing EU",
        fingerprint={
            "seed": 20261116,
            "os": "macos",
            "os_version": "15.2.0",
            "timezone": "Europe/Berlin",
            "locale": "de-DE",
            "screen": {"width": 1440, "height": 900},
            "gpu": {"vendor": "Google Inc. (Apple)", "renderer": "ANGLE Metal M2"},
            "hardware_concurrency": 8,
            "device_memory": 16,
            "noise": False,
        },
        humanize={"preset": "fast"},
        args=["--mute-audio"],
    )
    args = build_engine_args(
        options=opts,
        profile_dir=tmp_path,
        seed=20261116,
        proxy_args=["--proxy-server=socks5://127.0.0.1:43210"],
        engine_version="151.0.7922.108-7",
        resolved_os="macos",
        resolved_timezone="Europe/Berlin",
        resolved_locale="de-DE",
    )

    assert f"--user-data-dir={tmp_path}" in args
    assert "--remote-debugging-port=0" in args
    assert "--headless=new" in args
    assert "--profile-label=Pricing EU" in args
    assert "--proxy-server=socks5://127.0.0.1:43210" in args
    assert "--fingerprint=20261116" in args
    assert "--fingerprint-brand=chrome" in args
    assert "--window-position=0,0" in args
    assert "--window-size=1440,805" in args
    assert "--fingerprint-platform=macos" in args
    assert "--fingerprint-platform-version=15.2.0" in args
    assert "--fingerprint-timezone=Europe/Berlin" in args
    assert "--fingerprint-locale=de-DE" in args
    assert "--fingerprint-screen-width=1440" in args
    assert "--fingerprint-screen-height=900" in args
    assert "--fingerprint-gpu-vendor=Google Inc. (Apple)" in args
    assert "--fingerprint-gpu-renderer=ANGLE Metal M2" in args
    assert "--fingerprint-hardware-concurrency=8" in args
    assert "--fingerprint-device-memory=16" in args
    assert "--disable-fingerprint-noise" in args
    assert "--fingerprint-tls-profile=chrome-151" in args
    assert "--fingerprint-humanize=on" in args
    assert "--fingerprint-humanize-seed=20261116" in args
    assert "--fingerprint-humanize-preset=fast" in args
    assert not any(arg.startswith("--fingerprint-captcha") for arg in args)
    assert args[-1] == "--mute-audio"


def test_auto_sentinel_flags_are_never_forwarded_literally(tmp_path: Path):
    opts = validate_launch_options(
        fingerprint={
            "seed": 12345,
            "screen": "auto",
            "gpu": "auto",
            "hardware_concurrency": "auto",
            "device_memory": "auto",
            "timezone": "auto",
            "locale": "auto",
        }
    )
    args = build_engine_args(
        options=opts,
        profile_dir=tmp_path,
        seed=12345,
        proxy_args=[],
        resolved_timezone="auto",
        resolved_locale="auto",
    )
    joined = " ".join(args)
    assert "=auto" not in joined


def test_humanize_false_disables_humanize(tmp_path: Path):
    opts = validate_launch_options(humanize=False)
    args = build_engine_args(options=opts, profile_dir=tmp_path, seed=42, proxy_args=[])
    assert "--fingerprint-humanize=off" in args


def test_rejects_non_loopback_remote_debugging_address():
    with pytest.raises(InvalidOptionError):
        validate_launch_options(args=["--remote-debugging-address=0.0.0.0"])


def test_warns_when_user_explicitly_passes_no_sandbox(caplog: pytest.LogCaptureFixture):
    with caplog.at_level(logging.WARNING, logger="ombrabrowser"):
        opts = validate_launch_options(args=["--no-sandbox"])
    assert "--no-sandbox" in opts.args
    assert any("--no-sandbox" in rec.message for rec in caplog.records)


def test_error_redacts_secrets_and_urls():
    err = OmbraError(
        "failed via socks5://alice:secret123@proxy.example:1080 with key OMBRA_LICENSE_KEY=lic_super_secret",
        details={"stderr_tail": "Authorization: Bearer tok_99999"},
        secrets=("lic_super_secret", "tok_99999"),
    )
    assert "alice" not in err.message
    assert "secret123" not in err.message
    assert "lic_super_secret" not in err.message
    assert "tok_99999" not in err.details["stderr_tail"]
    assert redact_secrets("http://bob:pw@h:80") == "http://***:***@h:80"


def test_proxy_validation():
    p = parse_proxy({"type": "socks5", "host": "10.0.0.1", "port": 1080, "username": "u", "password": "p"})
    assert p is not None and p.has_credentials and p.server_url == "socks5://10.0.0.1:1080"


def test_webrtc_ip_validation_and_cli_mapping(tmp_path: Path):
    for bad in ("", "   ", "not-an-ip", "example.com", 12345):
        with pytest.raises(InvalidOptionError):
            validate_launch_options(fingerprint={"webrtc_ip": bad})

    for ip in ("203.0.113.7", "2001:db8::1"):
        opts = validate_launch_options(fingerprint={"webrtc_ip": f" {ip} "})
        args = build_engine_args(
            options=opts,
            profile_dir=tmp_path,
            seed=1,
            proxy_args=[],
            resolved_webrtc_ip=opts.fingerprint["webrtc_ip"],
        )
        assert f"--webrtc-ip={ip}" in args

    # Explicit --webrtc-ip in args wins over fingerprint.webrtc_ip.
    override_opts = validate_launch_options(
        fingerprint={"webrtc_ip": "203.0.113.7"},
        args=["--webrtc-ip=198.51.100.9"],
    )
    override_args = build_engine_args(
        options=override_opts,
        profile_dir=tmp_path,
        seed=1,
        proxy_args=[],
        resolved_webrtc_ip=override_opts.fingerprint["webrtc_ip"],
    )
    assert "--webrtc-ip=203.0.113.7" not in override_args
    assert "--webrtc-ip=198.51.100.9" in override_args

    # 'auto' sentinel is never emitted literally.
    auto_opts = validate_launch_options(fingerprint={"webrtc_ip": "auto"})
    auto_args = build_engine_args(
        options=auto_opts,
        profile_dir=tmp_path,
        seed=1,
        proxy_args=[],
        resolved_webrtc_ip="auto",
    )
    assert not any(a.startswith("--webrtc-ip") for a in auto_args)


def test_linux_screen_subtracts_taskbar_height(tmp_path: Path):
    opts = validate_launch_options(
        fingerprint={"os": "linux", "screen": {"width": 1920, "height": 1080}}
    )
    args = build_engine_args(
        options=opts,
        profile_dir=tmp_path,
        seed=1,
        proxy_args=[],
        resolved_os="linux",
    )
    assert "--window-size=1920,1032" in args
