import { createHash } from "node:crypto";
import { type BigIntStats, constants } from "node:fs";
import { open, realpath } from "node:fs/promises";
import { join, resolve } from "node:path";
import { openNoFollow } from "../../no-follow.js";
import type { TrackedIndexPaths } from "../../native/git-ignore-answers.js";

const INDEX_SIGNATURE = "DIRC";
const MAX_INDEX_BYTES = 32 * 1024 * 1024;
const MAX_SMALL_FILE_BYTES = 64 * 1024;
const MAX_CACHED_BLOBS = 50_000;
const NS_PER_S = 1_000_000_000n;
const REGULAR_FILE_MODES = new Set([0o100644, 0o100755]);
const GIT_OVERRIDE_ENV = ["GIT_DIR", "GIT_INDEX_FILE", "GIT_WORK_TREE"] as const;

/** One stage-0 regular-file entry parsed from a Git v2/v3 index file with precomputed nanosecond stamps. */
export interface GitIndexEntry {
  readonly ctimeSec: number;
  readonly ctimeNs: number;
  readonly mtimeSec: number;
  readonly mtimeNs: number;
  readonly mtimeTotalNs: bigint;
  readonly ctimeTotalNs: bigint;
  readonly mtimeEndNs: bigint;
  readonly ctimeEndNs: bigint;
  readonly dev: number;
  readonly ino: number;
  readonly size: number;
  readonly oidHex: string;
}

export interface ParsedGitIndex {
  readonly checksumHex: string;
  readonly entries: ReadonlyMap<string, GitIndexEntry>;
  readonly trackedFiles: ReadonlySet<string>;
  readonly trackedDirs: ReadonlySet<string>;
}

/** Parsed snapshot of one checkout's `.git/index` for verifying clean committed files and tracked ignore paths. */
export class WorktreeGitIndex {
  readonly root: string;
  readonly commonDir: string;
  readonly indexMtimeNs: bigint;
  readonly checksumHex: string;
  readonly entries: ReadonlyMap<string, GitIndexEntry>;
  readonly trackedPaths: TrackedIndexPaths;

  constructor(root: string, commonDir: string, indexMtimeNs: bigint, parsed: ParsedGitIndex) {
    this.root = root;
    this.commonDir = commonDir;
    this.indexMtimeNs = indexMtimeNs;
    this.checksumHex = parsed.checksumHex;
    this.entries = parsed.entries;
    this.trackedPaths = {
      root,
      checksumHex: parsed.checksumHex,
      files: parsed.trackedFiles,
      dirs: parsed.trackedDirs,
    };
  }

  /**
   * Returns a repository-scoped blob cache key when `exact` (from `lstat(..., { bigint: true })`) proves the file on
   * disk matches the clean index entry at `relativePath` and is strictly older than the index file itself (not racily
   * clean). Returns undefined on any mismatch, missing entry, or racy timestamp so the caller reads from disk.
   */
  matchKey(relativePath: string, exact: BigIntStats): string | undefined {
    const entry = this.entries.get(relativePath);
    if (entry === undefined) return undefined;
    if (exact.size < 0n || exact.size > 0xffffffffn || Number(exact.size) !== entry.size) return undefined;
    if (entry.mtimeNs !== 0) {
      if (exact.mtimeNs !== entry.mtimeTotalNs) return undefined;
    } else if (exact.mtimeNs < entry.mtimeTotalNs || exact.mtimeNs >= entry.mtimeEndNs) {
      return undefined;
    }
    if (entry.ctimeNs !== 0) {
      if (exact.ctimeNs !== entry.ctimeTotalNs) return undefined;
    } else if (exact.ctimeNs < entry.ctimeTotalNs || exact.ctimeNs >= entry.ctimeEndNs) {
      return undefined;
    }
    if (process.platform !== "win32") {
      if (entry.dev !== 0 && Number(exact.dev & 0xffffffffn) !== entry.dev) return undefined;
      if (entry.ino !== 0 && Number(exact.ino & 0xffffffffn) !== entry.ino) return undefined;
    }
    // Reject racily-clean entries: files written in the same clock tick as the index file itself must be read from disk.
    const latestFileMtimeNs = entry.mtimeNs === 0 ? entry.mtimeEndNs : exact.mtimeNs;
    if (latestFileMtimeNs >= this.indexMtimeNs) return undefined;
    return `${this.commonDir}\0${entry.oidHex}\0${entry.size}`;
  }
}

export type BlobDigestLookup =
  | { readonly kind: "hit"; readonly digest: string }
  | { readonly kind: "lead"; readonly finish: (digest: string | undefined) => void }
  | { readonly kind: "miss" };

/**
 * Daemon-wide cache of content SHA-256 digests keyed by `(commonGitDir, gitBlobSha1, fileSize)` with in-flight
 * coalescing so peer worktrees starting at the same time hash each clean committed blob once instead of once per
 * worktree.
 */
