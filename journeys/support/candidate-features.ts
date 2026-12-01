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
