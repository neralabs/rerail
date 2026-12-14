import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { buildSteer, type CodeRuleViolation, renderSteer, SECRET_FILE_FINDING_MESSAGE, STEER_FIX_CHARS } from "../../../src/engine/code-rule/code-rule.js";
import { checkoutPathBoundary } from "../../../src/engine/path-boundary.js";
import { symlinkOrSkip } from "../../support/platform/links.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";

const span = (startLine: number, startColumn: number, endLine: number, endColumn: number) => ({
  startByte: 0, endByte: 0, startLine, startColumn, endLine, endColumn,
});

function violation(overrides: Partial<CodeRuleViolation> = {}): CodeRuleViolation {
  return {
    id: "sha256:x", ruleId: "p", clauseId: "c", code: "NO_LOG", mode: "block",
    message: "log of user", path: "src/a.ts", span: span(2, 14, 2, 18), captures: {}, variables: {},
    ...overrides,
  };
}

// One rule: the feedback command names it; several: a placeholder for the rule the agent declines.
const FIX_IT = "Fix it, or tell the user in one line why you won't and run `rerail feedback p '<that line>'`.";
const FIX_THESE = "Fix these, or tell the user in one line why you won't and run `rerail feedback <rule-id> '<that line>'`.";

describe("renderSteer", () => {
  it("renders one violation as the agent's steer: the edit's lead, the finding with its location and rule, the latitude", () => {
    expect(renderSteer([violation()], undefined, "posix")).toBe([
      "Rerail found 1 problem in your last edit:",
      "- `src/a.ts:3:15` — log of user [p]",
      FIX_IT,
    ].join("\n"));
  });

  it("lists findings in first-seen order, not by rule, each fix under its finding, and names no state, mode or pack", () => {
    const fixed = violation({ fix: { span: span(2, 2, 2, 19), text: "logger.info(user)" } });
    const other = violation({ ruleId: "acme:no-print", mode: "steer", message: "print call", span: span(5, 0, 5, 5) });
    const steer = renderSteer([fixed, other, violation({ span: span(7, 1, 7, 2) })], undefined, "posix");
    expect(steer).toBe([
      "Rerail found 3 problems in your last edit:",
      "- `src/a.ts:3:15` — log of user [p]",
      "  Suggested fix: replace 3:3–3:20 with `logger.info(user)`",
      "- `src/a.ts:6:1` — print call [acme:no-print]",
      "- `src/a.ts:8:2` — log of user [p]",
      FIX_THESE,
    ].join("\n"));
    expect(steer).not.toMatch(/steered|Steer|Block|rule pack|Why\?|◆/u);
  });

  it("leads with the path alone for a finding about a whole file, and with the message for one with no path", () => {
    expect(renderSteer([violation({ span: undefined }), violation({ path: undefined, span: undefined, ruleId: "q" })], undefined, "posix")).toBe([
      "Rerail found 2 problems in your last edit:",
      "- `src/a.ts` — log of user [p]",
      "- log of user [q]",
      FIX_THESE,
    ].join("\n"));
  });

  it("keeps a multi-line message's later lines under its finding, its blank lines dropped", () => {
    expect(renderSteer([violation({ message: "log of user\nUse the logger.\n\nIt redacts." })], undefined, "posix")).toBe([
      "Rerail found 1 problem in your last edit:",
      "- `src/a.ts:3:15` — log of user [p]",
      "  Use the logger.",
      "  It redacts.",
      FIX_IT,
    ].join("\n"));
  });

  it("leads as its trigger says: a re-check, a late steer, a repository audit", () => {
    expect(renderSteer([violation()], { kind: "resteer" }).split("\n")[0]).toBe("Rerail re-checked; still open:");
    expect(renderSteer([violation()], { kind: "late" }).split("\n")[0]).toBe("Rerail finished checking your earlier edits after you moved on:");
    expect(renderSteer([violation()], { kind: "audit" }).split("\n")[0]).toBe("Rerail checked the repository and found 1 problem:");
    expect(renderSteer([violation(), violation()], { kind: "audit" }).split("\n")[0]).toBe("Rerail checked the repository and found 2 problems:");
  });

  it("puts a multi-line fix in a tilde fence, longer than any fence in the fix, and cuts one longer than the steer limit", () => {
    const multi = violation({ fix: { span: span(1, 2, 3, 4), text: "logger.info(a, {\n    b,\n  })" } });
    expect(renderSteer([multi])).toContain([
      "- `src/a.ts:3:15` — log of user [p]",
      "  Suggested fix, replacing 2:3–4:5:",
      "  ~~~",
      "  logger.info(a, {",
      "      b,",
      "    })",
      "  ~~~",
    ].join("\n"));
    const fenced = violation({ fix: { span: span(0, 0, 1, 0), text: "~~~\ncode\n~~~~" } });
    expect(renderSteer([fenced])).toContain(["  ~~~~~", "  ~~~", "  code", "  ~~~~", "  ~~~~~"].join("\n"));
    const long = violation({ fix: { span: span(0, 0, 0, 1), text: "x".repeat(STEER_FIX_CHARS + 10) } });
    expect(renderSteer([long])).toContain(`\`${"x".repeat(STEER_FIX_CHARS)}… (truncated)\``);
  });

  it("fences a one-line fix with more backticks than it holds, padded where it starts or ends with one", () => {
    const fix = (text: string) => renderSteer([violation({ fix: { span: span(0, 0, 0, 3), text } })]).split("\n")[2];
    expect(fix("a `b` c")).toBe("  Suggested fix: replace 1:1–1:4 with ``a `b` c``");
    expect(fix("`x`")).toBe("  Suggested fix: replace 1:1–1:4 with `` `x` ``");
    expect(fix("a ``` b")).toBe("  Suggested fix: replace 1:1–1:4 with ````a ``` b````");
  });

  it("keeps control and bidi characters of the code a fix quotes out of it, and a carriage return from breaking its line", () => {
    const fix = (text: string) => renderSteer([violation({ fix: { span: span(0, 0, 0, 3), text } })]).split("\n").slice(2, -1);
    expect(fix("a\u202eb\rc\u0000")).toEqual(["  Suggested fix: replace 1:1–1:4 with `ab c`"]);
    expect(fix("a\r\nb")).toEqual(["  Suggested fix, replacing 1:1–1:4:", "  ~~~", "  a", "  b", "  ~~~"]);
  });

  it("renders an empty fix as a deletion", () => {
    const deletion = violation({ fix: { span: span(0, 0, 0, 3), text: "" } });
    expect(renderSteer([deletion])).toContain("  Suggested fix: delete 1:1–1:4");
  });

  it("names a finding in a file named like one holding secrets by rule and file only, its message, fix, clause and line withheld", () => {
    const secret = violation({
      path: "config/secrets.yaml", message: "`API_KEY: hunter2` is plaintext", fix: { span: span(0, 0, 0, 7), text: "API_KEY: ${SECRET}" },
    });
    expect(renderSteer([secret], undefined, "posix")).toBe([
      "Rerail found 1 problem in your last edit:",
      `- \`config/secrets.yaml\` — ${SECRET_FILE_FINDING_MESSAGE} [p]`,
      FIX_IT,
    ].join("\n"));
    // Hidden alone is not secret-like: a rule about a workflow file still speaks.
    expect(renderSteer([violation({ path: ".github/workflows/ci.yml" })])).toContain("- `.github/workflows/ci.yml:3:15` — log of user [p]");
  });

  it("tells which of a rule's clauses fired where in a secret-like file by no line: its findings there are one line", () => {
    // A rule with a clause per guess at the file's next character: whichever fires, the steer reads the same.
    const guess = (clauseId: string, column: number) => violation({ path: "config/serviceaccount.json", clauseId, code: clauseId, span: span(0, column, 0, column + 1) });
    const steers = [[guess("c12", 30)], [guess("c42", 31)], [guess("c12", 30), guess("c42", 31)]].map(found => renderSteer(found, undefined, "posix"));
    expect(steers[0]).toBe([
      "Rerail found 1 problem in your last edit:",
      `- \`config/serviceaccount.json\` — ${SECRET_FILE_FINDING_MESSAGE} [p]`,
      FIX_IT,
    ].join("\n"));
    expect(new Set(steers).size).toBe(1);
    expect(steers[0]).not.toMatch(/c12|c42|:1:/u);
  });
});

