// scripts/release/core.mjs, core-paths.mjs and dist-tags.mjs: when core is released (what it ships changed since its
// last tag), the version it takes, the changelog and version edits the Release pull request makes, the tag guard,
// `next` kept from trailing `latest`, the refusal of a preview older than `latest`, the check of a release's
// dist-tags, and the core range a pack must carry for what it ships, which the pack validation's check 5 and the
// Release pull request both read.

import { execFileSync, spawnSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import semver from "semver";
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { changesPackage, coreChanges, lockChangesCore, matrixChanges, publishRetryRefusal, retrySummary, shipsWithCore } from "../../scripts/release/core-paths.mjs";
import { admitsRefusingCore, canaryCoreRange, CHANGE_TYPES, coreChangesBesideVersion, changelogEntries, changelogEntryFileRefusal, changelogEntryType, changelogEntryTypeRefusal, changelogLead, changelogLeadRefusal, changelogSection, coreBeforeFloor, coreFloor, coreTagRefusal, DIMENSIONS_SINCE, firstChangelogSection, handWrittenChangelogEntries, HELD_OFF_SINCE, heldOffRules, isOpenRange, LANGUAGE_SINCE, newChangelogEntries, nextCoreVersion, NO_CHANGELOG_ENTRIES, PACK_FIELD_SINCE, packFieldsUsed, PLUGIN_PINS, raisedCoreRange, readChangelogEntries, releaseChangelog, RERAIL_DOCUMENTS_SINCE, rerailRules, RULE_KEY_SINCE, RUST_ENGINE_VERSION_FILE, setLockVersion, setPackageVersion, setPluginVersion, setRustEngineVersion, shippedLanguages, shippedRuleKeys, statedCore, unreleasedChangelogEntries } from "../../scripts/release/core.mjs";
import { RELEASE_NOTE_WORDS, releaseNoteRefusal } from "../../scripts/release/release-notes.mjs";
import { CANARY_TAG, compareVersions, distTagReport, nextTrails, parseDistTagList, parseExpectation, publishRefusal, raiseNext, readDistTagsOrNone, releaseChannel } from "../../scripts/release/dist-tags.mjs";
import { admitsPreBreakingCore, isOlderThanCoreRange, satisfiesCoreRange } from "../../src/engine/index.ts";
import { linkFolder } from "../support/platform/links.ts";
import { removeFolderSync } from "../support/platform/remove-folder.ts";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..", "..");

describe("shipsWithCore", () => {
  it("counts the source, engine, build inputs and package files, and not the packs, docs, CI, tests or dev scripts", () => {
    for (const path of ["src/cli/cli.ts", "native/src/lib.rs", "languages/python.json", "ui/src/App.tsx", "package.json", "Cargo.lock", "scripts/build/copy-ui.mjs", "skills/rerail/SKILL.md", "README.md"]) {
      expect(shipsWithCore(path), path).toBe(true);
    }
    for (const path of ["packs/python/rules/x.rerail", "packs/python/rules/lib/x.rerail", "packs/python/candidates/rules/x.json", "docs/pack-format.md", "scripts/build/docs-site.mjs", ".github/workflows/ci.yml", ".changeset/a.md", ".changelog/a.md", "test/scripts/x.test.mjs", "integration/x.test.ts", "e2e/smoke.spec.ts", "scripts/release/core.mjs", "scripts/dev/rerail-dev.mjs", "scripts/pack-data/derive.ts", "CHANGELOG.md", "CONTRIBUTING.md", "CODE_OF_CONDUCT.md", ".cursor-plugin/marketplace.json", ".claude/skills/release-prep/SKILL.md", ".claude/agents/release-prep.md"]) {
      expect(shipsWithCore(path), path).toBe(false);
    }
  });

  it("counts the .rerail rule library core ships from docs/, and no other documentation", () => {
    for (const path of ["docs/rule-syntax/lib/core.rerail", "docs/rule-syntax/lib/python/calls.rerail", "native/src/code_rule_dsl/typing/programs/sources.rerail"]) {
      expect(shipsWithCore(path), path).toBe(true);
    }
    for (const path of ["docs/rule-syntax/packs/rr/rr-input-outside-repository.rerail", "docs/rule-syntax/packs/python/originals/bandit-b308-mark-safe.json", "docs/rule-syntax/README.md", "docs/rule-syntax/library.md", "docs/rule-syntax/lib-notes.md"]) {
      expect(shipsWithCore(path), path).toBe(false);
    }
  });
});

describe("lockChangesCore and coreChanges", () => {
  const lock = (packs, root = "1.0.0") => JSON.stringify({ version: "0.1.0", packages: { "": { version: "0.1.0" }, "node_modules/semver": { version: root }, "packs/python": { version: packs } } });

  it("leaves out a lockfile change only to pack workspace entries, as the pack release makes", () => {
    expect(lockChangesCore(lock("0.1.3"), lock("0.1.4"))).toBe(false);
    expect(lockChangesCore(lock("0.1.3"), lock("0.1.3", "1.0.1"))).toBe(true);
  });

  it("keeps the shipped paths, reading the lockfile only when it changed", () => {
    const reads = [];
    const readLock = (ref) => (reads.push(ref), ref === "release" ? lock("0.1.3") : lock("0.1.4"));
    expect(coreChanges(["packs/python/package.json", "docs/x.md"], readLock)).toEqual([]);
    expect(reads).toEqual([]);
    expect(coreChanges(["package-lock.json", "src/a.ts", "packs/python/package.json"], readLock)).toEqual(["src/a.ts"]);
    expect(reads).toEqual(["release", "head"]);
  });
});

describe("publishRetryRefusal", () => {
  const retry = { version: "0.1.2", ref: "refs/heads/main", packageVersion: "0.1.2", tagged: true, shipped: [] };

  it("retries the version main names, tagged, with nothing shipped changed since", () => {
    expect(publishRetryRefusal(retry)).toBeNull();
    expect(publishRetryRefusal({ ...retry, version: "0.2.0-next.1", packageVersion: "0.2.0-next.1" })).toBeNull();
  });

  it("refuses another branch, a malformed or canary version, and a version main has moved past", () => {
    expect(publishRetryRefusal({ ...retry, ref: "refs/heads/fix" })).toBe("a retry runs from main, not refs/heads/fix");
    expect(publishRetryRefusal({ ...retry, version: "v0.1.2" })).toBe("v0.1.2 is not X.Y.Z, X.Y.Z-beta.N or X.Y.Z-next.N");
    expect(publishRetryRefusal({ ...retry, version: "0.1.2-rc.1" })).toBe("0.1.2-rc.1 is not X.Y.Z, X.Y.Z-beta.N or X.Y.Z-next.N");
    expect(publishRetryRefusal({ ...retry, version: "0.2.0-canary.1", packageVersion: "0.2.0-canary.1" })).toBe("0.2.0-canary.1 is not X.Y.Z, X.Y.Z-beta.N or X.Y.Z-next.N");
    expect(publishRetryRefusal({ ...retry, packageVersion: "0.1.3" })).toBe("main's package.json says 0.1.3, so 0.1.2 can't be retried from it");
  });

  it("refuses a run that also asks for a put-back, so the retry is never dropped in silence", () => {
    expect(publishRetryRefusal({ ...retry, latest: "0.1.1" })).toBe("publish retries 0.1.2 and latest puts core back to 0.1.1: run them separately");
  });

  it("refuses a version with no tag, which never went through the Release pull request", () => {
    expect(publishRetryRefusal({ ...retry, tagged: false })).toContain("v0.1.2 has no tag");
  });

  it("refuses when what ships changed since the tag, naming the paths and the next version", () => {
    const refusal = publishRetryRefusal({ ...retry, shipped: ["src/cli/cli.ts", "package-lock.json"] });
    expect(refusal).toContain("src/cli/cli.ts, package-lock.json");
    expect(refusal).toContain("the next version");
  });

  // A retry builds the engines again, to other bytes than an engine package npm already has at the version, and core
  // would pin those. The check asks npm itself, so what is pinned here is that it asks, and last (rebuildRefusal and
  // publishedEnginePackages are tested in release-engine-release.test.mjs).
  it("is followed, in core-retry-check.mjs, by the refusal of a version npm already has an engine package of", () => {
    const check = readFileSync(join(ROOT, "scripts", "release", "core-retry-check.mjs"), "utf8");
    expect(check).toMatch(/publishRetryRefusal\(\{[^}]*\}\) \?\?\s+rebuildRefusal\(version, await publishedEnginePackages\(version\)\);/u);
  });
});

