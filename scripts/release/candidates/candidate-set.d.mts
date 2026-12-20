// Types for candidate-set.mjs, which is plain JavaScript so release workflows run it without tsx.
export const CORE_PACKAGE: "@neralabs/rerail";

/** Exact published metadata from the public registry, including canary build provenance. */
export function readPublishedManifest(name: string, version: string): Promise<unknown>;

/** What `npm view <name>` gives, narrowed to what a candidate set reads. */
export interface Packument {
  "dist-tags": Record<string, string>;
  versions: Record<string, { peerDependencies?: Record<string, string> }>;
}

/** What npm has of a package; undefined when npm has no such package (it was never published). */
export type NpmView = (name: string) => Promise<Packument | undefined>;
/** The npm names of the published packs, sorted. */
export type PackNames = () => Promise<string[]>;

/** Why a pack npm has never published is left out of a set. */
export const NOT_ON_NPM: "not on npm yet";

/** Core's version, each pack's npm package name with its version, and the packs left out with the reason. */
export interface CandidateSet {
  core: string;
  packs: Record<string, string>;
  leftOut: Record<string, string>;
}

export function publishedPackNames(root?: string): string[];
export function remoteCommit(root: string, ref: string, git?: (cwd: string, args: string[]) => Promise<string>): Promise<string>;
export function mainPackNames(root?: string, git?: (cwd: string, args: string[]) => Promise<string>): Promise<string[]>;
export function npmErrorCode(stdout: unknown): string | undefined;
export function createNpmView(exec: (file: string, args: string[], options: object) => Promise<{ stdout: string }>): NpmView;
export const npmView: NpmView;
/** As `createNpmView`, with every stable version npm has of the package and no dist-tags. */
export function createNpmVersionsView(exec: (file: string, args: string[], options: object) => Promise<{ stdout: string }>): NpmView;
export const npmVersionsView: NpmView;
/** The channels a candidate set takes its packs from. */
export const CANDIDATE_CHANNELS: readonly ["next", "canary"];
/** Core at `input.core` and each pack at its version on `input.channel` (`next` when not given). */
export function resolveCandidateSet(input: { core: string; channel?: string }, view?: NpmView, packNames?: PackNames): Promise<CandidateSet>;
export function resolveLatestSet(view?: NpmView, packNames?: PackNames): Promise<CandidateSet>;
/** The set an older core runs: each pack at its newest stable version whose peer range admits `core`. */
export function resolveSetFittingCore(core: string, view?: NpmView, packNames?: PackNames): Promise<CandidateSet>;
/** The rolling window of older stable core releases to test upgrades from, plus `floor` when older than the window. */
export function resolveRollingUpgradeCores(input: { latest: string; count: number; floor: string }, view?: NpmView): Promise<string[]>;
export function candidateSetHash(set: Pick<CandidateSet, "core" | "packs">): string;
