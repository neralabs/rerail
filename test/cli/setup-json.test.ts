import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, realpathSync, writeFileSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { Readable, Writable } from "node:stream";
import { afterEach, describe, expect, it, vi } from "vitest";

// Set-up fetches rule packs through the fake environment's store: this repository's TypeScript pack.
import { runSetup, runSetupStep, setupPacks, startRerailStep, type SetupRequest } from "../../src/cli/repository-setup.js";
import { workspaceStartState, type RepositorySetupIo } from "../../src/runtime/index.js";
import { runSetupCommand, runSetupStepArgs, type SetupIo } from "../../src/cli/setup-cli.js";
import { commandLine } from "../../src/engine/index.js";
import { CONFIRM_PACKS_ANSWERS, NO_REPO_ANSWERS, READ_REPO_ANSWERS } from "../../src/harness/index.js";
import type { SetupQuestion, SetupStep } from "../../src/harness/index.js";
import { ManagedUpdater, missingClaudeHookScripts, registerHarnesses, type PackStore } from "../../src/setup/index.js";
import { directoryPackStore, REPOSITORY_CORE_VERSION, repositoryPackVersions } from "../support/directory-pack-store.js";
import { removeInstalledPacks } from "../support/installed-packs.js";
import { fakeSetupEnvironment, type FakeSetupEnvironment } from "../support/fake-setup-environment.js";
import { attachedPacks } from "../support/attached-packs.js";
import { removeFolder } from "../support/platform/remove-folder.js";
import { stubUserHome } from "../support/user-home.js";

const SETUP_TIMEOUT_MS = 120_000;
/** The pack set-up offers the TypeScript fixture, at the version its "Yes" answer carries (`--packs`). */
const TYPESCRIPT = repositoryPackVersions("typescript");
const temporaryDirectories: string[] = [];
afterEach(async () => {
  vi.restoreAllMocks();
  removeInstalledPacks();
  vi.unstubAllEnvs();
  await Promise.all(temporaryDirectories.splice(0).map(path => removeFolder(path)));
});

interface Fixture {
  root: string;
  databasePath: string;
  repo: string;
}

async function fixture(): Promise<Fixture> {
  const root = realpathSync(await mkdtemp(join(tmpdir(), "rerail-json-")));
  temporaryDirectories.push(root);
  return { root, databasePath: join(root, "home", "rerail.sqlite"), repo: gitRepository(join(root, "acme api")) };
}

function gitRepository(path: string): string {
  mkdirSync(path, { recursive: true });
  writeFileSync(join(path, "app.ts"), "export const hi = 1;\n");
  execFileSync("git", ["init", "-q", "-b", "main"], { cwd: path });
  execFileSync("git", ["add", "--", "app.ts"], { cwd: path });
  execFileSync("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@example.invalid", "commit", "-q", "-m", "base"], { cwd: path });
  return path;
}

function agentText(run: (io: RepositorySetupIo) => Promise<unknown>): Promise<string> {
  const said: string[] = [];
  return run({ lane: "agent", say: text => { said.push(text); } }).then(() => said.join("\n"));
}

function request(setup: Fixture, environment: FakeSetupEnvironment, extra: Partial<SetupRequest> = {}): SetupRequest {
  return { cwd: setup.repo, databasePath: setup.databasePath, environment, ...extra };
}

/** The agent lane's numbered answers and, after the outro, its numbered commands. */
function agentQuestion(text: string): { answers: string[]; commands: string[] } {
  const lines = text.split("\n");
  const outro = lines.findIndex(line => line.startsWith("Do not choose for them."));
  const commands = lines.slice(outro + 1).filter(line => /^\d+\. /u.test(line));
  const answers = lines.slice(outro - 1 - commands.length, outro - 1);
  return { answers, commands };
}

/** A `--json` answer's arguments back into the request set-up would parse from them. */
function requestFrom(args: readonly string[], setup: Fixture, environment: FakeSetupEnvironment, value?: string): SetupRequest {
  expect(args.slice(0, 2)).toEqual(["setup", "--json"]);
  const flags = new Map<string, string>();
  for (let index = 2; index < args.length; index += 2) flags.set(args[index]!, args[index + 1]!);
  const answer = flags.get("--answer");
  const repo = flags.get("--repo");
  return request(setup, environment, {
    ...(answer === undefined ? {} : { answer }),
    ...(repo === undefined ? {} : { repo }),
    ...(value === undefined ? {} : { repo: value }),
    ...setupPacks(flags.get("--packs"), answer),
  });
}

