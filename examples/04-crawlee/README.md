# 04 — `Crawlee` Multi-URL Scraper with Ombra (Node.js)

Runs [`Crawlee`](https://crawlee.dev/) (`PlaywrightCrawler`) over local CDP against Ombra stealth Chromium using [`@ombralabs/sdk`](../../sdks/node/README.md).

## Prerequisites

```bash
cd examples/04-crawlee
npm install
```

> No stock Playwright browser download (`playwright install`) is needed — `@ombralabs/sdk` automatically resolves or downloads and verifies Ombra Chromium on first run.

## Usage

```bash
# Crawl one or more URLs and print structured JSON results
node examples/04-crawlee/crawler.mjs https://example.com https://www.iana.org/domains/reserved

# Persistent profile + proxy + visible window
OMBRA_PROFILE=crawler-eu \
OMBRA_PROXY="socks5://user:pass@proxy-host:1080" \
OMBRA_HEADED=1 \
node examples/04-crawlee/crawler.mjs https://example.com
```

## How it works

1. `@ombralabs/sdk`'s `launch()` starts Ombra Chromium with C++ fingerprint controls, optional loopback proxy relay, and `humanize: true`.
2. `lastLaunchInfo(browser).wsUrl` provides the loopback CDP WebSocket endpoint.
3. Crawlee's `PlaywrightCrawler` connects via `remoteBrowser: { endpoint, protocol: "cdp" }` — keeping Crawlee's queue, retries, and request handling while running every page inside Ombra Chromium.
4. `browser.close()` cleanly shuts down Ombra in the `finally` block.
