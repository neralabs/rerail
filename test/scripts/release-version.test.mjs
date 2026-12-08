// release-version.mjs run for real, in a throwaway git repository holding a copy of the release scripts: it reads its
// root from its own path, compares rules across git history, and runs at the top level, so nothing short of this
// reaches that comparison. `version:packs` is a stub that bumps every pack, as `changeset version` does for the packs a
// changeset names.
import { execFileSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, describe, expect, it } from "vitest";
import { linkFolder } from "../support/platform/links.ts";
import { removeFolderSync } from "../support/platform/remove-folder.ts";

const REPOSITORY = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
const BUMP = `import { readdirSync, readFileSync, writeFileSync } from "node:fs";
for (const id of readdirSync("packs")) {
  const path = \`packs/\${id}/package.json\`;
  writeFileSync(path, JSON.stringify({ ...JSON.parse(readFileSync(path, "utf8")), version: "0.1.1" }, null, 2) + "\\n");
}
`;

const directories = [];
afterEach(() => {
  for (const directory of directories.splice(0)) removeFolderSync(directory);
});

const packName = (id) => `@neralabs/rerail-pack-${id}`;

/** A repository with the release scripts, the stub and a pending changeset, and helpers to write and commit in it. */
function repository() {
  const root = mkdtempSync(join(tmpdir(), "release-version-"));
  directories.push(root);
  const write = (path, text) => {
    mkdirSync(dirname(join(root, path)), { recursive: true });
    writeFileSync(join(root, path), text);
  };
  const git = (...args) => execFileSync("git", ["-c", "user.name=test", "-c", "user.email=test@example.invalid", ...args], { cwd: root, encoding: "utf8" });
  cpSync(join(REPOSITORY, "scripts/release"), join(root, "scripts/release"), { recursive: true });
  cpSync(join(REPOSITORY, "scripts/check/check-internal-refs.mjs"), join(root, "scripts/check/check-internal-refs.mjs"));
  // core.mjs installs a released core beside its engine package, whose table reaches the build's npm command.
  cpSync(join(REPOSITORY, "scripts/build/ensure-sqlite.mjs"), join(root, "scripts/build/ensure-sqlite.mjs"));
  write("package.json", `${JSON.stringify({ name: "core", version: "1.0.0", type: "module", scripts: { "version:packs": "node bump.mjs" } }, null, 2)}\n`);
  write("bump.mjs", BUMP);
  // The scripts' dependencies; ignored, so no commit below takes the link.
  linkFolder(join(REPOSITORY, "node_modules"), join(root, "node_modules"));
  write(".gitignore", "node_modules\n");
  write(".changeset/changed-release.md", '---\n"@neralabs/rerail-pack-any": patch\n---\n');
  git("init", "-q");
  return { root, write, git };
}

/** Writes pack `id` at 0.1.0 with the rules whose ids are `rules`, each starting in Steer. */
function writePack({ write }, id, rules) {
  write(`packs/${id}/package.json`, `${JSON.stringify({ name: packName(id), version: "0.1.0" }, null, 2)}\n`);
  write(`packs/${id}/pack.json`, `${JSON.stringify({ rules: rules.map((rule) => ({ id: rule, document: `rules/${rule}.json` })) }, null, 2)}\n`);
  for (const rule of rules) write(`packs/${id}/rules/${rule}.json`, `${JSON.stringify({ mode: "steer", description: `What ${rule} wants.` })}\n`);
}

const commit = ({ git }, message) => {
  git("add", "-A");
  git("commit", "-q", "-m", message);
};

/**
 * Whether release-version.mjs can run here: it starts `npm` as a program, and Windows has only `npm.cmd`, which starts
 * through a shell. Releases are cut on Linux in CI.
 */
const NPM_RUNS = process.platform !== "win32";

/** Runs release-version.mjs in `root`. No released core is installed: the check's result is handed in as none refusing. */
function releaseVersion({ root }) {
  execFileSync("node", ["scripts/release/release-version.mjs", join(root, "body.md")], { cwd: root, stdio: "pipe", env: { ...process.env, RELEASE_CORE_REFUSALS: "{}" } });
}

