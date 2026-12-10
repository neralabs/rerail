import { describe, expect, it } from "vitest";
import { parseConfig } from "../../src/daemon/config.js";

describe("parseConfig", () => {
  it("accepts a minimal config", () => {
    expect(parseConfig('{"port":4100}')).toEqual({ port: 4100, host: "127.0.0.1" });
  });

  it("rejects a negative port", () => {
    const text = '{"port":-1}';
    expect(() => parseConfig(text)).toThrow("config: port must be between 1 and 65535, got -1");
  });

  it("rejects a port that is too large", () => {
    const text = '{"port":70000}';
    expect(() => parseConfig(text)).toThrow("config: port must be between 1 and 65535, got 70000");
  });

  it("rejects a port that is not a number", () => {
    const text = '{"port":"abc"}';
    expect(() => parseConfig(text)).toThrow("config: port must be a number, got \"abc\"");
  });

  it("rejects a host that is empty", () => {
    const text = '{"port":4100,"host":""}';
    expect(() => parseConfig(text)).toThrow("config: host must not be empty");
  });
});
