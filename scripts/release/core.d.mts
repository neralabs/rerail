// Types of core.mjs's core-range exports, for conformance/pack-validation.ts and scripts/release/packs-pack.ts.
export const CORE_NAME: "@neralabs/rerail";
export const HELD_OFF_SINCE: string;
export const LANGUAGE_SINCE: ReadonlyMap<string, string>;
export const RULE_KEY_SINCE: ReadonlyMap<string, string>;
export function heldOffRules(packJson: unknown): string[];
export const RERAIL_DOCUMENTS_SINCE: string;
export function rerailRules(packJson: unknown): string[];
export const RERAIL_RULE_FEATURES_SINCE: string;
export function statedCore(packageJson: unknown): string | undefined;
export function shippedLanguages(directory: string): string[];
export function shippedRuleKeys(directory: string): string[];
export const DIMENSIONS_SINCE: string;
export function dimensionedRules(packJson: unknown): string[];
export const PACK_FIELD_SINCE: ReadonlyMap<string, string>;
export function packFieldsUsed(packJson: unknown): string[];
export const TAG_SINCE: ReadonlyMap<string, string>;
export function shippedTags(directory: string, since?: ReadonlyMap<string, string>): string[];
export function coreFloor(heldOff: readonly string[], languages: readonly string[], ruleKeys: readonly string[], rerail: readonly string[], dimensioned: readonly string[], fields: readonly string[], tags?: readonly string[], stated?: string): string | undefined;
export function admitsRefusingCore(range: string, floor: string | undefined, coreVersion: string): boolean;
export function coreBeforeFloor(coreVersion: string, floor: string | undefined): boolean;
export function isOpenRange(range: string): boolean;
export const FIRST_CHECKING_CORE: string;
export function releasedCoreVersions(published: readonly string[]): string[];
export interface PackToCheck {
  directory: string;
  listed: number;
  rules: Record<string, unknown>;
}
export const PACK_LOADER: string;
export function packToCheck(directory: string): PackToCheck;
export function publishedPacksToCheck(packs: readonly { id: string; private?: boolean }[], root: string): Record<string, PackToCheck>;
export function releasedCoreRefusals(packs: Record<string, PackToCheck>): Record<string, Record<string, string[]>>;
export function acceptedFloor(
  versions: readonly string[],
  refusedBy: (version: string) => readonly string[],
  coreVersion: string,
): { floor: string | undefined; refusals: { version: string; rules: readonly string[] }[] };
export function newerFloor(a: string | undefined, b: string | undefined): string | undefined;
export function packRuleDocuments(directory: string): Record<string, unknown>;
export function coreRefusals(version: string, packs: Record<string, PackToCheck>): Record<string, string[]>;
export function admittedCores(range: string, published: readonly string[]): string[];
export function unpublishedFloorRefusal(
  range: string,
  published: readonly string[],
  context: { coreVersion: string; commit: string; tagCommitOf: (version: string) => string | undefined },
): string | null;
export function packedPackRefusals(
  folder: string,
  context: { commit: string; coreVersion: string; published?: readonly string[]; tagCommitOf?: (version: string) => string | undefined },
): string[];
export function packedCoreRefusals(folder: string, coreVersion: string): string[];
export function raisedCoreRange(floor: string): string;
export function canaryCoreRange(range: string, core: string): string;
// The installer plugins' pins of core's version, for the release journeys (journeys/agent/skills.journey.ts).
export const PLUGIN_PINS: string[];
export function setPluginVersion(text: string, version: string): string;
// The Rust file whose `CURRENT` is the engine's `.rerail` version (decision 0798), for the `.engine` tests.
export const RUST_ENGINE_VERSION_FILE: string;
/** The paths among `changed` that change what core ships, apart from the Release pull request's write of `version`. */
export function coreChangesBesideVersion(changed: string[], read: (side: "base" | "head", path: string) => string, version: string): string[];
