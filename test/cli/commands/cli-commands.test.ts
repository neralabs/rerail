/**
 * What the commands written in `cli.ts` itself (`version`, `status`, `manage`, `daemon stop`, `session`, `update status`,
 * `seed`) print and exit with when no daemon is running. `cli.ts` runs the CLI when imported, so each case spawns it,
 * in its own Rerail home and with a temporary checkout as the working directory: nothing here can reach the
 * caller's daemon, database or coding agents. `cli-dispatch.test.ts` covers their refusals of bad arguments.
 */
import { spawnSync, type SpawnSyncReturns } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { createRequire } from "node:module";
import { basename, join } from "node:path";
import { pathToFileURL } from "node:url";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { PACKAGE_ROOT } from "../../../src/engine/index.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";
import { MOCK_CODE_RULES, MOCK_CONVERSATION_RULES } from "../../../src/cli/seed.js";

const VERSION = (JSON.parse(readFileSync(join(PACKAGE_ROOT, "package.json"), "utf8")) as { version: string }).version;
// By its file URL: the child runs in a temporary folder, where a bare `tsx` does not resolve.
const TSX = pathToFileURL(createRequire(import.meta.url).resolve("tsx")).href;
// The tests run under RERAIL_AUTOSTART=0, which the message names.
const NO_DAEMON = "The Rerail daemon is not running, and RERAIL_AUTOSTART=0 keeps hooks from starting it, so nothing is recorded until it runs. Start it with rerail daemon start.\n";

let root: string;
let home: string;
let checkout: string;
let folder: string;

beforeEach(() => {
  root = realpathSync(mkdtempSync(join(tmpdir(), "rerail-cli-commands-")));
  home = join(root, "home");
  checkout = join(root, "checkout");
  folder = join(root, "folder");
  expect(spawnSync("git", ["init", "--quiet", checkout]).status).toBe(0);
  mkdirSync(home);
  mkdirSync(folder);
});

afterEach(() => {
  removeFolderSync(root);
});

/** `rerail <args>` from `cwd`, with `environment` added to an environment that names no Codex thread or activation server. */
function rerail(args: readonly string[], { cwd = checkout, environment = {} }: { cwd?: string; environment?: NodeJS.ProcessEnv } = {}): SpawnSyncReturns<string> {
  const inherited = { ...process.env };
  delete inherited.CODEX_THREAD_ID;
  delete inherited.RERAIL_ACTIVATION_URL;
  return spawnSync(process.execPath, ["--import", TSX, join(PACKAGE_ROOT, "src/cli/cli.ts"), "--rerail-managed-child", ...args], {
    cwd,
    encoding: "utf8",
    input: "",
    env: { ...inherited, RERAIL_HOME: home, HOME: home, USERPROFILE: home, RERAIL_AUTOSTART: "0", ...environment },
    // The test's own timeout cannot end a synchronous spawn, so a hung child is ended here, before it.
    timeout: 50_000,
  });
}

/** Wrote `stdout` and nothing to stderr, and exited with `status`. */
function answers(run: SpawnSyncReturns<string>, stdout: string, status: number): void {
  expect(run.stderr).toBe("");
  expect(run.stdout).toBe(stdout);
  expect(run.status).toBe(status);
}

describe("rerail version", () => {
  it.each([["version"], ["--version"], ["-v"]])("%s names the package and its version", command => {
    answers(rerail([command]), `rerail ${VERSION}\n`, 0);
  }, 60_000);
});

describe("rerail status", () => {
  it("says Rerail is not installed, and exits 3, where there is no install, no database and no daemon", () => {
    answers(rerail(["status"]), "Rerail is not installed on this computer. Install it with npx @neralabs/rerail setup.\n", 3);
  }, 60_000);

  it("says Rerail is stopped in this repo and the daemon is not running, and exits 3", () => {
    writeFileSync(join(home, "rerail.sqlite"), "");
    answers(rerail(["status"]), `Rerail is stopped in ${basename(checkout)}. Start it with rerail start.\n${NO_DAEMON}`, 3);
  }, 60_000);

  it("says there is no repo outside a Git checkout", () => {
    writeFileSync(join(home, "rerail.sqlite"), "");
    answers(rerail(["status"], { cwd: folder }), `No Git repository here (${folder}). Rerail works in a Git repository: run rerail status inside one, or start Rerail in one with rerail start --repo <folder>.\n${NO_DAEMON}`, 3);
  }, 60_000);
});

