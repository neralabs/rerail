import { mkdir, mkdtemp, readFile, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, join, resolve } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
const mocks = vi.hoisted(() => ({ summary: vi.fn(), rulesDashboard: vi.fn(), openDashboardThroughDaemon: vi.fn() }));
// `readRerailSummary` stays real unless a test gives its answer once: with an empty Rerail home no daemon answers.
vi.mock("../../src/presentation/session-presentation.js", async () => {
  const actual = await vi.importActual<typeof import("../../src/presentation/session-presentation.js")>("../../src/presentation/session-presentation.js");
  mocks.summary.mockImplementation(actual.readRerailSummary);
  return { readRerailSummary: mocks.summary, readRulesDashboard: mocks.rulesDashboard };
});
vi.mock("../../src/runtime/daemon-control.js", async () => ({
  ...await vi.importActual<Record<string, unknown>>("../../src/runtime/daemon-control.js"),
  openDashboardThroughDaemon: mocks.openDashboardThroughDaemon,
}));
import { shellWord } from "../../src/engine/index.js";
import { RERAIL_COMMANDS } from "../../src/harness/rerail-commands.js";
import {
  registerHostCommands,
  type HostCommandHost,
  type HostCommandContext,
  type HostCommandOptions,
} from "../../src/harness/host-commands.js";
import { SETUP_CANCELLED } from "../../src/harness/setup-picker.js";
import { posixShell } from "../support/platform/posix-shell.js";
import { removeFolder } from "../support/platform/remove-folder.js";

const temporaryDirectories: string[] = [];

beforeEach(() => {
  mocks.openDashboardThroughDaemon.mockResolvedValue({ opening: "system-browser" });
});

afterEach(async () => {
  vi.unstubAllEnvs();
  vi.clearAllMocks();
  await Promise.all(temporaryDirectories.splice(0).map(path => removeFolder(path)));
});

function commandHarness(options: Partial<HostCommandOptions> = {}, choice?: string, confirmed = false, selecting: (title: string) => void = () => {}) {
  const commands = new Map<string, Parameters<HostCommandHost["registerCommand"]>[1]>();
  const sent: string[] = [];
  registerHostCommands({
    registerCommand(name, command) { commands.set(name, command); },
    sendUserMessage(content) { sent.push(content); },
  }, {
    packageRoot: resolve("."),
    cwd: () => "/workspace/acme-web",
    sessionId: () => "session-1",
    ...options,
  });
  const notices: Array<{ message: string; level: string }> = [];
  const selections: string[][] = [];
  const confirmations: Array<{ title: string; message: string }> = [];
  const ctx: HostCommandContext = {
    ui: {
      notify(message, level) { notices.push({ message, level }); },
      select: async (title, labels) => { selecting(title); selections.push(labels); return choice; },
      input: async () => undefined,
      confirm: async (title, message) => { confirmations.push({ title, message }); return confirmed; },
    },
  };
  return { commands, run: (name: string, args = "") => commands.get(name)!.handler(args, ctx), notices, sent, selections, confirmations };
}

/** A package root whose launcher, `dist/cli/cli.js <args>`, runs `script` as `sh` with those arguments. */
async function launcherPackage(script: string): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "rerail-command-launcher-"));
  temporaryDirectories.push(root);
  await mkdir(join(root, "dist", "cli"), { recursive: true });
  await writeFile(join(root, "dist", "cli", "cli.js"), [
    "const { spawnSync } = require(\"node:child_process\");",
    `const result = spawnSync(${JSON.stringify(posixShell())}, ["-c", ${JSON.stringify(`set -eu\n${script}\n`)}, "sh", ...process.argv.slice(2)], { stdio: "inherit" });`,
    "process.exit(result.status ?? 1);",
    "",
  ].join("\n"));
  return root;
}

describe("Rerail commands in OMP and Pi", () => {
  it("registers exactly the Rerail commands, with the catalog's descriptions", () => {
    const { commands } = commandHarness();
    expect([...commands.keys()].sort()).toEqual(RERAIL_COMMANDS.map(command => command.name).sort());
    for (const { name, description } of RERAIL_COMMANDS) expect(commands.get(name)?.description).toBe(description);
  });
});

