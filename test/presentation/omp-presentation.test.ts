import type { ExtensionContext } from "@oh-my-pi/pi-coding-agent";
import { afterEach, expect, it, vi } from "vitest";
import { createOmpPresentation } from "../../src/presentation/omp-presentation.js";
import { readPresentation, type SessionPresentation } from "../../src/presentation/session-presentation.js";

vi.mock("../../src/presentation/session-presentation.js", async () => ({
  readPresentation: vi.fn(),
  formatTerminalStatus: (presentation: SessionPresentation) => presentation.text,
}));
afterEach(() => {
  vi.useRealTimers();
  vi.clearAllMocks();
});

it("never repaints a previous session or a closed widget after an outstanding read completes", async () => {
  const first = Promise.withResolvers<SessionPresentation>();
  const second = Promise.withResolvers<SessionPresentation>();
  const third = Promise.withResolvers<SessionPresentation>();
  vi.mocked(readPresentation).mockReturnValueOnce(first.promise)
    .mockReturnValueOnce(second.promise).mockReturnValueOnce(third.promise);
  let visible: string[] | undefined;
  let tick: (() => void) | undefined;
  const context = (id: string) => ({
    cwd: "/workspace", hasUI: true,
    sessionManager: { getSessionId: () => id },
    ui: { setWidget: (_key: string, lines: string[] | undefined) => { visible = lines; } },
    setInterval: (callback: () => void) => { tick = callback; return 1; },
    clearTimer: () => { tick = undefined; },
  }) as unknown as ExtensionContext;
  const status = (text: string): SessionPresentation => ({ status: "on", text, parts: [], url: null, presence: "compact", repositoryState: "started", counts: null });
  const hud = createOmpPresentation();
  hud.start(context("old"));
  hud.start(context("current"));
  second.resolve(status("Current session"));
  await second.promise;
  expect(visible).toEqual(["Current session"]);
  first.resolve(status("Old session"));
  await first.promise;
  expect(visible).toEqual(["Current session"]);
  tick?.();
  hud.stop();
  third.resolve(status("Closed session"));
  await third.promise;
  expect(visible).toBeUndefined();
});

it("draws no footer, without asking a daemon, where the host knows Rerail is off (#298)", () => {
  let visible: string[] | undefined;
  let polling = false;
  const context = {
    cwd: "/workspace", hasUI: true,
    sessionManager: { getSessionId: () => "off" },
    ui: { setWidget: (_key: string, lines: string[] | undefined) => { visible = lines; } },
    setInterval: () => { polling = true; return 1; },
    clearTimer: () => undefined,
  } as unknown as ExtensionContext;
  createOmpPresentation().start(context, { off: true });
  expect(visible).toBeUndefined();
  expect(readPresentation).not.toHaveBeenCalled();
  expect(polling).toBe(false);
});

it("draws no line, not an empty one, when the daemon says Rerail is not on here (#298)", async () => {
  vi.mocked(readPresentation).mockResolvedValueOnce({
    status: "not-on-here", text: "", parts: [], url: null, presence: "compact", repositoryState: "stopped", counts: null,
  });
  const widgets: Array<string[] | undefined> = [];
  const context = {
    cwd: "/workspace", hasUI: true,
    sessionManager: { getSessionId: () => "stopped" },
    ui: { setWidget: (_key: string, lines: string[] | undefined) => { widgets.push(lines); } },
    setInterval: () => 1,
    clearTimer: () => undefined,
  } as unknown as ExtensionContext;
  createOmpPresentation().start(context);
  await vi.waitFor(() => expect(readPresentation).toHaveBeenCalled());
  await Promise.resolve();
  expect(widgets.every(lines => lines === undefined)).toBe(true);
});

it("says session events are being dropped while the daemon's status still reads, and clears it when they stop", async () => {
  const read = Promise.withResolvers<SessionPresentation>();
  vi.mocked(readPresentation).mockReturnValueOnce(read.promise);
  let visible: string[] | undefined;
  const context = {
    cwd: "/workspace", hasUI: true,
    sessionManager: { getSessionId: () => "dropping" },
    ui: { setWidget: (_key: string, lines: string[] | undefined) => { visible = lines; } },
    setInterval: () => 1,
    clearTimer: () => undefined,
  } as unknown as ExtensionContext;
  const hud = createOmpPresentation();
  hud.start(context);
  hud.dropped(1);
  expect(visible).toEqual(["Rerail: 1 session event dropped — daemon not answering"]);
  // `/healthz` may answer while the session's own requests do not: both lines show.
  read.resolve({ status: "on", text: "Rerail ● 3 rules", parts: [], url: null, presence: "compact", repositoryState: "started", counts: null });
  await read.promise;
  hud.dropped(4);
  expect(visible).toEqual(["Rerail ● 3 rules", "Rerail: 4 session events dropped — daemon not answering"]);
  hud.dropped(0);
  expect(visible).toEqual(["Rerail ● 3 rules"]);
  hud.stop();
});

