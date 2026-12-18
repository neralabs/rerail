// Shared by the core release scripts in this directory (docs/distribution-model.md, "Release channels"). The core
// package @neralabs/rerail is versioned by the Release pull request, not by changesets: when anything core ships has
// changed since its last release (core-paths.mjs), the pull request bumps its patch version and writes the root
// CHANGELOG.md's section for it from the entries pending in .changelog/, by change type, below the lead written under
// the unreleased heading. Each released core version is marked by the git tag `v<version>`, which release.yml publishes.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join, relative } from "node:path";
import semver from "semver";
import { lockChangesCore, shipsWithCore } from "./core-paths.mjs";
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

/** The Rust source file whose `CURRENT` constant states the `.rerail` engine version (decision 0798). */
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
 * The files core ships that the Release pull request writes core's version into, each with whether its `head` text
 * differs from its `base` text by more than that write of `version` (setPackageVersion, setLockVersion beside the pack
 * workspace entries the packs' release moves, setRustEngineVersion).
 */
const VERSION_FILES = {
  "package.json": (base, head, version) => setPackageVersion(base, version) !== head,
  "package-lock.json": (base, head, version) => lockChangesCore(JSON.stringify(setLockVersion(JSON.parse(base), version)), head),
  [RUST_ENGINE_VERSION_FILE]: (base, head, version) => setRustEngineVersion(base, version) !== head,
};

/**
 * The paths among `changed` (repository paths that differ between a base commit and a head commit) that change what
 * core ships (`shipsWithCore`), apart from the Release pull request's write of `version` (the head's core version):
 * a file it writes the version into counts only when it differs by more than that. A Release pull request's merge
 * changes nothing else core ships, so a canary build of a commit with the same answer here carried the core a release
 * of the merge ships (release.yml's gate on `next`, decision 0808). `read(side, path)` reads `path` at the base
 * (`"base"`) or the head (`"head"`), called only for the files the version is written into.
 */
export function coreChangesBesideVersion(changed, read, version) {
  return changed.filter((path) => {
    if (!shipsWithCore(path)) return false;
    const differs = VERSION_FILES[path];
    return differs === undefined || differs(read("base", path), read("head", path), version);
  });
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

/**
 * The first core release that reads each field of `pack.json` added after `dimensions`, a pack's or a rule's: an older
 * core refuses a `pack.json` naming one. 0.3.0 is released and reads neither a pack's `languages` nor a rule's `tags`,
 * so the first is 0.3.1, the next core release.
 */
export const PACK_FIELD_SINCE = new Map([
  ["languages", "0.3.1"],
  ["tags", "0.3.1"],
]);

/**
 * The first core release that reads each rule tag added to `RULE_TAGS` (src/engine/catalog/rule-schema.ts) after the
 * tags 0.3.1 first reads: an older core refuses a `pack.json`, a JSON rule or a `.rerail` rule naming it, so check 5
 * holds a pack's core range to the release that first reads each tag it ships. None is added yet; a tag added to
 * `RULE_TAGS` fails test/engine/catalog/rule-schema.test.ts until this names its release.
 */
export const TAG_SINCE = new Map([]);

/**
 * Every tag of `since` (TAG_SINCE) the rules of the pack in `directory` name, sorted: in `pack.json`'s rules, a JSON
 * rule document's `tags`, or a `.rerail` rule's `.tags` lines.
 */
export function shippedTags(directory, since = TAG_SINCE) {
  const named = new Set();
  const packJson = existsSync(join(directory, "pack.json")) ? JSON.parse(readFileSync(join(directory, "pack.json"), "utf8")) : undefined;
  for (const rule of packJson?.rules ?? []) for (const tag of rule.tags ?? []) named.add(tag);
  for (const document of ruleDocuments(directory)) for (const tag of Array.isArray(document.tags) ? document.tags : []) named.add(tag);
  const rules = join(directory, "rules");
  const rerail = existsSync(rules) ? readdirSync(rules, { recursive: true, withFileTypes: true }).filter((entry) => entry.isFile() && entry.name.endsWith(".rerail")) : [];
  for (const entry of rerail) {
    const lines = readFileSync(join(entry.parentPath, entry.name), "utf8").split("\n");
    lines.forEach((line, index) => {
      if (/^\.tags\s/u.test(line)) settingWords(lines, index).forEach((word) => named.add(word));
    });
  }
  return [...named].filter((tag) => since.has(tag)).sort();
}

/**
 * The words and quoted texts of the `.rerail` setting on `lines[index]` after its name, as the engine reads them
 * (`words` in native/crates/boot/src/code_rule_dsl/rr_host/describe.rs, over rr_syntax's lexer): a word is letters, digits and
 * `_`, a comment is no word, and a line that ends in `,` goes on to the next.
 */
function settingWords(lines, index) {
  const token = /\/\/[^\n]*|\/\*[\s\S]*?\*\/|"((?:[^"\\]|\\.)*)"|([A-Za-z_]\w*)|(\S)/gu;
  const words = [];
  let last;
  for (let at = index; at < lines.length; at += 1) {
    const text = at === index ? lines[at].replace(/^\.\w+/u, "") : lines[at];
    for (const [match, quoted, word, other] of text.matchAll(token)) {
      if (quoted !== undefined) words.push(quoted.replace(/\\(.)/gu, "$1"));
      else if (word !== undefined) words.push(word);
      if (!match.startsWith("//") && !match.startsWith("/*")) last = other ?? match;
    }
    if (last !== ",") break;
  }
  return words;
}

