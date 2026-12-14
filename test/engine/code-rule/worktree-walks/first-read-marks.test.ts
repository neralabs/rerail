/**
 * A file written into another worktree before the walk of the other worktrees first reads it. That read is the
 * worktree's baseline, so no rule checks the file and nothing records it. The session's record names the worktree among
 * the places its walks could not check when that read finds a file changed since the session opened that Git did not
 * write and no call of the session that ran there wrote. A later read, and Git's own files, mark nothing.
 */
import { execFileSync } from "node:child_process";
import { lstat, mkdir, mkdtemp, realpath, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, relative, resolve, sep } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { CodeRuleBridge, type DiscoveryGap, type SessionReaders } from "../../../../src/engine/code-rule/code-rule-bridge.js";
import type { CodeRuleAuditor, CodeRuleEditBatch } from "../../../../src/engine/code-rule/code-rule.js";
import { CheckoutReaders } from "../../../../src/engine/code-rule/attribution/checkout-reader.js";
import { RepositoryClaims } from "../../../../src/engine/code-rule/attribution/claims.js";
import { CheckoutRegistrations } from "../../../../src/engine/code-rule/attribution/registrations.js";
import { WorktreeWalks } from "../../../../src/engine/code-rule/worktree-walks.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";
import { effectOf } from "../../../support/engine/tool-effects.js";

/** Run before an `lstat` of the path, the first one first: a case holds a walk at a worktree's folder with it. */
const lstats = vi.hoisted(() => new Map<string, Array<() => Promise<void>>>());
vi.mock("node:fs/promises", async importOriginal => {
  const actual = await importOriginal<typeof import("node:fs/promises")>();
  const held = (async (...args: Parameters<typeof actual.lstat>) => {
    await lstats.get(String(args[0]))?.shift()?.();
    return await actual.lstat(...args);
  }) as typeof actual.lstat;
  return { ...actual, lstat: held };
});

/** The reason the record gives, as a person reads it beside the worktree's path: its code, then what to run. */
const NOT_CHECKED = "UNCHECKED_FIRST_READ: Files changed here before Rerail first read this worktree were not checked; `rerail scan --repo <this worktree> --scope git-diff` checks them";

const bridges: CodeRuleBridge[] = [];
const folders: string[] = [];
afterEach(async () => {
  lstats.clear();
  await Promise.all(bridges.splice(0).map(async bridge => await bridge.close()));
  await Promise.all(folders.splice(0).map(async path => await removeFolder(path)));
});

function git(cwd: string, ...args: string[]): void {
  execFileSync("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", ...args], { cwd, stdio: "ignore" });
}

async function folder(): Promise<string> {
  const path = await mkdtemp(join(tmpdir(), "rerail-first-read-"));
  folders.push(path);
  await mkdir(join(path, "src"));
  return await realpath(path);
}

/** Waits until the file system's clock has passed every stamp under `paths`: a later write is stamped after them. */
async function clockAfter(...paths: string[]): Promise<void> {
  const since = Math.max(...await Promise.all(paths.map(async path => { const info = await lstat(path); return Math.max(info.mtimeMs, info.ctimeMs); })));
  const probe = await folder();
  for (;;) {
    await writeFile(join(probe, "tick"), "");
    const info = await lstat(join(probe, "tick"));
    if (Math.max(info.mtimeMs, info.ctimeMs) > since) return;
  }
}

/** A repository on `main` with a branch `other`, which adds `src/new.py`, a file a rule would steer on. */
async function repository(): Promise<string> {
  const root = await folder();
  await writeFile(join(root, "src", "a.py"), "old\n");
  git(root, "init", "--quiet", "--initial-branch=main");
  git(root, "config", "core.autocrlf", "false");
  git(root, "add", ".");
  git(root, "commit", "--quiet", "-m", "seed");
  git(root, "switch", "--quiet", "-c", "other");
  await writeFile(join(root, "src", "new.py"), "violation\n");
  git(root, "add", ".");
  git(root, "commit", "--quiet", "-m", "other");
  git(root, "switch", "--quiet", "main");
  await clockAfter(join(root, "src", "a.py"));
  return root;
}

/** What the auditor got, and the places the session's record was told its walks could not check. */
interface Seen {
  readonly audited: Array<{ session: string; path: string; attribution: string }>;
  readonly told: Map<string, DiscoveryGap[]>;
}

/**
 * Sessions on `root` through one shared walk, each with what it was told, which is the session's record a bridge reads
 * as it opens, and each watching the worktrees it works in (`registrations`). The registrations, the folders' readers and
 * the repository's claims are shared as the daemon shares them. A worktree is a checkout once `roots` names it: `add`
 * adds one at `place` and names it, `remove` removes it and names it no more.
 */
