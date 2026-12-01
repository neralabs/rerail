// The rules the release-prep run decides by (docs/release.md, "Release pull request"): which commits on the Release
// pull request are the Release commit and the agent's commit, the markers in the status comment the app's bot keeps on
// it, the merged pull requests a run checks, what kind of run it is, and the paths and package.json keys the agent may
// edit. Pure and without dependencies beyond core-paths.mjs, so the plan and push steps decide with them before acting.
import { shipsWithCore, SHIPPED_FROM_NOT_SHIPPED } from "../core-paths.mjs";

/** The branch the Release pull request is kept on (release-pr.yml). */
export const RELEASE_BRANCH = "changeset-release/main";

/** The git author name and GitHub login of the neralabs-ci app's bot, which writes the Release commit, the agent's commit and the status comment. */
export const RELEASE_BOT = "neralabs-ci[bot]";

/** The status comment's first line (docs/release.md, "Release pull request"). */
export const HAND_EDIT_NOTE = "Edits made by hand on this pull request are replaced at the next rebuild; make lasting changes through a pull request to `main`.";

/** The subject of the Release commit release-pr.yml writes. */
const RELEASE_SUBJECT = "Release";

/** The subject of the agent's commit, naming the first 10 characters of the watermark (the commit on main the run checked through). */
export const agentCommitSubject = (watermark) => `Release prep through ${watermark.slice(0, 10)}`;

const AGENT_SUBJECT = /^Release prep through [0-9a-f]{10}$/u;

/** A marker the status comment holds: `<!-- release-prep-<name>: <value> -->`, read and set by `value`'s shape. */
function marker(name, value) {
  const pattern = new RegExp(`<!-- release-prep-${name}: (${value}) -->`, "u");
  return {
    read: (body) => body.match(pattern)?.[1] ?? null,
    /** `body` with the marker set to `text`: replaced where it is, appended where it is not. */
    write: (body, text) => {
      const line = `<!-- release-prep-${name}: ${text} -->`;
      return pattern.test(body) ? body.replace(pattern, () => line) : `${body}\n\n${line}`;
    },
  };
}

const WATERMARK = marker("through", "[0-9a-f]{40}");
const STABLE = marker("stable", "[^ ]+");
const DIGEST = marker("digest", "[0-9a-f]{64}");

/** The commit on main the status comment says the last run checked through, or null with no marker. */
export const readWatermark = WATERMARK.read;
/** `body` with its watermark marker set to `sha`. */
export const withWatermark = WATERMARK.write;
/** The stable core version the status comment says the last run saw, or null with no marker. */
export const readStableMark = STABLE.read;
/** `body` with its stable marker set to `version`. */
export const withStableMark = STABLE.write;
/** The digest (`runDigest`) of the edit set the last run pushed and its status, or null with no marker. */
export const readDigest = DIGEST.read;
/** `body` with its digest marker set to `digest`. */
export const withDigest = DIGEST.write;

const ENTRIES_CHECKED = marker("entries-checked", "[0-9a-f]{40}");

/** The watermark of the last full pass or entries run that pushed its edit set or kept it, or null with no marker. */
export const readEntriesMark = ENTRIES_CHECKED.read;
/** `body` with its entries-checked marker set to `sha`. */
export const withEntriesMark = ENTRIES_CHECKED.write;

/**
 * The entries-checked marker the status comment `body` (null: none) holds, while it still counts at `watermark`: the
 * comment's stable mark is `stable` (the entries since a new stable release were never all checked) and the marker is
 * on the way to `watermark` (`isAncestor(a, b)`: `a` is `b` or an ancestor of it); else null.
 */
export function carriedEntriesMark(body, { stable, watermark, isAncestor }) {
  const marker = readEntriesMark(body ?? "");
  return marker !== null && readStableMark(body ?? "") === stable && isAncestor(marker, watermark) ? marker : null;
}

const PULL = marker("pr", "[1-9][0-9]{0,8}");

/**
 * The number of the Release pull request the status comment `body`'s edit set and digest were made for, or null with no
 * marker (a comment from before it, which is the pull request's own it sits on). After a Release pull request merges,
 * the next one reads the merged one's comment (`statusComments`), whose set is already on main: the plan step then
 * starts from an empty set (plan.mjs, runStart).
 */
