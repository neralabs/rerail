// Shared by the core release scripts in this directory (docs/distribution-model.md, "Release channels"). The core
// package @neralabs/rerail is versioned by the Release pull request, not by changesets: when anything core ships has
// changed since its last release (core-paths.mjs), the pull request bumps its patch version and writes the root
// CHANGELOG.md's section for it from the entries pending in .changelog/, by change type, below the lead written under
// the unreleased heading. Each released core version is marked by the git tag `v<version>`, which release.yml publishes.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, readdirSync } from "node:fs";
import { homedir } from "node:os";
import { join, relative } from "node:path";
import semver from "semver";
import { enginePackageFor, hasEnginePackages } from "./engine/release.mjs";
import { CHANGE_TYPES, changeType, changeTypeRefusal, changeTypeSections, releaseNoteEntry } from "./release-notes.mjs";

export const CORE_NAME = "@neralabs/rerail";

/** The git tag that releases core's `version`: release.yml publishes on it. */
export const coreTag = (version) => `v${version}`;

/**
 * Where core's changelog entries wait for the Release pull request, one file each, so pull requests that add one never
 * edit the same lines (.changelog/README.md).
 */
export const CHANGELOG_ENTRIES = ".changelog";

export { CHANGE_TYPES, changeType as changelogEntryType };

/** Why the pending entry at `path` can't go under a heading of a release's notes, or null: its name gives no type. */
export const changelogEntryTypeRefusal = (path) => changeTypeRefusal(path, `${CHANGELOG_ENTRIES}/README.md`);

/**
 * Core's pending changelog entries in the checkout at `root`: every `.md` file in CHANGELOG_ENTRIES but its README, in
 * file-name order, as `{ path, type, text, entry }`, `type` one of CHANGE_TYPES (null when the name gives none), `text`
 * the file as written and `entry` the CHANGELOG.md entry it becomes (releaseNoteEntry).
 */
export function readChangelogEntries(root) {
  const directory = join(root, CHANGELOG_ENTRIES);
  if (!existsSync(directory)) return [];
  return readdirSync(directory)
    .filter((file) => file.endsWith(".md") && file !== "README.md")
    .sort()
    .map((file) => `${CHANGELOG_ENTRIES}/${file}`)
    .map((path) => {
      const text = readFileSync(join(root, path), "utf8");
      return { path, type: changeType(path), text, entry: releaseNoteEntry(text) };
    });
}

/** The first `## ` heading of a changelog and where it is, or null. */
function firstSection(text) {
  const match = /^## (.*)$/mu.exec(text);
  return match === null ? null : { heading: match[1].trim(), index: match.index, length: match[0].length };
}

/** The version an unreleased heading (`Unreleased`, `<version> (unreleased)`) names, `""` for none; null if released. */
function unreleasedVersion(heading) {
  if (/^\[?unreleased\]?$/iu.test(heading)) return "";
  const match = /^(\S+) \(unreleased\)$/iu.exec(heading);
  return match === null ? null : match[1];
}

/**
 * The version core's next release takes after `current`: a patch bump (`0.1.0-next.4` -> `0.1.0`, `0.1.0` -> `0.1.1`),
 * unless the changelog's unreleased heading names a later version (`## 0.2.0 (unreleased)`), which is how a release
 * other than a patch is asked for. Throws on a named version that is not valid or not later than `current`.
 */
export function nextCoreVersion(current, changelog) {
  const patch = semver.inc(current, "patch");
  const section = firstSection(changelog);
  const named = section === null ? null : unreleasedVersion(section.heading);
  if (named === null || named === "") return patch;
  if (semver.valid(named) !== named) throw new Error(`CHANGELOG.md's unreleased heading names ${named}, which is not a version (write it without a leading v)`);
  if (!semver.gt(named, current)) throw new Error(`CHANGELOG.md's unreleased heading names ${named}, which is not later than core's ${current}`);
  return named;
}

/** The notes of a release that had none: its changelog section, and its GitHub Release (github-release.mjs). */
export const NO_CHANGELOG_ENTRIES = "No changelog entries were written for this release.";

