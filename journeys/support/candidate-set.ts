/** The candidate set resolution the release workflows also run; the logic is in scripts/release/candidates/candidate-set.mjs. */
export { candidateSetHash, CORE_PACKAGE, createNpmView, mainPackNames, NOT_ON_NPM, npmErrorCode, npmView, publishedPackNames, remoteCommit, resolveCandidateSet, resolveLatestSet } from "../../scripts/release/candidates/candidate-set.mjs";
export type { CandidateSet, NpmView, PackNames, Packument } from "../../scripts/release/candidates/candidate-set.mjs";