/** The same question in both lanes: the same answers in the same order, and each JSON answer runs the agent lane's command. */
function expectParity(question: SetupQuestion, agent: string, keys: readonly string[]): void {
  const { answers, commands } = agentQuestion(agent);
  expect(question.options.map(option => option.answer)).toEqual([...keys]);
  // The agent lane lines its hints up in one column; the words are the same.
  expect(question.options.map((option, index) => `${index + 1}. ${option.label}${option.detail === null ? "" : `  ${option.detail}`}`))
    .toEqual(answers.map(answer => answer.replace(/ {2,}/gu, "  ")));
  question.options.forEach((option, index) => {
    const command = commandLine("posix", ["rerail", "setup", ...option.next.args.slice(2)]);
    expect(commands[index]).toContain(command);
    if (option.input !== null) expect(commands[index]).toContain(`${command} ${option.input.flag} <`);
  });
  // The person's text in the JSON lane is the agent lane's, without the relay instructions or the question line.
  expect(agent).toContain(question.prompt);
}

function expectPersonText(step: SetupStep): void {
  expect(step.screen).not.toContain("Ask them this");
  expect(step.screen).not.toContain("run set-up again");
  expect(step.screen).not.toContain("Show the person");
  if (step.question !== null) expect(step.screen).not.toContain(step.question.prompt);
}

describe("rerail setup --json", { timeout: SETUP_TIMEOUT_MS }, () => {
  it("asks every question with the agent lane's answers, in its order, each running the agent lane's command", async () => {
    const setup = await fixture();
    const plain = join(setup.root, "downloads");
    mkdirSync(plain);
    const scenarios: Array<[Partial<SetupRequest>, SetupStep["step"], readonly string[]]> = [
      [{}, "read-repo", READ_REPO_ANSWERS],
      [{ answer: "yes", repo: setup.repo }, "confirm-packs", CONFIRM_PACKS_ANSWERS],
      [{ cwd: plain }, "no-repo", NO_REPO_ANSWERS],
    ];
    for (const [extra, step, keys] of scenarios) {
      const agent = await agentText(io => runSetup(io, request(setup, fakeSetupEnvironment(), extra)));
      const json = await runSetupStep(request(setup, fakeSetupEnvironment(), extra));
      expect(json.step).toBe(step);
      expect(json.question?.id).toBe(step);
      expectParity(json.question!, agent, keys);
      expectPersonText(json);
    }
    // Asking changes nothing: no database is written, so nothing is set up or started.
    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("stopped");
    expect(existsSync(setup.databasePath)).toBe(false);
  });

  it("follows its own next.args from the first question to Rerail on, with the agent lane's side effects", async () => {
    const setup = await fixture();
    const environment = fakeSetupEnvironment();

    const asked = await runSetupStep(request(setup, environment));
    expect(asked.screen).toContain("Your code stays on this computer.");
    const yes = asked.question!.options.find(option => option.answer === "yes")!;
    expect(yes.next.args).toEqual(["setup", "--json", "--answer", "yes", "--repo", setup.repo]);

    const packs = await runSetupStep(requestFrom(yes.next.args, setup, environment));
    expect(packs.step).toBe("confirm-packs");
    expect(packs.screen).toContain("Scanned acme api. 1 rule pack suggested for what it’s built with:");
    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("stopped");

    const start = packs.question!.options.find(option => option.answer === "start")!;
    const done = await runSetupStep(requestFrom(start.next.args, setup, environment));
    expect(done).toMatchObject({ step: "done", question: null });
    expect(done.screen).toContain("● Rerail is on in acme api · 1 rule pack,");
    expect(done.screen).toContain("── Good to know ──");
    expectPersonText(done);
    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("started");
    expect(attachedPacks(setup.repo, setup.databasePath)).toEqual(["typescript"]);
    expect(environment.connections).toEqual([{ agents: ["claude-code", "cursor"], repoRoot: setup.repo }]);
  });

  it("has the daemon open the dashboard, since a coding agent runs it, and ends on the dashboard's plain link", async () => {
    const setup = await fixture();
    const environment = fakeSetupEnvironment();
    const packs = await runSetupStep(request(setup, environment, { answer: "yes", repo: setup.repo }));
    const start = packs.question!.options.find(option => option.answer === "start")!;
    const done = await runSetupStep(requestFrom(start.next.args, setup, environment));
    expect(done).toMatchObject({ step: "done", question: null });
    // Set-up ends on the active install's daemon, replacing one of another package.
    expect(environment.pages).toEqual([expect.objectContaining({ page: "rules", open: "open", daemon: "active" })]);
    expect(done.screen).toContain("http://127.0.0.1:4737/#rules");
    expect(done.screen).toContain("Opening in your browser.");
  });

  it("installs, connects and turns on nothing when the person answers not now", async () => {
    const setup = await fixture();
    const environment = fakeSetupEnvironment();
    const packs = await runSetupStep(request(setup, environment, { answer: "yes", repo: setup.repo }));
    const notNow = packs.question!.options.find(option => option.answer === "not-now")!;
    expect(notNow).toMatchObject({ label: "Not now", detail: "nothing is turned on", next: { args: ["setup", "--json", "--answer", "not-now"] } });

    const done = await runSetupStep(requestFrom(notNow.next.args, setup, environment));
    expect(done).toMatchObject({ step: "done", question: null });
    expect(done.screen).toContain("Set-up stopped. No rule packs were installed and nothing was turned on.");
    expectPersonText(done);
    expect(environment.connections).toEqual([]);
    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("stopped");
    expect(existsSync(setup.databasePath)).toBe(false);
  });

  it("takes a folder for E3's first answer, and reports a bad answer as an error step", async () => {
    const setup = await fixture();
    const plain = join(setup.root, "downloads");
    mkdirSync(plain);
    const environment = fakeSetupEnvironment();
    const where = await runSetupStep(request(setup, environment, { cwd: plain }));
    const folder = where.question!.options[0]!;
    expect(folder).toMatchObject({ answer: "folder", next: { args: ["setup", "--json"] }, input: { flag: "--repo", prompt: "Which folder?" } });
    const read = await runSetupStep({ ...requestFrom(folder.next.args, setup, environment, setup.repo), cwd: plain });
    expect(read.step).toBe("confirm-packs");

    expect(await runSetupStep(request(setup, environment, { answer: "maybe" }))).toEqual({
      step: "error",
      screen: expect.stringContaining("Unknown answer: maybe"),
      question: null,
    });
  });

  it("starts each answer's arguments with the base it is given, such as the port", async () => {
    const setup = await fixture();
    const step = await runSetupStep(request(setup, fakeSetupEnvironment(), { nextArgs: ["setup", "--port", "4999", "--json"] }));
    expect(step.question!.options[0]!.next.args).toEqual(["setup", "--port", "4999", "--json", "--answer", "yes", "--repo", setup.repo]);
  });
});

