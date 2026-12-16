/**
 * Adding a pack as a person does: `rerail packs add` installs it and, from the first release that has PR 1198, adds it to
 * the repository of the checkout it runs in (docs/rule-packs.md, "Where `add` adds it"). An earlier release only installs
 * it, and its docs have the person add it in the repository next: `PUT /api/repository/attachments`, what the dashboard's
 * Rule packs page does (docs/rule-packs.md, "Using it like the study"). Either way the pack's rules must then be listed.
 */
import { realpathSync } from "node:fs";
import { gt, lt, lte, prerelease, satisfies } from "semver";
import { expect, vi } from "vitest";
import { admitsPreBreakingCore, atOrPastBreakingCore, RERAIL_PACK_CORE_FLOOR } from "../../src/engine/index.js";
import { candidateCoreVersion, FIRST_CORE_ATTACHING_ON_ADD, predatesRelease } from "./candidate-features.js";
import { daemonClient } from "./daemon-client.js";
import type { Sandbox } from "./sandbox.js";

/** Whether core `version` is a release whose `packs add` adds the pack to the repository. */
export function attachesOnAdd(version: string): boolean {
  return !predatesRelease(version, FIRST_CORE_ATTACHING_ON_ADD);
}

/** How long the daemon may take to list a pack's rules after the command that changed them returned. */
const LISTED_WITHIN_MS = 30_000;

/** The ids of the rules `/api/repository/rules` lists for pack `packId`. */
async function listedRules(sandbox: Sandbox, repositoryKey: string, packId: string): Promise<string[]> {
  const { rules } = await daemonClient(sandbox).get<{ rules: Array<{ rule: { id: string }; source: { kind: string; id: string } }> }>("/api/repository/rules", { repository: repositoryKey, checkout: realpathSync(sandbox.repo) });
  return rules.filter((rule) => rule.source.kind === "pack" && rule.source.id === packId).map((rule) => rule.rule.id);
}

/** Runs a command; a journey review step's `typed` is one, which times it. */
type CommandRun = <T>(command: () => Promise<T>) => Promise<T>;
const runAsIs: CommandRun = (command) => command();

/** Waits, as a hook or a test, until pack `packId`'s rules are listed; throws `problem` when they are not in time. */
async function listed(sandbox: Sandbox, repositoryKey: string, packId: string, problem: string): Promise<void> {
  await vi.waitFor(async () => {
    if ((await listedRules(sandbox, repositoryKey, packId)).length === 0) throw new Error(problem);
  }, { timeout: LISTED_WITHIN_MS, interval: 500 });
}

/**
 * Runs `rerail packs add <args>` (in `cwd`, the repository's root by default) as a person, expects it to succeed, and
 * leaves the pack added to the repository with its rules listed: by `packs add` itself from the first release that adds
 * on add, by the explicit attachment before it. Fails, not skips, when a release that should attach does not. `run`
 * wraps the command alone (a journey review step times it), not the wait for the rules; answers what the command printed.
 */
export async function addPack(sandbox: Sandbox, options: { args: string[]; packId: string; repositoryKey: string; cwd?: string; run?: CommandRun }): Promise<string> {
  const run = options.run ?? runAsIs;
  const added = await run(() => sandbox.rerail(["packs", "add", ...options.args], options.cwd === undefined ? {} : { cwd: options.cwd }));
  expect(added.status, `rerail packs add ${options.args.join(" ")}\n${added.stdout}\n${added.stderr}`).toBe(0);
  const seconds = LISTED_WITHIN_MS / 1000;
  if (attachesOnAdd(await candidateCoreVersion(sandbox))) {
    // The daemon picks the change up a moment after the command returns.
    await listed(sandbox, options.repositoryKey, options.packId, `rerail packs add did not add ${options.packId} to the repository, as docs/rule-packs.md says it does: no rule of it in /api/repository/rules after ${seconds} s`);
    return added.stdout;
  }
  // This release's `packs add` only installs the pack. A person adds it in the repository next, as its docs say.
  await daemonClient(sandbox).put("/api/repository/attachments", { repository: options.repositoryKey, checkout: realpathSync(sandbox.repo), add: [{ sourceKind: "pack", sourceId: options.packId }] });
  await listed(sandbox, options.repositoryKey, options.packId, `${options.packId} was attached, but none of its rules is in /api/repository/rules after ${seconds} s`);
  return added.stdout;
}

/**
 * The newest stable release among `versions` older than `version` whose peer range on core accepts `core` and is not
 * rejected by `RERAIL_PACK_CORE_FLOOR` (pre-0.3.0 packs are intentionally refused on 0.3.0+ cores).
 */
export async function compatibleEarlierRelease(
  versions: readonly string[],
  version: string,
  core: string,
  peerRangeOf: (release: string) => Promise<string | undefined>,
): Promise<string | undefined> {
  const earlier = versions.filter((each) => prerelease(each) === null && lt(each, version)).sort((a, b) => (gt(a, b) ? -1 : 1));
  const breakingCore = atOrPastBreakingCore(core);
  for (const each of earlier) {
    const range = (await peerRangeOf(each)) ?? "*";
    if (!satisfies(core, range, { includePrerelease: true })) continue;
    if (breakingCore && admitsPreBreakingCore(range)) continue;
    return each;
  }
  return undefined;
}

/**
 * Whether no published pack in `packs` can yet have an earlier release compatible with `core`: `core` is at or past
 * `RERAIL_PACK_CORE_FLOOR` (0.3.0) and every pack in `packs` is still at or below that breaking floor.
 */
export function awaitingPostBreakingPackRelease(core: string, packs: Record<string, string>): boolean {
  const versions = Object.values(packs);
  return atOrPastBreakingCore(core) && versions.length > 0 && versions.every((version) => lte(version, RERAIL_PACK_CORE_FLOOR));
}
