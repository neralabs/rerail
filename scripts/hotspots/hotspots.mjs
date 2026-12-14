#!/usr/bin/env node
// The bug-fix heatmap: where main's bug fixes landed in the last 21 days (scripts/README.md, "hotspots/"). A fix is a
// squashed pull request that adds a `.changelog/fixed-*` entry.
//
//   npm run report:hotspots -- [--until <yyyy-mm-dd>] [--ref <ref>]
//       The heatmap as Markdown, to give a coding agent (or read) together with the repository when asking what in the
//       architecture keeps producing the fixes: the code files and folders by the number of fixes that changed them,
//       and every fix with its commit and the listed files it changed.
//   npm run report:hotspots -- --branch [--ref <ref>] [--head <rev>] [--json]
//       Whether this branch changes a refactor candidate: one of the few files with the most fixes. It names each with
//       its fixes, or says there is none. The branch is the working tree (or --head) against where it left --ref
//       (origin/main). The last step of a ticket runs it; .github/workflows/hotspots.yml posts it on each pull request
//       as a check (--json: the check's output, nothing when there is no candidate).
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { isGeneratedName, MANIFEST, parseManifest, rowFor } from "../check/check-structure/generated.mjs";
import { isDataPath, isVendored } from "../check/check-structure/lib.mjs";

const DAY = 24 * 60 * 60 * 1000;
const WINDOW_DAYS = 21;
/** The tables list files and folders that at least MIN_FIXES fixes changed, and at most ROWS of each. */
const MIN_FIXES = 3;
const ROWS = 30;
/**
 * A refactor candidate is a file that at least CANDIDATE_FIXES fixes changed, when they were at least half of the pull
 * requests that changed it. Each is shown with its newest LISTED_FIXES fixes.
 */
const CANDIDATE_FIXES = 10;
const LISTED_FIXES = 12;

const CODE_ROOTS = ["src/", "native/", "ui/", "tray/", "accel/", "forest/"];
const CODE_EXTENSIONS = /\.(?:[cm]?[jt]sx?|rs|cc|c|h|py)$/;
/** Folders and names of tests, examples and recorded data inside the code roots. */
const NOT_CODE_FOLDERS = new Set(["test", "tests", "parser_tests", "test-languages", "examples", "lab", "dictionaries", "fixtures", "benches"]);
const NOT_CODE_NAME = /(?:\.test\.|\.spec\.|(?:^|_)tests?\.rs$|^testing\.rs$)/;
const FIX_ENTRY = /^\.changelog\/fixed-[^/]+\.md$/;

/** Whether `path` is hand-written product code: not a test, generated (`generated`: the manifest's rows), vendored or data file. */
export function isCode(path, generated = []) {
  if (!CODE_ROOTS.some((root) => path.startsWith(root)) || !CODE_EXTENSIONS.test(path)) return false;
  const folders = path.split("/");
  const name = folders.pop();
  if (folders.some((folder) => NOT_CODE_FOLDERS.has(folder)) || NOT_CODE_NAME.test(name)) return false;
  return !isVendored(path) && !isDataPath(path) && !isGeneratedName(path) && rowFor(generated, path) === undefined;
}

/** The `git log` arguments whose output `parseLog` reads. */
const LOG_ARGS = ["--first-parent", "--no-renames", "--name-status", "--format=%x1e%H%x1f%cI%x1f%s%x1f"];

/** Commits of that log, newest first: `{ sha, time, subject, fix, files }`; a fix adds a `.changelog/fixed-*` entry. */
export function parseLog(text) {
  return text.split("\x1e").slice(1).map((record) => {
    const [sha, date, subject, changes = ""] = record.split("\x1f");
    const files = [...changes.matchAll(/^([A-Z])\t(.+)$/gm)];
    return { sha, time: Date.parse(date), subject, fix: files.some(([, status, path]) => status === "A" && FIX_ENTRY.test(path)), files: files.map(([, , path]) => path) };
  });
}

/**
 * The heat of `commits` in the WINDOW_DAYS up to `until` (a Date), counting code files only (`isCode`):
 * `{ start, end, prs, fixes, files, folders }`. `fixes` are the fix commits, newest first, each with its code files as
 * `code`; `files` and `folders` are `{ path, prs, fixes }` counts of the pull requests and fixes that changed each,
 * most fixes first.
 */