describe.runIf(NPM_RUNS)("release-version.mjs, the pull request's description", () => {
  it("ends what it releases with the checklist to tick before merging, every box unticked", () => {
    const repo = repository();
    writePack(repo, "fresh", ["fresh-one"]);
    commit(repo, "the pack");
    releaseVersion(repo);
    const body = readFileSync(join(repo.root, "body.md"), "utf8");
    const checklist = body.slice(body.indexOf("## Before merging"));
    expect(body.indexOf(`\`${packName("fresh")}\``)).toBeLessThan(body.indexOf("## Before merging"));
    expect(checklist.match(/^- \[ \] \*\*.+$/gmu)).toHaveLength(7);
    for (const item of ["Release notes", "Documentation", "`context7.json`", "Skills and slash commands", "`docs/internal-testing.md`", "Scrub", "npm package pages"]) {
      expect(checklist).toContain(`- [ ] **${item}.**`);
    }
  });

  it("leaves testing the release to after merging, on next, before it is promoted", () => {
    const repo = repository();
    writePack(repo, "fresh", ["fresh-one"]);
    commit(repo, "the pack");
    releaseVersion(repo);
    const checklist = readFileSync(join(repo.root, "body.md"), "utf8").split("## Before merging")[1];
    expect(checklist).not.toContain("End-user testing");
    expect(checklist).toContain('After merging, test the release on `next`, then promote it (docs/release.md, "Before promoting").');
  });

  it("tells whoever merges that it publishes to next, where the release waits to be promoted", () => {
    const repo = repository();
    writePack(repo, "fresh", ["fresh-one"]);
    commit(repo, "the pack");
    releaseVersion(repo);
    const body = readFileSync(join(repo.root, "body.md"), "utf8");
    expect(body).toContain("Merging this pull request releases these packages to npm under `next`, where they wait to be promoted to `latest`");
    expect(body).not.toContain("under `latest`");
  });

  it("says main has no lead for core's notes and that release prep writes it on top, not that the branch has none", () => {
    const repo = repository();
    writePack(repo, "any", ["any-one"]);
    repo.write("package-lock.json", `${JSON.stringify({ name: "core", version: "1.0.0", lockfileVersion: 3, packages: { "": { name: "core", version: "1.0.0" } } }, null, 2)}\n`);
    for (const path of ["plugins/claude/.claude-plugin/plugin.json", "plugins/codex/plugin.json", "plugins/cursor/.cursor-plugin/plugin.json"]) repo.write(path, '{\n  "version": "1.0.0"\n}\n');
    for (const agent of ["claude", "codex", "cursor"]) {
      repo.write(`plugins/${agent}/skills/install/SKILL.md`, "npm install -g @neralabs/rerail@1.0.0\n");
      repo.write(`plugins/${agent}/README.md`, "`@neralabs/rerail@1.0.0`\n");
    }
    repo.write("CHANGELOG.md", "# Changelog\n\n## 1.0.0 (2026-01-01)\n\nThe first release.\n");
    repo.write("src/a.ts", "export const a = 1;\n");
    commit(repo, "core 1.0.0");
    repo.git("tag", "v1.0.0");
    repo.write("src/a.ts", "export const a = 2;\n");
    repo.write(".changelog/fixed-a.md", "`a` is two.\n");
    commit(repo, "a fix");
    releaseVersion(repo);
    const body = readFileSync(join(repo.root, "body.md"), "utf8");
    expect(body).toContain("| `@neralabs/rerail` | 1.0.0 → 1.0.1 |");
    expect(body).toContain("> `main` has no lead for 1.0.1's notes, so the notes below open with an entry. The release-prep workflow writes the lead in its commit on top of this branch");
    expect(body).not.toContain("have no lead yet");
  });
});

