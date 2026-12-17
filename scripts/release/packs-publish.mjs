#!/usr/bin/env node
// Publishes the tarballs packs-pack.ts wrote to <dir>, each public and under the channel RELEASE_CHANNEL names: `next`
// when unset, as a pack release does (release-packs.yml), each version tagged already by packs-tag.mjs, where it waits
// for a person to promote it to `latest` (packs-promote.mjs; docs/release.md, "Promoting"); or `canary`, as
// release-canary.yml publishes a build of `main` (`<version>-canary.<N>`, untagged, never promoted). It waits on
// nothing npm does after a publish: the workflow's dist-tag check reads the result back. Any failed run can be
// run again, with the same tarballs or fresh ones: a version already on the registry is not published again
// (releasePacks in packs.mjs). A version older than its pack's `latest`, or than the channel's own tag (an old run run
// again after a newer version shipped), is not published, since the channel would trail `latest` or move back; nor is
// one whose publish npm fails. Either way the others go on, `released` names what did publish, and the run fails naming
// each one left out.
//
// In the release workflow npm authenticates through trusted publishing (`npm dist-tag` over it needs npm 11.21.0 or
// newer) and publishes with `--provenance` (failing when npm cannot attach an attestation). By hand (a pack's first
// publish), npm uses your login and publishes without provenance, which only CI can generate. Writes `released` (each
// `<name>@<version>:<dist-tag>` it released, space-separated, for dist-tags-check.mjs) to $GITHUB_OUTPUT when it is
// set.
//
//   [RELEASE_CHANNEL=next|canary] node scripts/release/packs-publish.mjs <dir>
import { spawnSync } from "node:child_process";
import { appendFileSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { readDistTagsOrNone } from "./dist-tags.mjs";
import { PUBLISH_TAG, REGISTRY, releasePacks, releaseTag } from "./packs.mjs";

/**
 * Runs npm publish for one tarball; whether it succeeded, and its error output. stdin and stdout stay the terminal:
 * npm asks for a 2FA code or browser approval only when both are one. Its `npm error` lines, the publish conflict
 * included, go to stderr, which is captured and shown when npm exits.
 */
function publish(path, distTag) {
  const provenance = process.env.GITHUB_ACTIONS === "true" ? ["--provenance"] : [];
  const run = spawnSync("npm", ["publish", path, "--registry", REGISTRY, "--access", "public", "--tag", distTag, ...provenance], { stdio: ["inherit", "inherit", "pipe"], encoding: "utf8" });
  process.stderr.write(run.stderr ?? "");
  if (run.error !== undefined) throw run.error;
  return { ok: run.status === 0, output: run.stderr };
}

const [directory] = process.argv.slice(2);
if (directory === undefined) throw new Error("usage: packs-publish.mjs <dir written by packs-pack.ts>");
const out = resolve(directory);
const manifest = JSON.parse(readFileSync(join(out, "manifest.json"), "utf8"));
const channel = process.env.RELEASE_CHANNEL || PUBLISH_TAG;

const { released, superseded, failed } = await releasePacks(
  manifest,
  {
    publish: (file, distTag) => publish(join(out, file), distTag),
    readDistTags: readDistTagsOrNone,
    log: (line) => console.log(line),
  },
  channel,
);
if (process.env.GITHUB_OUTPUT !== undefined) {
  appendFileSync(process.env.GITHUB_OUTPUT, `released=${released.map(({ name, version, distTag }) => `${name}@${version}:${distTag}`).join(" ")}\n`);
}
for (const { name, version, why } of superseded) {
  console.log(`::error title=Superseded::${releaseTag(name, version)} was not published: ${why}.`);
}
for (const { name, version } of failed) {
  console.log(`::error title=Publish failed::npm publish ${releaseTag(name, version)} failed; run this job again to publish it (what did publish is named in released).`);
}
if (superseded.length > 0 || failed.length > 0) process.exitCode = 1;
