#!/usr/bin/env node
// Whether the core on npm's `next` tag loads every pack on `next`, as a person on the next channel gets them both
// (next-loads.yml). Each pack this repository publishes is scanned on its own: an empty repository whose
// .rerail/packs.json lists only that pack, at the version `next` points at, scanned by the `rerail` on PATH, which the
// workflow installs from `next`. A scan fails on a pack the core doesn't run (its core range, or a rule the engine
// refuses), saying why, so a failure here names a pack and the core's reason. Versions come from the registry's
// dist-tags endpoint, which sees a publish at once (readDistTagsOrNone). A pack with no version on `next` has never been
// published there, and one npm doesn't serve yet was published minutes ago: both are only noted.
//
//   node scripts/release/candidates/next-loads.mjs   exits 1 when the core refuses any pack, after reporting every one
import { execFileSync } from "node:child_process";
import { appendFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { NEXT_TAG, readDistTagsOrNone, readPublishedManifestOrNone } from "../dist-tags.mjs";
import { publishedPacks } from "../packs.mjs";

/** The version `next` points at for `name`, or undefined when it has none (never published there). */
const nextVersion = async (name) => (await readDistTagsOrNone(name))[NEXT_TAG];

/** Whether npm serves `name`'s `version` yet: a publish can take minutes to reach the registry's package documents. */
const served = async (name, version) => (await readPublishedManifestOrNone(name, version)) !== null;

/** An empty repository, committed, whose .rerail/packs.json lists `name` at `version` alone. Throws when it can't be made. */
function repositoryListing(name, version) {
  const repository = mkdtempSync(join(tmpdir(), "rerail-next-loads-"));
  mkdirSync(join(repository, ".rerail"));
  writeFileSync(join(repository, ".rerail", "packs.json"), `${JSON.stringify({ schema: "rerail.packs/1", packs: [{ id: name, version }] })}\n`);
  const git = (...args) => execFileSync("git", ["-c", "user.name=rerail", "-c", "user.email=rerail@localhost", "-c", "commit.gpgsign=false", ...args], { cwd: repository, stdio: "ignore" });
  git("init", "--quiet");
  git("add", "-A");
  git("commit", "--quiet", "-m", "packs");
  return repository;
}

/**
 * Why a failed `rerail scan --json` failed: its report's failures when it printed one (a scan that completes as
 * failed prints the report on stdout and may say nothing on stderr), else what it wrote to stderr.
 */
export function scanFailure({ stdout = "", stderr = "", message = "" }) {
  try {
    const failures = JSON.parse(stdout).failures?.map((failure) => failure.message).filter(Boolean) ?? [];
    if (failures.length > 0) return failures.join("; ");
  } catch {
    // No report on stdout: stderr says why.
  }
  return (stderr || message).trim().replace(/^rerail: /u, "");
}

/**
 * Why the `rerail` on PATH doesn't run pack `name` at `version`, or undefined when it does: a scan of an empty
 * repository whose .rerail/packs.json lists that pack alone. A repository that can't be made throws.
 */
export function scanRefusal(name, version) {
  const repository = repositoryListing(name, version);
  try {
    execFileSync("rerail", ["scan", "--repo", repository, "--scope", "repository", "--no-send", "--json"], {
      encoding: "utf8",
      stdio: ["ignore", "pipe", "pipe"],
      // Cores before 0.2.3 refuse a scan with no session unless the experiment is on.
      env: { ...process.env, RERAIL_EXPERIMENTAL_HEADLESS_SCAN: "1" },
      maxBuffer: 1 << 26,
    });
    return undefined;
  } catch (error) {
    return scanFailure(error);
  } finally {
    rmSync(repository, { recursive: true, force: true });
  }
}

/**
 * Each of `packs` (`{ name }`) loaded at its `next` version: `{ loaded, refused, unpublished, notServed }`, where
 * `refused` holds `{ name, version, reason }` and `notServed` `name@version`. `versionOf(name)` resolves a pack's `next`
 * version or undefined; `isServed(name, version)` whether npm serves it yet; `refusalOf(name, version)` why the core
 * refuses it, or undefined (scanRefusal).
 */
export async function nextLoads(packs, { versionOf = nextVersion, isServed = served, refusalOf = scanRefusal } = {}) {
  const result = { loaded: [], refused: [], unpublished: [], notServed: [] };
  for (const { name } of packs) {
    const version = await versionOf(name);
    if (version === undefined) {
      result.unpublished.push(name);
    } else if (!(await isServed(name, version))) {
      result.notServed.push(`${name}@${version}`);
    } else {
      const reason = refusalOf(name, version);
      if (reason === undefined) result.loaded.push(`${name}@${version}`);
      else result.refused.push({ name, version, reason });
    }
  }
  return result;
}

/** A workflow command's data, `%`, CR and LF escaped, so a reason stays one annotation and starts no command. */
const commandData = (text) => text.replace(/%/gu, "%25").replace(/\r/gu, "%0D").replace(/\n/gu, "%0A");

/** The run's report: an error annotation per refused pack, a notice per pack not checked, and a short summary. */
export function report(core, { loaded, refused, unpublished, notServed }) {
  return [
    ...refused.map(({ name, version, reason }) => `::error title=${name}@${version} doesn't load::${commandData(`Core ${core} on next refuses ${name}@${version} on next: ${reason}`)}`),
    ...unpublished.map((name) => `::notice::${name} has no version on next, so nothing loads it there`),
    ...notServed.map((pack) => `::notice::${pack} is on next but npm doesn't serve it yet, so the next run checks it`),
    `Core ${core} on next loads ${loaded.length} of the ${loaded.length + refused.length} packs on next it checked.`,
  ];
}

async function main() {
  const core = execFileSync("rerail", ["--version"], { encoding: "utf8" }).trim().replace(/^rerail /u, "");
  const result = await nextLoads(publishedPacks());
  const lines = report(core, result);
  for (const line of lines) console.log(line);
  if (process.env.GITHUB_STEP_SUMMARY) {
    const rows = result.refused.map(({ name, version, reason }) => `- \`${name}@${version}\`: ${reason.split("\n")[0]}`);
    appendFileSync(process.env.GITHUB_STEP_SUMMARY, `${[lines.at(-1), ...rows].join("\n")}\n`);
  }
  if (result.refused.length > 0) process.exitCode = 1;
}

if (process.argv[1] !== undefined && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) await main();
