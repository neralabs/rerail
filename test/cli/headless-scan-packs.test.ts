import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, afterEach, describe, expect, it, vi } from "vitest";
vi.mock("../../src/engine/catalog/rule-catalog.js", { spy: true });
import { runHeadlessScan, type ScanReport } from "../../src/cli/headless-scan.js";
import { runningCoreVersion, type RerailChannel } from "../../src/engine/index.js";
import type { PackStore, ResolutionRegistry } from "../../src/setup/index.js";
import { installPackDirectory, versionOf } from "../support/installed-packs.js";
import { repositoryPath } from "../support/oracles.js";
import { removeFolderSync } from "../support/platform/remove-folder.js";
import { setUpTestRepository } from "../support/repository-rules.js";

const roots: string[] = [];
const fileHome = process.env.RERAIL_HOME;
afterEach(() => {
  vi.stubEnv("RERAIL_HOME", fileHome);
  vi.mocked(runningCoreVersion).mockReset();
  for (const root of roots.splice(0)) removeFolderSync(root);
});

function folder(prefix: string): string {
  const root = realpathSync(mkdtempSync(join(tmpdir(), prefix)));
  roots.push(root);
  return root;
}

function git(cwd: string, ...args: string[]): string {
  return execFileSync("git", ["-c", "user.email=test@example.com", "-c", "user.name=Test", ...args], { cwd, encoding: "utf8" }).trim();
}

/** A rule that flags `code` in Python files. */
function needle(id: string, code: string): unknown {
  return {
    format: "rerail.policy/v1", id, revision: 1, mode: "steer", description: `Keep ${code} out of Python files.`,
    scope: { include: ["**/*.py"], exclude: [] },
    clauses: [{ id: "needle", violation: { code, anchor: "witness.span", message: `No ${code}` }, forbid: { regex: { pattern: code, source: "file.content" } } }],
  };
}

/** Writes a pack into `directory`: package `packageName` at `version`, one needle rule per entry of `rules` (id → code). */
function writePack(directory: string, packageName: string, version: string, rules: Record<string, string>): string {
  const id = /rerail-pack-([a-z0-9-]+)$/u.exec(packageName)![1]!;
  mkdirSync(join(directory, "rules"), { recursive: true });
  writeFileSync(join(directory, "package.json"), JSON.stringify({
    name: packageName, version, license: "Apache-2.0", files: ["pack.json", "rules"], peerDependencies: { "@neralabs/rerail": ">=0.1.0-0" },
  }));
  writeFileSync(join(directory, "pack.json"), JSON.stringify({
    format: "rerail.rule-pack/v1", id, name: id, category: "language", covers: `Test pack ${id}.`, reason: "matches Python",
    match: { any: [{ files: ["**/*.py"], label: "*.py files" }] },
    rules: Object.keys(rules).map(rule => ({ id: rule, document: `rules/${rule}.json`, title: rule, group: id })),
  }));
  for (const [rule, code] of Object.entries(rules)) writeFileSync(join(directory, "rules", `${rule}.json`), JSON.stringify(needle(rule, code)));
  return directory;
}

/** A registry of published packs, `<package>@<version>` → folder: installs link the folder, as npm installs a version. */
function registry(versions: Record<string, string>): { store: (home: string) => PackStore; installs: string[][]; offline: boolean[] } {
  const installs: string[][] = [];
  const offline: boolean[] = [];
  const store = (home: string): PackStore => ({
    home,
    sourceIdentity: async () => JSON.stringify(Object.entries(versions).sort(([a], [b]) => a.localeCompare(b))),
    fetch: async () => ({ fetched: [], problems: [], release: async () => {} }),
    async install(specs, options) {
      installs.push([...specs]);
      offline.push(options?.preferOffline === true);
      for (const spec of specs) {
        const directory = versions[spec];
        if (directory === undefined) throw new Error(`npm error code E404\nnpm error 404 Not Found - ${spec}`);
        const at = spec.lastIndexOf("@");
        installPackDirectory(directory, spec.slice(0, at), home, spec.slice(at + 1));
      }
    },
    remove: async () => {},
  });
  return { store, installs, offline };
}

const published = realpathSync(mkdtempSync(join(tmpdir(), "rerail-published-packs-")));
afterAll(() => removeFolderSync(published));
const ONE = writePack(join(published, "one"), "@neralabs/rerail-pack-needles", "1.0.0", { "needles-alpha": "ALPHA" });
const TWO = writePack(join(published, "two"), "@neralabs/rerail-pack-needles", "2.0.0", { "needles-beta": "BETA" });
const COMPLEXITY = repositoryPath("packs", "complexity");
const COMPLEXITY_VERSION = versionOf(COMPLEXITY);
const npm = registry({
  "@neralabs/rerail-pack-needles@1.0.0": ONE,
  "@neralabs/rerail-pack-needles@2.0.0": TWO,
  [`@neralabs/rerail-pack-complexity@${COMPLEXITY_VERSION}`]: COMPLEXITY,
});

function writePacksFile(root: string, packs: unknown): void {
  mkdirSync(join(root, ".rerail"), { recursive: true });
  writeFileSync(join(root, ".rerail", "packs.json"), typeof packs === "string" ? packs : JSON.stringify({ schema: "rerail.packs/1", packs }));
}

/**
 * A committed checkout that lists `needles@1.0.0` and its own pack `packs/own` (named as if it were Rerail's), with
 * `a.py` breaking ALPHA, BETA and OWN.
 */
function checkout(): string {
  const root = folder("rerail-declared-packs-");
  git(root, "init", "--quiet", "--initial-branch=main");
  writePack(join(root, "packs", "own"), "@neralabs/rerail-pack-own", "0.1.0", { "own-rule": "OWN" });
  writePacksFile(root, [{ id: "needles", version: "1.0.0" }, { path: "packs/own" }]);
  writeFileSync(join(root, "a.py"), "a = ALPHA\nb = BETA\nc = OWN\n");
  git(root, "add", ".");
  git(root, "commit", "--quiet", "-m", "seed");
  return root;
}

