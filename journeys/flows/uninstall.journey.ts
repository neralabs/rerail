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
import { existsSync, lstatSync, readdirSync, readFileSync, copyFileSync, realpathSync, rmSync } from "node:fs";
import { join, sep } from "node:path";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import { auditSettled } from "../support/audit.js";
import { FIRST_CORE_DELETING_HOME_RECOVERY_RECORDS, FIRST_CORE_NEW_RULES_IN_REPO, predatesRelease } from "../support/candidate-features.js";
import { CORE_PACKAGE } from "../support/candidate-set.js";
import { installedInvocations } from "../support/command-files.js";
import { addCreatedRule, breakingFile, type CreatedRule } from "../support/created-rule.js";
import { daemonClient, readDaemonFile } from "../support/daemon-client.js";
import { setUpRerail } from "../support/install.js";
import { knownBug } from "../support/known-bugs.js";
import { slashCommands } from "../support/inventories.js";
import type { StepContext } from "../review/recorder.js";
import { sandboxReview } from "../review/sandbox-review.js";
import { reviewedSetUp } from "../review/setup-steps.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Sandbox } from "../support/sandbox.js";
import { scriptedSession, steerFor, type Host } from "../support/scripted-agent.js";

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

/**
 * Whether core `core` keeps the created rule in the repository's `.rerail/rules/` (FIRST_CORE_NEW_RULES_IN_REPO): a file
 * of the repository, which no removal touches and no backup holds. An older one keeps it in the library on this computer.
 */
const ruleInRepo = (core: string): boolean => !predatesRelease(core, FIRST_CORE_NEW_RULES_IN_REPO);

