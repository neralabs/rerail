#!/usr/bin/env node
// Files that pin a version in step with a dependency, brought back in step with it. Dependabot bumps the dependency
// alone; .github/workflows/dependabot-pins.yml runs this on Dependabot's npm pull request and commits what it changes,
// so a bump arrives with everything that follows it:
//
//   @oh-my-pi/pi-coding-agent (the OMP SDK, package.json)
//     scripts/host/install-omp-host.mjs   the standalone OMP host's version, and the SHA-256 digest of each release asset
//                                         it pins, read from the GitHub release. The asset set itself stays as pinned.
//   @ast-grep/cli (package.json)
//     test/engine/code-rule/code-rule-dsl-upstream-differential.test.ts   the reference version (UPSTREAM_VERSION).
//   neralabs/reviewer (the commit in each caller's `uses:`, REVIEWER_CALLERS)
//     .github/workflows/reviewer.yml       `reviewer_ref`, the commit the called workflow loads Reviewer's code from.
//     .github/workflows/release-prep.yml   the same, for Reviewer's task workflow.
//     dependabot-pins.yml does not push these: run npm run deps:sync on Dependabot's github-actions pull request.
//
// `--check` changes nothing and fails when a pin is out of step; it compares the files only, so it needs no network.
// It also fails on any `uses:` in a workflow or composite action under .github that names neither a full 40-hex commit
// SHA nor a local `./` path: a tag or branch moves under the workflow, a commit does not.
// GH_TOKEN or GITHUB_TOKEN, when set, authenticates the release lookup.
//
//   node scripts/deps/sync-pins.mjs [--check]   (npm run deps:sync; --check is npm run check:pins, part of npm run check)
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

export const OMP_SDK = "@oh-my-pi/pi-coding-agent";
export const OMP_RELEASES = "can1357/oh-my-pi";
export const AST_GREP_CLI = "@ast-grep/cli";
export const OMP_HOST = "scripts/host/install-omp-host.mjs";
export const DIFFERENTIAL_TEST = "test/engine/code-rule/code-rule-dsl-upstream-differential.test.ts";

/**
 * Each workflow that calls one of neralabs/reviewer's: its file, the workflow it calls, and whether its pin must carry
 * Dependabot's `# vX.Y.Z` comment. release-prep.yml pins neralabs/reviewer#22's merge commit until Reviewer's release,
 * and that commit has no version. It takes the comment, and `versioned`, when it moves to the release, before it merges.
 */
export const REVIEWER_CALLERS = [
  { file: ".github/workflows/reviewer.yml", called: "review.yml", versioned: true },
  { file: ".github/workflows/release-prep.yml", called: "task.yml", versioned: false },
];
/** The directories whose workflows and composite actions must pin every `uses:` to a commit. */
export const ACTION_DIRECTORIES = [".github/workflows", ".github/actions"];

const VERSION_LINE = /^const version = "([^"]+)";$/mu;
const DIGESTS_BLOCK = /^(const digests = \{\n)([\s\S]*?)(\n\};)$/mu;
const DIGEST_ENTRY = /^ {2}"([^"]+)": "([0-9a-f]{64})",$/u;
const REVIEWER_REF = /^( +reviewer_ref: )(\S+)$/mu;
const PINNED_USES = /^[^\s@]+@[0-9a-f]{40}$/u;
const LOCAL_USES = /^\.\/\S*$/u;

/** Every workflow and composite action file under `root`'s ACTION_DIRECTORIES: repository path → text. */
export function actionFiles(root) {
  const files = {};
  for (const directory of ACTION_DIRECTORIES) {
    const entries = readdirSync(join(root, directory), { recursive: true, withFileTypes: true });
    for (const entry of entries) {
      if (!entry.isFile() || !/\.ya?ml$/u.test(entry.name)) continue;
      const path = join(entry.parentPath, entry.name);
      files[path.slice(root.length + 1).split("\\").join("/")] = readFileSync(path, "utf8");
    }
  }
  return files;
}

/**
 * Each `uses` in `files` (path → workflow or action YAML) that names neither a full commit SHA nor a local `./` path,
 * as `{ file, line, uses }`: a tag (`@v7`), a branch, a short SHA, a Docker image, or no value at all. Each file is
 * parsed as YAML, so every mapping key `uses` counts whatever its form (`- uses:`, `uses :`, a quoted key, a flow
 * mapping `{ uses: … }`), and text inside a block scalar (a `run:` script) does not. A file YAML cannot parse throws.
 * The parser is loaded here, not at the top: dependabot-pins.yml runs this script's sync without `npm ci`.
 */
