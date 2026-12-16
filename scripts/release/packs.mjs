// Shared by the pack release scripts in this directory (docs/pack-format.md, "Versioning and release"). Each
// released pack version is marked by the git tag `<npm name>@<version>`, changesets' own tag form, and is released
// once it is tagged and on npm. The tag comes first and npm after, so a release never waits on npm; a version tagged
// but not on npm is planned again by every later run (planPacks), so any re-run or the next push publishes it, which
// npm's refusal to publish over a version it has makes safe.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual } from "node:util";
import { CANARY_TAG, compareVersions, isCanaryBuildVersion, NEXT_TAG, parseExpectation, publishRefusal, raiseNext } from "./dist-tags.mjs";
import { changeType, changeTypeRefusal, releaseNoteEntry } from "./release-notes.mjs";

export const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
export const PACKS = join(ROOT, "packs");
export const REGISTRY = "https://registry.npmjs.org";
/**
 * Every pack version is published under `next`, where it waits for a person to promote it to `latest`, which set-up
 * and `rerail packs add` fetch on the default update channel (promotePacks; docs/release.md, "Promoting").
 */
export const PUBLISH_TAG = NEXT_TAG;
/**
 * The channels a pack is published under: `next` by a release (release-packs.yml), `canary` by a build of `main`
 * (release-canary.yml), which takes only a `<version>-canary.<N>` version. Neither ever moves `latest`.
 */
export const PACK_CHANNELS = [PUBLISH_TAG, CANARY_TAG];

/** The git tag that marks `name`'s `version` as released. */
export const releaseTag = (name, version) => `${name}@${version}`;

/** `gh api` against this repository (`GH_REPO`, else the checkout's remote), its output as text. */
const ghApi = (args) => execFileSync("gh", ["api", ...args], { cwd: ROOT, encoding: "utf8" });

