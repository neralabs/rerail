import { lstat, mkdir, mkdtemp, realpath, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, sep } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { CodeRuleBridge, type SessionReaders } from "../../../../src/engine/code-rule/code-rule-bridge.js";
import type { CodeRuleAuditor, CodeRuleEditBatch } from "../../../../src/engine/code-rule/code-rule.js";
import { CheckoutReaders } from "../../../../src/engine/code-rule/attribution/checkout-reader.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";

const counts = vi.hoisted(() => ({
  watchPrefix: "" as string,
  joinsUnderRoot: 0,
  lstatsUnderRoot: 0,
  languageCalls: 0,
  onLstat: undefined as ((target: string) => Promise<void> | void) | undefined,
}));

vi.mock("node:path", async importOriginal => {
  const actual = await importOriginal<typeof import("node:path")>();
  return {
    ...actual,
    join: (...segments: string[]) => {
      const result = actual.join(...segments);
      if (counts.watchPrefix !== "" && segments[0] !== undefined && (segments[0] === counts.watchPrefix || segments[0].startsWith(`${counts.watchPrefix}${actual.sep}`))) {
        counts.joinsUnderRoot += 1;
      }
      return result;
    },
  };
});

vi.mock("node:fs/promises", async importOriginal => {
  const actual = await importOriginal<typeof import("node:fs/promises")>();
  return {
    ...actual,
    lstat: (async (...args: Parameters<typeof actual.lstat>) => {
      const target = String(args[0]);
      if (counts.watchPrefix !== "" && target.startsWith(`${counts.watchPrefix}${sep}`)) {
        counts.lstatsUnderRoot += 1;
      }
      await counts.onLstat?.(target);
      return await actual.lstat(...args);
    }) as typeof actual.lstat,
  };
});

vi.mock("../../../../src/engine/code-rule/code-rule-languages.js", async importOriginal => {
  const actual = await importOriginal<typeof import("../../../../src/engine/code-rule/code-rule-languages.js")>();
  return {
    ...actual,
    sourceLanguageOfPath: (path: string) => {
      counts.languageCalls += 1;
      return actual.sourceLanguageOfPath(path);
    },
  };
});

const bridges: CodeRuleBridge[] = [];
const folders: string[] = [];

afterEach(async () => {
  counts.watchPrefix = "";
  counts.onLstat = undefined;
  await Promise.all(bridges.splice(0).map(async bridge => await bridge.close()));
  await Promise.all(folders.splice(0).map(async path => await removeFolder(path)));
});

/** Waits until the filesystem clock moves strictly past `since` so staleStamp recognizes unchanged files. */
async function waitPastTick(root: string, since: number): Promise<void> {
  const probe = join(root, "..", `tick-${Date.now()}-${Math.random().toString(16).slice(2)}`);
  for (;;) {
    await writeFile(probe, "");
    const info = await lstat(probe);
    if (Math.max(info.mtimeMs, info.ctimeMs) > since) return;
  }
}