describe("rerail manage", () => {
  it("--print says Rerail is not running for this checkout, and exits 3, with no daemon", () => {
    answers(
      rerail(["manage", "--print"]),
      "Rerail is not running for this checkout (daemon unavailable). Check rerail status, or start the daemon with rerail daemon start --open.\n",
      3,
    );
  }, 60_000);
});

describe("rerail daemon stop", () => {
  it("says the daemon is not running, and exits 0, when none is", () => {
    answers(rerail(["daemon", "stop"]), "The Rerail daemon is not running.\n", 0);
  }, 60_000);
});

describe("rerail session", () => {
  const notOnHere = (sigil: string): string => `○ Rerail is not on in ${basename(checkout)}.\n  Start it with ${sigil}rerail-start.\n`;

  it.each([
    [["claude-code"], "/"],
    [["claude-code", "session-1"], "/"],
    [["cursor"], "/"],
    [["codex"], "$"],
  ])("%j says Rerail is not on in a repo it never started in, in that coding agent's commands", (args, sigil) => {
    const run = rerail(["session", ...args]);
    expect(run.stderr).toBe("");
    expect(run.stdout.startsWith(notOnHere(sigil))).toBe(true);
    expect(run.stdout).toContain(`\n${sigil}rerail-manage `);
    expect(run.status).toBe(0);
  }, 60_000);

  it("with no host is Codex's, and answers once CODEX_THREAD_ID names its thread", () => {
    const run = rerail(["session"], { environment: { CODEX_THREAD_ID: "thread-1" } });
    expect(run.stderr).toBe("");
    expect(run.stdout.startsWith(notOnHere("$"))).toBe(true);
    expect(run.status).toBe(0);
  }, 60_000);

  it("with no host and no CODEX_THREAD_ID prints its usage and exits 1", () => {
    const run = rerail(["session"]);
    expect(run.stderr)
      .toBe("rerail: Usage: rerail session [<host> [<session-id>]] [--open]; inside Codex, rerail session uses CODEX_THREAD_ID\n");
    expect(run.stdout).toBe("");
    expect(run.status).toBe(1);
  }, 60_000);
});

describe("rerail update status", () => {
  it("reports the package that answered as current, with no previous version and no check yet, on a fresh home", () => {
    answers(rerail(["update", "status"]), [
      "Channel: latest",
      `Current: ${VERSION}`,
      `Location: ${PACKAGE_ROOT}`,
      "Previous: none",
      "Last check: never",
      "",
    ].join("\n"), 0);
  }, 60_000);
});

describe("rerail seed", () => {
  it("stores the mock rules in the home's database and sets this checkout's repository up with them", () => {
    const run = rerail(["seed"]);
    expect(run.stderr).toBe("");
    expect(run.stdout).toBe(
      `Seeded ${join(home, "rerail.sqlite")}: ${MOCK_CODE_RULES.length} code rules, `
      + `${MOCK_CONVERSATION_RULES.length} conversation rules added to this repository, 1 session, 4 events, 2 work links.\n`,
    );
    expect(run.status).toBe(0);
    answers(rerail(["state", "--set-up"]), "set-up\n", 0);
  }, 60_000);
});

describe("rerail state --never-started", () => {
  it("says never-started only in a Git checkout nobody ever started, stopped or set up Rerail in, reading nothing it cannot", () => {
    answers(rerail(["state", "--never-started"]), "never-started\n", 0);
    // Outside Git there is no repository to turn on.
    answers(rerail(["state", "--never-started"], { cwd: folder }), "not-never-started\n", 0);
    // A database that cannot be read leaves the person told nothing.
    writeFileSync(join(folder, "not-a-database.sqlite"), "not a database");
    answers(rerail(["state", "--never-started", "--database", join(folder, "not-a-database.sqlite")]), "not-never-started\n", 0);
    answers(rerail(["state", "--never-started", "--database", folder]), "not-never-started\n", 0);
    // Seeding sets the checkout's repository up, which counts as Rerail having been here.
    expect(rerail(["seed"]).status).toBe(0);
    answers(rerail(["state", "--never-started"]), "not-never-started\n", 0);
  }, 60_000);

  it("refuses --set-up and --never-started together rather than answering one of them", () => {
    const run = rerail(["state", "--set-up", "--never-started"]);
    expect(run.stdout).toBe("");
    expect(run.stderr).toMatch(/^rerail: rerail state takes --set-up or --never-started, not both\n/u);
    expect(run.status).toBe(1);
  }, 60_000);
});
