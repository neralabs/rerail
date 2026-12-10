#!/usr/bin/env node
// Which pack versions a promotion points `latest` at (promotionRequest, releasedRequest and planPromotions in
// packs.mjs). Packs publish under `next`, and a release run then starts a promotion of exactly what it published:
// $RELEASED, as the publish job names it, whatever `main` holds by the time it is approved, less any pack held at its
// `latest` (put back on purpose). Run by hand with no pack id, every published pack whose package.json version is
// released (its `<name>@<version>` tag exists) and is not `latest` yet, less any held. With an id, that pack alone, at
// the version given or else its package.json one; naming an older version holds the pack there. Writes `promote` (a
// JSON list for packs-promote.mjs) and `journeys` (whether the release journeys must pass first: unless every promotion
// puts a pack back at or below its `latest`) to $GITHUB_OUTPUT and a table to $GITHUB_STEP_SUMMARY when they are set, so the run
// shows what the promote job will move before anyone approves it. Whether the core on `latest` loads each pack, and
// whether a newer version reached `latest` meanwhile, the promote job checks once approved (promotePacks).
//
// Exits non-zero, after writing both, when a named version was never released or a pack's dist-tags could not be
// read: the others are still listed and promoted.
//
// The packs are restricted, so reading their dist-tags needs an npm login, or NODE_AUTH_TOKEN with a read token.
//
//   [RELEASED="<name>@<version>[:<dist-tag>] ..."] node scripts/release/packs-promote-plan.mjs [<id> [<version>]]
//   (an empty argument is no value; RELEASED leaves no room for an id; GH_REPO or the checkout's remote names the
//   repository)
import { appendFileSync } from "node:fs";
import { readDistTags } from "./dist-tags.mjs";
import { HOLD_TAG, planPromotions, promotionOutputs, promotionRequest, publishedPacks, releasedRequest, releaseTag, releaseTags } from "./packs.mjs";

// The workflow passes every input, empty when not given: read them by position.
const [id, version] = process.argv.slice(2, 4).map((argument) => (argument === "" ? undefined : argument));
const fromRelease = (process.env.RELEASED ?? "").trim();
if (fromRelease !== "" && (id !== undefined || version !== undefined)) throw new Error("released names the versions to promote: leave pack and version empty");
const request = fromRelease === "" ? promotionRequest(publishedPacks(), id, version) : releasedRequest(publishedPacks(), fromRelease);
const tags = releaseTags();
const released = request.packs.filter((pack) => tags.includes(releaseTag(pack.name, pack.version)));
const distTags = await readDistTags(released.map((pack) => pack.name));
const plan = planPromotions(request.packs, tags, (name) => distTags.get(name) ?? null, { named: request.named });

const note = (pack) => (pack.hold ? `put back; held here (\`${HOLD_TAG}\`)` : pack.release ? `releases its hold at ${distTags.get(pack.name)?.[HOLD_TAG]}` : "");
for (const pack of plan.promote) console.log(`promote ${pack.id} ${pack.latest ?? "(none)"} -> ${pack.version} ${note(pack)}`.trimEnd());
for (const pack of plan.held) console.log(`held ${pack.id} at ${pack.latest}: not promoted`);
for (const pack of plan.unreleased) {
  // A named version that was never released is a mistake to report; the sweep just has nothing to do for it.
  console.log(`::${request.named ? "error" : "warning"} title=Not released::${pack.id} ${pack.version} has no release tag, so it is not promoted.`);
}
for (const pack of plan.unreadable) console.log(`::error title=Not read::${pack.name}'s dist-tags could not be read from npm, so it is not promoted.`);
if (plan.promote.length === 0) console.log("Nothing to promote.");

if (process.env.GITHUB_STEP_SUMMARY !== undefined) {
  const lines = plan.promote.length === 0
    ? ["Nothing to promote."]
    : ["The promote job points `latest` at these versions:", "", "| Pack | `latest` now | Promoted to | |", "|---|---|---|---|",
      ...plan.promote.map((pack) => `| ${pack.name} | ${pack.latest ?? "none"} | ${pack.version} | ${note(pack)} |`)];
  if (plan.held.length > 0) {
    lines.push("", `Held where someone put them back, so not promoted (run with that pack's id to promote it): ${plan.held.map((pack) => `${pack.id} at ${pack.latest}`).join(", ")}.`);
  }
  if (plan.unreleased.length > 0) lines.push("", `Not released, so not promoted: ${plan.unreleased.map((pack) => `${pack.id} ${pack.version}`).join(", ")}.`);
  if (plan.unreadable.length > 0) lines.push("", `Could not be read from npm, so not promoted: ${plan.unreadable.map((pack) => pack.id).join(", ")}.`);
  appendFileSync(process.env.GITHUB_STEP_SUMMARY, `${lines.join("\n")}\n`);
}
// A sweep's pack is checked for a hold again once approved: someone can put it back while the promotion waits.
const promotions = plan.promote.map(({ id: packId, version: packVersion, hold, putBack }) => ({ id: packId, version: packVersion, hold, putBack, sweep: !request.named }));
if (process.env.GITHUB_OUTPUT !== undefined) appendFileSync(process.env.GITHUB_OUTPUT, promotionOutputs(promotions));
if (plan.unreadable.length > 0 || (request.named && plan.unreleased.length > 0)) process.exitCode = 1;
