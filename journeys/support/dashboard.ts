/**
 * The installed daemon's dashboard in Chromium, opened on the access link `rerail manage` gives a person. Playwright
 * runs as a library here, not as a test runner. The browser gets a fresh profile and the sandbox's environment, so it
 * never reads the person's real browser or home. A trace (with screenshots) and a last screenshot are written under
 * `<root>/artifacts` when the page closes: a passing journey removes the sandbox and them with it, and a failing one
 * keeps the sandbox, so they are there to look at exactly when a journey fails.
 */
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import type { Page } from "@playwright/test";
import { accessLink, readDaemonFile } from "./daemon-client.js";
import type { Sandbox } from "./sandbox.js";

/**
 * Opens the dashboard at `page` on the daemon (its root by default; a path with a query and a hash, such as
 * `/?repository=…#overview`, opens that view). The page draws before its data arrives, an empty catalog and no rules, so
 * a journey that asserts what the page shows gives the API paths it reads (`reads`); the call returns once each has
 * answered 200 to a GET, and the page has the data its next draw shows.
 */
export async function openDashboard(sandbox: Sandbox, page = "/", options: { reads?: string[] } = {}): Promise<{ page: Page; close(): Promise<void> }> {
  const { chromium } = await import("@playwright/test");
  const state = readDaemonFile(sandbox);
  const browser = await chromium.launch({ env: sandbox.env("person") });
  const context = await browser.newContext();
  await context.tracing.start({ screenshots: true, snapshots: true });
  const opened = await context.newPage();
  // Registered before the page loads, so no answer is missed.
  const answered = (options.reads ?? []).map((path) => opened.waitForResponse((response) => response.request().method() === "GET" && response.status() === 200 && new URL(response.url()).pathname === path));
  await opened.goto(accessLink(state, new URL(page, state.url).href));
  // Each answer is read to its end and the page given two frames to draw it, so an assertion reads loaded data.
  await Promise.all((await Promise.all(answered)).map((response) => response.finished()));
  await opened.evaluate(() => new Promise<void>((resolve) => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
  return {
    page: opened,
    close: async () => {
      const artifacts = join(sandbox.root, "artifacts");
      mkdirSync(artifacts, { recursive: true });
      try {
        await opened.screenshot({ path: join(artifacts, "dashboard.png"), fullPage: true });
        await context.tracing.stop({ path: join(artifacts, "dashboard-trace.zip") });
      } finally {
        await browser.close();
      }
    },
  };
}