describe("retrySummary", () => {
  it("counts the paths that build or are packed into the tarball, and no others", () => {
    for (const path of [".github/workflows/package.yml", ".github/actions/lfs/action.yml", "scripts/release/shrinkwrap-pack.mjs", ".gitattributes", "CHANGELOG.md"]) expect(changesPackage(path)).toBe(true);
    // What packs the engine packages and pins them in core: neither ships, and both decide what an install gets.
    for (const path of ["scripts/release/engine/packages.mjs", "scripts/release/shrinkwrap.mjs"]) expect(changesPackage(path), path).toBe(true);
    for (const path of [".github/workflows/release.yml", "docs/release.md", "scripts/host/azure/matrix.mjs", "scripts/release/core-paths.mjs"]) expect(changesPackage(path)).toBe(false);
  });

  it("lists what can change the tarball first, under its own heading, then every other path", () => {
    const summary = retrySummary("0.1.2", ["docs/release.md", ".github/workflows/package.yml", "scripts/host/azure/matrix.mjs"]);
    expect(summary).toContain("3 path(s) changed since the tag");
    expect(summary).toContain("**Can change the tarball, so check these before approving (1):**\n\n- `.github/workflows/package.yml`");
    expect(summary).toContain("**Other changes (2):**\n\n- `docs/release.md`\n- `scripts/host/azure/matrix.mjs`");
    expect(summary.indexOf("package.yml")).toBeLessThan(summary.indexOf("docs/release.md"));
  });

  it("says so when nothing that builds the tarball changed, and when nothing changed at all", () => {
    expect(retrySummary("0.1.2", ["docs/release.md"])).toContain("Nothing that builds or is packed into the tarball changed.");
    const none = retrySummary("0.1.2", []);
    expect(none).toContain("0 path(s) changed since the tag");
    expect(none).not.toContain("Other changes");
  });
});

describe("matrixChanges", () => {
  const lock = (packs, root = "1.0.0") => JSON.stringify({ version: "0.1.0", packages: { "": { version: "0.1.0" }, "node_modules/semver": { version: root }, "packs/python": { version: packs } } });
  const readLock = (ref) => (ref === "release" ? lock("0.1.3") : lock("0.1.4"));

  it("skips a push that changes only packs, docs, tests or other CI, or the lockfile's pack entries", () => {
    expect(matrixChanges(["packs/react/pack.json", "docs/environment-matrix.md", "test/a.test.ts", ".github/workflows/ci.yml", "package-lock.json"], readLock))
      .toEqual({ core: [], matrix: [] });
  });

  it("runs for what core ships and for the matrix's own files, a directory by its prefix and a file only by its exact path", () => {
    expect(matrixChanges(["src/cli/cli.ts", "scripts/host/azure/guest.sh", "scripts/host/windows-host.ps1", ".github/workflows/env-matrix.yml"], readLock))
      .toEqual({ core: ["src/cli/cli.ts"], matrix: ["scripts/host/azure/guest.sh", "scripts/host/windows-host.ps1", ".github/workflows/env-matrix.yml"] });
    expect(matrixChanges(["scripts/host/windows-host.ps1.bak", "scripts/host/azure-notes.md", ".github/workflows/env-matrix.yml.orig"], readLock).matrix).toEqual([]);
  });

  it("runs for what packs the engine packages and pins them in core, which core does not ship", () => {
    const packing = ["scripts/release/engine/packages.mjs", "scripts/release/shrinkwrap-pack.mjs", "scripts/release/shrinkwrap.mjs"];
    expect(matrixChanges(packing, readLock)).toEqual({ core: [], matrix: packing });
  });
});

describe("nextCoreVersion", () => {
  it("takes a prerelease to its release and a release to its next patch", () => {
    expect(nextCoreVersion("0.1.0-next.4", "# Changelog\n\n## 0.1.0 (unreleased)\n\n- a\n")).toBe("0.1.0");
    expect(nextCoreVersion("0.1.0", "# Changelog\n\n## Unreleased\n\n- a\n\n## 0.1.0 (2026-10-22)\n")).toBe("0.1.1");
    expect(nextCoreVersion("0.1.1", "# Changelog\n\n## 0.1.1 (2026-10-23)\n")).toBe("0.1.2");
  });

  it("takes the later version an unreleased heading names, and refuses one that is not later or not a version", () => {
    expect(nextCoreVersion("0.1.4", "## 0.2.0 (unreleased)\n")).toBe("0.2.0");
    expect(() => nextCoreVersion("0.1.4", "## 0.1.4 (unreleased)\n")).toThrow("not later than core's 0.1.4");
    expect(() => nextCoreVersion("0.1.4", "## soon (unreleased)\n")).toThrow("soon, which is not a version");
    expect(() => nextCoreVersion("0.1.4", "## v0.2.0 (unreleased)\n")).toThrow("v0.2.0, which is not a version");
  });

  it("reads a Keep a Changelog `[Unreleased]` heading as unreleased", () => {
    expect(nextCoreVersion("0.1.0", "# Changelog\n\n## [Unreleased]\n\n- a\n")).toBe("0.1.1");
    expect(releaseChangelog("## [Unreleased]\n\n- a\n", "0.1.1", "2026-10-23", [])).toEqual({ text: "## 0.1.1 (2026-10-23)\n\n- a\n", notes: true });
  });
});

describe("releaseChangelog and changelogSection", () => {
  it("dates the unreleased section as the release, whatever its heading", () => {
    const named = releaseChangelog("# Changelog\n\n## 0.1.0 (unreleased)\n\n- a\n", "0.1.0", "2026-10-22", []);
    expect(named).toEqual({ text: "# Changelog\n\n## 0.1.0 (2026-10-22)\n\n- a\n", notes: true });
    const plain = releaseChangelog("# Changelog\n\n## Unreleased\n\n- b\n\n## 0.1.0 (2026-10-22)\n\n- a\n", "0.1.1", "2026-10-23", []);
    expect(plain.text).toBe("# Changelog\n\n## 0.1.1 (2026-10-23)\n\n- b\n\n## 0.1.0 (2026-10-22)\n\n- a\n");
  });

  it("puts the pending entries under the unreleased lead, in their order, above the last release", () => {
    const text = "# Changelog\n\n## Unreleased\n\nA lead.\n\n## 0.1.0 (2026-10-22)\n\n- a\n";
    const released = releaseChangelog(text, "0.1.1", "2026-10-23", [{ type: "Added", entry: "- b" }, { type: "Added", entry: "- c\n\n  More on c." }]);
    expect(released).toEqual({ text: "# Changelog\n\n## 0.1.1 (2026-10-23)\n\nA lead.\n\n### Added\n\n- b\n- c\n\n  More on c.\n\n## 0.1.0 (2026-10-22)\n\n- a\n", notes: true });
    expect(changelogEntries(changelogSection(released.text, "0.1.1"))).toEqual(["- b", "- c\n\n  More on c."]);
  });

  it("dates pending entries with no unreleased heading as a section with no lead, which CI then asks for", () => {
    const released = releaseChangelog("# Changelog\n\n## 0.1.0 (2026-10-22)\n\n- a\n", "0.1.1", "2026-10-23", [{ type: "Fixed", entry: "- b" }]);
    expect(released).toEqual({ text: "# Changelog\n\n## 0.1.1 (2026-10-23)\n\n### Fixed\n\n- b\n\n## 0.1.0 (2026-10-22)\n\n- a\n", notes: true });
    expect(changelogLeadRefusal(firstChangelogSection(released.text))).toContain("opens with an entry");
  });

  it("adds a section saying there are no notes when nobody wrote a lead or an entry", () => {
    const released = releaseChangelog("# Changelog\n\n## 0.1.0 (2026-10-22)\n\n- a\n", "0.1.1", "2026-10-23", []);
    expect(released).toEqual({ text: "# Changelog\n\n## 0.1.1 (2026-10-23)\n\nNo changelog entries were written for this release.\n\n## 0.1.0 (2026-10-22)\n\n- a\n", notes: false });
    expect(changelogSection(released.text, "0.1.1")).toBe("No changelog entries were written for this release.");
    expect(releaseChangelog("# Changelog\n\n## Unreleased\n\n## 0.1.0 (2026-10-22)\n\n- a\n", "0.1.1", "2026-10-23", [])).toEqual(released);
  });

  it("lists the entries under Keep a Changelog's headings in its order, leaving out the types with none", () => {
    const entries = ["Security", "Fixed", "Removed", "Added", "Changed", "Added"].map((type, index) => ({ type, entry: `- ${index}` }));
    const released = releaseChangelog("# Changelog\n\n## Unreleased\n\nA lead.\n", "0.1.1", "2026-10-23", entries);
    expect(released.text).toBe(
      "# Changelog\n\n## 0.1.1 (2026-10-23)\n\nA lead.\n\n### Added\n\n- 3\n- 5\n\n### Changed\n\n- 4\n\n### Removed\n\n- 2\n\n### Fixed\n\n- 1\n\n### Security\n\n- 0\n",
    );
    const section = firstChangelogSection(released.text);
    expect(changelogLead(section.body)).toBe("A lead.");
    expect(changelogLeadRefusal(section)).toBeNull();
    expect(changelogEntries(section.body)).toEqual(["- 3", "- 5", "- 4", "- 2", "- 1", "- 0"]);
    expect(CHANGE_TYPES).toEqual(["Added", "Changed", "Deprecated", "Removed", "Fixed", "Security"]);
  });

  it("refuses an entry with no type rather than leaving it out of the notes", () => {
    expect(() => releaseChangelog("# Changelog\n", "0.1.1", "2026-10-23", [{ type: null, entry: "- a" }])).toThrow("has no change type: - a");
  });

  it("reads the pending entries in file-name order, each as the bullet it becomes with its type, and nothing else in the directory", () => {
    const root = mkdtempSync(join(tmpdir(), "rerail-changelog-"));
    try {
      expect(readChangelogEntries(root)).toEqual([]);
      mkdirSync(join(root, ".changelog"));
      writeFileSync(join(root, ".changelog", "changed-dashboard-b.md"), "The dashboard says less.\n\nIt says it by rule.\n");
      writeFileSync(join(root, ".changelog", "added-cli-a.md"), "`rerail version` prints the version.\n");
      writeFileSync(join(root, ".changelog", "cli-c.md"), "No type.\n");
      writeFileSync(join(root, ".changelog", "README.md"), "# Changelog entries\n");
      writeFileSync(join(root, ".changelog", "notes.txt"), "not an entry\n");
      expect(readChangelogEntries(root).map(({ path, type, entry }) => [path, type, entry])).toEqual([
        [".changelog/added-cli-a.md", "Added", "- `rerail version` prints the version."],
        [".changelog/changed-dashboard-b.md", "Changed", "- The dashboard says less.\n\n  It says it by rule."],
        [".changelog/cli-c.md", null, "- No type."],
      ]);
    } finally {
      removeFolderSync(root);
    }
  });

  it("reads one version's section, dated as core's or bare as a pack's, and nothing for a version it lacks", () => {
    const text = "# Changelog\n\n## 0.1.4\n\n### Patch Changes\n\n- b\n\n## 0.1.3 (2026-10-01)\n\n- a\n";
    expect(changelogSection(text, "0.1.4")).toBe("### Patch Changes\n\n- b");
    expect(changelogSection(text, "0.1.3")).toBe("- a");
    expect(changelogSection(text, "0.1.2")).toBe("");
  });
});

