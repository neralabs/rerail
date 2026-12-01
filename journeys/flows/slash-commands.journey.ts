/**
 * Scripted slash commands (`.design-release-journeys.md`, "4b. Command happy paths"). Set-up registers a file for each
 * of the ten `RERAIL_COMMANDS` in every coding agent (`/rerail-stop` in Claude Code and Cursor, `$rerail-stop` in Codex).
 * For each host this reads the installed file, checks it tells the agent to run the command's CLI form, runs that form
 * as the agent does (its session variable set), and asserts the effect: stop and start change `rerail state`; manage
 * prints a link that answers 200; show-me steers, records the steer and cleans up after itself; help and the bare
 * command list every command with the host's sigil; update checks for an update.
 */
import { spawnSync } from "node:child_process";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import { auditSettled } from "../support/audit.js";
import { CORE_PACKAGE } from "../support/candidate-set.js";
import { installedInvocations } from "../support/command-files.js";
import { accessLink, daemonClient, readDaemonFile } from "../support/daemon-client.js";
import { setUpRerail } from "../support/install.js";
import { slashCommands } from "../support/inventories.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Sandbox } from "../support/sandbox.js";
import { scriptedSession, type Host, type ScriptedSession } from "../support/scripted-agent.js";

const HOSTS: Array<{ host: Host; sigil: "/" | "$" }> = [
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
  const state = async (): Promise<string> => ok(await installed().rerail(["state"])).stdout.trim();
  const porcelain = (): string => spawnSync("git", ["status", "--porcelain"], { cwd: installed().repo, encoding: "utf8" }).stdout;

  beforeAll(async () => {
    // Failed until set-up finishes: a set-up that throws, or that the hook's timeout cuts short, keeps the sandbox.
    failed = true;
    const candidate = await journeyCandidate();
    sandbox = await createSandbox({ name: `slash-${host}` });
    sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    await setUpRerail(sandbox, { version: candidate.core, agents: [host] });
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

  it("registers a file for each command", () => {
    for (const name of slashCommands()) expect(() => forms(name), name).not.toThrow();
  });

  for (const name of ["rerail", "rerail-help"] as const) {
    it(`${sigil}${name} prints every command with the host's sigil`, async () => {
      const { stdout } = ok(await run(name, ["session"]));
      for (const other of slashCommands().filter((each) => each !== "rerail")) expect(stdout, other).toContain(`${sigil}${other}`);
      expect(stdout).toContain("rerail status");
    });
  }

  it(`${sigil}rerail-manage prints a dashboard link that answers 200`, async () => {
    const { stdout } = ok(await run("rerail-manage", ["manage"]));
    const link = /https?:\/\/\S+/u.exec(stdout)?.[0];
    expect(link, stdout).toBeDefined();
    const response = await fetch(accessLink(readDaemonFile(installed()), link!));
    expect(response.status).toBe(200);
  });

  it(`${sigil}rerail-show-me steers, records the steer, and cleans up`, async () => {
    const before = porcelain();
    const demo = JSON.parse(ok(await run("rerail-show-me", ["show-me", "--json"])).stdout) as { ruleId: string; path: string; violating: string; fixed: string };
    const api = daemonClient(installed());
    const found = async (): Promise<Array<{ ruleId: string; logged: boolean }>> =>
      (await api.get<{ violations: Array<{ ruleId: string; logged: boolean }> }>("/api/violations", { sessionId, since: "0", limit: "200" })).violations;
    try {
      const broken = await session!.write(demo.path, demo.violating);
      await auditSettled(api, sessionId);
      const fixed = await session!.write(demo.path, demo.fixed);
      await auditSettled(api, sessionId);
      // The steer comes in the edit's turn, or the next when the audit outlasts the hook's wait.
      expect(broken.steered || fixed.steered, `a steer came back:\n${broken.output}\n${fixed.output}`).toBe(true);
      expect((await found()).filter((violation) => violation.ruleId === demo.ruleId && !violation.logged), "the session's own steered violation of the demo rule").toHaveLength(1);
    } finally {
      ok(await run("rerail-show-me", ["show-me", "--cleanup"]));
    }
    expect(porcelain(), "git status after the clean-up").toBe(before);
  });

  it(`${sigil}rerail-update checks for an update`, async () => {
    expect(forms("rerail-update")).toContainEqual(["update"]);
    expect(ok(await installed().rerail(["update", "check"], { actor: { agent: host, sessionId } })).stdout).toMatch(/^Update available: /mu);
  });

  it(`${sigil}rerail-uninstall starts with a dry run that removes nothing`, async () => {
    const { stdout } = ok(await run("rerail-uninstall", ["install", "--remove", "--dry-run"]));
    expect(stdout).toContain("(dry run)");
    expect(await state()).toBe("started");
  });

  it(`${sigil}rerail-create reads the repository's evidence`, async () => {
    expect(JSON.parse(ok(await run("rerail-create", ["rules", "evidence", "--json"])).stdout)).toHaveProperty("corrections");
  });

  it(`${sigil}rerail-bug-report checks the version first`, async () => {
    expect(ok(await run("rerail-bug-report", ["update", "check"])).stdout).toContain("Current: ");
  });

  // Stop before start: the rest of the file's cases need Rerail on.
  it(`${sigil}rerail-stop stops Rerail in the checkout, and ${sigil}rerail-start starts it again`, async () => {
    ok(await run("rerail-stop", ["stop"]));
    expect(await state()).toBe("stopped");
    ok(await run("rerail-start", ["start"]));
    expect(await state()).toBe("started");
  });
});
