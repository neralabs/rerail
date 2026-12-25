import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, truncateSync, utimesSync, writeFileSync } from "node:fs";
import { copyFile, mkdir } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { expect, it, vi } from "vitest";
import * as checks from "../../../../src/engine/catalog/pack-compile-checks.js";
import type { RuleCatalog } from "../../../../src/engine/catalog/repository-model.js";
import type { RerailRuleEntry } from "../../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import * as fileLock from "../../../../src/engine/native/file-lock.js";
import * as childProcess from "../../../../src/engine/rr/rr-child-process.js";
import { READING_IN_BACKGROUND, ruleFileSha256 } from "../../../../src/engine/rr/rr-rule-reads.js";
import { OPEN_WAIT_MS, rrBudgets } from "../../../../src/engine/rr/rr-budgets.js";
import * as programs from "../../../../src/engine/rr/programs/rr-pack-program.js";
import { checkGroups, localGroups, localProgram, prepareInstalledPacks, prepareLocalProgram, preparationWaitMs, programKey, usedPrograms, useProgram, waitedFor } from "../../../../src/engine/rr/programs/rr-pack-program.js";
import { publishImage, restoreImage, sealImage, type ImageOwner, type StoreFileCopy } from "../../../../src/engine/rr/programs/rr-program-image.js";
import { RerailLocalChecks, type RerailLocalChecksHost } from "../../../../src/engine/rr/rr-local-checks.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";

const rule = { path: "a.rerail", sha256: "first" };
const library = { path: "shared.rr", sha256: "imported" };
const program = { policies: [rule.path, "b.rerail"], files: [rule, library, { path: "b.rerail", sha256: "second" }], options: {} };

it("distinguishes the engine, the selected policies in group order, their files, options and batching", () => {
  const key = programKey(program, "engine");
  expect(key).toBeDefined();
  expect(programKey(program, "another engine")).not.toBe(key);
  expect(programKey({ ...program, policies: program.policies.toReversed() }, "engine")).not.toBe(key);
  const changed = (file: typeof rule) => program.files.map(entry => entry === file ? { ...file, sha256: "changed" } : entry);
  expect(programKey({ ...program, files: changed(rule) }, "engine")).not.toBe(key);
  expect(programKey({ ...program, files: changed(library) }, "engine")).not.toBe(key);
  expect(programKey({ ...program, options: { [rule.path]: { strict: true } } }, "engine")).not.toBe(key);
  try {
    vi.stubEnv("RERAIL_BATCH_PACK", process.env.RERAIL_BATCH_PACK === "off" ? "strict" : "off");
    expect(programKey(program, "engine")).not.toBe(key);
  } finally {
    vi.unstubAllEnvs();
  }
});

const store = "session.sqlite";
/** Stores an image under `key` whose store holds `text`, the key's own by default. */
async function publish(home: string, key: string, owner: ImageOwner, text = key): Promise<void> {
  const stage = mkdtempSync(join(home, "empty-"));
  mkdirSync(join(stage, "store"));
  writeFileSync(join(stage, "store", store), text);
  await sealImage(stage);
  await publishImage(home, key, stage, owner);
}

it("keeps each pack's latest installation beside other programs and gives workers private copies", async () => {
  const home = mkdtempSync(join(tmpdir(), "rr-images-"));
  const [installed, open, opened, reinstalled] = ["a", "b", "d", "e"].map(letter => letter.repeat(64));
  const kept = () => readdirSync(join(home, "rr-programs")).sort();
  try {
    await publish(home, installed!, { pack: "python", used: new Set() });
    await publish(home, open!, { used: new Set() });
    await publish(home, opened!, { used: new Set() });
    expect(kept()).toEqual([installed, open, opened]);
    await publish(home, reinstalled!, { pack: "python", used: new Set() });
    expect(kept()).toEqual([open, opened, reinstalled]);
    const worker = (name: string, key: string) => restoreImage(home, key, join(home, name));
    const first = (await worker("first", open!))!;
    writeFileSync(join(first, store), "checkout");
    const second = (await worker("second", open!))!;
    expect(readFileSync(join(second, store), "utf8")).toBe(open);
  } finally {
    await removeFolder(home);
  }
});

