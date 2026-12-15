#!/usr/bin/env node
// Bounded, retried download and staged extraction of a GitHub Actions artifact through the REST API.
// Replaces repeated shell curl/unzip/touch blocks across composite actions and ci.yml, and avoids
// actions/download-artifact v8's intermittent 180 s post-download hang under concurrent shard fan-out.
//
//   node scripts/check/ci/download-artifact.mjs --id <id> --dest <dir> [--require-kind addon|binary|debug-binary|kernels|tray]
//   node scripts/check/ci/download-artifact.mjs --run <run-id> --name <name> --dest <dir> [--only <subpath>] [--touch <dir>] [--clean-dest]
import { spawnSync } from "node:child_process";
import { cpSync, createWriteStream, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, utimesSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { Readable } from "node:stream";
import { pipeline } from "node:stream/promises";
import { fileURLToPath } from "node:url";

const DEFAULT_TIMEOUT_SEC = 300;
const DEFAULT_RETRIES = 3;
const RETRY_DELAY_MS = 2_000;

/** Parses CLI flags into an options object. */
export function parseArgs(argv) {
  const opts = {
    id: "",
    run: "",
    name: "",
    dest: ".",
    only: "",
    requireKind: "",
    touch: "",
    cleanDest: false,
    timeoutSec: DEFAULT_TIMEOUT_SEC,
    retries: DEFAULT_RETRIES,
  };
  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    if (arg === "--id") opts.id = argv[++i] ?? "";
    else if (arg === "--run") opts.run = argv[++i] ?? "";
    else if (arg === "--name") opts.name = argv[++i] ?? "";
    else if (arg === "--dest") opts.dest = argv[++i] ?? ".";
    else if (arg === "--only") opts.only = argv[++i] ?? "";
    else if (arg === "--require-kind") opts.requireKind = argv[++i] ?? "";
    else if (arg === "--touch") opts.touch = argv[++i] ?? "";
    else if (arg === "--clean-dest") opts.cleanDest = true;
    else if (arg === "--timeout") opts.timeoutSec = Number(argv[++i]);
    else if (arg === "--retries") opts.retries = Number(argv[++i]);
    else throw new Error(`download-artifact: unknown argument ${arg}`);
  }
  if (!opts.id && (!opts.run || !opts.name)) {
    throw new Error("download-artifact: pass --id <id> or both --run <run-id> and --name <name>");
  }
  if (!Number.isFinite(opts.timeoutSec) || opts.timeoutSec <= 0) {
    throw new Error(`download-artifact: invalid --timeout ${opts.timeoutSec}`);
  }
  return opts;
}

/** Verifies expected files exist inside an unpacked staging directory for the requested artifact kind. */
export function verifyKind(stagingDir, kind) {
  if (!kind) return;
  if (kind === "addon") {
    const entries = readdirSync(stagingDir);
    const ok = entries.includes("index.js") && entries.includes("index.d.ts") && entries.some((entry) => entry.endsWith(".node"));
    if (!ok) throw new Error(`download-artifact: addon archive lacks index.js, index.d.ts, or *.node (got: ${entries.join(", ")})`);
    return;
  }
  if (kind === "binary") {
    if (!existsSync(join(stagingDir, "rerail-engine")) && !existsSync(join(stagingDir, "rerail-engine.exe"))) {
      throw new Error("download-artifact: binary archive lacks rerail-engine");
    }
    return;
  }
  if (kind === "debug-binary") {
    const found = ["rerail-engine", "rerail-engine.exe"]
      .map((name) => join(stagingDir, name))
      .find((path) => existsSync(path) && statSync(path).isFile() && statSync(path).size > 0);
    if (found === undefined) {
      throw new Error("download-artifact: debug-binary archive lacks non-empty rerail-engine");
    }
    return;
  }
  if (kind === "tray") {
    const entries = readdirSync(stagingDir);
    const ok = entries.some((entry) => {
      if (!entry.startsWith("rerail-tray.")) return false;
      const stats = statSync(join(stagingDir, entry));
      return stats.isFile() && stats.size > 0;
    });
    if (!ok) throw new Error(`download-artifact: tray archive lacks non-empty rerail-tray.* (got: ${entries.join(", ")})`);
    return;
  }
  if (kind === "kernels") {
    const pkgPath = join(stagingDir, "package.json");
    if (!existsSync(pkgPath) || !statSync(pkgPath).isFile()) {
      throw new Error("download-artifact: kernels archive lacks package.json");
    }
    let pkg;
    try {
      pkg = JSON.parse(readFileSync(pkgPath, "utf8"));
    } catch (error) {
      throw new Error(`download-artifact: kernels archive has invalid package.json (${error.message})`);
    }
    if (typeof pkg?.name !== "string" || !pkg.name.startsWith("@neralabs/rerail-kernels-")) {
      throw new Error(`download-artifact: kernels archive package.json has unexpected name (${pkg?.name})`);
    }
    if (!Array.isArray(pkg.files) || !pkg.files.includes("gpu")) {
      throw new Error("download-artifact: kernels archive package.json lacks \"gpu\" in files");
    }
    const gpuDir = join(stagingDir, "gpu");
    if (!existsSync(gpuDir) || !statSync(gpuDir).isDirectory() || readdirSync(gpuDir).length === 0) {
      throw new Error("download-artifact: kernels archive lacks non-empty gpu/ directory");
    }
    return;
  }
  throw new Error(`download-artifact: unknown --require-kind ${kind}`);
}

