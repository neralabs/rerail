#!/usr/bin/env node
// The notes check of the release-prep skill (.claude/skills/release-prep/SKILL.md, step 6), which the model runs from
// the job's trusted copy in place of a shell pipeline: it checks the bullets the run added to CHANGELOG.md and the
// packs' changelogs (releaseNoteRefusal; a ticket id is named by location only, never quoted), counts the words of the
// first section's lead (at most LEAD_WORDS), holds context7.json, when the run changed it, to its schema's limits
// (context7Refusals), names the versions whose sections of CHANGELOG.md below the first the run changed, notes a
// release candidate already published (publishedChanged), refuses a run that left the copies of one entry reading
// differently (copiesRefusals, from the plan step's context/copies.json in the run's folder), and lists the files the
// work tree differs from the Release commit in, for the status's "Changes this run". It reads the work tree in the
// current directory and prints JSON; it exits 0 either way, as apply.mjs does.
//
//   node scripts/release/prep/notes-check.mjs <release-sha> <out-dir>
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { changelogBullets, pairedBullets } from "./context.mjs";
import { context7Refusals } from "./context7.mjs";
import { changelogLead, firstChangelogSection } from "../core.mjs";
import { releaseNoteRefusal } from "../release-notes.mjs";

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

/**
 * The versions of the `## ` sections of the work tree's CHANGELOG.md (`changelog`) below the first whose lines `diff`
 * (`git diff -U0` against the Release commit) changes, in the file's order: notes the release they belong to already
 * published. A removal counts in the section of the line it follows.
 */
export function publishedChanged(diff, changelog) {
  const headings = changelog.split("\n").flatMap((text, index) => (text.startsWith("## ") ? [{ line: index + 1, version: text.slice(3).split(" ")[0] }] : []));
  const changed = new Set(hunkLines(diff, "CHANGELOG.md").map((line) => headings.findLast((heading) => heading.line <= line)));
  return headings.slice(1).filter((heading) => changed.has(heading)).map(({ version }) => version);
}

/** The lines of `path` in the work tree that `git diff -U0` output `diff` changes; for a removal, the line before it. */
function hunkLines(diff, path) {
  const lines = [];
  let file = "";
  for (const text of diff.split("\n")) {
    if (text.startsWith("+++ ")) file = text.slice(4);
    const hunk = file === `b/${path}` ? /^@@ -\S+ \+(\d+)(?:,(\d+))? @@/u.exec(text) : null;
    if (hunk !== null) lines.push(...Array.from({ length: Math.max(Number(hunk[2] ?? 1), 1) }, (_, offset) => Number(hunk[1]) + offset));
  }
  return lines;
}

/**
 * Each entry of `groups` (context/copies.json: copyGroups) whose copies no longer read the same, as `<files>: entry
 * <n>'s copies no longer read the same`, from `read(path)`, a changelog's text in the work tree (null: none). A copy is
 * its section's bullet that pairs with it (pairedBullets), or none: copies all removed read the same.
 */
export function copiesRefusals(groups, read) {
  const now = ({ path, section, bullets, index }) => {
    const current = changelogBullets({ path, pack: null, text: read(path) ?? "", until: null }).filter((bullet) => bullet.section === section);
    return pairedBullets(bullets.map((text) => ({ text })), current)[index]?.text ?? null;
  };
  return groups.flatMap(({ entry, copies }) => {
    const texts = copies.map(now);
    return texts.every((text) => text === texts[0]) ? [] : [`${copies.map(({ path }) => path).join(", ")}: entry ${entry}'s copies no longer read the same`];
  });
}

/**
 * The check's result from the run's `diff` of the changelogs, the work tree's CHANGELOG.md, the `changed` paths and the
 * work tree's context7.json (`context7`, its text; null when it has none), checked only when `changed` lists it, and
 * the refusals of the entries whose copies differ (`copies`: copiesRefusals).
 */
export function notesCheck({ diff, changelog, changed, context7 = null, copies = [] }) {
  const words = leadWords(changelog);
  const context7Check = changed.includes("context7.json") ? context7Refusals(context7 ?? "") : [];
  const refusals = [
    ...notesRefusals(diff),
    ...(words > LEAD_WORDS ? [`CHANGELOG.md: the lead has ${words} words, over ${LEAD_WORDS}`] : []),
    ...context7Check.map((refusal) => `context7.json: ${refusal}`),
    ...copies,
  ];
  return { ok: refusals.length === 0, refusals, lead: { words, limit: LEAD_WORDS }, published: publishedChanged(diff, changelog), changed };
}

/* v8 ignore start: the CLI shell over notesCheck, run by the model in the release-prep job. */
if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [release, out] = process.argv.slice(2);
  if (!/^[0-9a-f]{40}$/u.test(release ?? "") || out === undefined) throw new Error("usage: node scripts/release/prep/notes-check.mjs <release-sha> <out-dir>, the Release commit's full sha and the run's folder");
  const git = (args) => execFileSync("git", args, { encoding: "utf8", maxBuffer: 1 << 28 });
  const listed = (args) => git(args).split("\0").filter((path) => path !== "");
  const changed = [...listed(["diff", "--name-only", "-z", "--no-renames", release, "--"]), ...listed(["ls-files", "--others", "--exclude-standard", "-z"])].sort();
  const diff = git(["diff", "-U0", "--no-renames", release, "--", "CHANGELOG.md", "packs/*/CHANGELOG.md"]);
  const context7 = existsSync("context7.json") ? readFileSync("context7.json", "utf8") : null;
  const groups = join(out, "context", "copies.json");
  const read = (path) => (existsSync(path) ? readFileSync(path, "utf8") : null);
  const copies = existsSync(groups) ? copiesRefusals(JSON.parse(readFileSync(groups, "utf8")), read) : ["context/copies.json: missing, so the copies of each entry were not checked"];
  console.log(JSON.stringify(notesCheck({ diff, changelog: readFileSync("CHANGELOG.md", "utf8"), changed, context7, copies }), null, 2));
}
/* v8 ignore stop */