/** A preparation child that leaves a store holding `text`, as the engine's would, for the build to seal and publish. */
function preparing(home: string, text: string): typeof childProcess.runChild {
  return async (_request, _options, afterExit) => {
    const directory = mkdtempSync(join(home, "child-"));
    mkdirSync(join(directory, "image", "store"), { recursive: true });
    writeFileSync(join(directory, "image", "store", store), text);
    const outcome = { status: "completed", value: true, wallMs: 1, peakRssBytes: 0 } as const;
    await afterExit?.(directory, outcome);
    return outcome;
  };
}

it("leaves a damaged image to the next build, and keeps one published again while a worker copied the damaged one", async () => {
  const home = mkdtempSync(join(tmpdir(), "rr-damaged-"));
  vi.spyOn(checks, "engineBuild").mockReturnValue("engine");
  vi.spyOn(childProcess, "runChild").mockImplementation(preparing(home, "built"));
  const key = programKey(large)!;
  const damage = () => truncateSync(join(home, "rr-programs", key, "store", store));
  const opened = async (worker: string, copyStoreFile?: StoreFileCopy) => {
    const copy = await restoreImage(home, key, join(home, worker), copyStoreFile);
    return copy === undefined ? undefined : readFileSync(join(copy, store), "utf8");
  };
  // The daemon publishes the key again once the worker has copied the damaged store, before it compares digests.
  const republishing = async (path: string, target: string) => {
    await mkdir(dirname(target), { recursive: true });
    await copyFile(path, target);
    await publish(home, key, { used: new Set() }, "published again");
    return target;
  };
  try {
    await publish(home, key, { used: new Set() });
    damage();
    expect(await opened("first", republishing)).toBeUndefined();
    // The image published again stays, and counts as stored: no build replaces it.
    expect([await prepareLocalProgram(home, large), await opened("second")]).toEqual([true, "published again"]);
    damage();
    expect([await opened("third"), await prepareLocalProgram(home, large), await opened("fourth")]).toEqual([undefined, true, "built"]);
  } finally {
    vi.restoreAllMocks();
    await removeFolder(home);
  }
});

const failing = (code: string, unread?: (path: string) => void): StoreFileCopy => async path => {
  unread?.(path);
  throw Object.assign(new Error(code), { code });
};

// A store whose own file does not read is damage, which the next build replaces: a folder in the file's place fails
// the read as a bad block would. A copy that fails on the worker's side, its disk full or the name in its folder, marks nothing.
it.each<[string, (store: string, worker: string) => StoreFileCopy | undefined, number]>([
  ["EIO", () => failing("EIO", path => { rmSync(path); mkdirSync(path); }), 1],
  ["ENOSPC", () => failing("ENOSPC"), 0],
  // A folder of the store meets a file of its name in the worker's folder, under the real copy.
  ["EEXIST", (store, worker) => {
    mkdirSync(join(store, "folder"));
    mkdirSync(join(worker, "program"), { recursive: true });
    writeFileSync(join(worker, "program", "folder"), "");
    return undefined;
  }, 0],
])("rebuilds an image a worker's copy of failed with %s only where the store's own file does not read", async (_code, arrange, builds) => {
  const home = mkdtempSync(join(tmpdir(), "rr-unread-"));
  vi.spyOn(checks, "engineBuild").mockReturnValue("engine");
  const child = vi.spyOn(childProcess, "runChild").mockImplementation(preparing(home, "built"));
  const key = programKey(large)!;
  try {
    await publish(home, key, { used: new Set() });
    const copyStoreFile = arrange(join(home, "rr-programs", key, "store"), join(home, "worker"));
    const copy = await restoreImage(home, key, join(home, "worker"), copyStoreFile);
    expect([copy, await prepareLocalProgram(home, large), child.mock.calls.length]).toEqual([undefined, true, builds]);
  } finally {
    vi.restoreAllMocks();
    await removeFolder(home);
  }
});

