// Each released pack version's CHANGELOG.md section (docs/pack-format.md, "Release"), in the format of core's
// (docs/release.md, "Release notes"): a lead, then the changes under Keep a Changelog's headings. Which rules a pack
// ships, and how each starts, is read from its pack.json rather than written in changesets: changesets pile up between
// releases and each one counts against the main it was written on, so their counts and "ships"/"back to candidates"
// lines contradicted one another in a release's notes. The Release pull request (release-version.mjs) compares the
// pack's rules at its last release with the rules it releases now and writes one entry per rule for the people who
// upgrade; the changesets' summaries follow, each under the change type its file name opens with, saying what changed
// in a rule's behaviour. changesets itself writes no changelog (`.changeset/config.json`, `"changelog": false`).
import { changeTypeSections } from "./release-notes.mjs";

/** How a rule starts in a repository that adds the pack, in the order the notes list them: on in a mode, or off. */
const START = { steer: "in Steer", log: "in Log", block: "in Block", off: "off" };

/**
 * A pack's rules as its release notes compare them, from its pack.json (`pack`) and `documentOf(entry)`, the rule
 * document an entry of pack.json's `rules` names (undefined where it has none): `{ id, start, title, description }`,
 * `start` `off` for a rule the pack starts off (`on: false`), else the mode it starts in: pack.json's `mode`, or its
 * document's; `title` pack.json's, `description` the document's.
 */
export function packRules(pack, documentOf) {
  return (pack.rules ?? []).map((rule) => {
    const document = documentOf(rule);
    return { id: rule.id, start: rule.on === false ? "off" : (rule.mode ?? document?.mode), title: rule.title, description: document?.description };
  });
}

/** What a `.rerail` string's one-character escapes stand for; any other backslash is kept with the character after it. */
const RERAIL_ESCAPES = { '"': '"', "\\": "\\", n: "\n", t: "\t", r: "\r" };

/** A `.rerail` string literal's body with its escapes undone as the engine's reader undoes them (rr_syntax's `unescape`). */
function unescapeRerail(body) {
  return body.replace(/\\(?:u\{([0-9a-fA-F]+)\}|u([0-9a-fA-F]{4})|(.))/gsu, (escape, braced, four, other) => {
    if (braced !== undefined) return String.fromCodePoint(Number.parseInt(braced, 16));
    // A JSON surrogate pair is two of these, which join in the string.
    if (four !== undefined) return String.fromCharCode(Number.parseInt(four, 16));
    return RERAIL_ESCAPES[other] ?? escape;
  });
}

/**
 * The `{ mode, description }` a rule document written in `.rerail` states of itself, as packRules reads a document:
 * its first `.mode block|steer|log` and its `.description "…"`, each undefined where it has none. A `.mode` that names
 * codes (`.mode log CODE`) is not the rule's mode. A document with more than one `.mode` is not checked for here: the
 * engine refuses it, so its pack fails to load (rule-packs.ts, readRerailPackDocument) long before a release.
 */
export function rerailRuleHeader(text) {
  const mode = /^\.mode[ \t]+(block|steer|log)[ \t]*(?:\/\/.*)?$/mu.exec(text)?.[1];
  const description = /^\.description[ \t]+"((?:[^"\\]|\\.)*)"/msu.exec(text)?.[1];
  return { mode, description: description === undefined ? undefined : unescapeRerail(description) };
}

/**
 * What changed between a pack's rules at its last release (`before`, `[]` for a pack never released) and those it
 * releases now (`after`), each as packRules reads them: `{ total, on, added, removed, restarted }`, `added` the rules
 * new to it, `removed` those it no longer ships, and `restarted` each rule in both whose start changed, with `from`.
 */
export function packRuleChanges(before, after) {
  const was = new Map(before.map((rule) => [rule.id, rule]));
  const is = new Set(after.map((rule) => rule.id));
  return {
    total: after.length,
    on: after.filter((rule) => rule.start !== "off").length,
    added: after.filter((rule) => !was.has(rule.id)),
    removed: before.filter((rule) => !is.has(rule.id)),
    restarted: after.filter((rule) => was.has(rule.id) && was.get(rule.id).start !== rule.start).map((rule) => ({ ...rule, from: was.get(rule.id).start })),
  };
}

const code = (id) => `\`${id}\``;
const rules = (count) => `${count} rule${count === 1 ? "" : "s"}`;
/** `group` in the order the notes list rules: by how each starts, in START's order, then by id. */
const byStart = (group) => {
  const starts = Object.keys(START);
  return [...group].sort((a, b) => starts.indexOf(a.start) - starts.indexOf(b.start) || (a.id < b.id ? -1 : 1));
};

/** The sentence saying how many of a pack's `total` rules start `on`. */
function ruleCount(total, on) {
  if (total === 0) return "Ships no rules yet.";
  if (on > 0 && on < total) return `${rules(total)}, ${on} of them on by default.`;
  const all = total === 1 ? "" : "all ";
  return `${rules(total)}, ${all}${on === 0 ? "off" : "on"} by default.`;
}