/**
 * The root CHANGELOG.md released as `version` on `date` (YYYY-MM-DD), with `entries` (`{ type, entry }`, in order) the
 * pending ones from CHANGELOG_ENTRIES: the unreleased section, if any, becomes `## <version> (<date>)`, its lead (and
 * any entry written under it) followed by `entries` under a `### <type>` heading each, in CHANGE_TYPES' order, leaving
 * out the types with none. Without an unreleased section the dated section is added above the last release; with
 * neither a lead nor an entry it says so. `notes` is whether the release had notes. Throws on an entry with no type,
 * which would otherwise drop out of the notes.
 */
export function releaseChangelog(text, version, date, entries) {
  const untyped = entries.find(({ type }) => !CHANGE_TYPES.includes(type));
  if (untyped !== undefined) throw new Error(`a changelog entry has no change type: ${untyped.entry}`);
  const section = firstSection(text);
  const unreleased = section !== null && unreleasedVersion(section.heading) !== null;
  const before = section === null ? `${text.replace(/\n*$/u, "")}\n\n` : text.slice(0, section.index);
  const rest = section === null ? "" : text.slice(section.index + (unreleased ? section.length : 0));
  const next = unreleased ? /^## /mu.exec(rest) : null;
  const written = unreleased ? (next === null ? rest : rest.slice(0, next.index)).trim() : "";
  const after = unreleased ? (next === null ? "" : rest.slice(next.index)) : rest;
  const parts = [written, ...changeTypeSections(entries)].filter((part) => part !== "");
  const body = parts.length === 0 ? NO_CHANGELOG_ENTRIES : parts.join("\n\n");
  return { text: `${before}## ${version} (${date})\n\n${body}\n${after === "" ? "" : `\n${after}`}`, notes: parts.length > 0 };
}

/** The body of the changelog section headed `## <version>` (to the next `## `), trimmed; `""` when there is none. */
export function changelogSection(text, version) {
  const lines = text.split("\n");
  const start = lines.findIndex((line) => line === `## ${version}` || line.startsWith(`## ${version} (`));
  if (start === -1) return "";
  const end = lines.findIndex((line, index) => index > start && line.startsWith("## "));
  return lines.slice(start + 1, end === -1 ? undefined : end).join("\n").trim();
}

/**
 * The first section of a changelog: `{ heading, released, body }`, `released` false for an unreleased heading
 * (`Unreleased`, `<version> (unreleased)`), the body to the next `## ` heading, trimmed; null with no section.
 */
export function firstChangelogSection(text) {
  const section = firstSection(text);
  if (section === null) return null;
  const rest = text.slice(section.index + section.length);
  const next = /^## /mu.exec(rest);
  return { heading: section.heading, released: unreleasedVersion(section.heading) === null, body: (next === null ? rest : rest.slice(0, next.index)).trim() };
}

/**
 * A changelog section's lead: the prose before its first entry or `### ` heading, trimmed, `""` when it opens with one.
 * It is the release's pitch to the people who upgrade (docs/release.md, "Release notes").
 */
export function changelogLead(section) {
  const lines = section.split("\n");
  const end = lines.findIndex((line) => line.startsWith("- ") || line.startsWith("### "));
  return lines.slice(0, end === -1 ? undefined : end).join("\n").trim();
}

/**
 * A changelog section's entries: each `- ` line with the indented lines under it, as one string each, blank lines
 * between an entry's paragraphs kept, so an entry reads as it is written and is found again in an earlier text.
 */
export function changelogEntries(section) {
  const entries = [];
  const lines = section.split("\n");
  let blanks = 0;
  for (const line of lines) {
    if (line.startsWith("- ")) {
      entries.push(line);
      blanks = 0;
    } else if (line.trim() === "") {
      blanks += 1;
    } else if (entries.length > 0 && /^\s+\S/u.test(line)) {
      entries[entries.length - 1] += `${"\n".repeat(blanks + 1)}${line}`;
      blanks = 0;
    } else {
      blanks = 0;
    }
  }
  return entries;
}

