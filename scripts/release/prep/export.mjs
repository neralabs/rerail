#!/usr/bin/env node
// The export step of a release-prep run (docs/release.md, "Release pull request"), in the agent job after the model
// step (or after plan.mjs alone, for a "reproduce" run): it derives the run's edit set from the work tree against the
// Release commit (deriveEdits) and writes it to <out-dir>/edits.json, for the push job to apply. It reads plan.json
// from <out-dir>. Every path the work tree differs from the Release commit in counts, untracked files included (less
// what .gitignore leaves out), each read as it is: a path that is not a regular file stops the export.
//
// The model writes <out-dir>/status.md. A "reproduce" run has no model step: the export writes status.md from the
// previous run's status (RELEASE_PREP_PREVIOUS_STATUS, a file the workflow downloaded) when it can read it, else a
// short status saying the edits were reproduced.
//
//   node scripts/release/prep/export.mjs <out-dir>
import { execFileSync } from "node:child_process";
import { existsSync, lstatSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { deriveEdits } from "./edits.mjs";

/** The status of a "reproduce" run with no previous status to repeat. */
export const REPRODUCED_STATUS = "Reproduced the previous run's edits on the rebuilt Release commit: nothing relevant merged since that run.\n";

/** The kinds of run that have a Release commit to export against. */
const EXPORTED = ["reproduce", "incremental", "full"];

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

/** Leaves <out-dir>/status.md: the model's; for a "reproduce" run without one, the previous run's or REPRODUCED_STATUS. */
function leaveStatus(outDir, kind) {
  const status = join(outDir, "status.md");
  if (existsSync(status)) return;
  if (kind !== "reproduce") throw new Error(`the model step wrote no ${status}`);
  const previous = process.env.RELEASE_PREP_PREVIOUS_STATUS ? readable(process.env.RELEASE_PREP_PREVIOUS_STATUS) : null;
  writeFileSync(status, previous ?? REPRODUCED_STATUS);
}

function main(outDir) {
  const plan = JSON.parse(readFileSync(join(outDir, "plan.json"), "utf8"));
  if (!EXPORTED.includes(plan.kind)) throw new Error(`a ${plan.kind} run has no edit set to export`);
  process.chdir(output(["rev-parse", "--show-toplevel"]).trim());
  const edits = deriveEdits(textIn(plan.release), workTreeText, changedPaths(plan.release));
  writeFileSync(join(outDir, "edits.json"), `${JSON.stringify(edits, null, 2)}\n`);
  leaveStatus(outDir, plan.kind);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const outDir = process.argv[2];
  if (outDir === undefined) throw new Error("usage: node scripts/release/prep/export.mjs <out-dir>");
  main(resolve(outDir));
}
/* v8 ignore stop */
