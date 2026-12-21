import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, afterEach, describe, expect, it, vi } from "vitest";
import {
  BUDGET_STOPS_FILE, blockingStop, budgetStops, budgetStopsVersion, clearBudgetStops, clearStop, forgetBudgetStops,
  rememberStop, repositoryOf, ruleFingerprint, skippedFor,
} from "../../../src/engine/rr/rr-over-budget.js";
import type { RrBudgets } from "../../../src/engine/rr/rr-runner.js";
import { git } from "../../support/merge-assist/git.js";
import { linkFolder } from "../../support/platform/links.js";
import { removeFolder, removeFolderSync } from "../../support/platform/remove-folder.js";

const BUDGETS: RrBudgets = { deadlineMs: 600_000, threads: 2, memoryBytes: 1024 ** 3, store: false };
// Outside Git, a checkout is its own repository: two folders under one stand for two worktrees only with Git, so these
// tests name one checkout per repository unless they say otherwise.
const folders = realpathSync(mkdtempSync(join(tmpdir(), "rr-over-budget-")));
const main = join(folders, "main");
const packs = join(folders, "packs");
mkdirSync(packs);
const ruleFile = (name: string, text = "rule"): string => {
  const path = join(packs, `${name}.rerail`);
  writeFileSync(path, text);
  return path;
};
/** A set of the rules `files` names, each by its files as they are now, as the catalog reads them, with `config`. */
const setOf = (files: Record<string, string[]>, config: unknown = null) => ({
  policies: Object.values(files).flat(),
  options: {},
  fingerprints: Object.fromEntries(Object.entries(files).map(([id, paths]) => [
    id, ruleFingerprint(paths.map(path => ({ sha256: createHash("sha256").update(readFileSync(path)).digest("hex") })), config),
  ])),
});
/** A set of the pack rules `ids`, each one file. */
const set = (...ids: string[]) => setOf(Object.fromEntries(ids.map(id => [id, [join(packs, `${id}.rerail`)]])));
ruleFile("a");
const priorDeadline = process.env.RERAIL_RR_DEADLINE_MS;
const priorMemory = process.env.RERAIL_RR_MEMORY_MB;
const priorHome = process.env.RERAIL_HOME;

afterEach(() => {
  forgetBudgetStops();
  for (const [name, prior] of [["RERAIL_RR_DEADLINE_MS", priorDeadline], ["RERAIL_RR_MEMORY_MB", priorMemory], ["RERAIL_HOME", priorHome]] as const) {
    if (prior === undefined) delete process.env[name];
    else process.env[name] = prior;
  }
  ruleFile("a");
});

afterAll(async () => {
  await removeFolder(folders);
});

