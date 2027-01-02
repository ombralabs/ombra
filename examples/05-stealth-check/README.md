# 05 — Stealth, Proxy & Fingerprint Self-Check

A compact, reproducible diagnostic script (~100 lines) to verify your Ombra profile, proxy exit IP, WebRTC leak posture, and core browser fingerprint signals before running production jobs.

## Prerequisites

```bash
pip install ombrabrowser
# Optional: for timezone="auto" and locale="auto" with --proxy
pip install "ombrabrowser[geoip]"
```

## Usage

```bash
# Local runtime & fingerprint check (works completely offline)
python examples/05-stealth-check/stealth_check.py

# Test a persistent profile + residential proxy + live exit IP & TLS check
python examples/05-stealth-check/stealth_check.py \
  --profile pricing-eu \
  --proxy "socks5://user:pass@proxy-host:1080" \
  --check-ip \
  --headed

# Machine-readable JSON output for CI or monitoring scripts
python examples/05-stealth-check/stealth_check.py --json
```

## What it checks

| Check | What it verifies |
|---|---|
| `navigator.webdriver` | Must be `false` (no automation flag) |
| `window.chrome` | Present in both headed and headless modes |
| `navigator.plugins` | Non-empty plugin list on desktop |
| `userAgent` & `platform` | No `HeadlessChrome` marker; coherent OS/UA |
| `timezone` & `languages` | Consistent `Intl` timezone and BCP-47 locales |
| `WebGL` | Non-software vendor/renderer strings |
| `WebRTC ICE` | No unmasked RFC1918/host IP candidates leaked via RTCPeerConnection |
| `Exit IP` (`--check-ip`) | Confirms traffic routes through your proxy exit IP |

For the full 6-layer benchmark (`L0`–`L5`) and external detector suite (CreepJS, BrowserScan, Pixelscan, IPhey, rebrowser), see [`checks/README.md`](../../checks/README.md).
