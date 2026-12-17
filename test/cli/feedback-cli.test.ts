import { execFileSync } from "node:child_process";
import { randomUUID } from "node:crypto";
import { copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { sql } from "drizzle-orm";
import { afterEach, describe, expect, it, vi } from "vitest";
import { runFeedbackCommand } from "../../src/cli/feedback-cli.js";
import { defaultRerailDatabasePath, openRerailDatabase, steerFeedback } from "../../src/engine/index.js";
import { SqliteSessionStore } from "../../src/runtime/index.js";
import { installPackDirectory, versionOf } from "../support/installed-packs.js";
import { repositoryPath } from "../support/oracles.js";
import { startTestRepository } from "../support/started-repository.js";
import { removeFolder } from "../support/platform/remove-folder.js";

const RULE = "bandit-b101-assert-used";
const OTHER_RULE = "bandit-b102-exec-used";
const directories: string[] = [];

afterEach(async () => {
  vi.unstubAllEnvs();
  await Promise.all(directories.splice(0).map(directory => removeFolder(directory)));
});

/**
 * The Python pack as the registry installs it, listing only `RULE` and `OTHER_RULE`. Each `rerail feedback` reads and
 * checks every rule document its installed packs list: the whole pack's 6 MB of them took about a second a call on a
 * Linux CI runner, and the file's first case, which pays for the first read, ran past its 5 s limit.
 */
function pythonPackOfTheTwoRules(root: string): string {
  const source = repositoryPath("packs", "python");
  const copy = join(root, "python-pack");
  mkdirSync(join(copy, "rules"), { recursive: true });
  const pack = JSON.parse(readFileSync(join(source, "pack.json"), "utf8")) as { rules: { id: string; document: string }[] };
  const rules = pack.rules.filter(rule => rule.id === RULE || rule.id === OTHER_RULE);
  for (const rule of rules) copyFileSync(join(source, rule.document), join(copy, rule.document));
  writeFileSync(join(copy, "pack.json"), JSON.stringify({ ...pack, rules }));
  copyFileSync(join(source, "package.json"), join(copy, "package.json"));
  return copy;
}

/**
 * A Rerail home with the Python pack installed and a started git repository in which a Claude Code session was
 * steered about `RULE`; `run` is `rerail feedback` from that repository.
 */
async function steeredRepository() {
  const root = await mkdtemp(join(tmpdir(), "rerail-feedback-"));
  directories.push(root);
  const home = join(root, "home");
  vi.stubEnv("RERAIL_HOME", home);
  const pack = pythonPackOfTheTwoRules(root);
  installPackDirectory(pack, "python", home, versionOf(pack));
  const workspace = join(root, "repo");
  mkdirSync(workspace);
  execFileSync("git", ["init", "-q", workspace]);
  const repositoryId = startTestRepository(workspace);
  const store = new SqliteSessionStore(defaultRerailDatabasePath(), { repositoryId });
  const session = { host: "claude-code" as const, sessionId: "steered", cwd: workspace };
  store.openSession(session);
  store.recordSteer(session, "receipt", [RULE]);
  store.close();

  const stdin = { value: "" };
  async function run(...args: string[]): Promise<string> {
    let out = "";
    await runFeedbackCommand(args, () => "usage", {
      packageVersion: "9.9.9",
      cwd: workspace,
      env: { RERAIL_HOME: home },
      stdout: { write: (text: string) => (out += text) },
      stdin: () => stdin.value,
    });
    return out;
  }
  const notes = () => {
    const database = openRerailDatabase(defaultRerailDatabasePath());
    try {
      return database.select().from(steerFeedback).orderBy(sql`rowid`).all();
    } finally {
      database.$client.close();
    }
  };
  return { root, run, notes, stdin };
}

describe("rerail feedback", () => {
  it("keeps the note with its rule's pack version and the session the rule steered, on this computer only", async () => {
    const { run, notes } = await steeredRepository();

    const output = await run(RULE, "pytest", "asserts\nare the   repo convention");

    expect(notes()).toEqual([expect.objectContaining({
      ruleId: RULE,
      packId: "python",
      packVersion: JSON.parse(readFileSync(join("packs", "python", "package.json"), "utf8")).version,
      host: "claude-code",
      sessionId: "steered",
      repositoryId: expect.stringMatching(/^clone:/u),
      reason: "pytest asserts are the repo convention",
      rerailVersion: "9.9.9",
    })]);
    expect(output).toMatch(/^Rerail kept your note on bandit-b101-assert-used on this computer and sends it nowhere\. Nothing more to do\. /u);
    // Sharing is the person's to do, through an issue, with the command that prints the note.
    expect(output).toContain(`\`rerail feedback list --rule ${RULE}\` prints it for a rule misfire issue (https://github.com/neralabs/rerail/issues/new?template=2-rule-misfire.yml)`);
  });

  // The coding agent's line may quote a key it read or a command it was told to keep, and `rerail feedback list` prints
  // the note for a public issue.
  it("keeps a reason that quotes a key with the key redacted, and lists it so", async () => {
    const { run, notes } = await steeredRepository();
    const token = `ghp_${randomUUID().replaceAll("-", "")}abcd`;

    await run(RULE, "Kept the assert: the user runs", `GITHUB_TOKEN=${token}`, "pytest");

    const reason = /^Kept the assert: the user runs GITHUB_TOKEN=\[redacted:github-token:[0-9a-f]{6}\] pytest$/u;
    expect(notes()).toEqual([expect.objectContaining({ ruleId: RULE, reason: expect.stringMatching(reason) })]);
    expect(await run("list")).not.toContain(token);
  });

  it.each([
    // One byte changed, as a damaged file leaves it: the rule ids' "[" made "{".
    ["whose stored text is no JSON", `replace(payload_json, '"ruleIds":[', '"ruleIds":{')`],
    // A hand edit: no writer stores the rule ids as one string, and the rules activity counts such a receipt for no rule.
    ["whose rule ids are one string, not a list", `json_object('ruleIds', '${RULE}')`],
  ])("keeps the note on the session the rule steered past a later receipt %s", async (_, changed) => {
    const { root, run, notes } = await steeredRepository();
    const store = new SqliteSessionStore(defaultRerailDatabasePath());
    const database = openRerailDatabase(defaultRerailDatabasePath());
    try {
      const repositoryId = database.$client.prepare("SELECT repository_id AS id FROM sessions WHERE session_id = 'steered'").get() as { id: string };
      const later = { host: "claude-code" as const, sessionId: "later", cwd: join(root, "repo") };
      store.openSession(later, Date.now(), repositoryId.id);
      store.recordSteer(later, "later-receipt", [RULE]);
      store.close();
      database.$client.prepare(`UPDATE events SET payload_json = ${changed} WHERE event_id = ?`).run("steering-delivered:later-receipt");
    } finally {
      database.$client.close();
    }

    await run(RULE, "asserts are the repo convention");

    expect(notes()).toEqual([expect.objectContaining({ ruleId: RULE, sessionId: "steered" })]);
  });

  it("refuses control, bidi and zero-width characters in the reason or the rule id, keeping nothing", async () => {
    const { run, notes } = await steeredRepository();

    await expect(run(RULE, "clear\u001b[2Jthe screen")).rejects.toThrow(/control or invisible characters/u);
    // A right-to-left override or a zero-width space would make the pasted line read otherwise than it is.
    await expect(run(RULE, "fine \u202eevil")).rejects.toThrow(/control or invisible characters/u);
    await expect(run(RULE, "zero\u200bwidth")).rejects.toThrow(/control or invisible characters/u);
    await expect(run(`${RULE}\u0007`, "a reason")).rejects.toThrow(/control or invisible characters/u);
    await expect(run(`${RULE}\u2066`, "a reason")).rejects.toThrow(/control or invisible characters/u);
    expect(notes()).toEqual([]);
  });

  it("refuses a rule Rerail does not know, keeping nothing", async () => {
    const { run, notes } = await steeredRepository();

    await expect(run("no-such-rule", "it does not apply")).rejects.toThrow(/no rule no-such-rule/u);
    expect(notes()).toEqual([]);
  });

  it("refuses a note outside any repository Rerail knows, since a reset could never delete it", async () => {
    const { root, notes } = await steeredRepository();
    const outside = join(root, "outside");
    mkdirSync(outside);

    await expect(runFeedbackCommand([RULE, "not in a repository"], () => "usage", {
      packageVersion: "9.9.9",
      cwd: outside,
      env: { RERAIL_HOME: join(root, "home") },
      stdout: { write: () => true },
    })).rejects.toThrow(/knows no repository at .*outside; run rerail feedback in the repository the steer came from/u);
    expect(notes()).toEqual([]);
  });

  it("takes the reason on stdin for a line with a quote in it", async () => {
    const { run, notes, stdin } = await steeredRepository();
    stdin.value = "I won't: it's the repo's convention\n";

    await run(RULE, "-");

    expect(notes().map(note => note.reason)).toEqual(["I won't: it's the repo's convention"]);
  });

  it("lists the notes oldest first for an issue, one rule's with --rule, without the session or the repository", async () => {
    const { run } = await steeredRepository();
    await run(RULE, "asserts are the test style");
    await run(OTHER_RULE, "exec runs a fixed template");
    await run(RULE, "still the test style");

    const all = await run("list");
    const one = await run("list", "--rule", RULE);

    const version = JSON.parse(readFileSync(join("packs", "python", "package.json"), "utf8")).version as string;
    const entry = (rule: string, agent: string, reason: string) =>
      new RegExp(`^\\d{4}-\\d\\d-\\d\\dT[\\d:.]+Z  ${rule}  \\(python@${version.replaceAll(".", "\\.")}, ${agent}, Rerail 9\\.9\\.9\\)\\n  ${reason}$`, "u");
    const blocks = (output: string) => output.trimEnd().split(/\n(?=\d{4}-)/u);
    expect(blocks(all)).toEqual([
      expect.stringMatching(entry(RULE, "claude-code", "asserts are the test style")),
      // The other rule never steered here, so no session names its agent.
      expect.stringMatching(entry(OTHER_RULE, "unknown agent", "exec runs a fixed template")),
      expect.stringMatching(entry(RULE, "claude-code", "still the test style")),
    ]);
    expect(blocks(one)).toEqual([blocks(all)[0], blocks(all)[2]]);
    expect(all).not.toMatch(/steered|clone:/u);
  });

  it("lists nothing without creating a database where there is none", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-feedback-empty-"));
    directories.push(root);
    const databasePath = join(root, "rerail.sqlite");
    let out = "";

    await runFeedbackCommand(["list", "--rule", RULE], () => "usage", { packageVersion: "9.9.9", databasePath, stdout: { write: text => (out += text) } });

    expect(out).toBe(`Rerail has no feedback notes on ${RULE}.\n`);
    expect(existsSync(databasePath)).toBe(false);
  });

  it("keeps -h and --help inside a feedback reason instead of printing usage", async () => {
    const { run, notes } = await steeredRepository();

    const output = await run(RULE, "the", "-h", "and", "--help", "flags", "stay", "text");

    expect(output).toContain(`Rerail kept your note on ${RULE}`);
    expect(notes()).toEqual([expect.objectContaining({ ruleId: RULE, reason: "the -h and --help flags stay text" })]);
  });
});
