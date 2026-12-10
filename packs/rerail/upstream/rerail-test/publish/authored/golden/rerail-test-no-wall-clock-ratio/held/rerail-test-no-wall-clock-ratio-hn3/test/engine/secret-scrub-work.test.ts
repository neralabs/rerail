import { describe, expect, it, vi } from "vitest";
import * as patterns from "../../src/engine/secret-patterns.js";
import { scrubSecrets } from "../../src/engine/secret-scrub.js";

describe("scrubSecrets work", () => {
  it("runs each pattern a bounded number of times on many unterminated key headers", () => {
    const spy = vi.spyOn(patterns, "matchAt");
    const small = "-----BEGIN RSA PRIVATE KEY-----!".repeat(1_000);
    const large = "-----BEGIN RSA PRIVATE KEY-----!".repeat(10_000);
    scrubSecrets(small);
    const smallCalls = spy.mock.calls.length;
    spy.mockClear();
    expect(scrubSecrets(large)).not.toContain("-----BEGIN");
    const largeCalls = spy.mock.calls.length;
    expect(largeCalls).toBeLessThanOrEqual(10 * smallCalls + 10);
    spy.mockRestore();
  });
});