it("keeps a silent footer silent while session events are being dropped", async () => {
  vi.mocked(readPresentation).mockResolvedValueOnce({ status: "on", text: "Rerail ● 3 rules", parts: [], url: null, presence: "silent", repositoryState: "started", counts: null });
  let visible: string[] | undefined;
  let painted = false;
  const context = {
    cwd: "/workspace", hasUI: true,
    sessionManager: { getSessionId: () => "silent" },
    ui: { setWidget: (_key: string, lines: string[] | undefined) => { visible = lines; painted = true; } },
    setInterval: () => 1,
    clearTimer: () => undefined,
  } as unknown as ExtensionContext;
  const hud = createOmpPresentation();
  hud.start(context);
  await vi.waitFor(() => expect(painted).toBe(true));
  hud.dropped(2);
  expect(visible).toBeUndefined();
  hud.stop();
});

it.each([
  ["indexing", (hud: ReturnType<typeof createOmpPresentation>) => hud.indexing(true)],
  ["dropped events", (hud: ReturnType<typeof createOmpPresentation>) => hud.dropped(2)],
] as const)("keeps a silent footer silent across a same-session restart while the next read is pending (%s)", async (_state, activate) => {
  const nextRead = Promise.withResolvers<SessionPresentation>();
  vi.mocked(readPresentation)
    .mockResolvedValueOnce({ status: "on", text: "Rerail ● 3 rules", parts: [], url: null, presence: "silent", repositoryState: "started", counts: null })
    .mockReturnValueOnce(nextRead.promise);
  const widgets: Array<string[] | undefined> = [];
  const context = {
    cwd: "/workspace", hasUI: true,
    sessionManager: { getSessionId: () => "silent-restart" },
    ui: { setWidget: (_key: string, lines: string[] | undefined) => { widgets.push(lines); } },
    setInterval: () => 1,
    clearTimer: () => undefined,
  } as unknown as ExtensionContext;
  const hud = createOmpPresentation("pi");
  hud.start(context);
  await vi.waitFor(() => expect(widgets).toHaveLength(1));
  activate(hud);
  hud.start(context);
  expect(widgets.every(lines => lines === undefined)).toBe(true);
  nextRead.resolve({ status: "on", text: "Rerail ● 3 rules", parts: [], url: null, presence: "silent", repositoryState: "started", counts: null });
  await nextRead.promise;
  expect(widgets.every(lines => lines === undefined)).toBe(true);
  hud.stop();
});

it("keeps the prior status line across a same-session restart while the next read is pending, and resets it for another session", async () => {
  const nextRead = Promise.withResolvers<SessionPresentation>();
  const otherRead = Promise.withResolvers<SessionPresentation>();
  vi.mocked(readPresentation)
    .mockResolvedValueOnce({ status: "on", text: "Rerail ● 3 rules", parts: [], url: null, presence: "compact", repositoryState: "started", counts: null })
    .mockReturnValueOnce(nextRead.promise)
    .mockReturnValueOnce(otherRead.promise);
  let visible: string[] | undefined;
  const makeContext = (id: string) => ({
    cwd: "/workspace", hasUI: true,
    sessionManager: { getSessionId: () => id },
    ui: { setWidget: (_key: string, lines: string[] | undefined) => { visible = lines; } },
    setInterval: () => 1,
    clearTimer: () => undefined,
  }) as unknown as ExtensionContext;
  const same = makeContext("same");
  const hud = createOmpPresentation("pi");
  hud.start(same);
  await vi.waitFor(() => expect(visible).toEqual(["Rerail ● 3 rules"]));
  hud.indexing(true);
  expect(visible).toEqual(["Rerail ● 3 rules · indexing"]);

  hud.start(same);
  expect(visible).toEqual(["Rerail ● 3 rules · indexing"]);

  hud.start(makeContext("other"));
  expect(visible).toEqual(["Rerail · indexing"]);
  nextRead.resolve({ status: "on", text: "Rerail ● 3 rules", parts: [], url: null, presence: "compact", repositoryState: "started", counts: null });
  otherRead.resolve({ status: "on", text: "Rerail ● 5 rules", parts: [], url: null, presence: "compact", repositoryState: "started", counts: null });
  hud.stop();
});