/** A Rerail home of its own, as a fresh machine or CI runner has: `RERAIL_HOME` for the scan, and its database. */
function freshHome(): { home: string; databasePath: string } {
  const home = folder("rerail-declared-home-");
  return { home, databasePath: join(home, "rerail.sqlite") };
}

async function scanIn(home: { home: string; databasePath: string }, repo: string, options: Partial<Parameters<typeof runHeadlessScan>[0]> = {}): Promise<ScanReport> {
  vi.stubEnv("RERAIL_HOME", home.home);
  return await runHeadlessScan({ repo, scope: "repository", packs: [], version: "0.0.0-test", databasePath: home.databasePath, packStore: npm.store, ...options });
}

/** What decides the rules a scan ran: each rule, with its pack, mode and content, and each finding; not the file that lists a pack. */
const ruleShape = (report: ScanReport): unknown => ({
  packs: report.packs.map(({ file: _file, ...pack }) => pack),
  rules: report.rules,
  violations: report.violations.map(violation => ({ ruleId: violation.ruleId, mode: violation.mode, fingerprint: violation.fingerprint })),
});

describe("rerail scan with the packs a repository declares in .rerail/packs.json", () => {
  it("runs the same rules for the same commit in two fresh Rerail homes, whatever each home has installed or set up", async () => {
    const root = checkout();
    const empty = freshHome();
    const busy = freshHome();
    // The second machine has another version of the pack installed, and the repository set up with it there.
    installPackDirectory(TWO, "@neralabs/rerail-pack-needles", busy.home, "2.0.0");
    setUpTestRepository(root, { packs: ["needles"] }, busy.databasePath);

    const first = await scanIn(empty, root);
    const second = await scanIn(busy, root);

    expect(ruleShape(second)).toEqual(ruleShape(first));
    // A scan may run with no network, so a version npm has cached installs from there (the store asks the registry when not).
    expect(npm.offline.slice(-2)).toEqual([true, true]);
    expect(first.status).toBe("completed");
    expect(first.rulesSource).toEqual({ kind: "worktree" });
    expect(first.rules.map(rule => rule.ruleId)).toEqual(["needles-alpha", "own-rule"]);
  });

  it("keeps published native findings stable when the next rules-ref scan cannot reinstall the pack", async () => {
    const root = checkout();
    const directory = folder("rerail-pinned-native-rule-");
    writePack(directory, "@neralabs/rerail-pack-needles", "1.0.0", { "needles-alpha": "ALPHA" });
    const metadata = JSON.parse(readFileSync(join(directory, "package.json"), "utf8"));
    metadata.peerDependencies["@neralabs/rerail"] = ">=0.3.0-0";
    writeFileSync(join(directory, "package.json"), JSON.stringify(metadata));
    const manifest = JSON.parse(readFileSync(join(directory, "pack.json"), "utf8"));
    manifest.rules[0].document = "rules/needles-alpha.rerail";
    writeFileSync(join(directory, "pack.json"), JSON.stringify(manifest));
    rmSync(join(directory, "rules", "needles-alpha.json"));
    writeFileSync(join(directory, "rules", "needles-alpha.rerail"), [
      '.policy "needles-alpha" revision 1',
      '.engine "0.3.0"',
      '.description "Use an explicit condition instead of an assert, which Python optimization removes."',
      ".language python",
      ".mode steer",
      '.scope include "**/*.py"',
      '.violation bad(at: node) code "ASSERT" "Replace the assert with an explicit condition."',
      'bad(n) :- kind(n, "assert_statement").',
    ].join("\n"));
    writeFileSync(join(root, "a.py"), "assert enabled\n");
    const pinned = registry({ "@neralabs/rerail-pack-needles@1.0.0": directory });
    let available = true;
    const source = (home: string): PackStore => {
      const store = pinned.store(home);
      return { ...store, async install(specs, options) {
        if (!available) throw new Error("published pack source is unavailable");
        await store.install(specs, options);
      } };
    };
    const home = freshHome();
    const head = await scanIn(home, root, { packStore: source });
    available = false;
    const base = await scanIn(home, root, { packStore: source, rulesRef: "HEAD" });
    expect(head.status).toBe("completed");
    expect(base.status).toBe("completed");
    const headRule = head.rules.find(rule => rule.ruleId === "needles-alpha")!;
    const baseRule = base.rules.find(rule => rule.ruleId === "needles-alpha")!;
    expect(baseRule.source.id).toBe(headRule.source.id);
    expect(baseRule.payloadHash).toBe(headRule.payloadHash);
    const findings = (report: ScanReport) => report.violations.filter(row => row.ruleId === "needles-alpha").map(row => [row.code, row.fingerprint]);
    expect(findings(head)).toEqual([["ASSERT", expect.any(String)]]);
    expect(findings(base)).toEqual(findings(head));
  }, 30_000);

  it("preserves configuration failures as causes rather than blaming npm installation", async () => {
    const root = checkout();
    const failure = new Error("registry configuration is inaccessible");
    const source = (home: string): PackStore => ({
      ...npm.store(home),
      sourceIdentity: async () => { throw failure; },
    });
    try {
      await scanIn(freshHome(), root, { packStore: source });
      throw new Error("expected the scan to fail");
    } catch (error) {
      expect(error).toBeInstanceOf(Error);
      expect((error as Error).message).toContain("registry configuration is inaccessible");
      expect((error as Error).message).not.toContain("npm could not install");
      expect((error as Error).cause).toBe(failure);
    }
  });

  it("names the pack of every rule, and runs a pack kept in the repository as it is set", async () => {
    const root = checkout();
    const home = freshHome();
    const report = await scanIn(home, root);

    expect(report.packs).toEqual([
      { id: "needles", packageName: "@neralabs/rerail-pack-needles", version: "1.0.0", from: "npm", file: ".rerail/packs.json" },
      { id: "own", packageName: "@neralabs/rerail-pack-own", version: "0.1.0", from: "repository", file: ".rerail/packs.json", path: "packs/own" },
    ]);
    expect(report.rules.map(rule => [rule.ruleId, rule.source.packId, rule.mode])).toEqual([
      ["needles-alpha", "needles", "steer"],
      ["own-rule", "own", "steer"],
    ]);
    expect(report.violations.map(violation => [violation.ruleId, violation.mode])).toEqual([["needles-alpha", "log"], ["own-rule", "log"]]);
  });

  it("runs the packs the file lists at the scan's commit: an edit changes the next scan, and --rules-ref reads the file at that ref", async () => {
    const root = checkout();
    const home = freshHome();
    expect((await scanIn(home, root)).rules.map(rule => rule.ruleId)).toEqual(["needles-alpha", "own-rule"]);

    writePacksFile(root, [{ id: "needles", version: "2.0.0" }]);
    const edited = await scanIn(home, root);
    expect(edited.rules.map(rule => rule.ruleId)).toEqual(["needles-beta"]);
    expect(edited.packs.map(pack => `${pack.id}@${pack.version}`)).toEqual(["needles@2.0.0"]);

    git(root, "commit", "--quiet", "-am", "needles 2");
    const atMain = await scanIn(home, root, { rulesRef: "main~1" });
    expect(atMain.rulesSource).toEqual({ kind: "ref", ref: "main~1", commit: git(root, "rev-parse", "main~1") });
    expect(atMain.rules.map(rule => rule.ruleId)).toEqual(["needles-alpha", "own-rule"]);
    expect(atMain.packs.map(pack => pack.from)).toEqual(["npm", "repository"]);
  });

  it("writes nothing outside the scan's folder for a pack whose tree at --rules-ref climbs out with '..' entries", async () => {
    const root = checkout();
    const escaped = `rerail-escaped-${process.pid}-${Date.now()}.json`;
    const mktree = (lines: string[]): string => execFileSync("git", ["mktree"], { cwd: root, input: `${lines.join("\n")}\n`, encoding: "utf8" }).trim();
    const blob = execFileSync("git", ["hash-object", "-w", "--stdin"], { cwd: root, input: "{}", encoding: "utf8" }).trim();
    // rules/../../../../../<escaped>: from the pack's copy in the scan's folder, up to the system's temporary folder.
    let climb = mktree([`100644 blob ${blob}\t${escaped}`]);
    for (let level = 0; level < 5; level += 1) climb = mktree([`040000 tree ${climb}\t..`]);
    const own = git(root, "ls-tree", "HEAD:packs/own").split("\n").map(line => line.endsWith("\trules") ? line.replace(/tree [0-9a-f]+/u, `tree ${mktree([
      ...git(root, "ls-tree", "HEAD:packs/own/rules").split("\n"),
      ...git(root, "ls-tree", climb).split("\n"),
    ])}`) : line);
    const packs = mktree([`040000 tree ${mktree(own)}\town`]);
    const top = git(root, "ls-tree", "HEAD").split("\n").map(line => line.endsWith("\tpacks") ? `040000 tree ${packs}\tpacks` : line);
    const commit = git(root, "commit-tree", mktree(top), "-p", "HEAD", "-m", "climb");

    await expect(scanIn(freshHome(), root, { rulesRef: commit })).rejects.toThrow("invalid Git entry name");
    expect(existsSync(join(tmpdir(), escaped))).toBe(false);
  });

  it("refuses a file that cannot be parsed, saying what is wrong", async () => {
    const root = checkout();
    const home = freshHome();
    writePacksFile(root, "{ \"schema\": \"rerail.packs/1\", \"packs\": [");
    await expect(scanIn(home, root)).rejects.toThrow(".rerail/packs.json is not valid JSON");
    writePacksFile(root, [{ id: "needles", version: "^1.0.0" }]);
    await expect(scanIn(home, root)).rejects.toThrow(".rerail/packs.json packs[0].version must be one exact version, such as 1.4.0, not \"^1.0.0\"");
    writePacksFile(root, [{ path: "../elsewhere" }]);
    await expect(scanIn(home, root)).rejects.toThrow("packs[0].path \"../elsewhere\" must name a folder inside the repository");
    writePacksFile(root, JSON.stringify({ schema: "rerail.packs/2", packs: [] }));
    await expect(scanIn(home, root)).rejects.toThrow(".rerail/packs.json is not a rerail.packs/1 document: schema:");
  });

  it("runs a pack with folders only in those folders, in the working tree and at --rules-ref", async () => {
    const root = checkout();
    const home = freshHome();
    for (const at of ["web", "legacy"]) {
      mkdirSync(join(root, at));
      writeFileSync(join(root, at, "a.py"), "a = ALPHA\n");
    }
    writePacksFile(root, [{ id: "needles", version: "1.0.0", folders: ["web"] }]);
    git(root, "add", ".");
    git(root, "commit", "--quiet", "-m", "needles in web only");

    const scanned = await scanIn(home, root);
    expect(scanned.status).toBe("completed");
    expect(scanned.packs).toEqual([{ id: "needles", packageName: "@neralabs/rerail-pack-needles", version: "1.0.0", from: "npm", file: ".rerail/packs.json", folders: ["web"] }]);
    expect(scanned.violations.map(violation => violation.path)).toEqual(["web/a.py"]);

    // The same commit judged with its own file at a ref, while the working tree widens the pack: the ref's folders win.
    writePacksFile(root, [{ id: "needles", version: "1.0.0" }]);
    const atRef = await scanIn(home, root, { rulesRef: "HEAD" });
    expect(atRef.violations.map(violation => violation.path)).toEqual(["web/a.py"]);
    const widened = await scanIn(home, root);
    expect(widened.violations.map(violation => violation.path).sort()).toEqual(["a.py", "legacy/a.py", "web/a.py"]);
  });

  it("refuses a folder that is not in the scan's tree rather than scanning a pack that judges nothing", async () => {
    const root = checkout();
    writePacksFile(root, [{ id: "needles", version: "1.0.0", folders: ["web"] }]);
    await expect(scanIn(freshHome(), root)).rejects.toThrow(".rerail/packs.json lists the folder web for @neralabs/rerail-pack-needles@1.0.0, which is not in the repository");
    git(root, "add", ".");
    git(root, "commit", "--quiet", "-m", "web listed, not added");
    await expect(scanIn(freshHome(), root, { rulesRef: "HEAD" })).rejects.toThrow("HEAD:.rerail/packs.json lists the folder web for @neralabs/rerail-pack-needles@1.0.0, which is not a folder at that commit");
  });

  it("fails rather than scanning without a listed pack npm cannot give", async () => {
    const root = checkout();
    writePacksFile(root, [{ id: "needles", version: "9.9.9" }]);
    await expect(scanIn(freshHome(), root)).rejects.toThrow(/\.rerail\/packs\.json.*@neralabs\/rerail-pack-needles@9\.9\.9/u);
  });

  it("runs only the home's installed version of each --pack, beside the tree's own rules, in place of the packs the file lists", async () => {
    const root = checkout();
    const home = freshHome();
    installPackDirectory(TWO, "@neralabs/rerail-pack-needles", home.home, "2.0.0");
    mkdirSync(join(root, ".rerail", "rules"));
    writeFileSync(join(root, ".rerail", "rules", "tree-rule.json"), JSON.stringify(needle("tree-rule", "OWN")));
    const installs = npm.installs.length;

    const report = await scanIn(home, root, { packs: ["needles"] });

    expect(report.status).toBe("completed");
    expect(report.rulesSource).toEqual({ kind: "worktree" });
    expect(report.packs).toEqual([{ id: "needles", packageName: "@neralabs/rerail-pack-needles", version: "2.0.0", from: "home" }]);
    expect(report.rules.map(rule => [rule.ruleId, rule.mode])).toEqual([["needles-beta", "steer"], ["tree-rule", "steer"]]);
    expect(report.violations.map(violation => violation.ruleId)).toEqual(["needles-beta", "tree-rule"]);
    expect(npm.installs.length).toBe(installs);

    // The file is not read at all, so one that cannot be parsed does not stop the scan.
    writePacksFile(root, "{ \"schema\": \"rerail.packs/1\", \"packs\": [");
    expect((await scanIn(home, root, { packs: ["needles"] })).rules.map(rule => rule.ruleId)).toEqual(["needles-beta", "tree-rule"]);
  });

  it("with --rules-ref, runs --pack from the home and leaves the ref's packs out; a pack installed from a folder runs as it is set", async () => {
    const root = checkout();
    const home = freshHome();
    installPackDirectory(writePack(folder("rerail-extra-pack-"), "@acme/rerail-pack-extra", "1.0.0", { "extra-own": "OWN" }), "@acme/rerail-pack-extra", home.home);
    // The change under review lists another pack; with --pack, neither its file nor the ref's chooses the packs.
    writePacksFile(root, [{ id: "needles", version: "2.0.0" }]);

    const report = await scanIn(home, root, { packs: ["@acme/rerail-pack-extra"], rulesRef: "HEAD" });

    expect(report.rulesSource).toEqual({ kind: "ref", ref: "HEAD", commit: git(root, "rev-parse", "HEAD") });
    expect(report.packs).toEqual([{ id: "extra", packageName: "@acme/rerail-pack-extra", version: "1.0.0", from: "home" }]);
    expect(report.rules.map(rule => [rule.ruleId, rule.mode])).toEqual([["extra-own", "steer"]]);
  });
});