describe("rerail start --json", { timeout: SETUP_TIMEOUT_MS }, () => {
  it("asks the set-up's first question where the repository is not set up, and says it is on where it is", async () => {
    const setup = await fixture();
    const environment = fakeSetupEnvironment();
    const first = await startRerailStep(setup.repo, { databasePath: setup.databasePath, environment });
    expect(first.step).toBe("read-repo");
    expect(first.question!.options.map(option => option.next.args[0])).toEqual(["setup", "setup", "setup"]);
    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("stopped");

    await runSetup({ lane: "agent", say: () => {} }, request(setup, environment, { answer: "start", repo: setup.repo, packs: TYPESCRIPT }));
    const again = await startRerailStep(setup.repo, { databasePath: setup.databasePath, environment });
    expect(again).toMatchObject({ step: "done", question: null });
    expect(again.screen.split("\n")[0]).toMatch(/^● Rerail is already on in acme api\. \d+ rules are on\.$/u);
  });

  it("ends on the rules dashboard's link, scoped to the repository, where it is set up already", async () => {
    const setup = await fixture();
    const environment = fakeSetupEnvironment();
    await runSetup({ lane: "agent", say: () => {} }, request(setup, environment, { answer: "start", repo: setup.repo, packs: TYPESCRIPT }));
    const { repositoryKey } = environment.pages.at(-1)!;

    const step = await startRerailStep(setup.repo, { databasePath: setup.databasePath, environment });
    expect(step).toMatchObject({ step: "done", question: null });
    expect(step.screen.split("\n").at(-1)).toBe("  http://127.0.0.1:4737/#rules");
    // From whichever daemon runs, as `rerail start` without `--json` ends.
    expect(environment.pages.at(-1)).toEqual({ repoRoot: setup.repo, repositoryKey, page: "rules", open: "link", daemon: "running" });
  });

  // A daemon that refused or failed its start, or under RERAIL_AUTOSTART=0 one that runs but does not answer: the link
  // opens only once one answers.
  it("ends on the link and why no daemon serves it, where none could be had", async () => {
    const setup = await fixture();
    await runSetup({ lane: "agent", say: () => {} }, request(setup, fakeSetupEnvironment(), { answer: "start", repo: setup.repo, packs: TYPESCRIPT }));
    const reason = "The dashboard did not start: RERAIL_AUTOSTART=0 keeps set-up from starting it";

    const step = await startRerailStep(setup.repo, { databasePath: setup.databasePath, environment: fakeSetupEnvironment({ noDaemon: reason }) });
    expect(step).toMatchObject({ step: "done", question: null });
    expect(step.screen.split("\n").slice(-2)).toEqual(["  http://127.0.0.1:4737/#rules", `  △ ${reason}`]);
  });

  // OMP's and Pi's `/rerail-start` shows this step: a link no daemon serves would refuse the connection, and the line
  // says how to start one.
  it("ends on the line saying no daemon runs, in place of the link and its reason, where RERAIL_AUTOSTART left it none", async () => {
    const setup = await fixture();
    await runSetup({ lane: "agent", say: () => {} }, request(setup, fakeSetupEnvironment(), { answer: "start", repo: setup.repo, packs: TYPESCRIPT }));
    const environment = fakeSetupEnvironment({ notRunning: "The Rerail daemon is not running." });

    const step = await startRerailStep(setup.repo, { databasePath: setup.databasePath, environment });
    expect(step).toMatchObject({ step: "done", question: null });
    expect(step.screen.split("\n").at(-1)).toBe("  △ The Rerail daemon is not running.");
    expect(step.screen).not.toMatch(/127\.0\.0\.1:4737|did not start/u);
  });

  it("takes `--relay`, as `/rerail-start` passes it, and answers in JSON", async () => {
    const setup = await fixture();
    const home = join(setup.root, "home");
    const packageRoot = join(setup.root, "package");
    const context = { home, packageRoot, updater: new ManagedUpdater({ home, packageRoot, packageVersion: REPOSITORY_CORE_VERSION }) };
    const place = { cwd: setup.repo, databasePath: setup.databasePath, environment: () => fakeSetupEnvironment() };
    const step = await runSetupStepArgs(["start", "--relay", "--json"], context, place);
    expect(step.step).toBe("read-repo");
    expect(step.question!.options[0]!.next.args).toEqual(["setup", "--database", setup.databasePath, "--json", "--answer", "yes", "--repo", setup.repo]);
  });

  it("asks first whether Rerail may read sessions, and its yes still asks before reading the folder start ran for", async () => {
    const setup = await fixture();
    const plain = join(setup.root, "notes");
    mkdirSync(plain);
    const environment = fakeSetupEnvironment({ sessionsApproved: false });
    const first = await startRerailStep(plain, { databasePath: setup.databasePath, environment });
    expect(first.step).toBe("sessions");
    const allow = first.question!.options.find(option => option.answer === "allow")!;
    expect(allow.next.args).toEqual(["setup", "--json", "--answer", "allow", "--repo", plain]);

    // Outside Git the folder is still the one asked about, and naming it in the allow answer reads nothing yet.
    const next = await runSetupStep(request(setup, environment, { cwd: setup.root, answer: "allow", repo: plain }));
    expect(next.step).toBe("read-repo");
    expect(next.question!.options[0]!.next.args).toEqual(["setup", "--json", "--answer", "yes", "--repo", plain]);
    expect(environment.connections).toEqual([]);

    // No takes the yes back, so the next set-up asks again.
    expect((await runSetupStep(request(setup, environment, { answer: "decline" }))).step).toBe("done");
    expect((await startRerailStep(plain, { databasePath: setup.databasePath, environment })).step).toBe("sessions");
  });
});