/** Recursively refreshes file mtimes under `dir` to `now` (matching actions/download-artifact's mtime semantics). */
export function touchTree(dir, now = new Date()) {
  if (!existsSync(dir)) return;
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const full = join(dir, entry.name);
    if (entry.isDirectory()) touchTree(full, now);
    else if (entry.isFile()) utimesSync(full, now, now);
  }
}

/** Runs `fn(remainingMs)` with retries bounded by a single overall wall-clock `deadline`. */
async function withDeadlineRetries(deadline, retries, retryDelayMs, fn) {
  let lastError;
  for (let attempt = 0; attempt <= retries; attempt++) {
    const remaining = deadline - Date.now();
    if (remaining <= 0) throw lastError ?? new Error("download-artifact: timed out");
    try {
      return await fn(remaining);
    } catch (error) {
      lastError = error;
      if (attempt === retries) break;
      const wait = Math.min(retryDelayMs, Math.max(0, deadline - Date.now()));
      if (wait <= 0) break;
      await new Promise((done) => setTimeout(done, wait));
    }
  }
  throw lastError;
}

/** Resolves the unexpired artifact id for `name` in workflow `run`. */
async function resolveArtifactId({ apiUrl, repo, token, run, name, deadline, retries, retryDelayMs, fetchImpl }) {
  const url = `${apiUrl}/repos/${repo}/actions/runs/${encodeURIComponent(run)}/artifacts?per_page=100&name=${encodeURIComponent(name)}`;
  return withDeadlineRetries(deadline, retries, retryDelayMs, async (remaining) => {
    const response = await fetchImpl(url, {
      headers: { Authorization: `Bearer ${token}`, Accept: "application/vnd.github+json" },
      signal: AbortSignal.timeout(remaining),
    });
    if (!response.ok) {
      await response.text().catch(() => "");
      throw new Error(`HTTP ${response.status} listing artifacts for run ${run}`);
    }
    const { artifacts = [] } = await response.json();
    const hit = artifacts.find((artifact) => !artifact.expired && artifact.name === name);
    if (hit === undefined) throw new Error(`unexpired artifact ${name} not found in run ${run}`);
    return String(hit.id);
  });
}