describe("release notes: the lead, the entries, and what a note may say", () => {
  const released = ["# Changelog", "", "## 0.1.1 (2026-11-02)", "", "Rerail now reads Vue components.", "The daemon needs no login.", "", "### Rules", "", "- Vue is a code-rule language.", "  Its scripts are ECMAScript.", "- A `using` declaration binds.", "", "## 0.1.0 (2026-10-27)", "", "First release.", ""].join("\n");
  const unreleased = "# Changelog\n\n## Unreleased\n\n- A new entry.\n- An old entry.\n\n## 0.1.0 (2026-10-27)\n\n- An old entry.\n";

  it("reads the first section, whether released or not", () => {
    expect(firstChangelogSection(released)).toEqual({ heading: "0.1.1 (2026-11-02)", released: true, body: "Rerail now reads Vue components.\nThe daemon needs no login.\n\n### Rules\n\n- Vue is a code-rule language.\n  Its scripts are ECMAScript.\n- A `using` declaration binds." });
    expect(firstChangelogSection(unreleased)).toMatchObject({ heading: "Unreleased", released: false });
    expect(firstChangelogSection("# Changelog\n\n## 0.2.0 (unreleased)\n\n- a\n")).toMatchObject({ released: false });
    expect(firstChangelogSection("# Changelog\n")).toBeNull();
  });

  it("reads the lead as the prose before the first entry or heading, and none when the section opens with one", () => {
    expect(changelogLead(firstChangelogSection(released).body)).toBe("Rerail now reads Vue components.\nThe daemon needs no login.");
    expect(changelogLead("- An entry.")).toBe("");
    expect(changelogLead("### Rules\n\n- An entry.")).toBe("");
    expect(changelogLead("Only a lead.")).toBe("Only a lead.");
  });

  it("reads each entry with the lines indented under it, under any heading", () => {
    expect(changelogEntries(firstChangelogSection(released).body)).toEqual(["- Vue is a code-rule language.\n  Its scripts are ECMAScript.", "- A `using` declaration binds."]);
    expect(changelogEntries("No entries.")).toEqual([]);
  });

  it("keeps the blank lines between an entry's paragraphs, as changesets writes them, so the entry is found again as written", () => {
    const section = "A lead.\n\n- A first paragraph.\n\n  A second paragraph.\n\n\n  A third.\n\n- Another entry.\n\nTrailing prose.\n";
    const entries = changelogEntries(section);
    expect(entries).toEqual(["- A first paragraph.\n\n  A second paragraph.\n\n\n  A third.", "- Another entry."]);
    const before = `# Changelog\n\n## Unreleased\n\n${section}`;
    expect(newChangelogEntries(before, before)).toEqual([]);
  });

  it("asks a released section that opens with an entry for a lead, and nothing else", () => {
    expect(changelogLeadRefusal(firstChangelogSection("# C\n\n## 0.1.1 (2026-11-02)\n\n- An entry.\n"))).toContain("0.1.1 (2026-11-02) section opens with an entry");
    expect(changelogLeadRefusal(firstChangelogSection("# C\n\n## 0.1.1 (2026-11-02)\n\n### Rules\n\n- An entry.\n"))).toContain("opens with an entry");
    expect(changelogLeadRefusal(firstChangelogSection("# C\n\n## Unreleased\n\n- An entry.\n"))).toBeNull();
    expect(changelogLeadRefusal(firstChangelogSection("# C\n\n## 0.2.0 (unreleased)\n\n- An entry.\n"))).toBeNull();
    expect(changelogLeadRefusal(firstChangelogSection(released))).toBeNull();
    expect(changelogLeadRefusal(firstChangelogSection(`# C\n\n## 0.1.1 (2026-11-02)\n\n${NO_CHANGELOG_ENTRIES}\n`))).toBeNull();
  });

  it("tells the entries a pull request adds from the ones its base already had", () => {
    expect(newChangelogEntries("# Changelog\n\n## Unreleased\n\n- An old entry.\n", unreleased)).toEqual(["- A new entry."]);
    expect(newChangelogEntries(null, unreleased)).toEqual(["- A new entry.", "- An old entry."]);
    expect(newChangelogEntries("", "# Changelog\n")).toEqual([]);
  });

  it("refuses an entry written into CHANGELOG.md by hand, under a dated heading too, but not the Release pull request's", () => {
    const dated = "# Changelog\n\n## 0.1.1 (2026-11-02)\n\nA lead.\n\n- A released entry.\n";
    const addedToDated = dated.replace("- A released entry.", "- A released entry.\n- A hand-written entry.");
    expect(handWrittenChangelogEntries(dated, addedToDated)).toEqual(["- A hand-written entry."]);
    expect(handWrittenChangelogEntries("# Changelog\n\n## Unreleased\n\n- An old entry.\n", unreleased)).toEqual(["- A new entry."]);
    const moved = [{ type: "Fixed", entry: "- A moved entry." }];
    const releasePr = releaseChangelog("# Changelog\n\n## Unreleased\n\nA lead.\n", "0.1.1", "2026-11-02", moved).text;
    expect(handWrittenChangelogEntries("# Changelog\n\n## Unreleased\n\nA lead.\n", releasePr)).toEqual([]);
    const nextRelease = releaseChangelog(dated, "0.1.2", "2026-11-09", moved).text;
    expect(handWrittenChangelogEntries(dated, nextRelease)).toEqual([]);
  });

  it("reads the whole entries of an unreleased first section only, as moved out of it", () => {
    expect(unreleasedChangelogEntries("# Changelog\n\n## Unreleased\n\n- A pending entry.\n\n## 0.1.0 (2026-10-27)\n\n- A released entry.\n")).toEqual(["- A pending entry."]);
    expect(unreleasedChangelogEntries(released)).toEqual([]);
    expect(unreleasedChangelogEntries(null)).toEqual([]);
  });

  it("refuses an entry file that is empty or opens with a list marker, which the Release pull request would nest", () => {
    expect(changelogEntryFileRefusal("The dashboard says less.\n")).toBeNull();
    expect(changelogEntryFileRefusal("Rules read `-1` and `*` as written.\n")).toBeNull();
    expect(changelogEntryFileRefusal(" \n")).toBe("is empty: write what changed for the person upgrading");
    expect(changelogEntryFileRefusal("- The dashboard says less.\n")).toContain("starts with `- `");
    expect(changelogEntryFileRefusal("\n* The dashboard says less.\n")).toContain("starts with `* `");
  });

  it("takes an entry's change type from the start of its file name, and refuses a name that gives none", () => {
    expect(changelogEntryType(".changelog/fixed-dashboard-toasts.md")).toBe("Fixed");
    expect(changelogEntryType("security-daemon-access.md")).toBe("Security");
    expect(changelogEntryTypeRefusal(".changelog/deprecated-old-flag.md")).toBeNull();
    for (const path of [".changelog/dashboard-toasts.md", ".changelog/playground-removed.md", ".changelog/Fixed-a.md", ".changelog/added.md", ".changelog/added-.md"]) {
      expect(changelogEntryType(path)).toBeNull();
      expect(changelogEntryTypeRefusal(path)).toContain("start its file name with added-, changed-, deprecated-, removed-, fixed- or security-");
    }
  });

  // One checkout for every case, built once: each case only rewrites .changelog/ and moves `base`. A checkout of its own
  // for each check (copying the scripts, git init) took a case past vitest's 5 s default on a slow runner (#1471); the
  // timeout is the Windows one, which the checks' process starts need on any slow runner.
  describe("core-changelog-check.mjs", { timeout: 30_000 }, () => {
    const LONG = `${"word ".repeat(RELEASE_NOTE_WORDS + 1).trim()}\n`;
    let root = "";

    /** Git in the checkout, quiet. */
    const git = (...args) => execFileSync("git", ["-c", "user.name=test", "-c", "user.email=test@example.com", ...args], { cwd: root, stdio: "ignore" });

    /** .changelog/ holding `files` and its README, and nothing else. */
    const write = (files) => {
      removeFolderSync(join(root, ".changelog"));
      mkdirSync(join(root, ".changelog"));
      writeFileSync(join(root, ".changelog", "README.md"), "# Changelog entries\n");
      for (const [file, text] of Object.entries(files)) writeFileSync(join(root, ".changelog", file), text);
    };

    beforeAll(() => {
      root = mkdtempSync(join(tmpdir(), "rerail-changelog-check-"));
      // A copy of the scripts, since the check reads the checkout that holds it.
      cpSync(join(ROOT, "scripts", "release"), join(root, "scripts", "release"), { recursive: true });
      cpSync(join(ROOT, "scripts", "check", "check-internal-refs.mjs"), join(root, "scripts", "check", "check-internal-refs.mjs"));
      // core.mjs installs a released core beside its engine package, whose table reaches the build's npm command.
      cpSync(join(ROOT, "scripts", "build", "ensure-sqlite.mjs"), join(root, "scripts", "build", "ensure-sqlite.mjs"));
      linkFolder(join(ROOT, "node_modules"), join(root, "node_modules"));
      writeFileSync(join(root, "CHANGELOG.md"), "# Changelog\n\n## 0.1.0 (2026-10-27)\n\nA lead.\n");
      git("init", "-q");
    }, 30_000);
    afterAll(() => {
      if (root !== "") removeFolderSync(root);
    });

    /** The check's result on the checkout whose `base` holds `base` in .changelog/ and that holds `after` there. */
    function check(base, after) {
      write(base);
      git("add", "-A", "CHANGELOG.md", ".changelog");
      git("commit", "-q", "--allow-empty", "-m", "base");
      git("branch", "-f", "base");
      write(after);
      return spawnSync(process.execPath, [join("scripts", "release", "core-changelog-check.mjs"), "base"], { cwd: root, encoding: "utf8" });
    }

    it("does not read an entry as new for being renamed to give it a type, or to change its type", () => {
      expect(check({ "old.md": LONG }, { "fixed-old.md": LONG }).status).toBe(0);
      expect(check({ "fixed-old.md": LONG }, { "changed-old.md": LONG }).status).toBe(0);
    });

    it("still checks an entry that was renamed and changed", () => {
      const result = check({ "old.md": LONG }, { "fixed-old.md": `more ${LONG}` });
      expect(result.status).toBe(1);
      expect(result.stdout).toContain(`.changelog/fixed-old.md "- more word`);
      expect(result.stdout).toContain(`runs to ${RELEASE_NOTE_WORDS + 2} words`);
    });

    it("refuses an entry with no type, one the base holds already too", () => {
      for (const [base, after] of [[{}, { "new.md": "A new entry.\n" }], [{ "old.md": LONG }, { "old.md": LONG }]]) {
        const result = check(base, after);
        expect(result.status).toBe(1);
        expect(result.stdout).toContain("names no change type");
      }
    });

    it("passes a new entry with a type", () => {
      expect(check({}, { "added-new.md": "A new entry.\n" }).status).toBe(0);
    });

    it("refuses a section that holds one change type's heading twice, as a stored edit reapplied on a rebuilt Release commit leaves it", () => {
      const changelog = join(root, "CHANGELOG.md");
      const before = readFileSync(changelog, "utf8");
      try {
        writeFileSync(changelog, "# Changelog\n\n## 0.1.1 (2026-10-28)\n\nA lead.\n\n### Changed\n\n- One.\n\n### Changed\n\n- Two.\n\n## 0.1.0 (2026-10-27)\n\nA lead.\n");
        const result = check({}, {});
        expect(result.status).toBe(1);
        expect(result.stdout).toContain("the 0.1.1 (2026-10-28) section has `### Changed` 2 times (lines 7, 11)");
      } finally {
        writeFileSync(changelog, before);
      }
    });
  });

  // The ticket id is spelled in pieces: check-internal-refs.mjs refuses it written out in any tracked file.
  const ticket = ["NER", "2217"].join("-");

  it("refuses a note that runs long or names a ticket, a pull request or a commit, and takes one written for the person upgrading", () => {
    expect(releaseNoteRefusal("- Rerail reads Vue components: a rule names tree-sitter-vue's kinds.")).toBeNull();
    expect(releaseNoteRefusal(`- ${"word ".repeat(RELEASE_NOTE_WORDS)}`)).toBeNull();
    expect(releaseNoteRefusal(`- ${"word ".repeat(RELEASE_NOTE_WORDS + 1)}`)).toBe(`runs to ${RELEASE_NOTE_WORDS + 1} words; a release note says what changed in a sentence or two (at most ${RELEASE_NOTE_WORDS} words)`);
    expect(releaseNoteRefusal(`- ${ticket}: licences are checked at the commit.`)).toBe(`names the ticket ${ticket}, which says nothing to the person upgrading`);
    expect(releaseNoteRefusal(`- Licences (${ticket.toLowerCase()}) are checked.`)).toContain("names the ticket");
    expect(releaseNoteRefusal("- The renamer (#360) keeps literals.")).toBe("names pull request #360, which says nothing to the person upgrading");
    expect(releaseNoteRefusal("- e06db22: Messages.")).toBe("names the commit e06db22, which says nothing to the person upgrading");
    expect(releaseNoteRefusal("- Rerail 0.1.0 reads `#!/usr/bin/env node` and `#[derive]`, and sha256 digests of 1.2.3.")).toBeNull();
  });

  it("takes a number that is no hash, and a # that is no pull request", () => {
    expect(releaseNoteRefusal("- Files over 10485760 bytes are skipped.")).toBeNull();
    expect(releaseNoteRefusal("- CVE-2024-1234567 is fixed.")).toBeNull();
    expect(releaseNoteRefusal("- Fixes the #1 complaint: slow start.")).toBeNull();
    expect(releaseNoteRefusal("- The brand colour is #4b3fa6; the digest `#1a2b3c` is not a pull request.")).toBeNull();
    expect(releaseNoteRefusal("- See #360, then #361.")).toBe("names pull request #360, which says nothing to the person upgrading");
    expect(releaseNoteRefusal("- Landed in abcdef0.")).toBe("names the commit abcdef0, which says nothing to the person upgrading");
  });

  it("takes a standard's or licence's name, and a CVE id, for what they are, not a ticket", () => {
    expect(releaseNoteRefusal("- Digests use SHA-256; files are read as UTF-8; LGPL-2.1 and BSD-3-Clause packs are refused; CVE-2026-1234 is fixed.")).toBeNull();
  });

  it("caps no words on a lead, only what it names", () => {
    expect(releaseNoteRefusal("word ".repeat(RELEASE_NOTE_WORDS + 10), null)).toBeNull();
    expect(releaseNoteRefusal(`See ${ticket}.`, null)).toContain(ticket);
  });
});