/** `/rerail`'s read of a session in `status`, with no counts and no rules page. */
function withSession({ status, repositoryState }: { status: string; repositoryState: string | null }) {
  return { presentation: { status, text: "", url: null, parts: [], presence: "compact", repositoryState, counts: null }, repositoryState, rulesUrl: null };
}

/** `/rerail`'s read of a session Rerail is on in, with its counts and the rules page the daemon's answer gives. */
function sessionOn(counts: { rules: number; steered: number }, rulesUrl: string | null) {
  return {
    presentation: {
      status: "on", text: "", url: "http://127.0.0.1:4737/?sessionId=session-1&host=omp#sessions", parts: [],
      presence: "compact", repositoryState: "started", counts,
    },
    repositoryState: "started",
    rulesUrl,
  };
}

describe("/rerail", () => {
  it("says what Rerail is doing in this session, then lists every command", async () => {
    mocks.summary.mockResolvedValueOnce(sessionOn({ rules: 26, steered: 1 }, "http://127.0.0.1:4737/#rules"));
    const { run, notices } = commandHarness();
    await run("rerail");
    expect(mocks.summary).toHaveBeenCalledWith({
      host: "omp", sessionId: "session-1", cwd: "/workspace/acme-web", startState: expect.any(Function),
    });
    // The one read gives the rules page too.
    expect(mocks.rulesDashboard).not.toHaveBeenCalled();
    const [notice] = notices;
    expect(notice?.level).toBe("info");
    expect(notice?.message).toContain([
      "● Rerail is on in this repo · acme-web",
      "  26 rules · steered 1× in this session",
      "  See what it logged → http://127.0.0.1:4737/?sessionId=session-1&host=omp#sessions",
    ].join("\n"));
    for (const { name } of RERAIL_COMMANDS.filter(command => command.name !== "rerail")) expect(notice?.message).toContain(`/${name} `);
    expect(notice?.message).not.toContain("rerail-test");
  });

  it("answers /rerail-help exactly as /rerail", async () => {
    const read = sessionOn({ rules: 26, steered: 1 }, "http://127.0.0.1:4737/#rules");
    mocks.summary.mockResolvedValueOnce(read).mockResolvedValueOnce(read);
    const { run, notices } = commandHarness();
    await run("rerail");
    await run("rerail-help");
    expect(notices).toHaveLength(2);
    expect(notices[1]).toEqual(notices[0]);
    expect(notices[0]?.message).toContain("/rerail-help         show a list of commands");
  });

  it("says Rerail is not on here, and how to start it, where it is stopped", async () => {
    mocks.summary.mockResolvedValueOnce(withSession({ status: "not-on-here", repositoryState: "stopped" }));
    const { run, notices } = commandHarness();
    await run("rerail");
    expect(notices[0]?.message.split("\n").slice(0, 2)).toEqual(["○ Rerail is not on in acme-web.", "  Start it with /rerail-start."]);
  });

  it.each([
    { state: "stopped", running: false },
    { state: "started", running: true },
  ])("with no daemon and no session, asks the launcher whether Rerail is on here ($state)", async ({ state, running }) => {
    const home = await mkdtemp(join(tmpdir(), "rerail-command-home-"));
    temporaryDirectories.push(home);
    vi.stubEnv("RERAIL_HOME", home);
    const root = await launcherPackage(`[ "$1" = state ]\nprintf '${state}\\n'`);
    const { run, notices } = commandHarness({ packageRoot: root, cwd: () => root, sessionId: () => undefined });
    await run("rerail");
    expect(notices[0]?.message.split("\n").slice(0, 2)).toEqual(running
      ? ["✕ Rerail is not running.", "  Start it with `rerail daemon start` in a terminal."]
      : [`○ Rerail is not on in ${basename(root)}.`, "  Start it with /rerail-start."]);
  });

  it("says a started repository that is not set up checks no rules, and how to set it up", async () => {
    mocks.summary.mockResolvedValueOnce(withSession({ status: "not-set-up", repositoryState: "not-set-up" }));
    const { run, notices } = commandHarness();
    await run("rerail");
    expect(notices[0]?.message.split("\n").slice(0, 2)).toEqual([
      "○ Rerail is on in acme-web, which is not set up yet: no rules are checked.",
      "  Set it up with /rerail-start (rerail start).",
    ]);
  });

  it("says /rerail-start accepts a checkout no person accepted, since it runs as the person here", async () => {
    const read = withSession({ status: "not-set-up", repositoryState: "not-set-up" });
    mocks.summary.mockResolvedValueOnce({ ...read, presentation: { ...read.presentation, accepted: false } });
    const { run, notices } = commandHarness();
    await run("rerail");
    expect(notices[0]?.message.split("\n").slice(0, 2)).toEqual([
      "○ Rerail is on in acme-web, but no rules are checked: a coding agent's session recorded this checkout, and no person accepted it.",
      "  Accept it with /rerail-start, or `rerail start` here in a terminal of your own.",
    ]);
  });

  it("says a daemon that did not answer in time is running, and asks it nothing more", async () => {
    mocks.summary.mockResolvedValueOnce(withSession({ status: "not-answering", repositoryState: null }));
    const session = commandHarness();
    await session.run("rerail");
    mocks.summary.mockResolvedValueOnce({ presentation: null, repositoryState: "not-answering", rulesUrl: null });
    const withoutSession = commandHarness({ sessionId: () => undefined });
    await withoutSession.run("rerail");
    for (const { notices } of [session, withoutSession]) {
      expect(notices[0]?.message.split("\n").slice(0, 2)).toEqual([
        "● Rerail is running, but its daemon did not answer in time.",
        "  Ask again in a moment; if it keeps happening, run `rerail status` in a terminal.",
      ]);
    }
    // The dashboard read would wait out its own 2 seconds too, for a link these lines do not show.
    expect(mocks.rulesDashboard).not.toHaveBeenCalled();
  });

  it("hands the session read the launcher's start state for when no daemon answers", async () => {
    const root = await launcherPackage(`[ "$1" = state ]\nprintf 'stopped\\n'`);
    mocks.summary.mockResolvedValueOnce(withSession({ status: "not-on-here", repositoryState: "stopped" }));
    const { run } = commandHarness({ packageRoot: root, cwd: () => root });
    await run("rerail");
    const [request] = mocks.summary.mock.calls[0] as [{ startState: () => Promise<string> }];
    expect(await request.startState()).toBe("stopped");
  });
});

