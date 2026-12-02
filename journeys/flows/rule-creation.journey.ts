/**
 * F4 and F6, rule creation (`.design-release-journeys.md`, "5. Hand-written flows"). In a new React and TypeScript
 * repository with the candidate set up, a rule is created in each format `rerail rules add` names in its usage line
 * (a JSON draft and a `.rerail` file), once by a person and once by a coding agent. Each is tested, added, shown, and
 * listed on the dashboard's Created by you page, and a scripted Claude Code session that breaks it is steered at once and
 * not by its fix. Nothing asks for an approval at any point: the API, the CLI, the steer and the dashboard say none.
 *
 * Only the session's own (ongoing) findings count: a scan runs in Log and never steers. A candidate that predates the
 * approval guard's removal still holds a created rule in Log until a person approves it, so the steering and approval
 * checks are skipped for it, with the reason; the rest holds on every candidate.
 */
import { realpathSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { expect as expectPage } from "@playwright/test";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import { APPROVAL_GUARD_SKIP_REASON, assertNothingAsksForApproval, candidatePredatesApprovalRemoval, skippedPart } from "../support/approvals.js";
import { auditSettled } from "../support/audit.js";
import { CORE_PACKAGE } from "../support/candidate-set.js";
import { daemonClient } from "../support/daemon-client.js";
import { openDashboard } from "../support/dashboard.js";
import { setUpRerail } from "../support/install.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Actor, type Sandbox } from "../support/sandbox.js";
import { scriptedSession } from "../support/scripted-agent.js";

/** npx downloads core and its engine package. */
const SETUP_TIMEOUT_MS = 1_200_000;

type Format = "json" | "rerail";
type Who = "person" | "agent";

/** The formats a rule can be written in, by the file extension `rules add`'s usage line names its argument with. */
const FORMATS: Format[] = ["json", "rerail"];

/** The formats the installed candidate's usage line names for `rules add`, as in `rerail rules add <draft.json | rule.rerail>`. */
async function formatsNamedByUsage(sandbox: Sandbox): Promise<Format[]> {
  const usage = await sandbox.rerail(["help"]);
  expect(usage.status, `${usage.stdout}\n${usage.stderr}`).toBe(0);
  const named = /^\s*rerail rules add (.+?)(?: \[|$)/mu.exec(usage.stdout)?.[1] ?? "";
  const formats = FORMATS.filter((format) => new RegExp(`\\.${format}\\b`, "u").test(named));
  expect(formats, `the formats in rules add's usage line: ${named}`).toContain("json");
  return formats;
}
const WHO: Who[] = ["person", "agent"];

/** One rule, in one format, created by one actor. Its marker, a call to a function nothing else calls, is the one thing it forbids. */
function ruleOf(format: Format, who: Who): { id: string; marker: string; file: string; text: string } {
  const id = `local:journey-create-${format}-${who}`;
  const marker = `legacy${format === "json" ? "Json" : "Rerail"}${who === "person" ? "Person" : "Agent"}`;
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
    return { id, marker, file: `${id.slice("local:".length)}.json`, text: JSON.stringify(draft, null, 2) };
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
  return { id, marker, file: `${id.slice("local:".length)}.rerail`, text };
}

describe("rule creation on the candidate", () => {
  let sandbox: Sandbox | undefined;
  let repositoryKey = "";
  let predates = false;
  let failed = false;

  const installed = (): Sandbox => {
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };

  beforeAll(async () => {
    // Failed until set-up finishes: a set-up that throws, or that the hook's timeout cuts short, keeps the sandbox.
    failed = true;
    const candidate = await journeyCandidate();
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

  afterAll(async () => {
    if (sandbox === undefined) return;
    await sandbox.rerail(["daemon", "stop"]);
    if (failed) console.error(`rule-creation failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 120_000);

  const cases = FORMATS.flatMap((format) => WHO.map((who) => ({ format, who })));
  for (const { format, who } of cases) it(`a ${format} rule created by ${who === "person" ? "a person" : "an agent"} steers at once, is shown and is listed, and nothing asks for an approval`, async (context) => {
    const rerail = installed();
    if (!(await formatsNamedByUsage(rerail)).includes(format)) context.skip(`the candidate's rules add usage line does not name ${format}`);
    const { id, marker, file, text } = ruleOf(format, who);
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
      await ran(["rules", "test", draft]);
      await ran(["rules", "add", draft]);
      expect(await ran(["rules", "show", id]), "rules show").toContain(id);

      // The rule is on in the checkout, and in Steer at once where nothing holds it in Log.
      const { rules } = await api.get<{ rules: Array<{ rule: { id: string }; on: boolean; mode: string }> }>("/api/repository/rules", { repository: repositoryKey, checkout });
      const listed = rules.find((each) => each.rule.id === id);
      expect(listed, `${id} in /api/repository/rules`).toMatchObject({ on: true });
      if (predates) await skippedPart(context, `${id} steers at once`, APPROVAL_GUARD_SKIP_REASON);
      else expect(listed, id).toMatchObject({ mode: "steer" });
      expect((await api.get<{ rules: Array<{ rule?: { id: string }; id?: string }> }>("/api/library-rules")).rules.map((each) => each.rule?.id ?? each.id), "the library").toContain(id);

      // A session that breaks it is steered by it, and the fix is not.
      if (!predates) {
        const broken = await session.write(`src/${marker}.ts`, `${marker}();\n`);
        expect(broken.steered, `${id} steers the session that breaks it:\n${broken.output}`).toBe(true);
        expect(broken.output).toContain(id);
        await auditSettled(api, sessionId);
        const own = await api.get<{ violations: Array<{ logged: boolean }> }>("/api/violations", { sessionId, ruleId: id, since: "0", limit: "200" });
        expect(own.violations.map((violation) => violation.logged), "the session's own findings of the rule, steered").toEqual([false]);
        const fixed = await session.write(`src/${marker}.ts`, "current();\n");
        expect(fixed.steered, fixed.output).toBe(false);
      }

      // The dashboard's Created by you page lists it. Where the Overview says which rules changed, it names it too.
      const dashboard = await openDashboard(rerail, `/?repository=${encodeURIComponent(repositoryKey)}&checkout=${encodeURIComponent(checkout)}#created`);
      try {
        const { page } = dashboard;
        await expectPage(page.locator(`#content .row[data-i="${id}"]`)).toHaveCount(1);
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
});