/** Writes each rule (id → code) as a JSON rule document into `directory`. */
function writeRules(directory: string, rules: Record<string, string>): void {
  mkdirSync(directory, { recursive: true });
  for (const [rule, code] of Object.entries(rules)) writeFileSync(join(directory, `${rule}.json`), JSON.stringify(needle(rule, code)));
}

/**
 * A committed monorepo whose top-level `.rerail/packs.json` lists three folders: `platform/.rerail`, a pack with
 * `pack.json`; `design/.rerail`, rules in `rules/` and no `pack.json`; and `shared/rules`, rule documents directly in
 * it. `ignored/.rerail` holds rules and a `packs.json` of its own, and no file lists it. `a.py` breaks every rule.
 */
function monorepo(): string {
  const root = folder("rerail-nested-packs-");
  git(root, "init", "--quiet", "--initial-branch=main");
  writePack(join(root, "platform", ".rerail"), "@acme/rerail-pack-platform", "0.1.0", { "platform-rule": "PLATFORM" });
  writeRules(join(root, "design", ".rerail", "rules"), { "design-rule": "DESIGN" });
  writeRules(join(root, "shared", "rules"), { "shared-rule": "SHARED" });
  writeRules(join(root, "ignored", ".rerail", "rules"), { "ignored-rule": "IGNORED" });
  writePacksFile(join(root, "ignored"), [{ id: "needles", version: "1.0.0" }]);
  writePacksFile(root, [{ path: "platform/.rerail" }, { path: "design/.rerail" }, { path: "shared/rules" }]);
  writeFileSync(join(root, "a.py"), "a = PLATFORM\nb = DESIGN\nc = SHARED\nd = IGNORED\ne = ALPHA\n");
  git(root, "add", ".");
  git(root, "commit", "--quiet", "-m", "seed");
  return root;
}

