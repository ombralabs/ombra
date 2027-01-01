# Troubleshooting

Common issues on Linux, in containers, on macOS, and against protected targets. For launch options, Linux font setup, and Docker examples, see [`docs/configuration.md`](configuration.md).

## Site blocks headless mode

Some anti-bot systems check behavioral and rendering differences in headless mode even with C++ patches. Run with `headless=False` on a virtual display using `Xvfb`:

```bash
sudo apt-get install -y xvfb
Xvfb :99 -screen 0 1920x1080x24 &
export DISPLAY=:99
```

Combine a residential SOCKS5/HTTP proxy, a persistent profile (`profile="..."`), matched timezone/locale (`"auto"`), `headless=False`, and `humanize=True`. If blocks continue on Linux, check [Font setup on Linux](configuration.md#font-setup-on-linux).

## Site challenges every visit

Calling `launch()` without `profile` starts from an empty temporary directory and a new `seed` every time, so the site treats every run as a brand-new visitor with no cookies. Switch to `profile="..."` or `launch_persistent_context(...)` so cookies, `localStorage`, and `seed` carry over between runs.

## `ProfileBusyError`

A named profile or `user_data_dir` can only be open in one process at a time. Assign a distinct profile name to each parallel worker (`profile=f"worker-{i}"`). Stale locks left behind by crashed processes are detected and cleaned up automatically.

## Do I need to run `playwright install chromium`?

No. Ombra runs its own engine binary and does not use Playwright's stock Chromium. On Linux, you only need system libraries and `xz-utils`:

```bash
sudo apt-get install -y xz-utils
playwright install-deps chromium
```

## Updating, switching channels, and rolling back the engine

Update the SDK to the latest release:

```bash
python -m pip install -U ombrabrowser
npm install @ombralabs/sdk@latest
```

Test the `beta` channel or pin/roll back to an exact engine build:

```python
# Pin an exact build for a specific launch
browser = launch(version="<engine-version>")
```

```bash
# Test the beta channel (unset OMBRA_VERSION — an exact pin ignores the channel)
unset OMBRA_VERSION
export OMBRA_RELEASE_CHANNEL=beta
ombrabrowser update

# Or pin / roll back to an exact engine build
export OMBRA_VERSION=<engine-version>
ombrabrowser install --version <engine-version>

# Or point to a locally built binary
export OMBRA_BINARY_PATH=/path/to/ombra/chromium
```

## macOS: Gatekeeper blocks a local build

Official Ombra releases for Apple Silicon macOS are signed with an Apple Developer ID certificate and notarized. If you run a local unsigned developer build and macOS quarantines it, clear the quarantine attribute once:

```bash
xattr -cr ~/.ombra/engines/*/*.app
```

## Waiting on a page in synchronous Python

In synchronous Playwright, a single long `time.sleep(15)` after `page.goto()` pauses Playwright's event loop, which can stall verification pages. Wait in short increments with a light context call instead:

```python
import time

for _ in range(15):
    page.context.cookies()  # keeps Playwright processing without touching page DOM
    time.sleep(1)
```

In async Python use `await asyncio.sleep(...)`; in Node.js use `await new Promise(r => setTimeout(r, ms))`. Avoid frequent `page.wait_for_timeout()` and unnecessary `page.evaluate()` calls before checks so you do not generate extra CDP traffic.