/** The fields of PACK_FIELD_SINCE that a parsed `pack.json` names, on the pack or on one of its rules, sorted. */
export function packFieldsUsed(packJson) {
  const rules = packJson?.rules ?? [];
  return [...PACK_FIELD_SINCE.keys()].filter((field) => packJson?.[field] !== undefined || rules.some((rule) => rule[field] !== undefined)).sort();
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
 * rules use `ruleKeys`, shipping the rules `rerail` written in `.rerail`, giving the rules `dimensioned` dimensions,
 * naming the `pack.json` fields `fields` (`packFieldsUsed`), naming the tags `tags` (`shippedTags`) and stating the core
 * `stated` (`statedCore`): the newest of the releases that first read each. Undefined when every core loads it.
 */
export function coreFloor(heldOff, languages, ruleKeys, rerail, dimensioned, fields, tags = [], stated = undefined) {
  const since = [
    ...(heldOff.length > 0 ? [HELD_OFF_SINCE] : []),
    ...(rerail.length > 0 ? [RERAIL_DOCUMENTS_SINCE] : []),
    ...(dimensioned.length > 0 ? [DIMENSIONS_SINCE] : []),
    ...fields.flatMap((field) => PACK_FIELD_SINCE.get(field) ?? []),
    ...(stated === undefined ? [] : [stated]),
    ...languages.flatMap((language) => LANGUAGE_SINCE.get(language) ?? []),
    ...ruleKeys.flatMap((key) => RULE_KEY_SINCE.get(key) ?? []),
    ...tags.flatMap((tag) => TAG_SINCE.get(tag) ?? []),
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
// Which released core versions load a pack, checked by those cores themselves. Each core release from 0.1.5 exports
// `validateCodeRule` from `@neralabs/rerail/rules`, the check its own catalog makes before it loads a JSON code rule,
// and has `readRulePack`, the loader `rerail packs add` and `rerail packs update` run on an installed pack, which reads
// every rule pack.json lists, a rule written in `.rerail` included. It is at PACK_LOADER in every release to 0.2.3, and
// the acceptance test keeps it there; a release without it there stops the check, and one whose loader returns another
// shape refuses every pack, so neither lets a pack through. A core that refuses one rule of a pack leaves the whole
// pack out, so the Release pull request (release-version.mjs) raises a released pack's core range to the oldest release
// from which every release loads it, and the maps above still judge the cores before 0.1.5. The release run then loads
// each packed pack on every published core its range admits before tagging it (packedPackRefusals), since what it packs
// can be a later commit than the one the Release pull request checked. Each core is installed into a folder of its own
// ($RERAIL_RELEASE_CORES, else ~/.cache/rerail-release-cores) and runs in a process of its own, so two releases' native
// engines never load into one process. In CI that happens in jobs that hold no write token (release-pr.yml's
// core-refusals, release-packs.yml's cores): a core's code never runs beside a token that can push or publish. In cores
// it could reach the run's token, which writes its artifacts and caches, so it runs after the pack job has recorded the
// tarballs' digests, which the tag and publish jobs check (checkDigests in packs.mjs); release-packs.yml says what it
// is still trusted with.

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
 * The oldest of `versions` (released cores, oldest first) from which every one loads the pack, as
 * `refusedBy(version)` (what that release refuses of it, coreRefusals) says: `{ floor, refusals }`, `refusals` naming what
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

/**
 * Where a released core's `readRulePack(directory)` is, in its own folder: not an export of the package, so it is
 * imported by path, as every release from 0.1.0 builds it (test/scripts/release-core-acceptance.test.mjs keeps it there).
 */
export const PACK_LOADER = "node_modules/@neralabs/rerail/dist/engine/catalog/rule-packs.js";

/**
 * Run in a released core's own folder: reads `{ pack: { directory, listed, rules: { rule id: document } } }` on stdin,
 * prints what it refuses of each pack: the ids of the JSON code rules `validateCodeRule` refuses, then, when the pack
 * loader refuses the pack or loads fewer rules than pack.json lists, a sentence saying so (`the pack: …`).
 */
const CHECK = `
import { pathToFileURL } from "node:url";
import { validateCodeRule } from "@neralabs/rerail/rules";
const { readRulePack } = await import(pathToFileURL(${JSON.stringify(PACK_LOADER)}).href);
// Decoded as one stream, so a character split across two chunks arrives whole.
process.stdin.setEncoding("utf8");
let input = "";
for await (const chunk of process.stdin) input += chunk;
const refused = {};
for (const [pack, { directory, listed, rules }] of Object.entries(JSON.parse(input))) {
  const refusals = Object.entries(rules).filter(([, document]) => !validateCodeRule(document).ok).map(([id]) => id).sort();
  try {
    const loaded = readRulePack(directory).pack.rules.length;
    if (loaded !== listed) refusals.push("the pack: it loads " + loaded + " of the " + listed + " rules pack.json lists");
  } catch (error) {
    refusals.push("the pack: " + (error instanceof Error ? error.message : String(error)));
  }
  refused[pack] = refusals;
}
process.stdout.write(JSON.stringify(refused));
`;

/**
 * What a core is handed to check the pack in `directory`: the folder its loader reads, how many rules pack.json lists
 * (so a load that drops one counts as a refusal, not a pass), and its JSON code rules (packRuleDocuments).
 */
export function packToCheck(directory) {
  const packJson = join(directory, "pack.json");
  const listed = existsSync(packJson) ? (JSON.parse(readFileSync(packJson, "utf8")).rules?.length ?? 0) : 0;
  return { directory, listed, rules: packRuleDocuments(directory) };
}

/** What a core is handed (packToCheck) for each of the `packs` (`{ id, private }`, as listPacks gives them) that publish. */
export function publishedPacksToCheck(packs, root) {
  return Object.fromEntries(packs.filter((pack) => !pack.private).map((pack) => [pack.id, packToCheck(join(root, "packs", pack.id))]));
}

/** Core's versions on npm, as `npm view` lists them. */
const publishedCoreVersions = () => [JSON.parse(execFileSync("npm", ["view", CORE_NAME, "versions", "--json"], { encoding: "utf8" }))].flat();

/**
 * What each core version npm has from 0.1.5 refuses of `packs` (`{ pack: packToCheck(…) }`): `{ version: { pack:
 * [refusal] } }`. It installs and runs every one of those cores, so it belongs in a job holding no write token
 * (release-pr.yml's core-refusals), which hands only this result on.
 */
export function releasedCoreRefusals(packs) {
  return Object.fromEntries(releasedCoreVersions(publishedCoreVersions()).map((version) => [version, coreRefusals(version, packs)]));
}

/**
 * What core `version` refuses of each pack in `packs` (`{ pack: packToCheck(…) }`): `{ pack: [refusal] }`, as CHECK
 * says. Installs the core the first time. Throws when it can't be installed or run, so no range is left unchecked.
 */
export function coreRefusals(version, packs) {
  const folder = installedCore(version);
  const output = execFileSync(process.execPath, ["--input-type=module", "--eval", CHECK], { cwd: folder, input: JSON.stringify(packs), encoding: "utf8", maxBuffer: 1 << 28 });
  return JSON.parse(output);
}

/** The published core versions (releasedCoreVersions of npm's list, `published`) that core range `range` admits. */
export function admittedCores(range, published) {
  return releasedCoreVersions(published).filter((version) => semver.satisfies(version, range, { includePrerelease: true }));
}

/**
 * Why a pack with core range `range` can't be published from this commit although no published core refuses it, or
 * null. The oldest core the range admits, its floor, may not be on npm yet: the Release pull request raises a range to
 * the core it releases, and the packs publish beside that core, from the same commit. Then no published core can load
 * the pack, and the run's own validation stands for that core only when this commit is the one it releases: core's
 * version here (`coreVersion`) is the floor, and the floor's tag is not yet made or is on this commit (`commit`;
 * `tagCommitOf(version)` gives the commit a version's tag is on, or undefined). Otherwise the pack could rely on what
 * this commit has and that core lacks.
 */
export function unpublishedFloorRefusal(range, published, { coreVersion, commit, tagCommitOf }) {
  const lowest = semver.minVersion(range, { includePrerelease: true });
  if (lowest === null) return `its core range ${range} admits no core`;
  const floor = `${lowest.major}.${lowest.minor}.${lowest.patch}`;
  if (published.some((version) => /^\d+\.\d+\.\d+$/u.test(version) && semver.gte(version, floor))) return null;
  if (floor !== coreVersion) return `its core range ${range} admits core ${floor}, which is not on npm, and this commit holds core ${coreVersion}, so no core ${floor} can be checked to load it`;
  const tagCommit = tagCommitOf(floor);
  if (tagCommit !== undefined && tagCommit !== commit) return `core ${floor} is tagged at ${tagCommit}, not this commit, and is not on npm yet, so nothing checks that it loads the pack: run again once core ${floor} is published`;
  return null;
}

/** The commit core's release tag for `version` is on, or undefined when there is none, read from `origin`. */
function coreTagCommit(version) {
  const tag = `refs/tags/${coreTag(version)}`;
  const lines = execFileSync("git", ["ls-remote", "origin", tag, `${tag}^{}`], { encoding: "utf8" }).trim().split("\n").filter(Boolean);
  // An annotated tag lists its object, then the commit it points to under ^{}.
  const peeled = lines.find((line) => line.endsWith("^{}")) ?? lines[0];
  return peeled?.split("\t")[0];
}

/**
 * Why the pack tarballs in `folder` (packs-pack.ts's, with their manifest.json) can't be published: for each, every
 * published core its core range admits must load it as packed (coreRefusals), and when the range's floor is not on
 * npm yet, this commit must be the one that releases it (unpublishedFloorRefusal). `commit` is this checkout's commit,
 * `coreVersion` its core's version; `published` (npm's list of core's versions) and `tagCommitOf` (unpublishedFloorRefusal)
 * are read from npm and `origin` unless given. Returns the failures, each naming its pack; none when every pack may be
 * published.
 */
export function packedPackRefusals(folder, { commit, coreVersion, published = publishedCoreVersions(), tagCommitOf = coreTagCommit }) {
  const entries = JSON.parse(readFileSync(join(folder, "manifest.json"), "utf8"));
  return entries.flatMap((entry) => packedRefusals(folder, entry, { published, commit, coreVersion, tagCommitOf }));
}

/** `refusalsOf(directory)` for the tarball of manifest entry `entry` in `folder`, unpacked at `directory` meanwhile. */
function inUnpacked(folder, entry, refusalsOf) {
  const unpacked = mkdtempSync(join(tmpdir(), `rerail-packed-${entry.id}-`));
  try {
    // The archive on standard input, unpacked in the working folder: GNU tar on Windows reads a drive letter's colon
    // as a remote host, and fails on an absolute path given to -C.
    execFileSync("tar", ["-xzf", "-"], { cwd: unpacked, input: readFileSync(join(folder, entry.file)) });
    return refusalsOf(join(unpacked, "package"));
  } finally {
    rmSync(unpacked, { recursive: true, force: true });
  }
}

/** Why the tarball of manifest entry `entry` in `folder` can't be published (packedPackRefusals), each naming the pack. */
const packedRefusals = (folder, entry, context) => inUnpacked(folder, entry, (directory) => unpackedRefusals(directory, entry, context));

/**
 * Why the one core `coreVersion` refuses the pack tarballs in `folder` (packs-pack.ts's, with their manifest.json): a
 * core range that does not admit it, or what it refuses of the pack as packed (coreRefusals). release-canary.yml
 * checks each pack `canary` build so against the core `canary` build it ships beside, before publishing it. Installs
 * and runs that core, so it belongs in a job holding no write token. Returns the failures, each naming its pack; none
 * when the core loads every pack.
 */
export function packedCoreRefusals(folder, coreVersion) {
  const entries = JSON.parse(readFileSync(join(folder, "manifest.json"), "utf8"));
  return entries.flatMap((entry) =>
    inUnpacked(folder, entry, (directory) => {
      const pack = `${entry.name}@${entry.version}`;
      const range = JSON.parse(readFileSync(join(directory, "package.json"), "utf8")).peerDependencies?.[CORE_NAME];
      if (range === undefined) return [`${pack}: its package.json has no core range`];
      if (!semver.satisfies(coreVersion, range, { includePrerelease: true })) return [`${pack}: its core range ${range} does not admit core ${coreVersion}`];
      const refusals = coreRefusals(coreVersion, { [entry.id]: packToCheck(directory) })[entry.id] ?? [];
      if (refusals.length === 0) console.log(`${pack}: core ${coreVersion} loads it`);
      return refusals.length === 0 ? [] : [`${pack}: core ${coreVersion} refuses ${refusals.join("; ")}`];
    }),
  );
}

/** Why the pack unpacked at `directory` from manifest entry `entry` can't be published (packedRefusals). */
function unpackedRefusals(directory, { id, name, version }, context) {
  const range = JSON.parse(readFileSync(join(directory, "package.json"), "utf8")).peerDependencies?.[CORE_NAME];
  const pack = `${name}@${version}`;
  if (range === undefined) return [`${pack}: its package.json has no core range`];
  const failures = admittedCores(range, context.published).flatMap((core) => {
    const refusals = coreRefusals(core, { [id]: packToCheck(directory) })[id] ?? [];
    if (refusals.length === 0) console.log(`${pack}: core ${core} loads it`);
    return refusals.length === 0 ? [] : [`${pack}: core ${core}, which its core range ${range} admits, refuses ${refusals.join("; ")}`];
  });
  const unpublished = unpublishedFloorRefusal(range, context.published, context);
  return unpublished === null ? failures : [...failures, `${pack}: ${unpublished}`];
}

/** The core range that leaves out every core older than `floor`: what the Release pull request writes. */
export const raisedCoreRange = (floor) => `>=${floor}-0`;

/**
 * The core range a pack `canary` build ships with beside core `canary` build `core` (packs-pack.ts --core), given its
 * own `range`. Rerail reads a range with prereleases included, npm without them past the comparator's own release, so
 * `>=0.3.0-0` admits `0.3.1-canary.2` in Rerail and refuses it in npm, which then refuses to install the two in one
 * project. Where Rerail admits `core` and npm does not, the range gains `|| >=<core's release>-0`, which admits that
 * core in npm's reading too and no core older than `range`'s floor in Rerail's: npm and Rerail read a prerelease of
 * the floor's own release alike, so the two differ only for a core on a later release, which the added bound starts
 * at. Otherwise it is left as it is: npm admits `core` already, or Rerail refuses it, which the canary run's check
 * (packedCoreRefusals) then reports. Throws for a range other than one open lower bound (isOpenRange), whose upper
 * bound the added alternative would lift.
 */
export function canaryCoreRange(range, core) {
  if (semver.satisfies(core, range) || !semver.satisfies(core, range, { includePrerelease: true })) return range;
  if (!isOpenRange(range)) throw new Error(`core range ${range} is not one open lower bound, so it can't be widened to admit core ${core} in npm's reading`);
  const { major, minor, patch } = semver.parse(core);
  return `${range} || >=${major}.${minor}.${patch}-0`;
}