async function sessions(root: string) {
  const place = join(await folder(), "w");
  const roots: string[] = [];
  const seen: Seen = { audited: [], told: new Map() };
  const walks = new WorktreeWalks({ gapMs: 0 });
  const registrations = new CheckoutRegistrations();
  const readers: SessionReaders = new CheckoutReaders();
  const claims = new RepositoryClaims();
  // As the router does: a path's checkout is the worktree that holds it, else the repository's, and every one may run rules.
  const checkoutOf = (path: string): string => roots.find(known => resolve(root, path).startsWith(`${known}${sep}`)) ?? root;
  const extra: Partial<CodeRuleAuditor> = { sourceRoot: checkoutOf, workingCheckout: checkoutOf };
  const open = async (sessionId: string, resume?: Awaited<ReturnType<CodeRuleBridge["walkResume"]>>) => {
    const auditGeneratedEdits = async (session: string, batch: CodeRuleEditBatch) => {
      for (const edit of batch.edits) seen.audited.push({ session, path: edit.path, attribution: batch.attributed?.attribution ?? "none" });
      return { revision: batch.revision, disposition: "continue" as const, violations: [], failures: [] };
    };
    const auditor: CodeRuleAuditor = { openWorkspace: vi.fn(async () => undefined), acceptsPath: () => true, auditGeneratedEdits, close: vi.fn(async () => undefined), ...extra };
    const bridge = new CodeRuleBridge(root, auditor, {
      worktreeWalkGapMs: 0, worktreeWalks: walks, readers, claims,
      checkouts: { register: checkout => registrations.register(sessionId, checkout), registered: () => registrations.of(sessionId) },
      onDiscoveryGaps: gaps => { seen.told.set(sessionId, [...seen.told.get(sessionId) ?? [], ...gaps]); },
      recordedDiscoveryGaps: (session, limit) => (seen.told.get(session) ?? []).slice(0, limit),
      ...(resume === undefined ? {} : { resume }),
    });
    bridges.push(bridge);
    await bridge.openWorkspace(sessionId);
    return bridge;
  };
  const add = async (): Promise<string> => {
    git(root, "worktree", "add", "--quiet", place, "other");
    const worktree = await realpath(place);
    roots.push(worktree);
    return worktree;
  };
  const remove = (): void => {
    git(root, "worktree", "remove", "--force", place);
    roots.length = 0;
  };
  /** Adds a worktree of `other`'s commit at `name` beside the first one, listed after it, and its name for the session. */
  const addBeside = async (name: string): Promise<{ worktree: string; named: string }> => {
    const at = join(dirname(place), name);
    git(root, "worktree", "add", "--quiet", "--detach", at, "other");
    roots.push(await realpath(at));
    return { worktree: roots.at(-1)!, named: relative(root, at).split(sep).join("/") };
  };
  return { open, add, addBeside, remove, registrations, seen, named: relative(root, place).split(sep).join("/") };
}

/** Each session's turn end, then the shared walk settled, twice: a worktree's first read, then the read after it. */
async function settle(...bridges: CodeRuleBridge[]): Promise<void> {
  for (let pass = 0; pass < 2; pass += 1) {
    for (const bridge of bridges) {
      await bridge.checkpoint("turn");
      await bridge.settleWorktreeWalk();
    }
  }
}

/**
 * Settles `bridges` with `act` run as the walk's first read of `worktree` reaches its `src` folder, before it lists it:
 * what `act` writes there is in that read, and in no read before it.
 */
async function atFirstRead(worktree: string, act: () => Promise<void>, ...bridges: CodeRuleBridge[]): Promise<void> {
  let acted = false;
  lstats.set(join(worktree, "src"), [async () => { await act(); acted = true; }]);
  await settle(...bridges);
  expect(acted).toBe(true);
}

/** A shell call of `bridge` that ran in `cwd` and did `run`. */
async function command(bridge: CodeRuleBridge, run: () => Promise<void>, cwd: string, id = "shell-1"): Promise<void> {
  await bridge.begin(id, effectOf("shell", { command: "./run.sh" }), { command: "./run.sh" }, undefined, cwd);
  await run();
  await bridge.finish(id);
}

const places = (seen: Seen, session: string) => (seen.told.get(session) ?? []).map(({ path, reason }) => ({ path, reason }));

