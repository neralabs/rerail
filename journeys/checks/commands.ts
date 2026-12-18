/**
 * The happy path of every CLI command the usage text documents (`.design-release-journeys.md`, "4b. Command happy
 * paths"): a check, not a flow. `commands.journey.ts` runs each `run` case in one started sandbox, in this order (a later
 * case may rely on an earlier one), and fails for a command with no case here, so a new command is covered or exempted
 * before it ships. A command one of the flows or another check already runs names that journey (`coveredBy`).
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { expect } from "vitest";
import { candidatePredatesApprovalRemoval } from "../support/approvals.js";
import { candidateCoreVersion, FIRST_CORE_ATTACHING_ON_ADD, predatesRelease } from "../support/candidate-features.js";
import { importToLibrary, keepsNewRulesInTheRepository, type RuleDraft } from "../support/created-rule.js";
import { daemonClient } from "../support/daemon-client.js";
import type { Sandbox } from "../support/sandbox.js";
import { scriptedSession } from "../support/scripted-agent.js";
import { suggestedPacks } from "../support/state-checks.js";

export type CommandCase =
  | {
    run: string[];
    status: number;
    /** What the person did before running the command, which its happy path needs. */
    before?: (sandbox: Sandbox) => Promise<void>;
    check?: (result: { stdout: string; stderr: string }, sandbox: Sandbox) => Promise<void>;
  }
  /** A journey that already runs the command: its id in `manifest.ts`. */
  | { coveredBy: string }
  | { exempt: string };

const INTERNAL = "internal testing, not part of the release";

/** The rule `rules test` and `rules add` read: a code rule, which needs no experimental switch. Written into the repository before the cases run. */
export const DRAFT_FILE = "journey-draft.json";
export const DRAFT_RULE_ID = "local:journey-no-old-tools-path";
export const DRAFT: RuleDraft = {
  kind: "code",
  rule: {
    format: "rerail.policy/v1",
    id: DRAFT_RULE_ID,
    revision: 1,
    mode: "steer",
    title: "tools/ is now scripts/",
    description: "Refer to scripts/ instead of the old tools/ folder, which was renamed.",
    scope: { include: ["**/*"], exclude: ["CHANGELOG.md"] },
    clauses: [
      {
        id: "old-path",
        forbid: { regex: { source: "file.content", pattern: "\\btools/" } },
        violation: { code: "OLD_TOOLS_PATH", anchor: "witness.span", message: "The tools/ folder is now scripts/: update this reference." },
      },
    ],
  },
  cases: {
    caught: [{ path: "Justfile", content: "lint:\n    node tools/lint.mjs\n" }],
    passed: [{ path: "Justfile", content: "lint:\n    node scripts/lint.mjs\n" }],
  },
};

/** The sessions `provenance dispatch` names: the one that started the other, and the one it started. */
const DISPATCHING_SESSION = "journey-dispatching";
const DISPATCHED_SESSION = "journey-dispatched";

/** The id of a rule `seed` adds, which `feedback` can name. */
const SEEDED_RULE_ID = "mock-no-console-log";

const parsed = (stdout: string): Record<string, unknown> => JSON.parse(stdout) as Record<string, unknown>;