/** Downloads the artifact zip to `zipPath`; sends `Authorization` only to the GitHub API, never to redirected storage. */
async function fetchZip({ apiUrl, repo, token, id, zipPath, deadline, retries, retryDelayMs, fetchImpl }) {
  const apiZipUrl = `${apiUrl}/repos/${repo}/actions/artifacts/${encodeURIComponent(id)}/zip`;
  await withDeadlineRetries(deadline, retries, retryDelayMs, async (remaining) => {
    const first = await fetchImpl(apiZipUrl, {
      headers: { Authorization: `Bearer ${token}` },
      redirect: "manual",
      signal: AbortSignal.timeout(remaining),
    });
    let download = first;
    if (first.status >= 300 && first.status < 400) {
      const location = first.headers.get("location");
      await first.text().catch(() => "");
      if (!location) throw new Error(`HTTP ${first.status} without redirect Location for artifact ${id}`);
      const left = deadline - Date.now();
      if (left <= 0) throw new Error("download-artifact: timed out before storage download");
      download = await fetchImpl(location, { signal: AbortSignal.timeout(left) });
    }
    if (!download.ok || !download.body) {
      await download.text().catch(() => "");
      throw new Error(`HTTP ${download.status} downloading artifact ${id}`);
    }
    await pipeline(Readable.fromWeb(download.body), createWriteStream(zipPath));
  });
}

/** Extracts `zipPath` into `stagingDir` via `unzip`, falling back to `7z`. */
function extractZip(zipPath, stagingDir) {
  const unzip = spawnSync("unzip", ["-q", "-o", zipPath, "-d", stagingDir], { encoding: "utf8" });
  if (unzip.status === 0) return;
  const sevenZ = spawnSync("7z", ["x", "-y", `-o${stagingDir}`, zipPath], { encoding: "utf8" });
  if (sevenZ.status === 0) return;
  throw new Error(`download-artifact: failed to extract zip (unzip: ${unzip.stderr || unzip.error?.message || unzip.status}; 7z: ${sevenZ.stderr || sevenZ.error?.message || sevenZ.status})`);
}

/** Downloads, verifies, stages, and installs an artifact according to `opts`. */
export async function downloadArtifact(
  opts,
  {
    apiUrl = process.env.GITHUB_API_URL || "https://api.github.com",
    repo = process.env.GITHUB_REPOSITORY || "",
    token = process.env.GH_TOKEN || "",
    fetchImpl = fetch,
    extractImpl = extractZip,
    retryDelayMs = RETRY_DELAY_MS,
  } = {},
) {
  if (!repo) throw new Error("download-artifact: GITHUB_REPOSITORY is required");
  if (!token) throw new Error("download-artifact: GH_TOKEN is required");

  const started = Date.now();
  const deadline = started + opts.timeoutSec * 1_000;
  const id =
    opts.id ||
    (await resolveArtifactId({ apiUrl, repo, token, run: opts.run, name: opts.name, deadline, retries: opts.retries, retryDelayMs, fetchImpl }));

  const workDir = mkdtempSync(join(tmpdir(), "rerail-artifact-"));
  try {
    const zipPath = join(workDir, "artifact.zip");
    const stagingDir = join(workDir, "in");
    mkdirSync(stagingDir, { recursive: true });
    await fetchZip({ apiUrl, repo, token, id, zipPath, deadline, retries: opts.retries, retryDelayMs, fetchImpl });
    extractImpl(zipPath, stagingDir);
    verifyKind(stagingDir, opts.requireKind);

    const source = opts.only ? join(stagingDir, opts.only) : stagingDir;
    if (!existsSync(source)) {
      throw new Error(`download-artifact: artifact ${id} lacks expected path ${opts.only}`);
    }
    if (opts.cleanDest) rmSync(opts.dest, { recursive: true, force: true });
    if (statSync(source).isDirectory()) mkdirSync(opts.dest, { recursive: true });
    cpSync(source, opts.dest, { recursive: true, force: true });

    if (opts.touch) {
      const target = opts.touch === "." ? opts.dest : join(opts.dest, opts.touch);
      touchTree(target);
    }
    const elapsedSec = Math.max(0, Math.round((Date.now() - started) / 1_000));
    return { id, elapsedSec };
  } finally {
    rmSync(workDir, { recursive: true, force: true });
  }
}

if (process.argv[1] !== undefined && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const opts = parseArgs(process.argv.slice(2));
  const { id, elapsedSec } = await downloadArtifact(opts);
  const label = opts.name || `artifact ${id}`;
  const fromRun = opts.run ? ` from run ${opts.run}` : "";
  console.log(`Downloaded ${label} (artifact ${id}${fromRun}) in ${elapsedSec} s.`);
}