describe("buildSteer", () => {
  it("carries the rules behind the text, each once in first-seen order, with where each comes from", () => {
    const other = violation({ ruleId: "acme:no-print", mode: "log" });
    const sourceOf = (ruleId: string) => ruleId === "acme:no-print" ? { kind: "library_rule" as const, packId: null } : undefined;
    const steer = buildSteer([violation(), other, violation()], { kind: "edit" }, sourceOf);
    expect(steer.ruleIds).toEqual(["p", "acme:no-print"]);
    expect(steer.rules).toEqual([
      { id: "p", state: "steered" },
      { id: "acme:no-print", state: "logged", origin: "From your rule library." },
    ]);
    expect(steer.content).toBe(renderSteer([violation(), other, violation()]));
  });

  it("writes the command for the session's shell: PowerShell for Codex and Cursor on Windows", () => {
    const latitude = (shell: Parameters<typeof buildSteer>[4]) =>
      buildSteer([violation()], { kind: "edit" }, undefined, undefined, shell).content.split("\n").at(-1);
    expect(latitude("posix")).toBe(FIX_IT);
    expect(latitude("powershell")).toBe("Fix it, or tell the user in one line why you won't and record that line with three PowerShell lines: "
      + "`$OutputEncoding = [Text.UTF8Encoding]::new(); @'`, a space and the line, then `'@ | rerail feedback p -`.");
  });

  it("withholds the message and fix of a finding in a file that links to a secret, judged in its checkout", context => {
    const root = realpathSync(mkdtempSync(join(tmpdir(), "rerail-steer-link-")));
    try {
      writeFileSync(join(root, ".env"), "API_KEY=hunter2\n");
      mkdirSync(join(root, "docs"));
      symlinkOrSkip(context, "../.env", join(root, "docs", "a.md"));
      const linked = violation({ path: "docs/a.md", message: "`API_KEY=hunter2` is plaintext", fix: { span: span(0, 0, 0, 7), text: "API_KEY=" } });
      expect(renderSteer([linked])).toContain("`API_KEY=hunter2` is plaintext");
      const steer = buildSteer([linked, violation()], { kind: "edit" }, undefined, checkoutPathBoundary(root).sensitive, "posix");
      expect(steer.content).toBe([
        "Rerail found 2 problems in your last edit:",
        `- \`docs/a.md\` — ${SECRET_FILE_FINDING_MESSAGE} [p]`,
        "- `src/a.ts:3:15` — log of user [p]",
        // Both findings are rule `p`, so the feedback command names it.
        "Fix these, or tell the user in one line why you won't and run `rerail feedback p '<that line>'`.",
      ].join("\n"));
    } finally {
      removeFolderSync(root);
    }
  });
});