describe("/rerail-manage", () => {
  const scoped = "http://127.0.0.1:4737/?repository=remote%3Agithub.com%2Facme%2Fapp&checkout=%2Fworkspace#rules";

  it("has the daemon open the rules page scoped to this checkout in the browser", async () => {
    mocks.rulesDashboard.mockResolvedValue({ url: scoped, reason: null });
    const { run, notices } = commandHarness();
    await run("rerail-manage");
    expect(mocks.rulesDashboard).toHaveBeenCalledWith({ cwd: "/workspace/acme-web" });
    expect(mocks.openDashboardThroughDaemon).toHaveBeenCalledWith(scoped, expect.any(String));
    expect(notices).toEqual([{ message: "Opening the dashboard in your browser", level: "info" }]);
  });

  it("says so when the page opened as a tab in the Orca window", async () => {
    mocks.rulesDashboard.mockResolvedValue({ url: scoped, reason: null });
    mocks.openDashboardThroughDaemon.mockResolvedValue({ opening: "orca-tab" });
    const { run, notices } = commandHarness();
    await run("rerail-manage");
    expect(notices).toEqual([{ message: "Opening the dashboard in the Orca window", level: "info" }]);
  });

  it("gives the link to open by hand when BROWSER=none kept the browser shut", async () => {
    mocks.rulesDashboard.mockResolvedValue({ url: scoped, reason: null });
    mocks.openDashboardThroughDaemon.mockResolvedValue({ opening: "not-opened" });
    const { run, notices } = commandHarness();
    await run("rerail-manage");
    expect(notices).toEqual([{ message: `BROWSER is set to none, so no browser opened. Open ${scoped}`, level: "info" }]);
  });

  it("says the daemon did not open the page, and how to open it, when it did not answer", async () => {
    mocks.rulesDashboard.mockResolvedValue({ url: scoped, reason: null });
    mocks.openDashboardThroughDaemon.mockResolvedValue({ opening: "unanswered" });
    const { run, notices } = commandHarness();
    await run("rerail-manage");
    expect(notices).toEqual([{ message: "The Rerail daemon did not open the dashboard; run rerail manage in a terminal to open it.", level: "info" }]);
  });

  it("reports why there is no dashboard instead of opening nothing", async () => {
    mocks.rulesDashboard.mockResolvedValue({ url: null, reason: "daemon unavailable" });
    const { run, notices } = commandHarness();
    await run("rerail-manage");
    expect(mocks.openDashboardThroughDaemon).not.toHaveBeenCalled();
    expect(notices).toEqual([{ message: "/rerail-manage: no dashboard to open: daemon unavailable", level: "error" }]);
  });
});