/** Every pack release tag on GitHub, without `refs/tags/`. */
export const releaseTags = () =>
  ghApi(["--paginate", "repos/{owner}/{repo}/git/matching-refs/tags/@neralabs/rerail-pack-", "--jq", ".[].ref"])
    .split("\n")
    .filter((ref) => ref !== "")
    .map((ref) => ref.replace(/^refs\/tags\//u, ""));

/** Creates release tag `tag` at commit `sha` on GitHub. */
export const createReleaseTag = (tag, sha) => ghApi(["repos/{owner}/{repo}/git/refs", "-f", `ref=refs/tags/${tag}`, "-f", `sha=${sha}`, "--silent"]);

/** Fails unless commit `sha` is on GitHub and gh can read the repository: a tag can only name a pushed commit. */
export function assertCommitOnGitHub(sha) {
  try {
    ghApi([`repos/{owner}/{repo}/commits/${sha}`, "--silent"]);
  } catch {
    throw new Error(`commit ${sha} is not on GitHub, or gh cannot read the repository: push it, and run gh auth login with write access`);
  }
}

/**
 * Whether npm publish's output says the registry already has this version: published, or staged by an earlier
 * publish while npm still validates it (E409 "Cannot publish over previously staged version"), which a re-run while
 * the version is not served yet meets.
 */
export const alreadyOnRegistry = (output) => /cannot publish over (the )?previously (published|staged) versions?|EPUBLISHCONFLICT/iu.test(output);

/**
 * Tags each `{ name, version }` of a packs-pack.ts manifest `<name>@<version>` with `steps.tag(tag)`, before anything
 * is published, skipping a tag in `tags` (one that exists already), so a re-run tags only what the first run did not.
 * Returns every entry as `{ name, version, distTag }`, the dist-tag it is published under (PUBLISH_TAG), for its
 * GitHub Release, which a re-run rewrites.
 */
export function tagPacks(manifest, tags, steps) {
  const existing = new Set(tags);
  return manifest.map(({ name, version }) => {
    const tag = releaseTag(name, version);
    if (existing.has(tag)) {
      steps.log(`${tag} is tagged already`);
    } else {
      steps.tag(tag);
      steps.log(`tagged ${tag}`);
    }
    return { name, version, distTag: PUBLISH_TAG };
  });
}

/**
 * Publishes each `{ name, version, file }` of a packs-pack.ts manifest, waiting on nothing npm does after a publish, so
 * any failed run can be run again: a version the registry already has is not published again, only taken through the
 * steps after the publish. Each is published under `channel` and nothing else moves. Under `next` (PUBLISH_TAG, a
 * release, tagged already by tagPacks), `latest` waits for the promotion, so a pack put back and held there stays held.
 * Under `canary` (a build of `main`, release-canary.yml), only a `<version>-canary.<N>` version is published, so a
 * canary run never puts a release's version on npm. A version publishRefusal (in dist-tags.mjs) refuses is
 * `superseded` and left unpublished, and the rest go on: one older than `latest`, which no channel may trail, older
 * than `next` under `next`, or older than `canary` under `canary`, which an old run run again after a newer version
 * shipped would move back. A publish npm fails is `failed`, and the rest go on too, so what did publish is still named
 * in `released`, read back and proved, and a run of the job again publishes only what failed. `steps` does the I/O:
 * `publish(file, distTag)` returns `{ ok, output }`, and `readDistTags(name)` resolves to the pack's dist-tags (`{}`
 * when it has none). Returns `{ released, superseded, failed }`: each `{ name, version, distTag }` this run released,
 * each `{ name, version, why }` it left unpublished, and each `{ name, version }` npm failed to publish. Throws on a
 * channel that is not one of PACK_CHANNELS.
 */
export async function releasePacks(manifest, steps, channel = PUBLISH_TAG) {
  if (!PACK_CHANNELS.includes(channel)) throw new Error(`packs are published under ${PACK_CHANNELS.join(" or ")}, not ${channel}`);
  const released = [];
  const superseded = [];
  const failed = [];
  for (const { name, version, file } of manifest) {
    const spec = releaseTag(name, version);
    const why =
      channel === CANARY_TAG && !isCanaryBuildVersion(version)
        ? `${version} is not a ${CANARY_TAG} build's version (<version>-${CANARY_TAG}.<N>), so it is never published under ${CANARY_TAG}`
        : publishRefusal(version, channel, await steps.readDistTags(name));
    if (why !== null) {
      steps.log(`${spec} is not published: ${why}`);
      superseded.push({ name, version, why });
      continue;
    }
    const published = steps.publish(file, channel);
    if (!published.ok && !alreadyOnRegistry(published.output)) {
      steps.log(`npm publish ${spec} failed`);
      failed.push({ name, version });
      continue;
    }
    if (!published.ok) steps.log(`${spec} is already on the registry; not published again`);
    steps.log(`released ${spec} under ${channel}`);
    released.push({ name, version, distTag: channel });
  }
  return { released, superseded, failed };
}

/**
 * Whether a pack's parsed package.json says `"private": true`: a pack never published, which the release steps, the
 * generated pack list and the conformance gate leave out (docs/pack-format.md, "package.json"). `private` is a boolean
 * or absent, as `rulePackPackageSchema` (src/engine/catalog/rule-packs.ts) has it; any other value throws, naming
 * `where`, rather than being read as a published pack. The one reading of the flag: the release scripts run on plain
 * Node, so this lives here, and the TypeScript checks import it.
 */
export function isPrivatePack(manifest, where = "package.json") {
  const value = typeof manifest === "object" && manifest !== null ? manifest.private : undefined;
  if (value === undefined || typeof value === "boolean") return value === true;
  throw new TypeError(`${where}: "private" must be true or false, not ${JSON.stringify(value)}`);
}

/**
 * Every pack under `packsDirectory`: `{ id, name, version, private }`, sorted by id. A pack whose package.json says
 * `"private": true` is never published; release steps take `publishedPacks()` instead.
 */
export function listPacks(packsDirectory = PACKS) {
  return readdirSync(packsDirectory, { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .map((entry) => {
      const path = join(packsDirectory, entry.name, "package.json");
      const manifest = JSON.parse(readFileSync(path, "utf8"));
      return { id: entry.name, name: manifest.name, version: manifest.version, private: isPrivatePack(manifest, path) };
    })
    .sort((a, b) => (a.id < b.id ? -1 : a.id > b.id ? 1 : 0));
}

/** Every pack under `packsDirectory` that is published: not `"private": true`. */
export function publishedPacks(packsDirectory = PACKS) {
  return listPacks(packsDirectory).filter((pack) => !pack.private);
}

/** Every pending changeset in `directory`: `{ file, text }`, sorted by file name. */
export function readChangesets(directory = join(ROOT, ".changeset")) {
  return readdirSync(directory)
    .filter((file) => file.endsWith(".md") && file !== "README.md")
    .sort()
    .map((file) => ({ file, text: readFileSync(join(directory, file), "utf8") }));
}

/** A changeset's summary: its text after the front matter, trimmed, which becomes the pack's changelog entry. */
export const changesetSummary = (text) => text.replace(/^---\r?\n(?:[\s\S]*?\r?\n)?---/u, "").trim();

/** Each package a changeset's front matter names, with its bump: `{ name, bump }`. */
export function changesetEntries(text) {
  const front = /^---\r?\n([\s\S]*?)\r?\n---/u.exec(text)?.[1] ?? "";
  return front
    .split(/\r?\n/u)
    .map((line) => /^\s*["']?([^"':]+)["']?\s*:\s*(patch|minor|major)\s*$/u.exec(line))
    .filter((entry) => entry !== null)
    .map(([, name, bump]) => ({ name, bump }));
}

/** Why the changeset `file` can't go under a heading of a pack's release notes, or null: its name gives no type. */
export const changesetTypeRefusal = (file) => changeTypeRefusal(file, ".changeset/README.md");

/** The change types whose notes are about one rule, which a summary opens with (changesetRuleRefusal). */
const RULE_LED_TYPES = ["Added", "Removed", "Fixed"];

/** Why a note of `type` about rule `id` doesn't fit what `names`' packs ship (changesetRuleRefusal), or null. */
function ruleShippedRefusal(type, id, names, ruleIds) {
  if (type === "Removed") {
    const still = names.filter((name) => ruleIds(name).has(id));
    return still.length === 0 ? null : `says \`${id}\` was removed, but ${still.join(" and ")} still ships it`;
  }
  const without = names.filter((name) => !ruleIds(name).has(id));
  return without.length === 0 ? null : `opens with \`${id}\`, which ${without.join(" and ")} does not ship`;
}

/**
 * Why the changeset `{ file, text }` is not grounded in a rule, or null. A non-empty summary under Added, Removed or Fixed
 * opens with one rule's id in backticks: `ruleIds(name)` is what pack `name` ships now, which names the rule for Added
 * and Fixed and must not for Removed. An empty summary has no note to ground, and other types need no rule.
 */
export function changesetRuleRefusal({ file, text }, ruleIds) {
  const type = changeType(file);
  const summary = changesetSummary(text);
  if (!RULE_LED_TYPES.includes(type) || summary === "") return null;
  const id = /^`([^`\s]+)`/u.exec(summary)?.[1];
  if (id === undefined) return `opens with no rule id: a note under ${type} starts with the one rule it is about, in backticks; a change to no one rule is \`changed-\``;
  return ruleShippedRefusal(type, id, changesetEntries(text).map(({ name }) => name), ruleIds);
}

/**
 * What the `changesets` (readChangesets) say to the people who upgrade `name`, in order, for its release notes:
 * `{ type, entry }` each, leaving out those that do not name it and those with an empty summary.
 */
export function changesetNotes(changesets, name) {
  return changesets
    .filter(({ text }) => changesetEntries(text).some((entry) => entry.name === name) && changesetSummary(text) !== "")
    .map(({ file, text }) => ({ type: changeType(file), entry: releaseNoteEntry(changesetSummary(text)) }));
}

/**
 * What the pending `changesets` bump by a major on a pack below 1.0.0: `changeset version` would release it as 1.0.0,
 * which declares the pack stable, a step taken on purpose and not by a changeset. A minor, 0.1.x to 0.2.0, is how a
 * pack below 1.0.0 moves to the newer Rerail line it needs (docs/pack-format.md, "Versioning and release").
 */
export function changesetBumpFailures(changesets, packs) {
  const versions = new Map(packs.map((pack) => [pack.name, pack.version]));
  const failures = [];
  for (const { file, text } of changesets) {
    for (const { name, bump } of changesetEntries(text)) {
      const version = versions.get(name);
      if (version === undefined || bump !== "major" || !version.startsWith("0.")) continue;
      failures.push(`${file}: ${name} is ${version}, below 1.0.0, so a major bump would release it as 1.0.0: use minor or patch`);
    }
  }
  return failures;
}

/**
 * Each pending changeset naming a private pack. Changesets never version a private pack, so a changeset naming only
 * private packs stays pending for ever, and one naming a private pack beside a published one makes `changeset version`
 * fail ("mixed changeset").
 */
export function privateChangesetFailures(changesets, packs) {
  const privateNames = new Set(packs.filter((pack) => pack.private).map((pack) => pack.name));
  return changesets.flatMap(({ file, text }) =>
    changesetEntries(text)
      .filter(({ name }) => privateNames.has(name))
      .map(({ name }) => `${file}: ${name} is private and never released, so no changeset names it`),
  );
}

/**
 * Whether a pack's package.json changed what installing the pack gives, from its text `before` (undefined: the file is
 * new) to `after`. `publishConfig` only steers `npm publish`, so a change to it alone needs no release.
 */
export function manifestChanged(before, after) {
  if (before === undefined) return true;
  const { publishConfig: _before, ...was } = JSON.parse(before);
  const { publishConfig: _after, ...is } = JSON.parse(after);
  return !isDeepStrictEqual(was, is);
}

/**
 * The paths of `changed` (a diff's, under `packs/`) that change what a release ships: each but a pack's package.json
 * whose only change is publishConfig (manifestChanged). `before(path)` and `after(path)` give the file's text on each
 * side of the diff, undefined where it is absent; a package.json deleted with its pack stays a change.
 */
export function releasableChanges(changed, before, after) {
  return changed.filter((path) => {
    if (!/^packs\/[^/]+\/package\.json$/u.test(path)) return true;
    const is = after(path);
    return is === undefined || manifestChanged(before(path), is);
  });
}

/**
 * The paths of `changed` (releasableChanges's) that pack `{ id, files }` publishes, relative to its folder: its
 * `package.json` and what its `files` list (a file, or everything under a directory). Its expected findings, candidates
 * and `CHANGELOG.md` are not published.
 */
export function publishedChanges(changed, { id, files }) {
  const prefix = `packs/${id}/`;
  return changed
    .filter((path) => path.startsWith(prefix))
    .map((path) => path.slice(prefix.length))
    .filter((path) => path === "package.json" || files.some((entry) => path === entry || path.startsWith(`${entry}/`)));
}

/**
 * Each pack a pull request changes what it publishes of (publishedChanges), with no changeset of that pull request
 * naming it; changing what a pack does not publish needs no changeset. `changed` lists the pull request's changed paths
 * (old and new paths of a rename both, releasableChanges's), `changesets` the changesets it adds or edits, and `packs`
 * each pack's `{ id, name, files, private }`. A private pack (judged on its package.json after the change) is never
 * published and needs no changeset.
 */
export function missingChangesets(changed, changesets, packs) {
  const named = new Set(changesets.flatMap(({ text }) => changesetEntries(text).map((entry) => entry.name)));
  const failures = [];
  for (const { id, name, files, private: isPrivate } of packs) {
    if (isPrivate === true) continue;
    const prefix = `packs/${id}/`;
    const published = publishedChanges(changed, { id, files });
    if (published.length === 0 || named.has(name)) continue;
    const shown = published.slice(0, 3).map((path) => `${prefix}${path}`).join(", ");
    failures.push(`${name}: ${shown}${published.length > 3 ? ` and ${published.length - 3} more` : ""} changed, and no changeset names it`);
  }
  return failures;
}

/**
 * Whether npm has `version`, given the package's `distTags` and its published `versions` (each null when npm could not
 * give them), or null when that can't be told. A dist-tag pointing at the version settles it at once: `npm dist-tag
 * ls` sees a publish straight away, where the version list (`npm view`) can lag it by minutes.
 */
export function onRegistry(version, distTags, versions) {
  if (distTags !== null && Object.values(distTags).includes(version)) return true;
  if (distTags === null || versions === null) return null;
  return versions.includes(version);
}

/**
 * Which packs a release run tags and publishes, given the git tags that exist and `npmHas(name, version)` (whether npm
 * has it, null when that could not be read). A pack whose version is tagged and on npm is released. One tagged but not
 * on npm (a run whose publish failed or was never approved) is published again, `unpublished`; tagging and publishing
 * are both safe to repeat, so any later run, a re-run of any of its jobs or the next push, finishes it. One npm could
 * not be read for is `unreadable`, and the plan fails rather than call it released. A pack with no tag at all has
 * never been published, and its first publish is made by hand (trusted publishing can only be configured for a
 * package that exists): it is `first`, not `publish`.
 */
export function planPacks(packs, tags, npmHas) {
  const existing = new Set(tags);
  const plan = { publish: [], first: [], unpublished: [], unreadable: [] };
  for (const pack of packs) {
    if (!tags.some((tag) => tag.startsWith(`${pack.name}@`))) {
      plan.first.push(pack.id);
      continue;
    }
    if (!existing.has(releaseTag(pack.name, pack.version))) {
      plan.publish.push(pack.id);
      continue;
    }
    const has = npmHas(pack.name, pack.version);
    if (has === null) {
      plan.unreadable.push(pack.id);
    } else if (!has) {
      plan.publish.push(pack.id);
      plan.unpublished.push(pack.id);
    }
  }
  return plan;
}

/** The dist-tag that holds a pack at a version put back on purpose, so a promotion sweep leaves it there. */
export const HOLD_TAG = "held";

/**
 * What one promotion run was asked for. With no `id`, every pack at its package.json version: the sweep. With one,
 * that pack alone, at `version` or else its package.json one. package.json holds the newest released version, so
 * naming another puts an older one back on purpose: a `hold`. Throws on an unknown id, or a version without an id.
 */
export function promotionRequest(packs, id, version) {
  if (id === undefined) {
    if (version !== undefined) throw new Error(`version ${version} needs the pack it is for`);
    return { packs, named: false };
  }
  const pack = packs.find((candidate) => candidate.id === id);
  if (pack === undefined) throw new Error(`${id} is not a pack under packs/`);
  const wanted = version ?? pack.version;
  return { packs: [{ ...pack, version: wanted, hold: wanted !== pack.version }], named: true };
}

/**
 * What a release run's promotion asks for: exactly the versions it published, `released` as the run names them
 * (`<name>@<version>:<dist-tag> ...`, packs-publish.mjs), whatever `main` holds by the time it is approved, none of them
 * a hold. A sweep (named false), so a pack held where someone put it back stays held. Throws on a package that is no
 * published pack.
 */
export function releasedRequest(packs, released) {
  const request = released.split(/\s+/u).filter((entry) => entry !== "").map((entry) => {
    const { name, version } = parseExpectation(entry);
    const pack = packs.find((candidate) => candidate.name === name);
    if (pack === undefined) throw new Error(`${name} is not a published pack under packs/`);
    return { ...pack, version, hold: false };
  });
  return { packs: request, named: false };
}

/**
 * Why core `coreLatest` can't load a pack whose core range is `range` (its `peerDependencies["@neralabs/rerail"]`,
 * undefined when it names none), or null when it can. Only one lower bound, `>=<version>`, is read: the form the
 * release writes (raisedCoreRange in core.mjs) and every pack uses, read without semver, which the promote job does
 * not install.
 */
export function coreRangeProblem(range, coreLatest) {
  if (range === undefined) return "it names no core range, so whether the core on latest loads it is unknown";
  const floor = /^>=\s*(\S+)$/u.exec(range.trim())?.[1];
  if (floor === undefined) return `its core range ${range} is not one lower bound (>=<version>), so the promote can't check it`;
  return compareVersions(coreLatest, floor) < 0 ? `it needs core ${range}, and latest is ${coreLatest}: promote core first, then run this again` : null;
}

/**
 * Whether a promotion to `version` puts the pack back: a hold at or below its `latest` (at it, the hold moves nothing).
 * Only that needs no release journeys pass (journeys.yml); a hold at a newer version moves `latest` forward like any
 * promotion.
 */
const isPutBack = (hold, version, latest) => hold && latest !== null && compareVersions(version, latest) <= 0;

/**
 * Which packs a promotion moves to `latest`, given the release tags and `distTagsOf(name)`: the pack's `latest` and
 * `held` dist-tags (absent when npm has none), or null when npm could not be read. A pack is promoted when its
 * version is released (its tag exists) and is not `latest` already; one without its tag is `unreleased`. A sweep
 * leaves out a pack held at its `latest` (put back on purpose); naming that pack promotes it. A promotion that is
 * not itself a hold releases any hold the pack has (`release`). Whether the core on `latest` loads a pack, and
 * whether a newer version reached `latest` meanwhile, are checked when the promotion runs (promotePacks), after its
 * approval, not here.
 */
export function planPromotions(packs, tags, distTagsOf, { named = false } = {}) {
  const existing = new Set(tags);
  const plan = { promote: [], unreleased: [], held: [], unreadable: [] };
  for (const pack of packs) {
    if (!existing.has(releaseTag(pack.name, pack.version))) {
      plan.unreleased.push(pack);
      continue;
    }
    const distTags = distTagsOf(pack.name);
    if (distTags === null) {
      plan.unreadable.push(pack);
      continue;
    }
    const latest = distTags.latest ?? null;
    const held = distTags[HOLD_TAG] ?? null;
    const hold = pack.hold === true;
    if (!named && held !== null && held === latest) {
      plan.held.push({ ...pack, latest });
      continue;
    }
    if (latest === pack.version && held === (hold ? pack.version : null)) continue;
    plan.promote.push({ ...pack, latest, hold, putBack: isPutBack(hold, pack.version, latest), release: !hold && held !== null });
  }
  return plan;
}

/**
 * The promote-plan job's outputs for `promotions` (each `{ id, version, hold, putBack, sweep }`): `promote`, the list
 * packs-promote.mjs moves, empty for none; and `journeys`, whether the release journeys must run and pass first, which
 * is so unless every promotion is a put-back to a version at or below the pack's `latest`.
 */
export function promotionOutputs(promotions) {
  const journeys = promotions.some((promotion) => promotion.putBack !== true);
  return `promote=${promotions.length === 0 ? "" : JSON.stringify(promotions)}\njourneys=${journeys}\n`;
}

/** Whether a sweep's pack is held where someone put it back (its `held` dist-tag is its `latest`), as `distTags` say. */
const heldBySweep = ({ sweep = false }, distTags) => sweep && distTags[HOLD_TAG] !== undefined && distTags[HOLD_TAG] === distTags.latest;

/** Throws when `latest` is at a newer version than `version`: an older release's promotion approved after a newer one's. */
function assertNotSuperseded(version, latest) {
  if (latest !== undefined && compareVersions(version, latest) < 0) throw new Error(`latest is ${latest}, newer, so this release is superseded`);
}

/**
 * Throws when the core on `latest` can't load `name`'s `version` (coreRangeProblem). The version's range is read first,
 * then core's `latest` (`coreLatest()`, read once for the run), so a failed core read is always awaited at once and
 * reported as this pack's failure.
 */
async function assertCoreLoads({ name, version }, steps, coreLatest) {
  const range = await steps.readCoreRange(name, version);
  const problem = coreRangeProblem(range, await coreLatest());
  if (problem !== null) throw new Error(problem);
}

/**
 * What approving `promotion` does, read as it runs, which can be days after its plan: `{ held }` for a sweep's pack held
 * where someone put it back meanwhile, which it leaves alone, or `{ release }`, whether its `held` dist-tag is removed.
 * A hold is never refused; any other promotion throws when superseded or when the core on `latest` can't load it.
 */
async function approvedPromotion(promotion, steps, coreLatest) {
  if (promotion.hold === true) return { release: false };
  const distTags = await steps.readDistTags(promotion.name);
  if (heldBySweep(promotion, distTags)) return { held: distTags[HOLD_TAG] };
  assertNotSuperseded(promotion.version, distTags.latest);
  await assertCoreLoads(promotion, steps, coreLatest);
  return { release: distTags[HOLD_TAG] !== undefined };
}

/** Moves `latest` (and `held`) for `promotion`, raises a trailing `next`, and logs what moved. */
async function movePromotion({ name, version, hold = false }, release, steps) {
  steps.promote(name, version);
  if (hold) steps.hold(name, version);
  if (release) steps.release(name);
  const done = [hold ? `held there (${HOLD_TAG})` : "", release ? `${HOLD_TAG} released` : ""].filter((part) => part !== "");
  steps.log(`promoted ${releaseTag(name, version)} to latest${done.map((part) => `, ${part}`).join("")}`);
  steps.log(await raiseNext(name, version, steps));
}

/** `read()`, called once and its promise reused. */
function once(read) {
  let result;
  return () => (result ??= read());
}

/**
 * Points `latest` at each `{ name, version, hold, sweep }` in `promotions`, refusing a version this repository never
 * released (no tag). A `hold` also sets the `held` dist-tag there. Anything else is checked as it runs, after its
 * approval, which can come days after its plan (approvedPromotion): a sweep's pack someone put back and held meanwhile
 * is left alone and listed as `held`; one whose `latest` is already newer, or that the core on `latest` can't load,
 * fails; and a promotion past a hold removes the `held` dist-tag. Then `next` is pointed at the version too unless it
 * is already at a newer one (raiseNext in dist-tags.mjs), so `next` never trails `latest`; a put-back to an older
 * version leaves it where it is. One failure does not stop the others. Returns `{ promoted, held, failures }`, so the
 * run reports them all and can be run again. `steps.promote(name, version)`, `steps.hold(name, version)`,
 * `steps.release(name)` and `steps.distTag(name, version, tag)` throw on failure; `steps.readNext(name)` resolves to
 * `next` or null, `steps.readDistTags(name)` to the pack's dist-tags (`{}` for none), `steps.readCoreRange(name,
 * version)` to the published version's core range (undefined when it names none), and `steps.readCoreLatest()` to
 * core's `latest`, read once and only when a promotion needs it.
 */
export async function promotePacks(promotions, tags, steps) {
  const existing = new Set(tags);
  const coreLatest = once(steps.readCoreLatest);
  const result = { promoted: [], held: [], failures: [] };
  for (const promotion of promotions) {
    const { name, version } = promotion;
    try {
      if (!existing.has(releaseTag(name, version))) throw new Error("it was never released from this repository (no such git tag)");
      const approved = await approvedPromotion(promotion, steps, coreLatest);
      if (approved.held !== undefined) {
        steps.log(`left ${releaseTag(name, version)} unpromoted: ${name} is held at ${approved.held}, put back on purpose`);
        result.held.push({ name, version, at: approved.held });
        continue;
      }
      await movePromotion(promotion, approved.release, steps);
      result.promoted.push({ name, version });
    } catch (error) {
      result.failures.push(`${releaseTag(name, version)}: ${error instanceof Error ? error.message : String(error)}`);
    }
  }
  return result;
}

/**
 * `package-lock.json` with each pack workspace's recorded version set to its package.json's, and nothing else
 * changed: `changeset version` bumps the packs but leaves the lockfile behind.
 */
export function syncPackLockfile(lock, packs) {
  const packages = { ...lock.packages };
  for (const { id, version } of packs) {
    const key = `packs/${id}`;
    if (packages[key] === undefined) throw new Error(`package-lock.json has no ${key}; run npm install`);
    if (packages[key].version !== version) packages[key] = { ...packages[key], version };
  }
  return { ...lock, packages };
}

/**
 * What a vitest JSON report of the pack validation (test/engine/catalog/packs.test.ts and packs-rerail/)
 * says against publishing `ids`: each pack's tests ran, none failed, and at least `checkCount` checks passed (a filter
 * matching nothing would otherwise pass).
 */
export function gateFailures(report, ids, checkCount) {
  const results = report.testResults.flatMap((file) => file.assertionResults);
  const failures = [];
  for (const id of ids) {
    const own = results.filter((result) => result.ancestorTitles[0] === `pack ${id}`);
    for (const result of own) if (result.status === "failed") failures.push(`${id}: ${result.title} failed`);
    const checks = own.filter((result) => result.status === "passed" && result.title.startsWith("check ")).length;
    if (checks < checkCount) failures.push(`${id}: ${checks} of ${checkCount} pack checks passed`);
  }
  return failures;
}

/**
 * The pack ids a command line names, every one a published pack directory; `--all` names every published pack. A
 * private pack is never packed for npm.
 */
export function packIds(args, packs = listPacks()) {
  if (args.includes("--all")) return packs.filter((pack) => !pack.private).map((pack) => pack.id);
  const privateIds = args.filter((id) => packs.some((pack) => pack.id === id && pack.private));
  if (privateIds.length > 0) throw new Error(`private, never packed for npm: ${privateIds.join(", ")}`);
  const known = new Set(packs.map((pack) => pack.id));
  const unknown = args.filter((id) => !known.has(id));
  if (unknown.length > 0) throw new Error(`not a pack under packs/: ${unknown.join(", ")}`);
  return args;
}

/**
 * Gathers the tarballs of the release workflow's validate jobs, downloaded into `parts` as one `packed-<id>` folder each
 * (packs-pack.ts's tarball and one-entry manifest.json), into the one folder `out` the tag and publish jobs read: the
 * tarball of each pack `ids` names, the plan's, and one manifest.json in that order. Reads only the planned packs'
 * folders, since a run's artifacts outlive its attempts: re-running every job after a partial publish plans fewer
 * packs, and the earlier attempt's folders of the others are downloaded too. Throws unless each planned pack's folder
 * holds its own manifest and tarball.
 */
export function collectTarballs(parts, out, ...ids) {
  const collected = ids.map((id) => packedEntry(join(parts, `packed-${id}`), id));
  mkdirSync(out, { recursive: true });
  for (const { folder, entry } of collected) {
    copyFileSync(join(folder, entry.file), join(out, entry.file));
    console.log(`collected ${entry.name}@${entry.version}`);
  }
  writeFileSync(join(out, "manifest.json"), `${JSON.stringify(collected.map(({ entry }) => entry), null, 2)}\n`);
}

/** The manifest entry of pack `id` in its validate job's `folder`; throws unless the folder holds that pack alone. */
function packedEntry(folder, id) {
  const manifestPath = join(folder, "manifest.json");
  if (!existsSync(manifestPath)) throw new Error(`${id} was planned but not packed: no ${manifestPath}`);
  const manifest = JSON.parse(readFileSync(manifestPath, "utf8"));
  if (manifest.length !== 1 || manifest[0].id !== id) throw new Error(`${folder} holds ${manifest.map((entry) => entry.id).join(", ") || "no pack"}, not ${id} alone`);
  if (!existsSync(join(folder, manifest[0].file))) throw new Error(`${id}: its manifest names ${manifest[0].file}, which ${folder} does not hold`);
  return { folder, entry: manifest[0] };
}

const sha256 = (path) => createHash("sha256").update(readFileSync(path)).digest("hex");

/**
 * The sha256 of each file in `folder` by name: the pack job's `rule-packs` folder, its tarballs and the manifest.json
 * packs-tag.mjs and packs-publish.mjs read. The pack job records it as its output before any released core runs, and
 * each job that reads the folder back checks it with checkDigests first: any job in a run can replace the run's
 * artifacts, but only the pack job sets its outputs. Throws on anything in the folder but a file.
 */
export function folderDigests(folder) {
  return Object.fromEntries(
    readdirSync(folder, { withFileTypes: true })
      .sort((a, b) => (a.name < b.name ? -1 : 1))
      .map((entry) => {
        if (!entry.isFile()) throw new Error(`${join(folder, entry.name)} is not a file`);
        return [entry.name, sha256(join(folder, entry.name))];
      }),
  );
}

/**
 * Throws unless `folder` holds exactly the files `pinned` names, each with its sha256: `pinned` is folderDigests's JSON
 * as the pack job recorded it. Names every file that differs, was not packed or is missing. An empty or unreadable
 * `pinned` throws too, so a lost job output stops the job instead of passing it.
 */
export function checkDigests(folder, pinned) {
  let digests;
  try {
    digests = JSON.parse(pinned);
  } catch {
    digests = null;
  }
  if (digests === null || typeof digests !== "object" || Array.isArray(digests) || Object.keys(digests).length === 0) {
    throw new Error(`no digests from the pack job to check ${folder} against`);
  }
  const found = readdirSync(folder, { withFileTypes: true });
  const problems = found.flatMap((entry) => {
    if (!Object.hasOwn(digests, entry.name)) return [`${entry.name} was not packed by the pack job`];
    return entry.isFile() && sha256(join(folder, entry.name)) === digests[entry.name] ? [] : [`${entry.name} is not the file the pack job packed`];
  });
  const names = new Set(found.map((entry) => entry.name));
  for (const name of Object.keys(digests)) if (!names.has(name)) problems.push(`${name} is missing`);
  if (problems.length > 0) {
    throw new Error(
      `${folder} is not what the pack job packed: ${problems.join("; ")}. A job of this run replaced it: find out which ` +
        "before releasing. Then re-run all jobs, never the pack job alone, which would record artifacts that job could have replaced",
    );
  }
}
