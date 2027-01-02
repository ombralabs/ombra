# Ombra Examples

Runnable end-to-end examples built with the Ombra SDKs.

| # | Example | SDK | Description |
|---|---|---|---|
| `01` | [YouTube video download](01-youtube-download/README.md) | Python (`ombrabrowser`) | Pure-Ombra YouTube downloader (SABR/UMP capture via CDP Network + `ffmpeg`, no `yt-dlp`). |
| `02` | [`browser-use` AI agent](02-browser-use/README.md) | Python (`ombrabrowser`) | Attach a `browser-use` LLM agent to Ombra stealth Chromium over local CDP with persistent profiles and `humanize=True`. |
| `03` | [`Crawl4AI` Markdown crawler](03-crawl4ai/README.md) | Python (`ombrabrowser`) | Crawl pages into LLM-ready Markdown using `AsyncWebCrawler` connected to Ombra over local CDP. |
| `04` | [`Crawlee` multi-URL scraper](04-crawlee/README.md) | Node.js (`@ombralabs/sdk`) | Run Crawlee's `PlaywrightCrawler` over local CDP against Ombra Chromium. |
| `05` | [Stealth, proxy & WebRTC self-check](05-stealth-check/README.md) | Python (`ombrabrowser`) | Compact reproducible self-check verifying `navigator.webdriver`, `window.chrome`, plugins, WebGL, WebRTC leaks, and exit IP. |
