#!/usr/bin/env node
// Bounded, retried download and staged extraction of a GitHub Actions artifact through the REST API.
// Replaces repeated shell curl/unzip/touch blocks across composite actions and ci.yml, and avoids
// actions/download-artifact v8's intermittent 180 s post-download hang under concurrent shard fan-out.
//
//   node scripts/check/ci/download-artifact.mjs --id <id> --dest <dir> [--require-kind addon|binary|debug-binary|kernels|tray] [--expected-digest sha256:<hex>] [--require-manifest]
//   node scripts/check/ci/download-artifact.mjs --run <run-id> --name <name> --dest <dir> [--only <subpath>] [--touch <dir>] [--clean-dest]
//   node scripts/check/ci/download-artifact.mjs --write-manifest <dir> [file-or-dir ...]
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { closeSync, cpSync, createWriteStream, existsSync, lstatSync, mkdirSync, mkdtempSync, openSync, readdirSync, readFileSync, readSync, rmSync, statSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { isAbsolute, join, relative, resolve, sep } from "node:path";
import { Readable, Transform } from "node:stream";
import { pipeline } from "node:stream/promises";
import { fileURLToPath } from "node:url";

const DEFAULT_TIMEOUT_SEC = 300;
const DEFAULT_RETRIES = 3;
const RETRY_DELAY_MS = 2_000;
// How long one try may wait for a response or for the next bytes of the archive before it is dropped and tried again.
// A connection that stops sending otherwise holds the whole --timeout, and the download fails with no try left.
const STALL_TIMEOUT_MS = 30_000;
const HASH_CHUNK_BYTES = 1 << 20;

export const MANIFEST_FILE = "SHA256SUMS";
const SHA256_DIGEST = /^sha256:[0-9a-f]{64}$/u;
const SHA256_LINE = /^([0-9a-f]{64})  (.+)$/u;

const lexSort = (a, b) => (a < b ? -1 : a > b ? 1 : 0);

/** Computes the lowercase hex SHA-256 digest of a file on disk without buffering the whole file in memory. */
export function sha256File(filePath) {
  const hash = createHash("sha256");
  const buffer = Buffer.allocUnsafe(HASH_CHUNK_BYTES);
  const fd = openSync(filePath, "r");
  try {
    for (;;) {
      const bytesRead = readSync(fd, buffer, 0, buffer.length, null);
      if (bytesRead === 0) break;
      hash.update(buffer.subarray(0, bytesRead));
    }
  } finally {
    closeSync(fd);
  }
  return hash.digest("hex");
}

/** Collects sorted POSIX-relative paths of all regular files under `rootDir` (excluding root `SHA256SUMS`); rejects symlinks. */
function collectRegularFiles(rootDir, subDir = "") {
  const current = subDir ? join(rootDir, ...subDir.split("/")) : rootDir;
  const files = [];
  for (const entry of readdirSync(current, { withFileTypes: true })) {
    const rel = subDir ? `${subDir}/${entry.name}` : entry.name;
    if (entry.isSymbolicLink()) {
      throw new Error(`download-artifact: refusing symbolic link in artifact: ${rel}`);
    }
    if (entry.isDirectory()) {
      files.push(...collectRegularFiles(rootDir, rel));
    } else if (entry.isFile()) {
      if (rel !== MANIFEST_FILE) files.push(rel);
    } else {
      throw new Error(`download-artifact: refusing non-regular file in artifact: ${rel}`);
    }
  }
  return files.sort(lexSort);
}

/** Resolves a file or directory argument to a safe path inside `rootDir`. */
function resolveWithin(rootDir, input) {
  const asGiven = resolve(input);
  const asRel = resolve(rootDir, input);
  const inside = (candidate) => {
    const rel = relative(rootDir, candidate);
    return rel !== ".." && !rel.startsWith(`..${sep}`) && !isAbsolute(rel);
  };
  let target;
  if (isAbsolute(input)) target = asGiven;
  else if (inside(asGiven) && existsSync(asGiven)) target = asGiven;
  else target = asRel;
  if (!inside(target)) {
    throw new Error(`download-artifact: manifest input escapes ${rootDir}: ${input}`);
  }
  return target;
}

/**
 * Writes `<dir>/SHA256SUMS` containing sorted `<64-hex-sha256>  <posix-relative-path>` lines for every regular file
 * under `dir` (or the specified `files` / directories inside `dir`), excluding `SHA256SUMS` itself.
 */
export function writeManifest(dir, files) {
  const rootDir = resolve(dir);
  let relPaths;
  if (files === undefined || files.length === 0) {
    relPaths = collectRegularFiles(rootDir);
  } else {
    const unique = new Set();
    for (const input of files) {
      const target = resolveWithin(rootDir, input);
      const stats = lstatSync(target);
      if (stats.isSymbolicLink()) {
        throw new Error(`download-artifact: refusing symbolic link in manifest: ${input}`);
      }
      const rel = relative(rootDir, target).split(sep).join("/");
      if (stats.isDirectory()) {
        for (const nested of collectRegularFiles(rootDir, rel)) unique.add(nested);
      } else if (stats.isFile()) {
        if (rel !== "" && rel !== MANIFEST_FILE) unique.add(rel);
      } else {
        throw new Error(`download-artifact: refusing non-regular file in manifest: ${input}`);
      }
    }
    relPaths = [...unique].sort(lexSort);
  }
  if (relPaths.length === 0) {
    throw new Error(`download-artifact: no regular files found under ${dir} for ${MANIFEST_FILE}`);
  }
  const lines = relPaths.map((rel) => `${sha256File(join(rootDir, ...rel.split("/")))}  ${rel}`);
  const manifestPath = join(rootDir, MANIFEST_FILE);
  writeFileSync(manifestPath, `${lines.join("\n")}\n`, "utf8");
  return { path: manifestPath, count: relPaths.length };
}

/**
 * Verifies `<stagingDir>/SHA256SUMS`: requires exact file-set equality against every regular file under `stagingDir`
 * (excluding `SHA256SUMS`) and byte-for-byte SHA-256 match for each file.
 */
export function verifyManifest(stagingDir) {
  const manifestPath = join(stagingDir, MANIFEST_FILE);
  if (!existsSync(manifestPath) || !lstatSync(manifestPath).isFile()) {
    throw new Error(`download-artifact: artifact lacks ${MANIFEST_FILE}`);
  }
  const raw = readFileSync(manifestPath, "utf8");
  const lines = raw.split(/\r?\n/u).filter((line) => line !== "");
  if (lines.length === 0) {
    throw new Error(`download-artifact: ${MANIFEST_FILE} is empty`);
  }
  const expected = new Map();
  for (const line of lines) {
    const match = SHA256_LINE.exec(line);
    if (match === null) {
      throw new Error(`download-artifact: malformed ${MANIFEST_FILE} line: ${line}`);
    }
    const [, hex, relPath] = match;
    if (
      relPath.startsWith("/") ||
      relPath.startsWith("\\") ||
      /^[A-Za-z]:/u.test(relPath) ||
      relPath.includes("\\") ||
      relPath.includes("\0") ||
      relPath === MANIFEST_FILE
    ) {
      throw new Error(`download-artifact: invalid path in ${MANIFEST_FILE}: ${relPath}`);
    }
    const segments = relPath.split("/");
    if (segments.some((segment) => segment === "" || segment === "." || segment === "..")) {
      throw new Error(`download-artifact: invalid path in ${MANIFEST_FILE}: ${relPath}`);
    }
    if (expected.has(relPath)) {
      throw new Error(`download-artifact: duplicate path in ${MANIFEST_FILE}: ${relPath}`);
    }
    expected.set(relPath, hex);
  }

  const actualFiles = new Set(collectRegularFiles(stagingDir));
  for (const relPath of expected.keys()) {
    if (!actualFiles.has(relPath)) {
      throw new Error(`download-artifact: ${MANIFEST_FILE} lists missing file ${relPath}`);
    }
  }
  for (const relPath of actualFiles) {
    if (!expected.has(relPath)) {
      throw new Error(`download-artifact: unexpected file not listed in ${MANIFEST_FILE}: ${relPath}`);
    }
  }
  for (const [relPath, expectedHex] of expected) {
    const actualHex = sha256File(join(stagingDir, ...relPath.split("/")));
    if (actualHex !== expectedHex) {
      throw new Error(`download-artifact: SHA-256 mismatch for ${relPath} (expected ${expectedHex}, got ${actualHex})`);
    }
  }
}

/** Parses CLI flags into an options object. */
export function parseArgs(argv) {
  const opts = {
    id: "",
    run: "",
    name: "",
    dest: ".",
    only: "",
    requireKind: "",
    expectedDigest: "",
    requireManifest: false,
    writeManifest: "",
    manifestFiles: [],
    touch: "",
    cleanDest: false,
    timeoutSec: DEFAULT_TIMEOUT_SEC,
    attemptTimeoutSec: 0,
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
    else if (arg === "--expected-digest") opts.expectedDigest = argv[++i] ?? "";
    else if (arg === "--require-manifest") opts.requireManifest = true;
    else if (arg === "--write-manifest") opts.writeManifest = argv[++i] ?? "";
    else if (arg === "--touch") opts.touch = argv[++i] ?? "";
    else if (arg === "--clean-dest") opts.cleanDest = true;
    else if (arg === "--timeout") opts.timeoutSec = Number(argv[++i]);
    else if (arg === "--attempt-timeout") opts.attemptTimeoutSec = Number(argv[++i]);
    else if (arg === "--retries") opts.retries = Number(argv[++i]);
    else if (opts.writeManifest && !arg.startsWith("-")) opts.manifestFiles.push(arg);
    else throw new Error(`download-artifact: unknown argument ${arg}`);
  }
  if (opts.writeManifest) return opts;
  if (!opts.id && (!opts.run || !opts.name)) {
    throw new Error("download-artifact: pass --id <id> or both --run <run-id> and --name <name>");
  }
  if (opts.expectedDigest && !SHA256_DIGEST.test(opts.expectedDigest)) {
    throw new Error(`download-artifact: invalid --expected-digest ${opts.expectedDigest}`);
  }
  if (!Number.isFinite(opts.timeoutSec) || opts.timeoutSec <= 0) {
    throw new Error(`download-artifact: invalid --timeout ${opts.timeoutSec}`);
  }
  if (!Number.isFinite(opts.attemptTimeoutSec) || opts.attemptTimeoutSec < 0) {
    throw new Error(`download-artifact: invalid --attempt-timeout ${opts.attemptTimeoutSec}`);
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

/**
 * Downloads the artifact zip to `zipPath`; sends `Authorization` only to the GitHub API, never to redirected storage.
 * A try that gets no response or no bytes for `stallMs`, or exceeds `attemptTimeoutMs` on a slow trickle, ends and the
 * next try starts on a fresh connection within the overall deadline.
 */
async function fetchZip({ apiUrl, repo, token, id, zipPath, deadline, retries, retryDelayMs, stallMs, attemptTimeoutMs, fetchImpl }) {
  const apiZipUrl = `${apiUrl}/repos/${repo}/actions/artifacts/${encodeURIComponent(id)}/zip`;
  await withDeadlineRetries(deadline, retries, retryDelayMs, async (remaining) => {
    const attemptDeadline = Date.now() + (attemptTimeoutMs > 0 ? Math.min(remaining, attemptTimeoutMs) : remaining);
    const stalled = new AbortController();
    let timer;
    const heard = () => {
      clearTimeout(timer);
      timer = setTimeout(() => stalled.abort(new Error(`download-artifact: artifact ${id} sent nothing for ${stallMs} ms`)), stallMs);
    };
    const signal = (ms) => AbortSignal.any([AbortSignal.timeout(ms), stalled.signal]);
    heard();
    try {
      const first = await fetchImpl(apiZipUrl, {
        headers: { Authorization: `Bearer ${token}` },
        redirect: "manual",
        signal: signal(Math.max(1, attemptDeadline - Date.now())),
      });
      let download = first;
      if (first.status >= 300 && first.status < 400) {
        const location = first.headers.get("location");
        await first.text().catch(() => "");
        if (!location) throw new Error(`HTTP ${first.status} without redirect Location for artifact ${id}`);
        const left = attemptDeadline - Date.now();
        if (left <= 0) throw new Error("download-artifact: timed out before storage download");
        heard();
        download = await fetchImpl(location, { signal: signal(left) });
      }
      if (!download.ok || !download.body) {
        await download.text().catch(() => "");
        throw new Error(`HTTP ${download.status} downloading artifact ${id}`);
      }
      const left = attemptDeadline - Date.now();
      if (left <= 0) throw new Error("download-artifact: attempt timed out before reading storage body");
      heard();
      const bodySignal = signal(left);
      const progress = new Transform({
        transform(chunk, _encoding, done) {
          heard();
          done(null, chunk);
        },
      });
      await pipeline(Readable.fromWeb(download.body), progress, createWriteStream(zipPath), { signal: bodySignal });
    } catch (error) {
      throw stalled.signal.aborted ? stalled.signal.reason : error;
    } finally {
      clearTimeout(timer);
    }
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
    stallMs = STALL_TIMEOUT_MS,
    attemptTimeoutMs = opts.attemptTimeoutSec ? opts.attemptTimeoutSec * 1_000 : 0,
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
    await fetchZip({ apiUrl, repo, token, id, zipPath, deadline, retries: opts.retries, retryDelayMs, stallMs, attemptTimeoutMs, fetchImpl });
    if (opts.expectedDigest) {
      if (!SHA256_DIGEST.test(opts.expectedDigest)) {
        throw new Error(`download-artifact: invalid --expected-digest ${opts.expectedDigest}`);
      }
      const actualDigest = `sha256:${sha256File(zipPath)}`;
      if (actualDigest !== opts.expectedDigest) {
        throw new Error(`download-artifact: artifact ${id} zip digest mismatch (expected ${opts.expectedDigest}, got ${actualDigest})`);
      }
    }
    extractImpl(zipPath, stagingDir);
    if (opts.requireManifest) verifyManifest(stagingDir);
    rmSync(join(stagingDir, MANIFEST_FILE), { force: true });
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
  if (opts.writeManifest) {
    const { path, count } = writeManifest(opts.writeManifest, opts.manifestFiles);
    console.log(`Wrote ${path} (${count} file(s)).`);
  } else {
    const { id, elapsedSec } = await downloadArtifact(opts);
    const label = opts.name || `artifact ${id}`;
    const fromRun = opts.run ? ` from run ${opts.run}` : "";
    console.log(`Downloaded ${label} (artifact ${id}${fromRun}) in ${elapsedSec} s.`);
  }
}
