import type { Page } from "@playwright/test";
import { describe, expect, it } from "vitest";
import { loadAllTranscriptPages } from "./support/dashboard.js";

interface FakeTimelineState {
  startVisible: boolean;
  earlierVisible: boolean;
  earlierText: string;
  onPoll?: () => void;
  onClickEarlier?: () => void;
}

/**
 * Models `ui/render/timeline.js`, which always keeps both `.bound` ("Session started") and `[data-act="earlier"]` in
 * the DOM and toggles `hidden`. Throwing from `.or()` mirrors Playwright strict mode when both DOM elements exist.
 */
function fakeSessionsPage(state: FakeTimelineState): Page {
  const locator = (selector: string, options?: { hasText?: string }) => {
    const isStart = selector === ".bound" && options?.hasText === "Session started";
    const isEarlier = selector === '[data-act="earlier"]';
    return {
      isVisible: async () => {
        state.onPoll?.();
        if (isStart) return state.startVisible;
        if (isEarlier) return state.earlierVisible;
        return false;
      },
      textContent: async () => (isEarlier ? state.earlierText : isStart ? "Session started" : null),
      click: async () => {
        if (!isEarlier) throw new Error(`unexpected click on ${selector}`);
        state.onClickEarlier?.();
      },
      or: () => {
        throw new Error("strict mode violation: both timeline elements exist in the DOM");
      },
    };
  };
  return { locator } as unknown as Page;
}

describe("loadAllTranscriptPages", () => {
  it("waits until Session started becomes visible without combining locators via .or()", async () => {
    let polls = 0;
    const state: FakeTimelineState = {
      startVisible: false,
      earlierVisible: false,
      earlierText: "",
      onPoll: () => {
        polls += 1;
        if (polls >= 3) state.startVisible = true;
      },
    };
    await loadAllTranscriptPages(fakeSessionsPage(state));
    expect(state.startVisible).toBe(true);
    expect(polls).toBeGreaterThanOrEqual(3);
  });

  it("pages through Load earlier until Session started becomes visible", async () => {
    let clicks = 0;
    const labels = [
      "Load earlier · 100 of 250 events",
      "Load earlier · 200 of 250 events",
    ];
    const state: FakeTimelineState = {
      startVisible: false,
      earlierVisible: true,
      earlierText: labels[0]!,
      onClickEarlier: () => {
        clicks += 1;
        if (clicks === 1) {
          state.earlierText = labels[1]!;
        } else {
          state.earlierVisible = false;
          state.startVisible = true;
        }
      },
    };
    await loadAllTranscriptPages(fakeSessionsPage(state));
    expect(clicks).toBe(2);
    expect(state.startVisible).toBe(true);
    expect(state.earlierVisible).toBe(false);
  });
});
