import { describe, expect, it } from "vitest";
import { parseScanMode, ScanModeError } from "../../src/config/scan-mode.js";

describe("parseScanMode", () => {
  it.each([
    ["an empty mode", "", "the scan mode is empty"],
    ["a mode in capitals", "STEER", "the scan mode STEER is not one of steer, log"],
    ["a mode with spaces around it", " log ", "the scan mode  log  is not one of steer, log"],
    ["an unknown mode", "block", "the scan mode block is not one of steer, log"],
  ])("refuses %s", (_name, input, message) => {
    const attempt = (): unknown => parseScanMode(input);
    expect(attempt).toThrow(ScanModeError);
    expect(attempt).toThrow(message);
  });

  it("accepts each known mode", () => {
    expect(["steer", "log"].map(mode => parseScanMode(mode))).toEqual(["steer", "log"]);
  });
});