describe.runIf(NPM_RUNS)("release-version.mjs, each released pack's rules", () => {
  it("lists every rule of a pack never released as added", () => {
    const repo = repository();
    writePack(repo, "fresh", ["fresh-one", "fresh-two"]);
    commit(repo, "the pack");
    releaseVersion(repo);
    const changelog = readFileSync(join(repo.root, "packs/fresh/CHANGELOG.md"), "utf8");
    expect(changelog).toContain("## 0.1.1 (");
    expect(changelog).toContain("2 rules, all on by default.");
    expect(changelog).toContain("### Added");
    expect(changelog).toContain("- `fresh-one` (starts in Steer): What fresh-one wants.");
    expect(changelog).toContain("- `fresh-two` (starts in Steer): What fresh-two wants.");
    expect(changelog).not.toContain("No change to its rules");
  });

  it("lists only the rules new since a released pack's last release as added", () => {
    const repo = repository();
    writePack(repo, "tagged", ["tagged-old"]);
    commit(repo, "the pack");
    repo.git("tag", `${packName("tagged")}@0.1.0`);
    writePack(repo, "tagged", ["tagged-old", "tagged-new"]);
    commit(repo, "a new rule");
    releaseVersion(repo);
    const changelog = readFileSync(join(repo.root, "packs/tagged/CHANGELOG.md"), "utf8");
    expect(changelog).toContain("- `tagged-new` (starts in Steer): What tagged-new wants.");
    expect(changelog).not.toContain("`tagged-old`");
  });

  /** Writes pack `id` at 0.1.0 with its rules written in `.rerail`, `{ id: [mode, description as written] }`. */
  function writeRerailPack({ write }, id, rules) {
    write(`packs/${id}/package.json`, `${JSON.stringify({ name: packName(id), version: "0.1.0" }, null, 2)}\n`);
    write(`packs/${id}/pack.json`, `${JSON.stringify({ rules: Object.keys(rules).map((rule) => ({ id: rule, document: `rules/${rule}.rerail` })) }, null, 2)}\n`);
    for (const [rule, [mode, description]] of Object.entries(rules)) {
      const header = [`.policy "${rule}" revision 1`, `.description "${description}"`, '.language python', `.mode ${mode}`, '.scope include "**/*.py"'];
      write(`packs/${id}/rules/${rule}.rerail`, `${header.join("\n")}\n// .mode block, in a comment, is not the rule's mode.\n`);
    }
  }

  it("reads the mode and description of a rule written in .rerail, its escapes undone", () => {
    const repo = repository();
    writeRerailPack(repo, "written", { "written-steer": ["steer", 'Call \\"exists()\\", not count().'], "written-log": ["log", "Back\\\\slash and \\u{e9}t\\u00e9."] });
    commit(repo, "the pack");
    releaseVersion(repo);
    const changelog = readFileSync(join(repo.root, "packs/written/CHANGELOG.md"), "utf8");
    expect(changelog).toContain("2 rules, all on by default.");
    expect(changelog).toContain('- `written-steer` (starts in Steer): Call "exists()", not count().');
    expect(changelog).toContain("- `written-log` (starts in Log): Back\\slash and été.");
  });

  it("compares a .rerail rule's mode at the pack's last release with its mode now", () => {
    const repo = repository();
    writeRerailPack(repo, "moved", { "moved-rule": ["steer", "What moved-rule wants."] });
    commit(repo, "the pack");
    repo.git("tag", `${packName("moved")}@0.1.0`);
    writeRerailPack(repo, "moved", { "moved-rule": ["log", "What moved-rule wants."] });
    commit(repo, "the rule starts in Log");
    releaseVersion(repo);
    const changelog = readFileSync(join(repo.root, "packs/moved/CHANGELOG.md"), "utf8");
    expect(changelog).toContain("- `moved-rule` now starts in Log (was in Steer).");
  });
});