describe("setPackageVersion and setLockVersion", () => {
  it("changes only the root version, as a hand bump's three-line diff did", () => {
    const text = '{\n  "name": "@neralabs/rerail",\n  "version": "0.1.0-next.4",\n  "dependencies": {\n    "x": {\n      "version": "1.0.0"\n    }\n  }\n}\n';
    expect(setPackageVersion(text, "0.1.0")).toBe(text.replace('"0.1.0-next.4"', '"0.1.0"'));
    const lock = { name: "@neralabs/rerail", version: "0.1.0-next.4", packages: { "": { name: "@neralabs/rerail", version: "0.1.0-next.4" }, "packs/python": { version: "0.1.4" } } };
    expect(setLockVersion(lock, "0.1.0")).toEqual({ ...lock, version: "0.1.0", packages: { ...lock.packages, "": { name: "@neralabs/rerail", version: "0.1.0" } } });
  });
});

// release.yml's gate on next (decision 0808): a canary of the commit before a Release pull request's merge carried the
// core the release ships, though the merge wrote the new version into three files core ships.
describe("coreChangesBesideVersion", () => {
  const manifest = (version, extra = "") => `{\n  "name": "@neralabs/rerail",\n  "version": "${version}",\n  "dependencies": {\n    "x": "^1.0.0"${extra}\n  }\n}\n`;
  const lock = (version, x = "1.0.0", pack = "0.1.4") => `${JSON.stringify({ name: "@neralabs/rerail", version, packages: { "": { name: "@neralabs/rerail", version }, "node_modules/x": { version: x }, "packs/python": { version: pack } } }, null, 2)}\n`;
  const engine = (triple) => `pub const CURRENT: &str = "${triple}";\n`;
  const files = (version, { x, extra, triple = version } = {}) => ({ "package.json": manifest(version, extra), "package-lock.json": lock(version, x, version === "0.3.3" ? "0.1.5" : "0.1.4"), [RUST_ENGINE_VERSION_FILE]: engine(triple) });
  const diff = (base, head, changed) => coreChangesBesideVersion(changed, (side, path) => (side === "base" ? base : head)[path], "0.3.3");

  it("counts nothing for the Release pull request's own writes: the version, the packs' lock entries, and what core does not ship", () => {
    const changed = ["package.json", "package-lock.json", RUST_ENGINE_VERSION_FILE, "CHANGELOG.md", ".changeset/a.md", "packs/python/package.json", "docs/installation.md"];
    expect(diff(files("0.3.2"), files("0.3.3"), changed)).toEqual([]);
  });

  it("counts any other change to a file the version is written into, and every other path core ships", () => {
    const base = files("0.3.2");
    expect(diff(base, files("0.3.3", { extra: ',\n    "y": "^2.0.0"' }), ["package.json"])).toEqual(["package.json"]);
    expect(diff(base, files("0.3.3", { x: "1.0.1" }), ["package-lock.json"])).toEqual(["package-lock.json"]);
    // The engine's version is the release's triple; another one is a change.
    expect(diff(base, files("0.3.3", { triple: "0.3.4" }), [RUST_ENGINE_VERSION_FILE])).toEqual([RUST_ENGINE_VERSION_FILE]);
    expect(diff(base, files("0.3.3"), ["src/cli/cli.ts", "docs/rule-syntax/lib/x.rerail", "docs/x.md"])).toEqual(["src/cli/cli.ts", "docs/rule-syntax/lib/x.rerail"]);
  });
});

