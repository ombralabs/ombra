#!/usr/bin/env python3
"""Quick reproducible self-check for Ombra fingerprint, WebRTC, and proxy setup."""

from __future__ import annotations

import argparse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import sys
import threading
from typing import Any

from ombrabrowser import last_launch_info, launch, launch_persistent_context

PROBE_JS = r"""async () => {
  const glCanvas = document.createElement("canvas");
  const gl = glCanvas.getContext("webgl");
  const dbg = gl && gl.getExtension("WEBGL_debug_renderer_info");
  const webglVendor = dbg ? gl.getParameter(dbg.UNMASKED_VENDOR_WEBGL) : null;
  const webglRenderer = dbg ? gl.getParameter(dbg.UNMASKED_RENDERER_WEBGL) : null;

  const iceCandidates = await new Promise((resolve) => {
    const found = [];
    let pc;
    try {
      pc = new RTCPeerConnection({ iceServers: [] });
      pc.createDataChannel("probe");
      pc.onicecandidate = (e) => {
        if (e.candidate && e.candidate.candidate) found.push(e.candidate.candidate);
      };
      pc.createOffer().then((o) => pc.setLocalDescription(o)).catch(() => {});
    } catch (_) {}
    setTimeout(() => {
      try { pc && pc.close(); } catch (_) {}
      resolve(found);
    }, 600);
  });

  const privateIpRe = /\b(?:10\.\d+\.\d+\.\d+|192\.168\.\d+\.\d+|172\.(?:1[6-9]|2\d|3[01])\.\d+\.\d+)\b/;
  const leakedPrivateIps = iceCandidates.filter((c) => privateIpRe.test(c));

  return {
    webdriver: navigator.webdriver,
    has_chrome: typeof window.chrome === "object" && window.chrome !== null,
    plugins_count: navigator.plugins.length,
    user_agent: navigator.userAgent,
    headless_ua: /HeadlessChrome/i.test(navigator.userAgent),
    platform: navigator.platform,
    languages: Array.from(navigator.languages || []),
    timezone: Intl.DateTimeFormat().resolvedOptions().timeZone,
    screen: `${screen.width}x${screen.height} (dpr=${window.devicePixelRatio})`,
    webgl_vendor: webglVendor,
    webgl_renderer: webglRenderer,
    webrtc_private_ip_leaks: leakedPrivateIps,
  };
}"""


def parse_args() -> argparse.Namespace:
    p = argparse.ArgumentParser(description="Verify Ombra fingerprint, WebRTC, and proxy setup.")
    p.add_argument("--profile", default=None, help="Persistent Ombra profile name.")
    p.add_argument("--proxy", default=None, help="Proxy URL (http/https/socks5).")
    p.add_argument("--os", dest="persona_os", choices=("macos", "windows", "linux"), default=None)
    p.add_argument("--seed", type=int, default=None, help="Explicit fingerprint seed.")
    p.add_argument("--headed", action="store_true", help="Run in headed mode.")
    p.add_argument("--check-ip", action="store_true", help="Query https://api.ipify.org from the page.")
    p.add_argument("--binary-path", default=None, help="Explicit Ombra engine binary path.")
    p.add_argument("--no-sandbox", action="store_true", help="Pass --no-sandbox (containers only).")
    p.add_argument("--json", dest="as_json", action="store_true", help="Print JSON report.")
    return p.parse_args()


def main() -> int:
    args = parse_args()
    fp: dict[str, Any] = {}
    if args.seed is not None:
        fp["seed"] = args.seed
    if args.persona_os:
        fp["os"] = args.persona_os
    if args.proxy:
        fp.setdefault("timezone", "auto")
        fp.setdefault("locale", "auto")
        fp.setdefault("webrtc_ip", "auto")

    kwargs: dict[str, Any] = {"headless": not args.headed, "humanize": True}
    if fp:
        kwargs["fingerprint"] = fp
    if args.proxy:
        kwargs["proxy"] = args.proxy
    if args.binary_path:
        kwargs["binary_path"] = args.binary_path
    if args.no_sandbox:
        kwargs["args"] = ["--no-sandbox"]

    class _ProbeHandler(BaseHTTPRequestHandler):
        def do_GET(self) -> None:  # noqa: N802
            body = b"<!doctype html><html><body>Ombra self-check</body></html>"
            self.send_response(200)
            self.send_header("Content-Type", "text/html; charset=utf-8")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, format: str, *log_args: Any) -> None:
            return

    server = ThreadingHTTPServer(("127.0.0.1", 0), _ProbeHandler)
    port = server.server_address[1]
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()

    handle = (
        launch_persistent_context(profile=args.profile, **kwargs)
        if args.profile
        else launch(**kwargs)
    )
    try:
        info = last_launch_info(handle) or {}
        page = handle.new_page()
        page.goto(f"http://127.0.0.1:{port}/", wait_until="domcontentloaded", timeout=15000)
        signals = page.evaluate(PROBE_JS)

        exit_ip = None
        if args.check_ip:
            page.goto("https://api.ipify.org?format=json", wait_until="domcontentloaded", timeout=15000)
            exit_ip = json.loads(page.locator("body").inner_text()).get("ip")

        checks = {
            "webdriver_false": signals["webdriver"] is False,
            "window_chrome_present": signals["has_chrome"] is True,
            "plugins_non_empty": signals["plugins_count"] > 0,
            "no_headless_ua": signals["headless_ua"] is False,
            "no_webrtc_private_ip_leak": len(signals["webrtc_private_ip_leaks"]) == 0,
        }
        passed = all(checks.values())
        report = {
            "verdict": "PASS" if passed else "FAIL",
            "engine_version": info.get("engine_version"),
            "seed": info.get("seed"),
            "exit_ip": exit_ip,
            "checks": checks,
            "signals": signals,
        }

        if args.as_json:
            print(json.dumps(report, indent=2))
        else:
            print(f"Ombra stealth self-check: {report['verdict']}")
            print(f"  seed       : {report['seed']}")
            print(f"  user-agent : {signals['user_agent']}")
            print(f"  platform   : {signals['platform']} | tz={signals['timezone']} | lang={signals['languages']}")
            print(f"  screen     : {signals['screen']}")
            print(f"  webgl      : {signals['webgl_vendor']} / {signals['webgl_renderer']}")
            if exit_ip:
                print(f"  exit IP    : {exit_ip}")
            for name, ok in checks.items():
                print(f"  [{'PASS' if ok else 'FAIL'}] {name}")
        return 0 if passed else 1
    finally:
        handle.close()
        server.shutdown()
        server.server_close()


if __name__ == "__main__":
    sys.exit(main())