export const COMMAND_CASES: Record<string, CommandCase> = {
  setup: { coveredBy: "first-day" },
  status: { coveredBy: "first-day" },
  version: { coveredBy: "first-day" },
  update: { coveredBy: "update-and-leave" },
  "update status": { coveredBy: "update-and-leave" },
  "update check": { coveredBy: "first-day" },
  migrate: { coveredBy: "update-and-leave" },
  "rules migrate": { coveredBy: "update-and-leave" },
  packs: { coveredBy: "published-packs" },
  "packs add": { coveredBy: "published-packs" },
  start: { coveredBy: "first-day" },
  stop: { coveredBy: "first-day" },
  state: { coveredBy: "first-day" },
  manage: { coveredBy: "first-day" },
  "show-me": { coveredBy: "first-day" },

  install: {
    run: ["install", "--remove", "--dry-run"],
    status: 0,
    check: async ({ stdout }, sandbox) => {
      expect(stdout).toContain("(dry run)");
      expect(stdout).toMatch(/^Would stop the Rerail daemon/mu);
      // A dry run removes nothing: Rerail is still on.
      expect((await sandbox.rerail(["state"])).stdout.trim()).toBe("started");
    },
  },
  "packs recommend": {
    run: ["packs", "recommend"],
    status: 0,
    check: async ({ stdout }, sandbox) => {
      const suggested = suggestedPacks(stdout);
      expect(suggested.size, stdout).toBeGreaterThan(0);
      if (predatesRelease(await candidateCoreVersion(sandbox), FIRST_CORE_ATTACHING_ON_ADD)) {
        expect(stdout).toMatch(/^Install them with: rerail packs add /mu);
        return;
      }
      // Set-up added every suggested pack to this repository: each line says so, and no command is left to run.
      expect(stdout.split(/\r?\n/u).filter((line) => line.endsWith(", added here)")), stdout).toHaveLength(suggested.size);
      expect(stdout).not.toMatch(/^(?:To turn on|Install with:|Then, to turn on) /mu);
    },
  },
  "packs calibrate": {
    run: ["packs", "calibrate", "--dry-run", "--json"],
    status: 0,
    check: async ({ stdout }) => {
      expect(parsed(stdout)).toMatchObject({ dryRun: true, changes: expect.any(Array) });
    },
  },
  "packs update": {
    run: ["packs", "update"],
    status: 0,
    check: async ({ stdout }) => {
      expect(stdout).toMatch(/rule packs/iu);
    },
  },
  "packs remove": {
    run: ["packs", "remove", "complexity"],
    status: 0,
    check: async ({ stdout }, sandbox) => {
      expect(stdout).not.toContain("complexity@");
      const list = await sandbox.rerail(["packs", "list"]);
      expect(list.status, list.stderr).toBe(0);
      expect(list.stdout).not.toContain("complexity@");
      expect(list.stdout).toContain("javascript@");
    },
  },
  "config check": {
    run: ["config", "check", "--json"],
    status: 0,
    check: async ({ stdout }) => {
      expect(parsed(stdout)).toMatchObject({ schema: "rerail.config/1", valid: true, ref: null, problems: [] });
    },
  },
  // The sandbox's repository has no .rerail/rerail.json: any core, on latest, and no packs.
  "config resolve": {
    run: ["config", "resolve", "--json"],
    status: 0,
    check: async ({ stdout }) => {
      expect(parsed(stdout)).toMatchObject({ schema: "rerail.resolve/1", channel: "latest", core: { range: null, version: expect.any(String) }, packs: [], problems: [] });
    },
  },
  "config install": {
    exempt: "downloads a whole Rerail release from npm into a folder: installing into a temporary prefix is checked in test/cli/config/config-cli.test.ts, and against npm in decision 0807's acceptance run",
  },
  // The sandbox's repository lists no packs, so there is nothing to move and nothing is written.
  "config migrate": {
    run: ["config", "migrate"],
    status: 0,
    check: async ({ stdout }) => {
      expect(stdout).toMatch(/^There is nothing to move: /u);
    },
  },
  "rules test": {
    run: ["rules", "test", DRAFT_FILE, "--json"],
    status: 0,
    check: async ({ stdout }) => {
      const report = parsed(stdout);
      expect(report).toMatchObject({ ok: true, valid: true });
      expect(report.cases).toEqual([expect.objectContaining({ expected: "caught", caught: true, ok: true }), expect.objectContaining({ expected: "passed", caught: false, ok: true })]);
    },
  },
  "rules add": {
    run: ["rules", "add", DRAFT_FILE],
    status: 0,
    // From FIRST_CORE_WITH_RULE_MIGRATION `rules add` takes no new rule (test/cli/rule-draft.test.ts checks its
    // refusal): it edits a rule kept on this computer, one an earlier release created, as `rules import` brings it.
    before: async (sandbox) => {
      if (await keepsNewRulesInTheRepository(sandbox)) await importToLibrary(sandbox, DRAFT.rule);
    },
    check: async ({ stdout }, sandbox) => {
      expect(stdout).toContain(`Added ${DRAFT_RULE_ID}`);
      // Nothing asks for an approval once the guard is removed: the rule is not left waiting for one.
      if (!(await candidatePredatesApprovalRemoval(sandbox))) expect(stdout).not.toMatch(/approv/iu);
    },
  },
  "rules show": {
    run: ["rules", "show", DRAFT_RULE_ID],
    status: 0,
    check: async ({ stdout }) => {
      expect(JSON.parse(stdout)).toMatchObject({ kind: "code", rule: { id: DRAFT_RULE_ID, title: "tools/ is now scripts/" } });
    },
  },
  "rules evidence": {
    run: ["rules", "evidence", "--json"],
    status: 0,
    check: async ({ stdout }) => {
      expect(parsed(stdout)).toMatchObject({ repository: { known: true }, corrections: expect.any(Array), steers: expect.any(Array) });
    },
  },
  seed: {
    run: ["seed"],
    status: 0,
    check: async ({ stdout }) => {
      expect(stdout).toMatch(/^Seeded .*rerail\.sqlite: \d+ code rules/u);
    },
  },
  feedback: {
    run: ["feedback", SEEDED_RULE_ID, "too noisy"],
    status: 0,
    check: async ({ stdout }) => {
      expect(stdout).toContain(`Rerail kept your note on ${SEEDED_RULE_ID}`);
    },
  },
  "feedback list": {
    run: ["feedback", "list", "--rule", SEEDED_RULE_ID],
    status: 0,
    check: async ({ stdout }) => {
      expect(stdout).toContain(SEEDED_RULE_ID);
      expect(stdout).toContain("too noisy");
    },
  },
  "rules export": {
    run: ["rules", "export", "--output", "journey-rules.json"],
    status: 0,
    check: async ({ stdout }, sandbox) => {
      expect(stdout).toMatch(/^Exported \d+ rules created by you/u);
      const exported = JSON.parse(readFileSync(join(sandbox.repo, "journey-rules.json"), "utf8")) as { rules?: unknown };
      expect(JSON.stringify(exported)).toContain(DRAFT_RULE_ID);
    },
  },
  "rules import": {
    run: ["rules", "import", "journey-rules.json"],
    status: 0,
    check: async ({ stdout }) => {
      expect(stdout).toMatch(/^Imported \d+ rules created by you/u);
    },
  },
  "rules move": {
    run: ["rules", "move", "--rule", DRAFT_RULE_ID, "--no-prompt"],
    status: 0,
    check: async ({ stdout }, sandbox) => {
      expect(stdout).toMatch(/^Wrote 1 custom rule to /mu);
      expect(stdout).toContain(DRAFT_RULE_ID);
      const moved = JSON.parse(readFileSync(join(sandbox.repo, ".rerail", "rules", "journey-no-old-tools-path.json"), "utf8")) as { id?: unknown };
      expect(moved.id).toBe(DRAFT_RULE_ID);
      const removed = await sandbox.rerail(["rules", "move", "--rule", DRAFT_RULE_ID, "--remove-local", "--force", "--no-prompt"]);
      expect(removed.status, `${removed.stdout}\n${removed.stderr}`).toBe(0);
      expect(removed.stdout).toMatch(/^Removed 1 local copy /mu);
    },
  },
  "support-bundle": {
    run: ["support-bundle", "--json", "--output", "journey-bundle.json"],
    status: 0,
    check: async ({ stdout }, sandbox) => {
      expect(parsed(stdout)).toMatchObject({ problems: [] });
      expect(JSON.parse(readFileSync(join(sandbox.repo, "journey-bundle.json"), "utf8"))).toBeTypeOf("object");
    },
  },
  session: {
    run: ["session", "claude-code", "journey-session"],
    status: 0,
    check: async ({ stdout }) => {
      expect(stdout).toContain("Rerail is on in this repo");
      expect(stdout).toContain("/rerail-manage");
    },
  },
  reset: {
    run: ["reset"],
    status: 0,
    check: async ({ stdout }) => {
      expect(stdout).toMatch(/^Removed the history of this repository/u);
    },
  },
  scrub: {
    run: ["scrub"],
    status: 0,
    check: async ({ stdout }) => {
      expect(stdout).toMatch(/^Scrubbed .*rerail\.sqlite/u);
    },
  },
  "provenance claim": {
    run: ["provenance", "claim", "--session", "journey-session", "src/journey-generated.ts"],
    status: 0,
    check: async ({ stdout }) => {
      expect(stdout).toContain("Recorded 1 file.");
    },
  },
  "provenance dispatch": {
    run: ["provenance", "dispatch", "--session", DISPATCHED_SESSION, "--by", DISPATCHING_SESSION],
    status: 0,
    // Two sessions the person's coding agent ran: one started the other.
    before: async (sandbox) => {
      for (const sessionId of [DISPATCHING_SESSION, DISPATCHED_SESSION]) {
        const session = scriptedSession(sandbox, "claude-code", sessionId);
        await session.start();
        await session.stop();
      }
    },
    check: async ({ stdout }, sandbox) => {
      expect(stdout).toContain(`Recorded who started ${DISPATCHED_SESSION}.`);
      const { session } = await daemonClient(sandbox).get<{ session: { dispatchedBy: unknown } }>(`/api/sessions/${DISPATCHED_SESSION}`);
      expect(session.dispatchedBy, `${DISPATCHED_SESSION}'s lineage`).toEqual({ sessionId: DISPATCHING_SESSION });
    },
  },
  // The daemon stops, then starts again: the last cases, since the rest need it running.
  "daemon stop": {
    run: ["daemon", "stop"],
    status: 0,
    check: async ({ stdout }) => {
      expect(stdout).toContain("Rerail daemon stopped.");
    },
  },
  "daemon start": {
    run: ["daemon", "start"],
    status: 0,
    check: async ({ stdout }, sandbox) => {
      expect(stdout).toMatch(/^Rerail daemon \S+ running at http:\/\/127\.0\.0\.1:\d+\//mu);
      expect((await sandbox.rerail(["status"])).stdout).toMatch(/daemon \S+ running/u);
    },
  },

  activate: { exempt: INTERNAL },
  "activation request": { exempt: INTERNAL },
  profile: { exempt: INTERNAL },
  events: { exempt: INTERNAL },
  scan: { coveredBy: "update-and-leave" },
  "scope delete": { exempt: INTERNAL },
  "scope retire-store": { exempt: INTERNAL },
  "scope stores": { exempt: INTERNAL },
  settings: { coveredBy: "api-routes" },
  "engine asm": { exempt: INTERNAL },
  "engine dump": { exempt: INTERNAL },
  "engine sql": { exempt: INTERNAL },
  "merge-assist": { exempt: INTERNAL },
  "merge-assist settings": { exempt: INTERNAL },
  "remote add": { exempt: INTERNAL },
  "remote exclude": { exempt: INTERNAL },
  "remote include": { exempt: INTERNAL },
  "remote list": { exempt: INTERNAL },
  "remote push": { exempt: INTERNAL },
  "remote remove": { exempt: INTERNAL },
  "remote status": { exempt: INTERNAL },
};

/** The keys with a `run` case, in the order they run. */
export function runCommands(): string[] {
  return Object.entries(COMMAND_CASES).filter(([, each]) => "run" in each).map(([key]) => key);
}
