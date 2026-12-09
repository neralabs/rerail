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
import { dashboardLink } from "./daemon-client.js";
import type { Sandbox } from "./sandbox.js";

/** The dashboard open in Chromium, and when its link was opened (`Date.now()`), so a view's response can be timed. */
export interface OpenedDashboard {
  page: Page;
  openedAt: number;
  close(): Promise<void>;
}

/**
 * Opens the dashboard at `page` on the daemon (its root by default; a path with a query and a hash, such as
 * `/?repository=…#overview`, opens that view), on a link of its own ({@link dashboardLink}): a link with a one-time
 * code opens the dashboard once, so every call asks for a new one.
 */
export async function openDashboard(sandbox: Sandbox, page = "/"): Promise<OpenedDashboard> {
  const { chromium } = await import("@playwright/test");
  const link = await dashboardLink(sandbox, page);
  const browser = await chromium.launch({ env: sandbox.env("person") });
  let context: Awaited<ReturnType<typeof browser.newContext>>;
  let opened: Page;
  let openedAt = 0;
  try {
    context = await browser.newContext();
    await context.tracing.start({ screenshots: true, snapshots: true });
    opened = await context.newPage();
    openedAt = Date.now();
    await opened.goto(link);
  } catch (error) {
    // The page never opened: nothing will call close, so the browser is closed here rather than left running.
    await browser.close();
    throw error;
  }
  return {
    page: opened,
    openedAt,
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