describe("rerail setup, the command", { timeout: SETUP_TIMEOUT_MS }, () => {
  async function commandFixture(approved = true): Promise<{ setup: Fixture; context: { home: string; packageRoot: string; updater: ManagedUpdater; packs: PackStore }; said: string[]; io: SetupIo }> {
    const setup = await fixture();
    const home = join(setup.root, "home");
    const packageRoot = join(setup.root, "package");
    mkdirSync(join(packageRoot, "dist"), { recursive: true });
    writeFileSync(join(packageRoot, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: REPOSITORY_CORE_VERSION }));
    // The one approval set-up asks for first; the tests of the later questions start past it.
    if (approved) {
      mkdirSync(home, { recursive: true });
      writeFileSync(join(home, "consent.json"), JSON.stringify({ sessions: { approvedAt: "2026-10-16T00:00:00.000Z" } }));
    }
    vi.stubEnv("RERAIL_HOME", home);
    stubUserHome(join(setup.root, "user"));
    vi.spyOn(process, "cwd").mockReturnValue(setup.repo);
    const said: string[] = [];
    const io: SetupIo = { lane: "agent", say: text => { said.push(text); }, close: () => {} };
    return { setup, context: { home, packageRoot, updater: new ManagedUpdater({ home, packageRoot, packageVersion: REPOSITORY_CORE_VERSION }), packs: directoryPackStore(undefined, ["typescript"]) }, said, io };
  }

  it("asks once whether Rerail may read sessions, connects nothing on no, and remembers yes", async () => {
    const { setup, context, said, io } = await commandFixture(false);
    await context.updater.activateRoot(context.packageRoot);

    expect(await runSetupCommand(["--json", "--repo", setup.repo], context, io)).toBe(0);
    const asked = JSON.parse(said[0]!) as SetupStep;
    expect(asked.step).toBe("sessions");
    expect(asked.question!.options.map(option => option.next.args)).toEqual([
      ["setup", "--json", "--answer", "allow", "--repo", setup.repo],
      ["setup", "--json", "--answer", "decline"],
    ]);

    said.length = 0;
    expect(await runSetupCommand(["--json", "--answer", "decline"], context, io)).toBe(0);
    expect(JSON.parse(said[0]!)).toMatchObject({ step: "done", screen: expect.stringContaining("Set-up stopped."), question: null });
    expect(existsSync(join(context.home, "consent.json"))).toBe(false);
    expect(workspaceStartState(setup.repo, join(context.home, "rerail.sqlite"))).toBe("stopped");

    // Yes carries on to the folder it was named, still asking before reading it, and set-up never asks again.
    said.length = 0;
    expect(await runSetupCommand(["--json", "--answer", "allow", "--repo", setup.repo], context, io)).toBe(0);
    expect((JSON.parse(said[0]!) as SetupStep).step).toBe("read-repo");
    said.length = 0;
    expect(await runSetupCommand(["--json"], context, io)).toBe(0);
    expect((JSON.parse(said[0]!) as SetupStep).step).toBe("read-repo");
  });

  it("with `--allow-sessions`, sets a repository up in one run, and fails loudly where it stops at a question", async () => {
    const { setup, context, said, io } = await commandFixture(false);
    await context.updater.activateRoot(context.packageRoot);
    const script = ["--allow-sessions", "--answer", "pick-myself", "--repo", setup.repo];
    const stoppedLine = "Set-up stopped at the question above, so Rerail is not on yet. Answer it in the same command: add the --answer it names, and --packs for the rule packs.";

    // Without `--packs` the run stops at the packs question: the yes is kept, but nothing is on, and the run fails.
    expect(await runSetupCommand(script, context, io)).toBe(1);
    expect(existsSync(join(context.home, "consent.json"))).toBe(true);
    expect(said.join("\n")).toContain("Which rule packs should Rerail start with in acme api?");
    expect(said.at(-1)).toBe(stoppedLine);
    said.length = 0;
    expect(await runSetupCommand(["--json", ...script], context, io)).toBe(1);
    const step = JSON.parse(said[0]!) as SetupStep;
    expect(step.step).toBe("pick-packs");
    expect(step.screen.split("\n").at(-1)).toBe(stoppedLine);
    expect(workspaceStartState(setup.repo, join(context.home, "rerail.sqlite"))).toBe("stopped");

    // With them, the same command installs the packs and starts, exiting 0.
    said.length = 0;
    expect(await runSetupCommand([...script, "--packs", `typescript@${TYPESCRIPT[0]!.version}`], context, io)).toBe(0);
    expect(said.join("\n")).not.toContain(stoppedLine);
    expect(workspaceStartState(setup.repo, join(context.home, "rerail.sqlite"))).toBe("started");
  });

  it("refuses `--allow-sessions` with `--answer decline` before anything changes", async () => {
    const { context, said, io } = await commandFixture(false);
    const install = vi.spyOn(context.updater, "install").mockResolvedValue(undefined as never);
    expect(await runSetupCommand(["--json", "--allow-sessions", "--answer", "decline"], context, io)).toBe(1);
    expect(JSON.parse(said[0]!)).toMatchObject({ step: "error", screen: expect.stringContaining("can’t go with --answer decline"), question: null });
    expect(install).not.toHaveBeenCalled();
    expect(existsSync(join(context.home, "consent.json"))).toBe(false);
  });

  it("says Rerail is installed only on the run that installed it", async () => {
    const installing = await commandFixture();
    const install = vi.spyOn(installing.context.updater, "install").mockResolvedValue(undefined as never);
    expect(await runSetupCommand([], installing.context, installing.io)).toBe(0);
    expect(install).toHaveBeenCalledOnce();
    expect(installing.said[0]).toBe("Rerail is installed. Nothing is on yet, and your code is untouched.");

    const installed = await commandFixture();
    await installed.context.updater.activateRoot(installed.context.packageRoot);
    const reinstall = vi.spyOn(installed.context.updater, "install");
    expect(await runSetupCommand([], installed.context, installed.io)).toBe(0);
    expect(reinstall).not.toHaveBeenCalled();
    expect(installed.said.join("\n")).not.toContain("Rerail is installed");
    expect(installed.said.join("\n")).toContain("Find rule packs for acme api?");
  });

  it("installs the GPU kernels package again on `rerail setup` run from the active version, and not on an answer run", async () => {
    const { setup, context, io } = await commandFixture();
    await context.updater.activateRoot(context.packageRoot);
    const gpuKernels = vi.fn(async () => "GPU kernels: installed for this machine's GPU");
    const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    expect(await runSetupCommand([], { ...context, gpuKernels }, io)).toBe(0);
    expect(gpuKernels).toHaveBeenCalledExactlyOnceWith(context.home, REPOSITORY_CORE_VERSION);
    expect(stderr).toHaveBeenCalledWith("GPU kernels: installed for this machine's GPU\n");
    // An answer, one run per question, leaves it to the run that asked.
    expect(await runSetupCommand(["--json", "--repo", setup.repo], { ...context, gpuKernels }, io)).toBe(0);
    expect(gpuKernels).toHaveBeenCalledOnce();
  });

  it("names the repo Rerail is on in already when it installs where no repo is, instead of saying nothing is on", async () => {
    const { setup, context, said, io } = await commandFixture();
    vi.spyOn(context.updater, "install").mockResolvedValue(undefined as never);
    expect(await runSetupCommand(["--answer", "pick-myself", "--repo", setup.repo, "--packs", `typescript@${TYPESCRIPT[0]!.version}`], context, io)).toBe(0);
    expect(workspaceStartState(setup.repo, join(context.home, "rerail.sqlite"))).toBe("started");

    // An update run from a folder that is no repo, the home folder say: the install line names where Rerail is on.
    const plain = join(setup.root, "downloads");
    mkdirSync(plain);
    vi.spyOn(process, "cwd").mockReturnValue(plain);
    said.length = 0;
    expect(await runSetupCommand(["--json"], context, io)).toBe(0);
    const step = JSON.parse(said[0]!) as SetupStep;
    expect(step.step).toBe("no-repo");
    expect(step.screen.split("\n")[0]).toBe("Rerail is installed. It is already on in acme api.");
  });

  it("installs a version again once the managed install's version folders are gone, so Claude Code's scripts are back", async () => {
    const { setup, context, io } = await commandFixture();
    // The registry as the updater's tests stand it in: each version it serves holds the scripts a registration names.
    const scripts = [["harness", "hook-launcher.js"], ["hosts", "claude", "claude-hook.js"], ["hosts", "claude", "claude-status.js"], ["hosts", "claude", "claude-status.sh"]];
    const updater = new ManagedUpdater({
      home: context.home,
      packageRoot: context.packageRoot,
      packageVersion: REPOSITORY_CORE_VERSION,
      registry: {
        resolveVersion: async () => REPOSITORY_CORE_VERSION,
        installVersion: async (version, prefix) => {
          const root = join(prefix, "node_modules", "@neralabs", "rerail");
          for (const script of scripts) {
            mkdirSync(join(root, "dist", ...script.slice(0, -1)), { recursive: true });
            writeFileSync(join(root, "dist", ...script), "");
          }
          writeFileSync(join(root, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version }));
        },
      },
      validateInstallation: async () => {},
    });
    // Set up and used: a version installed, and Claude Code connected to `current`.
    await updater.install();
    const user = join(setup.root, "user");
    mkdirSync(join(user, ".claude"), { recursive: true });
    await registerHarnesses({ root: updater.currentLink, home: user, harnesses: ["claude-code"] });
    expect(missingClaudeHookScripts(user)).toEqual([]);
    // The version folders deleted by hand or by a clean-up tool: `current` dangles and every script is gone.
    await removeFolder(updater.versionsRoot);
    expect(missingClaudeHookScripts(user)).not.toEqual([]);

    expect(await runSetupCommand([], { ...context, updater }, io)).toBe(0);
    expect(missingClaudeHookScripts(user)).toEqual([]);
  });

  it("prints exactly one JSON step and nothing else, the install line inside it", async () => {
    const { context, said, io, setup } = await commandFixture();
    vi.spyOn(context.updater, "install").mockResolvedValue(undefined as never);
    expect(await runSetupCommand(["--json", "--port", "4999"], context, io)).toBe(0);
    expect(said).toHaveLength(1);
    const step = JSON.parse(said[0]!) as SetupStep;
    expect(step.step).toBe("read-repo");
    expect(step.screen.split("\n")[0]).toBe("Rerail is installed. Nothing is on yet, and your code is untouched.");
    expect(step.question!.options[0]!.next.args).toEqual(["setup", "--port", "4999", "--json", "--answer", "yes", "--repo", setup.repo]);

    said.length = 0;
    expect(await runSetupCommand(["--json", "--answer", "maybe"], context, io)).toBe(1);
    expect(said).toHaveLength(1);
    expect(JSON.parse(said[0]!)).toMatchObject({ step: "error", question: null });

    said.length = 0;
    expect(await runSetupCommand(["--json"], context, io, "v22.11.0")).toBe(1);
    expect(JSON.parse(said[0]!)).toMatchObject({ step: "error", screen: expect.stringContaining("Rerail needs Node 24 or newer") });
  });

  it("carries `--agents` into every answer, in both lanes", async () => {
    const { context, said, io, setup } = await commandFixture();
    await context.updater.activateRoot(context.packageRoot);
    expect(await runSetupCommand(["--agents", "Cursor", "--answer", "yes", "--repo", setup.repo], context, io)).toBe(0);
    const { commands } = agentQuestion(said.join("\n"));
    expect(commands).toHaveLength(3);
    for (const command of commands) expect(command).toContain("setup --relay --agents cursor --answer ");

    said.length = 0;
    expect(await runSetupCommand(["--json", "--agents", "cursor", "--answer", "yes", "--repo", setup.repo], context, io)).toBe(0);
    const step = JSON.parse(said[0]!) as SetupStep;
    expect(step.question!.options.map(option => option.next.args.slice(0, 4))).toEqual(Array(3).fill(["setup", "--agents", "cursor", "--json"]));
    expect(step.screen).toMatch(/^ {2}Will connect to: Cursor$/mu);
  });

  it("carries `--agents none` into every answer, in both lanes, and says it connects none", async () => {
    const { context, said, io, setup } = await commandFixture();
    await context.updater.activateRoot(context.packageRoot);
    mkdirSync(join(setup.root, "user", ".claude"), { recursive: true });
    expect(await runSetupCommand(["--agents", "none", "--answer", "yes", "--repo", setup.repo], context, io)).toBe(0);
    const { commands } = agentQuestion(said.join("\n"));
    expect(commands).toHaveLength(3);
    for (const command of commands) expect(command).toContain("setup --relay --agents none --answer ");
    expect(said.join("\n")).toMatch(/^ {2}Will connect to: no coding agent \(--agents none\)$/mu);

    said.length = 0;
    expect(await runSetupCommand(["--json", "--agents", "none", "--answer", "yes", "--repo", setup.repo], context, io)).toBe(0);
    const step = JSON.parse(said[0]!) as SetupStep;
    expect(step.question!.options.map(option => option.next.args.slice(0, 4))).toEqual(Array(3).fill(["setup", "--agents", "none", "--json"]));
    expect(step.screen).toMatch(/^ {2}Will connect to: no coding agent \(--agents none\)$/mu);
  });

  it("asks the confirm question again for an answer's unknown coding agents, in both lanes", async () => {
    const { context, said, io, setup } = await commandFixture();
    await context.updater.activateRoot(context.packageRoot);
    const answer = ["--agents", "only Claude Code", "--answer", "start", "--repo", setup.repo];
    expect(await runSetupCommand(answer, context, io)).toBe(0);
    expect(said.join("\n")).toContain("Unknown coding agent: only Claude Code.");
    expect(said.join("\n")).toContain("Start Rerail in acme api with this rule pack?");

    said.length = 0;
    expect(await runSetupCommand(["--json", ...answer], context, io)).toBe(0);
    const step = JSON.parse(said[0]!) as SetupStep;
    expect(step.step).toBe("confirm-packs");
    expect(step.screen).toContain("Unknown coding agent: only Claude Code.");
    // The next answer carries no rejected agents.
    expect(step.question!.options[0]!.next.args).not.toContain("--agents");
    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("stopped");
  });

  /** A coding agent's pseudo-terminal, or a person's terminal: a TTY on stdout and (unless piped) stdin, which reaches its end at once. */
  function terminal(stdinIsTTY = true): { output: () => string; listenedToStdin: () => boolean } {
    const written: string[] = [];
    const stdin = Object.assign(Readable.from([]), { isTTY: stdinIsTTY, setRawMode: vi.fn() });
    const listen = vi.spyOn(stdin, "on");
    const stdout = Object.assign(new Writable({ write(chunk, _encoding, done) { written.push(String(chunk)); done(); } }), { isTTY: true });
    vi.spyOn(process, "stdin", "get").mockReturnValue(stdin as unknown as typeof process.stdin);
    vi.spyOn(process, "stdout", "get").mockReturnValue(stdout as unknown as typeof process.stdout);
    return { output: () => written.join(""), listenedToStdin: () => listen.mock.calls.length > 0 };
  }

  it("with `--relay`, asks for a coding agent to relay from a terminal, never reads stdin, and every answer keeps `--relay`", async () => {
    const { context, setup } = await commandFixture();
    await context.updater.activateRoot(context.packageRoot);
    const tty = terminal();
    expect(await runSetupCommand(["--relay"], context)).toBe(0);
    const asked = agentQuestion(tty.output());
    expect(tty.output()).toContain("Ask them this, as written");
    expect(asked.commands).toHaveLength(3);
    for (const command of asked.commands) expect(command).toContain("setup --relay --");

    // The coding agent runs the answer as printed: the next question is the agent lane's too.
    const next = terminal();
    expect(await runSetupCommand(["--relay", "--answer", "yes", "--repo", setup.repo], context)).toBe(0);
    const confirm = agentQuestion(next.output());
    expect(confirm.commands).toHaveLength(3);
    for (const command of confirm.commands) expect(command).toContain("setup --relay --answer ");
    expect(tty.listenedToStdin() || next.listenedToStdin()).toBe(false);
  });

  it("asks about sessions like the one it is read in only where a coding agent relays set-up, not where stdin is piped", async () => {
    const { context, io, said } = await commandFixture(false);
    await context.updater.activateRoot(context.packageRoot);
    const inSession = "OK for Rerail to read coding agent sessions like this one?";
    const fromTerminal = "OK for Rerail to read your coding agent sessions?";

    const relayed = terminal();
    expect(await runSetupCommand(["--relay"], context)).toBe(0);
    expect(relayed.output()).toContain(inSession);

    expect(await runSetupCommand(["--json"], context, io)).toBe(0);
    const step = JSON.parse(said[0]!) as SetupStep;
    expect(step.step).toBe("sessions");
    expect(step.question!.prompt).toBe(inSession);

    // `rerail setup | tee setup.log` gets the agent lane's stops, but no coding agent is relaying it.
    const piped = terminal(false);
    expect(await runSetupCommand([], context)).toBe(0);
    expect(piped.output()).toContain(fromTerminal);
    expect(piped.output()).not.toContain(inSession);
  });

  it("asks a person at a terminal there, and a piped stdin gets the coding agent's questions instead", async () => {
    const { context } = await commandFixture();
    await context.updater.activateRoot(context.packageRoot);
    const person = terminal();
    // The terminal lane waits on stdin; this one ends at once, so set-up stops at its first question.
    expect(await runSetupCommand([], context)).toBe(1);
    expect(person.listenedToStdin()).toBe(true);
    expect(person.output()).toContain("Find rule packs for acme api?");
    // A question there is a menu the arrow keys move through.
    expect(person.output()).toContain("↑↓ to move, Enter to choose, or type a number:");
    expect(person.output()).not.toContain("Ask them this");

    const piped = terminal(false);
    expect(await runSetupCommand([], context)).toBe(0);
    expect(piped.listenedToStdin()).toBe(false);
    const relayed = agentQuestion(piped.output()).commands;
    expect(relayed).toHaveLength(3);
    for (const command of relayed) expect(command).toContain("setup --relay --");
  });

  it("installs over another active version on a fresh run only, never on an answer", async () => {
    const { context, io, setup } = await commandFixture();
    // The active install is another version: the one `/rerail-update` installed after this package was loaded.
    const updated = join(setup.root, "updated");
    mkdirSync(join(updated, "dist"), { recursive: true });
    writeFileSync(join(updated, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "2.0.0" }));
    await context.updater.activateRoot(updated);
    const install = vi.spyOn(context.updater, "install").mockResolvedValue(undefined as never);

    expect(await runSetupCommand(["--answer", "yes", "--repo", setup.repo], context, io)).toBe(0);
    expect(await runSetupCommand(["--json", "--answer", "yes", "--repo", setup.repo], context, io)).toBe(0);
    expect(install).not.toHaveBeenCalled();

    expect(await runSetupCommand([], context, io)).toBe(0);
    expect(install).toHaveBeenCalledOnce();
  });
});