/**
 * Why a release's changelog section, as firstChangelogSection reads it, has no lead for the people who upgrade, or
 * null: a released (dated) section that opens with an entry. An unreleased section is not asked for one yet, and a
 * section with no entries (the release had no notes) is not asked for one at all.
 */
export function changelogLeadRefusal(section) {
  if (!section.released || changelogLead(section.body) !== "" || changelogEntries(section.body).length === 0) return null;
  return `CHANGELOG.md's ${section.heading} section opens with an entry: lead it with a paragraph saying what this release gives the people who upgrade, written under \`## Unreleased\` on main (docs/release.md, "Release notes")`;
}

/** The entries of `after`'s first section that `before` (a changelog's earlier text, or null) does not hold. */
export function newChangelogEntries(before, after) {
  const section = firstChangelogSection(after);
  if (section === null) return [];
  return changelogEntries(section.body).filter((entry) => before === null || !before.includes(entry));
}

/**
 * The entries a pull request writes into `after`'s first section (CHANGELOG.md) by hand rather than in
 * CHANGELOG_ENTRIES: every one of newChangelogEntries, under `## Unreleased` or under a dated heading (main's top
 * section right after a release), except on the Release pull request, whose first section is a dated heading the
 * base's (`before`, or null) does not open with and holds the entries it moved out of CHANGELOG_ENTRIES.
 */
export function handWrittenChangelogEntries(before, after) {
  const section = firstChangelogSection(after);
  if (section === null) return [];
  if (section.released && firstChangelogSection(before ?? "")?.heading !== section.heading) return [];
  return newChangelogEntries(before, after);
}

/**
 * The whole entries of `text`'s first section (CHANGELOG.md, or null) when it is unreleased, where entries waited
 * before CHANGELOG_ENTRIES held them; `[]` when that section is dated or there is none.
 */
export function unreleasedChangelogEntries(text) {
  const section = text === null ? null : firstChangelogSection(text);
  return section === null || section.released ? [] : changelogEntries(section.body);
}

/**
 * Why `text`, a file in CHANGELOG_ENTRIES, is no entry the Release pull request can add, or null: it is empty, or it
 * opens with a list marker, which releaseNoteEntry would nest under the bullet it adds (`- - …`).
 */
export function changelogEntryFileRefusal(text) {
  const trimmed = text.trim();
  if (trimmed === "") return "is empty: write what changed for the person upgrading";
  const marker = /^([-*+])\s/u.exec(trimmed);
  if (marker === null) return null;
  return `starts with \`${marker[1]} \`: write the entry's text alone, which the Release pull request adds to the notes under a bullet of its own (${CHANGELOG_ENTRIES}/README.md)`;
}