describe("turn-end walk hot-loop work", () => {
  it("joins each entry once, skips language lookup on unchanged files, and still stats every file", async () => {
    const outer = await realpath(await mkdtemp(join(tmpdir(), "rerail-walk-hot-")));
    folders.push(outer);
    const repo = join(outer, "repo");
    const externalState = join(outer, "external-state");
    await mkdir(repo);
    await mkdir(externalState);

    const dirs = 6;
    const filesPerDir = 20;
    const totalFiles = dirs * filesPerDir;
    let latestStamp = 0;
    for (let d = 0; d < dirs; d += 1) {
      const dir = join(repo, "src", `d${d}`);
      await mkdir(dir, { recursive: true });
      for (let f = 0; f < filesPerDir; f += 1) {
        const file = join(dir, `f${f}.ts`);
        await writeFile(file, `export const v_${d}_${f} = ${f};\n`);
        const info = await lstat(file);
        latestStamp = Math.max(latestStamp, info.mtimeMs, info.ctimeMs);
      }
    }
    await waitPastTick(repo, latestStamp);

    const audited: string[] = [];
    const auditor: CodeRuleAuditor = {
      openWorkspace: vi.fn(async () => undefined),
      acceptsPath: () => true,
      auditGeneratedEdits: async (_session, batch: CodeRuleEditBatch) => {
        for (const edit of batch.edits) audited.push(edit.path);
        return { revision: batch.revision, disposition: "continue", violations: [], failures: [] };
      },
      close: vi.fn(async () => undefined),
    };
    const bridge = new CodeRuleBridge(repo, auditor, { rerailState: [externalState] });
    bridges.push(bridge);
    await bridge.openWorkspace("s-hot");
    await bridge.checkpoint("turn");
    await waitPastTick(repo, Date.now());

    // Measure an unchanged turn-end walk over all 120 files.
    counts.watchPrefix = repo;
    counts.joinsUnderRoot = 0;
    counts.lstatsUnderRoot = 0;
    counts.languageCalls = 0;

    await bridge.checkpoint("turn");

    // Every file must still be statted (turn-end reads every file).
    expect(counts.lstatsUnderRoot).toBeGreaterThanOrEqual(totalFiles);
    // Each directory entry (120 files + 7 folders = 127) must be joined once, not twice (>250 on main).
    expect(counts.joinsUnderRoot).toBeLessThanOrEqual(160);
    // Unchanged files reuse their previous observation without re-running languageOfPath (120 on main).
    expect(counts.languageCalls).toBe(0);
    expect(audited).toEqual([]);

    // Editing one file must still be detected immediately and only run languageOfPath for that changed file.
    counts.languageCalls = 0;
    const edited = join(repo, "src", "d0", "f0.ts");
    await writeFile(edited, "export const v_0_0 = 999;\n");
    await bridge.checkpoint("turn");
    expect(audited).toEqual(["src/d0/f0.ts"]);
    expect(counts.languageCalls).toBe(1);
  });

  it("still excludes rerailState inside the workspace, including a sibling session added mid-lifetime", async () => {
    const outer = await realpath(await mkdtemp(join(tmpdir(), "rerail-walk-state-")));
    folders.push(outer);
    const repo = join(outer, "repo");
    const stateA = join(repo, "a-state");
    const stateB = join(repo, "z-state");
    await mkdir(join(repo, "src"), { recursive: true });
    await mkdir(stateA, { recursive: true });
    await mkdir(stateB, { recursive: true });
    await writeFile(join(repo, "src", "app.ts"), "export const a = 1;\n");
    await writeFile(join(stateA, "db.ts"), "export const s = 1;\n");

    const auditedA: string[] = [];
    const readers: SessionReaders = new CheckoutReaders();
    const makeAuditor = (out: string[]): CodeRuleAuditor => ({
      openWorkspace: vi.fn(async () => undefined),
      acceptsPath: () => true,
      auditGeneratedEdits: async (_session, batch: CodeRuleEditBatch) => {
        for (const edit of batch.edits) out.push(edit.path);
        return { revision: batch.revision, disposition: "continue", violations: [], failures: [] };
      },
      close: vi.fn(async () => undefined),
    });

    const bridgeA = new CodeRuleBridge(repo, makeAuditor(auditedA), { readers, rerailState: [stateA] });
    bridges.push(bridgeA);
    await bridgeA.openWorkspace("s-a");
    await bridgeA.checkpoint("turn");

    const bridgeB = new CodeRuleBridge(repo, makeAuditor([]), { readers, rerailState: [stateB] });
    bridges.push(bridgeB);

    await waitPastTick(repo, Date.now());
    await writeFile(join(stateA, "db.ts"), "export const s = 2;\n");
    await writeFile(join(stateB, "other.ts"), "export const b = 2;\n");
    await writeFile(join(repo, "src", "app.ts"), "export const a = 2;\n");

    // Join sibling session B deterministically at lstat(stateB), after bridgeA's walk has built its
    // keptByRerail matcher and strictly before #expandDirectory(stateB) examines z-state/other.ts.
    let joinedMidWalk = false;
    counts.onLstat = async target => {
      if (!joinedMidWalk && target === stateB) {
        joinedMidWalk = true;
        await bridgeB.openWorkspace("s-b");
      }
    };
    await bridgeA.checkpoint("turn");
    counts.onLstat = undefined;

    expect(joinedMidWalk).toBe(true);
    expect(auditedA).toEqual(["src/app.ts"]);
  });
});
