/**
 * The installed daemon's dashboard in Chromium, opened on the access link `rerail manage` gives a person. Playwright
 * runs as a library here, not as a test runner. The browser gets a fresh profile and the sandbox's environment, so it
 * never reads the person's real browser or home. A trace (with screenshots) and a last screenshot are written under
 * `<root>/artifacts` when the page closes: a passing journey removes the sandbox and them with it, and a failing one
 * keeps the sandbox, so they are there to look at exactly when a journey fails.
 */
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { expect as expectPage, type Page } from "@playwright/test";
import { dashboardLink } from "./daemon-client.js";
import type { Sandbox } from "./sandbox.js";

/**
 * Waits for the Sessions page's initial transcript page to finish loading, then loads every earlier page until the
 * session's start is shown. Both `.bound` ("Session started") and `[data-act="earlier"]` stay in the DOM simultaneously
 * (`ui/render/timeline.js` toggles `hidden` on each), so visibility is polled per locator instead of combining them
 * with `.or()`, which fails Playwright strict mode when both nodes exist.
 */
export async function loadAllTranscriptPages(page: Page, maxPages = 500): Promise<void> {
  const sessionStart = page.locator(".bound", { hasText: "Session started" });
  const earlier = page.locator('[data-act="earlier"]');
  await expectPage.poll(async () => (await sessionStart.isVisible()) || (await earlier.isVisible())).toBe(true);
  for (let pages = 0; pages < maxPages && await earlier.isVisible(); pages++) {
    const label = await earlier.textContent();
    await earlier.click();
    await expectPage.poll(async () => {
      if (await sessionStart.isVisible()) return "done";
      if (!(await earlier.isVisible())) return "done";
      return (await earlier.textContent()) !== label ? "loaded" : "waiting";
    }).not.toBe("waiting");
  }
}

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
