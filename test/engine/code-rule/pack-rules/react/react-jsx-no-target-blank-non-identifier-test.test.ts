/**
 * react-jsx-no-target-blank must treat a `target` and a `rel` conditional whose tests are both not identifiers as
 * testing the same thing, as upstream does (#261).
 *
 * eslint-plugin-react 7.37.5's getStringFromValue compares `target.expression.test.name` with
 * `rel.expression.test.name`. Only an Identifier has a `name`: any other test (a call, a member access, a negation)
 * reads `undefined`, so two such tests compare equal, even when they differ. Upstream then reads the `rel` branch on
 * the side where `target` is exactly `_blank`, and only that branch must hold `noreferrer`. An identifier test beside
 * a non-identifier one never compares equal, so both `rel` branches must hold `noreferrer`.
 */
import { describe, expect, it } from "vitest";
import { PACK_RULE_TIMEOUT, packRuleFindings, startOf } from "../../../../support/engine/pack-rerail-rule.js";

const RULE_ID = "react-jsx-no-target-blank";

/** The sorted 1-based lines the rule reports in `source`. */
async function reportedLines(source: string, path = "src/link.tsx"): Promise<number[]> {
  const findings = await packRuleFindings("react", RULE_ID, [{ path, source }]);
  return findings.map(finding => startOf(finding)[0]).sort((a, b) => a - b);
}

/** One `<a>` per line, with an expression `href` and the given `target` and `rel` expressions. */
const links = (...pairs: Array<[target: string, rel: string]>) =>
  pairs.map(([target, rel], index) => `const a${index} = <a href={href} target={${target}} rel={${rel}}>x</a>;`).join("\n") + "\n";

describe(RULE_ID, { timeout: PACK_RULE_TIMEOUT }, () => {
  it("does not report target and rel that share a call or member test, with noreferrer on the _blank side (issue repro)", async () => {
    const source = links(
      ['href.startsWith("http") ? "_blank" : undefined', 'href.startsWith("http") ? "noopener noreferrer" : undefined'],
      ['link.external ? "_blank" : undefined', 'link.external ? "noreferrer" : undefined'],
      ['f() ? undefined : "_blank"', 'f() ? undefined : "noreferrer"'],
      ['(f()) ? "_blank" : undefined', '!ok ? "noreferrer" : undefined'],
      ['a() ? "_blank" : undefined', 'b.c ? "noreferrer" : undefined'],
    );
    expect(await reportedLines(source)).toEqual([]);
  });

  it("does not report target and rel that share an identifier test, which was already silent", async () => {
    expect(await reportedLines(links(['isExternal ? "_blank" : undefined', 'isExternal ? "noopener noreferrer" : undefined']))).toEqual([]);
  });

  it("reports a shared non-identifier test whose rel holds noreferrer only on the side target is not _blank", async () => {
    expect(await reportedLines(links(['f() ? "_blank" : undefined', 'f() ? undefined : "noreferrer"']))).toEqual([1]);
  });

  it("reports a shared non-identifier test whose target is _blank in another case, though both rel branches hold noreferrer", async () => {
    expect(await reportedLines(links(['f() ? "_BLANK" : undefined', 'f() ? "noreferrer" : "noreferrer"']))).toEqual([1]);
  });

  it("reports an identifier test beside a non-identifier test unless both rel branches hold noreferrer", async () => {
    const source = links(
      ['isExternal ? "_blank" : undefined', 'f() ? "noreferrer" : undefined'],
      ['f() ? "_blank" : undefined', 'isExternal ? "noreferrer" : undefined'],
      ['(isExternal) ? "_blank" : undefined', 'f() ? "noreferrer" : undefined'],
      ['f() ? "_blank" : undefined', 'g() ? "noreferrer" : "noreferrer"'],
      ['undefined ? "_blank" : x', 'f() ? "noreferrer" : undefined'],
    );
    expect(await reportedLines(source)).toEqual([1, 2, 3, 5]);
  });

  it("reads a JavaScript file's shared call test as one test too", async () => {
    const source = links(['href.startsWith("http") ? "_blank" : undefined', 'href.startsWith("http") ? "noreferrer" : undefined'], ['f() ? "_blank" : undefined', 'f() ? undefined : "noreferrer"']);
    expect(await reportedLines(source, "src/link.jsx")).toEqual([2]);
  });
});
