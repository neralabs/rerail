import { describe, expect, it } from "vitest";
import { nextRunAfter } from "../../../src/engine/schedule/next-run.js";

const MINUTE = 60_000;

describe("nextRunAfter", () => {
  it("places the next run of an every-five-minutes schedule within five minutes", () => {
    const now = new Date();
    const next = nextRunAfter(now, "*/5 * * * *");
    expect(next.getTime()).toBeGreaterThan(now.getTime());
    expect(next.getTime() - now.getTime()).toBeLessThanOrEqual(5 * MINUTE);
  });

  it("places the next hourly run on the hour", () => {
    const now = new Date();
    const next = nextRunAfter(now, "0 * * * *");
    expect(next.getUTCMinutes()).toBe(0);
    expect(next.getTime() - now.getTime()).toBeLessThanOrEqual(60 * MINUTE);
  });
});
