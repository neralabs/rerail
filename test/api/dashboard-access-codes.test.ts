import { describe, expect, it } from "vitest";
import { DashboardAccessCodes } from "../../src/api/http.js";

describe("a dashboard link's one-time codes", () => {
  it("redeem once, and only those issued", () => {
    const codes = new DashboardAccessCodes();
    const code = codes.issue();
    const other = codes.issue();

    expect(code).not.toBe(other);
    expect(codes.redeem(code)).toBe(true);
    expect(codes.redeem(code)).toBe(false);
    expect(codes.redeem("never-issued")).toBe(false);
    expect(codes.redeem("")).toBe(false);
    expect(codes.redeem(undefined)).toBe(false);
    expect(codes.redeem(other)).toBe(true);
  });

  it("expire unused once their lifetime has passed", () => {
    let now = 1_000;
    const codes = new DashboardAccessCodes({ ttlMs: 60_000, now: () => now });
    const late = codes.issue();
    const inTime = codes.issue();

    now += 59_999;
    expect(codes.redeem(inTime)).toBe(true);
    now += 1;
    expect(codes.redeem(late)).toBe(false);
  });

  it("forget the oldest unused code once too many wait", () => {
    const codes = new DashboardAccessCodes();
    const oldest = codes.issue();
    const kept = Array.from({ length: 64 }, () => codes.issue());

    expect(codes.redeem(oldest)).toBe(false);
    expect(kept.every(code => codes.redeem(code))).toBe(true);
  });
});
