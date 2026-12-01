#!/usr/bin/env node
// The export step of a release-prep run (docs/release.md, "Release pull request"), in the agent job after the model
// step (or after plan.mjs alone, for a "reproduce" run): it derives the run's edit set from the work tree against the
// Release commit (deriveEdits) and writes it to <out-dir>/edits.json, for the push job to apply. It takes the run's
// kind and the Release commit from the plan step's outputs (RELEASE_PREP_KIND and RELEASE_PREP_RELEASE, exportInputs),
// never from plan.json, which sits in the folder the model writes in. Every path the work tree differs from the Release
// commit in counts, untracked files included (less what .gitignore leaves out), each read as it is: a path that is not
// a regular file stops the export. A run that needs a full pass exports nothing.
//
// The model writes <out-dir>/status.md. A "reproduce" run has no model step: the export writes status.md from the
// previous run's status (<out-dir>/previous-status.md, which plan.mjs leaves only when its digest checked out with the
// previous edit set) when there is one, else a short status saying the edits were reproduced, and adds under "Needs
// you" each previous edit plan.mjs dropped (plan.json's `refusedPrevious`). With no model step, nothing but plan.mjs
// wrote that folder, so plan.json is plan.mjs's own there.
//
// On a full pass or an entries run it also writes the GitHub output `entries-complete` (entriesComplete): "true" when
// the findings show every entry since the stable release checked, else "false"; the push step advances the
// entries-checked marker only on "true". How many entries there are is the plan step's count (its `entries-total`
// output, in RELEASE_PREP_ENTRIES_TOTAL), never the model's baseline; which entry each number is, the plan step's
// numbered list (<out-dir>/context/entries.md, which the model's tool guard lets it read but not write), which the
// baseline (<out-dir>/baseline.md) must hold verbatim. It is empty on any other run.
//
//   node scripts/release/prep/export.mjs <out-dir>
import { execFileSync } from "node:child_process";
import { appendFileSync, existsSync, lstatSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { deriveEdits } from "./edits.mjs";

/** The status of a "reproduce" run with no previous status to repeat. */
export const REPRODUCED_STATUS = "Reproduced the previous run's edits on the rebuilt Release commit: nothing relevant merged since that run.\n";

/** The kinds of run that have a Release commit to export against. */
const EXPORTED = ["reproduce", "incremental", "entries", "full"];

/**
 * The run's `kind` and `release` from `env`, as the workflow sets them from the plan step's outputs: a kind with an
 * edit set to export, and the Release commit's full sha, which reaches git as an argument.
 */
export function exportInputs(env) {
  const { RELEASE_PREP_KIND: kind, RELEASE_PREP_RELEASE: release, RELEASE_PREP_ENTRIES_TOTAL: total } = env;
  if (!EXPORTED.includes(kind)) throw new Error(`a ${JSON.stringify(kind)} run has no edit set to export`);
  if (!/^[0-9a-f]{40}$/u.test(release ?? "")) throw new Error(`RELEASE_PREP_RELEASE is not a full commit sha: ${JSON.stringify(release)}`);
  if (!ENTRY_PASSES.includes(kind)) return { kind, release, total: null };
  // 0 when nothing since the stable release has an entry yet: the run has no entry to check (entriesComplete).
  if (!/^(?:0|[1-9]\d{0,6})$/u.test(total ?? "")) throw new Error(`RELEASE_PREP_ENTRIES_TOTAL is not a count of entries: ${JSON.stringify(total)}`);
  return { kind, release, total: Number(total) };
}

/** The kinds of run that check every entry since the stable release. */
const ENTRY_PASSES = ["full", "entries"];

/** The checks a `release-prep-entry` agent gives each entry a finding for (.claude/agents/release-prep-entry.md). */
const ENTRY_CHECKS = ["true-for-upgrader", "shipped-before", "type", "duplicate", "internal-testing", "wording", "scrub"];

/** The findings a findings file's `text` holds (`{ "findings": [...] }`), or null when it holds no such list. */
function findingsIn(text) {
  try {
    const { findings } = JSON.parse(text);
    return Array.isArray(findings) ? findings : null;
  } catch {
    return null;
  }
}

/** A findings file of an entry batch, `entry-<first>-<last>.json`, or the orchestrator's `-not-checked` file for one. */
const ENTRY_BATCH = /^entry-\d+-\d+(?:-not-checked)?\.json$/u;

/** The numbered lines (`<n>. ...`) of `text`, the plan step's context/entries.md (context.mjs, entryList). */
export const listedEntries = (text) => text.split("\n").filter((line) => /^\d+\. /u.test(line));

/** `text`'s lines, each trimmed, blank ones left out. */
const filledLines = (text) => text.split(/\r?\n/u).map((line) => line.trim()).filter((line) => line !== "");

/**
 * Whether `baseline` holds the lines `entries`, in order and next to each other, read line by line: each trimmed, and
 * blank lines left out, so indentation, trailing spaces, CRLF and blank lines between entries do not count. Any
 * baseline, an empty one included, holds an empty list.
 */
export function holdsList(baseline, entries) {
  const [held, wanted] = [filledLines(baseline), entries.map((line) => line.trim())];
  return wanted.length === 0 || held.some((_, start) => wanted.every((line, offset) => held[start + offset] === line));
}

/**
 * Whether a full pass or an entries run checked every entry since the stable release, from `total`, how many the plan
 * step counted (entriesTotal; never the model's baseline, which could list fewer), `entries`, the plan step's numbered
 * list of them (listedEntries), the model's `baseline` text, and the run's `findings` files (`{ name, text }` each):
 * the list numbers exactly `total` entries, 1 to `total` in order, and the baseline holds it (holdsList), so each
 * number an entry agent was given names the plan step's entry and not another; every entry 1 to `total` has a finding
 * for each check, item `entry <n>: <check>`; and no entry batch's file, the orchestrator's `-not-checked` included,
 * fails to read or holds a finding that an entry was not reached or not checked. With `total` 0 the plan step listed no
 * entry, so there is none to check: it holds when the list is empty too and no entry batch's file is unsettled. The
 * push step advances the entries-checked marker only when it holds, so anything less carries it.
 */
export function entriesComplete({ total, entries, baseline, findings }) {
  const numbers = Array.from({ length: total }, (_, index) => index + 1);
  const listed = entries.length === total && numbers.every((number) => entries[number - 1].startsWith(`${number}. `)) && holdsList(baseline, entries);
  const items = listed ? entryItems(findings) : null;
  return items !== null && numbers.every((number) => ENTRY_CHECKS.every((check) => items.has(`entry ${number}: ${check}`)));
}

/** Whether a finding says an entry was not reached or not checked. */
const unsettled = ({ item, evidence }) => /^entry \d+: not reached$/u.test(item) || String(evidence ?? "").startsWith("not checked");

/**
 * The items of one entry batch's findings file, or null when it fails to read, holds a finding with no item, is a
 * `-not-checked` file that holds a finding, or holds a finding that is `unsettled`.
 */
function batchItems({ name, text }) {
  const held = (findingsIn(text) ?? [null]).map((finding) => (typeof finding?.item === "string" ? finding : null));
  const settled = !held.includes(null) && !(name.endsWith("-not-checked.json") && held.length > 0) && !held.some(unsettled);
  return settled ? held.map(({ item }) => item) : null;
}

/** The items of the entry batches' findings files (ENTRY_BATCH) among `findings`, or null when one is not `batchItems`'. */
function entryItems(findings) {
  const each = findings.filter((file) => ENTRY_BATCH.test(file.name)).map(batchItems);
  return each.includes(null) ? null : new Set(each.flat());
}

/** The line the release-prep skill writes under "Needs you" when it has nothing there. */
const NOTHING_NEEDED = "- Nothing from the run's checks.";

/**
 * `status` with a "Needs you" line for each previous edit plan.mjs dropped (`refused`, plan.json's `refusedPrevious`:
 * `{ path, reason }` each), at the end of its `## Needs you` section, in place of the skill's "nothing" line when that
 * is all it holds, or in a new section at its end.
 */
export function withDroppedPrevious(status, refused) {
  const lines = refused.filter((entry) => typeof entry?.reason === "string").map(({ reason }) => `- The previous run's edit was dropped: ${reason}`);
  if (lines.length === 0) return status;
  const heading = /^## Needs you[ \t]*$/mu.exec(status);
  if (heading === null) return `${status.trimEnd()}\n\n## Needs you\n\n${lines.join("\n")}\n`;
  const start = heading.index + heading[0].length;
  const next = /^## /mu.exec(status.slice(start));
  const end = next === null ? status.length : start + next.index;
  const held = status.slice(start, end).trim();
  const kept = held === NOTHING_NEEDED ? [] : [held].filter((text) => text !== "");
  return `${status.slice(0, start)}\n\n${[...kept, ...lines].join("\n")}\n${end < status.length ? `\n${status.slice(end)}` : ""}`;
}

/* v8 ignore start: the CLI shell over deriveEdits, exercised by running it against a throwaway repository. */
/** The most a file read from git may hold, in bytes. */
const READ_LIMIT = 256 * 1024 * 1024;
const output = (args) => execFileSync("git", args, { encoding: "utf8", stdio: ["ignore", "pipe", "inherit"], maxBuffer: READ_LIMIT });

/** Whether `git args` exits 0, its output discarded. */
function gitOk(args) {
  try {
    execFileSync("git", args, { stdio: "ignore" });
    return true;
  } catch {
    return false;
  }
}

/** The paths `git args` lists, NUL-separated. */
const listed = (args) => output(args).split("\0").filter((path) => path !== "");

/** Every path the work tree differs from `release` in: tracked files changed or deleted, and untracked files. */
const changedPaths = (release) => [...listed(["diff", "--name-only", "-z", "--no-renames", release, "--"]), ...listed(["ls-files", "--others", "--exclude-standard", "-z"])];

/** A reader of the text of a file in `commit`, untrimmed, or null where the path is no file there. */
const textIn = (commit) => (path) => (gitOk(["cat-file", "-e", `${commit}:${path}`]) && output(["cat-file", "-t", `${commit}:${path}`]).trim() === "blob" ? output(["show", "--no-textconv", `${commit}:${path}`]) : null);

/** The text of the work tree's file at `path`, or null where there is none; throws for a link, a directory or anything but a regular file. */
function workTreeText(path) {
  const stat = lstatSync(path, { throwIfNoEntry: false });
  if (stat === undefined) return null;
  if (!stat.isFile()) throw new Error(`\`${path}\` is not a regular file in the work tree: release prep edits only regular files`);
  return readFileSync(path, "utf8");
}

/** The text of the file at `path`, or null when it cannot be read. */
function readable(path) {
  try {
    return readFileSync(path, "utf8");
  } catch {
    return null;
  }
}

/**
 * Leaves <out-dir>/status.md: the model's; for a "reproduce" run without one, the previous run's or
 * REPRODUCED_STATUS, with the previous edits plan.mjs dropped (`withDroppedPrevious`).
 */
function leaveStatus(outDir, kind) {
  const status = join(outDir, "status.md");
  if (existsSync(status)) return;
  if (kind !== "reproduce") throw new Error(`the model step wrote no ${status}`);
  const previous = readable(join(outDir, "previous-status.md"));
  const refused = JSON.parse(readFileSync(join(outDir, "plan.json"), "utf8")).refusedPrevious;
  writeFileSync(status, withDroppedPrevious(previous ?? REPRODUCED_STATUS, Array.isArray(refused) ? refused : []));
}

/** The findings files in <out-dir>/findings/, as `entriesComplete` reads them; none when the folder is missing. */
function findingFiles(outDir) {
  const folder = join(outDir, "findings");
  if (!existsSync(folder)) return [];
  return readdirSync(folder, { withFileTypes: true })
    .filter((entry) => entry.isFile() && entry.name.endsWith(".json"))
    .map(({ name }) => ({ name, text: readable(join(folder, name)) ?? "" }));
}

/**
 * The output `entries-complete` of a run of `kind` with `total` entries: "true" or "false" on a full pass or an entries
 * run, from the plan step's context/entries.md, the model's baseline.md and the findings (entriesComplete), else empty.
 * A warning says so when the baseline does not hold the plan step's list verbatim, the one cause the findings never show.
 */
function writeComplete(outDir, kind, total) {
  const read = (path) => readable(join(outDir, path)) ?? "";
  const [entries, baseline] = [listedEntries(read("context/entries.md")), read("baseline.md")];
  if (total !== null && !holdsList(baseline, entries)) {
    const message = "release prep: baseline.md does not hold context/entries.md's numbered list verbatim, so no entry counts as checked";
    console.log(process.env.GITHUB_ACTIONS === "true" ? `::warning::${message}` : message);
  }
  const complete = total === null ? "" : String(entriesComplete({ total, entries, baseline, findings: findingFiles(outDir) }));
  const line = `entries-complete=${complete}\n`;
  if (process.env.GITHUB_OUTPUT === undefined) process.stdout.write(line);
  else appendFileSync(process.env.GITHUB_OUTPUT, line);
}

function main(outDir) {
  const { kind, release, total } = exportInputs(process.env);
  process.chdir(output(["rev-parse", "--show-toplevel"]).trim());
  const edits = deriveEdits(textIn(release), workTreeText, changedPaths(release));
  writeFileSync(join(outDir, "edits.json"), `${JSON.stringify(edits, null, 2)}\n`);
  leaveStatus(outDir, kind);
  writeComplete(outDir, kind, total);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const outDir = process.argv[2];
  if (outDir === undefined) throw new Error("usage: node scripts/release/prep/export.mjs <out-dir>");
  main(resolve(outDir));
}
/* v8 ignore stop */