describe.runIf(NPM_RUNS)("release-version.mjs, a released pack's core range", () => {
  const CORE = "@neralabs/rerail";
  const java = { mode: "steer", description: "A Java rule.", clauses: [{ forbid: { ast: { language: "java" } } }] };
  const python = { mode: "steer", description: "A Python rule.", clauses: [{ forbid: { ast: { language: "python" } } }] };

  /** Writes pack `id` at 0.1.0 with the core range `range`, its rules `{ id: document }`, and `heldOff` naming the ones it holds off. */
  function writeRangedPack({ write }, id, range, rules, heldOff = []) {
    const manifest = { name: packName(id), version: "0.1.0", peerDependencies: { [CORE]: range }, peerDependenciesMeta: { [CORE]: { optional: true } } };
    write(`packs/${id}/package.json`, `${JSON.stringify(manifest, null, 2)}\n`);
    const entries = Object.keys(rules).map((rule) => ({ id: rule, document: `rules/${rule}.json`, ...(heldOff.includes(rule) ? { on: false, heldOff: "Its steer does harm." } : {}) }));
    write(`packs/${id}/pack.json`, `${JSON.stringify({ rules: entries }, null, 2)}\n`);
    for (const [rule, document] of Object.entries(rules)) write(`packs/${id}/rules/${rule}.json`, `${JSON.stringify(document)}\n`);
  }

  /** A lockfile recording each of `ids` as a workspace with the core range `range`. */
  function writeLock({ write }, ids, range) {
    const packages = { "": { name: "core", version: "1.0.0" } };
    for (const id of ids) packages[`packs/${id}`] = { name: packName(id), version: "0.1.0", peerDependencies: { [CORE]: range }, peerDependenciesMeta: { [CORE]: { optional: true } } };
    write("package-lock.json", `${JSON.stringify({ name: "core", version: "1.0.0", lockfileVersion: 3, packages }, null, 2)}\n`);
  }

  const rangeOf = ({ root }, id) => JSON.parse(readFileSync(join(root, `packs/${id}/package.json`), "utf8")).peerDependencies[CORE];
  const lockedRangeOf = ({ root }, id) => JSON.parse(readFileSync(join(root, "package-lock.json"), "utf8")).packages[`packs/${id}`].peerDependencies[CORE];

  it("raises it for a pack holding a rule off and for one with a rule in a language added since, in package.json and the lockfile, and leaves the others", () => {
    const repo = repository();
    writeRangedPack(repo, "held", ">=0.1.0-0", { "held-one": python, "held-two": python }, ["held-two"]);
    writeRangedPack(repo, "javaish", ">=0.1.0-0", { "javaish-one": java });
    writeRangedPack(repo, "plain", ">=0.1.0-0", { "plain-one": python });
    writeLock(repo, ["held", "javaish", "plain"], ">=0.1.0-0");
    commit(repo, "the packs");
    const plainBefore = readFileSync(join(repo.root, "packs/plain/package.json"), "utf8");
    releaseVersion(repo);
    expect([rangeOf(repo, "held"), lockedRangeOf(repo, "held")]).toEqual([">=0.1.5-0", ">=0.1.5-0"]);
    expect([rangeOf(repo, "javaish"), lockedRangeOf(repo, "javaish")]).toEqual([">=0.1.5-0", ">=0.1.5-0"]);
    expect([rangeOf(repo, "plain"), lockedRangeOf(repo, "plain")]).toEqual([">=0.1.0-0", ">=0.1.0-0"]);
    // Only the version the stub bumped differs in the pack no older core refuses.
    expect(readFileSync(join(repo.root, "packs/plain/package.json"), "utf8")).toBe(plainBefore.replace('"0.1.0"', '"0.1.1"'));
    const body = readFileSync(join(repo.root, "body.md"), "utf8");
    expect(body).toContain(`- \`${packName("held")}\`: \`>=0.1.0-0\` → \`>=0.1.5-0\``);
    expect(body).toContain(`- \`${packName("javaish")}\`: \`>=0.1.0-0\` → \`>=0.1.5-0\``);
    expect(body).not.toContain(`- \`${packName("plain")}\`: `);
    expect(body).not.toContain("Not released by this pull request");
    expect(body).not.toContain("Do not merge yet");
  });

  it("raises it for a pack whose ast rule uses a key added since, and not for one with a utility named like it", () => {
    const repo = repository();
    const rule = (ast) => ({ mode: "steer", description: "A Python rule.", clauses: [{ forbid: { ast: { language: "python", ...ast } } }] });
    writeRangedPack(repo, "storing", ">=0.1.0-0", { "storing-one": rule({ rule: { kind: "tuple", has: { regex: "^,$", stored: "the tape keeps the comma" } } }) });
    writeRangedPack(repo, "naming", ">=0.1.0-0", { "naming-one": rule({ rule: { matches: "stored" }, utils: { stored: { kind: "assignment" } } }) });
    writeLock(repo, ["storing", "naming"], ">=0.1.0-0");
    commit(repo, "the packs");
    releaseVersion(repo);
    expect([rangeOf(repo, "storing"), lockedRangeOf(repo, "storing")]).toEqual([">=0.2.0-0", ">=0.2.0-0"]);
    expect([rangeOf(repo, "naming"), lockedRangeOf(repo, "naming")]).toEqual([">=0.1.0-0", ">=0.1.0-0"]);
  });

  it("changes nothing but the range in the package.json it raises", () => {
    const repo = repository();
    writeRangedPack(repo, "javaish", ">=0.1.0-0", { "javaish-one": java });
    commit(repo, "the pack");
    const before = readFileSync(join(repo.root, "packs/javaish/package.json"), "utf8");
    releaseVersion(repo);
    expect(readFileSync(join(repo.root, "packs/javaish/package.json"), "utf8")).toBe(before.replace('"0.1.0"', '"0.1.1"').replace('">=0.1.0-0"', '">=0.1.5-0"'));
  });

  it("leaves a range alone while core is older than the release that first loads the pack", () => {
    const repo = repository();
    repo.write("package.json", `${JSON.stringify({ name: "core", version: "0.1.4", type: "module", scripts: { "version:packs": "node bump.mjs" } }, null, 2)}\n`);
    writeRangedPack(repo, "javaish", ">=0.1.0-0", { "javaish-one": java });
    writeLock(repo, ["javaish"], ">=0.1.0-0");
    commit(repo, "the pack");
    releaseVersion(repo);
    expect([rangeOf(repo, "javaish"), lockedRangeOf(repo, "javaish")]).toEqual([">=0.1.0-0", ">=0.1.0-0"]);
    const body = readFileSync(join(repo.root, "body.md"), "utf8");
    expect(body).not.toContain("Core range raised");
    // The pack is released here and core stays at 0.1.4, which cannot load it: nothing released could.
    expect(body).toContain(`> Do not merge yet: this pull request releases \`${packName("javaish")}\` (needs Rerail 0.1.5 or newer) and leaves core at 0.1.4, so no released Rerail could load it.`);
  });

  it("leaves a range that already leaves older cores out", () => {
    const repo = repository();
    writeRangedPack(repo, "javaish", ">=0.1.5-0", { "javaish-one": java });
    commit(repo, "the pack");
    releaseVersion(repo);
    expect(rangeOf(repo, "javaish")).toBe(">=0.1.5-0");
    expect(readFileSync(join(repo.root, "body.md"), "utf8")).not.toContain("Core range raised");
  });

  it("stops at a released pack whose range is not a plain >=<version>, and leaves the range as it is", () => {
    const repo = repository();
    writeRangedPack(repo, "capped", ">=0.1.0-0 <0.2.0", { "capped-one": java });
    commit(repo, "the pack");
    let stderr = "";
    try {
      releaseVersion(repo);
    } catch (error) {
      stderr = String(error.stderr);
    }
    expect(stderr).toContain("packs/capped/package.json: its core range >=0.1.0-0 <0.2.0 admits Rerail older than this release needs and is not a plain >=<version>; raise it by hand to >=0.1.5-0 or stricter");
    expect(rangeOf(repo, "capped")).toBe(">=0.1.0-0 <0.2.0");
  });

  it("releases the others when a pack it does not release has such a range, and says to raise that one by hand", () => {
    const repo = repository();
    repo.write("bump.mjs", BUMP.replace('for (const id of readdirSync("packs")) {', 'for (const id of ["moving"]) {'));
    writeRangedPack(repo, "moving", ">=0.1.0-0", { "moving-one": java });
    writeRangedPack(repo, "idle", ">=0.1.0-0||>=2.0.0", { "idle-one": java });
    commit(repo, "the packs");
    releaseVersion(repo);
    expect(rangeOf(repo, "moving")).toBe(">=0.1.5-0");
    expect(rangeOf(repo, "idle")).toBe(">=0.1.0-0||>=2.0.0");
    expect(readFileSync(join(repo.root, "body.md"), "utf8")).toContain(
      `\`${packName("idle")}\` (\`>=0.1.0-0||>=2.0.0\`, needs \`>=0.1.5-0\`, raised by hand: it is not a plain \`>=<version>\`)`,
    );
  });

  it("warns of a pack that needs it and is not released, and does not edit it", () => {
    const repo = repository();
    // The stub bumps only `moving`, as `changeset version` bumps only the packs a changeset names.
    repo.write("bump.mjs", BUMP.replace('for (const id of readdirSync("packs")) {', 'for (const id of ["moving"]) {'));
    writeRangedPack(repo, "moving", ">=0.1.0-0", { "moving-one": python });
    writeRangedPack(repo, "idle", ">=0.1.0-0", { "idle-one": java });
    commit(repo, "the packs");
    const idleBefore = readFileSync(join(repo.root, "packs/idle/package.json"), "utf8");
    releaseVersion(repo);
    expect(readFileSync(join(repo.root, "packs/idle/package.json"), "utf8")).toBe(idleBefore);
    const body = readFileSync(join(repo.root, "body.md"), "utf8");
    expect(body).toContain(`Not released by this pull request, and an older Rerail cannot load it: \`${packName("idle")}\` (\`>=0.1.0-0\`, needs \`>=0.1.5-0\`).`);
    expect(body).not.toContain("Core range raised");
  });
});
