// The rules the release-prep run decides by (docs/release.md, "Release-prep pull request"): the watermark in the prep
// pull request's description, the merged pull requests since it, whether a run has work, and the paths and package.json
// keys the agent may edit. Pure and without dependencies, so the plan and push steps call it before `npm ci`.
import { SHIPPED_FROM_NOT_SHIPPED } from "../core-paths.mjs";

/** The branch the draft release-prep pull request is kept on. */
export const PREP_BRANCH = "release-prep/main";

/** The branch the Release pull request is kept on (release-version.mjs). */
export const RELEASE_BRANCH = "changeset-release/main";

const WATERMARK = /<!-- release-prep-through: ([0-9a-f]{40}) -->/u;

/** The commit on main a prep pull request description says its checks run through, or null with no marker. */
export const readWatermark = (body) => body.match(WATERMARK)?.[1] ?? null;

/** `body` with its watermark marker set to `sha`: replaced where it is, appended where it is not. */
export function withWatermark(body, sha) {
  const marker = `<!-- release-prep-through: ${sha} -->`;
  return WATERMARK.test(body) ? body.replace(WATERMARK, () => marker) : `${body}\n\n${marker}`;
}

const STABLE_MARK = /<!-- release-prep-stable: ([^ ]+) -->/u;

/** The stable core version a prep pull request description says the last run saw, or null with no marker. */
export const readStableMark = (body) => body.match(STABLE_MARK)?.[1] ?? null;

/** `body` with its stable marker set to `version`: replaced where it is, appended where it is not. */
export function withStableMark(body, version) {
  const marker = `<!-- release-prep-stable: ${version} -->`;
  return STABLE_MARK.test(body) ? body.replace(STABLE_MARK, () => marker) : `${body}\n\n${marker}`;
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

/**
 * What a run does: "full" when asked (`full`) or when the stable release moved (`stableMoved`), "incremental" when a
 * pull request other than the prep and Release pull requests merged (`merged`, each with its head branch), else "skip".
 */
export function runKind({ merged, full, stableMoved }) {
  if (full || stableMoved) return "full";
  return merged.some(({ head }) => head !== PREP_BRANCH && head !== RELEASE_BRANCH) ? "incremental" : "skip";
}

/** The paths release prep may edit: a file named so, or one of a pattern's shape. A package.json is left to `packageJsonRefusal`. */
const EDITABLE_PATHS = [
  /(?:^|\/)package\.json$/u,
  /^(?:CHANGELOG\.md|README\.md|context7\.json)$/u,
  /^(?:\.changelog|\.changeset)\/[^/]+\.md$/u,
  /^docs\/.*\.md$/u,
  /^packs\/[^/]+\/(?:CHANGELOG|README)\.md$/u,
  /^skills\/.*\.md$/u,
  /^plugins\/[^/]+\/skills\/.*\.md$/u,
];

/** Whether `path` leaves its folder (a `..` segment, or an absolute path), so its shape says nothing of where it lands. */
const escapes = (path) => path.startsWith("/") || path.split("/").includes("..");

/**
 * Why release prep may not edit `path`, or null. It edits prose and release data only: changelogs and their entries,
 * the README, docs, context7.json and Markdown under the skills; never what core ships (`SHIPPED_FROM_NOT_SHIPPED`).
 */
export const prepPathRefusal = (path) =>
  !escapes(path) && !SHIPPED_FROM_NOT_SHIPPED.some((shipped) => path.startsWith(shipped)) && EDITABLE_PATHS.some((editable) => editable.test(path))
    ? null
    : `\`${path}\` is not a path release prep edits (docs/release.md, "Release-prep pull request")`;

/** The package.json keys release prep may change. */
const EDITABLE_KEYS = ["keywords", "repository"];

/**
 * Why release prep may not change a package.json from `before` to `after` (their texts), or null: it names the first
 * key other than `keywords` and `repository` that differs, one added or removed included.
 */
export function packageJsonRefusal(before, after) {
  const [was, now] = [before, after].map((text) => Object.fromEntries(Object.entries(JSON.parse(text)).filter(([key]) => !EDITABLE_KEYS.includes(key))));
  const key = [...new Set([...Object.keys(was), ...Object.keys(now)])].find((name) => JSON.stringify(was[name]) !== JSON.stringify(now[name]));
  return key === undefined ? null : `package.json \`${key}\` is not a key release prep edits (docs/release.md, "Release-prep pull request")`;
}

/** The title of the release-prep pull request for core `version`. */
export const prepTitle = (version) => `Release prep: ${version}`;