describe("folders of rules that .rerail/packs.json lists", () => {
  it("runs a folder with pack.json as its pack, and one without as a pack named for its path; an unlisted .rerail is left alone", async () => {
    const root = monorepo();
    const home = freshHome();
    const report = await scanIn(home, root);

    expect(report.status).toBe("completed");
    expect(report.packs).toEqual([
      { id: "platform", packageName: "@acme/rerail-pack-platform", version: "0.1.0", from: "repository", file: ".rerail/packs.json", path: "platform/.rerail" },
      { id: "design-rerail", packageName: null, version: null, from: "repository", file: ".rerail/packs.json", path: "design/.rerail" },
      { id: "shared-rules", packageName: null, version: null, from: "repository", file: ".rerail/packs.json", path: "shared/rules" },
    ]);
    expect(report.rules.map(rule => [rule.ruleId, rule.source.packId]).sort()).toEqual([
      ["design-rule", "design-rerail"],
      ["platform-rule", "platform"],
      ["shared-rule", "shared-rules"],
    ]);
    // Neither ignored/.rerail's rules nor the pack its own packs.json lists run: only the top level's file chooses.
    expect(report.violations.map(violation => violation.ruleId).sort()).toEqual(["design-rule", "platform-rule", "shared-rule"]);
  });

  it("reads the folders as they are at --rules-ref, and from the working tree without it", async () => {
    const root = monorepo();
    const home = freshHome();
    writeRules(join(root, "design", ".rerail", "rules"), { "design-rule": "DESIGN", "design-extra": "EXTRA" });

    const edited = await scanIn(home, root);
    expect(edited.rules.filter(rule => rule.source.packId === "design-rerail").map(rule => rule.ruleId).sort()).toEqual(["design-extra", "design-rule"]);

    const atRef = await scanIn(home, root, { rulesRef: "HEAD" });
    expect(atRef.packs.map(pack => [pack.id, pack.from, pack.path])).toEqual([
      ["platform", "repository", "platform/.rerail"],
      ["design-rerail", "repository", "design/.rerail"],
      ["shared-rules", "repository", "shared/rules"],
    ]);
    expect(atRef.rules.filter(rule => rule.source.packId === "design-rerail").map(rule => rule.ruleId)).toEqual(["design-rule"]);
  });

  it("fails the scan for a rule document a listed folder cannot load, naming the folder and the file", async () => {
    const root = monorepo();
    writeFileSync(join(root, "shared", "rules", "broken.json"), "{ not json");
    await expect(scanIn(freshHome(), root)).rejects.toThrow(/\.rerail\/packs\.json lists packs that do not run: shared\/rules: broken\.json: /u);
  });

  it("runs none of the listed folders when --pack sets the file aside", async () => {
    const root = monorepo();
    const home = freshHome();
    installPackDirectory(writePack(folder("rerail-extra-pack-"), "@acme/rerail-pack-extra", "1.0.0", { "extra-own": "OWN" }), "@acme/rerail-pack-extra", home.home);
    const report = await scanIn(home, root, { packs: ["extra"] });
    expect(report.packs.map(pack => pack.id)).toEqual(["extra"]);
    expect(report.rules.map(rule => rule.ruleId)).toEqual(["extra-own"]);
  });

  it("fails the scan for a listed folder that holds no rule document", async () => {
    const root = monorepo();
    mkdirSync(join(root, "empty"));
    writePacksFile(root, [{ path: "empty" }]);
    await expect(scanIn(freshHome(), root)).rejects.toThrow(".rerail/packs.json lists packs that do not run: empty: it did not load");
  });
});

