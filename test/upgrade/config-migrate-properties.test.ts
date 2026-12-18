/**
 * Properties of `rerail config migrate` over repositories as 0.2.x left them (`test/support/upgrade/worlds.ts`): two
 * nested repository packs and published ones in `.rerail/packs.json`, valid and broken, with and without a
 * `.rerail/rerail.json`. The fast tier runs a few dozen seeds; the fuzz workflow runs the same file over many more
 * (`RERAIL_UPGRADE_SEEDS`). A failure names its seed: `RERAIL_UPGRADE_SEEDS=<seed>-<seed>` runs that case alone.
 *
 * - No loss and ids kept: a move puts every entry of `.rerail/packs.json` into `packs`, as written and in order; a
 *   refusal changes no file and says why; no rule file changes either way.
 * - Idempotence: a second run changes nothing, byte for byte, and succeeds when the first did.
 * - A crash at any change, then a run: the tree a run without the crash leaves.
 * - Determinism: the same repository in another folder, and with `.rerail/packs.json`'s line endings swapped, migrates
 *   to the same bytes and says the same.
 */
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import { mkdtempSync, readFileSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
vi.mock("node:fs", { spy: true });
import { runConfigCommand } from "../../src/cli/config/config-cli.js";
import { removeFolderSync } from "../support/platform/remove-folder.js";
import { crashes } from "../support/upgrade/crash.js";
import { random, upgradeSeeds } from "../support/upgrade/random.js";
import { readTree, treeChanges, writeTree, type Tree, type TreeEntry } from "../support/upgrade/trees.js";
import { repositoryWorld, type RepositoryWorld } from "../support/upgrade/worlds.js";

const roots: string[] = [];
afterEach(() => {
  for (const root of roots.splice(0)) removeFolderSync(root);
});

/** `world`'s tree in a new Git repository of its own (no commit: the command reads the working tree). */
function planted(tree: Tree): string {
  const root = realpathSync(mkdtempSync(join(tmpdir(), "rerail-upgrade-config-")));
  roots.push(root);
  execFileSync("git", ["init", "--quiet", "--initial-branch=main"], { cwd: root });
  writeTree(root, tree);
  return root;
}

/** `rerail config migrate` in `root`: its exit code and what it printed, with `root` written as `<root>`. */
async function migrate(root: string): Promise<{ status: number; out: string }> {
  const out: string[] = [];
  const status = await runConfigCommand(["migrate"], () => "usage", { cwd: root, out: { write: text => out.push(text) }, env: {} });
  return { status, out: out.join("").replaceAll(root, "<root>") };
}

/** A file of a tree `readTree` read (its bytes, one character each) as UTF-8 text. */
function textOf(entry: TreeEntry | undefined): string {
  if (typeof entry !== "string") throw new Error(`not a file: ${JSON.stringify(entry)}`);
  return Buffer.from(entry, "latin1").toString("utf8");
}

/** Why `after`, the tree a run left from `before`, breaks no-loss, or undefined when it keeps it. */
function lossIn(world: RepositoryWorld, before: Tree, after: Tree, run: { status: number; out: string }): string | undefined {
  const changes = treeChanges(before, after);
  const changed = changes.map(line => line.slice(2).split(" ")[0]!);
  const outside = changed.filter(path => path !== ".rerail/packs.json" && path !== ".rerail/rerail.json");
  if (outside.length > 0) return `changed files it does not own: ${outside.join(", ")}`;
  if (run.status !== 0) {
    if (changes.length > 0) return `exited ${run.status} and still changed ${changed.join(", ")}`;
    return run.out.trim() === "" ? "refused without saying why" : undefined;
  }
  if (!run.out.includes("Moved")) {
    // Nothing to move: at most `core` of the manifest changes.
    if (after[".rerail/packs.json"] !== before[".rerail/packs.json"]) return "said nothing to move and changed .rerail/packs.json";
    if (after[".rerail/rerail.json"] === before[".rerail/rerail.json"]) return undefined;
    const was = JSON.parse(textOf(before[".rerail/rerail.json"]).replace(/^\uFEFF/u, "")) as Record<string, unknown>;
    const is = JSON.parse(textOf(after[".rerail/rerail.json"])) as Record<string, unknown>;
    return JSON.stringify({ ...was, core: is.core }) === JSON.stringify(is) ? undefined : `changed more than core: ${JSON.stringify(was)} => ${JSON.stringify(is)}`;
  }
  if (after[".rerail/packs.json"] !== undefined) return "moved the packs and left .rerail/packs.json";
  const written = JSON.parse(textOf(after[".rerail/rerail.json"])) as { packs?: unknown };
  if (JSON.stringify(written.packs) !== JSON.stringify(world.packsEntries)) {
    return `the packs moved differ from those listed: ${JSON.stringify(world.packsEntries)} => ${JSON.stringify(written.packs)}`;
  }
  return undefined;
}

/**
 * The counterexamples found and not fixed yet, each by the regression test below that pins it: a crash point's
 * difference that one of these explains is that counterexample again, and every other one fails the property. The
 * fix of one removes its entry here and turns its regression test from `it.fails` to `it`.
 */
const KNOWN: readonly { readonly id: string; readonly explains: (crashedAt: string, changes: readonly string[]) => boolean }[] = [
  {
    // U-F1: a crash once .rerail/rerail.json is in place and before .rerail/packs.json is gone leaves both files, which
    // every reader refuses, and the run after it refuses to finish the move.
    id: "U-F1",
    explains: (crashedAt, changes) => crashedAt.startsWith("rmSync(") && crashedAt.endsWith("/.rerail/packs.json)") && changes.length === 1 && changes[0]!.startsWith("+ .rerail/packs.json "),
  },
  {
    // U-F2: a crash while .rerail/rerail.json's new text is written beside it leaves that file in the repository, and the
    // run after it neither removes nor reuses it.
    id: "U-F2",
    explains: (_crashedAt, changes) => changes.length > 0 && changes.every(line => /^\+ \.rerail\/rerail\.json\.\d+\.[0-9a-f-]{36}\.tmp /u.test(line)),
  },
];

/** `tree` with `.rerail/packs.json`'s line endings swapped (CRLF for LF, LF for CRLF). */
function lineEndingsSwapped(tree: Tree): Tree {
  const text = tree[".rerail/packs.json"];
  if (typeof text !== "string") return tree;
  return { ...tree, ".rerail/packs.json": text.includes("\r\n") ? text.replaceAll("\r\n", "\n") : text.replaceAll("\n", "\r\n") };
}

describe("rerail config migrate over drawn 0.2.x repositories", () => {
  it.each(upgradeSeeds(20))("keeps every pack entry, is idempotent and deterministic (seed %i)", async seed => {
    const world = repositoryWorld(random(seed), seed);
    const root = planted(world.tree);
    const before = readTree(root);
    const first = await migrate(root);
    const after = readTree(root);
    expect(lossIn(world, before, after, first), `seed ${seed}: ${first.out}`).toBeUndefined();

    const second = await migrate(root);
    expect(treeChanges(after, readTree(root)), `seed ${seed}: a second run changed the tree (${second.out})`).toEqual([]);
    if (first.status === 0) expect(second.status, `seed ${seed}: ${second.out}`).toBe(0);

    const elsewhere = planted(world.tree);
    const again = await migrate(elsewhere);
    expect(again, `seed ${seed}: the same repository elsewhere`).toEqual(first);
    expect(treeChanges(after, readTree(elsewhere)), `seed ${seed}: the same repository elsewhere`).toEqual([]);

    const swapped = planted(lineEndingsSwapped(world.tree));
    const swappedRun = await migrate(swapped);
    expect(swappedRun.status, `seed ${seed}: line endings swapped: ${swappedRun.out}`).toBe(first.status);
    expect(readTree(swapped)[".rerail/rerail.json"], `seed ${seed}: line endings swapped`).toBe(after[".rerail/rerail.json"]);
  });

  it.each(upgradeSeeds(8))("leaves, after a crash at any change and a run, the tree a run without the crash leaves (seed %i)", async seed => {
    const world = repositoryWorld(random(seed), seed);
    const clean = planted(world.tree);
    const { record } = await crashes(fs, () => migrate(clean));
    const expected = readTree(clean);
    const differing: string[] = [];
    for (let at = 0; at < record.points.length; at += 1) {
      for (const partial of [false, true]) {
        const root = planted(world.tree);
        const crashed = await crashes(fs, () => migrate(root), { at, partial });
        expect(crashed.record.died).toBe(true);
        const rerun = await migrate(root);
        const changes = treeChanges(expected, readTree(root));
        if (changes.length > 0 && !KNOWN.some(known => known.explains(record.points[at]!, changes))) differing.push(`crash at ${record.points[at]}${partial ? " (half written)" : ""}, then a run (${rerun.status}: ${rerun.out.trim().split("\n").at(-1)}): ${changes.join("; ")}`);
      }
    }
    expect(differing, `seed ${seed}`).toEqual([]);
  });
});

/**
 * The counterexamples the properties found, each minimised to one published pack, so the fix is seen on its own. Each is
 * `it.fails` while {@link KNOWN} lists it; its fix makes it `it` and removes the entry.
 */
describe("rerail config migrate's counterexamples", () => {
  const ONE_PACK: Tree = { ".rerail/packs.json": `${JSON.stringify({ schema: "rerail.packs/1", packs: [{ id: "complexity", version: "0.1.9" }] })}\n` };

  /** The tree a run without a crash leaves, and the tree a crash at the first point `matches` names then a run leave. */
  async function crashedThenRun(matches: (point: string) => boolean): Promise<{ expected: Tree; after: Tree; rerun: { status: number; out: string } }> {
    const clean = planted(ONE_PACK);
    const { record } = await crashes(fs, () => migrate(clean));
    const at = record.points.findIndex(matches);
    expect(at, record.points.join("\n")).toBeGreaterThanOrEqual(0);
    const root = planted(ONE_PACK);
    await crashes(fs, () => migrate(root), { at });
    const rerun = await migrate(root);
    return { expected: readTree(clean), after: readTree(root), rerun };
  }

  // U-F1 (config slice): the run after the crash finds the manifest listing what .rerail/packs.json lists, and finishes
  // the move by removing .rerail/packs.json.
  it.fails("U-F1: finishes the move after a crash between writing .rerail/rerail.json and removing .rerail/packs.json", async () => {
    const { expected, after, rerun } = await crashedThenRun(point => point.startsWith("rmSync(") && point.endsWith("/.rerail/packs.json)"));
    expect(rerun.status, rerun.out).toBe(0);
    expect(treeChanges(expected, after)).toEqual([]);
  });

  // U-F2 (config slice; the shared writer is src/engine/file-replace.ts): no file of the crashed write stays in the
  // repository, where `git add -A` would commit it.
  it.fails("U-F2: leaves no temporary file in .rerail/ after a crash while .rerail/rerail.json is written", async () => {
    const { expected, after } = await crashedThenRun(point => point.startsWith("renameSync("));
    expect(treeChanges(expected, after)).toEqual([]);
  });
});