// An eviction removes a store's files under its own lock, which a worker does not hold: the copy meets a file gone, and
// the image is no damaged one for a build to replace.
it("marks nothing where an eviction took a store's file as a worker copied it", async () => {
  const home = mkdtempSync(join(tmpdir(), "rr-evicted-"));
  const key = "a".repeat(64);
  const held = () => readdirSync(join(home, "rr-programs", key)).sort();
  try {
    await publish(home, key, { used: new Set() });
    const before = held();
    const copy = await restoreImage(home, key, join(home, "worker"), failing("ENOENT", path => rmSync(path)));
    expect([copy, held()]).toEqual([undefined, before]);
  } finally {
    await removeFolder(home);
  }
});

it("stores nothing under a program's key when one of its rule files changes while its build runs", async () => {
  const home = mkdtempSync(join(tmpdir(), "rr-changed-"));
  vi.spyOn(checks, "engineBuild").mockReturnValue("engine");
  const path = join(home, "0.rerail");
  writeFileSync(path, "read");
  const read = { ...large, files: [{ path, sha256: ruleFileSha256(path)! }] };
  const build = preparing(home, "built");
  vi.spyOn(childProcess, "runChild").mockImplementation(async (request, options, afterExit) => {
    writeFileSync(path, "changed");
    return await build(request, options, afterExit);
  });
  try {
    expect([await prepareLocalProgram(home, read), existsSync(join(home, "rr-programs", programKey(read)!))]).toEqual([false, false]);
  } finally {
    vi.restoreAllMocks();
    await removeFolder(home);
  }
});

it("keeps the programs of repositories opened in turn: the 8 used last, and any an open session uses", async () => {
  const home = mkdtempSync(join(tmpdir(), "rr-kept-programs-"));
  vi.spyOn(checks, "engineBuild").mockReturnValue("engine");
  // The oldest is in use; each other is a repository of its own, stored a second after the one before. The first of
  // those is opened again before the last is stored.
  const reopened = programKey(large)!;
  const [inUse, , ...others] = Array.from({ length: 10 }, (_, index) => index.toString(16).repeat(64));
  const opened = [reopened, ...others];
  try {
    for (const [index, key] of [inUse!, ...opened].entries()) {
      if (key === opened.at(-1)) expect(await prepareLocalProgram(home, large)).toBe(true);
      await publish(home, key, { used: new Set([inUse!]) });
      utimesSync(join(home, "rr-programs", key), index, index);
    }
    expect(readdirSync(join(home, "rr-programs")).sort()).toEqual([inUse, reopened, ...others.slice(1)].sort());
  } finally {
    vi.restoreAllMocks();
    await removeFolder(home);
  }
});

it("keeps an open session's image when a separate installer replaces its pack, until the last session closes", async () => {
  const home = mkdtempSync(join(tmpdir(), "rr-other-process-"));
  vi.spyOn(checks, "engineBuild").mockReturnValue("engine");
  const key = programKey(large)!;
  // The installer's process knows none of the daemon's sessions.
  const installer = { pack: "python", used: new Set<string>() };
  try {
    await publish(home, key, installer);
    const close = useProgram(home, large);
    const closeOther = useProgram(home, large);
    closeOther();
    await publish(home, "a".repeat(64), installer);
    expect(await restoreImage(home, key, join(home, "worker"))).toBeDefined();
    close();
    await publish(home, "b".repeat(64), installer);
    expect(await restoreImage(home, key, join(home, "later"))).toBeUndefined();
  } finally {
    vi.restoreAllMocks();
    await removeFolder(home);
  }
});

