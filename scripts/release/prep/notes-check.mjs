#!/usr/bin/env node
// The notes check of the release-prep skill (.claude/skills/release-prep/SKILL.md, step 6), which the model runs from
// the job's trusted copy in place of a shell pipeline: it checks the bullets the run added to CHANGELOG.md and the
// packs' changelogs (releaseNoteRefusal; a ticket id is named by location only, never quoted), counts the words of the
// first section's lead (at most LEAD_WORDS), holds context7.json, when the run changed it, to its schema's limits
// (context7Refusals), refuses a section of CHANGELOG.md, or of a pack changelog the run changed, that holds one `### `
// heading twice (repeatedHeadingRefusals), names the versions whose sections of CHANGELOG.md below the first the run
// changed, notes a release candidate already published (publishedChanged), refuses a run that left the copies of one
// entry reading differently (copiesRefusals, from the plan step's context/copies.json in the run's folder), and lists
// the files the work tree differs from the Release commit in, for the status's "Changes this run". It reads the work
// tree, TASK_WORK (the current directory in a local run), and prints JSON; it exits 0 either way, as apply.mjs does.
//
//   node scripts/release/prep/notes-check.mjs <release-sha> <out-dir>
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { changelogBullets, pairedBullets } from "./context.mjs";
import { context7Refusals } from "./context7.mjs";
import { changelogLead, firstChangelogSection } from "../core.mjs";
import { releaseNoteRefusal, repeatedHeadingRefusals } from "../release-notes.mjs";

/** The most words a lead may have (the lead agent's limit, .claude/agents/release-prep-lead.md). */
export const LEAD_WORDS = 110;

/** Why the added diff line `text` (with its `+`) is refused as a bullet, or null; a ticket id is never quoted. */
function addedRefusal(text) {
  const refusal = text.startsWith("+- ") ? releaseNoteRefusal(text.slice(1)) : null;
  return refusal?.startsWith("names the ticket") ? "names an internal ticket id" : refusal;
}

/** Each added bullet of `git diff -U0` output `diff` that releaseNoteRefusal refuses, as `<file>:<line>: <why>`. */
export function notesRefusals(diff) {
  const refusals = [];
  const at = { file: "", line: 0 };
  for (const text of diff.split("\n")) {
    if (text.startsWith("+++ b/")) at.file = text.slice(6);
    else if (text.startsWith("@@")) at.line = Number(/\+(\d+)/u.exec(text)?.[1] ?? 0);
    else if (text.startsWith("+")) {
      const refusal = addedRefusal(text);
      if (refusal !== null) refusals.push(`${at.file}:${at.line}: ${refusal}`);
      at.line += 1;
    }
  }
  return refusals;
}

/** The number of words in the lead of `changelog`'s first section; 0 with no lead or section. */
export function leadWords(changelog) {
  const section = firstChangelogSection(changelog);
  const lead = section === null ? "" : changelogLead(section.body);
  return lead === "" ? 0 : lead.split(/\s+/u).length;
}

/** The `## ` headings of a changelog's `text`, each `{ line, version }`, `line` counted from 1. */
const versionHeadings = (text) => text.split("\n").flatMap((line, index) => (line.startsWith("## ") ? [{ line: index + 1, version: line.slice(3).split(" ")[0] }] : []));

/** The versions of the sections below the first of `headings` (versionHeadings) that hold any of `lines`. */
const versionsBelowFirst = (headings, lines) => {
  const touched = new Set(lines.map((line) => headings.findLast((heading) => heading.line <= line)));
  return headings.slice(1).filter((heading) => touched.has(heading)).map(({ version }) => version);
};

/**
 * The versions of the `## ` sections of CHANGELOG.md below the first whose lines `diff` (`git diff -U0` against the
 * Release commit) changes: notes the release they belong to already published. An added or changed line counts in the
 * work tree's `changelog`, a removed one in the Release commit's `released`, so removing a whole section counts too.
 */
export function publishedChanged(diff, changelog, released = changelog) {
  const ranges = hunks(diff, "CHANGELOG.md");
  const lines = (side) => ranges.flatMap((range) => Array.from({ length: range[side].count }, (_, offset) => range[side].start + offset));
  return [...new Set([...versionsBelowFirst(versionHeadings(changelog), lines("added")), ...versionsBelowFirst(versionHeadings(released), lines("removed"))])];
}

/** The hunks of `path` in `git diff -U0` output `diff`, each `{ removed, added }`: its `{ start, count }` on each side. */
function hunks(diff, path) {
  const found = [];
  let file = "";
  for (const text of diff.split("\n")) {
    if (text.startsWith("+++ ")) file = text.slice(4);
    const hunk = file === `b/${path}` ? /^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@/u.exec(text) : null;
    if (hunk !== null) found.push({ removed: { start: Number(hunk[1]), count: Number(hunk[2] ?? 1) }, added: { start: Number(hunk[3]), count: Number(hunk[4] ?? 1) } });
  }
  return found;
}

