import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { changeScope } from "../../ui/poll.js";
import { removeRule, restoreRule } from "../../ui/rule-remove.js";
import { data, keepRestoredDates } from "../../ui/state.js";
import type * as Poll from "../../ui/poll.js";

const { toast } = vi.hoisted(() => ({ toast: vi.fn() }));
vi.mock("../../ui/shell.js", () => ({ closePanel: () => {}, toast }));
// The page's poll is not under test: a refresh after a write finishes at once.
vi.mock("../../ui/poll.js", async importOriginal => ({ ...(await importOriginal<typeof Poll>()), refreshNow: async () => {} }));

type Request = { method: string; url: string; body: unknown; answer: (status: number, body?: unknown) => void };

const RULE = "lib:money-as-cents";
const FIRST_ADDED = 1_000;

describe("Undo on a deleted rule", () => {
  let requests: Request[] = [];
  const writes = () => requests.filter(r => r.method === "PUT");

  beforeEach(() => {
    requests = [];
    toast.mockReset();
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
    changeScope({ repository: "A", checkout: "/work/a" });
    data.repository = { setUp: true, repositoryKey: "A", name: "storefront" };
    data.rules = new Map([[RULE, {
      origin: "user",
      kind: "code",
      rule: { id: RULE, clauses: [{ violation: { message: "Money as cents" } }] },
      addedAt: FIRST_ADDED,
      folderStates: [{ folder: "", source: { kind: "library_rule", id: RULE } }],
    }]]);
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("adds the rule back to the repository it was deleted from, after the page switched to another", async () => {
    const deleting = removeRule(RULE);
    await vi.waitFor(() => expect(writes()).toHaveLength(1));
    writes()[0]!.answer(200, {});
    await deleting;
    expect(toast).toHaveBeenLastCalledWith("Deleted from storefront.", { action: { label: "Undo", act: "ruleundo", id: RULE } });

    changeScope({ repository: "B", checkout: "/work/b" });
    const restoring = restoreRule(RULE);

    await vi.waitFor(() => expect(writes()).toHaveLength(2));
    expect(writes()[1]).toMatchObject({
      url: expect.stringMatching(/\/api\/repository\/attachments$/u),
      body: { repository: "A", checkout: "/work/a", add: [{ sourceKind: "library_rule", sourceId: RULE, folder: "" }] },
    });
    writes()[1]!.answer(200, {});
    await restoring;
    expect(toast).toHaveBeenLastCalledWith("Restored to storefront.");
  });

  it("keeps the date the rule was first added, which the daemon gives anew to the attachments it adds back", async () => {
    const deleting = removeRule(RULE);
    await vi.waitFor(() => expect(writes()).toHaveLength(1));
    writes()[0]!.answer(200, {});
    await deleting;
    const restoring = restoreRule(RULE);
    await vi.waitFor(() => expect(writes()).toHaveLength(2));
    const putBackAt = Date.now();
    writes()[1]!.answer(200, {});
    await restoring;

    // The rules answer after the Undo dates the rule as added by it: the page dates it as first added.
    const read = () => new Map([[RULE, { addedAt: putBackAt }]]), after = Date.now() + 1;
    expect(keepRestoredDates(read(), "A", after).get(RULE)!.addedAt).toBe(FIRST_ADDED);
    // Only in the repository it was put back in.
    expect(keepRestoredDates(read(), "B", after).get(RULE)!.addedAt).toBe(putBackAt);
    // Added again later, from outside the dashboard: that date stands.
    const later = Date.now() + 60_000;
    expect(keepRestoredDates(new Map([[RULE, { addedAt: later }]]), "A", later).get(RULE)!.addedAt).toBe(later);
    // That record no longer applies and is gone: back at the Undo's date, the rule keeps it.
    expect(keepRestoredDates(read(), "A", later).get(RULE)!.addedAt).toBe(putBackAt);
  });

  it("forgets a rule put back that a read sent after the Undo no longer holds, and not one a read sent before it lacks", async () => {
    const deleting = removeRule(RULE);
    await vi.waitFor(() => expect(writes()).toHaveLength(1));
    writes()[0]!.answer(200, {});
    await deleting;
    const restoring = restoreRule(RULE);
    await vi.waitFor(() => expect(writes()).toHaveLength(2));
    const putBackAt = Date.now();
    writes()[1]!.answer(200, {});
    await restoring;

    // A read sent before the Undo answers without the rule: the record stays for the read after it.
    keepRestoredDates(new Map(), "A", putBackAt - 1);
    expect(keepRestoredDates(new Map([[RULE, { addedAt: putBackAt }]]), "A", Date.now() + 1).get(RULE)!.addedAt).toBe(FIRST_ADDED);
    // A read sent after the Undo answers without it: deleted again, so the record goes.
    keepRestoredDates(new Map(), "A", Date.now() + 1);
    expect(keepRestoredDates(new Map([[RULE, { addedAt: putBackAt }]]), "A", Date.now() + 1).get(RULE)!.addedAt).toBe(putBackAt);
  });
});
