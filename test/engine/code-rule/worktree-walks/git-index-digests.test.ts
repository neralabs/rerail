import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, realpath, utimes, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { GitBlobDigestCache, parseGitIndex, readWorktreeGitIndex, WorktreeGitIndex } from "../../../../src/engine/code-rule/attribution/git-index-digests.js";
import { CodeRuleBridge, type SourceObservationCache } from "../../../../src/engine/code-rule/code-rule-bridge.js";
import type { CodeRuleAuditor, CodeRuleEditBatch } from "../../../../src/engine/code-rule/code-rule.js";
import { GitIgnoreMatchers } from "../../../../src/engine/native/git-ignore-matchers.js";
import type { NativeGitIgnoreMatcher } from "../../../../src/engine/native/native.js";
import type { LentBytes } from "../../../../src/engine/code-rule/walk-read-buffers.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";

const readCounts = vi.hoisted(() => ({ total: 0, byPath: new Map<string, number>(), gitModifiedCalls: [] as string[] }));

vi.mock("../../../../src/engine/git.js", async importOriginal => {
  const actual = await importOriginal<typeof import("../../../../src/engine/git.js")>();
  return {
    ...actual,
    gitModifiedOrUntrackedPaths: async (cwd: string, options?: Parameters<typeof actual.gitModifiedOrUntrackedPaths>[1]) => {
      readCounts.gitModifiedCalls.push(cwd);
      return await actual.gitModifiedOrUntrackedPaths(cwd, options);
    },
  };
});

vi.mock("../../../../src/engine/code-rule/walk-read-buffers.js", async importOriginal => {
  const actual = await importOriginal<typeof import("../../../../src/engine/code-rule/walk-read-buffers.js")>();
  class CountedWalkReadBuffers extends actual.WalkReadBuffers {
    override async lend<T>(absolute: string, size: number, use: (read: LentBytes) => Promise<T>): Promise<T> {
      readCounts.total += 1;
      readCounts.byPath.set(absolute, (readCounts.byPath.get(absolute) ?? 0) + 1);
      return await super.lend(absolute, size, use);
    }
  }
  return { ...actual, WalkReadBuffers: CountedWalkReadBuffers };
});

const roots: string[] = [];
const bridges: CodeRuleBridge[] = [];

afterEach(async () => {
  readCounts.total = 0;
  readCounts.byPath.clear();
  readCounts.gitModifiedCalls.length = 0;
  for (const bridge of bridges.splice(0)) await bridge.close();
  for (const root of roots.splice(0)) await removeFolder(root);
});

function git(cwd: string, ...args: string[]): void {
  execFileSync("git", ["-c", "commit.gpgsign=false", "-c", "user.name=Test", "-c", "user.email=test@example.invalid", ...args], {
    cwd,
    env: { ...process.env, GIT_CONFIG_NOSYSTEM: "1", GIT_CONFIG_GLOBAL: "/dev/null" },
    stdio: "ignore",
  });
}

async function makeRepoWithWorktrees(fileCount: number): Promise<{ main: string; w1: string; w2: string }> {
  const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-git-index-digests-")));
  roots.push(root);
  const main = join(root, "main");
  await mkdir(join(main, "src"), { recursive: true });
  for (let i = 0; i < fileCount; i += 1) {
    await writeFile(join(main, "src", `m${i}.ts`), `export const value_${i} = ${i};\nexport function fn_${i}(x: number) { return x + ${i}; }\n`);
  }
  git(main, "init", "-q", "-b", "main");
  git(main, "add", "-A");
  git(main, "commit", "-qm", "seed");
  const w1 = join(root, "w1");
  const w2 = join(root, "w2");
  git(main, "worktree", "add", "-q", "-b", "w1", w1);
  git(main, "worktree", "add", "-q", "-b", "w2", w2);
  // Ensure files are strictly older than each worktree's index mtime (avoid same-tick racy-git in fast tests).
  const past = new Date(Date.now() - 5_000);
  for (const wt of [w1, w2]) {
    for (let i = 0; i < fileCount; i += 1) {
      await utimes(join(wt, "src", `m${i}.ts`), past, past);
    }
    git(wt, "update-index", "--refresh", "-q");
    const indexNow = new Date(Date.now() + 2_000);
    const gitFile = (await readFile(join(wt, ".git"), "utf8")).trim();
    const gitDir = resolve(wt, gitFile.replace(/^gitdir:\s*/u, ""));
    await utimes(join(gitDir, "index"), indexNow, indexNow);
  }
  return { main, w1, w2 };
}

function makeBridge(root: string, blobDigests: GitBlobDigestCache, observations: SourceObservationCache, audits: CodeRuleEditBatch[]): CodeRuleBridge {
  const auditor: CodeRuleAuditor = {
    openWorkspace: async () => undefined,
    acceptsPath: () => true,
    auditGeneratedEdits: async (_sessionId, batch) => {
      audits.push(batch);
      return { revision: batch.revision, disposition: "continue", violations: [], failures: [] };
    },
    close: async () => undefined,
  };
  const bridge = new CodeRuleBridge(root, auditor, { blobDigests, observations });
  bridges.push(bridge);
  return bridge;
}

