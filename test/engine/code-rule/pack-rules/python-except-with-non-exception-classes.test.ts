/**
 * ruff-b030-except-with-non-exception-classes (packs/python/) must not flag every `except T as name`
 *. tree-sitter-python wraps `T as name` in an as_pattern node, which sits right after `except`; the port
 * treated that as_pattern as the handler type and reported it as a non-class expression, steering agents to rewrite
 * working error handling. Ruff 0.16.9's B030 reports only handler types that are not a name, attribute, subscript or
 * call (after flattening tuples, `*` unpacking and `+`), whether or not the handler binds a name.
 *
 * Each case below is one handler; the test asserts exactly which lines the rule reports.
 */
import { describe, expect, it } from "vitest";
import { PACK_RULE_TIMEOUT, packRuleFindings, startOf } from "../../../support/engine/pack-rerail-rule.js";

/** The 1-based lines the rule reports in `source`. */
async function reportedLines(source: string): Promise<number[]> {
  const findings = await packRuleFindings("python", "ruff-b030-except-with-non-exception-classes", [{ path: "src/handlers.py", source }]);
  return findings.map(finding => startOf(finding)[0]).sort((a, b) => a - b);
}

/** A try statement whose single handler is `handler`, so the handler is on line 3. */
const handle = (handler: string) => ["try:", "    run()", `${handler}:`, "    pass", ""].join("\n");

/** Handlers Ruff 0.16.9 leaves alone: every flattened type is a name, attribute, subscript or call. */
const SILENT: ReadonlyArray<[string, string]> = [
  ["a bare class", "except ValueError"],
  ["a class bound with as", "except Exception as e"],
  ["a tuple of classes bound with as", "except (ValueError, KeyError) as e"],
  ["an except* group bound with as", "except* OSError as eg"],
  ["an attribute bound with as", "except asyncio.TimeoutError as e"],
  ["a call bound with as", "except get_errors() as e"],
  ["a parenthesized class bound with as", "except (ValueError) as e"],
];

/** Handlers Ruff 0.16.9 reports: a flattened type is not a class expression, with or without a binding. */
const REPORTED: ReadonlyArray<[string, string]> = [
  ["a number bound with as", "except 1 as e"],
  ["a string bound with as", 'except "x" as e'],
  ["a number in a tuple bound with as", "except (ValueError, 1) as e"],
  ["a number without a binding", "except 1"],
];

describe("ruff-b030-except-with-non-exception-classes", { timeout: PACK_RULE_TIMEOUT }, () => {
  it.each(SILENT)("does not report %s", async (_name, handler) => {
    expect(await reportedLines(handle(handler))).toEqual([]);
  });

  it.each(REPORTED)("reports %s", async (_name, handler) => {
    expect(await reportedLines(handle(handler))).toEqual([3]);
  });
});