export class GitBlobDigestCache {
  readonly #digests = new Map<string, string>();
  readonly #inFlight = new Map<string, Promise<string | undefined>>();

  /**
   * Looks up `key`: returns an immediate cache hit, awaits an in-flight peer read for the same blob, or elects this
   * caller as the leader that reads from disk and publishes the verified digest via `finish`.
   */
  async takeOrLead(key: string): Promise<BlobDigestLookup> {
    const cached = this.#digests.get(key);
    if (cached !== undefined) return { kind: "hit", digest: cached };
    const pending = this.#inFlight.get(key);
    if (pending !== undefined) {
      const digest = await pending;
      return digest === undefined ? { kind: "miss" } : { kind: "hit", digest };
    }
    const deferred = Promise.withResolvers<string | undefined>();
    this.#inFlight.set(key, deferred.promise);
    let settled = false;
    return {
      kind: "lead",
      finish: (digest: string | undefined) => {
        if (settled) return;
        settled = true;
        if (this.#inFlight.get(key) === deferred.promise) this.#inFlight.delete(key);
        if (digest !== undefined) {
          if (this.#digests.size >= MAX_CACHED_BLOBS) {
            const oldest = this.#digests.keys().next().value;
            if (oldest !== undefined) this.#digests.delete(oldest);
          }
          this.#digests.set(key, digest);
        }
        deferred.resolve(digest);
      },
    };
  }

  clear(): void {
    this.#digests.clear();
  }
}

function addAncestorDirs(dirs: Set<string>, relativePath: string): void {
  let slash = relativePath.lastIndexOf("/");
  while (slash > 0) {
    const folder = relativePath.slice(0, slash);
    if (dirs.has(folder)) return;
    dirs.add(folder);
    slash = folder.lastIndexOf("/");
  }
}

/**
 * Parses a Git v2 or v3 binary index file after validating its trailing 20-byte SHA-1 checksum.
 * Returns undefined for unsupported versions (such as v4), corrupt/truncated buffers, or zeroed skip-hash trailers.
 */
export function parseGitIndex(buffer: Buffer): ParsedGitIndex | undefined {
  if (buffer.length < 32 || buffer.length > MAX_INDEX_BYTES) return undefined;
  if (buffer.toString("ascii", 0, 4) !== INDEX_SIGNATURE) return undefined;
  const version = buffer.readUInt32BE(4);
  if (version !== 2 && version !== 3) return undefined;
  const trailer = buffer.subarray(buffer.length - 20);
  // Reject zeroed checksums (`index.skipHash`) or mismatched trailers so a partial/corrupt index is never trusted.
  if (!trailer.some(byte => byte !== 0)) return undefined;
  const actualHash = createHash("sha1").update(buffer.subarray(0, buffer.length - 20)).digest();
  if (!actualHash.equals(trailer)) return undefined;

  const entryCount = buffer.readUInt32BE(8);
  const bodyEnd = buffer.length - 20;
  const entries = new Map<string, GitIndexEntry>();
  const trackedFiles = new Set<string>();
  const trackedDirs = new Set<string>();
  let offset = 12;

  for (let i = 0; i < entryCount; i += 1) {
    if (offset + 62 > bodyEnd) return undefined;
    const entryStart = offset;
    const ctimeSec = buffer.readUInt32BE(offset);
    const ctimeNs = buffer.readUInt32BE(offset + 4);
    const mtimeSec = buffer.readUInt32BE(offset + 8);
    const mtimeNs = buffer.readUInt32BE(offset + 12);
    const dev = buffer.readUInt32BE(offset + 16);
    const ino = buffer.readUInt32BE(offset + 20);
    const mode = buffer.readUInt32BE(offset + 24);
    const size = buffer.readUInt32BE(offset + 36);
    const oidHex = buffer.subarray(offset + 40, offset + 60).toString("hex");
    const flags = buffer.readUInt16BE(offset + 60);
    offset += 62;

    let skipEntry = false;
    if (version === 3 && (flags & 0x4000) !== 0) {
      if (offset + 2 > bodyEnd) return undefined;
      const extendedFlags = buffer.readUInt16BE(offset);
      offset += 2;
      // Skip skip-worktree (0x4000) and intent-to-add (0x2000) entries whose working-tree bytes may differ.
      if ((extendedFlags & 0x6000) !== 0) skipEntry = true;
    }

    const nul = buffer.indexOf(0, offset);
    if (nul < 0 || nul >= bodyEnd) return undefined;
    const relativePath = buffer.toString("utf8", offset, nul);
    offset = nul + 1;
    const pad = (8 - ((offset - entryStart) % 8)) % 8;
    offset += pad;
    if (offset > bodyEnd) return undefined;

    trackedFiles.add(relativePath);
    addAncestorDirs(trackedDirs, relativePath);

    const stage = (flags >> 12) & 0x3;
    if (!skipEntry && stage === 0 && REGULAR_FILE_MODES.has(mode)) {
      const mtimeBaseNs = BigInt(mtimeSec) * NS_PER_S;
      const ctimeBaseNs = BigInt(ctimeSec) * NS_PER_S;
      entries.set(relativePath, {
        ctimeSec,
        ctimeNs,
        mtimeSec,
        mtimeNs,
        mtimeTotalNs: mtimeBaseNs + BigInt(mtimeNs),
        ctimeTotalNs: ctimeBaseNs + BigInt(ctimeNs),
        mtimeEndNs: mtimeBaseNs + NS_PER_S,
        ctimeEndNs: ctimeBaseNs + NS_PER_S,
        dev,
        ino,
        size,
        oidHex,
      });
    }
  }
  return { checksumHex: trailer.toString("hex"), entries, trackedFiles, trackedDirs };
}

/** Reads a small regular file without following symlinks; returns "directory", "absent", or UTF-8 text. */
async function readSmallRegularFile(path: string): Promise<{ kind: "text"; text: string } | { kind: "directory" | "absent" | "other" }> {
  let handle: Awaited<ReturnType<typeof openNoFollow>>;
  try {
    handle = await openNoFollow(path, constants.O_RDONLY);
  } catch (error) {
    const code = (error as NodeJS.ErrnoException).code;
    if (code === "EISDIR") return { kind: "directory" };
    if (code === "ENOENT" || code === "ENOTDIR") return { kind: "absent" };
    return { kind: "other" };
  }
  try {
    const stats = await handle.stat();
    if (stats.isDirectory()) return { kind: "directory" };
    if (!stats.isFile() || stats.size > MAX_SMALL_FILE_BYTES) return { kind: "other" };
    const buffer = Buffer.allocUnsafe(stats.size);
    const { bytesRead } = await handle.read(buffer, 0, stats.size, 0);
    return { kind: "text", text: buffer.toString("utf8", 0, bytesRead) };
  } catch {
    return { kind: "other" };
  } finally {
    await handle.close();
  }
}

async function resolveWorktreeGitDirs(root: string): Promise<{ readonly gitDir: string; readonly commonDir: string } | undefined> {
  const dotGit = join(root, ".git");
  const found = await readSmallRegularFile(dotGit);
  if (found.kind === "directory") {
    const physical = await realpath(dotGit).catch(() => undefined);
    return physical === undefined ? undefined : { gitDir: physical, commonDir: physical };
  }
  if (found.kind !== "text") return undefined;
  const match = /^gitdir:\s*(.+?)\r?\n?$/u.exec(found.text);
  if (match === null) return undefined;
  const gitDir = resolve(root, match[1]!.trim());
  const commonFile = await readSmallRegularFile(join(gitDir, "commondir"));
  const rawCommon = commonFile.kind === "text" && commonFile.text.trim() !== ""
    ? resolve(gitDir, commonFile.text.trim())
    : gitDir;
  const [physicalGitDir, physicalCommonDir] = await Promise.all([
    realpath(gitDir).catch(() => undefined),
    realpath(rawCommon).catch(() => undefined),
  ]);
  return physicalGitDir === undefined || physicalCommonDir === undefined
    ? undefined
    : { gitDir: physicalGitDir, commonDir: physicalCommonDir };
}

/**
 * Reads and validates the Git index for checkout `root`. Returns undefined when `root` is not a checkout top,
 * environment overrides move Git's index, `config.worktree` is present (per-worktree smudge/EOL settings may differ),
 * or the index cannot be read and checksum-verified.
 */
export async function readWorktreeGitIndex(root: string): Promise<WorktreeGitIndex | undefined> {
  if (GIT_OVERRIDE_ENV.some(name => process.env[name] !== undefined && process.env[name] !== "")) return undefined;
  const dirs = await resolveWorktreeGitDirs(root);
  if (dirs === undefined) return undefined;
  // Per-worktree config can override core.autocrlf or smudge filters, so skip cross-worktree digest reuse when present.
  const worktreeConfig = await readSmallRegularFile(join(dirs.gitDir, "config.worktree"));
  if (worktreeConfig.kind !== "absent") return undefined;

  let handle: Awaited<ReturnType<typeof open>>;
  try {
    handle = await open(join(dirs.gitDir, "index"), "r");
  } catch {
    return undefined;
  }
  try {
    const stats = await handle.stat({ bigint: true });
    if (!stats.isFile() || stats.size < 32n || stats.size > BigInt(MAX_INDEX_BYTES)) return undefined;
    const buffer = await handle.readFile();
    const parsed = parseGitIndex(buffer);
    if (parsed === undefined) return undefined;
    return new WorktreeGitIndex(root, dirs.commonDir, stats.mtimeNs, parsed);
  } catch {
    return undefined;
  } finally {
    await handle.close();
  }
}