it("shows indexing after 500 ms while opening, skips it on a quick open, and clears it on settle or failure", async () => {
  vi.useFakeTimers();
  const read = Promise.withResolvers<SessionPresentation>();
  vi.mocked(readPresentation).mockReturnValueOnce(read.promise);
  let visible: string[] | undefined;
  const context = {
    cwd: "/workspace", hasUI: true,
    sessionManager: { getSessionId: () => "indexing" },
    ui: { setWidget: (_key: string, lines: string[] | undefined) => { visible = lines; } },
    setInterval: () => 1,
    clearTimer: () => undefined,
  } as unknown as ExtensionContext;
  const hud = createOmpPresentation("pi");
  hud.start(context);

  // Quick open: settles before the grace period, so the footer never flickers `indexing`.
  const quick = Promise.withResolvers<void>();
  hud.watchIndexing({}, () => quick.promise);
  await vi.advanceTimersByTimeAsync(499);
  expect(visible).toBeUndefined();
  quick.resolve();
  await vi.advanceTimersByTimeAsync(500);
  expect(visible).toBeUndefined();

  // Slow open before the first status read: shows `Rerail · indexing`, then appends to the status once read.
  const slow = Promise.withResolvers<void>();
  hud.watchIndexing({}, () => slow.promise);
  await vi.advanceTimersByTimeAsync(499);
  expect(visible).toBeUndefined();
  await vi.advanceTimersByTimeAsync(1);
  expect(visible).toEqual(["Rerail · indexing"]);
  read.resolve({ status: "on", text: "Rerail ● 3 rules", parts: [], url: null, presence: "compact", repositoryState: "started", counts: null });
  await read.promise;
  expect(visible).toEqual(["Rerail ● 3 rules · indexing"]);
  slow.resolve();
  await vi.advanceTimersByTimeAsync(0);
  expect(visible).toEqual(["Rerail ● 3 rules"]);

  // A failed wait clears the indicator rather than leaving it stuck.
  const failing = Promise.withResolvers<void>();
  hud.watchIndexing({}, () => failing.promise);
  await vi.advanceTimersByTimeAsync(500);
  expect(visible).toEqual(["Rerail ● 3 rules · indexing"]);
  failing.reject(new Error("daemon closed"));
  await vi.advanceTimersByTimeAsync(0);
  expect(visible).toEqual(["Rerail ● 3 rules"]);
  hud.stop();
});

it("skips re-watching the same owner unless rebuilt, keeps indexing steady across an in-flight rebuild, and clears indexing on clearIndexing or off", async () => {
  vi.useFakeTimers();
  vi.mocked(readPresentation).mockResolvedValue({ status: "on", text: "Rerail ● 3 rules", parts: [], url: null, presence: "compact", repositoryState: "started", counts: null });
  const widgets: Array<string[] | undefined> = [];
  const context = {
    cwd: "/workspace", hasUI: true,
    sessionManager: { getSessionId: () => "owner" },
    ui: { setWidget: (_key: string, lines: string[] | undefined) => { widgets.push(lines); } },
    setInterval: () => 1,
    clearTimer: () => undefined,
  } as unknown as ExtensionContext;
  const hud = createOmpPresentation("pi");
  hud.start(context);
  await vi.advanceTimersByTimeAsync(0);

  const owner = {};
  const first = Promise.withResolvers<void>();
  const second = Promise.withResolvers<void>();
  const third = Promise.withResolvers<void>();
  const wait = vi.fn<() => Promise<void>>()
    .mockReturnValueOnce(first.promise)
    .mockReturnValueOnce(second.promise)
    .mockReturnValueOnce(third.promise);
  hud.watchIndexing(owner, wait);
  hud.watchIndexing(owner, wait);
  expect(wait).toHaveBeenCalledTimes(1);
  await vi.advanceTimersByTimeAsync(500);
  expect(widgets.at(-1)).toEqual(["Rerail ● 3 rules · indexing"]);

  // Rebuilding while indexing is already showing keeps it steady without flickering off.
  widgets.length = 0;
  hud.watchIndexing(owner, wait, { rebuild: true });
  expect(wait).toHaveBeenCalledTimes(2);
  expect(widgets).toEqual([]);
  first.resolve();
  await vi.advanceTimersByTimeAsync(0);
  expect(widgets).toEqual([]);
  second.resolve();
  await vi.advanceTimersByTimeAsync(0);
  expect(widgets.at(-1)).toEqual(["Rerail ● 3 rules"]);

  // Already settled for the same owner: re-watching without rebuild does not ask again.
  hud.watchIndexing(owner, wait);
  expect(wait).toHaveBeenCalledTimes(2);

  // Rebuilding after settle watches again; clearIndexing cancels it before the grace period elapses.
  hud.watchIndexing(owner, wait, { rebuild: true });
  expect(wait).toHaveBeenCalledTimes(3);
  hud.clearIndexing();
  await vi.advanceTimersByTimeAsync(500);
  expect(widgets.at(-1)).toEqual(["Rerail ● 3 rules"]);

  // Starting in an off checkout clears an active indicator and draws nothing.
  const fourth = Promise.withResolvers<void>();
  hud.watchIndexing({}, () => fourth.promise);
  await vi.advanceTimersByTimeAsync(500);
  expect(widgets.at(-1)).toEqual(["Rerail ● 3 rules · indexing"]);
  hud.start(context, { off: true });
  expect(widgets.at(-1)).toBeUndefined();
  third.resolve();
  fourth.resolve();
  hud.stop();
});
