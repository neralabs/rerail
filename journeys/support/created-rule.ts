/**
 * A rule a person creates for a journey: a code rule that forbids one call, written as a JSON draft and tested as
 * `docs/writing-rules.md` has a person do ("Testing a draft"). From FIRST_CORE_NEW_RULES_IN_REPO a new rule lives in the
 * repository: the person writes the draft's rule document as a file in the checkout's `.rerail/rules/`, and `rules add`
 * refuses a new rule. An older candidate adds it to the library on this computer with `rules add`. A candidate that
 * predates the approval guard's removal holds a created rule in Log until a person approves it, so a rule that steers
 * is approved there, as a person on that release would; each decision is the candidate's version alone
 * (`candidate-features.ts`, `approvals.ts`).
 */
import { mkdirSync, realpathSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { expect, vi } from "vitest";
import { candidatePredatesApprovalRemoval } from "./approvals.js";
import { candidateCoreVersion, FIRST_CORE_NEW_RULES_IN_REPO, predatesRelease } from "./candidate-features.js";
import { daemonClient } from "./daemon-client.js";
import type { Sandbox } from "./sandbox.js";
import { gitAsPerson } from "./situations.js";

/** How long the daemon may take to list a rule file a person wrote in `.rerail/rules/`. */
const LISTED_WITHIN_MS = 30_000;

export interface CreatedRule {
  /** The rule's id, `local:<name>`. */
  id: string;
  /** The call the rule forbids: a file that calls `<marker>()` breaks it. */
  marker: string;
  mode: "log" | "steer";
}

/** The draft of `rule`: forbids a call of its marker in `src/**\/*.ts`, with a case it catches and a case it passes. */
export function draftOf(rule: CreatedRule) {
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
 * The name of `rule`'s file in a repository's `.rerail/rules/`, slugged as `rerail rules move` names one
 * (`ruleFilenameSlug` in `src/engine/catalog/migration/rule-migration.ts`): without `local:`, in lower case, every run
 * of other characters than `a-z`, `0-9` and `-` one `-`.
 */
export function ruleFileName(rule: Pick<CreatedRule, "id">): string {
  const slug = rule.id.replace(/^local:/iu, "").toLowerCase().replace(/[^a-z0-9-]+/gu, "-").replace(/^-+|-+$/gu, "");
  return `${slug === "" ? "rule" : slug}.json`;
}

/**
 * Writes `rule`'s document (the draft's `rule`, not the draft) as `.rerail/rules/<name>.json` in the checkout at
 * `checkout`, as a person does (`docs/writing-rules.md`), and commits nothing. Answers the file's path relative to the
 * checkout.
 */
export function writeRuleFile(checkout: string, rule: CreatedRule): string {
  const { rule: document } = draftOf(rule);
  const file = join(".rerail", "rules", ruleFileName(rule));
  mkdirSync(join(checkout, ".rerail", "rules"), { recursive: true });
  writeFileSync(join(checkout, file), `${JSON.stringify(document, null, 2)}\n`);
  return file;
}

/** Whether the candidate installed in the sandbox keeps a new rule in the repository's `.rerail/rules/`, refusing it in `rules add`. */
export async function candidateKeepsNewRulesInRepo(sandbox: Pick<Sandbox, "rerail">): Promise<boolean> {
  return !predatesRelease(await candidateCoreVersion(sandbox), FIRST_CORE_NEW_RULES_IN_REPO);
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
 * A person tests `rule`'s draft and creates it for the repository at `options.cwd` (the sandbox's repository by
 * default). From FIRST_CORE_NEW_RULES_IN_REPO the person writes it in the checkout's `.rerail/rules/` ({@link
 * writeRuleFile}), commits it with `options.commit` (for a journey whose other worktrees or branches must hold it too, as
 * a library rule ran in every checkout) and else leaves it uncommitted, and the daemon lists it there, on and in its
 * mode. `options.commit` needs the person's Git identity (`useGitIdentity`). An older candidate adds it with `rules add`,
 * which keeps it on this computer, and the person approves it where the candidate asks.
 */
export async function addCreatedRule(sandbox: Sandbox, rule: CreatedRule, options: { cwd?: string; commit?: boolean } = {}): Promise<void> {
  const draft = join(sandbox.root, `${rule.id.slice("local:".length)}.json`);
  writeFileSync(draft, JSON.stringify(draftOf(rule), null, 2));
  const inRepo = await candidateKeepsNewRulesInRepo(sandbox);
  for (const step of inRepo ? ["test"] : ["test", "add"]) {
    const ran = await sandbox.rerail(["rules", step, draft], options);
    expect(ran.status, `rerail rules ${step} ${draft}\n${ran.stdout}\n${ran.stderr}`).toBe(0);
  }
  if (!inRepo) {
    await approveWhereAsked(sandbox, rule, options);
    return;
  }
  const checkout = options.cwd ?? sandbox.repo;
  const file = writeRuleFile(checkout, rule);
  if (options.commit === true) {
    gitAsPerson(sandbox, ["add", "--", file], checkout);
    gitAsPerson(sandbox, ["commit", "-q", "-m", `The rule ${rule.id}`], checkout);
  }
  await vi.waitFor(async () => {
    const { rules } = await daemonClient(sandbox).get<{ rules: Array<{ rule: { id: string }; on: boolean; mode: string }> }>("/api/repository/rules", { checkout: realpathSync(checkout) });
    const listed = rules.find((each) => each.rule.id === rule.id);
    expect(listed === undefined ? undefined : { on: listed.on, mode: listed.mode }, `${rule.id}, written in ${join(checkout, file)}, as the daemon lists it`).toEqual({ on: true, mode: rule.mode });
  }, { timeout: LISTED_WITHIN_MS, interval: 250 });
}
