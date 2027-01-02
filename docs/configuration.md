# Configuration, Humanized Input, Profiles, and Integrations

Reference guide for configuring Ombra launches across Python (`ombrabrowser`), Node.js (`@ombralabs/sdk`), and C# / .NET (`Ombra`). For language-specific APIs and CLI commands, see [`sdks/python/README.md`](../sdks/python/README.md), [`sdks/node/README.md`](../sdks/node/README.md), and [`sdks/dotnet/README.md`](../sdks/dotnet/README.md).

- [Humanized input](#humanized-input)
- [Fingerprint and profile management](#fingerprint-and-profile-management)
- [Launch options, environment variables, and errors](#launch-options-environment-variables-and-errors)
- [Platforms, integrations, and Docker](#platforms-integrations-and-docker)

## Humanized input

In Ombra, input simulation (`humanize`) is compiled **natively into the Chromium browser process** rather than implemented as a JS wrapper around the automation client:

- Standard Playwright and Puppeteer actions (`page.click()`, `page.fill()`, `page.type()`, `page.mouse.*`, `page.keyboard.*`, `locator.*`, `ElementHandle.*`) flow through a single per-tab input queue inside Chromium.
- Behavioral parameters are derived deterministically from the profile `seed` (`--fingerprint-humanize-seed`).
- The SDK never wraps `Page` or `Browser` in proxy classes — native client types and behavior stay intact.

```python
from ombrabrowser import launch

browser = launch(humanize=True)
page = browser.new_page()
page.goto("https://example.com")
page.locator("#email").fill("user@example.com")
page.locator("button[type=submit]").click()
```

### What changes with `humanize=True`

| Action | Without `humanize` | With `humanize=True` |
|---|---|---|
| Mouse movement | Instant teleport | Smooth trajectories with acceleration, pauses, and slight overshoot |
| Clicks and drags | Instant press | Aim point within the target, pre-click pause, and hold duration |
| Text input | Instant value set | Per-character typing with cadence, layout awareness, occasional typos and self-correction; very long text pastes via an isolated clipboard without touching the system clipboard |
| Scrolling | Single jump | Wheel/trackpad event series following measured deceleration profiles |
| Idle intervals | Static cursor | In the `careful` preset, subtle idle cursor drift between actions |

### Presets and runtime CDP control

Available presets: `default` (normal pace), `careful` (slower, deliberate, with idle micro-movements), and `fast` (faster pace). Pass `humanize=False` (`humanize: false`) to disable input simulation explicitly.

```python
browser = launch(humanize={"preset": "careful"})
```

```ts
const browser = await launch({ humanize: { preset: "careful" } });
```

Toggle the mode or switch presets at runtime without restarting the browser through the `Ombra` CDP domain:

```python
from ombrabrowser import ombra_cdp

with ombra_cdp(browser) as cdp:
    cdp.set_humanize(enabled=True, preset="careful")
    print(cdp.get_humanize_state())
```

```ts
import { ombraCdp } from "@ombralabs/sdk";

const cdp = await ombraCdp(browser);
await cdp.setHumanize({ enabled: true, preset: "careful" });
console.log(await cdp.getHumanizeState());
```

## Fingerprint and profile management

The engine derives a coherent browser configuration from a single `seed`. When `seed` is omitted:

| Scenario | Behavior |
|---|---|
| **`launch()` without a profile** | Generates a random `seed` for the session and uses a temporary directory removed on `close()`. |
| **`profile="name"` or `user_data_dir="./dir"`** | Saves the `seed` to `.ombra/profile.json` and reuses it on every launch alongside cookies and storage. |
| **`fingerprint={"seed": N, ...}`** | Deterministic fingerprint from the explicit `seed`; additional fields override individual settings while keeping the rest coherent. |

Canvas/audio noise is keyed per `eTLD+1` (stable on the same site, unlinkable across different sites). Pixel noise for 2D canvas and WebGL `readPixels` is disabled by default to avoid triggering "Canvas Tampering / Masking" detectors, and can be opted into via `--fingerprint-pixel-noise`.

> **Tip:** when revisiting the same site, use a persistent profile (`profile="name"` or `launch_persistent_context()`) rather than passing a fixed `seed` to an ephemeral `launch()` so cookies, cache, and `localStorage` stay consistent with the fingerprint.

### `fingerprint` object fields

Field names below follow Python (`snake_case`); Node.js accepts both `camelCase` (`osVersion`, `hardwareConcurrency`, `deviceMemory`, `webrtcIp`) and `snake_case`:

| Field | Type | Description |
|---|---|---|
| `seed` | `int` (`>= 0`) | Generator seed determining the overall fingerprint configuration |
| `os` | `"macos"` \| `"windows"` \| `"linux"` | Target OS (`navigator.platform`, UA, GPU and font pools) |
| `os_version` | `string` | OS version hint for Client Hints |
| `timezone` | IANA zone or `"auto"` | Timezone (e.g. `"Europe/Berlin"`). `"auto"` resolves from the proxy exit via GeoIP |
| `locale` | BCP-47 or `"auto"` | Locale (`Accept-Language`, `navigator.languages`, ICU `Intl`). `"auto"` resolves from the proxy exit |
| `screen` | `{"width", "height"}` or `"auto"` | Screen and work-area dimensions accounting for the target OS taskbar / menu bar |
| `gpu` | `{"vendor", "renderer"}` or `"auto"` | Explicit WebGL `UNMASKED_VENDOR` / `UNMASKED_RENDERER` strings |
| `hardware_concurrency` | `int` or `"auto"` | Reported `navigator.hardwareConcurrency` |
| `device_memory` | `int` or `"auto"` | Reported `navigator.deviceMemory` (in GB) |
| `noise` | `bool` | Enable/disable fingerprint noise (`False` passes `--disable-fingerprint-noise`) |
| `webrtc_ip` | IPv4/IPv6 string or `"auto"` | Public IP substituted into WebRTC STUN `srflx` candidates alongside synthetic `.local` mDNS host candidates (`"auto"` resolves the proxy exit IP) |

> Keep `seed` as the primary source of fingerprint parameters: overriding individual values without keeping them aligned (such as pairing an OS with an incompatible GPU) can introduce contradictions for detectors.

### Additional engine flags (`args`)

| Flag | Purpose |
|---|---|
| `--fingerprint-brand=chrome\|edge\|opera\|vivaldi` | Browser brand in `Sec-CH-UA` (SDK defaults to `chrome`) |
| `--fingerprint-tls-profile=chrome-<major>` | TLS ClientHello profile matching the Chrome major version (auto-set by the SDK) |
| `--webrtc-ip=<ip>` | Substitute IP address in WebRTC ICE candidates without sending real STUN traffic |
| `--fingerprint-location=<lat,lon>` | Coordinates reported by `navigator.geolocation` |
| `--fingerprint-storage-quota=<MB>` | Storage quota reported by `navigator.storage.estimate()` |
| `--fingerprint-max-touch-points=<N>` | Touch point count (`navigator.maxTouchPoints` and pointer media queries) |
| `--fingerprint-device-pixel-ratio=<ratio>` | Display pixel density (`window.devicePixelRatio`) |
| `--fingerprint-color-depth=<bits>` | Screen color depth |
| `--disable-gpu-fingerprint` | Pass through the host's real GPU (WebGL/WebGPU strings, limits, and extensions) |
| `--disable-gpu-string-spoof` | Pass through real GPU strings while keeping other profile settings |
| `--disable-fingerprint-noise` | Disable canvas/WebGL/audio noise while keeping identity parameters active |
| `--fingerprint-pixel-noise` | Enable opt-in idempotent pixel noise for 2D canvas and `readPixels` |
| `--profile-label=<text>` | Profile label shown in the browser address bar (UI only; auto-set from `profile`) |

### Font setup on Linux

Minimal Linux servers and containers often lack emoji and CJK fonts, causing hidden canvas text and emoji rendering to produce unusual hashes.

**1. Baseline layer (emoji and CJK):**

```bash
sudo apt-get update && sudo apt-get install -y \
    fonts-noto-color-emoji fonts-freefont-ttf fonts-unifont \
    fonts-ipafont-gothic fonts-wqy-zenhei fonts-tlwg-loma-otf
```

**2. Windows fonts for Windows profiles (`os="windows"`):**
Copy fonts from `C:\Windows\Fonts\` (`Segoe UI`, `Calibri`, `Consolas`, `Courier New`, `Arial`, `Times New Roman`, `MS UI Gothic`):

```bash
mkdir -p ~/.local/share/fonts/windows
cp -r /path/to/windows/Fonts/. ~/.local/share/fonts/windows/
fc-cache -f
```

**3. macOS fonts for macOS profiles (`os="macos"`):**
Copy fonts from `/System/Library/Fonts/`, `/System/Library/Fonts/Supplemental/`, and `/Library/Fonts/` into `~/.local/share/fonts/mac/` and run `fc-cache -f`.

In a `Dockerfile`, place fonts in `/usr/local/share/fonts/` and run `fc-cache -f`.

## Launch options, environment variables, and errors

### `launch()` options

Option names follow the Python API and [SDK contract](sdk-contract.md); Node.js uses `camelCase` (`timeoutMs`, `userDataDir`, `binaryPath`, `licenseKey`) and also accepts `snake_case` aliases. Unknown options raise `InvalidOptionError`.

| Option | Default | Description |
|---|---|---|
| `headless` | `true` | Run without a window (`--headless=new`) |
| `mobile_viewport` | `null` | `{width, height}` (1–10000 CSS px) for Chromium mobile layout on desktop |
| `proxy` | none | Proxy URL (`http`, `https`, `socks5`) or object; authenticated proxies use a loopback relay |
| `fingerprint` | none | Settings for `seed`, OS, timezone, locale, screen, GPU, memory, and noise |
| `profile` | none | Named persistent profile under `~/.ombra/profiles/<slug>` (mutually exclusive with `user_data_dir`) |
| `user_data_dir` | temp | Explicit profile directory path (mutually exclusive with `profile`) |
| `args` | `[]` | Extra Chromium arguments (passed through unchanged) |
| `binary_path` | resolved | Explicit path to an engine executable |
| `version` | env / auto | Engine version pin, overrides `OMBRA_VERSION` |
| `timeout_ms` | `30000` | Deadline for engine startup and CDP connection (1000–600000 ms) |
| `humanize` | engine default | `False`, `True`, or `{"preset": "default" \| "careful" \| "fast"}` |
| `license_key` | env / file | Key for legacy licensed builds (not needed on current builds; never logged) |
| `env` | `{}` | Extra environment variables for the engine process |
| `download` | `True` | Allow automatic download of a missing engine binary |

### Environment variables

Precedence order: **explicit launch option → environment variable → profile metadata → default**.

| Variable | Default | Description |
|---|---|---|
| `OMBRA_BINARY_PATH` | unset | Explicit path to an engine binary |
| `OMBRA_CACHE_DIR` | `~/.ombra` | Directory for cached engines and named profiles |
| `OMBRA_DOWNLOAD_URL` | `https://api.github.com/repos/ombralabs/ombra/releases` | Engine download source (`none`/`off` disables downloads) |
| `OMBRA_VERSION` | latest compatible | Pinned engine version |
| `OMBRA_RELEASE_CHANNEL` | `stable` | Engine release channel: `stable` (GitHub releases) or `beta` (GitHub prereleases) |
| `OMBRA_AUTO_UPDATE` | `true` | Check for newer engine builds on launch |
| `OMBRA_SKIP_CHECKSUM` | `false` | Local development only: disables SHA-256 verification (logs a warning) |
| `OMBRA_LICENSE_KEY` | unset | Key for legacy licensed builds (never logged) |
| `OMBRA_TIMEOUT_MS` | `30000` | Default launch timeout (ms) |
| `OMBRA_LOG_LEVEL` | `warn` | Log verbosity: `error`, `warn`, `info`, `debug` |

### Typed errors

On any failure, the SDK terminates the engine process, releases the profile lock, and raises an `OmbraError` subclass with a stable `kind` and secret-redacted `details`:

`InvalidOptionError` · `BinaryNotFoundError` · `DownloadFailedError` · `ChecksumMismatchError` · `UnsupportedPlatformError` · `UnsupportedEngineError` · `ProxyError` · `ProfileBusyError` · `LaunchTimeoutError` · `CDPConnectError` · `EngineExitedError` · `EngineCrashedError` · `LicenseError`

Full error taxonomy and retry rules are in [`docs/sdk-contract.md`](sdk-contract.md).

## Platforms, integrations, and Docker

### Supported platforms and runtimes

| Component | Support | Notes |
|---|---|---|
| **macOS ARM64 (Apple Silicon)** | ✅ | Signed/notarized Ombra releases via GitHub Releases |
| **Linux x64** | ✅ | Engine builds via GitHub Releases; Node.js and .NET SDKs require `xz-utils` (`xz`) |
| **Windows x64** | ✅ | Engine builds via GitHub Releases and Ombra Desktop installer |
| **Python** | `3.10+` | Playwright `>=1.60,<2.0` installed automatically with `ombrabrowser` |
| **Node.js** | `20+` | Playwright `>=1.60,<2.0` or Puppeteer `>=22` (Puppeteer 25+ requires Node.js `>=22.12`) |
| **C# / .NET** | `.NET 8+` | `Microsoft.Playwright >=1.60,<2.0` via NuGet on GitHub Packages |

### Framework and AI agent integrations

For MCP-compatible AI agents (Claude Code, Claude Desktop, Cursor, Windsurf, VS Code, Codex), use the official standalone MCP server [`ombralabs/ombra-mcp`](https://github.com/ombralabs/ombra-mcp) ([`@ombralabs/mcp`](https://www.npmjs.com/package/@ombralabs/mcp)): `claude mcp add ombra -- npx -y @ombralabs/mcp`.

Ombra also works with any automation tool or AI agent framework that accepts a custom Chromium binary or connects over CDP (`browser-use`, `Crawl4AI`, `Crawlee`, `Scrapling`, `Stagehand`, `LangChain`, and others). Ready-to-run scripts live in [`examples/`](../examples/README.md) (`02-browser-use`, `03-crawl4ai`, `04-crawlee`, `05-stealth-check`):

```python
# Option 1: resolve the verified binary path and runnable engine args
from ombrabrowser import build_launch_options

cmd = build_launch_options(
    user_data_dir="./agent-1",
    fingerprint={"seed": 20261116},
    humanize=True,
)
binary_path = cmd["binary_path"]
engine_args = cmd["args"]

# Option 2: launch via Ombra SDK and hand the local CDP endpoint to your framework
from ombrabrowser import launch_async, last_launch_info

browser = await launch_async(profile="agent-1", humanize=True)
info = last_launch_info(browser)
ws_url = info["ws_url"]             # ws://127.0.0.1:<port>/devtools/browser/...
cdp_http = f"http://127.0.0.1:{info['cdp_port']}"
```

### Running in Docker and on Linux servers

An official prebuilt `linux/amd64` container image is published to **Docker Hub** ([`ombralabs/ombra`](https://hub.docker.com/r/ombralabs/ombra), also mirrored to `ghcr.io/ombralabs/ombra`, built from the root [`Dockerfile`](../Dockerfile)) with Python 3.12, `ombrabrowser[geoip]`, `xvfb`, baseline Linux emoji/CJK fonts, Chromium system dependencies, and a pre-verified Ombra engine (`OMBRA_CACHE_DIR=/opt/ombra`, `OMBRA_AUTO_UPDATE=false`):

```bash
# Run the built-in stealth & WebRTC self-check (headless)
docker run --rm --ipc=host ombralabs/ombra

# Run in headed mode under automatic Xvfb (OMBRA_XVFB=1)
docker run --rm --ipc=host -e OMBRA_XVFB=1 \
  ombralabs/ombra \
  python /opt/ombra/stealth_check.py --headed --no-sandbox

# Mount your own script and persist named profiles across runs
docker run --rm --ipc=host \
  -v "$(pwd)/your_script.py:/app/your_script.py:ro" \
  -v "$(pwd)/profiles:/opt/ombra/profiles" \
  ombralabs/ombra \
  python /app/your_script.py
```

Build the image locally (optionally pinning a specific engine release):

```bash
docker build -t ombra:local .
docker build --build-arg OMBRA_VERSION=<engine-version> -t ombra:pinned .
```

> **Containers and web servers:**
> - Pass `--ipc=host` (or `--shm-size=1g`) so Chromium shared memory does not exhaust Docker's default 64 MB `/dev/shm`.
> - If your container cannot initialize the Chromium sandbox, pass `--no-sandbox` explicitly via `args=["--no-sandbox"]` (the SDK never adds it automatically).
> - Set `-e OMBRA_XVFB=1` (optional `-e OMBRA_XVFB_SCREEN=1920x1080x24`) to run `headless=False` under `Xvfb` automatically.
> - Mount persistent profiles to `/opt/ombra/profiles` (not `/opt/ombra`) so the pre-installed engine under `/opt/ombra/engines` remains visible.
> - When running under `uvicorn` with `uvloop`, pass `--loop asyncio` to avoid subprocess pipe hangs.
