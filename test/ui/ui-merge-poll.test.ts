import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { MergeAssistStatus } from "../../src/engine/index.js";
import { captureScope, changeScope, mergeAssistMark, mergeAssistReadAfter, refresh, setNeeds, writeMergeAssist } from "../../ui/poll.js";
import { data, setScope, ui } from "../../ui/state.js";
import { currentNeeds } from "../../ui/views/index.js";
import { sampleStatus } from "../support/merge-assist/status.js";
import { conflict } from "./support/merge-conflicts.js";

/** A request the test answers itself: every Merge Assist write, and its reads while `holding`. */
interface Held { method: string; url: URL; resolve: (response: Response) => void }

let requested: URL[] = [];
let held: Held[] = [];
let holding = false;
/** How the daemon answers a Merge Assist read the test does not hold. */
let mergeRead: () => Response;
/** The daemon's process id, which a restart changes. */
let pid = 1;
/** The experiments /healthz says this daemon runs. */
let experiments: string[] = ["MERGE_ASSIST"];

const json = (body: unknown, code = 200): Response => new Response(JSON.stringify(body), { status: code });

/** Merge Assist on, with one conflict open (`open`) or dismissed (`dismissed`). */
const status = (conflictStatus: "open" | "dismissed"): MergeAssistStatus => sampleStatus("/work/a", {
  conflicts: [conflict("c1", {
    status: conflictStatus,
    dismissal: conflictStatus === "dismissed" ? { name: "akim", at: "2026-11-02T11:00:00Z" } : null,
  })],
});

/** Every other read a poll makes, each empty. */
function emptyDaemon(url: URL): Response {
  if (url.pathname === "/healthz") return json({ version: "1", pid, experiments });
  if (url.pathname === "/api/repositories") return json({ repositories: [] });
  if (url.pathname === "/api/repository") return json({ repository: data.repository, checkout: null });
  if (url.pathname === "/api/repository/rules") return json({ rules: [], unavailable: [] });
  if (url.pathname === "/api/rule-packs") return json({ packs: [] });
  throw new Error(`unexpected ${url.pathname}`);
}

const reads = () => held.filter(r => r.method === "GET");
const writes = () => held.filter(r => r.method !== "GET");
const dismiss = () => writeMergeAssist(captureScope(), "POST", "/api/merge-assist/conflicts/dismiss", { conflictId: "c1" });