describe("Git index blob digest reuse across peer worktrees", () => {
  it("reads each clean committed blob at most once across concurrent peer worktrees and keeps exact digests and second-writer parity", async () => {
    const fileCount = 20;
    const { w1, w2 } = await makeRepoWithWorktrees(fileCount);
    const blobDigests = new GitBlobDigestCache();
    const obs1: SourceObservationCache = new Map();
    const obs2: SourceObservationCache = new Map();
    const audits1: CodeRuleEditBatch[] = [];
    const audits2: CodeRuleEditBatch[] = [];

    // Pre-existing dirty edit in w2 before Pass 1 starts: must miss index cache and read from disk.
    const preEdited = join(w2, "src", "m5.ts");
    const preEditedText = "export const value_5 = 999;\nexport function fn_5(x: number) { return x + 999; }\n";
    await writeFile(preEdited, preEditedText);

    const b1 = makeBridge(w1, blobDigests, obs1, audits1);
    const b2 = makeBridge(w2, blobDigests, obs2, audits2);

    readCounts.total = 0;
    readCounts.byPath.clear();
    readCounts.gitModifiedCalls.length = 0;
    await Promise.all([b1.openWorkspace("s1"), b2.openWorkspace("s2")]);
    await Promise.all([b1.settleWalk(), b2.settleWalk()]);

    // 20 clean blobs read once + 1 dirty file in w2 = 21 reads instead of 40.
    expect(readCounts.total).toBeLessThanOrEqual(fileCount + 1);
    expect(readCounts.byPath.get(preEdited)).toBe(1);
    // Clean w1 skips gitModifiedOrUntrackedPaths completely; dirty w2 still asks Git.
    expect(readCounts.gitModifiedCalls).not.toContain(w1);
    expect(readCounts.gitModifiedCalls).toContain(w2);

    // Every clean file in w2 must hold the exact SHA-256 of its disk bytes.
    const w2Map = obs2.get(w2)!;
    const m0Digest = createHash("sha256").update(await readFile(join(w2, "src", "m0.ts"))).digest("hex");
    expect(w2Map.get("src/m0.ts")?.digest).toBe(m0Digest);
    expect(w2Map.get("src/m5.ts")?.digest).toBe(createHash("sha256").update(preEditedText).digest("hex"));

    // Second-writer parity after baseline: external edit to a file whose baseline digest came from the cache.
    const externalFile = join(w2, "src", "m7.ts");
    const externalText = "export function fn_7(x: number) { debugger; return x; }\n";
    await writeFile(externalFile, externalText);
    await b2.checkpoint("turn");
    expect(audits2.flatMap(batch => batch.edits)).toEqual(
      expect.arrayContaining([expect.objectContaining({ path: "src/m7.ts", generatedText: externalText })]),
    );
  });

  it("refuses racily-clean files, per-worktree config.worktree overrides, and corrupted index checksums", async () => {
    const { w1, w2 } = await makeRepoWithWorktrees(4);

    // 1) Corrupted checksum is refused by parseGitIndex.
    const gitDir1 = resolve(w1, (await readFile(join(w1, ".git"), "utf8")).trim().replace(/^gitdir:\s*/u, ""));
    const rawIndex = await readFile(join(gitDir1, "index"));
    const corrupted = Buffer.from(rawIndex);
    corrupted[corrupted.length - 1] = (corrupted[corrupted.length - 1] ?? 0) ^ 0xff;
    expect(parseGitIndex(corrupted)).toBeUndefined();
    expect(parseGitIndex(rawIndex)?.entries.size).toBe(4);

    // 2) Racily-clean file (stat matches index entry exactly, but entry mtime >= index mtime) returns undefined.
    const index1 = await readWorktreeGitIndex(w1);
    expect(index1).toBeDefined();
    const file0 = join(w1, "src", "m0.ts");
    const racyStat = await (await import("node:fs/promises")).lstat(file0, { bigint: true });
    expect(index1!.matchKey("src/m0.ts", racyStat)).toBeDefined();
    const parsed1 = parseGitIndex(rawIndex)!;
    const racyIndex = new WorktreeGitIndex(index1!.root, index1!.commonDir, racyStat.mtimeNs, parsed1);
    expect(racyIndex.matchKey("src/m0.ts", racyStat)).toBeUndefined();

    // 3) Tracked index paths answer false in GitIgnoreLook without calling NativeGitIgnoreMatcher when checksum matches.
    const asked: string[] = [];
    const fakeMatcher: NativeGitIgnoreMatcher = {
      ignored: (path, directory) => {
        asked.push(`${directory ? "d" : "f"}:${path}`);
        return path === "ignored.log";
      },
      ignoredBy: () => null,
      sourcesUnchanged: () => true,
    };
    const matchers = new GitIgnoreMatchers(() => ({ openGitIgnoreMatcher: () => fakeMatcher }));
    const holder = {};
    const m = matchers.matcher(w1, holder)!;
    const look = matchers.look(index1!.trackedPaths);
    expect(look.ignored(m, "src/m0.ts", false)).toBe(false);
    expect(look.ignored(m, "src", true)).toBe(false);
    expect(asked).toEqual([]);
    expect(look.ignored(m, "ignored.log", false)).toBe(true);
    expect(asked).toContain("f:ignored.log");
    // Mismatched checksum falls back to matcher instead of trusting stale tracked set.
    asked.length = 0;
    const staleLook = matchers.look({ ...index1!.trackedPaths, checksumHex: "0".repeat(40) });
    expect(staleLook.ignored(m, "src/m0.ts", false)).toBe(false);
    expect(asked).toContain("f:src/m0.ts");
    matchers.release(holder);

    // 4) config.worktree present disables cross-worktree reuse.
    const gitDir2 = resolve(w2, (await readFile(join(w2, ".git"), "utf8")).trim().replace(/^gitdir:\s*/u, ""));
    await writeFile(join(gitDir2, "config.worktree"), "[core]\n\tautocrlf = true\n");
    expect(await readWorktreeGitIndex(w2)).toBeUndefined();
  });
});
