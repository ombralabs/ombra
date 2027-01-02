# Ombra Stealth Chromium

Official `linux/amd64` container image for [Ombra](https://github.com/ombralabs/ombra) — open-source (`AGPL-3.0-only`) stealth Chromium with C++ source-level fingerprint controls, native humanized input, automatic `Xvfb` headed mode, and the Python Playwright SDK pre-installed.

[GitHub](https://github.com/ombralabs/ombra) · [Website](https://ombrabrowser.dev) · [Configuration Guide](https://github.com/ombralabs/ombra/blob/main/docs/configuration.md) · [Examples](https://github.com/ombralabs/ombra/tree/main/examples) · [Releases](https://github.com/ombralabs/ombra/releases)

## Quick start

```bash
# Pull the latest verified image
docker pull ombralabs/ombra:latest

# Run the built-in stealth & WebRTC self-check (headless)
docker run --rm --ipc=host ombralabs/ombra:latest

# Run in headed mode under automatic Xvfb (OMBRA_XVFB=1)
docker run --rm --ipc=host -e OMBRA_XVFB=1 \
  ombralabs/ombra:latest \
  python /opt/ombra/stealth_check.py --headed --no-sandbox
```

### Run your own script with persistent profiles

```bash
docker run --rm --ipc=host \
  -v "$(pwd)/your_script.py:/app/your_script.py:ro" \
  -v "$(pwd)/profiles:/opt/ombra/profiles" \
  ombralabs/ombra:latest \
  python /app/your_script.py
```

Minimal Python script inside the container:

```python
from ombrabrowser import launch

browser = launch(
    profile="worker-1",
    fingerprint={"seed": 20261116},
    humanize=True,
    args=["--no-sandbox"],
)
page = browser.contexts[0].new_page()
page.goto("https://example.com")
print(page.title())
browser.close()
```

## What's inside

- **Pre-verified Ombra Chromium engine** (`linux/amd64`), cryptographically checked at build time (Ed25519 signature + SHA-256) and cached at `/opt/ombra` (`OMBRA_AUTO_UPDATE=false`).
- **Python 3.12** with `ombrabrowser[geoip]` and Playwright pre-installed.
- **Built-in `Xvfb`** activated via `-e OMBRA_XVFB=1` for `headless=False` runs without external display setup.
- **Baseline Linux emoji & CJK fonts** (`fontconfig`, Noto Emoji, IPA Gothic, WenQuanYi, FreeFont, Unifont) for coherent canvas/font enumeration.
- **Non-root runtime user** `ombra` (UID `10001`).

## Tags

| Tag | Description |
|---|---|
| `latest` | Latest stable Ombra engine build |
| `<engine-version>` | Pinned Ombra engine release |
| `sha-<commit>` | Immutable build from a specific repository commit |

The same image is also mirrored to `ghcr.io/ombralabs/ombra`.

## Environment variables

| Variable | Default | Description |
|---|---|---|
| `OMBRA_XVFB` | `0` | Set to `1` / `true` to launch `Xvfb` automatically for headed runs |
| `OMBRA_XVFB_SCREEN` | `1920x1080x24` | Virtual screen geometry used when `OMBRA_XVFB=1` |
| `OMBRA_DISPLAY_NUM` | `99` | X11 display number used when `OMBRA_XVFB=1` |
| `OMBRA_CACHE_DIR` | `/opt/ombra` | Pre-installed engine and named profile root |
| `OMBRA_AUTO_UPDATE` | `false` | Disabled in the container so the image stays reproducible |

## Container tips

- Pass `--ipc=host` (or `--shm-size=1g`) so Chromium shared memory does not hit Docker's default 64 MB `/dev/shm` limit.
- Pass `args=["--no-sandbox"]` explicitly if your container runtime cannot enable the Chromium sandbox (the SDK never injects it silently).
- Mount persistent profiles to `/opt/ombra/profiles` (not `/opt/ombra`) so the pre-installed engine in `/opt/ombra/engines` remains intact.
- When running under `uvicorn` with `uvloop`, pass `--loop asyncio` to avoid subprocess pipe hangs.

## License

Licensed under [AGPL-3.0-only](https://github.com/ombralabs/ombra/blob/main/LICENSE). Source and Dockerfile: [github.com/ombralabs/ombra](https://github.com/ombralabs/ombra).