/**
 * Each entry of `groups` (context/copies.json: copyGroups) whose copies no longer read the same, as `<files>: entry
 * <n>'s copies no longer read the same`, from `read(path)`, a changelog's text in the work tree (null: none). A copy
 * may now read as its section's bullet that pairs with it (pairedBullets), or, when none does (its section changed size
 * or another bullet there has its text), as any bullet of its section left unpaired; with none left unpaired, it was
 * removed. Bullets of its section with its old text are interchangeable with it, so it may read as theirs too. The
 * copies read the same when one text is among every copy's readings, or when all were removed. A copy removed while
 * another bullet of its section was reworded past pairing is held to that bullet's text, and a bullet added to every
 * section alike reads as each unpaired copy, as the pairing cannot tell it from the copy.
 */
export function copiesRefusals(groups, read) {
  const section = ({ path, section: heading }) => changelogBullets({ path, pack: null, text: read(path) ?? "", until: null }).filter((bullet) => bullet.section === heading);
  const readings = (copy) => {
    const bullets = section(copy);
    const paired = pairedBullets(copy.bullets.map((text) => ({ text })), bullets);
    const unpaired = bullets.filter((bullet) => !paired.includes(bullet)).map(({ text }) => text);
    const twins = copy.bullets.flatMap((text, index) => (text === copy.bullets[copy.index] ? [paired[index]] : []));
    return [...new Set(twins.flatMap((bullet) => (bullet === undefined ? unpaired : [bullet.text])))];
  };
  return groups.flatMap(({ entry, copies }) => {
    const copyReadings = copies.map(readings);
    const texts = new Set(copyReadings.flat());
    const held = [...texts].some((text) => copyReadings.every((own) => own.includes(text)));
    return texts.size === 0 || held ? [] : [`${copies.map(({ path }) => path).join(", ")}: entry ${entry}'s copies no longer read the same`];
  });
}

/**
 * The check's result from the run's `diff` of the changelogs, the work tree's CHANGELOG.md (`changelog`) and the
 * Release commit's (`released`), the `changed` paths, the work tree's context7.json (`context7`, its text; null when it
 * has none), checked only when `changed` lists it, the refusals of the entries whose copies differ (`copies`:
 * copiesRefusals), and the pack changelogs `changed` lists (`packChangelogs`, `{ path, text }` each). A section of
 * CHANGELOG.md or of one of those that holds a `### ` heading twice is refused (repeatedHeadingRefusals), whichever
 * edit made it so: a stored edit that added a heading the rebuilt Release commit has since gained included.
 */
export function notesCheck({ diff, changelog, released = changelog, changed, context7 = null, copies = [], packChangelogs = [] }) {
  const words = leadWords(changelog);
  const context7Check = changed.includes("context7.json") ? context7Refusals(context7 ?? "") : [];
  const refusals = [
    ...notesRefusals(diff),
    ...(words > LEAD_WORDS ? [`CHANGELOG.md: the lead has ${words} words, over ${LEAD_WORDS}`] : []),
    ...context7Check.map((refusal) => `context7.json: ${refusal}`),
    ...copies,
    ...[{ path: "CHANGELOG.md", text: changelog }, ...packChangelogs].flatMap(({ path, text }) => repeatedHeadingRefusals(path, text)),
  ];
  return { ok: refusals.length === 0, refusals, lead: { words, limit: LEAD_WORDS }, published: publishedChanged(diff, changelog, released), changed };
}

/* v8 ignore start: the CLI shell over notesCheck, run from another folder by "the model commands under the task workflow". */
if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [release, outArg] = process.argv.slice(2);
  if (!/^[0-9a-f]{40}$/u.test(release ?? "") || outArg === undefined) throw new Error("usage: node scripts/release/prep/notes-check.mjs <release-sha> <out-dir>, the Release commit's full sha and the run's folder");
  // The work tree, TASK_WORK under Reviewer's task workflow, whose model commands never rely on their working
  // directory (Reviewer's docs/task.md); the current directory in a local run.
  const work = process.env.TASK_WORK || process.cwd();
  const at = (path) => resolve(work, path);
  const out = at(outArg);
  const git = (args) => execFileSync("git", args, { cwd: work, encoding: "utf8", maxBuffer: 1 << 28 });
  const listed = (args) => git(args).split("\0").filter((path) => path !== "");
  const changed = [...listed(["diff", "--name-only", "-z", "--no-renames", release, "--"]), ...listed(["ls-files", "--others", "--exclude-standard", "-z"])].sort();
  const diff = git(["diff", "-U0", "--no-renames", release, "--", "CHANGELOG.md", "packs/*/CHANGELOG.md"]);
  const read = (path) => (existsSync(at(path)) ? readFileSync(at(path), "utf8") : null);
  const groups = join(out, "context", "copies.json");
  const copies = existsSync(groups) ? copiesRefusals(JSON.parse(readFileSync(groups, "utf8")), read) : ["context/copies.json: missing, so the copies of each entry were not checked"];
  const released = git(["show", `${release}:CHANGELOG.md`]);
  const packChangelogs = changed.filter((path) => /^packs\/[^/]+\/CHANGELOG\.md$/u.test(path)).flatMap((path) => {
    const text = read(path);
    return text === null ? [] : [{ path, text }];
  });
  console.log(JSON.stringify(notesCheck({ diff, changelog: readFileSync(at("CHANGELOG.md"), "utf8"), released, changed, context7: read("context7.json"), copies, packChangelogs }), null, 2));
}
/* v8 ignore stop */
