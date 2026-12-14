/**
 * A rule a person creates for a journey: a code rule that forbids one call, written as a JSON draft and tested as
 * `docs/writing-rules.md` has a person do ("Testing a draft"), then added where the candidate keeps a new rule. From
 * FIRST_CORE_WITH_RULE_MIGRATION that is the repository's own `.rerail/rules/` ("A repository's own rules"), and
 * `rerail rules add` refuses a brand-new rule; an older candidate adds it to the rules kept on this computer with
 * `rerail rules add`. The decision is the installed candidate's version alone.
 *
 * A candidate that predates the approval guard's removal holds a created rule in Log until a person approves it, so a
 * rule that steers is approved there, as a person on that release would; the decision is the candidate's version alone
 * (`approvals.ts`).
 */
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { expect } from "vitest";
import { candidatePredatesApprovalRemoval } from "./approvals.js";
import { candidateCoreVersion, FIRST_CORE_WITH_RULE_MIGRATION, predatesRelease } from "./candidate-features.js";
import type { Sandbox } from "./sandbox.js";
import { commitFiles } from "./situations.js";

export interface CreatedRule {
  /** The rule's id, `local:<name>`. */
  id: string;
  /** The call the rule forbids: a file that calls `<marker>()` breaks it. */
  marker: string;
  mode: "log" | "steer";
}

/** A draft of a code rule, as `rerail rules test` reads it: the rule document, and cases it catches and passes. */
export interface RuleDraft {
  kind: "code";
  rule: { id: string; mode: string; title: string; [field: string]: unknown };
  cases: { caught: Array<{ path: string; content: string }>; passed: Array<{ path: string; content: string }> };
}

/** The draft of `rule`: forbids a call of its marker in `src/**\/*.ts`, with a case it catches and a case it passes. */
export function draftOf(rule: CreatedRule): RuleDraft {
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

/** The name a rule's files take: its id without `local:`. */
const nameOf = (id: string): string => id.replace(/^local:/u, "");

/** Where in a checkout the repository's own rule `id` lives, relative to the checkout: `.rerail/rules/<name>.json`. */
export function repositoryRuleFile(id: string): string {
  return `.rerail/rules/${nameOf(id)}.json`;
}

/** Whether the installed candidate takes a new rule into the repository's `.rerail/rules/`, not with `rerail rules add`. */
export async function keepsNewRulesInTheRepository(sandbox: Pick<Sandbox, "rerail">): Promise<boolean> {
  return !predatesRelease(await candidateCoreVersion(sandbox), FIRST_CORE_WITH_RULE_MIGRATION);
}

/**
 * Writes `rule`'s document (the draft's `rule`) as {@link repositoryRuleFile} in the checkout at `checkout`, as a person
 * does, and commits nothing. Answers the file's path relative to the checkout.
 */
export function writeRuleFile(checkout: string, rule: CreatedRule): string {
  const file = repositoryRuleFile(rule.id);
  mkdirSync(join(checkout, ".rerail", "rules"), { recursive: true });
  writeFileSync(join(checkout, file), `${JSON.stringify(draftOf(rule).rule, null, 2)}\n`);
  return file;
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

/** `rerail <args>` in `options.cwd`, which must exit 0; answers what it printed. */
async function ranOk(sandbox: Sandbox, args: string[], options: { cwd?: string }): Promise<string> {
  const ran = await sandbox.rerail(args, options);
  expect(ran.status, `rerail ${args.join(" ")}\n${ran.stdout}\n${ran.stderr}`).toBe(0);
  return ran.stdout;
}

/**
 * A person tests `draft` and adds its rule to the repository at `options.cwd` (the sandbox's repository by default), as
 * the installed candidate takes a new rule. From FIRST_CORE_WITH_RULE_MIGRATION: the draft's `rule` document is saved as
 * `.rerail/rules/<name>.json` and committed, so every checkout of the branch runs it (an uncommitted one runs only in
 * the checkout that holds it), and `rerail packs list` lists it among the repository's own rules. Before it: `rerail
 * rules add`.
 */
export async function addDraft(sandbox: Sandbox, draft: RuleDraft, options: { cwd?: string } = {}): Promise<void> {
  const draftFile = join(sandbox.root, `${nameOf(draft.rule.id)}.json`);
  writeFileSync(draftFile, JSON.stringify(draft, null, 2));
  await ranOk(sandbox, ["rules", "test", draftFile], options);
  if (!(await keepsNewRulesInTheRepository(sandbox))) {
    await ranOk(sandbox, ["rules", "add", draftFile], options);
    return;
  }
  const file = repositoryRuleFile(draft.rule.id);
  commitFiles(sandbox, { [file]: `${JSON.stringify(draft.rule, null, 2)}\n` }, `A rule of the repository's own: ${draft.rule.title}`, options.cwd);
  const listed = await ranOk(sandbox, ["packs", "list"], options);
  expect(listed, `rerail packs list, once ${file} is committed`).toContain(`${draft.rule.id} (code, ${draft.rule.mode})`);
}

/**
 * A person tests `rule`'s draft and adds it to the repository at `options.cwd` (the sandbox's repository by default), as
 * {@link addDraft} does, then approves it where the candidate asks.
 */
export async function addCreatedRule(sandbox: Sandbox, rule: CreatedRule, options: { cwd?: string } = {}): Promise<void> {
  await addDraft(sandbox, draftOf(rule), options);
  await approveWhereAsked(sandbox, rule, options);
}

/**
 * Puts the rule `document` among the rules kept on this computer (the library) and adds it to no repository, as a
 * release before FIRST_CORE_WITH_RULE_MIGRATION left a rule it created: `rerail rules import` of an export that holds
 * it, the one way from that release on that a new rule is kept on this computer.
 */
export async function importToLibrary(sandbox: Sandbox, document: RuleDraft["rule"]): Promise<void> {
  const now = Date.now();
  const dump = join(sandbox.root, `${nameOf(document.id)}-export.json`);
  writeFileSync(dump, JSON.stringify({
    version: 1,
    exportedAt: new Date(now).toISOString(),
    library: [{ kind: "code", rule: document, revision: 1, copiedFromRuleId: null, createdAt: now, updatedAt: now }],
    repositories: [],
  }, null, 2));
  try {
    await ranOk(sandbox, ["rules", "import", dump], {});
  } finally {
    rmSync(dump, { force: true });
  }
}

/**
 * A person keeps `rule` on this computer and adds it to the repository at `options.cwd` (the sandbox's repository by
 * default), then approves it where the candidate asks. Before FIRST_CORE_WITH_RULE_MIGRATION, `rerail rules add` of its
 * tested draft, as {@link addCreatedRule}. From it, `rerail rules add` takes only a rule already kept here, so the rule
 * is imported first ({@link importToLibrary}), and `rules add` of the tested draft then updates it and adds it to the
 * repository.
 */
export async function keepOnThisComputer(sandbox: Sandbox, rule: CreatedRule, options: { cwd?: string } = {}): Promise<void> {
  if (await keepsNewRulesInTheRepository(sandbox)) await importToLibrary(sandbox, draftOf(rule).rule);
  const draftFile = join(sandbox.root, `${nameOf(rule.id)}.json`);
  writeFileSync(draftFile, JSON.stringify(draftOf(rule), null, 2));
  for (const step of ["test", "add"]) await ranOk(sandbox, ["rules", step, draftFile], options);
  await approveWhereAsked(sandbox, rule, options);
}