export async function unpinnedUses(files) {
  const { isScalar, LineCounter, parseDocument, visit } = await import("yaml");
  const unpinned = [];
  for (const [file, text] of Object.entries(files)) {
    const lineCounter = new LineCounter();
    const document = parseDocument(text, { lineCounter });
    if (document.errors.length > 0) throw new Error(`${file}: not YAML: ${document.errors[0].message}`);
    visit(document, {
      Pair(_, pair) {
        if (!isScalar(pair.key) || pair.key.value !== "uses") return;
        const uses = isScalar(pair.value) ? String(pair.value.value ?? "") : String(pair.value ?? "");
        const line = lineCounter.linePos(pair.key.range[0]).line;
        if (!PINNED_USES.test(uses) && !LOCAL_USES.test(uses)) unpinned.push({ file, line, uses });
      },
    });
  }
  return unpinned;
}

/** The OMP host pin in install-omp-host.mjs: its version, and each pinned release asset with its digest. */
export function ompHostPin(text) {
  const version = VERSION_LINE.exec(text)?.[1];
  const block = DIGESTS_BLOCK.exec(text)?.[2];
  if (version === undefined || block === undefined) throw new Error(`${OMP_HOST}: no \`const version\` or \`const digests\` block`);
  const digests = {};
  for (const line of block.split("\n")) {
    const entry = DIGEST_ENTRY.exec(line);
    if (entry === null) throw new Error(`${OMP_HOST}: unexpected line in the digests block: ${line}`);
    digests[entry[1]] = entry[2];
  }
  return { version, digests };
}

/** install-omp-host.mjs pinned at `version`, each of its pinned assets at its digest in `digests` (asset → hex). */
export function withOmpHostPin(text, version, digests) {
  const { digests: pinned } = ompHostPin(text);
  const missing = Object.keys(pinned).filter((asset) => !/^[0-9a-f]{64}$/u.test(digests[asset] ?? ""));
  if (missing.length > 0) throw new Error(`OMP ${version}'s release has no SHA-256 digest for ${missing.join(", ")}`);
  const block = Object.keys(pinned).map((asset) => `  "${asset}": "${digests[asset]}",`).join("\n");
  return text.replace(VERSION_LINE, `const version = "${version}";`).replace(DIGESTS_BLOCK, `$1${block}$3`);
}

/** The differential test's reference ast-grep version. */
export function astGrepReference(text) {
  const version = /^const UPSTREAM_VERSION = "([^"]+)";$/mu.exec(text)?.[1];
  if (version === undefined) throw new Error(`${DIFFERENTIAL_TEST}: no \`const UPSTREAM_VERSION\``);
  return version;
}

/** The differential test with its reference ast-grep version set to `version`. */
export function withAstGrepReference(text, version) {
  astGrepReference(text);
  return text.replace(/^const UPSTREAM_VERSION = "[^"]+";$/mu, `const UPSTREAM_VERSION = "${version}";`);
}

/**
 * The two refs to neralabs/reviewer in the text of `caller` (REVIEWER_CALLERS): the commit its `uses:` pins, and its
 * `reviewer_ref` input.
 */
