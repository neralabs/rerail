// The context the release-prep plan step precomputes for the model (docs/release.md, "Release pull request"). The model
// runs no git, gh or npm: what the /release-prep skill and its agents need from history, GitHub and npm is written to
// <out-dir>/context/ before the model step starts, by plan.mjs, in the job's trusted checkout. These are the pure parts:
// reading `git log` output, tying entries to the pull requests that wrote them, and shaping what is written.
import { changelogEntries } from "../core.mjs";
import { shipsWithCore } from "../core-paths.mjs";
import { changesetEntries, changesetSummary } from "../packs.mjs";
import { changeType, releaseNoteEntry } from "../release-notes.mjs";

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
 * unreleased-prs.md's lines: shipping-prs.md's (shippingLines) for the commits in no core release yet (`tag` "", as
 * commitList takes it), the pull requests whose entries belong in the release being prepared. One a release's tag has
 * already shipped, a release candidate's above the stable release included, has its notes in that release's section as
 * that release settled them: a fix that went out in the same release as the change that brought its bug, say, has no
 * entry at all, since no release had the bug.
 */
export const unreleasedLines = (commits) => shippingLines(commits.filter(({ tag }) => tag === ""));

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

/**
 * The pull requests the previous status `status` names under `## Needs you` (`#<n>`), in order, once each. A scrub hit
 * in a pull request's title or body stays there until someone edits it, which merges nothing and so starts no check of
 * that pull request: the plan step of a model run reads each of these again, so the model drops a line whose hit is gone.
 */