/**
 * A new rule's entry: its id, how it starts and what it wants, in its description, or its title for a conversation rule,
 * which has no description (docs/pack-format.md, "Conversation rules"). Throws without either, which pack validation requires.
 */
function addedEntry(rule) {
  const wants = rule.description ?? (rule.title === undefined ? undefined : `${rule.title}.`);
  if (wants === undefined) throw new Error(`${rule.id} has no description in its document and no title in pack.json`);
  return { type: "Added", entry: `- ${code(rule.id)} (starts ${START[rule.start]}): ${wants}` };
}

/**
 * What `changes` (packRuleChanges) says in a released section: `{ lead, entries }`, the lead the pack's rule count, the
 * entries `{ type, entry }`, one per rule: its new rules under Added, the rules it no longer ships under Removed and
 * those that start differently under Changed, each group in the order byStart gives (Removed by id).
 */
export function packRuleNotes(changes) {
  const added = byStart(changes.added).map(addedEntry);
  const removed = byStart(changes.removed.map((rule) => ({ id: rule.id }))).map((rule) => ({ type: "Removed", entry: `- ${code(rule.id)}: no longer shipped.` }));
  const restarted = byStart(changes.restarted).map((rule) => ({ type: "Changed", entry: `- ${code(rule.id)} now starts ${START[rule.start]} (was ${START[rule.from]}).` }));
  return { lead: ruleCount(changes.total, changes.on), entries: [...added, ...removed, ...restarted] };
}

/** The rule an entry opens with (`` - `rule-id` … ``), or null. */
const ruleOf = (entry) => /^- `([^`]+)`/u.exec(entry)?.[1] ?? null;

/**
 * The rule a written entry explains in place of its generated entry, keyed by type, or null: a Removed entry opening
 * with the rule (`` - `rule-id`: why it left. ``), or a Changed one opening with the rule's new start, in the form
 * packRuleNotes writes (`` - `rule-id` now starts off, so … ``). A Changed entry about something else keeps the
 * generated one, so the notes still say how the rule now starts.
 */
function explains({ type, entry }) {
  const rule = ruleOf(entry);
  if (rule === null) return null;
  if (type === "Removed") return `Removed ${rule}`;
  return type === "Changed" && entry.startsWith(`- ${code(rule)} now starts `) ? `Changed ${rule}` : null;
}

/**
 * The entries of a released section: `generated` (packRuleNotes), then `written` (the changesets'), less each generated
 * entry a written one explains (explains), since that one also says why the rule left or starts differently.
 */
function mergedEntries(generated, written) {
  const explained = new Set(written.map(explains).filter((key) => key !== null));
  return [...generated.filter(({ type, entry }) => !explained.has(`${type} ${ruleOf(entry)}`)), ...written];
}

/** What every pack's CHANGELOG.md says of itself, as core's does: the format, and where it differs from Keep a Changelog. */
export const PACK_CHANGELOG_INTRO = [
  "Every notable change to this rule pack, latest first. Each release says how many rules the pack ships, then lists its changes, rule by rule, under Added, Changed, Deprecated, Removed, Fixed and Security, as in [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/); releases from before the pack's notes took that format list them without those headings. There are two differences: a heading reads `## <version> (<date>)` rather than `## [<version>] - <date>`, and changes waiting for the next release are [changesets](../../.changeset/README.md), so there is no `## Unreleased`.",
  "Versions are numbered as in [Semantic Versioning](https://semver.org/spec/v2.0.0.html), which promises nothing about compatibility below 1.0.0. Below 1.0.0 a version's minor follows the Rerail line it needs (0.2.x needs Rerail 0.2 or newer), and a patch can add, change or remove rules, so read the notes before you update.",
].join("\n\n");

/**
 * `changelog` (a pack's CHANGELOG.md, `""` for a pack with none yet) with `name`'s `version` released on `date`: the
 * title and PACK_CHANGELOG_INTRO, then a new section of `notes`' lead and, under their change types, `notes`' entries
 * (packRuleNotes) followed by `written`, the changesets' entries (changesetNotes), then the releases before it. A
 * section with no entry says its rules did not change. Throws on an entry with no type, which would drop out of the notes.
 */
export function releasedPackChangelog(changelog, name, version, date, notes, written) {
  const entries = mergedEntries(notes.entries, written);
  const untyped = entries.find(({ type }) => type === null);
  if (untyped !== undefined) throw new Error(`a changeset has no change type: ${untyped.entry}`);
  const sections = changeTypeSections(entries);
  const body = [sections.length > 0 ? notes.lead : `${notes.lead} No change to its rules.`, ...sections].join("\n\n");
  const first = changelog.search(/^## /mu);
  const history = first === -1 ? "" : `\n${changelog.slice(first)}`;
  return `# ${name}\n\n${PACK_CHANGELOG_INTRO}\n\n## ${version} (${date})\n\n${body}\n${history}`;
}