describe("budget stops of .rerail rule sets", () => {
  it("turns a set off until a run of it completes, keeping when it began", () => {
    const { stop, first } = rememberStop(main, set("a"), "deadline", BUDGETS, undefined, 1_000);
    expect(first).toBe(true);
    expect(stop).toEqual({ repository: main, ruleIds: ["a"], rules: set("a").fingerprints, reason: "deadline", budgets: BUDGETS, passedIn: main, since: 1_000, checkouts: [main] });
    // No time ends it: only the person does.
    expect(blockingStop(main, set("a"))).toEqual(stop);
    const again = rememberStop(main, set("a"), "memory", BUDGETS, undefined, 5_000);
    expect([again.first, again.stop.since, again.stop.reason]).toEqual([false, 1_000, "memory"]);
    expect(clearStop(main, set("a"))).toBe(true);
    expect([blockingStop(main, set("a")), budgetStops()]).toEqual([undefined, []]);
    expect(clearStop(main, set("a"))).toBe(false);
  });

  it("keeps a stop across a restart, in the Rerail home", () => {
    const home = process.env.RERAIL_HOME!;
    rememberStop(main, set("a"), "deadline", BUDGETS, undefined, 1_000);
    expect(existsSync(join(home, BUDGET_STOPS_FILE))).toBe(true);
    // Another Rerail home holds no stop; coming back reads the kept file again, as a restarted daemon does.
    process.env.RERAIL_HOME = join(folders, "other-home");
    expect(blockingStop(main, set("a"))).toBeUndefined();
    process.env.RERAIL_HOME = home;
    expect(blockingStop(main, set("a"))).toMatchObject({ since: 1_000, passedIn: main });
  });

  it("says in the daemon's log where its kept stops cannot be read or written, and goes on without them", () => {
    const write = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    const told = () => write.mock.calls.map(([text]) => String(text)).filter(text => text.startsWith("rerail: .rerail: "));
    try {
      const unreadable = join(folders, "unreadable-home");
      mkdirSync(unreadable, { recursive: true });
      writeFileSync(join(unreadable, BUDGET_STOPS_FILE), "not JSON");
      process.env.RERAIL_HOME = unreadable;
      expect(budgetStops()).toEqual([]);
      expect(told()).toEqual([expect.stringContaining(`turned off for their budget in ${join(unreadable, BUDGET_STOPS_FILE)} could not be read, so none is`)]);
      // A Rerail home that is a file holds no folder to write to: the stop still holds while the daemon runs.
      const unwritable = join(folders, "unwritable-home");
      writeFileSync(unwritable, "");
      process.env.RERAIL_HOME = unwritable;
      rememberStop(main, set("a"), "deadline", BUDGETS, undefined, 0);
      expect(blockingStop(main, set("a"))).toBeDefined();
      expect(told().at(-1)).toContain(`could not be kept in ${join(unwritable, BUDGET_STOPS_FILE)}`);
    } finally {
      write.mockRestore();
      rmSync(join(folders, "unwritable-home"), { force: true });
    }
  });

  it("reads a checkout's repository again where its path is reused, by a worktree of another repository", () => {
    const reused = join(folders, "reused");
    mkdirSync(reused);
    execFileSync("git", ["-C", reused, "init", "-q"]);
    expect(repositoryOf(reused)).toBe(realpathSync(join(reused, ".git")));
    removeFolderSync(reused);
    const other = join(folders, "other-repository");
    mkdirSync(other);
    const git = (...args: string[]) => execFileSync("git", ["-C", other, "-c", "user.name=rerail", "-c", "user.email=rerail@example.com", ...args]);
    git("init", "-q");
    git("commit", "-q", "--allow-empty", "-m", "first");
    git("worktree", "add", "-q", reused);
    expect(repositoryOf(reused)).toBe(realpathSync(join(other, ".git")));
  });

  it.skipIf(process.platform === "win32" || process.getuid?.() === 0)("reads a checkout whose .git entry it cannot read as its own repository, without throwing or keeping it", () => {
    const closed = join(folders, "closed");
    mkdirSync(closed);
    execFileSync("git", ["-C", closed, "init", "-q"]);
    chmodSync(closed, 0o000);
    try {
      expect(repositoryOf(closed)).toBe(closed);
    } finally {
      chmodSync(closed, 0o755);
    }
    // Readable again, it is read again: nothing was kept while it could not be.
    expect(repositoryOf(closed)).toBe(realpathSync(join(closed, ".git")));
  });

  it("ends where an override that set a low deadline is taken away, for a first run and for a check", () => {
    process.env.RERAIL_RR_DEADLINE_MS = "1000";
    rememberStop(main, set("a"), "deadline", { ...BUDGETS, deadlineMs: 1_000 }, undefined, 0);
    expect(blockingStop(main, set("a"))).toBeDefined();
    delete process.env.RERAIL_RR_DEADLINE_MS;
    expect(blockingStop(main, set("a"))).toBeUndefined();
    process.env.RERAIL_RR_DEADLINE_MS = "1000";
    rememberStop(main, set("a"), "deadline", { ...BUDGETS, deadlineMs: 1_000 }, 300_000, 0);
    delete process.env.RERAIL_RR_DEADLINE_MS;
    expect(blockingStop(main, set("a"))).toBeUndefined();
  });

  it("ends where the budget the run passed was set higher since, and not where it was lowered or the other budget raised", () => {
    process.env.RERAIL_RR_DEADLINE_MS = "600000";
    rememberStop(main, set("a"), "deadline", BUDGETS, undefined, 0);
    process.env.RERAIL_RR_DEADLINE_MS = "300000";
    process.env.RERAIL_RR_MEMORY_MB = "65536";
    expect(blockingStop(main, set("a"))).toBeDefined();
    process.env.RERAIL_RR_DEADLINE_MS = "900000";
    expect(blockingStop(main, set("a"))).toBeUndefined();
    rememberStop(main, set("a"), "memory", BUDGETS, undefined, 0);
    expect(blockingStop(main, set("a"))).toBeDefined();
    // The dashboard's list drops it as soon as it is read, before the set's next check.
    process.env.RERAIL_RR_MEMORY_MB = "131072";
    expect(budgetStops()).toEqual([]);
    expect(blockingStop(main, set("a"))).toBeUndefined();
  });

  it("is another set, which runs, once a rule file of the set changes or its values do", () => {
    const before = set("a");
    rememberStop(main, before, "deadline", BUDGETS, undefined, 0);
    expect(blockingStop(main, set("a"))).toBeDefined();
    expect(blockingStop(main, setOf({ a: [join(packs, "a.rerail")] }, { max: 3 }))).toBeUndefined();
    ruleFile("a", "rule, edited");
    const edited = set("a");
    expect(blockingStop(main, edited)).toBeUndefined();
    // The stop holds the rule as it was: the rule as it is now is not the one it shows as turned off.
    expect(budgetStops().map(stop => stop.rules)).toEqual([before.fingerprints]);
    expect(edited.fingerprints.a).not.toBe(before.fingerprints.a);
  });

  it("ends at Try again for the repository's stops of the rule named, or all of them", () => {
    ruleFile("b");
    const other = set("b");
    rememberStop(main, set("a"), "deadline", BUDGETS, undefined, 0);
    rememberStop(main, other, "deadline", BUDGETS, undefined, 0);
    expect(clearBudgetStops(stop => stop.repository === join(folders, "elsewhere"))).toBe(0);
    expect(clearBudgetStops(stop => stop.repository === repositoryOf(main), "b")).toBe(1);
    expect([blockingStop(main, set("a")), blockingStop(main, other)]).toEqual([expect.anything(), undefined]);
    rememberStop(main, other, "deadline", BUDGETS, undefined, 0);
    expect(clearBudgetStops(stop => stop.repository === repositoryOf(main))).toBe(2);
    expect(budgetStops()).toEqual([]);
  });

  it("follows a change of common folder without a change of .git entry", () => {
    const outer = join(folders, "parent");
    const nested = join(outer, "nested");
    git(folders, "init", "-q", outer);
    git(outer, "init", "-q", nested);
    rememberStop(outer, set("a"), "deadline", BUDGETS);
    expect(blockingStop(nested, set("a"))).toBeUndefined();

    writeFileSync(join(nested, ".git", "commondir"), "../../.git\n");
    const common = git(nested, "rev-parse", "--path-format=absolute", "--git-common-dir");
    expect(blockingStop(nested, set("a"))?.repository).toBe(realpathSync(common));
  });

  // Git for Windows does not recognise a junction to a linked worktree's Git folder as a checkout.
  it.skipIf(process.platform === "win32")("shares a budget stop with the repository Git names through a .git folder link", () => {
    const outer = join(folders, "outer");
    const linked = join(folders, "linked");
    git(folders, "init", "-q", outer);
    git(outer, "commit", "-q", "--allow-empty", "-m", "seed");
    git(outer, "worktree", "add", "-q", "--detach", linked);
    const own = git(linked, "rev-parse", "--absolute-git-dir");
    rmSync(join(linked, ".git"));
    linkFolder(own, join(linked, ".git"));

    const { stop } = rememberStop(linked, set("a"), "deadline", BUDGETS);
    expect(stop.repository).toBe(realpathSync(git(linked, "rev-parse", "--path-format=absolute", "--git-common-dir")));
    expect(blockingStop(outer, set("a"))).toEqual(stop);
  });

  it("turns the set off in every worktree of the repository, and a run completing in either ends it for both", () => {
    const repository = join(folders, "repository");
    mkdirSync(repository);
    const git = (...args: string[]) => execFileSync("git", ["-C", repository, "-c", "user.name=rerail", "-c", "user.email=rerail@example.com", ...args]);
    git("init", "-q");
    git("commit", "-q", "--allow-empty", "-m", "first");
    const worktree = join(folders, "worktree");
    git("worktree", "add", "-q", worktree);
    rememberStop(repository, set("a"), "deadline", BUDGETS, undefined, 0);
    expect(blockingStop(worktree, set("a"))).toMatchObject({ passedIn: repository });
    skippedFor(worktree, set("a"));
    expect(blockingStop(repository, set("a"))?.checkouts).toEqual([repository, worktree]);
    clearStop(worktree, set("a"));
    expect(blockingStop(repository, set("a"))).toBeUndefined();
    // A rule of the checkout's own is the same rule in a worktree only where its bytes are: one that differs is another
    // set, which runs there and leaves the stop alone.
    const own = (root: string, text: string) => {
      mkdirSync(join(root, ".rerail", "rules"), { recursive: true });
      writeFileSync(join(root, ".rerail", "rules", "mine.rerail"), text);
      return setOf({ mine: [join(root, ".rerail", "rules", "mine.rerail")] });
    };
    rememberStop(repository, own(repository, "rule"), "deadline", BUDGETS, undefined, 0);
    expect(blockingStop(worktree, own(worktree, "rule"))).toBeDefined();
    const changedHere = own(worktree, "rule, changed here");
    expect(blockingStop(worktree, changedHere)).toBeUndefined();
    // Its run completing, or passing a budget too, is not a run of the rule the stop holds: the stop stays whole.
    clearStop(worktree, changedHere);
    expect(blockingStop(repository, own(repository, "rule"))?.ruleIds).toEqual(["mine"]);
    rememberStop(worktree, changedHere, "deadline", BUDGETS, undefined, 5);
    expect(blockingStop(repository, own(repository, "rule"))?.ruleIds).toEqual(["mine"]);
    expect(budgetStops().map(stop => stop.passedIn)).toEqual([repository, worktree]);
  });

  it("names a rule of several files once, and a run of it ends the stop only with each of its files as it was", () => {
    const twoFiles = setOf({ a: [ruleFile("a"), ruleFile("a2", "second file")] });
    rememberStop(main, twoFiles, "deadline", BUDGETS, undefined, 0);
    expect(budgetStops().map(stop => stop.ruleIds)).toEqual([["a"]]);
    clearStop(main, set("a"));
    expect(blockingStop(main, twoFiles)).toBeDefined();
    // The same files in another order are the same rule, and the same set.
    clearStop(main, { ...twoFiles, policies: [...twoFiles.policies].reverse() });
    expect(blockingStop(main, twoFiles)).toBeUndefined();
  });

  it("is another set's once the rules change, and a set's completed run ends the stops whose rules it all ran", () => {
    rememberStop(main, set("a"), "deadline", BUDGETS, undefined, 0);
    ruleFile("b");
    const bigger = set("a", "b");
    ruleFile("c");
    const other = set("c", "b");
    expect(blockingStop(main, bigger)).toBeUndefined();
    rememberStop(main, other, "deadline", BUDGETS, undefined, 5);
    expect(budgetStops().map(stop => stop.ruleIds)).toEqual([["a"], ["c", "b"]]);
    const version = budgetStopsVersion();
    clearStop(main, bigger);
    expect(budgetStopsVersion()).toBeGreaterThan(version);
    // Rule a ran, so its set's stop ends; of the other set only c is left to show as turned off.
    expect([blockingStop(main, set("a")), budgetStops().map(stop => stop.ruleIds)]).toEqual([undefined, [["c"]]]);
    expect(blockingStop(main, other)).toBeDefined();
    // What a completed run took out stays out after a restart.
    const home = process.env.RERAIL_HOME!;
    process.env.RERAIL_HOME = join(folders, "other-home");
    expect(budgetStops()).toEqual([]);
    process.env.RERAIL_HOME = home;
    expect(budgetStops().map(stop => stop.ruleIds)).toEqual([["c"]]);
  });

  it("shows a rule as turned off by its latest stop alone, ending an older stop none of whose rules is left", () => {
    rememberStop(main, set("a"), "deadline", BUDGETS, undefined, 0);
    ruleFile("b");
    const bigger = set("a", "b");
    rememberStop(main, bigger, "memory", BUDGETS, undefined, 5);
    expect(budgetStops().map(stop => [stop.ruleIds, stop.reason])).toEqual([[["a", "b"], "memory"]]);
    expect(blockingStop(main, set("a"))).toBeUndefined();
  });

  it("records each checkout that skipped the set, and changes its version at each change a reader shows", () => {
    const start = budgetStopsVersion();
    rememberStop(main, set("a"), "deadline", BUDGETS, undefined, 0);
    const remembered = budgetStopsVersion();
    expect(remembered).toBeGreaterThan(start);
    skippedFor(main, set("a"));
    expect(budgetStopsVersion()).toBe(remembered);
    clearStop(main, set("a"));
    expect(budgetStopsVersion()).toBeGreaterThan(remembered);
  });
});