/** `count` copies of `line(index)`, one per line. */
const lines = (count: number, line: (index: number) => string): string => Array.from({ length: count }, (_, index) => line(index + 1)).join("\n");

/**
 * A file per language of the complexity pack, holding one function per entry of `ccns` at that cyclomatic complexity:
 * `ccn - 1` if statements, each one path more than the function's one.
 */
const COMPLEXITY_FILES: Record<string, { path: string; text: (ccns: readonly number[]) => string }> = {
  python: { path: "src/ccn.py", text: ccns => ccns.map(ccn => `def f${ccn}(x):\n${lines(ccn - 1, at => `    if x == ${at}:\n        return ${at}`)}\n    return 0\n`).join("\n\n") },
  typescript: { path: "src/ccn.ts", text: ccns => ccns.map(ccn => `export function f${ccn}(x: number): number {\n${lines(ccn - 1, at => `  if (x === ${at}) return ${at};`)}\n  return 0;\n}\n`).join("\n") },
  javascript: { path: "src/ccn.js", text: ccns => ccns.map(ccn => `export function f${ccn}(x) {\n${lines(ccn - 1, at => `  if (x === ${at}) return ${at};`)}\n  return 0;\n}\n`).join("\n") },
  php: { path: "src/Ccn.php", text: ccns => `<?php\n${ccns.map(ccn => `function f${ccn}(int $x): int\n{\n${lines(ccn - 1, at => `    if ($x === ${at}) {\n        return ${at};\n    }`)}\n    return 0;\n}\n`).join("\n")}` },
  blade: {
    path: "resources/views/ccn.blade.php",
    text: ccns => `@php\n${ccns.map(ccn => `    $f${ccn} = function (int $x): int {\n${lines(ccn - 1, at => `        if ($x === ${at}) return ${at};`)}\n        return 0;\n    };`).join("\n")}\n@endphp\n<p>{{ $x }}</p>\n`,
  },
  rust: { path: "src/ccn.rs", text: ccns => ccns.map(ccn => `pub fn f${ccn}(x: u32) -> u32 {\n${lines(ccn - 1, at => `    if x == ${at} {\n        return ${at};\n    }`)}\n    0\n}\n`).join("\n") },
  vue: {
    path: "src/components/Ccn.vue",
    text: ccns => `<script setup lang="ts">\n${ccns.map(ccn => `function f${ccn}(x: number): number {\n${lines(ccn - 1, at => `  if (x === ${at}) return ${at};`)}\n  return 0;\n}\n`).join("\n")}</script>\n\n<template>\n  <p>ccn</p>\n</template>\n`,
  },
  java: { path: "src/main/java/com/example/Ccn.java", text: ccns => `class Ccn {\n${ccns.map(ccn => `    int f${ccn}(int x) {\n${lines(ccn - 1, at => `        if (x == ${at}) {\n            return ${at};\n        }`)}\n        return 0;\n    }\n`).join("\n")}}\n` },
};

