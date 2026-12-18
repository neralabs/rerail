/**
 * A pack a repository keeps (a `path` entry with `pack.json` and `package.json`) across Rerail releases: its core range
 * is read as semver reads it, with no floor of its own, and its rules are judged one by one, so a team whose members
 * run different releases keeps one range that every one of them loads (docs/repository-packs.md, "A pack's core range").
 */
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import semver from "semver";
import { afterEach, describe, expect, it } from "vitest";
import { describeRerailRules, type RerailDescriber } from "../../../../src/engine/catalog/rerail-rules/rerail-rule.js";
import { localSources, readRuleCatalog, repositoryPackCoreProblem, widenedRepositoryPackRange } from "../../../../src/engine/catalog/rule-catalog.js";
import { installPackDirectory, thirdPartyPack } from "../../../support/installed-packs.js";
import type { RrDescription } from "../../../../src/engine/rr/rr-runner.js";
import { removeFolderSync } from "../../../support/platform/remove-folder.js";

const roots: string[] = [];
afterEach(() => {
  for (const root of roots.splice(0)) removeFolderSync(root);
});

/** The releases a team upgrading gradually runs side by side, prereleases among them. */
const VERSIONS = ["0.1.0", "0.2.1", "0.2.7", "0.3.0-canary.1", "0.3.0", "0.3.3", "0.3.4-canary.2", "0.3.4", "0.4.0", "1.0.0"];

/** Ranges a team writes for a pack it keeps: every form semver reads, over those versions, and two it does not. */
const RANGES = [
  ...VERSIONS.flatMap(version => [`>=${version}`, `^${version}`, `~${version}`, `<${version}`, version]),
  ">=0.2.1-0", ">=0.3.0-0", "0.2.x", "*", ">=0.2.1 <0.3.0", "0.2.1 - 0.2.7", "^0.2.1 || ^0.4.0", "<0.2.0 || >=0.4.0", "latest", ">=0.2.1 <",
];

const admits = (version: string, range: string): boolean => semver.validRange(range) !== null && semver.satisfies(version, range, { includePrerelease: true });

describe("a repository pack's core range", () => {
  it("refuses a release exactly when semver says the range leaves it out, and says which fix applies", () => {
    for (const range of RANGES) {
      for (const version of VERSIONS) {
        const problem = repositoryPackCoreProblem(range, version);
        expect({ range, version, refused: problem !== undefined }).toEqual({ range, version, refused: !admits(version, range) });
        if (problem === undefined) continue;
        const older = semver.validRange(range) !== null && semver.ltr(version, range, { includePrerelease: true });
        // Older than the range: only an update fixes it. Newer than it, or a range that is none: the migration does.
        expect({ range, version, advice: problem.includes("`rerail update`") ? "update" : problem.includes("`rerail migrate`") ? "migrate" : "none" })
          .toEqual({ range, version, advice: older ? "update" : "migrate" });
      }
    }
  });

  it("sets no bound when the pack has no package.json range", () => {
    for (const version of VERSIONS) expect(repositoryPackCoreProblem(undefined, version)).toBeUndefined();
  });

  it("is widened, where a release newer than it is left out, to one that admits that release and every release it admitted", () => {
    for (const range of RANGES) {
      for (const version of VERSIONS) {
        const widened = widenedRepositoryPackRange(range, version);
        const older = semver.validRange(range) !== null && semver.ltr(version, range, { includePrerelease: true });
        expect({ range, version, widened: widened !== undefined }).toEqual({ range, version, widened: !admits(version, range) && !older });
        if (widened === undefined) continue;
        expect({ range, version, widened, admitsIt: admits(version, widened) }).toEqual({ range, version, widened, admitsIt: true });
        for (const other of VERSIONS.filter(candidate => admits(candidate, range))) {
          expect({ range, widened, other, kept: admits(other, widened) }).toEqual({ range, widened, other, kept: true });
        }
        // Widening twice changes nothing: the migration converges.
        expect(widenedRepositoryPackRange(widened, version)).toBeUndefined();
      }
    }
  });

  it("widens a 0.2 caret range to the open range 0.2.x and 0.3.x both admit", () => {
    expect(widenedRepositoryPackRange("^0.2.1", "0.3.4")).toBe(">=0.2.1");
    expect(widenedRepositoryPackRange(">=0.2.1", "0.3.4")).toBeUndefined();
    expect(widenedRepositoryPackRange(">=9.0.0", "0.3.4")).toBeUndefined();
  });
});

/** A `.rerail` rule `id` flagging `print()` in Python, with `header` lines after `.policy`. */
const ruleText = (id: string, header = ""): string => [
  `.policy "${id}" revision 1`,
  ...(header === "" ? [] : [header]),
  `.description "Flag print calls."`,
  `.language python`,
  `.mode steer`,
  `.scope include "**/*.py"`,
  `.violation P001(at: node) "Avoid print()."`,
  `P001(c) :- kind(c, "call"), field(c, "function", f), text(f, "print").`,
  "",
].join("\n");