/** `package.json`'s text with its own `version` set to `version`, and nothing else changed. */
export function setPackageVersion(text, version) {
  const updated = text.replace(/^( {2}"version": ")[^"]*(")/mu, `$1${version}$2`);
  if (updated === text && JSON.parse(text).version !== version) throw new Error("package.json has no top-level version to set");
  return updated;
}

/** `package-lock.json` with the root package's recorded version set to `version`, and nothing else changed. */
export function setLockVersion(lock, version) {
  if (lock.packages?.[""] === undefined) throw new Error('package-lock.json has no root package (""); run npm install');
  return { ...lock, version, packages: { ...lock.packages, "": { ...lock.packages[""], version } } };
}

/**
 * The files of the installer plugins that coding agents' plugin directories list (`plugins/<agent>`) that pin core's
 * version: each manifest's `version`, and the `npx @neralabs/rerail@<version>` each `install` skill runs and each
 * README shows.
 */
export const PLUGIN_PINS = ["claude", "codex", "cursor"].flatMap((agent) => [
  { claude: "plugins/claude/.claude-plugin/plugin.json", codex: "plugins/codex/plugin.json", cursor: "plugins/cursor/.cursor-plugin/plugin.json" }[agent],
  `plugins/${agent}/skills/install/SKILL.md`,
  `plugins/${agent}/README.md`,
]);

/** The text of one of PLUGIN_PINS with its manifest `version` and every `@neralabs/rerail@<version>` set to `version`. */
export function setPluginVersion(text, version) {
  return text.replace(/^( {2}"version": ")[^"]*(")/mu, `$1${version}$2`).replace(/@neralabs\/rerail@\d[^\s`]*/gu, `@neralabs/rerail@${version}`);
}

/** The Rust source file whose `CURRENT` constant states the `.rerail` engine version (decision 0788). */
export const RUST_ENGINE_VERSION_FILE = "native/crates/rr/src/code_rule_dsl/logic/rr/lower/engine_version.rs";

/**
 * `RUST_ENGINE_VERSION_FILE`'s text with `CURRENT` set to `version`'s `<major>.<minor>.<patch>` release triple.
 */
export function setRustEngineVersion(text, version) {
  const parsed = semver.parse(version);
  if (parsed === null) throw new Error(`setRustEngineVersion: invalid version ${version}`);
  const triple = `${parsed.major}.${parsed.minor}.${parsed.patch}`;
  const updated = text.replace(/^(pub const CURRENT: &str = ")[^"]*(";)/mu, `$1${triple}$2`);
  if (updated === text && !text.includes(`pub const CURRENT: &str = "${triple}";`)) {
    throw new Error(`${RUST_ENGINE_VERSION_FILE} has no CURRENT constant to set`);
  }
  return updated;
}

/**
 * Whether core `version` may be tagged for release, given the `v*` tags that exist: it must not be tagged yet and must
 * be later than every released version, so a version moved backwards by mistake is never published. Returns the
 * reason it may not, or null.
 */
export function coreTagRefusal(version, tags) {
  if (semver.valid(version) !== version) return `package.json's version ${version} is not a version`;
  const released = tags.filter((tag) => tag.startsWith("v")).map((tag) => tag.slice(1)).filter((tagged) => semver.valid(tagged) !== null);
  if (released.includes(version)) return `${coreTag(version)} already exists`;
  const later = released.filter((tagged) => semver.gte(tagged, version)).sort(semver.rcompare);
  return later.length === 0 ? null : `${version} is not later than the released ${later[0]}`;
}

// ---------------------------------------------------------------------------------------------------------------
// The core range a pack must carry for what it ships (docs/pack-format.md, "package.json"). A core that cannot read
// something in a pack drops the whole pack, so once the first core that reads it is released the pack leaves every
// older core out of its core range (`peerDependencies["@neralabs/rerail"]`). The pack validation's check 5 fails a
// pack that does not (conformance/pack-validation.ts), and the Release pull request raises the range of each pack it
// releases (release-version.mjs). Both read the releases and the rule from here, so they cannot disagree; the Release
// pull request also has each released core from 0.1.5 check the rules itself (acceptedFloor below), which catches a
// refusal these maps don't name, and takes the newer of the two floors. It is here
// and not in packs.mjs because it needs semver, and release jobs run packs.mjs without the repository's packages.

/** The first core release that reads a rule's `heldOff` in `pack.json`: an older core refuses a `pack.json` naming it. */
export const HELD_OFF_SINCE = "0.1.5";

/**
 * The first core release that reads each language added after 0.1.0: an older core refuses a rule document naming it.
 * Java shipped in 0.1.5; the rest come with the final-shape engine, which 0.2.0 first releases.
 */
export const LANGUAGE_SINCE = new Map([
  ["java", "0.1.5"],
  ...["c", "cpp", "csharp", "css", "eslint-directive", "go", "html", "json", "kotlin", "markdown", "python-format", "regex", "rr", "scala", "swift"].map((id) => [id, "0.2.0"]),
  // UglyKL kernels (`.uglykl`), read with the C parser as a language of their own: after 0.2.2.
  ["uglykl", "0.2.3"],
]);

/**
 * The first core release that reads each ast rule key added after 0.1.5 (`AST_RULE_KEYS` in
 * native/crates/rules_base/src/code_rule_dsl/compile/ast_rule.rs): an older core refuses a rule document whose ast rule uses it.
 */
export const RULE_KEY_SINCE = new Map([
  ["filePath", "0.2.0"],
  ["stored", "0.2.0"],
]);

/** The ids of the rules a parsed `pack.json` holds off. */
export function heldOffRules(packJson) {
  return (packJson?.rules ?? []).filter((rule) => rule.heldOff !== undefined).map((rule) => rule.id);
}

/**
 * The first core release that reads a rule's `dimensions` in `pack.json` (risk, layer, severity, hazard): an older core
 * refuses a `pack.json` naming it. 0.2.1 is released and reads none, so the first is the release after it.
 */
export const DIMENSIONS_SINCE = "0.2.2";

/** The ids of the rules a parsed `pack.json` gives dimensions. */
export function dimensionedRules(packJson) {
  return (packJson?.rules ?? []).filter((rule) => rule.dimensions !== undefined).map((rule) => rule.id);
}

/** Every rule document under `<directory>/rules`, parsed. A document that is not JSON is left out: check 1 reports it. */
function ruleDocuments(directory) {
  const rules = join(directory, "rules");
  if (!existsSync(rules)) return [];
  return readdirSync(rules, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile() && entry.name.endsWith(".json"))
    .flatMap((entry) => {
      try {
        return [JSON.parse(readFileSync(join(entry.parentPath, entry.name), "utf8"))];
      } catch {
        return [];
      }
    });
}

/**
 * The first core release that reads a rule written in `.rerail` in a pack (`rules/<id>.rerail` in pack.json): an older
 * core refuses the document path, so it drops the whole pack. 0.2.0 is released and reads none (its rules test a
 * `.rerail` file only from a source clone), so the first is the release after it, 0.2.1.
 */
export const RERAIL_DOCUMENTS_SINCE = "0.2.1";

/** The ids of the rules a parsed `pack.json` ships written in `.rerail`. */
export function rerailRules(packJson) {
  return (packJson?.rules ?? []).filter((rule) => typeof rule.document === "string" && rule.document.endsWith(".rerail")).map((rule) => rule.id);
}

/**
 * The first core release that runs what a pack's `.rerail` rule states beyond its findings in files (decisions 0720
 * and 0721): the fixes its `fix` lines offer, the suppression comments its `suppress` lines name, the tool calls a
 * `.scope tool_calls` rule reads, and a rule written as several documents (`parts` in pack.json). An older core
 * refuses such a rule (a fix, a tool-call rule, `parts`), or runs it without them, so a pack whose rules use them
 * states this release or a later one as the core it needs (`statedCore`); the pack validation's check 5 holds it to that.
 */
export const RERAIL_RULE_FEATURES_SINCE = "0.2.3";

/**
 * The core release a parsed pack `package.json` states its rules need, `rerail.core`, or undefined: what a pack whose
 * `.rerail` rules read engine work newer than RERAIL_DOCUMENTS_SINCE (a library relation, a feature) says, so the
 * Release pull request raises its range once core is at that release, as for the releases the maps here know.
 */
export function statedCore(packageJson) {
  const core = packageJson?.rerail?.core;
  // Any other value is the pack validation's check 5 failure, and states nothing here.
  return typeof core === "string" && /^\d+\.\d+\.\d+$/u.test(core) ? core : undefined;
}

/**
 * Every language the rule documents under `<directory>/rules` name (a query's, a define's or a transform's
 * `language`), sorted. A document that is not JSON names none: the pack validation's check 1 reports it.
 */
export function shippedLanguages(directory) {
  const named = new Set();
  // An array's entries are its values too, so one walk over Object.entries covers arrays and objects.
  const collect = (value) => {
    if (typeof value !== "object" || value === null) return;
    for (const [key, child] of Object.entries(value)) {
      if (key === "language" && typeof child === "string") named.add(child);
      else collect(child);
    }
  };
  ruleDocuments(directory).forEach(collect);
  return [...named].sort();
}

/** Whether `value` is an object or an array of a rule document, which a walk goes into. */
const isObject = (value) => typeof value === "object" && value !== null;

/** Whether `condition` is a text condition: `regex`, `notRegex` or both. An array's keys are indexes, so it is none. */
function isTextCondition(condition) {
  const keys = isObject(condition) ? Object.keys(condition) : [];
  return keys.length > 0 && keys.every((key) => key === "regex" || key === "notRegex");
}

/**
 * The keys of RULE_KEY_SINCE that `rule`, an object of a rule document, uses as the engine reads them: `stored`, a
 * string beside the `regex` it is about, and `filePath`, a text condition.
 */
function ruleKeysOf(rule) {
  return [...(isTextCondition(rule.filePath) ? ["filePath"] : []), ...(typeof rule.stored === "string" && Object.hasOwn(rule, "regex") ? ["stored"] : [])];
}

/**
 * Every key of RULE_KEY_SINCE that the ast rules of the rule documents under `<directory>/rules` use, sorted. A
 * utility's name is no rule key (`"utils": { "stored": { … } }` uses no `stored`); a metavariable's name is upper case
 * (transform.rs `is_name`) and never one. A document that is not JSON uses none: check 1 reports it.
 *
 * The walk reads every object of a document, not only its ast rules, so an object outside them in the same shape can
 * only raise a range further than it needs (packs.test.ts pins the packs raised). Walking only the positions the
 * engine reads an ast rule at would copy its schema here, and a position it missed would leave a range admitting a
 * core that drops the pack.
 */
export function shippedRuleKeys(directory) {
  const used = new Set();
  const collect = (value) => {
    if (!isObject(value)) return;
    ruleKeysOf(value).forEach((key) => used.add(key));
    for (const [key, child] of Object.entries(value)) {
      // The keys of `utils` are names: only its values are rules.
      if (key === "utils" && isObject(child)) Object.values(child).forEach(collect);
      else collect(child);
    }
  };
  ruleDocuments(directory).forEach(collect);
  return [...used].sort();
}

/**
 * The oldest core release that loads a pack holding the rules `heldOff` off, shipping rules in `languages` whose ast
 * rules use `ruleKeys`, shipping the rules `rerail` written in `.rerail`, giving the rules `dimensioned` dimensions
 * and stating the core `stated` (`statedCore`): the newest of the releases that first read each. Undefined when every
 * core loads it.
 */
export function coreFloor(heldOff, languages, ruleKeys, rerail, dimensioned, stated) {
  const since = [
    ...(heldOff.length > 0 ? [HELD_OFF_SINCE] : []),
    ...(rerail.length > 0 ? [RERAIL_DOCUMENTS_SINCE] : []),
    ...(dimensioned.length > 0 ? [DIMENSIONS_SINCE] : []),
    ...(stated === undefined ? [] : [stated]),
    ...languages.flatMap((language) => LANGUAGE_SINCE.get(language) ?? []),
    ...ruleKeys.flatMap((key) => RULE_KEY_SINCE.get(key) ?? []),
  ];
  return since.sort(semver.rcompare)[0];
}

/**
 * Whether `range` must be raised: core is at `floor` (its prereleases count), the release that first loads the pack,
 * and `range` still admits an older core. Before that release the range stays, so the checkout's own core, which is
 * older, still loads the pack.
 */
export function admitsRefusingCore(range, floor, coreVersion) {
  return floor !== undefined && !coreBeforeFloor(coreVersion, floor) && semver.intersects(range, `<${floor}-0`, { includePrerelease: true });
}

/** Whether core at `coreVersion` is older than `floor`, the release that first loads a pack; its prereleases are not. */
export function coreBeforeFloor(coreVersion, floor) {
  return floor !== undefined && semver.lt(coreVersion, `${floor}-0`);
}

/**
 * Whether `range` is one open lower bound, `>=<version>`: the only kind the Release pull request rewrites, since a
 * raise replaces the whole range and any upper bound or alternative (`||`) in it would be lost. Read as semver parses
 * it, so `>=0.1.0-0||>=2.0.0`, which has no space to tell by, is two alternatives and not open.
 */
export function isOpenRange(range) {
  const alternatives = new semver.Range(range, { includePrerelease: true }).set;
  return alternatives.length === 1 && alternatives[0].length === 1 && alternatives[0][0].operator === ">=";
}

// ---------------------------------------------------------------------------------------------------------------
// Which released core versions accept a pack's rules, checked by those cores themselves: each core release from 0.1.5
// exports `validateCodeRule` from `@neralabs/rerail/rules`, the check its own catalog makes before it loads a rule. A
// core that refuses one rule of a pack leaves the whole pack out, so the Release pull request (release-version.mjs)
// raises a released pack's core range to the oldest release from which every release accepts all its rules, and the
// maps above still judge the cores before 0.1.5, which can't check. Each core is installed into a folder of its own
// ($RERAIL_RELEASE_CORES, else ~/.cache/rerail-release-cores) and runs in a process of its own, so two releases'
// native engines never load into one process. In CI that happens in release-pr.yml's core-refusals job, which holds no
// write token and keeps no cache: a core's code never runs beside the release app's token.

/** The first core release that exports `validateCodeRule` from `@neralabs/rerail/rules`. */
export const FIRST_CHECKING_CORE = "0.1.5";

/**
 * The plain core versions in `published` (npm's list of core's versions: what anyone can have installed, a release
 * candidate on `next` included, and never a version tagged but not published yet) from FIRST_CHECKING_CORE on, oldest
 * first.
 */
export function releasedCoreVersions(published) {
  return published.filter((version) => /^\d+\.\d+\.\d+$/u.test(version) && semver.gte(version, FIRST_CHECKING_CORE)).sort(semver.compare);
}

/**
 * The oldest of `versions` (released cores, oldest first) from which every one accepts every rule, as
 * `refusedBy(version)` (the ids of the rules that release refuses) says: `{ floor, refusals }`, `refusals` naming what
 * each older release refuses. No floor when the oldest accepts all: the cores before it are the maps' to judge. When
 * the newest refuses, the floor is `coreVersion`, the core this release brings, if it is newer, else the next patch
 * past every release, which no released core meets.
 */
export function acceptedFloor(versions, refusedBy, coreVersion) {
  const refusals = versions.map((version) => ({ version, rules: refusedBy(version) })).filter(({ rules }) => rules.length > 0);
  const newestRefusing = refusals.at(-1)?.version;
  if (newestRefusing === undefined) return { floor: undefined, refusals };
  const later = versions.find((version) => semver.gt(version, newestRefusing));
  const newest = versions.at(-1);
  const floor = later ?? (semver.gt(coreVersion, newest) ? coreVersion : semver.inc(newest, "patch"));
  return { floor, refusals };
}

/** The newer of two floors, either of which may be undefined (no floor). */
export function newerFloor(a, b) {
  if (a === undefined) return b;
  if (b === undefined) return a;
  return semver.gt(a, b) ? a : b;
}

/** The `format` of a code-rule document (CODE_RULE_FORMAT in src/engine/code-rule/code-rule-schema.ts). */
const CODE_RULE_FORMAT = "rerail.policy/v1";

/**
 * The code-rule documents under `<directory>/rules`, parsed, by their path under it without `.json`. A conversation rule
 * is left out: a core reads it as one, not through validateCodeRule (src/engine/catalog/rule-documents.ts). So is a
 * document that is not JSON: the pack validation's check 1 reports it.
 */
export function packRuleDocuments(directory) {
  const rules = join(directory, "rules");
  if (!existsSync(rules)) return {};
  const documents = {};
  for (const entry of readdirSync(rules, { recursive: true, withFileTypes: true })) {
    if (!entry.isFile() || !entry.name.endsWith(".json")) continue;
    const path = join(entry.parentPath, entry.name);
    try {
      const document = JSON.parse(readFileSync(path, "utf8"));
      if (document?.format === CODE_RULE_FORMAT) documents[relative(rules, path).replace(/\.json$/u, "").replaceAll("\\", "/")] = document;
    } catch {
      // Not JSON: check 1 reports it.
    }
  }
  return documents;
}

/** Where released cores are installed, one folder per version. */
const coresFolder = () => process.env.RERAIL_RELEASE_CORES ?? join(homedir(), ".cache", "rerail-release-cores");

/**
 * The packages `npm install` is given to install core `version` on a machine of `platform` and `architecture`, with
 * the option that goes with them. A core with engine packages (hasEnginePackages) names all six as optional
 * dependencies, and npm 11.6.2 and later install every one, about 240 MB a version: it is installed without them,
 * beside the one engine package this machine loads. release-pr.yml's core-refusals job installs every released core.
 */
export function coreInstallSpecs(version, platform = process.platform, architecture = process.arch) {
  const core = `${CORE_NAME}@${version}`;
  if (!hasEnginePackages(version)) return [core];
  const engine = enginePackageFor(platform, architecture);
  if (engine === undefined) throw new Error(`Rerail has no engine package for ${platform} ${architecture}, so core ${version} can't run here`);
  return ["--omit=optional", core, `${engine.name}@${version}`];
}

/** The folder core `version` is installed in, installing it from npm the first time; its install scripts never run. */
function installedCore(version) {
  const folder = join(coresFolder(), version);
  const manifest = join(folder, "node_modules", "@neralabs", "rerail", "package.json");
  if (existsSync(manifest) && JSON.parse(readFileSync(manifest, "utf8")).version === version) return folder;
  mkdirSync(folder, { recursive: true });
  execFileSync("npm", ["install", "--prefix", folder, "--ignore-scripts", "--no-audit", "--no-fund", "--no-package-lock", ...coreInstallSpecs(version)], { stdio: ["ignore", "ignore", "inherit"] });
  return folder;
}

/** Run in a released core's own folder: reads `{ pack: { rule id: document } }` on stdin, prints each pack's refused rule ids. */
const CHECK = `
import { validateCodeRule } from "@neralabs/rerail/rules";
// Decoded as one stream, so a character split across two chunks arrives whole.
process.stdin.setEncoding("utf8");
let input = "";
for await (const chunk of process.stdin) input += chunk;
const refused = {};
for (const [pack, rules] of Object.entries(JSON.parse(input))) {
  refused[pack] = Object.entries(rules).filter(([, document]) => !validateCodeRule(document).ok).map(([id]) => id).sort();
}
process.stdout.write(JSON.stringify(refused));
`;

/** Each pack's rule documents (packRuleDocuments) for the `packs` (`{ id, private }`, as listPacks gives them) that publish. */
export function publishedPackDocuments(packs, root) {
  return Object.fromEntries(packs.filter((pack) => !pack.private).map((pack) => [pack.id, packRuleDocuments(join(root, "packs", pack.id))]));
}

/**
 * What each core version npm has from 0.1.5 refuses of `documents` (`{ pack: { rule id: document } }`): `{ version:
 * { pack: [rule id] } }`. It installs and runs every one of those cores, so it belongs in a job holding no write token
 * (release-pr.yml's core-refusals), which hands only this result on.
 */
export function releasedCoreRefusals(documents) {
  const published = JSON.parse(execFileSync("npm", ["view", CORE_NAME, "versions", "--json"], { encoding: "utf8" }));
  return Object.fromEntries(releasedCoreVersions([published].flat()).map((version) => [version, coreRefusals(version, documents)]));
}

/**
 * The rules core `version` refuses, for each pack in `documents` (`{ pack: { rule id: document } }`): `{ pack: [rule
 * id] }`. Installs the core the first time. Throws when it can't be installed or run, so no range is left unchecked.
 */
export function coreRefusals(version, documents) {
  const folder = installedCore(version);
  const output = execFileSync(process.execPath, ["--input-type=module", "--eval", CHECK], { cwd: folder, input: JSON.stringify(documents), encoding: "utf8", maxBuffer: 1 << 28 });
  return JSON.parse(output);
}

/** The core range that leaves out every core older than `floor`: what the Release pull request writes. */
export const raisedCoreRange = (floor) => `>=${floor}-0`;