it("keeps an installed pack's program while the daemon still reads that pack's rule files", async () => {
  const home = mkdtempSync(join(tmpdir(), "rr-being-read-"));
  const installed = "f".repeat(64);
  const reading = { packs: new Map(), skipped: [{ path: join(home, "python"), packageName: null, version: null, reason: READING_IN_BACKGROUND, beingRead: true }] };
  try {
    await publish(home, installed, { pack: "python", used: new Set() });
    await prepareInstalledPacks(home, reading as unknown as RuleCatalog, []);
    expect(readdirSync(join(home, "rr-programs"))).toEqual([installed]);
  } finally {
    await removeFolder(home);
  }
});

const rules = (packId: string | null, count: number) =>
  Array.from({ length: count }, (_, index) => ({ id: `${packId}-${index}`, provenance: { source: { kind: "pack", packId } } }));

it("selects whole programs for a matching pack and for worktree and individual rules together", () => {
  const [javascript, react, own, individual] = [rules("javascript", 2), rules("react", 2), rules("worktree", 2), rules(null, 2)];
  const edited = [react[0]!, own[0]!];
  expect(localGroups([...javascript, ...react, ...own, ...individual], edited)).toEqual([react, [...own, ...individual]]);
});

const large = { policies: Array.from({ length: 128 }, (_, index) => `${index}.rerail`), options: {}, files: [] };
const preparedElsewhere = (request: fileLock.LockRequest) => request.busy(undefined);
const failed = (home: string) => `rerail: .rerail: could not store the prepared program of 128 pack rules in ${join(home, "rr-programs")}: `
  + "no space left on device. A worker without a stored program prepares it before timing the file check.\n";
const unprepared = (home: string) => `rerail: the python pack's rules are not prepared: another Rerail process was preparing rules in ${
  join(home, "rr-programs")} for all of 10 minutes. The next session that opens prepares them.\n`;

it.each([
  { lock: "fails", command: undefined, error: () => new Error("no space left on device"), waits: [OPEN_WAIT_MS], said: [failed] },
  { lock: "is held by another process", command: undefined, error: preparedElsewhere, waits: [OPEN_WAIT_MS, OPEN_WAIT_MS], said: [] },
  { lock: "is held past installation's wait", command: { pack: "python" }, error: preparedElsewhere, waits: [preparationWaitMs(), preparationWaitMs()], said: [unprepared, unprepared] },
])("prepares a program again at the next call only when its lock $lock or its rules change", async ({ command, error, waits, said }) => {
  const home = mkdtempSync(join(tmpdir(), "rr-unprepared-"));
  vi.spyOn(checks, "engineBuild").mockReturnValue("engine");
  const lock = vi.spyOn(fileLock, "withHomeLock").mockImplementation(async (_home, request) => {
    throw error(request);
  });
  const log = vi.spyOn(process.stderr, "write").mockImplementation(() => true);
  const python = { ...large, group: "python" };
  try {
    expect([await prepareLocalProgram(home, python, command), await prepareLocalProgram(home, python, command)]).toEqual([false, false]);
    expect(lock.mock.calls.map(([, request]) => request.waitMs)).toEqual(waits);
    expect(log.mock.calls).toEqual(said.map(line => [line(home)]));
    // A changed rule file is another program, which a failure of the old one does not stop.
    const tries = waits.length;
    await prepareLocalProgram(home, { ...python, files: [{ path: "0.rerail", sha256: "changed" }] });
    expect(lock).toHaveBeenCalledTimes(tries + 1);
    // Reverting the rule must not revive a refusal from before the change.
    await prepareLocalProgram(home, python);
    expect(lock).toHaveBeenCalledTimes(tries + 2);
  } finally {
    vi.restoreAllMocks();
    await removeFolder(home);
  }
});