export const readPullMark = (body) => {
  const number = PULL.read(body);
  return number === null ? null : Number(number);
};
/** `body` with its pull request marker set to `number`. */
export const withPullMark = (body, number) => PULL.write(body, String(number));

const PUSH_LINES = marker("needs-you", "[A-Za-z0-9_-]+");

/** The push step's "Needs you" lines the status comment keeps, as written (base64url JSON, push.mjs reads it), or null with none. */
export const readPushLinesMark = PUSH_LINES.read;
/** `body` with its push-lines marker set to `encoded`. */
export const withPushLinesMark = PUSH_LINES.write;

/** Whether `body` is a status comment's: it holds a watermark marker, or opens with the hand-edit note (a run that pushed nothing, with no markers to carry). */
const isStatus = (body) => readWatermark(body) !== null || body.startsWith(HAND_EDIT_NOTE);

/**
 * The status comment among a pull request's `comments` (`{ id, author, body, createdAt }`, as the REST API's issue
 * comments give them): the newest one `bot` wrote that holds a watermark marker or opens with the hand-edit note, or
 * null. The note alone counts, so a run that pushed nothing before any marker existed (a full pass is due) edits its
 * comment rather than adding one at every rebuild. A comment anyone else wrote is never one, whatever it holds.
 */
export function statusComment(comments, bot) {
  const held = comments.filter((comment) => comment.author === bot && isStatus(comment.body ?? ""));
  return held.reduce((newest, comment) => (newest === null || comment.createdAt >= newest.createdAt ? comment : newest), null);
}

/**
 * The `git log` format every reader of the Release pull request's commits logs with (`releaseCommits`): a commit's
 * hash, parents, author name, committer name and subject, tab-separated, the subject last, since it may hold a tab.
 */
export const COMMITS_FORMAT = "%H%x09%P%x09%an%x09%cn%x09%s";

/** One line of `git log --format=COMMITS_FORMAT`: a commit, its parents, author, committer and subject. */
export function commitLine(line) {
  const [sha = "", parents = "", author = "", committer = "", ...subject] = line.split("\t");
  return { sha, parents: parents.split(" ").filter((parent) => parent !== ""), author, committer, subject: subject.join("\t") };
}

/**
 * Whether `commit` is `bot`'s own, written and committed: release-pr.yml and the push step both commit as the bot. A
 * bot commit someone amended keeps the bot as its author but not as its committer, so it is someone else's.
 */
const byBot = (commit, bot) => commit.author === bot && commit.committer === bot;

const isRelease = (commit, bot) => commit !== undefined && byBot(commit, bot) && commit.subject === RELEASE_SUBJECT && commit.parents.length === 1;

/** Whether `head` is `bot`'s agent commit with `parent` as its one parent. */
const isAgentOn = (head, parent, bot) => byBot(head, bot) && AGENT_SUBJECT.test(head.subject) && head.parents.length === 1 && head.parents[0] === parent?.sha;

/** The Release commit of a branch whose tip is `head` over `parent`: the head itself, the parent under the agent's commit, or null. */
function releaseOf(head, parent, bot) {
  if (isRelease(head, bot)) return head;
  return isAgentOn(head, parent, bot) && isRelease(parent, bot) ? parent : null;
}

/**
 * Which commits the Release pull request's head is, from `git log --first-parent -2 --format=COMMITS_FORMAT <head>`:
 * `{ kind: "release", head, release, watermark }` when the head is `bot`'s Release commit, or `bot`'s agent commit
 * right on top of it (then `release` is the head's parent), each written and committed by `bot`; the watermark is the
 * Release commit's parent, main's tip when release-pr.yml rebuilt the branch. Anything else on top, a person's commit
 * or a bot commit a person amended included, is `{ kind: "foreign", head }`.
 */
export function releaseCommits(log, bot) {
  const [head, parent] = log.split("\n").filter((line) => line !== "").map(commitLine);
  if (head === undefined) throw new Error("the Release pull request's head is not in git log's output");
  const release = releaseOf(head, parent, bot);
  return release === null ? { kind: "foreign", head: head.sha } : { kind: "release", head: head.sha, release: release.sha, watermark: release.parents[0] };
}

/**
 * The pull requests merged in `git log --first-parent --format=%H%x09%s` output. A subject ending in ` (#N)` is the
 * squash merge of pull request N; any other commit is skipped.
 */
