#!/usr/bin/env node
/**
 * Crawl multiple URLs with Crawlee PlaywrightCrawler attached to Ombra Chromium over CDP.
 */

import { launch, lastLaunchInfo } from "@ombralabs/sdk";
import { PlaywrightCrawler } from "crawlee";

const urls = process.argv.slice(2);
const targets = urls.length > 0 ? urls : ["https://example.com"];

const launchOptions = {
  headless: process.env.OMBRA_HEADED !== "1",
  humanize: process.env.OMBRA_HUMANIZE !== "0",
};

if (process.env.OMBRA_PROFILE) {
  launchOptions.profile = process.env.OMBRA_PROFILE;
}
if (process.env.OMBRA_PROXY) {
  launchOptions.proxy = process.env.OMBRA_PROXY;
  launchOptions.fingerprint = { timezone: "auto", locale: "auto", webrtcIp: "auto" };
}
if (process.env.OMBRA_BINARY_PATH) {
  launchOptions.binaryPath = process.env.OMBRA_BINARY_PATH;
}

const ombraBrowser = await launch(launchOptions);
try {
  const info = lastLaunchInfo(ombraBrowser);
  if (!info?.wsUrl) {
    throw new Error("Ombra did not expose a local CDP WebSocket URL.");
  }

  const results = [];
  const crawler = new PlaywrightCrawler({
    maxConcurrency: 2,
    remoteBrowser: {
      endpoint: info.wsUrl,
      protocol: "cdp",
      maxOpenBrowsers: 1,
    },
    async requestHandler({ page, request, response, log }) {
      const title = await page.title();
      const webdriver = await page.evaluate(() => navigator.webdriver);
      const snippet = await page.evaluate(() =>
        (document.body?.innerText || "").replace(/\s+/g, " ").trim().slice(0, 160)
      );
      log.info(`${response?.status() ?? "?"} ${request.url} — "${title}" (webdriver=${webdriver})`);
      results.push({
        url: request.url,
        status: response?.status() ?? null,
        title,
        webdriver,
        snippet,
      });
    },
  });

  await crawler.run(targets);
  console.log(JSON.stringify(results, null, 2));
} finally {
  await ombraBrowser.close();
}