describe("a worktree's first read", () => {
  it.each([{ order: "begun before the command", before: true }, { order: "begun after it", before: false }])(
    "marks the session's record with the worktree once when the session's command, run in its own folder, wrote there before that read, in a walk $order",
    async ({ before }) => {
      const root = await repository();
      const { open, add, registrations, seen, named } = await sessions(root);
      const worktree = await add();
      // The session worked in the worktree before: its walks read it.
      registrations.register("session-1", worktree);
      const bridge = await open("session-1");
      const write = async () => {
        await bridge.begin("shell-1", effectOf("shell", { command: "./run.sh" }), { command: "./run.sh" }, undefined, root);
        await writeFile(join(worktree, "src", "steer_bad.py"), "violation\n");
      };
      if (before) await atFirstRead(worktree, write, bridge);
      else await write();
      await bridge.finish("shell-1");
      await settle(bridge);
      const { failures } = await bridge.checkpoint("turn");
      expect(seen.audited).toEqual([]);
      expect(places(seen, "session-1")).toEqual([{ path: named, reason: NOT_CHECKED }]);
      expect(failures.map(failure => failure.message)).toEqual([`${named}: ${NOT_CHECKED}`]);
    },
  );

  // The read cannot tell an editor's file from one a session's command wrote, so every session it is the first read of
  // is marked, the one with no call running too.
  it("marks the record of each session whose first read finds a file another writer put there", async () => {
    const root = await repository();
    const { open, add, registrations, seen, named } = await sessions(root);
    const worktree = await add();
    for (const session of ["session-1", "session-2"]) registrations.register(session, worktree);
    const [first, second] = [await open("session-1"), await open("session-2")];
    await atFirstRead(worktree, async () => { await writeFile(join(worktree, "src", "editor.py"), "violation\n"); }, first, second);
    await settle(first, second);
    const marked = [{ path: named, reason: NOT_CHECKED }];
    expect({ audited: seen.audited, first: places(seen, "session-1"), second: places(seen, "session-2") })
      .toEqual({ audited: [], first: marked, second: marked });
  });

  // Two worktrees first read: the walk's take has a part for each, in the order the session registered them.
  it("marks the worktree of a take's second part when its first read finds a file no call wrote there, and no other place", async () => {
    const root = await repository();
    const { open, add, addBeside, registrations, seen } = await sessions(root);
    registrations.register("session-1", await add());
    const second = await addBeside("w2");
    registrations.register("session-1", second.worktree);
    const bridge = await open("session-1");
    await atFirstRead(second.worktree, async () => { await writeFile(join(second.worktree, "src", "editor.py"), "violation\n"); }, bridge);
    expect({ audited: seen.audited, record: places(seen, "session-1") })
      .toEqual({ audited: [], record: [{ path: second.named, reason: NOT_CHECKED }] });
  });

  // A place is its path and its reason's code: the place a record holds under that code in other words, as a Rerail
  // whose sentence reads otherwise wrote it, is this place, so a reopened session records it once.
  it("records nothing again for a session whose record holds the worktree under the reason's code in other words", async () => {
    const root = await repository();
    const { open, add, registrations, seen, named } = await sessions(root);
    const worktree = await add();
    registrations.register("session-1", worktree);
    const older = { boundary: "turn" as const, path: named, reason: "UNCHECKED_FIRST_READ: Other words", key: "" };
    seen.told.set("session-1", [older]);
    const bridge = await open("session-1");
    await atFirstRead(worktree, async () => { await writeFile(join(worktree, "src", "editor.py"), "violation\n"); }, bridge);
    const { failures } = await bridge.checkpoint("turn");
    expect({ record: places(seen, "session-1"), said: failures.map(failure => failure.message) })
      .toEqual({ record: [{ path: named, reason: older.reason }], said: [`${named}: ${NOT_CHECKED}`] });
  });

  it("marks nothing and records nothing of the files Git writes as the session's command adds the worktree", async () => {
    const root = await repository();
    const { open, add, seen } = await sessions(root);
    const bridge = await open("session-1");
    await settle(bridge);
    let worktree = "";
    await command(bridge, async () => { worktree = await add(); }, root);
    // The session's next call runs there and writes nothing: it registers the worktree, which the walk after it reads first.
    await command(bridge, async () => undefined, worktree, "shell-2");
    await settle(bridge);
    expect({ audited: seen.audited, told: places(seen, "session-1") }).toEqual({ audited: [], told: [] });
  });

  // The command that registers the worktree ran there: what it wrote before the worktree's first read is the session's.
  it.each([{ registered: "by that command", before: false }, { registered: "before it", before: true }])(
    "takes as the session's own, unmarked, a file its command wrote there from a folder in that worktree, registered $registered",
    async ({ before }) => {
      const root = await repository();
      const { open, add, registrations, seen } = await sessions(root);
      const worktree = await add();
      if (before) registrations.register("session-1", worktree);
      const bridge = await open("session-1");
      const file = join(worktree, "src", "steer_bad.py");
      await command(bridge, async () => { await writeFile(file, "violation\n"); }, worktree);
      await settle(bridge);
      expect({ audited: seen.audited, told: places(seen, "session-1") })
        .toEqual({ audited: [{ session: "session-1", path: relative(root, file).split(sep).join("/"), attribution: "writer" }], told: [] });
    },
  );
});

