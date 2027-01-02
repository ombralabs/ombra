#!/usr/bin/env python3
"""Run a browser-use AI agent on top of Ombra stealth Chromium over local CDP."""

from __future__ import annotations

import argparse
import asyncio
import json
import sys
from typing import Any

from ombrabrowser import (
    last_launch_info,
    launch_async,
    launch_persistent_context_async,
)


def parse_args() -> argparse.Namespace:
    p = argparse.ArgumentParser(description="Run a browser-use agent on Ombra Chromium.")
    p.add_argument(
        "--task",
        default="Open https://example.com and return the page heading and main paragraph.",
        help="Natural-language task for the browser-use agent.",
    )
    p.add_argument("--model", default="gpt-4o-mini", help="OpenAI chat model name.")
    p.add_argument("--profile", default=None, help="Persistent Ombra profile name.")
    p.add_argument("--proxy", default=None, help="Proxy URL (http/https/socks5).")
    p.add_argument("--headed", action="store_true", help="Show the browser window.")
    p.add_argument(
        "--humanize-preset",
        choices=("default", "careful", "fast", "off"),
        default="default",
        help="Native in-browser humanize preset.",
    )
    p.add_argument("--binary-path", default=None, help="Explicit Ombra engine binary path.")
    p.add_argument(
        "--dry-run",
        action="store_true",
        help="Launch Ombra, print CDP connection metadata as JSON, and exit without running the LLM.",
    )
    return p.parse_args()


async def run(args: argparse.Namespace) -> int:
    launch_kwargs: dict[str, Any] = {
        "headless": not args.headed,
        "humanize": False if args.humanize_preset == "off" else {"preset": args.humanize_preset},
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
            from browser_use import Agent, Browser
            from langchain_openai import ChatOpenAI
        except ImportError as exc:
            raise SystemExit(
                "Missing dependencies. Install with: pip install browser-use langchain-openai"
            ) from exc

        bu_browser = Browser(cdp_url=info["ws_url"])
        agent = Agent(
            task=args.task,
            llm=ChatOpenAI(model=args.model),
            browser=bu_browser,
        )
        result = await agent.run()
        print(result)
        return 0
    finally:
        await handle.close()


def main() -> int:
    return asyncio.run(run(parse_args()))


if __name__ == "__main__":
    sys.exit(main())