export function heat(commits, { until, isCode: counts }) {
  const end = until.getTime();
  const start = end - WINDOW_DAYS * DAY;
  const window = commits
    .filter((commit) => commit.time > start && commit.time <= end)
    .map((commit) => ({ ...commit, code: commit.files.filter(counts) }))
    .filter((commit) => commit.code.length > 0)
    .sort((a, b) => b.time - a.time);
  const tally = (keysOf) => {
    const rows = new Map();
    for (const commit of window) {
      for (const path of new Set(keysOf(commit))) {
        const row = rows.get(path) ?? { path, prs: 0, fixes: 0 };
        row.prs += 1;
        if (commit.fix) row.fixes += 1;
        rows.set(path, row);
      }
    }
    return [...rows.values()].sort((a, b) => b.fixes - a.fixes || a.prs - b.prs || a.path.localeCompare(b.path));
  };
  return {
    start: new Date(start),
    end: until,
    prs: window.length,
    fixes: window.filter((commit) => commit.fix),
    files: tally((commit) => commit.code),
    folders: tally((commit) => commit.code.map((path) => dirname(path))),
  };
}

const day = (time) => new Date(time).toISOString().slice(0, 10);

/** The heatmap as Markdown. */
export function render(map) {
  const table = (heading, rows) => [
    `| ${heading} | Bug fixes | Pull requests |`,
    "|---|---|---|",
    ...rows.filter((row) => row.fixes >= MIN_FIXES).slice(0, ROWS).map((row) => `| \`${row.path}\` | ${row.fixes} | ${row.prs} |`),
    "",
  ];
  const listed = new Set(map.files.filter((file) => file.fixes >= MIN_FIXES).slice(0, ROWS).map((file) => file.path));
  return [
    `# Bug-fix heatmap, ${day(map.start)} to ${day(map.end)}`,
    "",
    `${map.prs} pull requests changed code on main in these ${WINDOW_DAYS} days, and ${map.fixes.length} of them were bug fixes (each adds a \`.changelog/fixed-*\` entry). The tables count, for each code file and folder, the pull requests that changed it and the bug fixes among them; they list those with at least ${MIN_FIXES} fixes, at most ${ROWS}. Tests, generated and vendored files are not counted.`,
    "",
    "## Files by bug fixes",
    "",
    ...table("File", map.files),
    "## Folders by bug fixes",
    "",
    ...table("Folder", map.folders),
    "## The bug fixes",
    "",
    "Newest first, each with its commit (`git show <commit>`) and the files of the first table it changed.",
    "",
    ...map.fixes.map((fix) => {
      const hot = fix.code.filter((path) => listed.has(path)).map((path) => `\`${path}\``);
      return `- ${day(fix.time)} \`${fix.sha.slice(0, 10)}\` ${fix.subject}${hot.length > 0 ? `: ${hot.join(", ")}` : ""}`;
    }),
    "",
  ].join("\n");
}

/**
 * What a branch that changes the files `changed` is told: the refactor candidates among them, as the
 * `{ title, summary, annotations }` of a GitHub check run's output; undefined when it changes none.
 */
export function candidates(map, changed) {
  const found = map.files.filter((file) => file.fixes >= CANDIDATE_FIXES && file.fixes * 2 >= file.prs && changed.includes(file.path));
  if (found.length === 0) return undefined;
  const count = (file) => `${file.fixes} bug fixes in ${file.prs} pull requests`;
  const names = found.map((file) => `\`${file.path}\``).join(", ");
  return {
    title: `Refactor candidate: ${found[0].path.split("/").at(-1)}, ${count(found[0])} in ${WINDOW_DAYS} days${found.length > 1 ? `, and ${found.length - 1} more` : ""}`,
    summary: [
      `This branch changes ${found.length === 1 ? "a file that keeps" : `${found.length} files that keep`} needing bug fixes on main (${day(map.start)} to ${day(map.end)}).`,
      "",
      ...found.flatMap((file) => {
        const fixes = map.fixes.filter((fix) => fix.code.includes(file.path));
        return [
          `### \`${file.path}\`: ${count(file)}`,
          "",
          ...fixes.slice(0, LISTED_FIXES).map((fix) => `- ${day(fix.time)} \`${fix.sha.slice(0, 10)}\` ${fix.subject}`),
          ...(fixes.length > LISTED_FIXES ? [`- and ${fixes.length - LISTED_FIXES} before them`] : []),
          "",
        ];
      }),
      `One more change here may be patching a design that keeps failing: compare it with the fixes above (\`git show <commit>\`). A coding agent tells the person it works for, before it finishes, that ${names} ${found.length === 1 ? "is a refactor candidate" : "are refactor candidates"}, with the counts above. \`npm run report:hotspots\` prints the whole heatmap, to give an agent with the repository for an architecture review. This never blocks a merge.`,
      "",
    ].join("\n"),
    annotations: found.map((file) => ({
      path: file.path,
      start_line: 1,
      end_line: 1,
      annotation_level: "notice",
      title: "Refactor candidate",
      message: `${count(file)} on main, ${day(map.start)} to ${day(map.end)}.`,
    })),
  };
}