/**
 * A pack as a team keeps one in its repository (`<folder>/.rerail`): `pack.json`, `package.json` naming core `range`
 * (none when undefined), and one `.rerail` rule per entry of `rules`, by id to its text.
 */
function repositoryPack(range: string | undefined, rules: Record<string, string>): string {
  const root = realpathSync(mkdtempSync(join(tmpdir(), "rerail-repository-pack-")));
  roots.push(root);
  const directory = join(root, "app", ".rerail");
  mkdirSync(join(directory, "rules"), { recursive: true });
  writeFileSync(join(directory, "pack.json"), JSON.stringify({
    format: "rerail.rule-pack/v1", id: "app-rules", name: "App rules", category: "repository", covers: "The app's own rules.", reason: "kept in the repository",
    match: { any: [{ files: ["**/*.py"], label: "*.py files" }] },
    rules: Object.keys(rules).map(id => ({ id, document: `rules/${id}.rerail`, title: id, group: "App", on: true })),
  }, null, 2));
  if (range !== undefined) {
    writeFileSync(join(directory, "package.json"), JSON.stringify({
      name: "@acme/rerail-pack-app-rules", version: "1.0.0", private: true, files: ["pack.json", "rules"], peerDependencies: { "@neralabs/rerail": range },
    }, null, 2));
  }
  for (const [id, text] of Object.entries(rules)) writeFileSync(join(directory, "rules", `${id}.rerail`), text);
  return directory;
}

/** The engine's readings, each file read once across the cases: the property re-reads one pack at many versions. */
function keptDescriber(): RerailDescriber {
  const kept = new Map<string, RrDescription>();
  return paths => {
    const missing = paths.filter(path => !kept.has(path));
    describeRerailRules(missing).forEach((row, at) => kept.set(missing[at]!, row));
    return paths.map(path => kept.get(path)!);
  };
}

/** `directory` read as a repository pack (`repositoryPacks`, as `declaredPackCatalog` sets it) on core `coreVersion`. */
function asRepositoryPack(directory: string, coreVersion: string, describe: RerailDescriber = describeRerailRules) {
  return readRuleCatalog([directory], {
    coreVersion,
    compile: true,
    repositoryPacks: new Set([directory]),
    compileChecks: { describe, verdict: () => undefined, record: () => {}, save: () => {} },
  });
}