describe("/rerail-create", () => {
  it("hands the person's words to the coding agent with the draft, test, read-back and add steps", async () => {
    const { run, sent, notices } = commandHarness();
    await run("rerail-create", "use design tokens, not hex colours");
    expect(notices).toEqual([]);
    expect(sent).toHaveLength(1);
    expect(sent[0]).toContain("\"use design tokens, not hex colours\"");
    // The session's own launcher, as one POSIX shell word: OMP and Pi run Git Bash on Windows.
    const cli = shellWord("posix", join(resolve("."), "dist", "cli", "cli.js"));
    expect(sent[0]).toContain(`${cli} rules test <rule.rerail> --json`);
    expect(sent[0]).toContain("Add this rule?");
    expect(sent[0]).toContain(`${cli} rules add <rule.rerail>`);
    // `rules add` refuses a new rule, so a new rule goes into the repo's .rerail/rules/, as the skill's Write and Suggest do.
    expect(sent[0]).toContain("write it into this repo's `.rerail/rules/` only after they say yes");
    expect(sent[0]).toContain("A new rule is a file in `.rerail/rules/`, never `rules add`");
    expect(sent[0]).toContain("Every rule is a `.rerail` file: never write a rule in JSON.");
    expect(sent[0]).toContain("Rules from Suggest: list the ones that pass and ask once before writing them there.");
    expect(sent[0]).toContain("list the ones that pass, and write them into `.rerail/rules/` once the person says yes.");
    expect(sent[0]).not.toContain("run `rules add` once it passes");
    expect(sent[0]).toContain(`${cli} rules evidence --json`);
    expect(sent[0]).toContain(`Read ${resolve(".")}/skills/rerail-create/SKILL.md and follow it.`);
  });

  it("points the coding agent at a skill the package ships", async () => {
    const { run, sent } = commandHarness();
    await run("rerail-create", "");
    expect(sent[0]).toContain("The person's words: (none given)");
    const path = /Read (\S+SKILL\.md) and follow it\./u.exec(sent[0]!)?.[1];
    expect(path).toBeDefined();
    await expect(readFile(path!, "utf8")).resolves.toMatch(/^---\nname: rerail-create\n/u);
  });
});

describe("/rerail-show-me", () => {
  it("hands the coding agent the demo steps, starting and cleaning up through the session's own launcher", async () => {
    const { run, sent, notices } = commandHarness();
    await run("rerail-show-me");
    expect(notices).toEqual([]);
    expect(sent).toHaveLength(1);
    const cli = shellWord("posix", join(resolve("."), "dist", "cli", "cli.js"));
    expect(sent[0]).toContain(`${cli} show-me --json`);
    expect(sent[0]).toContain(`${cli} show-me --cleanup`);
    expect(sent[0]).toContain("with your file edit or write tool");
  });
});

describe("/rerail-bug-report", () => {
  it("hands the coding agent the person's words and the skill, through the session's own launcher", async () => {
    const { run, sent, notices } = commandHarness();
    await run("rerail-bug-report", "the daemon hung");
    expect(notices).toEqual([]);
    expect(sent).toHaveLength(1);
    expect(sent[0]).toContain("\"the daemon hung\"");
    expect(sent[0]).toContain(`${shellWord("posix", join(resolve("."), "dist", "cli", "cli.js"))} support-bundle --json`);
  });

  it("points the coding agent at a skill the package ships", async () => {
    const { run, sent } = commandHarness();
    await run("rerail-bug-report", "");
    expect(sent[0]).toContain("The person's words: (none given)");
    const path = /Read (\S+SKILL\.md) and follow it\./u.exec(sent[0]!)?.[1];
    expect(path).toBeDefined();
    await expect(readFile(path!, "utf8")).resolves.toMatch(/^---\nname: rerail-bug-report\n/u);
  });
});