/** A committed checkout with a function at cyclomatic complexity 6, 7, 10 and 11 in each language, listing `packs`. */
function complexityCheckout(packs: unknown): string {
  const root = folder("rerail-declared-ceiling-");
  git(root, "init", "--quiet", "--initial-branch=main");
  for (const { path, text } of Object.values(COMPLEXITY_FILES)) {
    mkdirSync(join(root, path, ".."), { recursive: true });
    writeFileSync(join(root, path), text([6, 7, 10, 11]));
  }
  writePacksFile(root, packs);
  git(root, "add", ".");
  git(root, "commit", "--quiet", "-m", "seed");
  return root;
}

const complexityPack = (config?: unknown): unknown => ({ id: "complexity", version: COMPLEXITY_VERSION, ...(config === undefined ? {} : { config }) });

/** Per language, the complexity of each function the scan flagged, and every ceiling its messages name. */
function flagged(report: ScanReport): { ccns: Record<string, number[]>; ceilings: string[] } {
  expect(report.status).toBe("completed");
  const ccns = Object.fromEntries(Object.entries(COMPLEXITY_FILES).map(([language, { path }]) => [language, report.violations
    .filter(violation => violation.path === path)
    .map(violation => Number(/has cyclomatic complexity (\d+),/u.exec(violation.message)?.[1]))
    .sort((left, right) => left - right)]));
  const ceilings = [...new Set(report.violations.map(violation => /over the ceiling of (\d+)\./u.exec(violation.message)?.[1] ?? violation.message))];
  return { ccns, ceilings };
}

const everyLanguage = (ccns: number[]): Record<string, number[]> => Object.fromEntries(Object.keys(COMPLEXITY_FILES).map(language => [language, ccns]));

/**
 * A scan that runs the complexity pack: its rules are written in `.rerail`, so each scan runs them in a child process of
 * its own (src/engine/rr/rr-runner.ts), whose start is most of the time a scan of this small checkout takes. Two scans
 * back-to-back take 54–65 s on Windows CI.
 */
const COMPLEXITY_SCANS_TIMEOUT = process.platform === "win32" ? 180_000 : 60_000;

describe("the complexity pack's ceiling, set in .rerail/packs.json", () => {
  it("flags functions over 6 without config, and over the ceiling the file sets with it, in every language, naming the ceiling", async () => {
    const root = complexityCheckout([complexityPack()]);
    const home = freshHome();
    expect(flagged(await scanIn(home, root))).toEqual({ ccns: everyLanguage([7, 10, 11]), ceilings: ["6"] });

    writePacksFile(root, [complexityPack({ ceiling: 10 })]);
    const configured = await scanIn(home, root);
    expect(flagged(configured)).toEqual({ ccns: everyLanguage([11]), ceilings: ["10"] });
    expect(configured.packs).toEqual([{ id: "complexity", packageName: "@neralabs/rerail-pack-complexity", version: COMPLEXITY_VERSION, from: "npm", file: ".rerail/packs.json", config: { ceiling: 10 } }]);
  }, COMPLEXITY_SCANS_TIMEOUT);

  // 0, 1.5 and "10" are no ceiling (a whole number of at least 1); an object, or a list holding one, is no value an
  // `option` fact holds at all.
  it.each([[0], [1.5], ["10"], [{ min: 1 }], [[10, { min: 1 }]]])("fails the scan for a ceiling of %j, naming the file, the pack and the option", async ceiling => {
    const root = complexityCheckout([complexityPack({ ceiling })]);
    await expect(scanIn(freshHome(), root)).rejects.toThrow(
      `.rerail/packs.json sets config.ceiling for @neralabs/rerail-pack-complexity@${COMPLEXITY_VERSION} to ${JSON.stringify(ceiling)}, which complexity-cyclomatic-`,
    );
  });

  it("fails the scan for an option no rule of the pack declares, naming the file, the pack and the option", async () => {
    const root = complexityCheckout([complexityPack({ ceiling: 10, max: 10 })]);
    await expect(scanIn(freshHome(), root)).rejects.toThrow(
      `.rerail/packs.json sets config.max for @neralabs/rerail-pack-complexity@${COMPLEXITY_VERSION}, which no rule of that pack declares (its rules declare ceiling)`,
    );
  });

  it("takes the ceiling from the file at --rules-ref, so a change cannot raise the ceiling it is judged by", async () => {
    const root = complexityCheckout([complexityPack({ ceiling: 10 })]);
    const home = freshHome();
    writePacksFile(root, [complexityPack({ ceiling: 20 })]);
    git(root, "commit", "--quiet", "-am", "raise the ceiling");

    expect(flagged(await scanIn(home, root))).toEqual({ ccns: everyLanguage([]), ceilings: [] });
    const atBase = await scanIn(home, root, { rulesRef: "main~1" });
    expect(flagged(atBase)).toEqual({ ccns: everyLanguage([11]), ceilings: ["10"] });
    expect(atBase.packs.map(pack => pack.config)).toEqual([{ ceiling: 10 }]);
  }, COMPLEXITY_SCANS_TIMEOUT);

  it("runs a --pack that replaces the file's packs at its defaults, not at the file's ceiling", async () => {
    const root = complexityCheckout([complexityPack({ ceiling: 10 })]);
    const home = freshHome();
    installPackDirectory(COMPLEXITY, "@neralabs/rerail-pack-complexity", home.home, COMPLEXITY_VERSION);

    const report = await scanIn(home, root, { packs: ["complexity"] });
    expect(report.packs).toEqual([{ id: "complexity", packageName: "@neralabs/rerail-pack-complexity", version: COMPLEXITY_VERSION, from: "home" }]);
    expect(flagged(report)).toEqual({ ccns: everyLanguage([7, 10, 11]), ceilings: ["6"] });
  }, COMPLEXITY_SCANS_TIMEOUT);
});

