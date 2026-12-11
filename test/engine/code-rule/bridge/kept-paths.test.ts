import { mkdir, writeFile } from "node:fs/promises";
import { dirname, join, sep } from "node:path";
import { expect, it } from "vitest";
import { RepositoryWorktreeWalks } from "../../../../src/engine/code-rule/worktree-walks.js";
import { checkoutsAt, createBridge, git, registerBridgeCleanup, repositoryPath, workingIn, workspace } from "./support/bridge-harness.js";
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
  const repository = new RepositoryWorktreeWalks({ gapMs: 0 });
  const bridge = createBridge(root, {
    openWorkspace: async () => undefined,
    acceptsPath: path => path.endsWith(".py"),
    auditGeneratedEdits: async (_session, { revision }) => ({ revision, disposition: "continue", violations: [], failures: [] }),
    close: async () => undefined,
    ...checkoutsAt(root, [watched]),
  }, { worktreeWalks: () => repository.of(root), readers: repository.readers, checkouts: workingIn(watched) });
  await bridge.openWorkspace("session-1");
  await bridge.settleWalk();
  await bridge.settleWorktreeWalk();
  const sources = repository.readers.at(root)?.state.view.snapshot(repositoryPath(root, watched))?.sources;
  const keys = [...sources?.keys() ?? []];
  const valuePaths = Array.from(sources?.values() ?? [], source => source.path);
  const expected = [...paths].sort();
  expect(keys.sort()).toEqual(expected);
  expect(valuePaths.sort()).toEqual(expected);

  const names = new CheckedStrings();
  names.push(...keys, ...valuePaths);
  // The watched checkout can borrow a path from the reader, so reject absolute backings from either checkout.
  const prefix = `${folder.replaceAll(sep, "/")}/`;
  const kept = await readHeapStrings(names);
  expect(kept.filter(({ backing }) => backing?.replaceAll(sep, "/").includes(prefix))).toHaveLength(0);
}, 30_000);
