import { describe, expect, it } from "vitest";
import { parseConfig } from "../../src/daemon/config.js";

describe("parseConfig", () => {
  it("accepts a minimal config", () => {
    expect(parseConfig('{"port":4100}')).toEqual({ port: 4100, host: "127.0.0.1" });
  });

  it.each([
    { text: '{"port":-1}', message: "config: port must be between 1 and 65535, got -1" },
    { text: '{"port":70000}', message: "config: port must be between 1 and 65535, got 70000" },
    { text: '{"port":"abc"}', message: "config: port must be a number, got \"abc\"" },
    { text: '{"port":4100,"host":""}', message: "config: host must not be empty" },
  ])("rejects $text", ({ text, message }) => {
    expect(() => parseConfig(text)).toThrow(message);
  });
});