describe("a repository pack in the catalog", { timeout: 120_000 }, () => {
  it("loads on every release its range admits, and only there, when its rules load", () => {
    const directory = repositoryPack(">=0.2.1", { "app-no-print": ruleText("app-no-print") });
    const describe = keptDescriber();
    for (const range of [">=0.2.1", "^0.2.1", ">=0.3.0-0", "0.2.x", "*", ">=0.2.1 <0.3.0", "<0.2.0 || >=0.4.0", ">=9.0.0"]) {
      writeFileSync(join(directory, "package.json"), JSON.stringify({ name: "@acme/rerail-pack-app-rules", version: "1.0.0", files: ["pack.json", "rules"], peerDependencies: { "@neralabs/rerail": range } }));
      for (const version of ["0.2.7", "0.3.0", "0.3.4-canary.2", "0.3.4", "0.4.0"]) {
        const catalog = asRepositoryPack(directory, version, describe);
        expect({ range, version, loads: catalog.packs.has("app-rules") }).toEqual({ range, version, loads: admits(version, range) });
      }
    }
  });

  it("runs the >=0.2.1 pack a team wrote for 0.2 on 0.3, while an installed pack with that range is still refused", () => {
    const directory = repositoryPack(">=0.2.1", { "app-no-print": ruleText("app-no-print") });
    const catalog = asRepositoryPack(directory, "0.3.4");
    expect({ packs: [...catalog.packs.keys()], rules: catalog.packs.get("app-rules")?.rules.map(rule => rule.id), skipped: catalog.skipped })
      .toEqual({ packs: ["app-rules"], rules: ["app-no-print"], skipped: [] });
    expect(readRuleCatalog([directory], { coreVersion: "0.3.4", compile: true }).skipped.map(entry => entry.reason))
      .toEqual([expect.stringContaining("`rerail packs update` installs a 0.3.0+ pack")]);
  });

  it.each(["folder", "tarball"] as const)("keeps installed %s provenance across the pre-0.3 range gate, without admitting published packages", kind => {
    const source = repositoryPack(">=0.2.1", { "app-no-print": ruleText("app-no-print"), "app-future": ruleText("app-future", `.engine "99.0.0"`), "app-old": "this is no rule\n" });
    const home = join(source, "test-home");
    const origin = kind === "folder" ? source : join(source, "pack.tgz");
    const directory = installPackDirectory(source, "@acme/rerail-pack-app-rules", home, `file:${origin}`);
    const catalog = readRuleCatalog([directory], { coreVersion: "0.3.4", compile: true, localSources: localSources(home, [directory]) });
    expect(catalog.packs.get("app-rules")?.localSource?.kind).toBe(kind);
    expect(catalog.packs.get("app-rules")?.rules.map(rule => rule.id)).toEqual(["app-no-print"]);
    expect(catalog.skipped.map(entry => entry.path)).toEqual([join(directory, "rules", "app-future.rerail"), join(directory, "rules", "app-old.rerail")]);
    for (const skipped of catalog.skipped) {
      expect(skipped.reason).toContain(origin);
      expect(skipped.reason).toContain("rerail packs add");
      expect(skipped.reason).not.toContain("rerail migrate");
    }
    expect(readRuleCatalog([directory], { coreVersion: "0.3.4", compile: true }).packs.has("app-rules")).toBe(false);
    const older = readRuleCatalog([directory], { coreVersion: "0.2.0", localSources: localSources(home, [directory]) });
    expect(older.packs.has("app-rules")).toBe(false);
    expect(older.skipped.some(entry => entry.reason.includes("newer Rerail"))).toBe(true);
  });

  it.each(["folder", "tarball"] as const)("points an unreadable local %s pack to its source, not the invoking repository", kind => {
    const root = realpathSync(mkdtempSync(join(tmpdir(), "rerail-local-pack-advice-")));
    roots.push(root);
    const source = thirdPartyPack(join(root, "authored source"), "@acme/rerail-pack-local", "local", "1.0.0", "^0.2.1");
    const manifest = JSON.parse(readFileSync(join(source, "pack.json"), "utf8")) as Record<string, unknown>;
    writeFileSync(join(source, "pack.json"), JSON.stringify({ ...manifest, category: "invalid" }));
    const home = join(root, "home");
    const origin = kind === "folder" ? source : join(root, "authored source", "pack.tgz");
    const directory = installPackDirectory(source, "@acme/rerail-pack-local", home, `file:${origin}`);
    const catalog = readRuleCatalog([directory], { coreVersion: "0.3.4", localSources: localSources(home, [directory]) });
    expect(catalog.packs.has("local")).toBe(false);
    expect(catalog.skipped[0]?.reason).toContain(origin);
    expect(catalog.skipped[0]?.reason).toContain("rerail packs add");
    expect(catalog.skipped[0]?.reason).not.toContain("rerail migrate");
  });

  it("leaves out only a rule whose .engine is newer than this engine, naming its file and rerail update, and runs the rest", () => {
    const directory = repositoryPack(">=0.2.1", { "app-no-print": ruleText("app-no-print"), "app-future": ruleText("app-future", `.engine "99.0.0"`) });
    const catalog = asRepositoryPack(directory, "0.3.4");
    expect(catalog.packs.get("app-rules")?.rules.map(rule => rule.id)).toEqual(["app-no-print"]);
    expect(catalog.documents.has("app-future")).toBe(false);
    expect(catalog.skipped).toEqual([{
      path: join(directory, "rules", "app-future.rerail"), packageName: "@acme/rerail-pack-app-rules", version: "1.0.0",
      reason: expect.stringMatching(/app-future.*requires Rerail engine 99\.0\.0.*`rerail update` installs the newest Rerail$/su),
    }]);
  });

  it("leaves out a rule this engine cannot read in a pack written for 0.2, naming its file and rerail migrate", () => {
    const directory = repositoryPack(">=0.2.1", { "app-no-print": ruleText("app-no-print"), "app-old": "this is no rule\n" });
    const catalog = asRepositoryPack(directory, "0.3.4");
    expect(catalog.packs.get("app-rules")?.rules.map(rule => rule.id)).toEqual(["app-no-print"]);
    expect(catalog.skipped.map(entry => ({ path: entry.path, migrate: entry.reason.endsWith("run `rerail migrate` in this repository to port its .rerail rules to this Rerail") })))
      .toEqual([{ path: join(directory, "rules", "app-old.rerail"), migrate: true }]);
  });

  it("refuses a pack whose range leaves this release out from above, naming the range rerail migrate writes", () => {
    const directory = repositoryPack("^0.2.1", { "app-no-print": ruleText("app-no-print") });
    expect(asRepositoryPack(directory, "0.3.4").skipped.map(({ path, reason }) => ({ path, reason }))).toEqual([{
      path: directory,
      reason: "its package.json says it is for Rerail ^0.2.1, and this Rerail is 0.3.4. Run `rerail migrate` in this repository: it widens the range to \">=0.2.1\", which keeps every release it admits now, and ports the pack's .rerail rules to this Rerail",
    }]);
  });
});
