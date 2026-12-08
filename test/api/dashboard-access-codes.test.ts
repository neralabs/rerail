import { describe, expect, it } from "vitest";
import { DashboardAccessCodes } from "../../src/api/http.js";

describe("a dashboard link's one-time codes", () => {
  it("redeem once, and only those issued", () => {
    const codes = new DashboardAccessCodes();
    const code = codes.issue();
    const other = codes.issue();

    expect(code).not.toBe(other);
    expect(codes.redeem(code)).toEqual({ remember: false });
    expect(codes.redeem(code)).toBeUndefined();
    expect(codes.redeem("never-issued")).toBeUndefined();
    expect(codes.redeem("")).toBeUndefined();
    expect(codes.redeem(undefined)).toBeUndefined();
    expect(codes.redeem(other)).toEqual({ remember: false });
  });

  // Only a code the daemon hands its own opener remembers the browser; one a caller is given never does.
  it("remember the browser only for a code issued to remember it", () => {
    const codes = new DashboardAccessCodes();
    const opened = codes.issue({ remember: true });
    const printed = codes.issue();
    expect(codes.redeem(printed)).toEqual({ remember: false });
    expect(codes.redeem(opened)).toEqual({ remember: true });
  });

  it("expire unused once their lifetime has passed", () => {
    let now = 1_000;
    const codes = new DashboardAccessCodes({ ttlMs: 60_000, now: () => now });
    const late = codes.issue();
    const inTime = codes.issue();

    now += 59_999;
    expect(codes.redeem(inTime)).toBeDefined();
    now += 1;
    expect(codes.redeem(late)).toBeUndefined();
  });

  it("forget the oldest unused code once too many wait", () => {
    const codes = new DashboardAccessCodes();
    const oldest = codes.issue();
    const kept = Array.from({ length: 64 }, () => codes.issue());

    expect(codes.redeem(oldest)).toBeUndefined();
    expect(kept.every(code => codes.redeem(code) !== undefined)).toBe(true);
  });
});
