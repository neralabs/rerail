#!/usr/bin/env node
// Parses and dispatches multi-repo downstream consumer workflows for `release-canary.yml`.
//
//   parse
//     Reads `CANARY_DISPATCH_TARGETS` (comma- or newline-separated `<repo>/<workflow.yml>` entries), validates and
//     deduplicates targets and repositories preserving first-seen order, writes `repos=<csv>` and `count=<n>` to
//     `$GITHUB_OUTPUT` (when set), and prints JSON `{ repos, targets }` to stdout when at least one target is present.
//
//   dispatch
//     Reads `CANARY_DISPATCH_TARGETS`, `GITHUB_REPOSITORY_OWNER`, and `VERSION`, validates every input, and dispatches
//     every target via `gh api` (continuing through failures so one broken consumer never starves another).
import { execFileSync } from "node:child_process";
import { appendFileSync, realpathSync } from "node:fs";
import { fileURLToPath } from "node:url";

const TARGET_PATTERN = /^[A-Za-z0-9._-]+\/[A-Za-z0-9._-]+\.ya?ml$/u;
const OWNER_PATTERN = /^[A-Za-z0-9._-]+$/u;
const VERSION_PATTERN = /^\d+\.\d+\.\d+(?:-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$/u;

const USAGE = [
  "usage: node scripts/release/candidates/canary-dispatch.mjs <parse|dispatch>",
].join("\n");

function validateTargetSpec(spec) {
  if (
    typeof spec !== "string"
    || !TARGET_PATTERN.test(spec)
    || spec.includes("..")
    || spec.startsWith("./")
  ) {
    throw new Error(`Invalid CANARY_DISPATCH_TARGETS entry "${spec}": expected "<repo>/<workflow.yml>"`);
  }
  const [repo, workflow] = spec.split("/");
  return { repo, workflow, spec };
}

/**
 * Parses comma- and/or newline-separated `<repo>/<workflow.yml>` dispatch targets, validates each entry strictly,
 * and deduplicates both targets and repository names while preserving first-seen order.
 */
export function parseCanaryDispatchTargets(raw) {
  if (raw === null || raw === undefined) return { repos: [], targets: [] };
  if (typeof raw !== "string") {
    throw new Error("CANARY_DISPATCH_TARGETS must be a string");
  }

  const seenTargets = new Set();
  const seenRepos = new Set();
  const targets = [];
  const repos = [];

  for (const piece of raw.split(/[\r\n,]+/u)) {
    const entry = piece.trim();
    if (entry === "") continue;
    const target = validateTargetSpec(entry);
    if (seenTargets.has(target.spec)) continue;
    seenTargets.add(target.spec);
    targets.push(target);
    if (!seenRepos.has(target.repo)) {
      seenRepos.add(target.repo);
      repos.push(target.repo);
    }
  }

  return { repos, targets };
}

function defaultRun(command, args) {
  return execFileSync(command, args, {
    encoding: "utf8",
    stdio: ["ignore", "pipe", "pipe"],
  });
}

function formatError(error) {
  if (error && typeof error === "object") {
    const stderr = typeof error.stderr === "string"
      ? error.stderr.trim()
      : Buffer.isBuffer(error.stderr)
        ? error.stderr.toString("utf8").trim()
        : "";
    if (stderr !== "") return stderr;
    if (error instanceof Error) return error.message;
  }
  return String(error);
}

/**
 * Dispatches `workflow_dispatch` events for every target in `targets` under `owner` with `inputs[rerail_version]`.
 * Attempts every target before throwing a combined error if any failed, so one broken consumer never starves another.
 */
export function dispatchTargets({
  owner,
  version,
  targets,
  run = defaultRun,
  log = (line) => console.log(line),
  errorLog = (line) => console.error(line),
  summaryPath = "",
}) {
  if (typeof owner !== "string" || !OWNER_PATTERN.test(owner) || owner === "." || owner.includes("..")) {
    throw new Error(`Invalid repository owner "${owner}"`);
  }
  if (typeof version !== "string" || !VERSION_PATTERN.test(version)) {
    throw new Error(`Invalid canary version "${version}"`);
  }
  if (!Array.isArray(targets)) {
    throw new Error("targets must be an array");
  }

  const validatedTargets = targets.map((target) => {
    const spec = target?.spec ?? `${target?.repo ?? ""}/${target?.workflow ?? ""}`;
    return validateTargetSpec(spec);
  });

  const dispatched = [];
  const failures = [];

  for (const target of validatedTargets) {
    const args = [
      "api",
      "--method",
      "POST",
      `repos/${owner}/${target.repo}/actions/workflows/${target.workflow}/dispatches`,
      "-f",
      "ref=main",
      "-f",
      `inputs[rerail_version]=${version}`,
    ];
    try {
      run("gh", args);
      dispatched.push(target);
      log(`Dispatched ${owner}/${target.repo}/${target.workflow} for ${version}`);
      if (summaryPath !== "") {
        appendFileSync(summaryPath, `Dispatched \`${owner}/${target.repo}/${target.workflow}\` for \`${version}\`.\n`);
      }
    } catch (error) {
      const message = formatError(error);
      failures.push({ target, message });
      errorLog(`::error::Failed to dispatch ${owner}/${target.repo}/${target.workflow} for ${version}: ${message}`);
      if (summaryPath !== "") {
        appendFileSync(summaryPath, `Failed to dispatch \`${owner}/${target.repo}/${target.workflow}\` for \`${version}\`: ${message}\n`);
      }
    }
  }

  if (failures.length > 0) {
    const details = failures
      .map(({ target, message }) => `- ${owner}/${target.repo}/${target.workflow}: ${message}`)
      .join("\n");
    throw new Error(`Failed to dispatch ${failures.length} of ${validatedTargets.length} canary target(s):\n${details}`);
  }

  return { dispatched, failures };
}

/** Runs `parse` or `dispatch`; `io` carries env, printers, and command runner. Returns the process exit code. */
export function main(
  argv,
  io = {
    env: process.env,
    print: (line) => console.log(line),
    error: (line) => console.error(line),
    run: defaultRun,
  },
) {
  const [command] = argv;
  const env = io.env ?? process.env;
  const print = io.print ?? ((line) => console.log(line));
  const errorLog = io.error ?? ((line) => console.error(line));
  const run = io.run ?? defaultRun;

  if (command === "parse") {
    const parsed = parseCanaryDispatchTargets(env.CANARY_DISPATCH_TARGETS ?? "");
    if (env.GITHUB_OUTPUT) {
      appendFileSync(env.GITHUB_OUTPUT, `repos=${parsed.repos.join(",")}\ncount=${parsed.targets.length}\n`);
    }
    if (parsed.targets.length > 0) {
      print(JSON.stringify(parsed));
    }
    return 0;
  }

  if (command === "dispatch") {
    const parsed = parseCanaryDispatchTargets(env.CANARY_DISPATCH_TARGETS ?? "");
    if (parsed.targets.length === 0) {
      print("No canary dispatch targets configured; skipping.");
      return 0;
    }
    dispatchTargets({
      owner: env.GITHUB_REPOSITORY_OWNER ?? "",
      version: env.VERSION ?? "",
      targets: parsed.targets,
      run,
      log: print,
      errorLog,
      summaryPath: env.GITHUB_STEP_SUMMARY ?? "",
    });
    return 0;
  }

  const reason = command === undefined ? "a command is required" : `unknown command ${command}`;
  errorLog(`${reason}\n${USAGE}`);
  return 2;
}

function startedOnThisFile() {
  if (process.argv[1] === undefined) return false;
  try {
    return realpathSync(fileURLToPath(import.meta.url)) === realpathSync(process.argv[1]);
  } catch {
    return false;
  }
}

if (startedOnThisFile()) {
  try {
    process.exitCode = main(process.argv.slice(2));
  } catch (error) {
    console.error(`::error::${error instanceof Error ? error.message : String(error)}`);
    process.exitCode = 1;
  }
}
