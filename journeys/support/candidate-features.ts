/**
 * What a candidate does by its core version. A journey decides which behaviour to expect from the version alone, never
 * by probing for the behaviour, so a release that loses it fails instead of being skipped. Each feature names the first
 * core release that has it; a prerelease of that release is older.
 */
import { lt } from "semver";
import type { Sandbox } from "./sandbox.js";

/** Whether core `version` is older than `first`; a prerelease of `first` is older. */
export function predatesRelease(version: string, first: string): boolean {
  return lt(version, first);
}

/** The core version of the candidate installed in the sandbox (`rerail version` prints `rerail <version>`). */
export async function candidateCoreVersion(sandbox: Pick<Sandbox, "rerail">): Promise<string> {
  const printed = await sandbox.rerail(["version"]);
  const version = /^rerail (\S+)/u.exec(printed.stdout.trim())?.[1];
  if (printed.status !== 0 || version === undefined) throw new Error(`rerail version printed ${JSON.stringify(printed.stdout.trim())} (exit ${printed.status})\n${printed.stderr}`);
  return version;
}

/**
 * The first core release whose engine ships in its own npm packages, one per system and processor, which core pins as
 * optional dependencies (PR #1009, 9574674c5f; v0.2.0 lacks it, and 0.2.0 never reached npm). An older core bundles
 * every system's engine in its own `native/` folder.
 */
export const FIRST_CORE_WITH_ENGINE_PACKAGES = "0.2.1";

/** The first core release whose rule draft takes a `title` (PR #879, 1ec0f0b01e, first tagged in v0.2.0); an older one rejects the key. */
export const FIRST_CORE_WITH_RULE_TITLE = "0.2.0";

// TODO(PR 1174): set to the first core release that contains 6b2fc78906 (PR #1174, #1157) once one is tagged.
/**
 * The first core release whose upgrade of a database from 0.1.4 or earlier survives one damaged scan request or audit:
 * it leaves the damaged row out and names it, where an older release stops every open of the database.
 */
export const FIRST_CORE_SURVIVING_DAMAGED_UPGRADE_ROWS = "0.2.3";

// TODO(PR 1045): set to the first core release that contains 31b8c5d4e5 (PR #1045) once one is tagged.
/** The first core release with `GET /api/rule-packs/published`, the packs Add rule packs offers; an older core answers 404. */
export const FIRST_CORE_WITH_PUBLISHED_PACKS = "0.2.3";
