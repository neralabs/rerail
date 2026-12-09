import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { changeScope } from "../../../ui/poll.js";
import { cleanLocalRule, migrateRule } from "../../../ui/render/rule-migrate.js";
import { data } from "../../../ui/state.js";
import type * as Poll from "../../../ui/poll.js";

const { toast, refreshNow } = vi.hoisted(() => ({ toast: vi.fn(), refreshNow: vi.fn(async () => {}) }));
vi.mock("../../../ui/shell.js", () => ({ toast }));
vi.mock("../../../ui/poll.js", async importOriginal => ({ ...(await importOriginal<typeof Poll>()), refreshNow }));

type CapturedRequest = {
  method: string;
  url: string;
  body: unknown;
  answer: (status: number, body?: unknown) => void;
};

const RULE_ID = "local:no-raw-fetch";

describe("Move to repo and Remove local copy actions", () => {
  let requests: CapturedRequest[] = [];
  const posts = () => requests.filter(r => r.method === "POST");

  beforeEach(() => {
    requests = [];
    toast.mockReset();
    refreshNow.mockClear();
    vi.stubGlobal("location", { origin: "http://127.0.0.1:4000" });
    vi.stubGlobal("fetch", (input: URL, init: { method?: string; body?: string } = {}) => {
      const { promise, resolve } = Promise.withResolvers<Response>();
      requests.push({
        method: init.method ?? "GET",
        url: String(input),
        body: init.body === undefined ? undefined : JSON.parse(init.body),
        answer: (status, body) => resolve(new Response(body === undefined ? null : JSON.stringify(body), { status })),
      });
      return promise;
    });
    changeScope({ repository: "repo-a", checkout: "/work/a" });
    data.repository = { setUp: true, repositoryKey: "repo-a", name: "storefront" };
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("posts to migrate, refreshes rules and packs, and toasts the written file path", async () => {
    const running = migrateRule(RULE_ID);
    await vi.waitFor(() => expect(posts()).toHaveLength(1));
    expect(posts()[0]).toMatchObject({
      method: "POST",
      url: "http://127.0.0.1:4000/api/library-rules/local%3Ano-raw-fetch/migrate",
      body: { repository: "repo-a", checkout: "/work/a" },
    });
    posts()[0]!.answer(200, {
      ruleId: RULE_ID,
      checkoutPath: "/work/a",
      filePath: "/work/a/.rerail/rules/no-raw-fetch.json",
      relativePath: ".rerail/rules/no-raw-fetch.json",
      alreadyInRepo: false,
      warnings: [],
    });
    const result = await running;
    expect(result).toMatchObject({ relativePath: ".rerail/rules/no-raw-fetch.json", alreadyInRepo: false });
    expect(refreshNow).toHaveBeenCalledTimes(1);
    expect(toast).toHaveBeenLastCalledWith("Moved to .rerail/rules/no-raw-fetch.json in a — commit it to share with your team.");
  });

  it("surfaces the API's plain-English reason in a failure toast when migration is refused", async () => {
    const running = migrateRule(RULE_ID);
    await vi.waitFor(() => expect(posts()).toHaveLength(1));
    posts()[0]!.answer(409, {
      error: "migration-failed",
      message: 'Git ignores ".rerail/rules/no-raw-fetch.json"; unignore .rerail/rules/ before migrating this rule.',
    });
    expect(await running).toBeNull();
    expect(refreshNow).not.toHaveBeenCalled();
    expect(toast).toHaveBeenLastCalledWith(
      'Couldn’t move to repo. Git ignores ".rerail/rules/no-raw-fetch.json"; unignore .rerail/rules/ before migrating this rule.',
    );
  });

  it("handles waitingForMerge and force clean on Remove local copy", async () => {
    const first = cleanLocalRule(RULE_ID);
    await vi.waitFor(() => expect(posts()).toHaveLength(1));
    expect(posts()[0]).toMatchObject({
      method: "POST",
      url: "http://127.0.0.1:4000/api/library-rules/local%3Ano-raw-fetch/clean",
      body: { repository: "repo-a", checkout: "/work/a" },
    });
    posts()[0]!.answer(200, {
      ruleId: RULE_ID,
      cleaned: false,
      waitingForMerge: { defaultBranch: "refs/heads/main", reason: "Not on main yet." },
    });
    expect(await first).toMatchObject({ cleaned: false, waitingForMerge: { defaultBranch: "refs/heads/main" } });
    expect(refreshNow).not.toHaveBeenCalled();
    expect(toast).toHaveBeenLastCalledWith("Not on main yet. Merge .rerail/rules/ first, or choose Remove anyway.");

    const forced = cleanLocalRule(RULE_ID, { force: true });
    await vi.waitFor(() => expect(posts()).toHaveLength(2));
    expect(posts()[1]).toMatchObject({
      method: "POST",
      url: "http://127.0.0.1:4000/api/library-rules/local%3Ano-raw-fetch/clean",
      body: { repository: "repo-a", checkout: "/work/a", force: true },
    });
    posts()[1]!.answer(200, { ruleId: RULE_ID, cleaned: true, detachedOnly: false });
    expect(await forced).toEqual({ ruleId: RULE_ID, cleaned: true, detachedOnly: false });
    expect(refreshNow).toHaveBeenCalledTimes(1);
    expect(toast).toHaveBeenLastCalledWith("Removed local copy. This repo now uses the file in .rerail/rules.");
  });

  it("toasts a diverged-copy message when waitingForMerge reports diverged: true", async () => {
    const running = cleanLocalRule(RULE_ID);
    await vi.waitFor(() => expect(posts()).toHaveLength(1));
    posts()[0]!.answer(200, {
      ruleId: RULE_ID,
      cleaned: false,
      waitingForMerge: { defaultBranch: "refs/remotes/origin/main", reason: "Differs from local copy.", diverged: true },
    });
    expect(await running).toMatchObject({ cleaned: false, waitingForMerge: { defaultBranch: "refs/remotes/origin/main", diverged: true } });
    expect(refreshNow).not.toHaveBeenCalled();
    expect(toast).toHaveBeenLastCalledWith("The file on origin/main differs from your local copy. Review the difference, or choose Remove anyway.");
  });
});
