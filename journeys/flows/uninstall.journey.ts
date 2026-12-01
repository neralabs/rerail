/**
 * F10, uninstalling and reinstalling (`.design-release-journeys.md`, "5. Hand-written flows"). In a sandbox with the
 * candidate set up in Claude Code, Codex and Cursor, a person creates a rule and a scripted session breaks it and is
 * steered, so the sandbox holds rules and history. Each removal is the command line the installed `rerail-uninstall`
 * command file tells the coding agent to run, run as the agent runs it:
 *
 * - keeping a backup (`install --remove`): Rerail leaves every coding agent and the Rerail home's installation, and the
 *   rules and history are in a backup. Rerail is set up again with `npx @neralabs/rerail setup`, the backup is restored,
 *   and the rule, the session and its steer are back, and the rule steers a new session;
 * - deleting everything (`install --remove --delete-data`): no Rerail file stays in the sandbox's home, the Rerail home or
 *   any coding agent's configuration, apart from the `<file>.<timestamp>.bak` copies of the agents' own configuration, which
 *   the removal keeps for the person (`docs/how-setup-works.md`, "What each removal leaves behind") and names, each with
 *   the command that deletes it.
 *
 * Everything runs in the sandbox: its home is not the real one, and its Rerail home is `RERAIL_HOME`.
 */
import { existsSync, lstatSync, readdirSync, readFileSync, copyFileSync, rmSync } from "node:fs";
import { join, sep } from "node:path";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import { auditSettled } from "../support/audit.js";
import { CORE_PACKAGE } from "../support/candidate-set.js";
import { installedInvocations } from "../support/command-files.js";
import { addCreatedRule, breakingFile, type CreatedRule } from "../support/created-rule.js";
import { daemonClient, readDaemonFile } from "../support/daemon-client.js";
import { setUpRerail } from "../support/install.js";
import { slashCommands } from "../support/inventories.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Sandbox } from "../support/sandbox.js";
import { scriptedSession, type Host } from "../support/scripted-agent.js";

/** npx downloads core and its engine package; set-up then installs the packs. */
const SETUP_TIMEOUT_MS = 1_200_000;

const HOSTS: Host[] = ["claude-code", "codex", "cursor"];
const RULE: CreatedRule = { id: "local:journey-uninstall-call", marker: "uninstallCall", mode: "steer" };
const BEFORE_SESSION = "uninstall-before";

/** The rules and history the removal must keep or delete: the created rule, a session of it and its steered violation. */
interface Kept {
  candidate: string;
  repositoryKey: string;
}

