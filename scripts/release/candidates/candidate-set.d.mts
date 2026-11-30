// Types for candidate-set.mjs, which is plain JavaScript so release workflows run it without tsx.
export const CORE_PACKAGE: "@neralabs/rerail";

/** What `npm view <name>` gives, narrowed to what a candidate set reads. */
export interface Packument {
  "dist-tags": Record<string, string>;
  versions: Record<string, { peerDependencies?: Record<string, string> }>;
}

export type NpmView = (name: string) => Promise<Packument>;

/** Core's version, each pack's npm package name with its version, and the packs left out with the reason. */
export interface CandidateSet {
  core: string;
  packs: Record<string, string>;
  leftOut: Record<string, string>;
}

export function publishedPackNames(root?: string): string[];
export const npmView: NpmView;
export function resolveCandidateSet(input: { core: string }, view?: NpmView, root?: string): Promise<CandidateSet>;
export function resolveLatestSet(view?: NpmView, root?: string): Promise<CandidateSet>;
export function candidateSetHash(set: Pick<CandidateSet, "core" | "packs">): string;
