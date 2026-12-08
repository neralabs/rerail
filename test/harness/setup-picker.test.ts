import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, realpathSync, writeFileSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";

// Set-up fetches rule packs through the fake environment's store: this repository's TypeScript pack.
import { repositoryIdentityLocation } from "../../src/engine/index.js";
import { workspaceStartState } from "../../src/runtime/index.js";
import { CARRIED_FLAG_NAMES, runSetupCommand, runSetupStepArgs, type SetupContext } from "../../src/cli/index.js";
import { pickSetup, SETUP_CANCELLED, type SetupPickerUi } from "../../src/harness/setup-picker.js";
import { ManagedUpdater } from "../../src/setup/index.js";
import { removeInstalledPacks } from "../support/installed-packs.js";
import { directoryPackStore, REPOSITORY_CORE_VERSION, repositoryPackVersions } from "../support/directory-pack-store.js";
import { fakeSetupEnvironment, type FakeSetupEnvironment } from "../support/fake-setup-environment.js";
import { attachedPacks } from "../support/attached-packs.js";
import { ENTRY_POINTS, shellWord } from "../../src/engine/index.js";
import { stubUserHome } from "../support/user-home.js";
import { removeFolder } from "../support/platform/remove-folder.js";

const SETUP_TIMEOUT_MS = 120_000;
const TS_PACKS = ["typescript"];
const temporaryDirectories: string[] = [];
afterEach(async () => {
  removeInstalledPacks();
  vi.unstubAllEnvs();
  await Promise.all(temporaryDirectories.splice(0).map(path => removeFolder(path)));
});

interface Machine {
  root: string;
  repo: string;
  databasePath: string;
  context: SetupContext;
}

function gitRepository(path: string): string {
  mkdirSync(path, { recursive: true });
  writeFileSync(join(path, "app.ts"), "export const hi = 1;\n");
  execFileSync("git", ["init", "-q", "-b", "main"], { cwd: path });
  execFileSync("git", ["add", "--", "app.ts"], { cwd: path });
  execFileSync("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@example.invalid", "commit", "-q", "-m", "base"], { cwd: path });
  return path;
}

/** A Rerail home whose active install is a package here, so no run installs anything. */
async function machine(): Promise<Machine> {
  const root = realpathSync(await mkdtemp(join(tmpdir(), "rerail-picker-")));
  temporaryDirectories.push(root);
  const home = join(root, "home");
  const packageRoot = join(root, "package");
  mkdirSync(join(packageRoot, "dist"), { recursive: true });
  writeFileSync(join(packageRoot, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: REPOSITORY_CORE_VERSION }));
  vi.stubEnv("RERAIL_HOME", home);
  // Past set-up's one approval that Rerail may read sessions; `setup-json.test.ts` asks it.
  mkdirSync(home, { recursive: true });
  writeFileSync(join(home, "consent.json"), JSON.stringify({ sessions: { approvedAt: "2026-10-16T00:00:00.000Z" } }));
  const updater = new ManagedUpdater({ home, packageRoot, packageVersion: REPOSITORY_CORE_VERSION });
  await updater.activateRoot(packageRoot);
  return { root, repo: gitRepository(join(root, "acme-api")), databasePath: join(home, "rerail.sqlite"), context: { home, packageRoot, updater, packs: directoryPackStore(undefined, ["typescript"]) } };
}

/** The steps as OMP's and Pi's `/rerail-start` gets them from the launcher, run in-process from `cwd` against a fake machine. */
function steps(setup: Machine, environment: FakeSetupEnvironment, cwd = setup.repo) {
  return (args: readonly string[]) => runSetupStepArgs(args, setup.context, { cwd, environment: () => environment });
}

interface FakeUi extends SetupPickerUi {
  notices: Array<{ message: string; level: string }>;
  selects: Array<{ title: string; options: string[] }>;
  inputs: Array<{ title: string; placeholder: string | undefined }>;
}

/** A person picking the option that starts with each of `picks` in turn, and typing each of `typed`; `undefined` closes the dialog. */
function fakeUi(picks: Array<string | undefined>, typed: Array<string | undefined> = []): FakeUi {
  const ui: FakeUi = {
    notices: [], selects: [], inputs: [],
    notify(message, level) { ui.notices.push({ message, level }); },
    async select(title, options) {
      ui.selects.push({ title, options });
      const pick = picks.shift();
      if (pick === undefined) return undefined;
      const option = options.find(label => label.startsWith(pick));
      if (option === undefined) throw new Error(`“${pick}” was not offered: ${options.join(" | ")}`);
      return option;
    },
    async input(title, placeholder) {
      ui.inputs.push({ title, placeholder });
      return typed.shift();
    },
  };
  return ui;
}

