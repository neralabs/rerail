import { afterEach, describe, expect, it, vi } from "vitest";
import { projectFolder } from "../../../src/hosts/claude/paths.js";

const platform = process.platform;

afterEach(() => {
  Object.defineProperty(process, "platform", { value: platform, configurable: true });
  vi.useRealTimers();
});

describe("Claude project folders on Windows", () => {
  it("reads a lower-case drive letter", () => {
    vi.setSystemTime(new Date("2026-01-01T00:00:00Z"));
    Object.defineProperty(process, "platform", {
      value: "win32",
      configurable: true,
    });
    expect(projectFolder("c:\\work\\repo")).toBe("C:\\work\\repo");
  });

  it("keeps an upper-case drive letter", () => {
    vi.setSystemTime(new Date("2026-01-01T00:00:00Z"));
    Object.defineProperty(process, "platform", {
      value: "win32",
      configurable: true,
    });
    expect(projectFolder("D:\\work\\repo")).toBe("D:\\work\\repo");
  });
});