/** A sandbox with the candidate set up in every coding agent, a created rule, and a session that broke it and was steered. */
async function sandboxWithData(name: string): Promise<{ sandbox: Sandbox; kept: Kept }> {
  const candidate = await journeyCandidate();
  const sandbox = await createSandbox({ name });
  try {
    sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    await setUpRerail(sandbox, { version: candidate.core, agents: HOSTS });
    const api = daemonClient(sandbox);
    const { repositories } = await api.get<{ repositories: Array<{ repositoryKey: string }> }>("/api/repositories");
    expect(repositories).toHaveLength(1);

    await addCreatedRule(sandbox, RULE);
    const session = scriptedSession(sandbox, "claude-code", BEFORE_SESSION);
    await session.start();
    try {
      const file = breakingFile(RULE);
      const broken = await session.write(file.path, file.text);
      expect(broken.steered, `${RULE.id} steers the session that breaks it:\n${broken.output}`).toBe(true);
      await auditSettled(api, BEFORE_SESSION);
    } finally {
      await session.stop();
    }
    return { sandbox, kept: { candidate: candidate.core, repositoryKey: repositories[0]!.repositoryKey } };
  } catch (error) {
    console.error(`uninstall failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.rerail(["daemon", "stop"]).catch(() => undefined);
    await sandbox.close({ keepFiles: true });
    throw error;
  }
}

/**
 * Runs the removal the installed `/rerail-uninstall` file tells the agent to run when the person picks it: the file's
 * command line with exactly `args`. Fails when the file has no such line.
 */
async function removeAsAgentDoes(sandbox: Sandbox, args: string[]): Promise<{ stdout: string; stderr: string }> {
  const forms = installedInvocations(sandbox.home, "claude-code", "rerail-uninstall", BEFORE_SESSION);
  const form = forms.find((each) => each.length === args.length && args.every((word, index) => each[index] === word));
  expect(form, `the installed rerail-uninstall file runs rerail ${args.join(" ")}; its commands: ${forms.map((each) => each.join(" ")).join(" | ")}`).toBeDefined();
  const removed = await sandbox.rerail(form!, { actor: { agent: "claude-code", sessionId: BEFORE_SESSION } });
  expect(removed.status, `rerail ${args.join(" ")}\n${removed.stdout}\n${removed.stderr}`).toBe(0);
  return removed;
}

/** Every file and folder under `folder`, as paths, links not followed. */
function walk(folder: string): string[] {
  if (!existsSync(folder)) return [];
  return readdirSync(folder).flatMap((name) => {
    const path = join(folder, name);
    return lstatSync(path).isDirectory() ? [path, ...walk(path)] : [path];
  });
}

/** The command files and skills set-up registers for each host, which a removal takes out. */
function commandFilesOf(sandbox: Sandbox): string[] {
  const paths: string[] = [];
  for (const name of slashCommands()) {
    paths.push(join(sandbox.home, ".claude", "commands", `${name}.md`), join(sandbox.home, ".cursor", "commands", `${name}.md`), join(sandbox.home, ".codex", "skills", name, "SKILL.md"));
  }
  return paths;
}

/** Whether the process the sandbox's `daemon.json` names runs. */
function daemonRuns(sandbox: Sandbox): boolean {
  if (!existsSync(join(sandbox.rerailHome, "daemon.json"))) return false;
  const { pid } = readDaemonFile(sandbox) as { pid?: unknown };
  if (typeof pid !== "number") return true;
  try {
    process.kill(pid, 0);
    return true;
  } catch {
    return false;
  }
}

describe("uninstall keeping a backup, then reinstall", () => {
  let sandbox: Sandbox | undefined;
  let kept: Kept | undefined;
  let backup = "";
  let failed = false;

  const installed = (): Sandbox => {
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };

  beforeAll(async () => {
    failed = true;
    ({ sandbox, kept } = await sandboxWithData("uninstall-backup"));
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    if (sandbox === undefined) return;
    // The removal took the launcher with it; a daemon the reinstall started is stopped by the installed one.
    if (existsSync(join(sandbox.rerailHome, "current"))) await sandbox.rerail(["daemon", "stop"]);
    if (failed) console.error(`uninstall (backup) failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 240_000);

  it("removes Rerail from every coding agent and the computer, and backs up the rules and history", async () => {
    const rerail = installed();
    expect(commandFilesOf(rerail).filter(existsSync), "the command files set-up registered").not.toEqual([]);
    const removed = await removeAsAgentDoes(rerail, ["install", "--remove"]);

    const folder = /^Backup: (.+) holds your rules and history/mu.exec(removed.stdout)?.[1];
    expect(folder, `the removal names its backup:\n${removed.stdout}`).toBeDefined();
    backup = folder!;
    expect(existsSync(join(backup, "rerail.sqlite")), `the database in the backup ${backup}`).toBe(true);

    expect(commandFilesOf(rerail).filter(existsSync), "command files left in the coding agents").toEqual([]);
    for (const left of ["current", "versions", "bin", "rerail.sqlite"]) expect(existsSync(join(rerail.rerailHome, left)), `${left} in the Rerail home`).toBe(false);
    expect(daemonRuns(rerail), "the daemon").toBe(false);
  }, 300_000);

  it("is set up again, and the restored backup brings the rule, the session and its steer back", async () => {
    const rerail = installed();
    const { candidate, repositoryKey } = kept!;
    await setUpRerail(rerail, { version: candidate, agents: HOSTS });
    expect(commandFilesOf(rerail).filter(existsSync).length, "command files after set-up").toBeGreaterThan(0);

    // The removal said: "Install Rerail again and restore this backup to get them back". The backup holds the database
    // as it was moved out of the Rerail home, so restoring it puts those files back with the daemon stopped.
    const stopped = await rerail.rerail(["daemon", "stop"]);
    expect(stopped.status, `${stopped.stdout}\n${stopped.stderr}`).toBe(0);
    for (const name of readdirSync(rerail.rerailHome).filter((each) => each.startsWith("rerail.sqlite"))) rmSync(join(rerail.rerailHome, name), { force: true });
    for (const name of readdirSync(backup)) copyFileSync(join(backup, name), join(rerail.rerailHome, name));
    const started = await rerail.rerail(["daemon", "start", "--port", String(rerail.ports.first)]);
    expect(started.status, `${started.stdout}\n${started.stderr}`).toBe(0);

    const api = daemonClient(rerail);
    const { repositories } = await api.get<{ repositories: Array<{ repositoryKey: string }> }>("/api/repositories");
    expect(repositories.map((each) => each.repositoryKey), "the repository").toEqual([repositoryKey]);
    const { rules } = await api.get<{ rules: Array<{ rule?: { id: string }; id?: string }> }>("/api/library-rules");
    expect(rules.map((each) => each.rule?.id ?? each.id), "the library").toContain(RULE.id);
    const shown = await rerail.rerail(["rules", "show", RULE.id]);
    expect(shown.status, `${shown.stdout}\n${shown.stderr}`).toBe(0);

    const { sessions } = await api.get<{ sessions: Array<{ sessionId: string }> }>("/api/sessions", { limit: "200" });
    expect(sessions.map((each) => each.sessionId), "the sessions").toContain(BEFORE_SESSION);
    const { violations } = await api.get<{ violations: Array<{ logged: boolean }> }>("/api/violations", { sessionId: BEFORE_SESSION, ruleId: RULE.id, since: "0", limit: "200" });
    expect(violations.map((each) => each.logged), "the session's own steered findings of the rule").toEqual([false]);
  }, 900_000);

  it("steers a new session by the restored rule", async () => {
    const rerail = installed();
    const sessionId = "uninstall-after";
    const api = daemonClient(rerail);
    const session = scriptedSession(rerail, "claude-code", sessionId);
    await session.start();
    try {
      // Another file than the first session broke: the same text again in the same file is no edit to check.
      const file = { path: `src/${RULE.marker}Again.ts`, text: breakingFile(RULE).text };
      const broken = await session.write(file.path, file.text);
      await auditSettled(api, sessionId);
      const fixed = await session.write(file.path, "current();\n");
      await auditSettled(api, sessionId);
      // The steer comes in the edit's turn, or in the next when the first audit of a daemon that just started outlasts the hook's wait.
      expect(broken.steered || fixed.steered, `${RULE.id} steers:\n${broken.output}\n${fixed.output}`).toBe(true);
      expect(broken.output + fixed.output).toContain(RULE.id);
      const { violations } = await api.get<{ violations: Array<{ logged: boolean }> }>("/api/violations", { sessionId, ruleId: RULE.id, since: "0", limit: "200" });
      expect(violations.map((each) => each.logged), "the session's own findings of the rule, steered").toEqual([false]);
    } finally {
      await session.stop();
    }
  }, 300_000);
});

