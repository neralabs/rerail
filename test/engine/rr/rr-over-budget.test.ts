import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, afterEach, describe, expect, it } from "vitest";
import {
  BUDGET_STOPS_FILE, blockingStop, budgetStops, budgetStopsVersion, clearBudgetStops, clearStop, forgetBudgetStops,
  rememberStop, repositoryOf, skippedFor,
} from "../../../src/engine/rr/rr-over-budget.js";
import type { RrBudgets } from "../../../src/engine/rr/rr-runner.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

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
const RULES = { policies: [ruleFile("a")], options: {}, ids: ["a"] };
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
    const { stop, first } = rememberStop(main, RULES, "deadline", BUDGETS, 1_000);
    expect(first).toBe(true);
    expect(stop).toEqual({ repository: main, ruleIds: ["a"], reason: "deadline", budgets: BUDGETS, passedIn: main, since: 1_000, checkouts: [main] });
    // No time ends it: only the person does.
    expect(blockingStop(main, RULES)).toEqual(stop);
    const again = rememberStop(main, RULES, "memory", BUDGETS, 5_000);
    expect([again.first, again.stop.since, again.stop.reason]).toEqual([false, 1_000, "memory"]);
    expect(clearStop(main, RULES)).toBe(true);
    expect([blockingStop(main, RULES), budgetStops()]).toEqual([undefined, []]);
    expect(clearStop(main, RULES)).toBe(false);
  });

  it("keeps a stop across a restart, in the Rerail home", () => {
    const home = process.env.RERAIL_HOME!;
    rememberStop(main, RULES, "deadline", BUDGETS, 1_000);
    expect(existsSync(join(home, BUDGET_STOPS_FILE))).toBe(true);
    // Another Rerail home holds no stop; coming back reads the kept file again, as a restarted daemon does.
    process.env.RERAIL_HOME = join(folders, "other-home");
    expect(blockingStop(main, RULES)).toBeUndefined();
    process.env.RERAIL_HOME = home;
    expect(blockingStop(main, RULES)).toMatchObject({ since: 1_000, passedIn: main });
  });

  it("ends where the budget the run passed was set higher since, and not where it was lowered or the other budget raised", () => {
    process.env.RERAIL_RR_DEADLINE_MS = "600000";
    rememberStop(main, RULES, "deadline", BUDGETS, 0);
    process.env.RERAIL_RR_DEADLINE_MS = "300000";
    process.env.RERAIL_RR_MEMORY_MB = "65536";
    expect(blockingStop(main, RULES)).toBeDefined();
    process.env.RERAIL_RR_DEADLINE_MS = "900000";
    expect(blockingStop(main, RULES)).toBeUndefined();
    rememberStop(main, RULES, "memory", BUDGETS, 0);
    expect(blockingStop(main, RULES)).toBeDefined();
    // The dashboard's list drops it as soon as it is read, before the set's next check.
    process.env.RERAIL_RR_MEMORY_MB = "131072";
    expect(budgetStops()).toEqual([]);
    expect(blockingStop(main, RULES)).toBeUndefined();
  });

  it("ends once a rule file of the set changes", () => {
    rememberStop(main, RULES, "deadline", BUDGETS, 0);
    expect(blockingStop(main, RULES)).toBeDefined();
    ruleFile("a", "rule, edited");
    expect(blockingStop(main, RULES)).toBeUndefined();
  });

  it("ends at Try again for the repository's stops of the rule named, or all of them", () => {
    const other = { policies: [ruleFile("b")], options: {}, ids: ["b"] };
    rememberStop(main, RULES, "deadline", BUDGETS, 0);
    rememberStop(main, other, "deadline", BUDGETS, 0);
    expect(clearBudgetStops(new Set([join(folders, "elsewhere")]))).toBe(0);
    expect(clearBudgetStops(new Set([repositoryOf(main)]), "b")).toBe(1);
    expect([blockingStop(main, RULES), blockingStop(main, other)]).toEqual([expect.anything(), undefined]);
    rememberStop(main, other, "deadline", BUDGETS, 0);
    expect(clearBudgetStops(new Set([repositoryOf(main)]))).toBe(2);
    expect(budgetStops()).toEqual([]);
  });

  it("turns the set off in every worktree of the repository, and a run completing in either ends it for both", () => {
    const repository = join(folders, "repository");
    mkdirSync(repository);
    const git = (...args: string[]) => execFileSync("git", ["-C", repository, "-c", "user.name=rerail", "-c", "user.email=rerail@example.com", ...args]);
    git("init", "-q");
    git("commit", "-q", "--allow-empty", "-m", "first");
    const worktree = join(folders, "worktree");
    git("worktree", "add", "-q", worktree);
    rememberStop(repository, RULES, "deadline", BUDGETS, 0);
    expect(blockingStop(worktree, RULES)).toMatchObject({ passedIn: repository });
    skippedFor(worktree, RULES);
    expect(blockingStop(repository, RULES)?.checkouts).toEqual([repository, worktree]);
    clearStop(worktree, RULES);
    expect(blockingStop(repository, RULES)).toBeUndefined();
  });

  it("is another set's once the rules change, and a set's completed run ends the stops whose rules it all ran", () => {
    rememberStop(main, RULES, "deadline", BUDGETS, 0);
    const bigger = { policies: [...RULES.policies, ruleFile("b")], options: {}, ids: ["a", "b"] };
    const other = { policies: [ruleFile("c"), ruleFile("b")], options: {}, ids: ["c", "b"] };
    expect(blockingStop(main, bigger)).toBeUndefined();
    rememberStop(main, other, "deadline", BUDGETS, 5);
    expect(budgetStops().map(stop => stop.ruleIds)).toEqual([["a"], ["c", "b"]]);
    const version = budgetStopsVersion();
    clearStop(main, bigger, 20);
    expect(budgetStopsVersion()).toBeGreaterThan(version);
    // Rule a ran, so its set's stop ends; of the other set only c is left to show as turned off.
    expect([blockingStop(main, RULES), budgetStops().map(stop => stop.ruleIds)]).toEqual([undefined, [["c"]]]);
    expect(blockingStop(main, other)).toBeDefined();
  });

  it("records each checkout that skipped the set, and changes its version at each change a reader shows", () => {
    const start = budgetStopsVersion();
    rememberStop(main, RULES, "deadline", BUDGETS, 0);
    const remembered = budgetStopsVersion();
    expect(remembered).toBeGreaterThan(start);
    skippedFor(main, RULES);
    expect(budgetStopsVersion()).toBe(remembered);
    clearStop(main, RULES);
    expect(budgetStopsVersion()).toBeGreaterThan(remembered);
  });
});