/** A sandbox with the candidate set up in every coding agent, a created rule, and a session that broke it and was steered. */
async function sandboxWithData(name: string, rerailHome?: "default"): Promise<{ sandbox: Sandbox; kept: Kept }> {
  const candidate = await journeyCandidate();
  const sandbox = await createSandbox({ name, ...(rerailHome === undefined ? {} : { rerailHome }) });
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
      expect(steerFor(file.path, broken), `${RULE.id} steers the session that breaks it:\n${broken.output}`).toBeDefined();
      await auditSettled(api, BEFORE_SESSION);
    } finally {
      await session.stop();
    }
    return { sandbox, kept: { candidate: candidate.core, repositoryKey: repositories[0]!.repositoryKey } };
  } catch (error) {
    console.error(`uninstall failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.rerail(["daemon", "stop"]).catch(() => undefined);
    // A close that fails too is logged, so the set-up error it was cleaning up after is the one thrown.
    await sandbox.close({ keepFiles: true }).catch((closeError: unknown) => {
      console.error(`uninstall: closing its sandbox failed too: ${closeError instanceof Error ? closeError.message : String(closeError)}`);
    });
    throw error;
  }
}

/**
 * Runs the removal the installed `/rerail-uninstall` file tells the agent to run when the person picks it: the file's
 * command line with exactly `args`. Fails when the file has no such line. Recorded as `step`'s command when given: only
 * the removal that keeps a backup is a step of the review.
 */
async function removeAsAgentDoes(sandbox: Sandbox, args: string[], step?: StepContext): Promise<{ stdout: string; stderr: string }> {
  const forms = installedInvocations(sandbox.home, "claude-code", "rerail-uninstall", BEFORE_SESSION);
  const form = forms.find((each) => each.length === args.length && args.every((word, index) => each[index] === word));
  expect(form, `the installed rerail-uninstall file runs rerail ${args.join(" ")}; its commands: ${forms.map((each) => each.join(" ")).join(" | ")}`).toBeDefined();
  const remove = () => sandbox.rerail(form!, { actor: { agent: "claude-code", sessionId: BEFORE_SESSION } });
  const removed = await (step === undefined ? remove() : step.typed(remove));
  step?.text(removed.stdout);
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
  /** The journey review shows this removal, the one that keeps a backup; deleting everything is not a step of it. */
  const review = sandboxReview("uninstall", () => installed(), () => kept?.candidate ?? "");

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
    await review.step("remove", async (step) => {
      const removed = await removeAsAgentDoes(rerail, ["install", "--remove"], step);

      const folder = /^Backup: (.+) holds your rules and history/mu.exec(removed.stdout)?.[1];
      expect(folder, `the removal names its backup:\n${removed.stdout}`).toBeDefined();
      backup = folder!;
      expect(existsSync(join(backup, "rerail.sqlite")), `the database in the backup ${backup}`).toBe(true);

      expect(commandFilesOf(rerail).filter(existsSync), "command files left in the coding agents").toEqual([]);
      for (const left of ["current", "versions", "bin", "rerail.sqlite"]) expect(existsSync(join(rerail.rerailHome, left)), `${left} in the Rerail home`).toBe(false);
      expect(daemonRuns(rerail), "the daemon").toBe(false);
    });
  }, 300_000);

  it("is set up again with `npx @neralabs/rerail setup`", async () => {
    const rerail = installed();
    // Only set-up's run is a step: its questions are fresh-install's.
    await reviewedSetUp(review, { install: "set-up-again", answers: {} }, (progress) => setUpRerail(rerail, { version: kept!.candidate, agents: HOSTS, progress }));
    expect(commandFilesOf(rerail).filter(existsSync).length, "command files after set-up").toBeGreaterThan(0);
  }, 900_000);

  // No documented way restores the uninstall backup, and set-up does not restore it. The removal says "Install Rerail again
  // and restore this backup" and the skill says "ask it to restore the backup", but set-up brings nothing back, and no
  // document says how. This asserts the user path: uninstall keeping a backup, set up again, and the rules and history are
  // back, with no step of our own.
  knownBug(732, "the rules and history are not back once Rerail is set up again after an uninstall that kept a backup", async (bug) => {
    const rerail = installed();
    // The bug's preconditions: set-up ran again and its daemon answers.
    expect(commandFilesOf(rerail).filter(existsSync).length, "command files after set-up").toBeGreaterThan(0);
    const api = daemonClient(rerail);
    const { rules } = await api.get<{ rules: Array<{ rule?: { id: string }; id?: string }> }>("/api/library-rules");
    const { sessions } = await api.get<{ sessions: Array<{ sessionId: string }> }>("/api/sessions", { limit: "200" });
    await review.step("restored", async (step) => {
      step.knownBug(732);
      const inRepo = ruleInRepo(kept!.candidate);
      bug.expectFixed(() => {
        // A rule in the repository's `.rerail/rules/` stayed where it was; only one in the library needs the backup.
        if (!inRepo) expect(rules.map((each) => each.rule?.id ?? each.id), "the library").toContain(RULE.id);
        expect(sessions.map((each) => each.sessionId), "the sessions").toContain(BEFORE_SESSION);
      });
    });
  }, 300_000);

  // This checks what the backup holds, not a step a person can take: nothing documents how to restore it. The database
  // files are put back by hand, with the daemon stopped, only to read the rules and history out of them.
  it("the uninstall backup holds the rules and history", async () => {
    const rerail = installed();
    const { repositoryKey } = kept!;
    const stopped = await rerail.rerail(["daemon", "stop"]);
    expect(stopped.status, `${stopped.stdout}\n${stopped.stderr}`).toBe(0);
    for (const name of readdirSync(rerail.rerailHome).filter((each) => each.startsWith("rerail.sqlite"))) rmSync(join(rerail.rerailHome, name), { force: true });
    for (const name of readdirSync(backup)) copyFileSync(join(backup, name), join(rerail.rerailHome, name));
    const started = await rerail.rerail(["daemon", "start", "--port", String(rerail.ports.first)]);
    expect(started.status, `${started.stdout}\n${started.stderr}`).toBe(0);

    const api = daemonClient(rerail);
    const { repositories } = await api.get<{ repositories: Array<{ repositoryKey: string }> }>("/api/repositories");
    expect(repositories.map((each) => each.repositoryKey), "the repository").toEqual([repositoryKey]);
    if (ruleInRepo(kept!.candidate)) {
      // The rule is the repository's file, and the restored repository runs it.
      const listed = await api.get<{ rules: Array<{ rule: { id: string } }> }>("/api/repository/rules", { repository: repositoryKey, checkout: realpathSync(rerail.repo) });
      expect(listed.rules.map((each) => each.rule.id), "the repository's rules").toContain(RULE.id);
    } else {
      const { rules } = await api.get<{ rules: Array<{ rule?: { id: string }; id?: string }> }>("/api/library-rules");
      expect(rules.map((each) => each.rule?.id ?? each.id), "the library").toContain(RULE.id);
    }
    const shown = await rerail.rerail(["rules", "show", RULE.id]);
    expect(shown.status, `${shown.stdout}\n${shown.stderr}`).toBe(0);

    const { sessions } = await api.get<{ sessions: Array<{ sessionId: string }> }>("/api/sessions", { limit: "200" });
    expect(sessions.map((each) => each.sessionId), "the sessions").toContain(BEFORE_SESSION);
    const { violations } = await api.get<{ violations: Array<{ logged: boolean }> }>("/api/violations", { sessionId: BEFORE_SESSION, ruleId: RULE.id, since: "0", limit: "200" });
    expect(violations.map((each) => each.logged), "the session's own steered findings of the rule").toEqual([false]);
  }, 600_000);

  it("steers a new session by the rule read out of the backup", async () => {
    const rerail = installed();
    const sessionId = "uninstall-after";
    const api = daemonClient(rerail);
    const session = scriptedSession(rerail, "claude-code", sessionId);
    await review.step("session-start", (step) => step.sessionEvent(session, () => session.start()));
    try {
      // Another file than the first session broke: the same text again in the same file is no edit to check.
      const file = { path: `src/${RULE.marker}Again.ts`, text: breakingFile(RULE).text };
      await review.step("steered", async (step) => {
        const broken = await step.agentCall(session, () => session.write(file.path, file.text));
        await auditSettled(api, sessionId);
        const fixed = await session.write(file.path, "current();\n");
        await auditSettled(api, sessionId);
        // The steer comes in the edit's turn, or in the next when the first audit of a daemon that just started outlasts the hook's wait.
        const steer = steerFor(file.path, broken, fixed);
        if (steerFor(file.path, broken) === undefined && steer !== undefined) step.steer("late");
        expect(steer, `${RULE.id} steers:\n${broken.output}\n${fixed.output}`).toBeDefined();
        expect(steer!.text).toContain(RULE.id);
      });
      const { violations } = await api.get<{ violations: Array<{ logged: boolean }> }>("/api/violations", { sessionId, ruleId: RULE.id, since: "0", limit: "200" });
      expect(violations.map((each) => each.logged), "the session's own findings of the rule, steered").toEqual([false]);
    } finally {
      await session.stop();
    }
  }, 300_000);
});

/** Whether `path` is the folder `except` or inside it. */
function isWithin(path: string, except: string | undefined): boolean {
  return except !== undefined && (path === except || path.startsWith(`${except}${sep}`));
}

/** Whether the file `path` holds the text "rerail", in any case; a folder or a file over 4 MB holds none. */
function contentMentionsRerail(path: string): boolean {
  const stat = lstatSync(path);
  return !stat.isDirectory() && stat.size < 4_000_000 && /rerail/iu.test(readFileSync(path, "utf8"));
}

/** Whether the file or folder `path` under `home` has Rerail in its name or, for a file, its content; a path in `except` is not looked at. */
function mentionsRerail(path: string, home: string, except?: string): boolean {
  if (isWithin(path, except)) return false;
  return /rerail/iu.test(path.slice(home.length)) || contentMentionsRerail(path);
}

/**
 * Deleting everything leaves nothing of Rerail's in the sandbox's home, the Rerail home or any coding agent's
 * configuration: the Rerail home is gone, so is any backup, command file or checkout ledger, and no name or content under
 * the home mentions Rerail. A `.bak` copy of a coding agent's configuration is kept for the person
 * (`docs/how-setup-works.md`, "What each removal leaves behind"); the removal names each with the command that deletes it.
 * `except` is a folder of the home the scan leaves out.
 */
function assertNothingLeft(sandbox: Sandbox, removed: { stdout: string }, core: string, except?: string): void {
  const home = sandbox.home;
  expect(daemonRuns(sandbox), "the daemon").toBe(false);
  expect(existsSync(sandbox.rerailHome) ? readdirSync(sandbox.rerailHome) : [], `the Rerail home ${sandbox.rerailHome}`).toEqual([]);
  // No backup, and nothing else of Rerail's at the top of the home, such as `~/.rerail-clean-*`.
  expect(readdirSync(home).filter((name) => /rerail/iu.test(name) && join(home, name) !== except), `entries in ${home}`).toEqual([]);
  expect(commandFilesOf(sandbox).filter(existsSync), "command files left in the coding agents").toEqual([]);
  // The checkout's session ledgers, which the database recorded, go with the rest. A rule kept in the repository's
  // `.rerail/rules/` is the repository's, not Rerail's data: the folder stays, holding it alone.
  const checkoutRerail = join(sandbox.repo, ".rerail");
  if (ruleInRepo(core)) expect(existsSync(checkoutRerail) ? readdirSync(checkoutRerail) : [], "the checkout's .rerail folder").toEqual(["rules"]);
  else expect(existsSync(checkoutRerail), "the checkout's .rerail folder").toBe(false);

  const mentioning = walk(home).filter((path) => mentionsRerail(path, home, except));
  const copies = mentioning.filter((path) => /\.bak$/u.test(path));
  const unnamed = copies.filter((path) => !removed.stdout.includes(`Kept ${path} `));
  expect(unnamed, `.bak copies the removal kept without naming them:\n${removed.stdout}`).toEqual([]);
  expect(mentioning.filter((path) => !copies.includes(path)), `files under ${home} that mention Rerail`).toEqual([]);
}

/** A sandbox with data, the removal run, and the sandbox's cleanup, for each layout of the Rerail home. */
function deletingEverything(title: string, name: string, rerailHome: "default" | undefined, checks: (sandbox: () => Sandbox, removed: () => { stdout: string }) => void): void {
  describe(title, () => {
    let sandbox: Sandbox | undefined;
    let removed: { stdout: string } | undefined;
    let failed = false;

    beforeAll(async () => {
      failed = true;
      ({ sandbox } = await sandboxWithData(name, rerailHome));
      removed = await removeAsAgentDoes(sandbox, ["install", "--remove", "--delete-data"]);
      failed = false;
    }, SETUP_TIMEOUT_MS);

    afterEach((context) => {
      if (context.task.result?.state === "fail") failed = true;
    });

    afterAll(async () => {
      if (sandbox === undefined) return;
      if (existsSync(join(sandbox.rerailHome, "current"))) await sandbox.rerail(["daemon", "stop"]);
      if (failed) console.error(`${name} failed; its sandbox is kept at ${sandbox.root}`);
      await sandbox.close({ keepFiles: failed });
    }, 240_000);

    checks(() => {
      if (sandbox === undefined) throw new Error("the sandbox was not set up");
      return sandbox;
    }, () => {
      if (removed === undefined) throw new Error("the removal did not run");
      return removed;
    });
  });
}

deletingEverything("uninstall deleting everything, with the Rerail home where a person has it", "uninstall-delete", "default", (sandbox, removed) => {
  it("leaves no Rerail file in the home, the coding agents' configuration or the checkout, and no backup", async () => {
    const { core } = await journeyCandidate();
    // The Rerail home is `~/.rerail`, which holds the coding agents' recovery records too: all of it goes.
    expect(existsSync(join(sandbox().home, ".rerail")), "~/.rerail").toBe(false);
    assertNothingLeft(sandbox(), removed(), core);
  });
});

deletingEverything("uninstall deleting everything, with RERAIL_HOME elsewhere", "uninstall-delete-elsewhere", undefined, (sandbox, removed) => {
  /** `$HOME/.rerail`, where the coding agents' recovery records are kept whatever `RERAIL_HOME` is (`claude-status-store.ts`). */
  const homeRerail = (): string => join(sandbox().home, ".rerail");

  it("leaves no Rerail file in the Rerail home or any coding agent's configuration, and no backup", async () => {
    const { core } = await journeyCandidate();
    // `~/.rerail` is left out here and asserted by the next case.
    assertNothingLeft(sandbox(), removed(), core, homeRerail());
  });

  it("deletes the coding agents' recovery records in ~/.rerail too", async (context) => {
    const { core } = await journeyCandidate();
    if (predatesRelease(core, FIRST_CORE_DELETING_HOME_RECOVERY_RECORDS)) context.skip(`the candidate (${core}) predates --delete-data deleting ~/.rerail's recovery records when RERAIL_HOME is elsewhere (first in ${FIRST_CORE_DELETING_HOME_RECOVERY_RECORDS}, #1324)`);
    expect(removed().stdout, "the removal's output").not.toBe("");
    expect(existsSync(homeRerail()) ? readdirSync(homeRerail()) : [], `${homeRerail()} after --delete-data`).toEqual([]);
  });
});