describe("rerail scan with .rerail/rerail.json repository version manifest", () => {
  it("runs normally when .rerail/rerail.json is satisfied and fails cleanly when outside core range or malformed", async () => {
    const root = checkout();
    const home = freshHome();
    const manifestPath = join(root, ".rerail", "rerail.json");

    writeFileSync(manifestPath, JSON.stringify({ core: ">=0.1.0" }));
    const ok = await scanIn(home, root);
    expect(ok.status).toBe("completed");
    expect(ok.rules.map(rule => rule.ruleId)).toEqual(["needles-alpha", "own-rule"]);

    // Even when .rerail/packs.json uses a future schema, .rerail/rerail.json fails first with the clear upgrade message.
    writePacksFile(root, JSON.stringify({ schema: "rerail.packs/2", packs: [] }));
    writeFileSync(manifestPath, JSON.stringify({ core: ">=99.0.0" }));
    await expect(scanIn(home, root)).rejects.toThrow(/This repository needs Rerail >=99\.0\.0 \(you have .+\)\. Run rerail update\./u);

    // The same check applies at --rules-ref.
    git(root, "add", ".");
    git(root, "commit", "--quiet", "-m", "require newer rerail");
    await expect(scanIn(home, root, { rulesRef: "HEAD" })).rejects.toThrow(/This repository needs Rerail >=99\.0\.0 \(you have .+\)\. Run rerail update\./u);
    expect((await scanIn(home, root, { rulesRef: "HEAD~1" })).status).toBe("completed");

    // Malformed manifest fails cleanly with a validation message.
    writeFileSync(manifestPath, "{ invalid");
    await expect(scanIn(home, root)).rejects.toThrow(/^\.rerail\/rerail\.json is not valid JSON/u);
  });
});

/** A fresh Rerail home, with the scan run by core `version` (`runningCoreVersion()`). */
function homeRunning(version: string): { home: string; databasePath: string } {
  vi.mocked(runningCoreVersion).mockReturnValue(version);
  return freshHome();
}

/** `.rerail/rerail.json` at `root` listing `packs`, in place of its `.rerail/packs.json`. */
function writeManifestPacks(root: string, packs: unknown): void {
  rmSync(join(root, ".rerail", "packs.json"), { force: true });
  writeFileSync(join(root, ".rerail", "rerail.json"), JSON.stringify({ core: ">=0.3.2-0", packs }));
}

describe("rerail scan with the packs a repository lists in .rerail/rerail.json", () => {
  it("runs and reports the manifest's packs, from the working tree and from --rules-ref", async () => {
    const root = checkout();
    const home = homeRunning("0.3.2");
    const fromPacksFile = await scanIn(home, root);
    writeManifestPacks(root, [{ id: "needles", version: "1.0.0" }, { path: "packs/own" }]);
    const working = await scanIn(home, root);
    expect(ruleShape(working)).toEqual(ruleShape(fromPacksFile));

    git(root, "add", "-A");
    git(root, "commit", "--quiet", "-m", "packs in the manifest");
    writeManifestPacks(root, []);
    const atRef = await scanIn(home, root, { rulesRef: "HEAD" });
    expect(atRef.packs.map(pack => [pack.id, pack.from])).toEqual([["needles", "npm"], ["own", "repository"]]);
    expect(atRef.violations.map(violation => violation.ruleId)).toEqual(["needles-alpha", "own-rule"]);
  });

  it("runs a pack that follows the channel at the version it gives for the running core: the file's channel, else --channel or RERAIL_CHANNEL, else latest", async () => {
    const root = checkout();
    const home = homeRunning("0.3.3");
    // needles 2.0.0 is on next, 1.0.0 on latest.
    const resolutionRegistry: ResolutionRegistry = {
      listing: async () => ({ distTags: new Map([["latest", "1.0.0"], ["next", "2.0.0"]]), versions: ["1.0.0", "2.0.0"] }),
      viewed: async (_packageName, versions) => new Map(versions.map(version => [version, { version, coreRange: ">=0.3.0-0" }])),
    };
    const needles = async (file: Record<string, unknown>, channel?: RerailChannel): Promise<unknown> => {
      rmSync(join(root, ".rerail", "packs.json"), { force: true });
      writeFileSync(join(root, ".rerail", "rerail.json"), JSON.stringify({ core: ">=0.3.3-0", ...file, packs: [{ id: "needles" }, { path: "packs/own" }] }));
      const report = await scanIn(home, root, { resolutionRegistry, ...(channel === undefined ? {} : { channel }) });
      return [report.packs.find(pack => pack.id === "needles")?.version, report.violations.map(violation => violation.ruleId)];
    };
    expect([
      await needles({ channel: "next" }),
      await needles({}, "next"),
      await needles({}),
      await needles({ channel: "latest" }, "next"),
    ]).toEqual([
      ["2.0.0", ["needles-beta", "own-rule"]],
      ["2.0.0", ["needles-beta", "own-rule"]],
      ["1.0.0", ["needles-alpha", "own-rule"]],
      ["1.0.0", ["needles-alpha", "own-rule"]],
    ]);
  });

  it("fails on a tree that lists packs in both files, naming both, in the working tree and at --rules-ref", async () => {
    const root = checkout();
    const home = homeRunning("0.3.2");
    writeFileSync(join(root, ".rerail", "rerail.json"), JSON.stringify({ core: ">=0.3.2-0", packs: [{ path: "packs/own" }] }));
    await expect(scanIn(home, root)).rejects.toThrow(/^\.rerail\/rerail\.json lists packs, and so does \.rerail\/packs\.json: /u);
    git(root, "add", "-A");
    git(root, "commit", "--quiet", "-m", "both files");
    await expect(scanIn(home, root, { rulesRef: "HEAD" })).rejects.toThrow(/^HEAD:\.rerail\/rerail\.json lists packs, and so does HEAD:\.rerail\/packs\.json: /u);
  });
});

