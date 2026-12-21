/**
 * What a journey run tests: `RERAIL_JOURNEY_CORE` names core's published version, or a dist-tag (`next` when unset),
 * and the candidate set is resolved from it once per process, so every journey in a run sees the same versions.
 *
 * A run on a local build (`npm run journeys -- --build <folder>`, run.ts) names the build's index in
 * `RERAIL_JOURNEY_BUILD` and the build's version in `RERAIL_JOURNEY_CORE`: the candidate set is that core with the packs
 * npm has for it, and each sandbox's registry serves the build ({@link journeyBuild}).
 *
 * `RERAIL_JOURNEY_CHANNEL` names the channel the set takes each pack from ({@link journeyChannel}): `next` when unset,
 * or `canary` for a canary build's set, each pack at the version a consumer on `canary` installs (release-canary.yml).
 */
import { CANDIDATE_CHANNELS, resolveCandidateSet, type CandidateSet } from "./candidate-set.js";
import { readBuild, type LocalBuild } from "./registry/local-build.js";

let candidate: Promise<CandidateSet> | undefined;

/** The channel the candidate set takes its packs from, and a person on it updates with: `next` or `canary`. */
export function journeyChannel(): (typeof CANDIDATE_CHANNELS)[number] {
  const channel = process.env.RERAIL_JOURNEY_CHANNEL || "next";
  const known = CANDIDATE_CHANNELS.find((one) => one === channel);
  if (known === undefined) throw new Error(`RERAIL_JOURNEY_CHANNEL names ${CANDIDATE_CHANNELS.join(" or ")}, not ${channel}`);
  return known;
}

export function journeyCandidate(): Promise<CandidateSet> {
  candidate ??= resolveCandidateSet({ core: process.env.RERAIL_JOURNEY_CORE ?? "next", channel: journeyChannel() });
  return candidate;
}

let build: { read: LocalBuild | undefined } | undefined;

/** The local build this run tests, read once per process, or undefined when it tests a version npm has published. */
export function journeyBuild(): LocalBuild | undefined {
  const index = process.env.RERAIL_JOURNEY_BUILD ?? "";
  build ??= { read: index === "" ? undefined : readBuild(index) };
  return build.read;
}