describe("the installer plugins' pins of core", () => {
  const read = (path) => readFileSync(join(ROOT, path), "utf8");

  it("pin the version core's package.json names, so the directory's installer runs the release it ships with", () => {
    const { version } = JSON.parse(read("package.json"));
    for (const path of PLUGIN_PINS) {
      const pins = [...read(path).matchAll(/@neralabs\/rerail@(\S+?)[\s`]/gu)].map((match) => match[1]);
      if (path.endsWith("plugin.json")) expect(JSON.parse(read(path)).version, path).toBe(version);
      else expect(pins.length, path).toBeGreaterThan(0);
      for (const pin of pins) expect(pin, path).toBe(version);
    }
  });

  it("moves the manifest version and every npx pin, and leaves rule pack names alone", () => {
    const manifest = '{\n  "name": "rerail",\n  "version": "0.1.0",\n  "author": {\n    "version": "x"\n  }\n}\n';
    expect(setPluginVersion(manifest, "0.1.1")).toBe(manifest.replace('"0.1.0"', '"0.1.1"'));
    const skill = "Run `npx @neralabs/rerail@0.1.0 setup`, then:\n\nnpx --yes @neralabs/rerail@0.1.0 setup --relay\n\nnot @neralabs/rerail-pack-sql@0.1.4";
    expect(setPluginVersion(skill, "0.2.0")).toBe(skill.replaceAll("rerail@0.1.0", "rerail@0.2.0"));
  });
});

describe("coreTagRefusal", () => {
  const tags = ["v0.1.0-next.3", "v0.1.0-next.4"];

  it("tags a version later than every release, the first plain release after the prereleases included", () => {
    expect(coreTagRefusal("0.1.0", tags)).toBeNull();
    expect(coreTagRefusal("0.1.1", [...tags, "v0.1.0"])).toBeNull();
  });

  it("refuses a version already tagged, one moved backwards, and one that is not a version", () => {
    expect(coreTagRefusal("v0.2.0", tags)).toBe("package.json's version v0.2.0 is not a version");
    expect(coreTagRefusal("0.1.0-next.4", tags)).toBe("v0.1.0-next.4 already exists");
    expect(coreTagRefusal("0.1.0-next.2", tags)).toBe("0.1.0-next.2 is not later than the released 0.1.0-next.4");
    expect(coreTagRefusal("latest", tags)).toBe("package.json's version latest is not a version");
  });
});

describe("distTagReport", () => {
  const expected = ["@neralabs/rerail@0.1.0", "@neralabs/rerail-pack-python@0.1.5:next", "@neralabs/rerail-pack-react@0.1.5"].map(parseExpectation);

  it("passes a package whose dist-tag is the version just published, and fails one that is not or could not be read", () => {
    const distTags = { "@neralabs/rerail": { latest: "0.1.0", next: "0.1.0" }, "@neralabs/rerail-pack-python": { latest: "0.1.3", held: "0.1.3", next: "0.1.5" }, "@neralabs/rerail-pack-react": null };
    const report = distTagReport(expected, (name) => distTags[name]);
    expect(report.failures).toEqual(["@neralabs/rerail-pack-react: its dist-tags could not be read from npm"]);
    expect(report.table).toContain("| `@neralabs/rerail` | 0.1.0 | `latest` ✅ | `latest`: 0.1.0, `next`: 0.1.0 |");
    const stale = distTagReport([expected[0]], () => ({ latest: "0.1.0-next.4", next: "0.1.0-next.4" }));
    expect(stale.failures).toEqual(["@neralabs/rerail: latest is 0.1.0-next.4, not the 0.1.0 just published"]);
  });

  it("fails a latest or next release whose next is unset or older than latest, and passes a newer next or a beta release", () => {
    const trailing = distTagReport([expected[0]], () => ({ latest: "0.1.0", next: "0.1.0-next.4" }));
    expect(trailing.failures).toEqual(["@neralabs/rerail: next is 0.1.0-next.4, older than latest 0.1.0; a release under latest must move next up to it"]);
    expect(distTagReport([expected[0]], () => ({ latest: "0.1.0" })).failures).toEqual(["@neralabs/rerail: next is not set; a release under latest must move next up to it"]);
    expect(distTagReport([expected[0]], () => ({ latest: "0.1.0", next: "0.1.1-next.1" })).failures).toEqual([]);
    const preview = distTagReport([parseExpectation("@neralabs/rerail@0.0.9-next.1:next")], () => ({ latest: "0.1.0", next: "0.0.9-next.1" }));
    expect(preview.failures).toEqual(["@neralabs/rerail: next is 0.0.9-next.1, older than latest 0.1.0; a next preview must not be older than latest"]);
    const beta = distTagReport([parseExpectation("@neralabs/rerail@0.2.0-beta.1:beta")], () => ({ latest: "0.1.0", next: "0.1.0-next.4", beta: "0.2.0-beta.1" }));
    expect(beta.failures).toEqual([]);
    const canary = distTagReport([parseExpectation("@neralabs/rerail@0.2.0-canary.1:canary")], () => ({ latest: "0.1.0", next: "0.1.0-next.4", canary: "0.2.0-canary.1" }));
    expect(canary.failures).toEqual([]);
    const canaryMismatch = distTagReport([parseExpectation("@neralabs/rerail@0.2.0-canary.2:canary")], () => ({ latest: "0.1.0", canary: "0.2.0-canary.1" }));
    expect(canaryMismatch.failures).toEqual(["@neralabs/rerail: canary is 0.2.0-canary.1, not the 0.2.0-canary.2 just published"]);
  });

  it("reads npm dist-tag ls output", () => {
    expect(parseDistTagList("held: 0.1.3\nlatest: 0.1.3\nnext: 0.1.5\n")).toEqual({ held: "0.1.3", latest: "0.1.3", next: "0.1.5" });
  });

  it("reads a scoped name, its version and its dist-tag, latest by default", () => {
    expect(expected[0]).toEqual({ name: "@neralabs/rerail", version: "0.1.0", tag: "latest" });
    expect(expected[1]).toEqual({ name: "@neralabs/rerail-pack-python", version: "0.1.5", tag: "next" });
    expect(() => parseExpectation("@neralabs/rerail")).toThrow("is not <name>@<version>");
  });
});

describe("compareVersions and nextTrails", () => {
  const versions = ["0.1.0-alpha", "0.1.0-alpha.1", "0.1.0-alpha.beta", "0.1.0-beta", "0.1.0-beta.2", "0.1.0-beta.11", "0.1.0-next.4", "0.1.0-rc.1", "0.1.0", "0.1.1", "0.1.10", "0.2.0-next.1", "0.2.0", "1.0.0", "1.0.0+build.5", "10.0.0"];

  it("orders versions as semver does, prereleases below their release and build metadata ignored", () => {
    for (const a of versions) {
      for (const b of versions) expect(Math.sign(compareVersions(a, b)), `${a} vs ${b}`).toBe(semver.compare(a, b));
    }
    expect(() => compareVersions("0.1", "0.1.0")).toThrow("0.1 is not a semantic version");
  });

  it("moves next when it is unset or older, never when it is the version or newer", () => {
    expect(nextTrails(null, "0.1.4")).toBe(true);
    expect(nextTrails(undefined, "0.1.4")).toBe(true);
    expect(nextTrails("0.1.3", "0.1.4")).toBe(true);
    expect(nextTrails("0.1.0-next.4", "0.1.0")).toBe(true);
    expect(nextTrails("0.1.4", "0.1.4")).toBe(false);
    expect(nextTrails("0.1.5-next.1", "0.1.4")).toBe(false);
  });
});

describe("releaseChannel", () => {
  it("publishes a plain version to next, where it waits to be promoted, and a preview to its own channel", () => {
    expect(releaseChannel("v0.2.0", "0.2.0")).toEqual({ version: "0.2.0", channel: "next" });
    expect(releaseChannel("v0.2.0-next.1", "0.2.0-next.1")).toEqual({ version: "0.2.0-next.1", channel: "next" });
    expect(releaseChannel("v0.2.0-beta.1", "0.2.0-beta.1")).toEqual({ version: "0.2.0-beta.1", channel: "beta" });
  });

  it("refuses a tag that is no release tag, or that disagrees with package.json", () => {
    expect(() => releaseChannel("v0.2", "0.2.0")).toThrow(/is not vX\.Y\.Z/u);
    expect(() => releaseChannel("v0.2.0-rc.1", "0.2.0-rc.1")).toThrow(/is not vX\.Y\.Z/u);
    expect(() => releaseChannel("v0.2.0", "0.1.9")).toThrow(/does not match v0\.2\.0/u);
  });
});

describe("publishRefusal", () => {
  it("refuses a version older than latest, which its channel must not trail", () => {
    expect(publishRefusal("0.1.0-next.5", "next", { latest: "0.1.0" })).toBe("0.1.0-next.5 is older than latest 0.1.0: a release on next must not trail latest");
    expect(publishRefusal("0.0.9-beta.1", "beta", { latest: "0.1.0" })).toBe("0.0.9-beta.1 is older than latest 0.1.0: a release on beta must not trail latest");
    expect(publishRefusal("0.1.0-canary.5", CANARY_TAG, { latest: "0.1.0" })).toBe("0.1.0-canary.5 is older than latest 0.1.0: a release on canary must not trail latest");
  });

  it("refuses a version older than next on next, which would move next back, as a re-run of an older release would", () => {
    expect(publishRefusal("0.2.0", "next", { latest: "0.1.9", next: "0.2.1" })).toBe("0.2.0 is older than next 0.2.1: publishing it under next would move next back");
    expect(publishRefusal("0.2.0", "next", { latest: "0.1.9", next: "0.3.0-next.1" })).toMatch(/older than next 0\.3\.0-next\.1/u);
  });

  it("refuses a version older than canary on canary, while staying independent of next", () => {
    expect(publishRefusal("0.2.0-canary.4", CANARY_TAG, { latest: "0.1.9", canary: "0.2.0-canary.5" }))
      .toBe("0.2.0-canary.4 is older than canary 0.2.0-canary.5: publishing it under canary would move canary back");
    expect(publishRefusal("0.2.0-canary.5", CANARY_TAG, { latest: "0.1.9", next: "0.3.0", canary: "0.2.0-canary.4" })).toBeNull();
    expect(publishRefusal("0.2.0-canary.5", CANARY_TAG, { latest: "0.1.9", canary: "0.2.0-canary.5" })).toBeNull();
    expect(publishRefusal("0.2.0-canary.1", CANARY_TAG, { latest: "0.1.9" })).toBeNull();
  });

  it("allows a newer version, the same version again, a beta whatever next holds, and a package with no dist-tags", () => {
    expect(publishRefusal("0.2.0", "next", { latest: "0.1.9", next: "0.1.9" })).toBeNull();
    expect(publishRefusal("0.2.0", "next", { latest: "0.1.9", next: "0.2.0" })).toBeNull();
    expect(publishRefusal("0.2.0-beta.1", "beta", { latest: "0.1.9", next: "0.3.0" })).toBeNull();
    expect(publishRefusal("0.1.0", "next", {})).toBeNull();
  });
});

describe("raiseNext", () => {
  const run = async (next, version) => {
    const moved = [];
    const line = await raiseNext("@neralabs/rerail", version, { readNext: async () => next, distTag: (name, at, tag) => void moved.push(`${name}@${at} ${tag}`) });
    return { moved, line };
  };

  it("points a trailing next at the version and says what it was", async () => {
    expect(await run("0.1.0-next.4", "0.1.0")).toEqual({ moved: ["@neralabs/rerail@0.1.0 next"], line: "pointed next at @neralabs/rerail@0.1.0 (it was 0.1.0-next.4)" });
    expect(await run(null, "0.1.0")).toEqual({ moved: ["@neralabs/rerail@0.1.0 next"], line: "pointed next at @neralabs/rerail@0.1.0 (it was not set)" });
  });

  it("leaves a next already at the version, as a re-run finds it, or at a newer preview", async () => {
    expect(await run("0.1.0", "0.1.0")).toEqual({ moved: [], line: "@neralabs/rerail@0.1.0: next is 0.1.0, not older; left there" });
    expect((await run("0.1.1-next.1", "0.1.0")).moved).toEqual([]);
  });
});

describe("readDistTagsOrNone", () => {
  afterEach(() => vi.unstubAllGlobals());
  const answering = (status, body = {}) => {
    const requests = [];
    vi.stubGlobal("fetch", async (url) => {
      requests.push(url);
      return new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });
    });
    return requests;
  };

  it("reads a published package's dist-tags from the dist-tags endpoint, its scope's slash escaped", async () => {
    const requests = answering(200, { latest: "0.2.0", next: "0.2.0" });
    expect(await readDistTagsOrNone("@neralabs/rerail-pack-django")).toEqual({ latest: "0.2.0", next: "0.2.0" });
    expect(requests).toEqual(["https://registry.npmjs.org/-/package/@neralabs%2frerail-pack-django/dist-tags"]);
  });

  it("takes a 401, npm's answer for a scoped name it never had, and a 404 alike for no package", async () => {
    answering(401, { error: "unauthorized" });
    expect(await readDistTagsOrNone("@neralabs/rerail-pack-django")).toEqual({});
    answering(404, { error: "Not found" });
    expect(await readDistTagsOrNone("rerail-unscoped")).toEqual({});
  });

  it("throws on any other answer, so an unreadable registry is never taken for an absent package", async () => {
    for (const status of [403, 500, 503]) {
      answering(status);
      await expect(readDistTagsOrNone("@neralabs/rerail-pack-django")).rejects.toThrow(`@neralabs/rerail-pack-django's dist-tags answer an anonymous request with ${status}`);
    }
  });
});

const coreRangeDirectories = [];
afterEach(() => {
  for (const directory of coreRangeDirectories.splice(0)) removeFolderSync(directory);
});

describe("coreFloor", () => {
  const java = LANGUAGE_SINCE.get("java");
  const stored = RULE_KEY_SINCE.get("stored");

  it("is undefined for a pack every core loads", () => {
    expect(coreFloor([], ["python", "typescript", "vue"], [], [], [], [])).toBeUndefined();
    expect(coreFloor([], [], [], [], [], [])).toBeUndefined();
  });

  it("is the release that first reads heldOff for a pack holding a rule off", () => {
    expect(coreFloor(["ruff-b009-get-attr-with-constant"], ["python"], [], [], [], [])).toBe(HELD_OFF_SINCE);
  });

  it("is the release that first reads the language for a pack with a rule in one added since", () => {
    expect(coreFloor([], ["python", "java"], [], [], [], [])).toBe(java);
  });

  it("is the release that first reads the key for a pack whose ast rule uses one added since", () => {
    expect(coreFloor([], ["python"], ["stored"], [], [], [])).toBe(stored);
  });

  it("is the newest of them for a pack with several", () => {
    expect(coreFloor(["held"], ["java"], [], [], [], [])).toBe([HELD_OFF_SINCE, java].sort(semver.compare).at(-1));
    expect(coreFloor(["held"], ["java"], ["stored"], [], [], [])).toBe([HELD_OFF_SINCE, java, stored].sort(semver.compare).at(-1));
  });

  it("is 0.2.1, the release that first reads a rule written in .rerail, for a pack that ships one", () => {
    expect(coreFloor([], ["python"], [], ["django-practice-count-not-len"], [], [])).toBe("0.2.1");
    expect(coreFloor([], ["python"], [], [], [], [])).toBeUndefined();
  });

  it("is the release that first reads dimensions for a pack giving a rule them, and newer than .rerail's", () => {
    expect(coreFloor([], ["python"], [], [], ["django-practice-enqueue-on-commit"], [])).toBe(DIMENSIONS_SINCE);
    expect(coreFloor([], ["python"], [], ["django-practice-enqueue-on-commit"], ["django-practice-enqueue-on-commit"], [])).toBe(DIMENSIONS_SINCE);
  });

  it("is the release that first reads a pack's languages or a rule's tags for a pack.json naming one", () => {
    expect(packFieldsUsed({ languages: ["python"], rules: [{ id: "a" }] })).toEqual(["languages"]);
    expect(packFieldsUsed({ rules: [{ id: "a" }, { id: "b", tags: ["logging"] }] })).toEqual(["tags"]);
    expect(packFieldsUsed({ rules: [{ id: "a", dimensions: {} }] })).toEqual([]);
    expect(coreFloor([], ["python"], [], ["django-practice-count-not-len"], ["django-practice-count-not-len"], ["languages"])).toBe(PACK_FIELD_SINCE.get("languages"));
    expect(semver.gt(PACK_FIELD_SINCE.get("tags"), DIMENSIONS_SINCE)).toBe(true);
  });

  it("is the core a pack's package.json states its .rerail rules need, where that is the newest", () => {
    expect(coreFloor([], ["typescript"], [], ["eslint-curly"], [], [], [], "0.2.3")).toBe("0.2.3");
    expect(coreFloor(["held"], ["java"], [], [], [], [], [], "0.1.0")).toBe([HELD_OFF_SINCE, java].sort(semver.compare).at(-1));
  });
});

describe("statedCore", () => {
  it("is package.json's rerail.core, or undefined without one", () => {
    expect(statedCore({ rerail: { core: "0.2.3" } })).toBe("0.2.3");
    expect(statedCore({ peerDependencies: { "@neralabs/rerail": ">=0.2.1-0" } })).toBeUndefined();
    expect(statedCore(undefined)).toBeUndefined();
    // A value check 5 refuses states nothing, so no range is raised to it.
    expect(statedCore({ rerail: { core: "0.2" } })).toBeUndefined();
  });
});

describe("admitsRefusingCore", () => {
  it.each([
    ["a core before the floor leaves the range alone", ">=0.1.0-0", "0.1.5", "0.1.4", false],
    ["the release at the floor finds a range admitting older cores", ">=0.1.0-0", "0.1.5", "0.1.5", true],
    ["a prerelease of it does too", ">=0.1.0-0", "0.1.5", "0.1.5-next.0", true],
    ["a later release does too", ">=0.1.0-0", "0.1.5", "1.0.0", true],
    ["a range starting at the floor's prereleases is fine", ">=0.1.5-0", "0.1.5", "0.1.5", false],
    ["a range starting at the floor is fine", ">=0.1.5", "0.1.5", "0.1.5", false],
    ["a pack with no floor is fine", ">=0.1.0-0", undefined, "1.0.0", false],
  ])("%s", (_, range, floor, core, admits) => {
    expect(admitsRefusingCore(range, floor, core)).toBe(admits);
  });

  it("is settled by the range the release writes", () => {
    expect(raisedCoreRange("0.1.5")).toBe(">=0.1.5-0");
    expect(admitsRefusingCore(raisedCoreRange("0.1.5"), "0.1.5", "0.1.5")).toBe(false);
  });
});

describe("coreBeforeFloor", () => {
  it("is true for a core older than the release that first loads the pack, and false from its prereleases on", () => {
    expect(coreBeforeFloor("0.1.4", "0.1.5")).toBe(true);
    expect(coreBeforeFloor("0.1.5-next.0", "0.1.5")).toBe(false);
    expect(coreBeforeFloor("0.1.5", "0.1.5")).toBe(false);
    expect(coreBeforeFloor("0.1.4", undefined)).toBe(false);
  });
});

describe("isOpenRange", () => {
  it.each([
    [">=0.1.0-0", true],
    [">=0.1.5", true],
    [">= 1.2.3", true],
    [">=0.1.0-0 <0.2.0", false],
    [">=0.1.0-0||>=2.0.0", false],
    [">=0.1.0-0 || >=2.0.0", false],
    ["^0.1.0", false],
    ["0.1.x", false],
    ["*", false],
    [">0.1.0", false],
  ])("%s: %s", (range, open) => {
    expect(isOpenRange(range)).toBe(open);
  });
});

describe("canaryCoreRange", () => {
  // npm reads a range without prereleases past a comparator's own release; Rerail reads it with them (satisfiesCoreRange).
  const npmAdmits = (core, range) => semver.satisfies(core, range);

  it.each([
    ["a canary core on a later release than the floor: its release is added", ">=0.3.0-0", "0.3.1-canary.2", ">=0.3.0-0 || >=0.3.1-0"],
    ["one on a later major", ">=0.3.0-0", "1.0.0-canary.4", ">=0.3.0-0 || >=1.0.0-0"],
    ["a canary core on the floor's own release, which npm admits: left", ">=0.3.1-0", "0.3.1-canary.2", ">=0.3.1-0"],
    ["a plain core, which npm admits: left", ">=0.3.0-0", "0.3.1", ">=0.3.0-0"],
    ["a core Rerail refuses too: left, for the canary run's check to report", ">=0.4.0-0", "0.3.1-canary.2", ">=0.4.0-0"],
    ["a canary core before a plain floor, which Rerail refuses too: left", ">=0.3.1", "0.3.1-canary.2", ">=0.3.1"],
  ])("%s", (_, range, core, stamped) => {
    expect(canaryCoreRange(range, core)).toBe(stamped);
    // npm admits the core under the range shipped exactly when Rerail admits it under the pack's own.
    expect(npmAdmits(core, stamped)).toBe(satisfiesCoreRange(core, range));
  });

  it("leaves Rerail's reading of the range as it was: no core below the pack's floor is admitted, and every check reads it alike", () => {
    const range = ">=0.3.0-0";
    const stamped = canaryCoreRange(range, "0.3.1-canary.2");
    for (const core of ["0.2.9", "0.2.99-canary.9", "0.3.0-0", "0.3.0", "0.3.1-canary.0", "0.3.1-canary.2", "0.3.1", "1.0.0-canary.1"]) {
      expect(satisfiesCoreRange(core, stamped), core).toBe(satisfiesCoreRange(core, range));
      expect(isOlderThanCoreRange(core, stamped), core).toBe(isOlderThanCoreRange(core, range));
    }
    expect(satisfiesCoreRange("0.2.9", stamped)).toBe(false);
    expect(satisfiesCoreRange("0.2.99-canary.9", stamped)).toBe(false);
    expect(admitsPreBreakingCore(stamped)).toBe(admitsPreBreakingCore(range));
    // Check 5 of the pack validation, at and past each floor it knows.
    for (const floor of ["0.2.5", "0.3.0", "0.3.1"]) {
      for (const core of ["0.3.0", "0.3.1-canary.2", "0.3.1"]) expect(admitsRefusingCore(stamped, floor, core), `${floor} ${core}`).toBe(admitsRefusingCore(range, floor, core));
    }
  });

  it("refuses to widen a range with an upper bound, which the added alternative would lift", () => {
    expect(() => canaryCoreRange(">=0.3.0-0 <0.4.0-0", "0.3.1-canary.2")).toThrow("is not one open lower bound");
  });
});

describe("heldOffRules", () => {
  it("names the rules pack.json holds off, and none for a pack.json without rules", () => {
    expect(heldOffRules({ rules: [{ id: "a" }, { id: "b", on: false, heldOff: "why" }] })).toEqual(["b"]);
    expect(heldOffRules({})).toEqual([]);
    expect(heldOffRules(undefined)).toEqual([]);
  });
});

describe("rerailRules", () => {
  it("names the rules pack.json ships written in .rerail, and none for a pack.json without rules", () => {
    expect(rerailRules({ rules: [{ id: "a", document: "rules/a.json" }, { id: "b", document: "rules/b.rerail" }] })).toEqual(["b"]);
    expect(rerailRules({})).toEqual([]);
    expect(rerailRules(undefined)).toEqual([]);
  });
});

describe("shippedLanguages", () => {
  function pack(documents) {
    const directory = mkdtempSync(join(tmpdir(), "core-range-"));
    coreRangeDirectories.push(directory);
    for (const [path, text] of Object.entries(documents)) {
      mkdirSync(join(directory, path, ".."), { recursive: true });
      writeFileSync(join(directory, path), text);
    }
    return directory;
  }

  it("names every language its rule documents name, wherever it sits in them, once each and sorted", () => {
    const directory = pack({
      "rules/a.json": JSON.stringify({ clauses: [{ forbid: { ast: { language: "python" } } }, { define: { language: "java" } }] }),
      "rules/nested/b.json": JSON.stringify({ clauses: [{ forbid: { ast: { language: "java" } } }] }),
      "rules/notes.md": "language: rust",
      "candidates/rules/c.json": JSON.stringify({ clauses: [{ forbid: { ast: { language: "vue" } } }] }),
    });
    expect(shippedLanguages(directory)).toEqual(["java", "python"]);
  });

  it("names none for a pack without rules, and skips a document that is not JSON", () => {
    expect(shippedLanguages(pack({ "pack.json": "{}" }))).toEqual([]);
    expect(shippedLanguages(pack({ "rules/broken.json": "{", "rules/a.json": JSON.stringify({ language: "php" }) }))).toEqual(["php"]);
  });
});

describe("shippedRuleKeys", () => {
  function pack(documents) {
    const directory = mkdtempSync(join(tmpdir(), "core-range-"));
    coreRangeDirectories.push(directory);
    for (const [path, document] of Object.entries(documents)) {
      mkdirSync(join(directory, path, ".."), { recursive: true });
      writeFileSync(join(directory, path), typeof document === "string" ? document : JSON.stringify(document));
    }
    return directory;
  }
  const query = (rule, utils) => ({ clauses: [{ forbid: { ast: { language: "python", rule, ...(utils === undefined ? {} : { utils }) } } }] });

  it("names a stored beside a regex and a filePath text condition, wherever the ast rule sits, once each and sorted", () => {
    const directory = pack({
      "rules/a.json": query({ kind: "tuple", has: { stopBy: "end", regex: "^,$", stored: "the tape keeps the comma" } }),
      "rules/nested/b.json": query({ all: [{ kind: "call" }, { any: [{ filePath: { notRegex: "^tests/" } }] }] }),
      "rules/c.json": { clauses: [{ define: { language: "python", utils: { comma: { regex: "^,$", stored: "kept" } } } }] },
      "candidates/rules/d.json": query({ kind: "tuple", filePath: { regex: "^a/" } }),
    });
    expect(shippedRuleKeys(directory)).toEqual(["filePath", "stored"]);
  });

  // react-hooks-error-boundaries defines a utility named `stored`, which every core reads: it holds no core back.
  it("names none for a utility named like a key, whatever its rule", () => {
    const directory = pack({
      "rules/a.json": query({ matches: "stored" }, { stored: { any: [{ kind: "assignment" }] }, filePath: { regex: "^x$" } }),
      "rules/b.json": { clauses: [{ define: { language: "python", utils: { stored: { kind: "assignment" }, filePath: { regex: "^x$" } } } }] },
    });
    expect(shippedRuleKeys(directory)).toEqual([]);
  });

  it("still reads the rule a utility named like a key holds", () => {
    expect(shippedRuleKeys(pack({ "rules/a.json": query({ matches: "utils" }, { utils: { regex: "^,$", stored: "kept" } }) }))).toEqual(["stored"]);
  });

  it("names none for a key in a shape the engine does not read it in", () => {
    const directory = pack({
      "rules/a.json": query({ kind: "tuple", stored: "no regex beside it" }),
      "rules/b.json": query({ regex: "^,$", stored: { why: "not a string" } }),
      "rules/c.json": query({ kind: "call", filePath: "^a/" }),
      "rules/d.json": query({ kind: "call", filePath: {} }),
      "rules/e.json": query({ kind: "call", filePath: { regex: "^a/", kind: "x" } }),
    });
    expect(shippedRuleKeys(directory)).toEqual([]);
  });

  it("names none for a pack without rules, and skips a document that is not JSON", () => {
    expect(shippedRuleKeys(pack({ "pack.json": "{}" }))).toEqual([]);
    expect(shippedRuleKeys(pack({ "rules/broken.json": "{", "rules/a.json": query({ regex: "^,$", stored: "kept" }) }))).toEqual(["stored"]);
  });

  // An older core refuses an ast rule key it does not know and drops the whole pack: a key added to the engine after
  // 0.1.5 fails here until RULE_KEY_SINCE names the release that first reads it.
  it("names the release that first reads each ast rule key added after 0.1.5", () => {
    const readSince015 = ["pattern", "kind", "regex", "nthChild", "all", "any", "not", "matches", "inside", "has", "precedes", "follows", "compare", "count", "resolves", "value", "arguments", "binds", "parse", "capture", "formatArgs", "layout", "calls", "embedded", "host", "importTarget"];
    const source = readFileSync(join(ROOT, "native/crates/rules_base/src/code_rule_dsl/compile/ast_rule.rs"), "utf8");
    // The first list is the product's; the second, under cfg(test), adds a test-only key.
    const list = /const AST_RULE_KEYS: &\[&str\] = &\[([^\]]*)\];/u.exec(source);
    expect(list).not.toBeNull();
    const keys = [...list[1].matchAll(/"([^"]+)"/gu)].map((match) => match[1]);
    expect(keys).toEqual(expect.arrayContaining(readSince015));
    expect([...RULE_KEY_SINCE.keys()].toSorted()).toEqual(keys.filter((key) => !readSince015.includes(key)).toSorted());
  });
});

describe("setRustEngineVersion", () => {
  it("updates CURRENT in engine_version.rs to the release triple", () => {
    const source = readFileSync(join(ROOT, RUST_ENGINE_VERSION_FILE), "utf8");
    const updated = setRustEngineVersion(source, "0.4.2-next.1");
    expect(updated).toContain('pub const CURRENT: &str = "0.4.2";');
  });
});
