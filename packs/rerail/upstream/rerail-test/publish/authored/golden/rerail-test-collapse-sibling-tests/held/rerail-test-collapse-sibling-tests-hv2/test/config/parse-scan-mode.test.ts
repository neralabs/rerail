import { describe, expect, it } from "vitest";
import { parseScanMode, ScanModeError } from "../../src/config/scan-mode.js";

describe("parseScanMode", () => {
  it("refuses an empty mode", () => {
    const attempt = (): unknown => parseScanMode("");
    expect(attempt).toThrow(ScanModeError);
    expect(attempt).toThrow("the scan mode is empty");
  });

  it("refuses a mode in capitals", () => {
    const attempt = (): unknown => parseScanMode("STEER");
    expect(attempt).toThrow(ScanModeError);
    expect(attempt).toThrow("the scan mode STEER is not one of steer, log");
  });

  it("refuses a mode with spaces around it", () => {
    const attempt = (): unknown => parseScanMode(" log ");
    expect(attempt).toThrow(ScanModeError);
    expect(attempt).toThrow("the scan mode  log  is not one of steer, log");
  });

  it("refuses an unknown mode", () => {
    const attempt = (): unknown => parseScanMode("block");
    expect(attempt).toThrow(ScanModeError);
    expect(attempt).toThrow("the scan mode block is not one of steer, log");
  });
});
