# 02 — `browser-use` AI Agent with Ombra

Runs a [`browser-use`](https://github.com/browser-use/browser-use) AI agent inside Ombra stealth Chromium over local CDP. Ombra manages the browser binary, persistent profile lock, authenticated proxy relay, seed-coherent fingerprint, and native in-browser `humanize=True`, while `browser-use` connects to `ws_url` returned by `last_launch_info()`.

## Prerequisites

```bash
pip install ombrabrowser browser-use langchain-openai
export OPENAI_API_KEY="sk-..."
```

## Usage

```bash
# Basic headless run
python examples/02-browser-use/agent.py \
  --task "Open https://news.ycombinator.com and list the top 3 story titles."

# Persistent profile + residential proxy + visible window + careful humanize
python examples/02-browser-use/agent.py \
  --task "Open https://example.com and summarize the page." \
  --profile agent-eu \
  --proxy "socks5://user:pass@proxy-host:1080" \
  --headed \
  --humanize-preset careful

# Verify Ombra CDP startup without calling an LLM
python examples/02-browser-use/agent.py --dry-run
```

## How it works

1. `launch_async()` (or `launch_persistent_context_async()` when `--profile` is set) starts Ombra Chromium on loopback `127.0.0.1`.
2. `last_launch_info()` returns the local `ws_url` and `cdp_port`.
3. `browser_use.Browser(cdp_url=ws_url)` attaches directly to Ombra — all C++ fingerprint patches and in-browser humanized mouse/typing actions apply automatically to every agent action.
4. The `finally` block cleanly terminates Ombra, stops any proxy relay, and releases the profile lock.
