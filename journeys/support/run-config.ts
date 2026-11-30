/**
 * What a journey run tests: `RERAIL_JOURNEY_CORE` names core's published version, or a dist-tag (`next` when unset),
 * and the candidate set is resolved from it once per process, so every journey in a run sees the same versions.
 */
import { resolveCandidateSet, type CandidateSet } from "./candidate-set.js";

let candidate: Promise<CandidateSet> | undefined;

export function journeyCandidate(): Promise<CandidateSet> {
  candidate ??= resolveCandidateSet({ core: process.env.RERAIL_JOURNEY_CORE ?? "next" });
  return candidate;
}
