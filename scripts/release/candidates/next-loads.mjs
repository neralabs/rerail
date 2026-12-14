#!/usr/bin/env node
// Whether the core on npm's `next` tag loads every pack on `next`, as a person on the next channel gets them both
// (next-loads.yml). Each pack this repository publishes is scanned on its own: an empty repository whose
// .rerail/packs.json lists only that pack, at the version `next` points at, scanned by the `rerail` on PATH, which the
// workflow installs from `next`. A scan fails on a pack the core doesn't run (its core range, or a rule the engine
// refuses), saying why, so a failure here names a pack and the core's reason. A pack with no version on `next` has
// never been published there and is only reported.
//
//   node scripts/release/candidates/next-loads.mjs   exits 1 when the core refuses any pack, after reporting every one
import { execFileSync } from "node:child_process";
import { appendFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { NEXT_TAG } from "../dist-tags.mjs";
import { publishedPacks } from "../packs.mjs";

/**
 * The version npm's `tag` of package `name` points at, or undefined when npm has no such package or no such tag on it
 * (a 404). Any other npm failure throws, so a registry outage never passes as "not published".
 */
export function tagVersion(name, tag = NEXT_TAG) {
  try {
    return JSON.parse(execFileSync("npm", ["view", `${name}@${tag}`, "version", "--json"], { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }));
  } catch (error) {
    let code;
    try {
      code = JSON.parse(error.stdout ?? "").error?.code;
    } catch {
      // Not npm's JSON error: thrown below.
    }
    if (code === "E404") return undefined;
    throw error;
  }
}

/**
 * Why the `rerail` on PATH doesn't run pack `name` at `version`, or undefined when it does: a scan of an empty
 * repository whose .rerail/packs.json lists that pack alone.
 */
export function scanRefusal(name, version) {
  const repository = mkdtempSync(join(tmpdir(), "rerail-next-loads-"));
  try {
    mkdirSync(join(repository, ".rerail"));
    writeFileSync(join(repository, ".rerail", "packs.json"), `${JSON.stringify({ schema: "rerail.packs/1", packs: [{ id: name, version }] })}\n`);
    const git = (...args) => execFileSync("git", ["-c", "user.name=rerail", "-c", "user.email=rerail@localhost", "-c", "commit.gpgsign=false", ...args], { cwd: repository, stdio: "ignore" });
    git("init", "--quiet");
    git("add", "-A");
    git("commit", "--quiet", "-m", "packs");
    execFileSync("rerail", ["scan", "--repo", repository, "--scope", "repository", "--no-send", "--json"], {
      encoding: "utf8",
      stdio: ["ignore", "pipe", "pipe"],
      // Cores before 0.2.3 refuse a scan with no session unless the experiment is on.
      env: { ...process.env, RERAIL_EXPERIMENTAL_HEADLESS_SCAN: "1" },
      maxBuffer: 1 << 26,
    });
    return undefined;
  } catch (error) {
    return (error.stderr || error.stdout || error.message).trim().replace(/^rerail: /u, "");
  } finally {
    rmSync(repository, { recursive: true, force: true });
  }
}

/**
 * Each of `packs` (`{ id, name }`) loaded at its `next` version: `{ loaded, refused, unpublished }`, where `refused`
 * holds `{ name, version, reason }`. `versionOf(name)` gives a pack's `next` version or undefined (tagVersion);
 * `refusalOf(name, version)` why the core refuses it, or undefined (scanRefusal).
 */
export function nextLoads(packs, { versionOf = tagVersion, refusalOf = scanRefusal } = {}) {
  const result = { loaded: [], refused: [], unpublished: [] };
  for (const { name } of packs) {
    const version = versionOf(name);
    if (version === undefined) {
      result.unpublished.push(name);
      continue;
    }
    const reason = refusalOf(name, version);
    if (reason === undefined) result.loaded.push(`${name}@${version}`);
    else result.refused.push({ name, version, reason });
  }
  return result;
}

/** The run's report: an error annotation per refused pack, a notice per pack not on `next`, and a short summary. */
export function report(core, { loaded, refused, unpublished }) {
  return [
    ...refused.map(({ name, version, reason }) => `::error title=${name}@${version} doesn't load::Core ${core} on next refuses ${name}@${version} on next: ${reason}`),
    ...unpublished.map((name) => `::notice::${name} has no version on next, so nothing loads it there`),
    `Core ${core} on next loads ${loaded.length} of the ${loaded.length + refused.length} packs on next.`,
  ];
}

function main() {
  const core = execFileSync("rerail", ["--version"], { encoding: "utf8" }).trim().replace(/^rerail /u, "");
  const result = nextLoads(publishedPacks());
  const lines = report(core, result);
  for (const line of lines) console.log(line);
  if (process.env.GITHUB_STEP_SUMMARY) {
    const rows = result.refused.map(({ name, version, reason }) => `- \`${name}@${version}\`: ${reason.split("\n")[0]}`);
    appendFileSync(process.env.GITHUB_STEP_SUMMARY, `${[lines.at(-1), ...rows].join("\n")}\n`);
  }
  if (result.refused.length > 0) process.exit(1);
}

if (import.meta.url === `file://${process.argv[1]}`) main();
