/**
 * F4 and F6, rule creation (`.design-release-journeys.md`, "5. Hand-written flows"). In a new React and TypeScript
 * repository with the candidate set up, a rule is created in each format a rule is written in (a JSON draft, and from
 * FIRST_CORE_ADDING_RERAIL_RULES a `.rerail` file), once by a person and once by a coding agent. Each is tested, added,
 * shown, and listed on the dashboard's custom rules page (Created by you), and a scripted Claude Code session that
 * breaks it is steered at once and not by its fix. Nothing asks for an approval at any point: the API, the CLI, the
 * steer and the dashboard say none.
 *
 * How a rule is added is decided by the candidate's version (`keepsNewRulesInTheRepository`). Before
 * FIRST_CORE_WITH_RULE_MIGRATION, `rerail rules add` keeps it on this computer. From it, the rule is a file in the
 * repository's `.rerail/rules/` (`docs/writing-rules.md`, "A repository's own rules"), saved by the person or written by
 * the agent's session, uncommitted, so it runs in this checkout; `rerail packs list` lists it there, and `rerail rules
 * add` refuses a new rule, naming the file it goes in.
 *
 * From FIRST_CORE_READING_RERAIL_FILES_IN_A_CHILD_PROCESS until FIRST_CORE_LISTING_RERAIL_RULES_WHEN_ADDED a `.rerail`
 * rule is listed a second or two after `rules add` returns (#1440). On such a candidate the `.rerail` cases wait for the
 * listing, so the rest of each still runs, and the check that the rule is listed when `rules add` returns is skipped.
 *
 * Only the session's own (ongoing) findings count: a scan runs in Log and never steers. A candidate that predates the
 * approval guard's removal still holds a created rule in Log until a person approves it, so the steering and approval
 * checks are skipped for it, with the reason; the rest holds on every candidate.
 */