export function reviewerPin(text, { file, called, versioned }) {
  const comment = versioned ? " # v\\S+" : "(?: # v\\S+)?";
  const uses = new RegExp(`^ +uses: neralabs/reviewer/\\.github/workflows/${called.replaceAll(".", "\\.")}@([0-9a-f]{40})${comment}$`, "mu").exec(text)?.[1];
  const ref = REVIEWER_REF.exec(text)?.[2];
  if (uses === undefined) throw new Error(`${file}: \`uses: neralabs/reviewer/...\` must pin a full commit SHA${versioned ? " with a `# vX.Y.Z` comment" : ""}`);
  if (ref === undefined) throw new Error(`${file}: no \`reviewer_ref\` input`);
  return { uses, ref };
}

/** The text of `caller` (REVIEWER_CALLERS) with its `reviewer_ref` set to `commit`. */
export function withReviewerRef(text, commit, caller) {
  reviewerPin(text, caller);
  return text.replace(REVIEWER_REF, `$1${commit}`);
}

/** A version a package.json names exactly (`18.12.2`), or an error: a pin follows one version, never a range. */
export function exactVersion(manifest, name) {
  const version = manifest.devDependencies?.[name] ?? manifest.dependencies?.[name];
  if (version === undefined || !/^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$/u.test(version)) {
    throw new Error(`package.json: ${name} must be an exact version for the files that follow it, not ${JSON.stringify(version)}`);
  }
  return version;
}

/** Each pin out of step with what it follows, as `{ file, pin, has, wants }`. */
export function pinDrift({ manifest, ompHost, differentialTest, reviewerCallers }) {
  const sdk = exactVersion(manifest, OMP_SDK);
  const cli = exactVersion(manifest, AST_GREP_CLI);
  const drift = [];
  const host = ompHostPin(ompHost).version;
  if (host !== sdk) drift.push({ file: OMP_HOST, pin: "OMP host", has: host, wants: sdk });
  const reference = astGrepReference(differentialTest);
  if (reference !== cli) drift.push({ file: DIFFERENTIAL_TEST, pin: "ast-grep reference", has: reference, wants: cli });
  for (const caller of REVIEWER_CALLERS) {
    const reviewer = reviewerPin(reviewerCallers[caller.file], caller);
    if (reviewer.ref !== reviewer.uses) drift.push({ file: caller.file, pin: "reviewer_ref", has: reviewer.ref, wants: reviewer.uses });
  }
  return drift;
}

/** The SHA-256 digest of each asset of OMP release `version`, from the GitHub API: asset → hex. */
async function ompReleaseDigests(version) {
  const token = process.env.GH_TOKEN ?? process.env.GITHUB_TOKEN;
  const response = await fetch(`https://api.github.com/repos/${OMP_RELEASES}/releases/tags/v${version}`, {
    headers: { accept: "application/vnd.github+json", ...(token ? { authorization: `Bearer ${token}` } : {}) },
    signal: AbortSignal.timeout(30_000),
  });
  if (!response.ok) throw new Error(`OMP release v${version}: GitHub answered HTTP ${response.status}`);
  const { assets } = await response.json();
  return Object.fromEntries(assets.filter((asset) => asset.digest?.startsWith("sha256:")).map((asset) => [asset.name, asset.digest.slice(7)]));
}

if (process.argv[1] !== undefined && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const root = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
  const read = (path) => readFileSync(join(root, path), "utf8");
  const files = {
    manifest: JSON.parse(read("package.json")),
    ompHost: read(OMP_HOST),
    differentialTest: read(DIFFERENTIAL_TEST),
    reviewerCallers: Object.fromEntries(REVIEWER_CALLERS.map(({ file }) => [file, read(file)])),
  };
  const drift = pinDrift(files);
  if (process.argv.includes("--check")) {
    const unpinned = await unpinnedUses(actionFiles(root));
    for (const { file, pin, has, wants } of drift) console.error(`${file}: ${pin} is ${has}, should be ${wants}`);
    for (const { file, line, uses } of unpinned) console.error(`${file}:${line}: uses: ${uses || "(no value)"} is not pinned to a full commit SHA`);
    const problems = [
      ...(drift.length === 0 ? [] : [`${drift.length} pin(s) out of step; run npm run deps:sync`]),
      ...(unpinned.length === 0 ? [] : [`${unpinned.length} uses: not pinned to a commit; pin each to its tag's full SHA with a # vX.Y.Z comment`]),
    ];
    console.log(problems.length === 0 ? "check-pins: every pin is in step" : `check-pins: ${problems.join("; ")}`);
    process.exit(problems.length === 0 ? 0 : 1);
  }
  const sdk = exactVersion(files.manifest, OMP_SDK);
  if (drift.some((entry) => entry.file === OMP_HOST)) {
    writeFileSync(join(root, OMP_HOST), withOmpHostPin(files.ompHost, sdk, await ompReleaseDigests(sdk)));
  }
  if (drift.some((entry) => entry.file === DIFFERENTIAL_TEST)) {
    writeFileSync(join(root, DIFFERENTIAL_TEST), withAstGrepReference(files.differentialTest, exactVersion(files.manifest, AST_GREP_CLI)));
  }
  for (const caller of REVIEWER_CALLERS.filter(({ file }) => drift.some((entry) => entry.file === file))) {
    const text = files.reviewerCallers[caller.file];
    writeFileSync(join(root, caller.file), withReviewerRef(text, reviewerPin(text, caller).uses, caller));
  }
  for (const { file, pin, has, wants } of drift) console.log(`${file}: ${pin} ${has} -> ${wants}`);
  if (drift.length === 0) console.log("Every pin is already in step.");
}