function selected(setup: Machine, repo = setup.repo): readonly string[] {
  return attachedPacks(repo, setup.databasePath);
}

describe("/rerail-start in OMP and Pi", { timeout: SETUP_TIMEOUT_MS }, () => {
  it("asks before reading, shows the packs, and starts on yes", async () => {
    const setup = await machine();
    const environment = fakeSetupEnvironment();
    const ui = fakeUi(["Yes, scan acme-api", "Yes, start Rerail"]);

    const last = await pickSetup(ui, steps(setup, environment));

    expect(ui.selects.map(({ title }) => title)).toEqual([
      "Find rule packs for acme-api?",
      "Start Rerail in acme-api with this rule pack?",
    ]);
    expect(ui.selects[0]!.options).toEqual([
      "Yes, scan acme-api",
      "Scan a different repo… — e.g. ~/code/landing-page",
      "Skip, I’ll pick packs — Rerail won’t scan",
    ]);
    expect(ui.selects[1]!.options).toEqual([
      "Yes, start Rerail",
      "Change rule packs… — here or in the dashboard",
      "Not now — nothing is turned on",
    ]);
    expect(ui.notices[1]!.message).toContain("Scanned acme-api. 1 rule pack suggested for what it’s built with:");
    expect(last).toMatchObject({ step: "done", question: null });
    expect(ui.notices.at(-1)).toEqual({ message: last!.screen, level: "info" });
    expect(last!.screen).toContain("● Rerail is on in acme-api · 1 rule pack,");
    // Nothing for the coding agent to relay: the person reads every line.
    expect(ui.notices.map(({ message }) => message).join("\n")).not.toMatch(/Ask them this|run set-up again|Show the person/u);
    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("started");
    expect(selected(setup)).toEqual(TS_PACKS);
    expect(environment.connections).toEqual([{ agents: ["claude-code", "cursor"], repoRoot: setup.repo }]);
  });

  it("starts with every pack off, reading nothing, when the person picks packs themselves and then none", async () => {
    const setup = await machine();
    const ui = fakeUi(["Skip, I’ll pick packs", "None for now"]);
    const last = await pickSetup(ui, steps(setup, fakeSetupEnvironment()));
    expect(last).toMatchObject({ step: "done" });
    expect(last!.screen).toContain("Rerail is on in acme-api · no rule packs on yet");
    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("started");
    expect(selected(setup)).toEqual([]);
  });

  it("installs the pack the person types after picking packs themselves", async () => {
    const setup = await machine();
    const [typescript] = repositoryPackVersions("typescript");
    const ui = fakeUi(["Skip, I’ll pick packs", "Choose rule packs…"], [`typescript@${typescript!.version}`]);
    expect(await pickSetup(ui, steps(setup, fakeSetupEnvironment()))).toMatchObject({ step: "done" });
    expect(ui.inputs.map(input => input.title)).toContain("Which rule packs should Rerail install?");
    expect(selected(setup)).toEqual(TS_PACKS);
  });

  it("installs, connects and turns on nothing when the person says not now", async () => {
    const setup = await machine();
    const environment = fakeSetupEnvironment();
    const ui = fakeUi(["Yes, scan acme-api", "Not now"]);

    const last = await pickSetup(ui, steps(setup, environment));

    expect(last).toMatchObject({ step: "done", question: null });
    expect(last!.screen).toContain("Set-up stopped. No rule packs were installed and nothing was turned on.");
    expect(environment.connections).toEqual([]);
    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("stopped");
    expect(existsSync(repositoryIdentityLocation(setup.repo).identityPath)).toBe(false);
    // Nothing written at all: no database, so no pack added.
    expect(existsSync(setup.databasePath)).toBe(false);
  });

  it("asks which project in a session opened in the home folder, then sets the folder named up", async () => {
    const setup = await machine();
    const home = join(setup.root, "user");
    mkdirSync(home);
    stubUserHome(home);
    const ui = fakeUi(["Type the folder…", "Yes, start Rerail"], [`  ${setup.repo}  `]);

    const last = await pickSetup(ui, steps(setup, fakeSetupEnvironment(), home));

    expect(ui.selects[0]!.title).toBe("Which project do you want to start with?");
    expect(ui.notices[0]!.message).toContain("No Git repository here.");
    expect(ui.inputs).toEqual([{ title: "Which folder?", placeholder: "for example ~/code/acme-web" }]);
    expect(last).toMatchObject({ step: "done" });
    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("started");
    expect(existsSync(join(home, ".rerail"))).toBe(false);
  });

  it("changes nothing when the person closes a question or leaves a value empty", async () => {
    const setup = await machine();
    const closed = fakeUi([undefined]);
    expect(await pickSetup(closed, steps(setup, fakeSetupEnvironment()))).toBeUndefined();
    expect(closed.notices.at(-1)).toEqual({ message: SETUP_CANCELLED, level: "info" });

    const empty = fakeUi(["Scan a different repo…"], [""]);
    expect(await pickSetup(empty, steps(setup, fakeSetupEnvironment()))).toBeUndefined();
    expect(empty.notices.at(-1)).toEqual({ message: SETUP_CANCELLED, level: "info" });

    const packs = fakeUi(["Yes, scan acme-api", "Change rule packs…"], [undefined]);
    expect(await pickSetup(packs, steps(setup, fakeSetupEnvironment()))).toBeUndefined();
    expect(packs.inputs[0]?.title).toBe("Which rule packs should Rerail install?");

    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("stopped");
    expect(existsSync(repositoryIdentityLocation(setup.repo).identityPath)).toBe(false);
  });

  it("shows a failed step as an error and stops", async () => {
    const setup = await machine();
    const ui = fakeUi([]);
    const last = await pickSetup(ui, steps(setup, fakeSetupEnvironment()), ["setup", "--json", "--answer", "maybe"]);
    expect(last).toMatchObject({ step: "error" });
    expect(ui.notices).toEqual([{ message: expect.stringContaining("Unknown answer: maybe"), level: "error" }]);
    expect(ui.selects).toEqual([]);
  });

  it("sets up in the database the extension was configured with, not the home's", async () => {
    const setup = await machine();
    const configured = join(setup.root, "configured", "rerail.sqlite");
    const ui = fakeUi(["Yes, scan acme-api", "Yes, start Rerail"]);
    const run = (args: readonly string[]) =>
      runSetupStepArgs(args, setup.context, { cwd: setup.repo, databasePath: configured, environment: () => fakeSetupEnvironment() });
    expect((await pickSetup(ui, run))?.step).toBe("done");
    expect(workspaceStartState(setup.repo, configured)).toBe("started");
    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("stopped");
  });

  it("carries `start --repository --database` through every answer, so set-up starts every checkout in that database", async () => {
    const setup = await machine();
    const worktree = join(setup.root, "acme-api-feature");
    execFileSync("git", ["worktree", "add", "-q", "-b", "feature", worktree], { cwd: setup.repo });
    const configured = join(setup.root, "configured", "rerail.sqlite");
    const ui = fakeUi(["Yes, scan acme-api", "Yes, start Rerail"]);

    const last = await pickSetup(ui, steps(setup, fakeSetupEnvironment()), ["start", "--json", "--repository", "--database", configured]);

    expect(last?.step).toBe("done");
    expect([setup.repo, worktree].map(path => workspaceStartState(path, configured))).toEqual(["started", "started"]);
    expect(existsSync(setup.databasePath)).toBe(false);

    // Without a terminal, `rerail setup` prints the same answers as commands, carrying both flags.
    const other = join(setup.root, "other", "rerail.sqlite");
    const said: string[] = [];
    stubUserHome(join(setup.root, "user"));
    const io = { lane: "agent" as const, say: (text: string) => { said.push(text); }, close: () => {} };
    expect(await runSetupCommand(["--repository", "--database", other, "--repo", worktree], setup.context, io)).toBe(0);
    // The agent runs answers in a POSIX shell, Git Bash on Windows, which needs a Windows path in quotes.
    expect(said.join("\n")).toContain(`setup --relay --database ${shellWord("posix", other)} --repository --answer start --repo ${shellWord("posix", worktree)}`);
  });

  it("carries each on-off flag of `start` into every answer, and on through the run that answer starts", async () => {
    const setup = await machine();
    const run = steps(setup, fakeSetupEnvironment());
    expect(CARRIED_FLAG_NAMES).toEqual(["--powershell", "--repository"]);
    for (const flag of CARRIED_FLAG_NAMES) {
      const first = await run(["start", "--json", flag]);
      const next = first.question!.options[0]!.next.args;
      expect(next, flag).toContain(flag);
      expect((await run(next)).question!.options[0]!.next.args, flag).toContain(flag);
    }
  });

  it("writes each answer for PowerShell under `--powershell`, with the packs the agent names inside quotes", async () => {
    const setup = await machine();
    const said: string[] = [];
    vi.stubEnv("HOME", join(setup.root, "user"));
    const io = { lane: "agent" as const, say: (text: string) => { said.push(text); }, close: () => {} };
    mkdirSync(join(setup.context.packageRoot, "dist", "cli"), { recursive: true });
    writeFileSync(join(setup.context.packageRoot, ENTRY_POINTS.cli), "");
    expect(await runSetupCommand(["--powershell", "--answer", "yes", "--repo", setup.repo], setup.context, io)).toBe(0);
    const text = said.join("\n");
    // Node and the CLI the launcher runs, never `rerail.cmd`, whose arguments cmd.exe would read again.
    const cli = shellWord("powershell", join(setup.context.updater.currentLink, ENTRY_POINTS.cli));
    expect(text).toMatch(/^1\. & /mu);
    expect(text).toContain(` ${cli} setup --relay --powershell --answer start `);
    expect(text).not.toContain("rerail.cmd");
    // PowerShell hands a program `a@1,b@2` as two arguments, split at the comma, unless it is quoted.
    expect(text).toContain(` --answer choose --repo ${setup.repo} --packs '<packs>', with comma-separated packs from: `);
  });

  it("carries `start --agents` through every answer, so set-up connects only the coding agents named", async () => {
    const setup = await machine();
    const environment = fakeSetupEnvironment();
    const asked: Array<readonly string[]> = [];
    const run = steps(setup, environment);
    const ui = fakeUi(["Yes, scan acme-api", "Yes, start Rerail"]);

    const last = await pickSetup(ui, args => { asked.push(args); return run(args); }, ["start", "--json", "--agents", "cursor"]);

    expect(last?.step).toBe("done");
    const [typescript] = repositoryPackVersions("typescript");
    expect(asked.slice(1)).toEqual([
      ["setup", "--agents", "cursor", "--json", "--answer", "yes", "--repo", setup.repo],
      ["setup", "--agents", "cursor", "--json", "--answer", "start", "--repo", setup.repo, "--packs", `typescript@${typescript!.version}`],
    ]);
    expect(environment.connections).toEqual([{ agents: ["cursor"], repoRoot: setup.repo }]);
    // The confirm screen names only what the answer connects, not every coding agent found.
    const connectedLine = ui.notices[1]!.message.split("\n").find(line => line.trimStart().startsWith("Will connect to"));
    expect(connectedLine).toBe("  Will connect to: Cursor");
    expect(connectedLine).not.toContain("Claude Code");
  });

  it("never installs the session's own package over the active one, so answering after /rerail-update keeps the update", async () => {
    const setup = await machine();
    // The session loaded 0.1.8; `/rerail-update` has since made this repository's version the active install.
    const sessionPackage = join(setup.root, "session-package");
    mkdirSync(join(sessionPackage, "dist"), { recursive: true });
    writeFileSync(join(sessionPackage, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "0.1.8" }));
    const updater = new ManagedUpdater({ home: setup.context.home, packageRoot: sessionPackage, packageVersion: "0.1.8" });
    const install = vi.spyOn(updater, "install").mockResolvedValue(undefined as never);
    const session: Machine = { ...setup, context: { home: setup.context.home, packageRoot: sessionPackage, updater } };

    const inRepo = await pickSetup(fakeUi(["Yes, scan acme-api", "Yes, start Rerail"]), steps(session, fakeSetupEnvironment()));
    // In the home folder, `start --json` hands over to set-up itself before any answer.
    const home = join(setup.root, "user");
    mkdirSync(home);
    stubUserHome(home);
    const other = gitRepository(join(setup.root, "acme-web"));
    const fromHome = await pickSetup(fakeUi(["Type the folder…", "Yes, start Rerail"], [other]), steps(session, fakeSetupEnvironment(), home));

    expect([inRepo?.step, fromHome?.step]).toEqual(["done", "done"]);
    expect(install).not.toHaveBeenCalled();
    expect(realpathSync(updater.currentLink)).toBe(setup.context.packageRoot);
  });
});