describe("/rerail-uninstall", () => {
  it("asks the uninstall's one question, with its two answers, and changes nothing when the person picks neither", async () => {
    const detach = vi.fn();
    const { run, notices, selections } = commandHarness({ detach });
    await run("rerail-uninstall");
    expect(selections).toEqual([["Uninstall and keep my data", "Remove everything"]]);
    expect(detach).not.toHaveBeenCalled();
    expect(notices).toEqual([]);
  });

  it("says where the data is kept, in the Rerail home", async () => {
    const home = resolve("/home/me/.rerail");
    vi.stubEnv("RERAIL_HOME", home);
    const titles: string[] = [];
    const { run } = commandHarness({}, undefined, false, title => titles.push(title));
    await run("rerail-uninstall");
    expect(titles[0]).toContain(`Your data is the rules kept on this computer, the history and the settings, in ${home}.\n`);
    expect(titles[0]).toContain(`Uninstall and keep my data: it stays in ${home}; set Rerail up again to get it back.\n`);
    expect(titles[0]).toMatch(/\nRemove everything: deletes it too; this cannot be undone\.$/u);
  });

  it("uninstalls keeping the data when the person answers so, releasing the session's handles first", async () => {
    const root = await launcherPackage("[ \"$*\" = 'install --remove --keep-data' ]\nprintf 'Kept your data in /home/me/.rerail:\\n'");
    const detach = vi.fn();
    const reattach = vi.fn();
    const { run, notices } = commandHarness({ packageRoot: root, cwd: () => root, detach, reattach }, "Uninstall and keep my data");
    await run("rerail-uninstall");
    expect(detach).toHaveBeenCalledOnce();
    expect(reattach).not.toHaveBeenCalled();
    expect(notices).toEqual([{ message: "Kept your data in /home/me/.rerail:", level: "info" }]);
  });

  /** A launcher that answers the dry run of `--delete-data` with a plan, and its run with what it deleted. */
  const deletingLauncher = () => launcherPackage([
    "case \"$*\" in",
    "  'install --remove --delete-data --dry-run') printf 'Would delete /home/me/.rerail (the Rerail home).\\n' ;;",
    "  'install --remove --delete-data') printf 'Deleted /home/me/.rerail (the Rerail home).\\n' ;;",
    "  *) printf 'unexpected %s\\n' \"$*\"; exit 1 ;;",
    "esac",
  ].join("\n"));

  it("deletes everything only once the person has seen the dry run and confirmed it", async () => {
    const root = await deletingLauncher();
    const detach = vi.fn();
    const { run, notices, confirmations } = commandHarness({ packageRoot: root, cwd: () => root, detach }, "Remove everything", true);
    await run("rerail-uninstall");
    expect(confirmations).toEqual([{ title: "Delete Rerail and everything it kept? This cannot be undone.", message: "Would delete /home/me/.rerail (the Rerail home)." }]);
    expect(detach).toHaveBeenCalledOnce();
    expect(notices).toEqual([{ message: "Deleted /home/me/.rerail (the Rerail home).", level: "info" }]);
  });

  it("changes nothing when the person declines deleting everything after its dry run", async () => {
    const root = await deletingLauncher();
    const detach = vi.fn();
    const { run, notices, confirmations } = commandHarness({ packageRoot: root, cwd: () => root, detach }, "Remove everything", false);
    await run("rerail-uninstall");
    expect(confirmations).toHaveLength(1);
    expect(detach).not.toHaveBeenCalled();
    expect(notices).toEqual([]);
  });

  it("gives the session its runtime back when the removal fails, as Rerail is still installed", async () => {
    const root = await launcherPackage("printf 'could not write ~/.claude/settings.json\\n' >&2\nexit 1");
    const detach = vi.fn();
    const reattach = vi.fn();
    const { run, notices } = commandHarness({ packageRoot: root, cwd: () => root, detach, reattach }, "Uninstall and keep my data");
    await run("rerail-uninstall");
    expect(reattach).toHaveBeenCalledOnce();
    expect(reattach.mock.invocationCallOrder[0]).toBeGreaterThan(detach.mock.invocationCallOrder[0]!);
    expect(notices).toEqual([{ message: "could not write ~/.claude/settings.json", level: "error" }]);
  });

  it("says why the removal failed when the session's runtime cannot be given back either", async () => {
    const root = await launcherPackage("printf 'could not write ~/.claude/settings.json\\n' >&2\nexit 1");
    const reattach = vi.fn().mockRejectedValue(new Error("Rerail daemon exited with code 1 before it was ready"));
    const { run, notices } = commandHarness({ packageRoot: root, cwd: () => root, detach: vi.fn(), reattach }, "Uninstall and keep my data");
    await run("rerail-uninstall");
    expect(notices).toEqual([
      { message: "could not write ~/.claude/settings.json", level: "error" },
      { message: "/rerail-uninstall: Rerail daemon exited with code 1 before it was ready", level: "error" },
    ]);
  });

  it("gives the session its runtime back when the removal cannot even be launched", async () => {
    // A NUL byte makes the launch itself throw, before any process exists.
    const unlaunchable = join(tmpdir(), "rerail\0checkout");
    const detach = vi.fn();
    const reattach = vi.fn();
    const { run, notices } = commandHarness({ cwd: () => unlaunchable, detach, reattach }, "Uninstall and keep my data");
    await run("rerail-uninstall");
    expect(notices).toEqual([expect.objectContaining({ message: expect.stringMatching(/^\/rerail-uninstall: /u), level: "error" })]);
    expect(detach).toHaveBeenCalledOnce();
    expect(reattach).toHaveBeenCalledOnce();
  });
});

