#!/usr/bin/env node
// Proves that a run's pack `canary` builds work with the core `canary` build they ship beside (release-canary.yml;
// docs/release.md, "Automatic canary builds"): with that core and the packs installed from npm into <prefix> in one
// `npm install` (the workflow installs them, waiting for npm to serve them), it scans a small repository whose
// .rerail/packs.json lists one of the packs at its exact `canary` version, holding the example one of its rules
// catches, with the `rerail` installed there, which fetches the pack from npm itself. It fails unless the scan fetched
// that pack at that version from npm and reported that rule's finding.
//
// The pack is the first of the run's released packs (`<name>@<version>:canary` each, packs-publish.mjs's `released`)
// whose published pack.json gives a rule that starts on an example it catches, at a path, needing no other file
// (proofExample). A run whose packs have no such rule scans with the first of them and proves only that it ran there
// at that version, with a warning.
//
//   node scripts/release/candidates/canary-proof.mjs --prefix <folder> --released "<name>@<version>:canary ..."
import { execFileSync } from "node:child_process";
import { appendFileSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { parseExpectation } from "../dist-tags.mjs";
import { scanFailure } from "./next-loads.mjs";

/**
 * Core's npm package name, as the repository's package.json gives it: CORE_NAME in ../core.mjs needs semver, and the
 * proof job installs no node_modules.
 */
const CORE_NAME = JSON.parse(readFileSync(new URL("../../../package.json", import.meta.url), "utf8")).name;

/**
 * The rule of a pack's pack.json (parsed) whose example a proof scan writes: the first that starts on (`on` is not
 * false) with a `caught` example at a `path` that needs no other file (`with`), as `{ rule, path, text }`; undefined when
 * the pack has none.
 */
export function proofExample(packJson) {
  for (const rule of packJson.rules ?? []) {
    const caught = rule.examples?.caught;
    if (rule.on === false || typeof caught?.path !== "string" || typeof caught.text !== "string" || (caught.with?.length ?? 0) > 0) continue;
    return { rule: rule.id, path: caught.path, text: caught.text };
  }
  return undefined;
}

/**
 * Why a proof scan's `report` (`rerail.scan/1`) does not prove pack `name` at `version`: no `packs` entry naming it
 * at that version, fetched from npm, or, given a `rule`, no finding of it. Empty when it proves both.
 */
export function proofFailures(report, { name, version, rule }) {
  const failures = [];
  const ran = report.packs?.find((pack) => pack.packageName === name);
  if (ran === undefined) failures.push(`the scan ran no ${name}`);
  else if (ran.version !== version || ran.from !== "npm") failures.push(`the scan ran ${name}@${ran.version} from ${ran.from}, not ${version} from npm`);
  if (rule !== undefined && !(report.violations ?? []).some((violation) => violation.ruleId === rule)) failures.push(`the scan reported no finding of ${rule}`);
  return failures;
}

/** A committed repository whose .rerail/packs.json lists `name` at `version` alone, holding `files` (`{ path, text }`). */
function proofRepository(name, version, files) {
  const repository = mkdtempSync(join(tmpdir(), "rerail-canary-proof-"));
  mkdirSync(join(repository, ".rerail"));
  writeFileSync(join(repository, ".rerail", "packs.json"), `${JSON.stringify({ schema: "rerail.packs/1", packs: [{ id: name, version }] }, null, 2)}\n`);
  for (const { path, text } of files) {
    mkdirSync(dirname(join(repository, path)), { recursive: true });
    writeFileSync(join(repository, path), text);
  }
  const git = (...args) => execFileSync("git", ["-c", "user.name=rerail", "-c", "user.email=rerail@localhost", "-c", "commit.gpgsign=false", ...args], { cwd: repository, stdio: "ignore" });
  git("init", "--quiet");
  git("add", "-A");
  git("commit", "--quiet", "--allow-empty", "-m", "proof");
  return repository;
}

/** `rerail scan --json` of `repository` with the `rerail` in `prefix`, in a Rerail home of its own: the report, parsed. */
function scan(prefix, repository) {
  const home = mkdtempSync(join(tmpdir(), "rerail-canary-proof-home-"));
  try {
    const rerail = join(prefix, "node_modules", ".bin", "rerail");
    const stdout = execFileSync(rerail, ["scan", "--repo", repository, "--scope", "repository", "--no-send", "--json"], {
      encoding: "utf8",
      stdio: ["ignore", "pipe", "pipe"],
      env: { ...process.env, RERAIL_HOME: home },
      maxBuffer: 1 << 26,
    });
    return JSON.parse(stdout);
  } catch (error) {
    if (error instanceof SyntaxError) throw error;
    throw new Error(`rerail scan failed: ${scanFailure(error)}`);
  } finally {
    rmSync(home, { recursive: true, force: true });
  }
}

function main(argv) {
  const { values } = parseArgs({ args: argv, options: { prefix: { type: "string" }, released: { type: "string" } } });
  if (!values.prefix || !values.released) throw new Error("usage: canary-proof.mjs --prefix <folder> --released \"<name>@<version>:canary ...\"");
  const prefix = resolve(values.prefix);
  const released = values.released.split(/\s+/u).filter((entry) => entry !== "").map(parseExpectation);
  if (released.length === 0) throw new Error("no pack canary build to prove");
  const installed = (name, file) => JSON.parse(readFileSync(join(prefix, "node_modules", name, file), "utf8"));
  const candidates = released.map(({ name, version }) => {
    const installedVersion = installed(name, "package.json").version;
    if (installedVersion !== version) throw new Error(`${prefix} holds ${name}@${installedVersion}, not the ${version} this run published`);
    return { name, version, example: proofExample(installed(name, "pack.json")) };
  });
  const chosen = candidates.find(({ example }) => example !== undefined) ?? candidates[0];
  const core = installed(CORE_NAME, "package.json").version;
  const { name, version, example } = chosen;
  if (example === undefined) console.log(`::warning::No pack this run published has a rule that starts on with an example it catches, so the scan proves only that core ${core} runs ${name}@${version}, not a finding`);
  const repository = proofRepository(name, version, example === undefined ? [] : [{ path: example.path, text: example.text }]);
  try {
    const report = scan(prefix, repository);
    const ran = report.packs?.find((pack) => pack.packageName === name);
    console.log(`packs: ${JSON.stringify(report.packs)}`);
    for (const violation of (report.violations ?? []).filter((one) => one.ruleId === example?.rule)) {
      console.log(`finding: ${violation.ruleId} at ${violation.path}:${violation.start?.line}: ${violation.message}`);
    }
    const failures = proofFailures(report, { name, version, rule: example?.rule });
    for (const failure of failures) console.log(`::error title=Canary pair::Core ${core} with ${name}@${version}: ${failure}`);
    if (process.env.GITHUB_STEP_SUMMARY) {
      const line = failures.length > 0
        ? `Core ${core} with \`${name}@${version}\` from npm: ${failures.join("; ")}.`
        : `Core ${core} ran \`${name}@${ran.version}\` from npm${example === undefined ? "" : ` and reported ${example.rule} on ${example.path}`}.`;
      appendFileSync(process.env.GITHUB_STEP_SUMMARY, `${line}\n`);
    }
    return failures.length === 0 ? 0 : 1;
  } finally {
    rmSync(repository, { recursive: true, force: true });
  }
}

function startedOnThisFile() {
  if (process.argv[1] === undefined) return false;
  try {
    return realpathSync(fileURLToPath(import.meta.url)) === realpathSync(process.argv[1]);
  } catch {
    return false;
  }
}

if (startedOnThisFile()) process.exitCode = main(process.argv.slice(2));
