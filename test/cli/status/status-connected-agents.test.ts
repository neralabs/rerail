/** What `rerail status` says of the coding agents connected on this computer, and of the install they run. */
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import Database from "better-sqlite3";
import { afterAll, describe, expect, it } from "vitest";
import { RERAIL_DATABASE_FILE } from "../../../src/engine/index.js";
import { registerHarnesses } from "../../../src/setup/index.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";
import { setUpTestRepository } from "../../support/repository-rules.js";
import { status } from "./support/status-cli.js";

/** The folder under the user's home whose presence makes each coding agent found on this computer. */
const AGENT_FOLDERS = { "claude-code": ".claude", codex: ".codex", cursor: ".cursor", omp: join(".omp", "agent"), pi: join(".pi", "agent") } as const;
type Agent = keyof typeof AGENT_FOLDERS;

describe("rerail status", () => {
  // A folder outside every Git repository, as its real path: the message names `process.cwd()`.
  const folder = realpathSync(mkdtempSync(join(tmpdir(), "rerail-status-folder-")));
  const users: string[] = [];

  afterAll(() => {
    for (const directory of [folder, ...users]) removeFolderSync(directory);
  });

  /**
   * A user folder whose Rerail home was set up and used (a database), with `agents` (one or several) connected to
   * `<home>/current`, which links to a version folder holding no scripts; then `change` runs on that home. Returns the
   * lines `rerail status` prints, and `current`.
   */
  async function statusOfConnected(agents: Agent | readonly Agent[], change: (rerailHome: string) => void): Promise<{ lines: string[]; current: string }> {
    const harnesses = typeof agents === "string" ? [agents] : agents;
    const user = realpathSync(mkdtempSync(join(tmpdir(), "rerail-status-user-")));
    users.push(user);
    const rerailHome = join(user, ".rerail");
    const version = join(rerailHome, "versions", "0.2.2", "node_modules", "@neralabs", "rerail");
    mkdirSync(join(version, "dist"), { recursive: true });
    writeFileSync(join(version, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "0.2.2" }));
    writeFileSync(join(rerailHome, RERAIL_DATABASE_FILE), "");
    const current = join(rerailHome, "current");
    // A folder link a test account can make on every system: a junction on Windows.
    symlinkSync(version, current, process.platform === "win32" ? "junction" : "dir");
    for (const agent of harnesses) mkdirSync(join(user, AGENT_FOLDERS[agent]), { recursive: true });
    // Registered in the Rerail home `rerail status` reads, as set-up registers: Claude Code's settings keep that home's
    // folders from the agent, so a registration for another home reads as not connected.
    const testHome = process.env.RERAIL_HOME;
    process.env.RERAIL_HOME = rerailHome;
    try {
      await registerHarnesses({ root: current, home: user, harnesses });
    } finally {
      if (testHome === undefined) delete process.env.RERAIL_HOME;
      else process.env.RERAIL_HOME = testHome;
    }
    change(rerailHome);
    // The coding agents' home is HOME on macOS and Linux and USERPROFILE on Windows.
    const run = status(folder, { RERAIL_HOME: rerailHome, HOME: user, USERPROFILE: user });
    return { lines: run.stdout.split("\n").filter(line => line !== ""), current };
  }

  // As a removal by hand or a clean-up tool leaves it: `current` dangles, and `install --refresh` would change nothing.
  const removeVersions = (rerailHome: string): void => removeFolderSync(join(rerailHome, "versions"));

  it.each([["codex", "Codex"], ["cursor", "Cursor"], ["pi", "Pi"], ["claude-code", "Claude Code"]] as const)(
    "once the managed install's version folders are gone and only %s is connected, says so first and once, and names set-up through npx",
    async (agent, name) => {
      const { lines, current } = await statusOfConnected(agent, removeVersions);

      expect(lines[0], lines.join("\n")).toContain(`${current} is gone: Rerail does not run in ${name}, so nothing is recorded`);
      expect(lines[0]).toMatch(/ Run npx @neralabs\/rerail setup first\.$/u);
      expect(lines.filter(line => line.includes("npx @neralabs/rerail setup")), lines.join("\n")).toHaveLength(1);
    },
    60_000,
  );

  it("once the managed install's version folders are gone in a home with no database yet, names the install, not a computer without Rerail", async () => {
    const { lines, current } = await statusOfConnected("codex", rerailHome => {
      removeVersions(rerailHome);
      rmSync(join(rerailHome, RERAIL_DATABASE_FILE));
    });

    expect(lines[0], lines.join("\n")).toContain(`${current} is gone: Rerail does not run in Codex, so nothing is recorded`);
  }, 60_000);

  it("with `current` itself removed, names Claude Code's missing scripts and set-up, since a refresh would register this package", async () => {
    let current = "";
    const { lines } = await statusOfConnected("claude-code", rerailHome => {
      current = join(rerailHome, "current");
      removeFolderSync(join(rerailHome, "versions"));
      removeFolderSync(current);
    });
    const line = lines.find(text => text.startsWith("Claude Code's Rerail hooks run "));

    expect(line, lines.join("\n")).toContain(join(current, "dist", "hosts", "claude"));
    expect(line).toMatch(/ Run npx @neralabs\/rerail setup\.$/u);
  }, 60_000);

  it("while `current` holds an install that lacks the scripts the settings name, as after an update, names the status line's script and install --refresh", async () => {
    const { lines, current } = await statusOfConnected("claude-code", () => undefined);
    const line = lines.find(text => text.startsWith("Claude Code's Rerail hooks run "));

    expect(line, lines.join("\n")).toContain(join(current, "dist", "hosts", "claude", process.platform === "win32" ? "claude-status.js" : "claude-status.sh"));
    expect(line).toMatch(/ Run rerail install --refresh\.$/u);
    expect(lines.join("\n")).not.toContain(" is gone");
  }, 60_000);

  /** A Git repository under a new temporary folder, set up in the database at `databasePath`, and started unless `start` is false. */
  function startedRepository(databasePath: string, start = true): void {
    const repository = realpathSync(mkdtempSync(join(tmpdir(), "rerail-status-repo-")));
    users.push(repository);
    expect(spawnSync("git", ["init", "-q", repository]).status).toBe(0);
    setUpTestRepository(repository, { start }, databasePath);
  }

  /** A session of `host` in the database at `databasePath`, as one whose hooks or extension reached Rerail leaves. */
  function recordSession(databasePath: string, host: Agent): void {
    const database = new Database(databasePath);
    try {
      database.prepare("INSERT INTO sessions (session_id, host, cwd, started_at) VALUES (?, ?, ?, 1)").run(`${host}-1`, host, databasePath);
    } finally {
      database.close();
    }
  }

  /** The line naming the coding agents Rerail never recorded a session of, for `names`. */
  const neverRecorded = (names: string, count: number): string =>
    `Rerail has recorded no session yet from ${names}, though Rerail is on in a repo. To have ${count === 1 ? "it" : "each"} run Rerail:`;

  /** Each coding agent, its name, and the step `rerail status` gives under that line for it to run Rerail. */
  const RUN_RERAIL = [
    ["claude-code", "Claude Code", "start a new session in a repo where Rerail is on. Claude Code loads hooks as a session starts; /hooks lists them."],
    ["codex", "Codex", "trust Rerail's hooks (in the Codex app, Settings > Hooks lists them as needing review; in the Codex CLI, run /hooks), then start a new session in a repo where Rerail is on."],
    ["cursor", "Cursor", "restart Cursor, then open a repo where Rerail is on."],
    ["omp", "OMP", "start a new session in a repo where Rerail is on. OMP loads Rerail's extension as a session starts."],
    ["pi", "Pi", "start a new session in a repo where Rerail is on. Pi loads Rerail's extension as a session starts."],
  ] as const;

  it.each(RUN_RERAIL)("with only %s connected and Rerail on in a repo, but none of its sessions recorded, names it and what makes it run Rerail", async (agent, name, step) => {
    const { lines } = await statusOfConnected(agent, rerailHome => startedRepository(join(rerailHome, RERAIL_DATABASE_FILE)));
    const at = lines.indexOf(neverRecorded(name, 1));

    expect(at, lines.join("\n")).toBeGreaterThanOrEqual(0);
    expect(lines[at + 1]).toBe(`  ${name}: ${step}`);
  }, 60_000);

  it.each(RUN_RERAIL)("with only %s connected, says nothing of it once one of its sessions is recorded, or while Rerail is on in no repo", async agent => {
    const recorded = await statusOfConnected(agent, rerailHome => {
      const databasePath = join(rerailHome, RERAIL_DATABASE_FILE);
      startedRepository(databasePath);
      recordSession(databasePath, agent);
    });
    const nowhere = await statusOfConnected(agent, rerailHome => startedRepository(join(rerailHome, RERAIL_DATABASE_FILE), false));

    expect(recorded.lines.join("\n")).not.toContain("Rerail has recorded no session yet");
    expect(nowhere.lines.join("\n")).not.toContain("Rerail has recorded no session yet");
  }, 120_000);

  it("with two coding agents connected and a session of one recorded, names only the other", async () => {
    const { lines } = await statusOfConnected(["codex", "cursor"], rerailHome => {
      const databasePath = join(rerailHome, RERAIL_DATABASE_FILE);
      startedRepository(databasePath);
      recordSession(databasePath, "codex");
    });
    const at = lines.indexOf(neverRecorded("Cursor", 1));

    expect(at, lines.join("\n")).toBeGreaterThanOrEqual(0);
    expect(lines[at + 1]).toBe("  Cursor: restart Cursor, then open a repo where Rerail is on.");
    expect(lines.filter(line => line.startsWith("  Codex: "))).toEqual([]);
  }, 60_000);

  it("with two coding agents connected and no session of either recorded, names both under one line", async () => {
    const { lines } = await statusOfConnected(["codex", "cursor"], rerailHome => startedRepository(join(rerailHome, RERAIL_DATABASE_FILE)));
    const at = lines.indexOf(neverRecorded("Codex and Cursor", 2));

    expect(at, lines.join("\n")).toBeGreaterThanOrEqual(0);
    expect(lines.slice(at + 1, at + 3).map(line => line.split(":")[0])).toEqual(["  Codex", "  Cursor"]);
  }, 60_000);

  it("says nothing of sessions never recorded while the database cannot be read", async () => {
    const { lines } = await statusOfConnected("codex", rerailHome => {
      const databasePath = join(rerailHome, RERAIL_DATABASE_FILE);
      startedRepository(databasePath);
      writeFileSync(databasePath, "not a database");
    });

    expect(lines.join("\n")).not.toContain("Rerail has recorded no session yet");
  }, 60_000);
});
