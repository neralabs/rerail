/**
 * A rule a person creates for a journey: a code rule that forbids one call, written as a JSON draft, tested and added as
 * `docs/writing-rules.md` has a person do ("Testing a draft"). A candidate that predates the approval guard's removal holds
 * a created rule in Log until a person approves it, so a rule that steers is approved there, as a person on that release
 * would; the decision is the candidate's version alone (`approvals.ts`).
 */
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { expect } from "vitest";
import { candidatePredatesApprovalRemoval } from "./approvals.js";
import type { Sandbox } from "./sandbox.js";

export interface CreatedRule {
  /** The rule's id, `local:<name>`. */
  id: string;
  /** The call the rule forbids: a file that calls `<marker>()` breaks it. */
  marker: string;
  mode: "log" | "steer";
}

/** The draft of `rule`: forbids a call of its marker in `src/**\/*.ts`, with a case it catches and a case it passes. */
export function draftOf(rule: CreatedRule): object {
  const description = `Do not call ${rule.marker}(): it is gone.`;
  return {
    kind: "code",
    rule: {
      format: "rerail.policy/v1",
      id: rule.id,
      revision: 1,
      mode: rule.mode,
      title: `No ${rule.marker} call`,
      description,
      scope: { include: ["src/**/*.ts"], exclude: [] },
      clauses: [
        {
          id: "forbidden-call",
          forbid: { regex: { source: "file.content", pattern: `\\b${rule.marker}\\(` } },
          violation: { code: "FORBIDDEN_CALL", anchor: "witness.span", message: description },
        },
      ],
    },
    cases: {
      caught: [{ path: "src/a.ts", content: `${rule.marker}();\n` }],
      passed: [{ path: "src/a.ts", content: "current();\n" }],
    },
  };
}

/** The file a session writes to break `rule`, and what it writes. */
export function breakingFile(rule: CreatedRule): { path: string; text: string } {
  return { path: `src/${rule.marker}.ts`, text: `${rule.marker}();\n` };
}

/**
 * Where a candidate that predates the approval guard's removal holds a rule that steers in Log until a person approves
 * it (`rerail rules approve <id>`), a person approves it, in `options.cwd` (the sandbox's repository by default). A
 * later candidate steers it at once, and nothing is run.
 */
export async function approveWhereAsked(sandbox: Sandbox, rule: CreatedRule, options: { cwd?: string } = {}): Promise<void> {
  if (rule.mode !== "steer" || !(await candidatePredatesApprovalRemoval(sandbox))) return;
  const approved = await sandbox.rerail(["rules", "approve", rule.id], options);
  expect(approved.status, `rerail rules approve ${rule.id}\n${approved.stdout}\n${approved.stderr}`).toBe(0);
}

/**
 * A person tests `rule`'s draft and adds it to the repository at `options.cwd` (the sandbox's repository by default),
 * then approves it where the candidate asks.
 */
export async function addCreatedRule(sandbox: Sandbox, rule: CreatedRule, options: { cwd?: string } = {}): Promise<void> {
  const draft = join(sandbox.root, `${rule.id.slice("local:".length)}.json`);
  writeFileSync(draft, JSON.stringify(draftOf(rule), null, 2));
  for (const step of ["test", "add"]) {
    const ran = await sandbox.rerail(["rules", step, draft], options);
    expect(ran.status, `rerail rules ${step} ${draft}\n${ran.stdout}\n${ran.stderr}`).toBe(0);
  }
  await approveWhereAsked(sandbox, rule, options);
}