describe("a later read of a worktree", () => {
  /** The one audit a change no agent claims at `file` has: unattributed, by `session`. */
  const unattributed = (root: string, session: string, file: string) => [{ session, path: relative(root, file).split(sep).join("/"), attribution: "unattributed" }];

  // A command run in the session's own folder claims no write in another checkout (C9): no agent's change, it is audited
  // once as unattributed (docs/attribution-registry.md, C14), and a later read marks nothing.
  it("records as unattributed, and marks nothing, what the session's command wrote there from its own folder after the first read", async () => {
    const root = await repository();
    const { open, add, registrations, seen } = await sessions(root);
    const worktree = await add();
    registrations.register("session-1", worktree);
    const bridge = await open("session-1");
    await settle(bridge);
    const file = join(worktree, "src", "steer_bad.py");
    await command(bridge, async () => { await writeFile(file, "violation\n"); }, root);
    await settle(bridge);
    expect({ audited: seen.audited, told: places(seen, "session-1") }).toEqual({ audited: unattributed(root, "session-1", file), told: [] });
  });

  it("marks neither of two sessions that read the worktree before a write made there while the second's call ran in its own folder", async () => {
    const root = await repository();
    const { open, add, registrations, seen } = await sessions(root);
    const worktree = await add();
    for (const session of ["session-1", "session-2"]) registrations.register(session, worktree);
    const [first, second] = [await open("session-1"), await open("session-2")];
    await settle(first, second);
    const file = join(worktree, "src", "editor.py");
    await command(second, async () => { await writeFile(file, "violation\n"); }, root, "long-2");
    await settle(first, second);
    // The two read their folder through one reader: its first session audits the change, once.
    expect({ first: places(seen, "session-1"), second: places(seen, "session-2"), audited: seen.audited })
      .toEqual({ first: [], second: [], audited: unattributed(root, "session-1", file) });
  });

  it("after a suspension marks nothing, and records no second time, what the session's command wrote there before it", async () => {
    const root = await repository();
    const { open, add, registrations, seen } = await sessions(root);
    const worktree = await add();
    registrations.register("session-1", worktree);
    const bridge = await open("session-1");
    await settle(bridge);
    const file = join(worktree, "src", "steer_bad.py");
    await command(bridge, async () => { await writeFile(file, "violation\n"); }, root);
    await settle(bridge);
    const resume = await bridge.walkResume();
    await bridge.close();
    // The suspension let go of the worktree; the reopened session works there again, as a call of it there registers.
    registrations.release("session-1");
    const reopened = await open("session-1", resume);
    registrations.register("session-1", worktree);
    await command(reopened, async () => undefined, root, "shell-2");
    await settle(reopened);
    // Read before the suspension, the change is no first sight of the reopened session's first read of the worktree.
    expect({ audited: seen.audited, told: places(seen, "session-1") }).toEqual({ audited: unattributed(root, "session-1", file), told: [] });
  });
});

describe("a marked worktree removed", () => {
  const editor = (worktree: string) => async () => { await writeFile(join(worktree, "src", "editor.py"), "violation\n"); };

  it("leaves every later checkpoint, and the session's record keeps the place it holds", async () => {
    const root = await repository();
    const { open, add, registrations, remove, seen, named } = await sessions(root);
    const worktree = await add();
    registrations.register("session-1", worktree);
    const bridge = await open("session-1");
    await atFirstRead(worktree, editor(worktree), bridge);
    const marked = (await bridge.checkpoint("turn")).failures.map(failure => failure.message);
    remove();
    await settle(bridge);
    const { failures } = await bridge.checkpoint("turn");
    expect({ marked, later: failures.map(failure => failure.message), record: places(seen, "session-1") })
      .toEqual({ marked: [`${named}: ${NOT_CHECKED}`], later: [], record: [{ path: named, reason: NOT_CHECKED }] });
  });

  it("is marked again when Git adds it again at its path and its new first read finds a file no call wrote, with the record's one place", async () => {
    const root = await repository();
    const { open, add, registrations, remove, seen, named } = await sessions(root);
    const worktree = await add();
    // The session still works in the worktree while it is gone: its walk reads it again once it is back.
    registrations.register("session-1", worktree);
    const bridge = await open("session-1");
    await atFirstRead(worktree, editor(worktree), bridge);
    remove();
    await settle(bridge);
    await add();
    await atFirstRead(worktree, editor(worktree), bridge);
    const { failures } = await bridge.checkpoint("turn");
    expect({ said: failures.map(failure => failure.message), record: places(seen, "session-1") })
      .toEqual({ said: [`${named}: ${NOT_CHECKED}`], record: [{ path: named, reason: NOT_CHECKED }] });
  });
});