beforeEach(() => {
  requested = [];
  held = [];
  holding = false;
  mergeRead = () => json(status("open"));
  pid = 1;
  experiments = ["MERGE_ASSIST"];
  vi.stubGlobal("location", { origin: "http://127.0.0.1:4000" });
  vi.stubGlobal("fetch", async (input: URL, init: { method?: string } = {}) => {
    const url = new URL(input);
    const method = init.method ?? "GET";
    requested.push(url);
    if (!url.pathname.startsWith("/api/merge-assist")) return emptyDaemon(url);
    if (method === "GET" && !holding) return mergeRead();
    const { promise, resolve } = Promise.withResolvers<Response>();
    held.push({ method, url, resolve });
    return promise;
  });
  setScope({ repository: "A", checkout: "/work/a" });
  data.repository = { setUp: true, repositoryKey: "A" };
  Object.assign(data, { health: null, mergeAssist: null, mergeAssistError: null, mergeAssistExperiment: null });
  ui.view = "merge";
  ui.panel = null;
  setNeeds(currentNeeds);
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("Merge Assist reads and writes", () => {
  it("drops a read sent before a write once the write has answered: it may hold the state from before it", async () => {
    holding = true;
    const polling = refresh();
    await vi.waitFor(() => expect(reads()).toHaveLength(1));

    const dismissing = dismiss();
    await vi.waitFor(() => expect(writes()).toHaveLength(1));
    writes()[0]!.resolve(json(status("dismissed")));
    expect((await dismissing)!.conflicts[0]!.status).toBe("dismissed");

    reads()[0]!.resolve(json(status("open")));
    await polling;
    expect(data.mergeAssist!.conflicts[0]!.status).toBe("dismissed");
  });

  it("drops a read sent while a write is out, though it answers after the write", async () => {
    const dismissing = dismiss();
    await vi.waitFor(() => expect(writes()).toHaveLength(1));
    holding = true;
    const polling = refresh();
    await vi.waitFor(() => expect(reads()).toHaveLength(1));

    writes()[0]!.resolve(json(status("dismissed")));
    await dismissing;
    reads()[0]!.resolve(json(status("open")));
    await polling;
    expect(data.mergeAssist!.conflicts[0]!.status).toBe("dismissed");
  });

  it("keeps the answer of the latest write when an earlier one answers last", async () => {
    const first = dismiss();
    const second = dismiss();
    await vi.waitFor(() => expect(writes()).toHaveLength(2));
    writes()[1]!.resolve(json(status("dismissed")));
    await second;
    writes()[0]!.resolve(json(status("open")));
    await first;
    expect(data.mergeAssist!.conflicts[0]!.status).toBe("dismissed");
  });

  it("takes a read sent after the last write answered", async () => {
    const dismissing = dismiss();
    await vi.waitFor(() => expect(writes()).toHaveLength(1));
    writes()[0]!.resolve(json(status("dismissed")));
    await dismissing;
    await refresh();
    expect(data.mergeAssist!.conflicts[0]!.status).toBe("open");
  });

  it("reads the sidebar's count at most every 30 s while Merge Assist cannot be read, not on every poll", async () => {
    ui.view = "settings";
    mergeRead = () => json({ error: "internal" }, 500);

    await refresh();
    await refresh();

    expect(data.mergeAssistError).toMatch(/answered 500$/u);
    expect(requested.filter(url => url.pathname === "/api/merge-assist")).toHaveLength(1);
  });

  it("stops reading Merge Assist once the daemon answers that its experiment is off, on its page and for the sidebar", async () => {
    mergeRead = () => json({ error: "experimental-off", message: "Merge Assist is experimental and off." }, 404);

    await refresh();
    expect(data).toMatchObject({ mergeAssistExperiment: false, mergeAssist: null, mergeAssistError: null });
    expect(data.disconnected).toBe(false);
    await refresh();
    ui.view = "settings";
    await refresh();

    expect(requested.filter(url => url.pathname === "/api/merge-assist")).toHaveLength(1);
  });

  it("does not request Merge Assist when /healthz says its experiment is off", async () => {
    experiments = [];

    await refresh();

    expect(data.mergeAssistExperiment).toBe(false);
    expect(requested.filter(url => url.pathname === "/api/merge-assist")).toHaveLength(0);
  });

  it("reads Merge Assist again when /healthz shows a restarted daemon runs the experiment", async () => {
    experiments = [];
    await refresh();
    expect(data.mergeAssistExperiment).toBe(false);
    expect(requested.filter(url => url.pathname === "/api/merge-assist")).toHaveLength(0);

    pid = 2;
    experiments = ["MERGE_ASSIST"];
    await refresh();

    expect(data.mergeAssistExperiment).toBe(true);
    expect(data.mergeAssist!.conflicts[0]!.status).toBe("open");
    expect(requested.filter(url => url.pathname === "/api/merge-assist")).toHaveLength(1);
  });

  it("stops reading Merge Assist when a restarted daemon turns its experiment off", async () => {
    await refresh();
    expect(data.mergeAssistExperiment).toBe(true);
    expect(data.mergeAssist).not.toBeNull();

    pid = 2;
    experiments = [];
    await refresh();

    expect(data).toMatchObject({ mergeAssistExperiment: false, mergeAssist: null, mergeAssistError: null });
    expect(requested.filter(url => url.pathname === "/api/merge-assist")).toHaveLength(1);
  });

  it("keeps Merge Assist in the sidebar when a read fails but /healthz lists the experiment", async () => {
    mergeRead = () => json({ error: "checkout-not-found", message: "no such checkout" }, 404);

    await refresh();

    expect(data.mergeAssistExperiment).toBe(true);
    expect(data.mergeAssistError).not.toBeNull();
  });

  it("keeps the API's own message of a failed read for the page to say why", async () => {
    mergeRead = () => json({ error: "checkout-not-found", message: "Rerail does not know the checkout /work/a." }, 404);

    await refresh();

    expect(data.mergeAssistError).toBe("Rerail does not know the checkout /work/a.");
  });
});

describe("whether the status shown was read after a conflict link was followed", () => {
  it("is not for a status read before the link, and is once a read sent after it answers", async () => {
    await refresh();
    const mark = mergeAssistMark();
    expect(mergeAssistReadAfter(mark)).toBe(false);

    await refresh();
    expect(mergeAssistReadAfter(mark)).toBe(true);
  });

  it("is not for a read already out when the link was followed, though it answers after", async () => {
    holding = true;
    const polling = refresh();
    await vi.waitFor(() => expect(reads()).toHaveLength(1));
    const mark = mergeAssistMark();

    reads()[0]!.resolve(json(status("open")));
    await polling;
    expect(data.mergeAssist).not.toBeNull();
    expect(mergeAssistReadAfter(mark)).toBe(false);
  });

  it("is once a write sent after the link answers the status", async () => {
    await refresh();
    const mark = mergeAssistMark();
    const dismissing = dismiss();
    await vi.waitFor(() => expect(writes()).toHaveLength(1));
    writes()[0]!.resolve(json(status("dismissed")));
    await dismissing;

    expect(mergeAssistReadAfter(mark)).toBe(true);
  });
});

// Last in the file: `changeScope` polls now and schedules the next poll, which no later test should see.
describe("Merge Assist when the page moves to another checkout", () => {
  const readFor = (checkout: string) => reads().find(r => r.url.searchParams.get("checkout") === checkout);

  it("drops a read of the previous checkout that answers after the switch, and takes the new checkout's", async () => {
    holding = true;
    void refresh();
    await vi.waitFor(() => expect(readFor("/work/a")).toBeDefined());

    changeScope({ repository: "B", checkout: "/work/b" });
    readFor("/work/a")!.resolve(json(status("open")));
    await vi.waitFor(() => expect(readFor("/work/b")).toBeDefined());
    expect(data.mergeAssist).toBeNull();

    readFor("/work/b")!.resolve(json(sampleStatus("/work/b")));
    await vi.waitFor(() => expect(data.mergeAssist?.checkout).toBe("/work/b"));
  });

  it("takes the new checkout's first read, though a write to the previous one answers while it is out", async () => {
    const dismissing = dismiss();
    await vi.waitFor(() => expect(writes()).toHaveLength(1));

    holding = true;
    changeScope({ repository: "B", checkout: "/work/b" });
    await vi.waitFor(() => expect(readFor("/work/b")).toBeDefined());
    writes()[0]!.resolve(json(status("dismissed")));
    expect(await dismissing).toBeNull();

    readFor("/work/b")!.resolve(json(sampleStatus("/work/b")));
    await vi.waitFor(() => expect(data.mergeAssist?.checkout).toBe("/work/b"));
  });
});