describe("/rerail-start", () => {
  /** A launcher that answers `start --json` with `step` and echoes every other command's arguments. */
  const launcher = (step: object) => launcherPackage(
    `if [ "$1 \${2:-}" = "start --json" ]; then printf '%s\\n' '${JSON.stringify(step)}'; else printf 'ran %s\\n' "$*"; fi`,
  );
  const question = {
    step: "read-repo",
    screen: "You’re working in acme-web.",
    question: {
      id: "read-repo",
      prompt: "Can Rerail read it?",
      options: [{ answer: "yes", label: "Yes, read acme-web", detail: null, next: { args: ["setup", "--json", "--answer", "yes"] }, input: null }],
    },
  };

  it("runs set-up's steps through the launcher and re-attaches once one ends with Rerail on", async () => {
    const root = await launcher({ step: "done", screen: "● Rerail is on in acme-web. 3 rules are on, as you left them.", question: null });
    const reattach = vi.fn();
    const { run, notices, selections } = commandHarness({ packageRoot: root, cwd: () => root, reattach });
    await run("rerail-start");
    expect(selections).toEqual([]);
    expect(notices).toEqual([{ message: "● Rerail is on in acme-web. 3 rules are on, as you left them.", level: "info" }]);
    expect(reattach).toHaveBeenCalledOnce();
  });

  it("changes nothing and does not re-attach when the person closes set-up's first question", async () => {
    const root = await launcher(question);
    const reattach = vi.fn();
    const { run, notices, selections } = commandHarness({ packageRoot: root, cwd: () => root, reattach });
    await run("rerail-start");
    expect(selections).toEqual([["Yes, read acme-web"]]);
    expect(notices.at(-1)).toEqual({ message: SETUP_CANCELLED, level: "info" });
    expect(reattach).not.toHaveBeenCalled();
  });

  it("runs the person's start without the marks of the agent's shell, which the host's own process carries", async () => {
    // OMP's extension marks OMP's environment for its agent's shell; the person's `/rerail-start` is still the person's.
    vi.stubEnv("OMP_CODING_AGENT", "1");
    vi.stubEnv("PI_CODING_AGENT", "1");
    const root = await launcherPackage(
      `printf '{"step":"done","screen":"omp=%s pi=%s","question":null}\\n' "\${OMP_CODING_AGENT:-none}" "\${PI_CODING_AGENT:-none}"`,
    );
    const { run, notices } = commandHarness({ packageRoot: root, cwd: () => root });
    await run("rerail-start");
    expect(notices).toEqual([{ message: "omp=none pi=none", level: "info" }]);
  });

  it("hands over to the launcher's text without a UI (print mode)", async () => {
    const root = await launcher(question);
    const reattach = vi.fn();
    const { commands } = commandHarness({ packageRoot: root, cwd: () => root, reattach });
    const notices: string[] = [];
    const ui = { notify: (message: string) => { notices.push(message); }, select: vi.fn(), input: vi.fn(), confirm: vi.fn() };
    await commands.get("rerail-start")!.handler("", { hasUI: false, ui });
    expect(notices).toEqual(["ran start"]);
    expect(ui.select).not.toHaveBeenCalled();
    expect(reattach).toHaveBeenCalledOnce();
  });
});
