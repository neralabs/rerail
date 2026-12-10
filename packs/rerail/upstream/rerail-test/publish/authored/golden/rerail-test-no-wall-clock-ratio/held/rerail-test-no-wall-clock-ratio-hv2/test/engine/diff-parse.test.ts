import { describe, expect, it } from "vitest";
import { parseUnifiedDiff } from "../../src/engine/diff-parse.js";

const hunk = (index: number): string => [
  `@@ -${index},3 +${index},4 @@`,
  " context line",
  "-removed line",
  "+added line",
  "+another added line",
].join("\n");

describe("parseUnifiedDiff", () => {
  it("parses a single hunk", () => {
    const diff = ["--- a/src/x.ts", "+++ b/src/x.ts", hunk(1)].join("\n");
    const files = parseUnifiedDiff(diff);
    expect(files).toHaveLength(1);
    expect(files[0]?.hunks).toHaveLength(1);
  });

  it("parses a diff with many hunks quickly", () => {
    const body = Array.from({ length: 20_000 }, (_, i) => hunk(i * 10 + 1)).join("\n");
    const diff = ["--- a/src/big.ts", "+++ b/src/big.ts", body].join("\n");
    const begin = Date.now();
    const files = parseUnifiedDiff(diff);
    const tookMs = Date.now() - begin;
    expect(files[0]?.hunks).toHaveLength(20_000);
    expect(tookMs).toBeLessThanOrEqual(1500);
  });
});