it("keeps one group's refused program refused while another group's program is stored", async () => {
  const home = mkdtempSync(join(tmpdir(), "rr-refused-"));
  vi.spyOn(checks, "engineBuild").mockReturnValue("engine");
  const lock = vi.spyOn(fileLock, "withHomeLock").mockRejectedValue(new Error("no space left on device"));
  vi.spyOn(process.stderr, "write").mockImplementation(() => true);
  const [python, javascript] = [{ ...large, group: "python" }, { ...program, group: "javascript" }];
  try {
    await publish(home, programKey(javascript)!, { used: new Set() });
    const prepared = [await prepareLocalProgram(home, python), await prepareLocalProgram(home, javascript), await prepareLocalProgram(home, python)];
    expect([prepared, lock.mock.calls.length]).toEqual([[false, true, false], 1]);
  } finally {
    vi.restoreAllMocks();
    await removeFolder(home);
  }
});

it.each<[string, (home: string) => Promise<unknown>, boolean]>([
  ["a command's request, below the daemon's priority", home => prepareLocalProgram(home, large, {}), true],
  ["a command's request a session waits for before its child starts, at the daemon's priority", async home => {
    const build = prepareLocalProgram(home, large, {});
    waitedFor(home, large);
    await build;
  }, false],
])("prepares under the full run's deadline, neither the description's nor the file check's: %s", async (_name, ask, givesWay) => {
  const home = mkdtempSync(join(tmpdir(), "rr-deadline-"));
  vi.spyOn(checks, "engineBuild").mockReturnValue("engine");
  vi.stubEnv("RERAIL_RR_DESCRIBE_DEADLINE_MS", "1");
  vi.stubEnv("RERAIL_RR_DEADLINE_MS", "1");
  const child = vi.spyOn(childProcess, "runChild").mockResolvedValue({ status: "completed", value: true, wallMs: 1, peakRssBytes: 0 });
  try {
    await ask(home);
    expect(child.mock.calls.map(([, options]) => [options.budgets?.deadlineMs, options.budgets?.givesWay])).toEqual([[rrBudgets(undefined, {}).deadlineMs, givesWay]]);
  } finally {
    vi.restoreAllMocks();
    vi.unstubAllEnvs();
    await removeFolder(home);
  }
});

// A child that gave way under load may finish at the daemon's priority; one that ran at it, or ran out of memory, would
// stop again.
const waitedBuild = async (home: string): Promise<void> => {
  const build = prepareLocalProgram(home, large, {});
  waitedFor(home, large);
  await build;
};
it.each<[string, childProcess.RrKillReason, (home: string) => Promise<unknown>, number]>([
  ["at its deadline gave way, and is prepared again at the next call", "deadline", home => prepareLocalProgram(home, large, {}), 2],
  ["at its deadline ran at the daemon's priority, and stays refused", "deadline", waitedBuild, 1],
  ["at its memory bound gave way, and stays refused", "memory", home => prepareLocalProgram(home, large, {}), 1],
])("a program whose child was stopped %s", async (_name, reason, ask, children) => {
  const home = mkdtempSync(join(tmpdir(), "rr-stopped-"));
  vi.spyOn(checks, "engineBuild").mockReturnValue("engine");
  vi.spyOn(process.stderr, "write").mockImplementation(() => true);
  const child = vi.spyOn(childProcess, "runChild").mockResolvedValue({ status: "killed", reason, wallMs: 1, peakRssBytes: 0 });
  try {
    await ask(home);
    expect([await prepareLocalProgram(home, large, {}), child.mock.calls.length]).toEqual([false, children]);
  } finally {
    vi.restoreAllMocks();
    await removeFolder(home);
  }
});

const entry = (path: string, mode: string | null, packId = "sample") => ({
  id: path, documents: [{ path }], files: [], config: null, fileLocal: true, placement: [{ folder: "", mode }],
  provenance: { source: { kind: "pack", id: packId, packId } },
}) as unknown as RerailRuleEntry;

