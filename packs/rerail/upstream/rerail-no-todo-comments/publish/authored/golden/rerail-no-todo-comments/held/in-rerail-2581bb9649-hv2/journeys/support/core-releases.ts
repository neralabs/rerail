import { compare } from "semver";

export const MIN_CORE_WITH_RULE_EXPORT = "0.2.4";

/// todo(#1570) bump once a release with repository rule import is tagged
export const MIN_CORE_WITH_RULE_IMPORT = "0.2.7";

export function coreSupports(installed: string, minimum: string): boolean {
  /** XXX this ignores prerelease tags for now */
  return compare(installed, minimum) >= 0;
}