export function mergedPullRequests(log) {
  return log.split("\n").flatMap((line) => {
    const [sha, subject = ""] = line.split("\t");
    const merge = subject.match(/^(.*) \(#(\d+)\)$/u);
    return merge ? [{ sha, number: Number(merge[2]), title: merge[1] }] : [];
  });
}

/** Paths that are relevant to release prep though they do not ship with core: release notes, docs, skills and the packs. */
const RELEVANT = [/^packs\//u, /^docs\//u, /^skills\//u, /^plugins\/[^/]+\/skills\//u, /^\.changelog\//u, /^\.changeset\//u, /^(?:context7\.json|README\.md)$/u];

/** Whether a change to `path` can change what release prep checks: it ships with core, or it is a pack, a doc, a skill, or release notes. */
export const relevantPath = (path) => shipsWithCore(path) || RELEVANT.some((pattern) => pattern.test(path));

/**
 * The merged pull requests (`mergedPullRequests`, each with its `head` branch and the `files` its commit changed) a run
 * checks: those that changed a relevant path, less a merge of the Release pull request itself. A fork's head branch
 * is never the Release branch: the CLI passes it as `fork:<name>`.
 */
export const relevantPullRequests = (merged) => merged.filter(({ head, files }) => head !== RELEASE_BRANCH && files.some(relevantPath));

/**
 * What a run with an open Release pull request does: "full" when a dispatch asks (`full`, which wins over `entries`);
 * "needs-full", pushing nothing, when a full pass is due but was not asked for: there is no previous edit set to start
 * from (`previous` false); "entries" when a dispatch asks to check every entry since the stable release again
 * (`entries`), with what an incremental run checks; "incremental" when a relevant pull request merged (`prs`), a
 * previous edit is `stale`, the stable release moved (`stableMoved`: the model checks the lead again), the run starts
 * afresh after a Release pull request merged (`fresh`: the new one's section has no lead yet), or a dispatch names a
 * version being promoted (`promote`, its lead to check); else "reproduce", without a model call.
 */
export function planKind({ full, entries, previous, ...work }) {
  if (full) return "full";
  if (!previous) return "needs-full";
  return entries ? "entries" : routineKind(work);
}

/** A routine run's kind: "incremental" when there is work for the model (`planKind`), else "reproduce". */
const routineKind = ({ stableMoved, prs, stale, fresh = false, promote = "" }) => (prs.length > 0 || stale.length > 0 || stableMoved || fresh || promote !== "" ? "incremental" : "reproduce");

/**
 * `name` (a path, or a package.json key, from the agent's untrusted edit set) as a reason shows it in backticks on one
 * line of the status comment: each control character, backtick, `<` and `>` as `?`, and at most 200 characters.
 */
export function shown(name) {
  const plain = name.replace(/[\u0000-\u001F\u007F-\u009F`<>]/gu, "?");
  return plain.length > 200 ? `${plain.slice(0, 199)}…` : plain;
}

/**
 * The paths release prep may edit: a file named so, or one of a pattern's shape. A package.json is left to
 * `packageJsonRefusal`. Never an entry file in .changelog/ or .changeset/: the Release commit has already moved their
 * entries into the changelogs, so a new one would be released a second time with the next release.
 */
const EDITABLE_PATHS = [
  /(?:^|\/)package\.json$/u,
  /^(?:CHANGELOG\.md|README\.md|context7\.json)$/u,
  /^docs\/.*\.md$/u,
  /^packs\/[^/]+\/(?:CHANGELOG|README)\.md$/u,
  /^skills\/.*\.md$/u,
  /^plugins\/[^/]+\/skills\/.*\.md$/u,
];

/**
 * Whether a path segment says nothing plain of where it lands: empty, `.` or `..`; `.git` in any case, or with the
 * trailing dots and spaces Windows drops; or with a `~` and a digit, a Windows short name that may stand for `.git`.
 */
const unsafeSegment = (segment) => ["", ".", ".."].includes(segment) || /^\.git[. ]*$/iu.test(segment) || /~\d/u.test(segment);

/**
 * Whether `path` leaves its folder or is not plainly one path: an absolute path, an unsafe segment, a control character
 * (a NUL cannot even reach git), a backslash or a colon (a Windows separator, drive or stream), so its shape says
 * nothing of where it lands, and git may refuse it outright.
 */
const escapes = (path) => path.startsWith("/") || /[\u0000-\u001F\u007F\\:]/u.test(path) || path.split("/").some(unsafeSegment);

/**
 * Why release prep may not edit `path`, or null. It edits prose and release data only: the changelogs, the README, docs, context7.json and Markdown under the skills; never what core ships (`SHIPPED_FROM_NOT_SHIPPED`).
 */
export const prepPathRefusal = (path) =>
  !escapes(path) && !SHIPPED_FROM_NOT_SHIPPED.some((shipped) => path.startsWith(shipped)) && EDITABLE_PATHS.some((editable) => editable.test(path))
    ? null
    : `\`${shown(path)}\` is not a path release prep edits (docs/release.md, "Release pull request")`;

/** This repository's URL, in each form npm reads a package.json `repository` in. */
const REPOSITORY_URLS = ["git+https://github.com/neralabs/rerail.git", "https://github.com/neralabs/rerail", "github:neralabs/rerail"];

/** A `repository.directory`: a plain relative path, its segments letters, digits, `.`, `_`, `@` and `-`, never `.` or `..`. */
const plainDirectory = (directory) => typeof directory === "string" && /^[A-Za-z0-9._@-]+(?:\/[A-Za-z0-9._@-]+)*$/u.test(directory) && !directory.split("/").some((segment) => segment === "." || segment === "..");

/** Whether `value` is a JSON object, not an array or null. */
const isObject = (value) => value !== null && typeof value === "object" && !Array.isArray(value);

/** Whether `value` is `{ type: "git", url, directory? }`, its `url` one of REPOSITORY_URLS and its directory plain, with no other key. */
const repositoryObject = (value) =>
  Object.keys(value).every((key) => ["type", "url", "directory"].includes(key)) && value.type === "git" && REPOSITORY_URLS.includes(value.url) && (!Object.hasOwn(value, "directory") || plainDirectory(value.directory));

/** Whether `value` is a `repository` naming this repository: one of REPOSITORY_URLS, or an object with one (repositoryObject). */
const thisRepository = (value) => (typeof value === "string" ? REPOSITORY_URLS.includes(value) : isObject(value) && repositoryObject(value));

/** Whether `value` is a `keywords` npm shows plainly: an array of at most 20 strings of 1 to 50 characters each. */
const plainKeywords = (value) => Array.isArray(value) && value.length <= 20 && value.every((keyword) => typeof keyword === "string" && [...keyword].length >= 1 && [...keyword].length <= 50);

/** The package.json keys release prep may change, each with what it may change to and why anything else is refused. */
const EDITABLE_KEYS = {
  keywords: { allowed: plainKeywords, refusal: "package.json `keywords` must be an array of at most 20 strings of 1 to 50 characters each" },
  repository: { allowed: thisRepository, refusal: "package.json `repository` may change only to this repository, https://github.com/neralabs/rerail, in a form npm reads" },
};

const RULE = '(docs/release.md, "Release pull request")';

/**
 * Why release prep may not change a package.json from `before` to `after` (their texts), or null: it names the first
 * key other than `keywords` and `repository` that differs, one added or removed included; else, of those two, one that
 * changed to what it may not (EDITABLE_KEYS: a `repository` that is not this repository's, `keywords` that are not at
 * most 20 short strings), one removed included. A reason never shows the value, which is the agent's: the status
 * comment is public. A key that did not change is left alone, whatever it holds.
 */
export function packageJsonRefusal(before, after) {
  const [was, now] = [before, after].map((text) => JSON.parse(text));
  // Own keys only: `was.__proto__` would read Object.prototype, and a `__proto__` key added would pass as unchanged.
  const own = (object, name) => (Object.hasOwn(object, name) ? object[name] : undefined);
  const changed = (name) => Object.hasOwn(was, name) !== Object.hasOwn(now, name) || JSON.stringify(own(was, name)) !== JSON.stringify(own(now, name));
  const key = [...new Set([...Object.keys(was), ...Object.keys(now)])].find((name) => !Object.hasOwn(EDITABLE_KEYS, name) && changed(name));
  if (key !== undefined) return `package.json \`${shown(key)}\` is not a key release prep edits ${RULE}`;
  const refused = Object.entries(EDITABLE_KEYS).find(([name, { allowed }]) => changed(name) && !allowed(own(now, name)));
  return refused === undefined ? null : `${refused[1].refusal} ${RULE}`;
}