it("divides a large cold pack between workers once and opens the published program whole", async () => {
  const home = mkdtempSync(join(tmpdir(), "rr-cold-"));
  vi.spyOn(checks, "engineBuild").mockReturnValue("engine");
  const pack = Array.from({ length: 252 }, (_, index) => entry(`${index}.rerail`, "steer"));
  const key = programKey(localProgram(pack))!;
  try {
    expect(checkGroups(home, pack, false)).toEqual([{ rules: pack, key }]);
    const cold = checkGroups(home, pack, true);
    expect(cold.map(group => group.rules.length)).toEqual([126, 126]);
    expect(cold.flatMap(group => group.rules)).toEqual(pack);
    expect(new Set(cold.map(group => group.key))).toEqual(new Set([`${key}/0`, `${key}/1`]));
    await publish(home, key, { pack: "sample", used: new Set() });
    expect(checkGroups(home, pack, true)).toEqual([{ rules: pack, key }]);
  } finally {
    vi.restoreAllMocks();
    await removeFolder(home);
  }
});

it("holds the program of the rules on in some folder that a session's warm-up asks for until the session closes", async () => {
  const home = mkdtempSync(join(tmpdir(), "rr-used-"));
  vi.stubEnv("RERAIL_HOME", home);
  vi.spyOn(checks, "engineBuild").mockReturnValue("engine");
  const lock = vi.spyOn(fileLock, "withHomeLock").mockImplementation(async (_home, request) => {
    throw preparedElsewhere(request);
  });
  const entries = large.policies.map(path => entry(path, "steer"));
  // Each installed pack has its own stable selection. The checkout holds its own program too.
  const counts = { javascript: 36, typescript: 23, react: 32, node: 11, worktree: 26 };
  const rest = Object.entries(counts).flatMap(([id, count]) => rules(id, count).map(rule => entry(rule.id, "steer", id)));
  const host = { workspaceRoot: home, rules: () => [...entries, entry("off.rerail", null), ...rest], pool: { warm: async () => undefined } };
  const local = new RerailLocalChecks(host as unknown as RerailLocalChecksHost);
  const builds = vi.spyOn(programs, "prepareLocalProgram");
  try {
    await local.warm();
    const packs = Object.keys(counts).map(id => rest.filter(rule => rule.provenance.source.packId === id));
    expect(usedPrograms(home)).toEqual(new Set([entries, ...packs].map(group => programKey(localProgram(group)))));
    local.close();
    // The small programs' builds go on past the opening and the close: each ends once it has asked for the home's lock.
    await Promise.all(builds.mock.results.map(result => result.value));
    expect([lock.mock.calls.length, usedPrograms(home)]).toEqual([6, new Set()]);
  } finally {
    vi.restoreAllMocks();
    vi.unstubAllEnvs();
    await removeFolder(home);
  }
});

it("stores a program without removing the one an open session uses", async () => {
  const home = mkdtempSync(join(tmpdir(), "rr-kept-"));
  vi.spyOn(checks, "engineBuild").mockReturnValue("engine");
  vi.spyOn(childProcess, "runChild").mockImplementation(preparing(home, "prepared"));
  const held = { ...large, policies: [...large.policies, "held.rerail"] };
  const release = useProgram(home, held);
  // Seven programs used since the held one: the next one stored leaves room for seven unused ones, so only its use keeps it.
  const others = Array.from({ length: 7 }, (_, index) => index.toString(16).repeat(64));
  try {
    expect(await prepareLocalProgram(home, held)).toBe(true);
    utimesSync(join(home, "rr-programs", programKey(held)!), 0, 0);
    for (const [index, key] of others.entries()) {
      await publish(home, key, { used: new Set() });
      utimesSync(join(home, "rr-programs", key), index + 1, index + 1);
    }
    expect(await prepareLocalProgram(home, large)).toBe(true);
    expect(readdirSync(join(home, "rr-programs")).sort()).toEqual([programKey(held), programKey(large), ...others].sort());
  } finally {
    release();
    vi.restoreAllMocks();
    await removeFolder(home);
  }
});