/** The command line's options: `--until`, `--ref` and `--head` each with their value, `--branch` and `--json` as true. */
export function options(argv) {
  const found = {};
  for (let index = 0; index < argv.length; index += 1) {
    const flag = argv[index];
    if (["--branch", "--json"].includes(flag)) found[flag.slice(2)] = true;
    else if (["--until", "--ref", "--head"].includes(flag)) {
      const value = argv[++index];
      if (value === undefined || value.startsWith("--")) throw new Error(`${flag} takes a value`);
      found[flag.slice(2)] = value;
    } else throw new Error(`unknown argument ${flag}: it takes --until <yyyy-mm-dd>, --ref <ref>, --branch, --head <rev> and --json`);
  }
  return found;
}

function main(argv) {
  // Paths as they are, not quoted and escaped where they hold other than ASCII.
  const git = (...args) => execFileSync("git", ["-c", "core.quotePath=false", ...args], { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"], maxBuffer: 1 << 30 });
  const { until: date, ref = "origin/main", head, branch, json } = options(argv);
  const root = git("rev-parse", "--show-toplevel").trim();
  const until = date === undefined ? new Date() : new Date(`${date}T23:59:59Z`);
  // A day that does not exist (2026-02-31) would roll over into the next month.
  if (date !== undefined && (Number.isNaN(until.getTime()) || until.toISOString().slice(0, 10) !== date)) throw new Error(`--until takes a date as yyyy-mm-dd, not ${date}`);
  const since = new Date(until.getTime() - WINDOW_DAYS * DAY);
  const generated = parseManifest(readFileSync(resolve(root, MANIFEST), "utf8"));
  const log = git("-C", root, "log", ...LOG_ARGS, `--since=${since.toISOString()}`, `--until=${until.toISOString()}`, ref);
  const map = heat(parseLog(log), { until, isCode: (path) => isCode(path, generated) });
  if (!branch) {
    process.stdout.write(render(map));
    return;
  }
  // What the branch changes since it left `ref`: up to --head, or with the working tree's uncommitted changes. A file it
  // deletes is left out: deleting or splitting a candidate is the refactor, not one more patch to it.
  const base = git("-C", root, "merge-base", ref, head ?? "HEAD").trim();
  const changed = git("-C", root, "diff", "--name-only", "--no-renames", "--diff-filter=d", base, ...(head === undefined ? [] : [head])).split("\n");
  const found = candidates(map, changed);
  if (json) process.stdout.write(found === undefined ? "" : JSON.stringify(found));
  else if (found === undefined) process.stdout.write(`No refactor candidate: this branch changes no file that keeps needing bug fixes (${ref}, ${day(map.start)} to ${day(map.end)}).\n`);
  else process.stdout.write(`${found.title}\n\n${found.summary}`);
}

if (process.argv[1] !== undefined && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  try {
    main(process.argv.slice(2));
  } catch (error) {
    // A failed git's message is its command line; what git said is on its standard error.
    const said = error instanceof Error && "stderr" in error ? String(error.stderr).trim() : "";
    console.error(`hotspots: ${error instanceof Error ? error.message.split("\n")[0] : String(error)}${said ? `\n${said}` : ""}`);
    process.exitCode = 1;
  }
}