describe("uninstall deleting everything", () => {
  let sandbox: Sandbox | undefined;
  let failed = false;

  const installed = (): Sandbox => {
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };

  beforeAll(async () => {
    failed = true;
    ({ sandbox } = await sandboxWithData("uninstall-delete"));
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    if (sandbox === undefined) return;
    if (existsSync(join(sandbox.rerailHome, "current"))) await sandbox.rerail(["daemon", "stop"]);
    if (failed) console.error(`uninstall (delete) failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 240_000);

  /** `$HOME/.rerail`, where the coding agents' recovery records are kept whatever `RERAIL_HOME` is (`settings-entries-store.ts`). */
  const homeRerail = (): string => join(installed().home, ".rerail");

  it("leaves no Rerail file in the Rerail home or any coding agent's configuration, and no backup", async () => {
    const rerail = installed();
    const removed = await removeAsAgentDoes(rerail, ["install", "--remove", "--delete-data"]);

    expect(daemonRuns(rerail), "the daemon").toBe(false);
    // The Rerail home is deleted once it is empty; nothing Rerail wrote stays in it.
    expect(existsSync(rerail.rerailHome) ? readdirSync(rerail.rerailHome) : [], `the Rerail home ${rerail.rerailHome}`).toEqual([]);
    // No backup, and nothing else of Rerail's at the top of the home, such as `~/.rerail-clean-*`.
    expect(readdirSync(rerail.home).filter((name) => /rerail/iu.test(name) && join(rerail.home, name) !== homeRerail()), `entries in ${rerail.home}`).toEqual([]);
    expect(commandFilesOf(rerail).filter(existsSync), "command files left in the coding agents").toEqual([]);
    // The checkout's session ledgers, which the database recorded, go with the rest.
    expect(existsSync(join(rerail.repo, ".rerail")), "the checkout's .rerail folder").toBe(false);

    // Every file under the home is not Rerail's: no name and no content mentions it, hooks and settings included.
    // A `.bak` copy of a coding agent's configuration is the person's own file from before Rerail changed it: the removal
    // keeps it and says so, naming each with the command that deletes it.
    const mentioning = walk(rerail.home).filter((path) => {
      if (path === homeRerail() || path.startsWith(`${homeRerail()}${sep}`)) return false;
      const name = path.slice(rerail.home.length);
      if (/rerail/iu.test(name)) return true;
      return !lstatSync(path).isDirectory() && lstatSync(path).size < 4_000_000 && /rerail/iu.test(readFileSync(path, "utf8"));
    });
    const copies = mentioning.filter((path) => /\.bak$/u.test(path));
    const unnamed = copies.filter((path) => !removed.stdout.includes(`Kept ${path} `));
    expect(unnamed, `.bak copies the removal kept without naming them:\n${removed.stdout}`).toEqual([]);
    expect(mentioning.filter((path) => !copies.includes(path)), `files under ${rerail.home} that mention Rerail`).toEqual([]);
  }, 300_000);

  // TODO(Task 12): a finding of this journey, not yet filed as an issue; wrap in knownBug(<issue>, ...) once it is.
  // With `RERAIL_HOME` set to a folder other than `~/.rerail`, set-up and the removal record the coding agents' settings in
  // `~/.rerail/harness.sqlite`, which `--delete-data` does not reach: it deletes the databases of the Rerail home only.
  it("leaves no Rerail file in the home either: not the coding agents' recovery records", () => {
    const left = existsSync(homeRerail()) ? readdirSync(homeRerail()) : [];
    expect(left, `${homeRerail()} after --delete-data`).toEqual([]);
  });
});