import { mkdirSync, realpathSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { expect as expectPage } from "@playwright/test";
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { APPROVAL_GUARD_SKIP_REASON, assertNothingAsksForApproval, candidatePredatesApprovalRemoval, skippedPart } from "../support/approvals.js";
import { auditSettled } from "../support/audit.js";
import { FIRST_CORE_ADDING_RERAIL_RULES, FIRST_CORE_LISTING_RERAIL_RULES_WHEN_ADDED, FIRST_CORE_READING_RERAIL_FILES_IN_A_CHILD_PROCESS, FIRST_CORE_WITH_RULE_MIGRATION, predatesRelease } from "../support/candidate-features.js";
import { CORE_PACKAGE } from "../support/candidate-set.js";
import { keepsNewRulesInTheRepository } from "../support/created-rule.js";
import { daemonClient } from "../support/daemon-client.js";
import { openDashboard } from "../support/dashboard.js";
import { setUpRerail } from "../support/install.js";
import { sandboxReview } from "../review/sandbox-review.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Actor, type Sandbox } from "../support/sandbox.js";
import { scriptedSession, steerFor } from "../support/scripted-agent.js";

/** npx downloads core and its engine package. */
const SETUP_TIMEOUT_MS = 1_200_000;

/**
 * How long a `.rerail` rule may take to be listed after `rules add` returns, on a candidate that lists it late (#1440):
 * its file is read in a child process, in 0.4 s and 2.2 s on an idle machine.
 */
const RERAIL_RULE_LISTED_WITHIN_MS = 30_000;

type Format = "json" | "rerail";
type Who = "person" | "agent";

/** The formats a rule can be written in, by its file's extension. */
const FORMATS: Format[] = ["json", "rerail"];

/**
 * Why the candidate's `rules add` takes no rule in `format`, or undefined when it does. Decided by its version, never
 * by what it prints: a candidate that drops a format it shipped fails rather than skips.
 */
async function formatNotTaken(format: Format): Promise<string | undefined> {
  if (format !== "rerail" || !predatesRelease((await journeyCandidate()).core, FIRST_CORE_ADDING_RERAIL_RULES)) return undefined;
  return `rules add takes a .rerail rule from core ${FIRST_CORE_ADDING_RERAIL_RULES}`;
}
const WHO: Who[] = ["person", "agent"];

/**
 * Whether the candidate reads a `.rerail` rule's file after `rules add` has returned, so lists the rule late (#1440).
 * Decided by its version, as {@link formatNotTaken} is.
 */
async function listsRerailRulesLate(): Promise<boolean> {
  const { core } = await journeyCandidate();
  return !predatesRelease(core, FIRST_CORE_READING_RERAIL_FILES_IN_A_CHILD_PROCESS) && predatesRelease(core, FIRST_CORE_LISTING_RERAIL_RULES_WHEN_ADDED);
}

/**
 * One rule, in one format, named for the actor that creates it or the check it is for. Its marker, a call to a function
 * nothing else calls, is the one thing it forbids.
 */
function ruleOf(format: Format, name: string): { id: string; marker: string; file: string; text: string; saved: string } {
  const id = `local:journey-create-${format}-${name}`;
  const marker = `legacy${format === "json" ? "Json" : "Rerail"}${name.charAt(0).toUpperCase()}${name.slice(1)}`;
  const description = `Do not call ${marker}(): it is gone.`;
  if (format === "json") {
    const draft = {
      kind: "code",
      rule: {
        format: "rerail.policy/v1",
        id,
        revision: 1,
        mode: "steer",
        title: `No ${marker} call`,
        description,
        scope: { include: ["src/**/*.ts"], exclude: [] },
        clauses: [
          {
            id: "legacy-call",
            forbid: { regex: { source: "file.content", pattern: `\\b${marker}\\(` } },
            violation: { code: "LEGACY_CALL", anchor: "witness.span", message: description },
          },
        ],
      },
      cases: {
        caught: [{ path: "src/a.ts", content: `${marker}();\n` }],
        passed: [{ path: "src/a.ts", content: "current();\n" }],
      },
    };
    return { id, marker, file: `${id.slice("local:".length)}.json`, text: JSON.stringify(draft, null, 2), saved: `${JSON.stringify(draft.rule, null, 2)}\n` };
  }
  const text = [
    `.policy "${id}" revision 1`,
    `.description "${description}"`,
    ".language typescript",
    ".mode steer",
    '.scope include "src/**/*.ts"',
    '.violation LegacyCall(at: node) code "LEGACY_CALL" "' + description + '"',
    `LegacyCall(c) :- kind(c, "call_expression"), field(c, "function", f), text(f, "${marker}").`,
    ".test legacy_call_is_reported",
    '    .fixture "src/a.ts" ```',
    `        ${marker}();`,
    "        ```",
    '    .expect LEGACY_CALL at "src/a.ts":1',
    ".end",
    "",
  ].join("\n");
  return { id, marker, file: `${id.slice("local:".length)}.rerail`, text, saved: text };
}

describe("rule creation on the candidate", () => {
  let sandbox: Sandbox | undefined;
  let repositoryKey = "";
  let predates = false;
  let core = "";
  let failed = false;

  const installed = (): Sandbox => {
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };
  /** The journey review shows a person's `.rerail` rule; the other cases run its steps unrecorded. */
  const reviews = {
    recorded: sandboxReview("rule-creation", () => installed(), () => core),
    unrecorded: sandboxReview("rule-creation", () => installed(), () => core, { record: false }),
  };
  const reviewOf = (format: Format, who: Who) => (format === "rerail" && who === "person" ? reviews.recorded : reviews.unrecorded);

  beforeAll(async () => {
    // Failed until set-up finishes: a set-up that throws, or that the hook's timeout cuts short, keeps the sandbox.
    failed = true;
    const candidate = await journeyCandidate();
    core = candidate.core;
    sandbox = await createSandbox({ name: "rule-creation" });
    sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    await setUpRerail(sandbox, { version: candidate.core, agents: ["claude-code"] });
    predates = await candidatePredatesApprovalRemoval(sandbox);
    const { repositories } = await daemonClient(sandbox).get<{ repositories: Array<{ repositoryKey: string }> }>("/api/repositories");
    expect(repositories).toHaveLength(1);
    repositoryKey = repositories[0]!.repositoryKey;
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  /** The rule `id` as the repository lists it for the checkout, or undefined while it is not listed. */
  const listedRule = async (id: string): Promise<{ on: boolean; mode: string; source: { kind: string; id: string } } | undefined> => {
    const rerail = installed();
    const { rules } = await daemonClient(rerail).get<{ rules: Array<{ rule: { id: string }; on: boolean; mode: string; source: { kind: string; id: string } }> }>("/api/repository/rules", { repository: repositoryKey, checkout: realpathSync(rerail.repo) });
    return rules.find((each) => each.rule.id === id);
  };

  /** Waits until the repository lists the `.rerail` rule `id`, which `rules add` returned before (#1440). */
  const rerailRuleListed = async (id: string): Promise<void> => {
    await vi.waitFor(async () => {
      if ((await listedRule(id)) === undefined) throw new Error(`${id} is not in /api/repository/rules ${RERAIL_RULE_LISTED_WITHIN_MS / 1000} s after rules add returned`);
    }, { timeout: RERAIL_RULE_LISTED_WITHIN_MS, interval: 100 });
  };

  afterAll(async () => {
    if (sandbox === undefined) return;
    await sandbox.rerail(["daemon", "stop"]);
    if (failed) console.error(`rule-creation failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 120_000);

  /**
   * The rule `id` as the repository lists it after `rules add`. A `.rerail` rule is waited for where the candidate lists
   * it late (#1440).
   */
  const listedAfterAdd = async (format: Format, id: string): Promise<{ on: boolean; mode: string; source: { kind: string; id: string } } | undefined> => {
    if (format === "rerail" && (await listsRerailRulesLate())) await rerailRuleListed(id);
    return await listedRule(id);
  };

  const cases = FORMATS.flatMap((format) => WHO.map((who) => ({ format, who })));
  for (const { format, who } of cases) it(`a ${format} rule created by ${who === "person" ? "a person" : "an agent"} steers at once, is shown and is listed, and nothing asks for an approval`, async (context) => {
    const rerail = installed();
    const notTaken = await formatNotTaken(format);
    if (notTaken !== undefined) context.skip(notTaken);
    const { id, marker, file, text, saved } = ruleOf(format, who);
    const inRepository = await keepsNewRulesInTheRepository(rerail);
    const review = reviewOf(format, who);
    const sessionId = `rule-creation-${format}-${who}`;
    const actor: Actor = who === "person" ? "person" : { agent: "claude-code", sessionId };
    const api = daemonClient(rerail);
    const checkout = realpathSync(rerail.repo);
    const ran = async (args: string[]): Promise<string> => {
      const result = await rerail.rerail(args, { actor });
      expect(result.status, `rerail ${args.join(" ")}\n${result.stdout}\n${result.stderr}`).toBe(0);
      return result.stdout;
    };

    // The coding agent's session is open when the rule is created, as when a person asks for a rule mid-session.
    const session = scriptedSession(rerail, "claude-code", sessionId);
    await session.start();
    try {
      const draft = join(rerail.root, file);
      writeFileSync(draft, text);
      await review.step("test", async (step) => step.text(await step.typed(() => ran(["rules", "test", draft]))));
      await review.step("add", async (step) => {
        if (!inRepository) {
          step.text(await step.typed(() => ran(["rules", "add", draft])));
          if (format === "rerail" && (await listsRerailRulesLate())) step.knownBug(1440);
          return;
        }
        // The rule's file in the repository's `.rerail/rules/`: the draft's `rule` for a JSON rule, the file itself for a
        // `.rerail` one. The person saves it; the agent writes it with its edit tool, which Rerail checks like any edit.
        const ruleFile = `.rerail/rules/${file}`;
        if (who === "person") {
          mkdirSync(dirname(join(rerail.repo, ruleFile)), { recursive: true });
          writeFileSync(join(rerail.repo, ruleFile), saved);
        } else {
          const written = await session.write(ruleFile, saved);
          expect(written.steers, `the agent's write of ${ruleFile}:\n${written.output}`).toEqual([]);
        }
        const loaded = await step.typed(() => ran(["packs", "list"]));
        step.text(loaded);
        expect(loaded, "rerail packs list, among the repository's own rules").toContain(`${id} (`);
      });
      await review.step("show", async (step) => {
        const shown = await step.typed(() => ran(["rules", "show", id]));
        step.text(shown);
        expect(shown, "rules show").toContain(id);
      });

      // The rule is on in the checkout, and in Steer at once where nothing holds it in Log.
      const listed = await listedAfterAdd(format, id);
      expect(listed, `${id} in /api/repository/rules`).toMatchObject({ on: true });
      if (predates) await skippedPart(context, `${id} steers at once`, APPROVAL_GUARD_SKIP_REASON);
      else expect(listed, id).toMatchObject({ mode: "steer" });
      // Where the rule is kept: the repository's own rules (the `worktree` pack), or the rules kept on this computer.
      if (inRepository) expect(listed!.source, `where ${id} comes from`).toMatchObject({ kind: "pack", id: "worktree" });
      else expect((await api.get<{ rules: Array<{ rule?: { id: string }; id?: string }> }>("/api/library-rules")).rules.map((each) => each.rule?.id ?? each.id), "the library").toContain(id);

      // A session that breaks it is steered by it, and the fix is not.
      if (!predates) {
        await review.step("broken", async (step) => {
          const broken = await step.agentCall(session, () => session.write(`src/${marker}.ts`, `${marker}();\n`));
          expect(steerFor(`src/${marker}.ts`, broken), `${id} steers the session that breaks it:\n${broken.output}`).toBeDefined();
          expect(broken.output).toContain(id);
        });
        await auditSettled(api, sessionId);
        const own = await api.get<{ violations: Array<{ logged: boolean }> }>("/api/violations", { sessionId, ruleId: id, since: "0", limit: "200" });
        expect(own.violations.map((violation) => violation.logged), "the session's own findings of the rule, steered").toEqual([false]);
        await review.step("fixed", async (step) => {
          const fixed = await step.agentCall(session, () => session.write(`src/${marker}.ts`, "current();\n"));
          expect(fixed.steers, fixed.output).toEqual([]);
        });
      }

      // The dashboard's Created by you page lists it. Where the Overview says which rules changed, it names it too.
      const dashboard = await openDashboard(rerail, `/?repository=${encodeURIComponent(repositoryKey)}&checkout=${encodeURIComponent(checkout)}#created`);
      try {
        const { page } = dashboard;
        await review.step("created-page", async (step) => {
          const row = page.locator(`#content .row[data-i="${id}"]`);
          await expectPage(row).toHaveCount(1);
          step.acted(Date.now() - dashboard.openedAt);
          await step.screenshot(page, [{ locator: row, label: "The rule, as added" }]);
        });
        await page.evaluate(() => { location.hash = "overview"; });
        await expectPage(page.locator("#content .rollhead h2")).toHaveText("Overview");
        const changed = page.locator("#content").filter({ hasText: "Your rules changed" });
        if ((await changed.count()) > 0) await expectPage(changed).toContainText(id);
      } finally {
        await dashboard.close();
      }

      await assertNothingAsksForApproval(rerail, sessionId, context);
    } finally {
      await session.stop();
    }
  }, 900_000);

  // `rules add` prints that it added the rule and exits 0, and the repository lists the rule by then. A candidate from
  // FIRST_CORE_READING_RERAIL_FILES_IN_A_CHILD_PROCESS until FIRST_CORE_LISTING_RERAIL_RULES_WHEN_ADDED left it out of its
  // rules for a second or two after, reported `unavailable`, as `missing`, while a child process read its file (#1440).
  it("lists a .rerail rule when `rules add` returns (#1440)", async (context) => {
    if (await keepsNewRulesInTheRepository(installed())) context.skip(`the candidate (${(await journeyCandidate()).core}) takes no new rule with rules add (from ${FIRST_CORE_WITH_RULE_MIGRATION}); the cases above check that a rule saved in .rerail/rules/ is listed at once`);
    if (await listsRerailRulesLate()) context.skip(`the candidate (${(await journeyCandidate()).core}) lists a .rerail rule a second or two after rules add returns (#1440, fixed in ${FIRST_CORE_LISTING_RERAIL_RULES_WHEN_ADDED})`);
    const rerail = installed();
    const { id, file, text } = ruleOf("rerail", "listed");
    const draft = join(rerail.root, file);
    writeFileSync(draft, text);
    const added = await rerail.rerail(["rules", "add", draft]);
    const whenAdded = await listedRule(id);
    expect(added.status, `rerail rules add\n${added.stdout}\n${added.stderr}`).toBe(0);
    expect(whenAdded, `${id} in /api/repository/rules when rules add returned`).toMatchObject({ on: true });
  }, 300_000);

  // From FIRST_CORE_WITH_RULE_MIGRATION, `rules add` keeps no new rule on this computer: it refuses it, names the file in
  // the repository's `.rerail/rules/` that it goes in, and adds nothing.
  for (const format of FORMATS) it(`\`rules add\` refuses a new ${format} rule and names the file in .rerail/rules/ it goes in`, async (context) => {
    const rerail = installed();
    if (!(await keepsNewRulesInTheRepository(rerail))) context.skip(`the candidate (${(await journeyCandidate()).core}) adds a new rule with rules add (until ${FIRST_CORE_WITH_RULE_MIGRATION})`);
    const { id, file, text } = ruleOf(format, "refused");
    const draft = join(rerail.root, file);
    writeFileSync(draft, text);
    const refused = await rerail.rerail(["rules", "add", draft]);
    expect(refused.status, `rerail rules add ${draft}\n${refused.stdout}\n${refused.stderr}`).not.toBe(0);
    expect(`${refused.stdout}${refused.stderr}`, "where rules add says the rule goes").toMatch(new RegExp(`\\.rerail/rules/[^\\s]+\\.${format}\\b`, "u"));
    expect(await listedRule(id), `${id} in /api/repository/rules after the refusal`).toBeUndefined();
    const { rules } = await daemonClient(rerail).get<{ rules: Array<{ rule?: { id: string }; id?: string }> }>("/api/library-rules");
    expect(rules.map((each) => each.rule?.id ?? each.id), "the library after the refusal").not.toContain(id);
  }, 300_000);
});
