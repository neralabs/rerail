/**
 * What a journey run tests: `RERAIL_JOURNEY_CORE` names core's published version, or a dist-tag (`next` when unset),
 * and the candidate set is resolved from it once per process, so every journey in a run sees the same versions.
 *
 * A run on a local build (`npm run journeys -- --build <folder>`, run.ts) names the build's index in
 * `RERAIL_JOURNEY_BUILD` and the build's version in `RERAIL_JOURNEY_CORE`: the candidate set is that core with the packs
 * npm has for it, and each sandbox's registry serves the build ({@link journeyBuild}).
 */
import { resolveCandidateSet, type CandidateSet } from "./candidate-set.js";
import { readBuild, type LocalBuild } from "./registry/local-build.js";

let candidate: Promise<CandidateSet> | undefined;

export function journeyCandidate(): Promise<CandidateSet> {
  candidate ??= resolveCandidateSet({ core: process.env.RERAIL_JOURNEY_CORE ?? "next" });
  return candidate;
}

let build: { read: LocalBuild | undefined } | undefined;

/** The local build this run tests, read once per process, or undefined when it tests a version npm has published. */
export function journeyBuild(): LocalBuild | undefined {
  const index = process.env.RERAIL_JOURNEY_BUILD ?? "";
  build ??= { read: index === "" ? undefined : readBuild(index) };
  return build.read;
}
