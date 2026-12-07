/**
 * Scripted slash commands (`.design-release-journeys.md`, "4b. Command happy paths"). Set-up registers a file for each
 * of the ten `RERAIL_COMMANDS` in every coding agent (`/rerail-stop` in Claude Code and Cursor, `$rerail-stop` in Codex).
 * For each host this reads the installed file, checks it tells the agent to run the command's CLI form, runs that form
 * as the agent does (its session variable set), and asserts the effect: stop and start change `rerail state`; manage
 * prints a link that answers 200; show-me steers, records the steer and cleans up after itself; help and the bare
 * command list every command with the host's sigil; update checks for an update. A command is checked only when the
 * candidate's set-up registered its file: one main has and the candidate lacks is skipped as not in its version,
 * unless today's `latest` had it, which fails as a regression (`inventories.ts`).
 */
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import { auditSettled } from "../support/audit.js";
import { candidateSlashCommands, notShippedReason } from "../support/inventories.js";
import { CORE_PACKAGE } from "../support/candidate-set.js";
import { installedInvocations } from "../support/command-files.js";
import { daemonClient } from "../support/daemon-client.js";
import { setUpRerail } from "../support/install.js";
import { slashCommands } from "../support/inventories.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Sandbox } from "../support/sandbox.js";
import { scriptedSession, steerFor, type Host, type ScriptedSession } from "../support/scripted-agent.js";
import { expectDashboardLinkAnswers, expectDemoSteeredOnce, expectDryRunRemovedNothing, expectListsEveryCommand, expectUpdateChecked, gitPorcelain, rerailState, type Sigil } from "../support/state-checks.js";

const HOSTS: Array<{ host: Host; sigil: Sigil }> = [
  { host: "claude-code", sigil: "/" },
  { host: "cursor", sigil: "/" },
  { host: "codex", sigil: "$" },
];
/** npx downloads core and its engine package. */
const SETUP_TIMEOUT_MS = 1_200_000;

type Result = { stdout: string; stderr: string; status: number };

describe.each(HOSTS)("slash commands in $host", ({ host, sigil }) => {
  const sessionId = `slash-${host}`;
  let sandbox: Sandbox | undefined;
  let session: ScriptedSession | undefined;
  let failed = false;
  /** The candidate's core version, and the slash commands its set-up registered for the host. */
  let version = "";
  let shipped: string[] = [];

  const installed = (): Sandbox => {
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };
  /** The launcher command lines of the host's file for `/<name>`. */
  const forms = (name: string): string[][] => installedInvocations(installed().home, host, name, sessionId);
  /** Runs the file's command line that starts with `prefix`, as the coding agent does. */
  const run = async (name: string, prefix: string[]): Promise<Result> => {
    const form = forms(name).find((args) => prefix.every((word, index) => args[index] === word));
    expect(form, `${sigil}${name} in ${host} runs rerail ${prefix.join(" ")}`).toBeDefined();
    return installed().rerail(form!, { actor: { agent: host, sessionId } });
  };
  const ok = (result: Result): Result => {
    expect(result.status, `${result.stdout}\n${result.stderr}`).toBe(0);
    return result;
  };
  /** Skips the test when the candidate registered no `/<name>` and today's `latest` had none either; fails when it had. */
  const requireShipped = async (context: { skip: (note?: string) => never }, ...names: string[]): Promise<void> => {
    for (const name of names) if (!shipped.includes(name)) context.skip(await notShippedReason("slash command", name, version));
  };

  beforeAll(async () => {
    // Failed until set-up finishes: a set-up that throws, or that the hook's timeout cuts short, keeps the sandbox.
    failed = true;
    const candidate = await journeyCandidate();
    sandbox = await createSandbox({ name: `slash-${host}` });
    sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    await setUpRerail(sandbox, { version: candidate.core, agents: [host] });
    version = candidate.core;
    shipped = candidateSlashCommands(sandbox, host);
    session = scriptedSession(sandbox, host, sessionId);
    await session.start();
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    if (sandbox === undefined) return;
    await session?.stop().catch(() => undefined);
    await sandbox.rerail(["daemon", "stop"]);
    if (failed) console.error(`slash commands in ${host} failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 120_000);

  for (const name of slashCommands()) {
    it(`registers a file for ${sigil}${name}`, async (context) => {
      await requireShipped(context, name);
      expect(() => forms(name), name).not.toThrow();
    });
  }

  for (const name of ["rerail", "rerail-help"] as const) {
    it(`${sigil}${name} prints every command with the host's sigil`, async (context) => {
      await requireShipped(context, name);
      expectListsEveryCommand(ok(await run(name, ["session"])).stdout, sigil, shipped);
    });
  }

  it(`${sigil}rerail-manage prints a dashboard link that answers 200`, async (context) => {
    await requireShipped(context, "rerail-manage");
    await expectDashboardLinkAnswers(ok(await run("rerail-manage", ["manage"])).stdout);
  });

  it(`${sigil}rerail-show-me steers, records the steer, and cleans up`, async (context) => {
    await requireShipped(context, "rerail-show-me");
    const before = gitPorcelain(installed());
    const demo = JSON.parse(ok(await run("rerail-show-me", ["show-me", "--json"])).stdout) as { ruleId: string; path: string; violating: string; fixed: string };
    const api = daemonClient(installed());
    try {
      const broken = await session!.write(demo.path, demo.violating);
      await auditSettled(api, sessionId);
      const fixed = await session!.write(demo.path, demo.fixed);
      await auditSettled(api, sessionId);
      // The steer comes in the edit's turn, or the next when the audit outlasts the hook's wait.
      expect(steerFor(demo.path, broken, fixed), `a steer came back:\n${broken.output}\n${fixed.output}`).toBeDefined();
      await expectDemoSteeredOnce(installed(), sessionId, demo.ruleId);
    } finally {
      ok(await run("rerail-show-me", ["show-me", "--cleanup"]));
    }
    expect(gitPorcelain(installed()), "git status after the clean-up").toBe(before);
  });

  it(`${sigil}rerail-update checks for an update`, async (context) => {
    await requireShipped(context, "rerail-update");
    expect(forms("rerail-update")).toContainEqual(["update"]);
    expectUpdateChecked(ok(await installed().rerail(["update", "check"], { actor: { agent: host, sessionId } })).stdout);
  });

  it(`${sigil}rerail-uninstall starts with a dry run that removes nothing`, async (context) => {
    await requireShipped(context, "rerail-uninstall");
    await expectDryRunRemovedNothing(installed(), ok(await run("rerail-uninstall", ["install", "--remove", "--dry-run"])).stdout);
  });

  it(`${sigil}rerail-create reads the repository's evidence`, async (context) => {
    await requireShipped(context, "rerail-create");
    expect(JSON.parse(ok(await run("rerail-create", ["rules", "evidence", "--json"])).stdout)).toHaveProperty("corrections");
  });

  it(`${sigil}rerail-bug-report checks the version first`, async (context) => {
    await requireShipped(context, "rerail-bug-report");
    expect(ok(await run("rerail-bug-report", ["update", "check"])).stdout).toContain("Current: ");
  });

  // Stop before start: the rest of the file's cases need Rerail on.
  it(`${sigil}rerail-stop stops Rerail in the checkout, and ${sigil}rerail-start starts it again`, async (context) => {
    await requireShipped(context, "rerail-stop", "rerail-start");
    ok(await run("rerail-stop", ["stop"]));
    expect(await rerailState(installed())).toBe("stopped");
    ok(await run("rerail-start", ["start"]));
    expect(await rerailState(installed())).toBe("started");
  });
});
