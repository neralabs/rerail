// The context the release-prep plan step precomputes for the model (docs/release.md, "Release pull request"). The model
// runs no git, gh or npm: what the /release-prep skill and its agents need from history, GitHub and npm is written to
// <out-dir>/context/ before the model step starts, by plan.mjs, in the job's trusted checkout. These are the pure parts:
// reading `git log` output, tying entries to the pull requests that wrote them, and shaping what is written.
import { changelogEntries } from "../core.mjs";
import { shipsWithCore } from "../core-paths.mjs";
import { changesetEntries, changesetSummary } from "../packs.mjs";
import { releaseNoteEntry } from "../release-notes.mjs";

/** The most files one commit's line in commits.md names. */
const LISTED_FILES = 30;

/**
 * Each commit of `git log --first-parent --name-only --format=@%h%x09%s <range>` output (or `%H`), newest first: its
 * `sha`, `subject` and the `files` it changed against its first parent.
 */
export function firstParentCommits(log) {
  return log
    .split(/^@/mu)
    .slice(1)
    .map((block) => {
      const [head, ...files] = block.split("\n").filter((line) => line !== "");
      const [sha, ...subject] = head.split("\t");
      return { sha, subject: subject.join("\t"), files };
    });
}

/** What `files` ship: up to five core paths, a count of the rest, and each pack once. */
function shipping(files) {
  const core = files.filter(shipsWithCore);
  const packs = [...new Set(files.flatMap((path) => /^packs\/([^/]+)\//u.exec(path)?.[1] ?? []))].map((id) => `pack ${id}`);
  return [...core.slice(0, 5), ...(core.length > 5 ? [`${core.length - 5} more core paths`] : []), ...packs].join(", ") || "ships nothing";
}

/**
 * shipping-prs.md's lines: each pull request merged in `commits` (`firstParentCommits`), as `- #<n> <sha> <title>: <what
 * it ships>`, leaving out the Release pull requests and commits that name no pull request.
 */
export function shippingLines(commits) {
  return commits.flatMap(({ sha, subject, files }) => {
    const pr = / \(#(\d+)\)$/u.exec(subject);
    if (pr === null || subject.startsWith("Release (#")) return [];
    return [`- #${pr[1]} ${sha} ${subject.slice(0, pr.index)}: ${shipping(files)}`];
  });
}

/**
 * commits.md: each commit since the stable release, newest first, with the first core release `tag` that has it (empty:
 * none yet), whether it is `fresh` (merged since the last run's watermark), and up to LISTED_FILES of its `files`.
 */
export function commitList(commits) {
  const lines = commits.map(({ sha, subject, files, tag, fresh }) => {
    const where = tag === "" ? "In no release yet" : `In ${tag}`;
    const listed = files.length === 0 ? "none" : `${files.slice(0, LISTED_FILES).join(", ")}${files.length > LISTED_FILES ? `, and ${files.length - LISTED_FILES} more` : ""}`;
    return `- ${sha} ${subject}. ${where}${fresh ? "; merged since the last run" : ""}. Files: ${listed}`;
  });
  return `# Commits on main since the stable release, newest first\n\n${lines.join("\n")}\n`;
}

/** What an agent reads of a pull request, from `gh pr view --json number,title,body,files,mergeCommit`. */
export const prContext = ({ number, title, body, files, mergeCommit }) => ({ number, title, body, files: (files ?? []).map(({ path }) => path), mergeCommit: mergeCommit?.oid ?? "" });

/** `text` cut to `limit` characters, saying how many were cut. */
export const capped = (text, limit) => (text.length <= limit ? text : `${text.slice(0, limit)}\n[cut: ${text.length - limit} more characters]\n`);

// Entries a new pull request may have made false. Runs are incremental: an entry checked once is checked again only
// when a pull request the run checks may have made it false. So each entry since the stable release is tied to the
// pull request that wrote it (the commit on main that added its file to .changelog/ or .changeset/), and each pull
// request the run checks is given the earlier entries whose pull requests changed a file it changed, in full.

/** An entry file: a core entry in .changelog/ or a pack's changeset in .changeset/, not their READMEs. */
const ENTRY_FILE = /^\.(?:changelog|changeset)\/(?!README\.md$)[^/]+\.md$/u;

/** The pull request a first-parent commit's subject names (`<title> (#12)`), or null. */
const subjectPull = (subject) => {
  const match = / \(#(\d+)\)$/u.exec(subject);
  return match === null ? null : Number(match[1]);
};

/** One line of `git log --name-status`: its status letter, the path it changes `from` and the `path` it leaves. */
function nameStatus(line) {
  const [status, ...paths] = line.split("\t");
  return { status: status[0], from: paths[0], path: paths.at(-1) };
}

/** The entry in `open` that `change` carries on (an edit or a rename), taking its old path out of `open` unless it is an edit. */
function carried(open, { status, from }) {
  const entry = open.get(from);
  if (status !== "M" && status !== "T") open.delete(from);
  return status === "A" || status === "D" ? undefined : entry;
}

/**
 * Each entry file added in `log`, `git log --first-parent --reverse --name-status --find-renames --format=@%H%x09%s
 * <range> -- .changelog .changeset` output (oldest first), as `{ sha, pr, versions }`: the commit that added it, the
 * pull request that commit names (null: none), and each `{ sha, path }` its text had until a commit deleted it: a pull
 * request that changes an entry not released yet edits its file (.changelog/README.md), and one that renames it keeps
 * it. An edit of a file not added in `log` counts as adding it.
 */
export function entryHistory(log) {
  const entries = [];
  const open = new Map();
  for (const { sha, subject, files } of firstParentCommits(log)) {
    for (const change of files.map(nameStatus)) {
      const entry = carried(open, change);
      if (change.status === "D" || !ENTRY_FILE.test(change.path)) continue;
      const kept = entry ?? { sha, pr: subjectPull(subject), versions: [] };
      if (entry === undefined) entries.push(kept);
      kept.versions.push({ sha, path: change.path });
      open.set(change.path, kept);
    }
  }
  return entries;
}

/**
 * What one text of an entry file becomes in the changelogs, as release-version.mjs writes it: its `key` (noteKey) and
 * the `packs` a changeset names (null for a core entry), or null when it becomes no bullet (an empty text or summary).
 */
function entryNote(path, text) {
  if (path.startsWith(".changelog/")) return text.trim() === "" ? null : { key: noteKey(releaseNoteEntry(text)), packs: null };
  const summary = changesetSummary(text);
  return summary === "" ? null : { key: noteKey(releaseNoteEntry(summary)), packs: changesetEntries(text).map(({ name }) => name) };
}

/**
 * What a bullet (`- ` and all) or an entry file's text is matched by: its first sentence, whitespace collapsed and case
 * kept, so a later sentence an agent or an author changed still matches.
 */
export function noteKey(bullet) {
  const text = bullet.replace(/^- /u, "").replace(/\s+/gu, " ").trim();
  return /^.*?[.!?](?= |$)/u.exec(text)?.[0] ?? text;
}

/** The parts of `text` split before each line that opens with `marker` (`## `, `### `). */
const headed = (text, marker) => text.split(new RegExp(`^(?=${marker})`, "mu"));

/** The heading a part of `headed` opens with, less its `marker`, or null when it opens with none. */
const heading = (part, marker) => (part.startsWith(marker) ? part.split("\n", 1)[0].slice(marker.length).trim() : null);

/** Whether a section's heading is `version`'s: `<version>`, or `<version> (<date>)`. */
const isVersionHeading = (section, version) => section === version || section.startsWith(`${version} (`);

/**
 * The bullets of a changelog `{ path, pack, text, until }` in its sections above the one for version `until` (all of
 * them when `until` is null or has no section), each `{ path, pack, section, type, text }`: `pack` its npm name (null
 * for core's), `section` its `## ` heading, `type` its `### ` heading (null above the first) and `text` the bullet as
 * changelogEntries reads it, its indented lines included.
 */
export function changelogBullets({ path, pack, text, until }) {
  const sections = headed(text, "## ").filter((part) => part.startsWith("## "));
  const end = until === null ? -1 : sections.findIndex((part) => isVersionHeading(heading(part, "## "), until));
  return sections.slice(0, end === -1 ? undefined : end).flatMap((part) =>
    headed(part, "### ").flatMap((group) => changelogEntries(group).map((bullet) => ({ path, pack, section: heading(part, "## "), type: heading(group, "### "), text: bullet }))),
  );
}

/**
 * Paths no overlap counts, as a change to them is no sign an entry's behaviour changed: where entries live,
 * documentation and tests (a `docs/`, `test/` or `tests/` folder at any depth, every Markdown file, the changelogs
 * included, and context7.json). A path that ships with core always counts (shipsWithCore: `docs/rule-syntax/lib/`, the
 * root README.md, skills/, package-lock.json): what ships is the signal.
 */
const unshared = (path) => !shipsWithCore(path) && (/^\.(?:changelog|changeset)\//u.test(path) || /(?:^|\/)(?:docs|tests?)\//u.test(path) || /\.md$/u.test(path) || path === "context7.json");

/**
 * The bullets of `changelog` since the stable release, read in the Release commit's `text` (before any edit a previous
 * run stored, so its own rewording never unties a bullet from its entry file), each with the `shown` bullet (`{ type,
 * text }`) as the work tree's `edited` text has it: the bullet at the same position of the same section when the
 * section has as many bullets there, else the Release commit's with `moved` set, as a previous run may have edited it.
 */
function releasedBullets(changelog) {
  const edited = Map.groupBy(changelogBullets({ ...changelog, text: changelog.edited }), ({ section }) => section);
  const released = Map.groupBy(changelogBullets(changelog), ({ section }) => section);
  return [...released].flatMap(([section, bullets]) => {
    const now = edited.get(section) ?? [];
    return bullets.map((bullet, index) => ({ ...bullet, shown: now.length === bullets.length ? now[index] : { ...bullet, moved: true } }));
  });
}

/** `bullets` with the `entries` each matches: those whose texts' key is the bullet's, in core's changelog or a pack's the changeset names. */
function matchBullets(bullets, entries) {
  const notes = entries.map((entry) => ({ entry, notes: entry.versions.map(({ path, text }) => entryNote(path, text)).filter((note) => note !== null) }));
  return bullets.map((bullet) => {
    const key = noteKey(bullet.text);
    const fits = (note) => note.key === key && (bullet.pack === null ? note.packs === null : note.packs?.includes(bullet.pack) === true);
    return { ...bullet, entries: notes.filter(({ notes: own }) => own.some(fits)).map(({ entry }) => entry) };
  });
}

/**
 * The matched `bullets` pull request `number` may have made false, from `commits` (firstParentCommits, newest first):
 * each bullet an earlier commit's entry gave whose files share a path with the pull request's, less the unshared ones,
 * as `{ bullet, from, shared }`. A pull request's own entries are left out, and so are later ones, which their own
 * pull request's check reads against the code that has this one. None when its commit is not in `commits`.
 */
function overlapping(number, bullets, commits) {
  const at = commits.findIndex(({ subject }) => subjectPull(subject) === number);
  if (at === -1) return [];
  const files = new Set(commits[at].files.filter((path) => !unshared(path)));
  return bullets.flatMap((bullet) => {
    const earlier = bullet.entries.flatMap((entry) => {
      const index = commits.findIndex(({ sha }) => sha === entry.sha);
      if (index <= at || entry.pr === number) return [];
      const shared = commits[index].files.filter((path) => files.has(path));
      return shared.length === 0 ? [] : [{ entry, shared }];
    });
    if (earlier.length === 0) return [];
    const from = [...new Set(earlier.map(({ entry }) => (entry.pr === null ? `commit ${entry.sha.slice(0, 10)}` : `#${entry.pr}`)))];
    return [{ bullet, from, shared: [...new Set(earlier.flatMap(({ shared }) => shared))].sort() }];
  });
}

/** Where a bullet is: its file, its section's heading and its type in the work tree. */
const placed = ({ path, section, shown }) => `${path}, ${section}, ${shown.type ?? "under no type heading"}`;

/** A bullet as the work tree has it, or the Release commit's text and where to look when a previous run may have edited it. */
const inFull = ({ path, shown }) => `${shown.text}\n${shown.moved ? `\nA previous run may have edited this bullet: find it in \`${path}\`.\n` : ""}`;

/** context/overlap/<number>.md: the bullets `overlapping` lists, numbered, each in full. */
function overlapText(number, listed) {
  const title = `# Entries since stable that #${number} may have made false\n\n`;
  if (listed.length === 0) return `${title}None.\n`;
  const intro = `Each is a bullet since the stable release whose pull request changed a file #${number} changed later (documentation, tests and Markdown only when they ship with core). Give each its own finding, item \`#${number}: earlier-entries <k>\`, <k> its number here.\n\n`;
  const bullets = listed.map(({ bullet, from, shared }, index) => `## ${index + 1}. ${placed(bullet)}: from ${from.join(", ")}\n\nShared paths: ${shared.map((path) => `\`${path}\``).join(", ")}\n\n${inFull(bullet)}`);
  return `${title}${intro}${bullets.join("\n")}`;
}

/** context/unmatched.md: the bullets no entry file matched, each in full. */
function unmatchedText(bullets) {
  const title = "# Entries since stable tied to no pull request\n\n";
  if (bullets.length === 0) return `${title}None.\n`;
  const intro = "No entry file added since the stable release reads as these bullets: they were written in a changelog by hand, generated from a pack's rules, reworded in a release candidate's released notes, or came from a changeset older than the stable release.\n\n";
  return `${title}${intro}${bullets.map((bullet) => `## ${placed(bullet)}\n\n${inFull(bullet)}`).join("\n")}`;
}

/**
 * context/overlap/<n>.md for each pull request in `prs`, as `{ number, text }`, and context/unmatched.md's `unmatched`
 * text, from: `entryLog` (entryHistory's input) and `textAt(sha, path)`, the text of an entry file at a commit (null
 * where there is none); `commits`, the commits since the stable release (firstParentCommits, full shas, newest first,
 * with both sides of a rename); and the `changelogs` whose bullets are since the stable release (changelogBullets'
 * input, `text` the Release commit's, plus `edited`, the work tree's): core's down to the stable release, and each
 * released pack's down to the version npm's `latest` has.
 */
export function overlapContext({ entryLog, textAt, commits, changelogs, prs }) {
  const entries = entryHistory(entryLog).map((entry) => ({ ...entry, versions: entry.versions.map((version) => ({ ...version, text: textAt(version.sha, version.path) })).filter(({ text }) => text !== null) }));
  const bullets = matchBullets(changelogs.flatMap(releasedBullets), entries);
  return {
    overlap: prs.map((number) => ({ number, text: overlapText(number, overlapping(number, bullets, commits)) })),
    unmatched: unmatchedText(bullets.filter(({ entries: matched }) => matched.length === 0)),
  };
}
