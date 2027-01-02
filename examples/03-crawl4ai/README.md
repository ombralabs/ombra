# 03 — `Crawl4AI` Markdown Crawling with Ombra

Connects [`Crawl4AI`](https://github.com/unclecode/crawl4ai) (`AsyncWebCrawler`) to a live Ombra stealth Chromium instance over local CDP (`browser_mode="custom"` + `cdp_url`).

## Prerequisites

```bash
pip install ombrabrowser crawl4ai
```

## Usage

```bash
# Crawl one or more pages to stdout as LLM-ready Markdown
python examples/03-crawl4ai/crawl.py https://example.com

# Persistent profile + proxy + headed window + save output
python examples/03-crawl4ai/crawl.py \
  https://example.com \
  --profile crawl-eu \
  --proxy "socks5://user:pass@proxy-host:1080" \
  --headed \
  --out result.md

# Verify Ombra CDP startup without invoking Crawl4AI
python examples/03-crawl4ai/crawl.py --dry-run
```

## How it works

1. Ombra starts Chromium locally with C++ fingerprint patches, loopback proxy auth relay (when `--proxy` has credentials), and native `humanize=True`.
2. `BrowserConfig(browser_mode="custom", use_managed_browser=True, cdp_url=info["ws_url"])` attaches `AsyncWebCrawler` to the running Ombra engine.
3. On exit, `handle.close()` terminates Ombra and releases any profile lock cleanly.
