import { describe, expect, it } from "vitest";
import { sourceSpanOf } from "../../../src/engine/audit/scan-history.js";

describe("sourceSpanOf", () => {
  it("counts columns in bytes and lines from 1, as a scan reports them", () => {
    const text = Buffer.from("# é\nx = 1\n  run(é)\n");
    const span = sourceSpanOf(text, { line: 3, column: 3 }, { line: 3, column: 10 });
    expect(span).toEqual({ startByte: 13, endByte: 20, startLine: 2, startColumn: 2, endLine: 2, endColumn: 9 });
    expect(text.subarray(span!.startByte, span!.endByte).toString()).toBe("run(é)");
    expect(sourceSpanOf(text, { line: 5, column: 1 }, { line: 5, column: 2 })).toBeUndefined();
  });
});