export function needsYouPulls(status) {
  const section = /^## Needs you[ \t]*\r?\n([\s\S]*?)(?=^## |(?![\s\S]))/mu.exec(status)?.[1] ?? "";
  return [...new Set([...section.matchAll(/#(\d+)\b/gu)].map((match) => Number(match[1])))];
}

/** `text` cut to `limit` characters, saying how many were cut. */
export const capped = (text, limit) => (text.length <= limit ? text : `${text.slice(0, limit)}\n[cut: ${text.length - limit} more characters]\n`);

// Entries a new pull request may have made false. Runs are incremental: an entry checked once is checked again only
// when a pull request the run checks may have made it false. So each entry since the stable release is tied to the
// pull requests that wrote it (each commit on main that added, edited or retyped its file in .changelog/ or
// .changeset/), and each pull request the run checks is given the earlier entries whose pull requests changed a file it
// changed, in full.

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

/** What a retype keeps of an entry file's path: its folder and its name after the change-type prefix. */
function retypeKey(path) {
  const type = changeType(path);
  const folder = path.slice(0, path.lastIndexOf("/") + 1);
  const name = path.slice(folder.length);
  return `${folder}${type === null ? name : name.slice(type.length + 1)}`;
}

/**
 * The open entries `changes` (one commit's) delete, by retypeKey: a retype that also rewords is too much for git to
 * see a rename, so it logs an add and a delete in the same folder, and the add carries the deleted entry on.
 */
const deletedEntries = (open, changes) => new Map(changes.filter(({ status, from }) => status === "D" && open.has(from)).map(({ from }) => [retypeKey(from), open.get(from)]));

/** The entry deleted in the same commit that the add `change` retypes, taken out of `deleted`, or undefined. */
function retyped(deleted, { status, path }) {
  if (status !== "A") return undefined;
  const entry = deleted.get(retypeKey(path));
  deleted.delete(retypeKey(path));
  return entry;
}

/**
 * Each entry file added in `log`, `git log --first-parent --reverse --name-status --find-renames --format=@%H%x09%s
 * <range> -- .changelog .changeset` output (oldest first), as `{ versions }`: each `{ sha, path }` its text had, from
 * the commit that added it until a commit deleted it. A pull request that changes an entry not released yet edits its
 * file (.changelog/README.md); one that renames or retypes it keeps it, an add and a delete of the same name after
 * the type prefix in one commit included. An edit of a file not added in `log` counts as adding it.
 */
export function entryHistory(log) {
  const entries = [];
  const open = new Map();
  for (const { sha, files } of firstParentCommits(log)) {
    const changes = files.map(nameStatus);
    const deleted = deletedEntries(open, changes);
    for (const change of changes) {
      const entry = carried(open, change) ?? retyped(deleted, change);
      if (change.status === "D" || !ENTRY_FILE.test(change.path)) continue;
      const kept = entry ?? { versions: [] };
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

/** The most words of a bullet an entry's line in entryList shows. */
const OPENING_WORDS = 12;

/** A bullet's opening words, whitespace collapsed: its first OPENING_WORDS, then `…` when it has more. */
function openingWords(text) {
  const words = text.replace(/^- /u, "").split(/\s+/u).filter((word) => word !== "");
  return words.length <= OPENING_WORDS ? words.join(" ") : `${words.slice(0, OPENING_WORDS).join(" ").replace(/[,;:]$/u, "")}…`;
}

/**
 * `bullets` in order, each set of copies made one: bullets of the same `key` (null: never a copy) in different
 * changelogs, such as one changeset the Release commit wrote into several packs' notes, as the first with `copies`, the
 * bullets of the set in order. A second bullet of that key in a changelog the set already has stays its own.
 */
export function withCopies(bullets, key) {
  const sets = new Map();
  return bullets.flatMap((bullet) => {
    const shared = key(bullet);
    const set = shared === null ? undefined : sets.get(shared);
    if (set !== undefined && !set.copies.some(({ path }) => path === bullet.path)) {
      set.copies.push(bullet);
      return [];
    }
    const own = { ...bullet, copies: [bullet] };
    if (shared !== null && set === undefined) sets.set(shared, own);
    return [own];
  });
}

/** Where a bullet's other copies are, ` (also in <path> <version>, ...)`, or nothing when it has none. */
const alsoIn = (copies) => (copies.length < 2 ? "" : ` (also in ${copies.slice(1).map(({ path, section }) => `${path} ${section.split(" ")[0]}`).join(", ")})`);

/**
 * The entries since the stable release the `changelogs` (sinceStable's, in its order) hold, numbered from 1: the work
 * tree's bullets (`edited`, as agents read them) in each one's sections above its `until` (changelogBullets), the copies
 * of one bullet in several changelogs one entry (withCopies, by the trimmed text), each as `<n>. <path> <version>
 * <type>: <opening words>`, `(no type)` above a section's first `### ` heading, with ` (also in <path> <version>, ...)`
 * after the type for an entry with copies. The plan step writes it to context/entries.md; the release-prep skill copies
 * it into the baseline verbatim, and the export step checks the baseline against it (export.mjs, entriesComplete).
 */
export const entryList = (changelogs) =>
  entryBullets(workTreeBullets(changelogs)).map(({ path, section, type, text, copies }, index) => `${index + 1}. ${path} ${section.split(" ")[0]} ${type ?? "(no type)"}${alsoIn(copies)}: ${openingWords(text)}`);

/** The work tree's bullets since the stable release in the `changelogs` (changelogBullets of each one's `edited`). */
const workTreeBullets = (changelogs) => changelogs.flatMap((changelog) => changelogBullets({ ...changelog, text: changelog.edited }));

/** The entries since the stable release, as entryList numbers them: the `bullets` (workTreeBullets), each set of copies one. */
const entryBullets = (bullets) => withCopies(bullets, ({ text }) => text.trim());

/**
 * context/copies.json: each entry of entryList with copies, `{ entry, copies }`, `entry` its number and each copy `{
 * path, section, bullets, index }`, the bullets of its section in the work tree when the plan step ran and its place
 * among them, which the notes check pairs with the section after the run (notes-check.mjs, copiesRefusals).
 */
export function copyGroups(changelogs) {
  const bullets = workTreeBullets(changelogs);
  const sections = Map.groupBy(bullets, ({ path, section }) => `${path}\n${section}`);
  const placed = (copy) => {
    const section = sections.get(`${copy.path}\n${copy.section}`);
    return { path: copy.path, section: copy.section, bullets: section.map(({ text }) => text), index: section.indexOf(copy) };
  };
  return entryBullets(bullets).flatMap(({ copies }, index) => (copies.length < 2 ? [] : [{ entry: index + 1, copies: copies.map(placed) }]));
}

/** How many entries since the stable release the `changelogs` hold: entryList's length, so 1 to N is every entry. */
export const entriesTotal = (changelogs) => entryList(changelogs).length;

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
 * Paths no overlap counts, as a change to them says nothing about an entry's behaviour: where entries live, every
 * Markdown file (the changelogs included) and the lockfile, always; and documentation and tests (a `docs/`, `test/` or
 * `tests/` folder at any depth, and context7.json) unless they ship with core, as `docs/rule-syntax/lib/`'s code does.
 */
const unshared = (path) =>
  /^\.(?:changelog|changeset)\//u.test(path) || /\.md$/u.test(path) || path === "package-lock.json" || (!shipsWithCore(path) && (/(?:^|\/)(?:docs|tests?)\//u.test(path) || path === "context7.json"));

/**
 * The work tree's bullets `released` (one section's, in the Release commit) pair with, by index: first the bullet of
 * the same text, then of the same first sentence (noteKey), wherever a previous run moved it; then, for one left
 * unpaired, the bullet at its position when the section has as many bullets and that bullet is paired with no other.
 * Undefined where none fits: a previous run may have edited it.
 */
export function pairedBullets(released, edited) {
  const paired = new Array(released.length);
  const taken = new Set();
  const pair = (fits) =>
    released.forEach((bullet, index) => {
      if (paired[index] !== undefined) return;
      const at = edited.findIndex((candidate, position) => !taken.has(position) && fits(bullet, candidate, index, position));
      if (at === -1) return;
      paired[index] = edited[at];
      taken.add(at);
    });
  pair((bullet, candidate) => bullet.text === candidate.text);
  pair((bullet, candidate) => noteKey(bullet.text) === noteKey(candidate.text));
  if (edited.length === released.length) pair((_, __, index, position) => index === position);
  return paired;
}

/**
 * The bullets of `changelog` since the stable release, read in the Release commit's `text` (before any edit a previous
 * run stored, so its own rewording never unties a bullet from its entry file), each with the `shown` bullet (`{ type,
 * text }`) as the work tree's `edited` text has it (pairedBullets), else the Release commit's with `moved` set, as a
 * previous run may have edited it.
 */
function releasedBullets(changelog) {
  const edited = Map.groupBy(changelogBullets({ ...changelog, text: changelog.edited }), ({ section }) => section);
  const released = Map.groupBy(changelogBullets(changelog), ({ section }) => section);
  return [...released].flatMap(([section, bullets]) => {
    const paired = pairedBullets(bullets, edited.get(section) ?? []);
    return bullets.map((bullet, index) => ({ ...bullet, shown: paired[index] ?? { ...bullet, moved: true } }));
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

/** Who wrote a commit: the pull request its subject names, or the commit itself when it names none. */
const author = ({ sha, subject }) => {
  const pr = subjectPull(subject);
  return pr === null ? `commit ${sha.slice(0, 10)}` : `#${pr}`;
};

/**
 * The matched `bullets` the pull request `{ number, sha }` (its merge commit on main) may have made false, from
 * `commits` (firstParentCommits, newest first): each bullet whose entry has a version an earlier commit wrote, with
 * files that share a path with the pull request's, less the unshared ones, as `{ bullet, from, shared }`, `from` each
 * such commit's pull request. The pull request's own versions are left out, and so are later ones, which their own
 * pull request's check reads against the code that has this one. Null when its commit is not in `commits`: nothing
 * was checked, which is not the same as none.
 */
function overlapping({ number, sha }, bullets, commits) {
  const at = commits.findIndex((commit) => commit.sha === sha);
  if (at === -1) return null;
  const files = new Set(commits[at].files.filter((path) => !unshared(path)));
  const earlier = new Map(commits.slice(at + 1).map((commit) => [commit.sha, commit]));
  return bullets.flatMap((bullet) => {
    const writers = [...new Set(bullet.entries.flatMap(({ versions }) => versions.map((version) => earlier.get(version.sha))))].flatMap((commit) => {
      if (commit === undefined || subjectPull(commit.subject) === number) return [];
      const shared = commit.files.filter((path) => files.has(path));
      return shared.length === 0 ? [] : [{ commit, shared }];
    });
    if (writers.length === 0) return [];
    return [{ bullet, from: [...new Set(writers.map(({ commit }) => author(commit)))], shared: [...new Set(writers.flatMap(({ shared }) => shared))].sort() }];
  });
}

/** Where a bullet is: its file, its section's heading and its type in the work tree, and where its other copies are. */
const placed = ({ path, section, shown, copies = [] }) =>
  `${path}, ${section}, ${shown.type ?? "under no type heading"}${copies.slice(1).map((copy) => `; also in ${copy.path}, ${copy.section}`).join("")}`;

/** A bullet as the work tree has it, or the Release commit's text and where to look when a previous run may have edited it. */
const inFull = ({ path, shown }) => `${shown.text}\n${shown.moved ? `\nA previous run may have edited this bullet: find it in \`${path}\`.\n` : ""}`;

/** What context/overlap/<number>.md says when the pull request's commit is not among the commits since stable. */
export const COMMIT_NOT_FOUND = "Commit not found among the commits since the stable release: none of this PR's earlier entries were checked.";

/** context/overlap/<number>.md: the bullets `overlapping` lists (null: its commit was not found), numbered, each in full. */
function overlapText(number, listed) {
  const title = `# Entries since stable that #${number} may have made false\n\n`;
  if (listed === null) return `${title}${COMMIT_NOT_FOUND}\n`;
  if (listed.length === 0) return `${title}None.\n`;
  const intro = `Each is a bullet since the stable release whose pull request changed a file #${number} changed later (no Markdown or lockfile; documentation and tests only when they ship with core). Give each its own finding, item \`#${number}: earlier-entries <k>\`, <k> its number here.\n\n`;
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
 * context/overlap/<n>.md for each pull request `{ number, sha }` in `prs` (`sha` its merge commit on main), as
 * `{ number, text }`, and context/unmatched.md's `unmatched`
 * text, from: `entryLog` (entryHistory's input) and `textAt(sha, path)`, the text of an entry file at a commit (null
 * where there is none); `commits`, the commits since the stable release (firstParentCommits, full shas, newest first,
 * with both sides of a rename); and the `changelogs` whose bullets are since the stable release (changelogBullets'
 * input, `text` the Release commit's, plus `edited`, the work tree's): core's down to the stable release, and each
 * released pack's down to the version npm's `latest` has.
 */
export function overlapContext({ entryLog, textAt, commits, changelogs, prs }) {
  const entries = entryHistory(entryLog).map((entry) => ({ ...entry, versions: entry.versions.map((version) => ({ ...version, text: textAt(version.sha, version.path) })).filter(({ text }) => text !== null) }));
  // Copies of one entry file's text, the same in the work tree: a bullet a previous run may have edited is its own.
  const copyKey = ({ shown, entries: matched }) => (shown.moved ? null : JSON.stringify([matched.map((entry) => entries.indexOf(entry)), shown.text.trim()]));
  const bullets = withCopies(matchBullets(changelogs.flatMap(releasedBullets), entries), copyKey);
  return {
    overlap: prs.map((pull) => ({ number: pull.number, text: overlapText(pull.number, overlapping(pull, bullets, commits)) })),
    unmatched: unmatchedText(bullets.filter(({ entries: matched }) => matched.length === 0)),
  };
}
