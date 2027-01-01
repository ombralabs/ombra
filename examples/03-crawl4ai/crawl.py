#!/usr/bin/env python3
"""Crawl pages into clean Markdown using Crawl4AI attached to Ombra Chromium over CDP."""

from __future__ import annotations

import argparse
import asyncio
import json
from pathlib import Path
import sys
from typing import Any

from ombrabrowser import (
    last_launch_info,
    launch_async,
    launch_persistent_context_async,
)


def parse_args() -> argparse.Namespace:
    p = argparse.ArgumentParser(description="Crawl URLs with Crawl4AI + Ombra Chromium.")
    p.add_argument("urls", nargs="*", default=["https://example.com"], help="URL(s) to crawl.")
    p.add_argument("--profile", default=None, help="Persistent Ombra profile name.")
    p.add_argument("--proxy", default=None, help="Proxy URL (http/https/socks5).")
    p.add_argument("--headed", action="store_true", help="Show the browser window.")
    p.add_argument("--no-humanize", action="store_true", help="Disable native humanized input.")
    p.add_argument("--out", default=None, help="Optional file path to write extracted Markdown.")
    p.add_argument("--binary-path", default=None, help="Explicit Ombra engine binary path.")
    p.add_argument(
        "--dry-run",
        action="store_true",
        help="Launch Ombra, print CDP metadata as JSON, and exit without crawling.",
    )
    return p.parse_args()


async def run(args: argparse.Namespace) -> int:
    launch_kwargs: dict[str, Any] = {
        "headless": not args.headed,
        "humanize": not args.no_humanize,
    }
    if args.proxy:
        launch_kwargs["proxy"] = args.proxy
        launch_kwargs["fingerprint"] = {"timezone": "auto", "locale": "auto", "webrtc_ip": "auto"}
    if args.binary_path:
        launch_kwargs["binary_path"] = args.binary_path

    handle = (
        await launch_persistent_context_async(profile=args.profile, **launch_kwargs)
        if args.profile
        else await launch_async(**launch_kwargs)
    )
    try:
        info = last_launch_info(handle)
        if not info or not info.get("ws_url"):
            raise RuntimeError("Ombra did not return a local CDP WebSocket URL.")

        if args.dry_run:
            print(json.dumps({"cdp_port": info["cdp_port"], "ws_url": info["ws_url"], "seed": info["seed"]}, indent=2))
            return 0

        try:
            from crawl4ai import AsyncWebCrawler, BrowserConfig, CacheMode, CrawlerRunConfig
        except ImportError as exc:
            raise SystemExit("Missing dependency. Install with: pip install crawl4ai") from exc

        browser_cfg = BrowserConfig(
            browser_mode="custom",
            use_managed_browser=True,
            cdp_url=info["ws_url"],
            headless=not args.headed,
            verbose=False,
        )
        run_cfg = CrawlerRunConfig(cache_mode=CacheMode.BYPASS)

        sections: list[str] = []
        async with AsyncWebCrawler(config=browser_cfg) as crawler:
            for url in args.urls:
                result = await crawler.arun(url=url, config=run_cfg)
                if not result.success:
                    print(f"[error] {url}: {result.error_message}", file=sys.stderr)
                    continue
                md = str(getattr(result, "markdown", "") or "")
                sections.append(f"<!-- {url} -->\n{md.strip()}")

        output = "\n\n---\n\n".join(sections)
        if args.out:
            Path(args.out).write_text(output + "\n", encoding="utf-8")
            print(f"Saved {len(sections)} page(s) to {args.out}")
        else:
            print(output)
        return 0
    finally:
        await handle.close()


def main() -> int:
    return asyncio.run(run(parse_args()))


if __name__ == "__main__":
    sys.exit(main())
