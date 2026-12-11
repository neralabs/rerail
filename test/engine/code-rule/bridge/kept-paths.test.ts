import { mkdir, writeFile } from "node:fs/promises";
import { dirname, join, sep } from "node:path";
import { expect, it, vi } from "vitest";
import { WorktreeView, WorktreeWalks } from "../../../../src/engine/code-rule/worktree-walks.js";
import { checkoutsAt, createBridge, git, registerBridgeCleanup, workingIn, workspace } from "./support/bridge-harness.js";
import { CheckedStrings, readHeapStrings } from "./support/heap-strings.js";

registerBridgeCleanup();

// Keep names long enough for V8 to slice them. The root names have no separators for Windows to replace.
const paths = Array.from({ length: 10 }, (_, file) => [
  `module_at_checkout_root_${file}.py`,
  `src/module_in_a_subdirectory_${file}.py`,
]).flat();

async function populate(root: string, watched: string): Promise<void> {
  for (const path of paths) {
    const file = join(root, path);
    await mkdir(dirname(file), { recursive: true });
    await writeFile(file, "value = 1\n");
  }
  git(root, "init", "--quiet");
  git(root, "add", ".");
  git(root, "commit", "--quiet", "-m", "seed");
  git(root, "worktree", "add", "--quiet", "--detach", watched);
}

it("does not keep absolute file paths behind a watched checkout's relative paths", async () => {
  const folder = await workspace();
  const root = join(folder, "main");
  const watched = join(folder, "watched");
  await populate(root, watched);
  const walks = new WorktreeWalks({ gapMs: 0 });
  const bridge = createBridge(root, {
    openWorkspace: async () => undefined,
    acceptsPath: path => path.endsWith(".py"),
    auditGeneratedEdits: async (_session, { revision }) => ({ revision, disposition: "continue", violations: [], failures: [] }),
    close: async () => undefined,
    ...checkoutsAt(root, [watched]),
  }, { worktreeWalks: walks, checkouts: workingIn(watched) });
  const names = new CheckedStrings();
  // Drop the spy's recorded calls before taking the heap snapshot.
  {
    using take = vi.spyOn(WorktreeView.prototype, "take");
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
    await walks.idle();
    const sources = take.mock.lastCall?.[1].sources;
    const keys = [...sources?.keys() ?? []];
    const valuePaths = Array.from(sources?.values() ?? [], source => source.path);
    const expected = [...paths].sort();
    expect(keys.sort()).toEqual(expected);
    expect(valuePaths.sort()).toEqual(expected);
    names.push(...keys, ...valuePaths);
  }
  // Names joined from a copied folder and a sliced basename are not themselves slices of the absolute path.
  const prefix = `${watched.replaceAll(sep, "/")}/`;
  const kept = await readHeapStrings(names);
  expect(kept.filter(({ backing }) => backing?.replaceAll(sep, "/").includes(prefix))).toHaveLength(0);
}, 30_000);