describe("rerail scan with a folder's own .rerail/rerail.json, which the file above it references", () => {
  /**
   * A monorepo whose top level references `web`, whose file lists needles@1.0.0 and its own pack `packs/own` and
   * references `api` in turn, which lists the pack `deep`. `web` keeps its own `.rerail/rules/` too. Every rule's code
   * is in a file inside the folder it is for and in one outside it; `admin` holds a file no one references.
   */
  function monorepo(): string {
    const root = folder("rerail-monorepo-");
    git(root, "init", "--quiet", "--initial-branch=main");
    mkdirSync(join(root, ".rerail"));
    writeFileSync(join(root, ".rerail", "rerail.json"), JSON.stringify({ core: ">=0.3.2-0", configs: ["web"] }));
    mkdirSync(join(root, "web", ".rerail", "rules"), { recursive: true });
    writeFileSync(join(root, "web", ".rerail", "rerail.json"), JSON.stringify({ packs: [{ id: "needles", version: "1.0.0" }, { path: "packs/own" }], configs: ["api"] }));
    writeFileSync(join(root, "web", ".rerail", "rules", "web-rule.json"), JSON.stringify(needle("web-rule", "WEBRULE")));
    writePack(join(root, "web", "packs", "own"), "@neralabs/rerail-pack-own", "0.1.0", { "own-rule": "OWN" });
    mkdirSync(join(root, "web", "api", ".rerail"), { recursive: true });
    writeFileSync(join(root, "web", "api", ".rerail", "rerail.json"), JSON.stringify({ packs: [{ path: "deep" }] }));
    writePack(join(root, "web", "api", "deep"), "@neralabs/rerail-pack-deep", "0.1.0", { "deep-rule": "DEEP" });
    mkdirSync(join(root, "admin", ".rerail"), { recursive: true });
    writeFileSync(join(root, "admin", ".rerail", "rerail.json"), JSON.stringify({ packs: [{ id: "needles", version: "2.0.0" }] }));
    const text = "a = ALPHA\nb = BETA\nc = OWN\nd = DEEP\ne = WEBRULE\n";
    for (const at of ["", "web", "web/api", "admin"]) writeFileSync(join(root, ...at.split("/").filter(Boolean), "a.py"), text);
    git(root, "add", ".");
    git(root, "commit", "--quiet", "-m", "seed");
    return root;
  }

  it("runs each folder's packs and rules in that folder alone, from the working tree and from --rules-ref", async () => {
    const root = monorepo();
    const home = homeRunning("0.3.2");
    const expected = [
      ["deep-rule", "web/api/a.py"],
      ["needles-alpha", "web/a.py"],
      ["needles-alpha", "web/api/a.py"],
      ["own-rule", "web/a.py"],
      ["own-rule", "web/api/a.py"],
      ["web-rule", "web/a.py"],
      ["web-rule", "web/api/a.py"],
    ];
    for (const options of [{}, { rulesRef: "HEAD" }]) {
      const report = await scanIn(home, root, options);
      expect(report.violations.map(violation => [violation.ruleId, violation.path]).sort()).toEqual(expected);
      expect(report.packs.map(pack => [pack.id, pack.from, pack.folders, pack.file])).toEqual([
        ["needles", "npm", ["web"], "web/.rerail/rerail.json"],
        ["own", "repository", ["web"], "web/.rerail/rerail.json"],
        ["web-rerail", "repository", ["web"], "web/.rerail/rerail.json"],
        ["deep", "repository", ["web/api"], "web/api/.rerail/rerail.json"],
      ]);
    }
  });

  it("fails naming the folder's file when a folder's rule reuses a rule id of the top level's, from the working tree and from --rules-ref", async () => {
    const root = monorepo();
    mkdirSync(join(root, ".rerail", "rules"));
    writeFileSync(join(root, ".rerail", "rules", "no-secrets.json"), JSON.stringify(needle("no-secrets", "SECRET")));
    writeFileSync(join(root, "web", ".rerail", "rules", "x.json"), JSON.stringify(needle("no-secrets", "MATCHESNOTHING")));
    git(root, "add", ".");
    git(root, "commit", "--quiet", "-m", "a folder rule reusing the top level's id");
    const home = homeRunning("0.3.2");
    await expect(scanIn(home, root)).rejects.toThrow(/^web\/\.rerail\/rerail\.json brings in the rule no-secrets \(in web\/\.rerail\), which the top level's \.rerail\/rules\/no-secrets\.json already holds: /u);
    await expect(scanIn(home, root, { rulesRef: "HEAD" })).rejects.toThrow(/^HEAD:web\/\.rerail\/rerail\.json brings in the rule no-secrets \(in web\/\.rerail\), which the top level's HEAD:\.rerail\/rules\/no-secrets\.json already holds: /u);
  });

  it("runs no own rules for a folder whose .rerail/rules holds no rule document, from the working tree and from --rules-ref", async () => {
    const root = monorepo();
    rmSync(join(root, "web", ".rerail", "rules", "web-rule.json"));
    writeFileSync(join(root, "web", ".rerail", "rules", ".gitkeep"), "");
    git(root, "add", "-A");
    git(root, "commit", "--quiet", "-m", "no rules of web's own");
    const home = homeRunning("0.3.2");
    for (const options of [{}, { rulesRef: "HEAD" }]) {
      const report = await scanIn(home, root, options);
      expect(report.status).toBe("completed");
      expect(report.packs.map(pack => pack.id)).toEqual(["needles", "own", "deep"]);
    }
  });

  it("fails naming the folder's file, for one pack at two versions in two files", async () => {
    const root = monorepo();
    writeFileSync(join(root, "web", "api", ".rerail", "rerail.json"), JSON.stringify({ packs: [{ id: "needles", version: "2.0.0" }] }));
    await expect(scanIn(homeRunning("0.3.2"), root)).rejects.toThrow(/^web\/\.rerail\/rerail\.json and web\/api\/\.rerail\/rerail\.json list @neralabs\/rerail-pack-needles at 1\.0\.0 and 2\.0\.0: /u);
  });
});
