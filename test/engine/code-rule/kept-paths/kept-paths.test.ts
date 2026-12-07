import { execFileSync } from "node:child_process";
import { mkdir, mkdtemp, realpath, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve, sep } from "node:path";
import { getHeapSnapshot } from "node:v8";
import { expect, it } from "vitest";
import { ownCheckouts } from "../../../../src/engine/code-rule/attribution/registrations.js";
import { CodeRuleBridge } from "../../../../src/engine/code-rule/code-rule-bridge.js";
import type { CodeRuleAuditor } from "../../../../src/engine/code-rule/code-rule.js";
import { WorktreeWalks } from "../../../../src/engine/code-rule/worktree-walks.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";

// Keep names long enough for V8 to slice them. The root names have no separators for Windows to replace.
const paths = Array.from({ length: 10 }, (_, file) => [
  `module_at_checkout_root_${file}.py`,
  `src/module_in_a_subdirectory_${file}.py`,
]).flat();

function git(cwd: string, ...args: string[]): void {
  execFileSync("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", ...args], { cwd, stdio: "ignore" });
}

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

function session(root: string, watched: string, walks: WorktreeWalks): CodeRuleBridge {
  const checkoutOf = (path: string): string => resolve(root, path).startsWith(`${watched}${sep}`) ? watched : root;
  const auditor: CodeRuleAuditor = {
    openWorkspace: async () => undefined,
    acceptsPath: path => path.endsWith(".py"),
    auditGeneratedEdits: async (_session, { revision }) => ({ revision, disposition: "continue", violations: [], failures: [] }),
    close: async () => undefined,
    sourceRoot: checkoutOf,
    workingCheckout: checkoutOf,
  };
  const checkouts = ownCheckouts();
  checkouts.register(watched);
  return new CodeRuleBridge(root, auditor, { worktreeWalks: walks, checkouts });
}

interface HeapSnapshot {
  readonly snapshot: { readonly meta: { readonly node_fields: string[]; readonly node_types: [string[], ...unknown[]] } };
  readonly nodes: number[];
  readonly strings: string[];
}

async function keptAbsolutePaths(checkout: string): Promise<number> {
  const chunks: Buffer[] = [];
  for await (const chunk of getHeapSnapshot()) chunks.push(chunk);
  const heap: HeapSnapshot = JSON.parse(Buffer.concat(chunks).toString("utf8"));
  const { node_fields: fields, node_types: [kinds] } = heap.snapshot.meta;
  const type = fields.indexOf("type");
  const name = fields.indexOf("name");
  const string = kinds.indexOf("string");
  expect(Math.min(type, name, string)).toBeGreaterThanOrEqual(0);
  // The snapshot runs a collection first. Build the expected absolute paths afterwards so the test cannot keep them.
  const absolute = new Set(paths.map(path => join(checkout, path)));
  let kept = 0;
  for (let node = 0; node < heap.nodes.length; node += fields.length) {
    // V8 flattens a string before slicing it. The parent of a slice is a plain string with the full path.
    if (heap.nodes[node + type] === string && absolute.has(heap.strings[heap.nodes[node + name]!]!)) kept += 1;
  }
  return kept;
}

it("does not keep absolute file paths behind a watched checkout's relative paths", async () => {
  const folder = await realpath(await mkdtemp(join(tmpdir(), "rerail-kept-paths-")));
  const root = join(folder, "main");
  const watched = join(folder, "watched");
  const walks = new WorktreeWalks({ gapMs: 0 });
  const bridge = session(root, watched, walks);
  try {
    await populate(root, watched);
    await bridge.openWorkspace("session-1");
    await bridge.checkpoint("turn");
    await bridge.settleWorktreeWalk();
    await walks.idle();
    expect(walks.observations()).toBe(paths.length);
    expect(await keptAbsolutePaths(watched)).toBe(0);
  } finally {
    await bridge.close();
    await removeFolder(folder);
  }
}, 30_000);
