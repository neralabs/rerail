import { afterEach, describe, expect, it, vi } from "vitest";
import { send } from "../../ui/api.js";
import { failed } from "../../ui/format.js";
import { modeFailedText } from "../../ui/render/rule-sheet-model.js";

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("a failure toast", () => {
  it.each([
    ["the daemon did not answer within 30 s", "Couldn’t save. The daemon did not answer within 30 s."],
    ["PUT /api/repository/settings answered 503", "Couldn’t save. PUT /api/repository/settings answered 503."],
    ['PUT /api/x answered 403: {"error":"nope"}', 'Couldn’t save. PUT /api/x answered 403: {"error":"nope"}'],
    ["Already a sentence.", "Couldn’t save. Already a sentence."],
    ["  spread\nover lines  ", "Couldn’t save. Spread over lines."],
  ])("says what failed, then %j as a sentence", (message, text) => {
    expect(failed("Couldn’t save", new Error(message))).toBe(text);
  });

  it("says only what failed when the error has no message", () => {
    expect(failed("Couldn’t save", new Error(""))).toBe("Couldn’t save.");
  });

  it("says a change the daemon made but could not confirm on the disk in the daemon's words alone", async () => {
    const message = "the change was made, but Rerail could not confirm it is on the disk: a power cut may still undo it, and trying it again may make it twice (EIO: i/o error, fsync)";
    vi.stubGlobal("location", { origin: "http://127.0.0.1:4000" });
    vi.stubGlobal("fetch", async () => new Response(JSON.stringify({ error: "not-on-disk", message }), { status: 503 }));
    const error: unknown = await send("PUT", "/api/presentation-preferences", { presence: "silent" }).then(() => undefined, (refusal: unknown) => refusal);
    expect(failed("Couldn’t change the footer setting", error))
      .toBe("The change was made, but Rerail could not confirm it is on the disk: a power cut may still undo it, and trying it again may make it twice (EIO: i/o error, fsync).");
  });

  it("says a change another process's write lock kept from being made in the daemon's words, after what failed", async () => {
    const message = "the change was not made: another process held the database's write lock; try it again once that has finished";
    vi.stubGlobal("location", { origin: "http://127.0.0.1:4000" });
    vi.stubGlobal("fetch", async () => new Response(JSON.stringify({ error: "database-busy", message }), { status: 503 }));
    const error: unknown = await send("PUT", "/api/repository/settings", { mode: "log" }).then(() => undefined, (refusal: unknown) => refusal);
    expect(failed("Couldn’t save", error))
      .toBe("Couldn’t save. The change was not made: another process held the database's write lock; try it again once that has finished.");
  });
});

describe("a mode change's failure toast, from what send throws", () => {
  const sent = async () => send("PUT", "/api/repository/settings", { mode: "log" }).then(() => undefined, (refusal: unknown) => refusal);

  it("says Rerail can't be reached when the request never got an answer, keeping fetch's words for other toasts", async () => {
    vi.stubGlobal("location", { origin: "http://127.0.0.1:4000" });
    vi.stubGlobal("fetch", async () => { throw new TypeError("Failed to fetch"); });
    const error = await sent();
    expect(modeFailedText("Log only", error, 0)).toBe("Couldn’t change to Log only. Can’t reach Rerail; check that it’s running.");
    expect(failed("Couldn’t save", error)).toBe("Couldn’t save. Failed to fetch.");
  });

  it("keeps an aborted request's reason, as the write timeout needs", async () => {
    vi.stubGlobal("location", { origin: "http://127.0.0.1:4000" });
    const reason = Object.assign(new Error("the daemon did not answer within 30 s"), { name: "WriteTimeout" });
    vi.stubGlobal("fetch", async () => { throw reason; });
    const controller = new AbortController();
    controller.abort(reason);
    const error = await send("PUT", "/api/repository/settings", { mode: "log" }, { signal: controller.signal }).then(() => undefined, (refusal: unknown) => refusal);
    expect(error).toBe(reason);
  });

  it("gives the database's own reason when it is busy", async () => {
    vi.stubGlobal("location", { origin: "http://127.0.0.1:4000" });
    vi.stubGlobal("fetch", async () => new Response(JSON.stringify({ error: "database-busy", message: "another process held the database's write lock; try it again once that has finished" }), { status: 503 }));
    expect(modeFailedText("Steer", await sent(), 0)).toBe("Couldn’t change to Steer. Another process held the database's write lock; try it again once that has finished.");
  });

  it("never shows the request or the daemon's raw answer", async () => {
    vi.stubGlobal("location", { origin: "http://127.0.0.1:4000" });
    vi.stubGlobal("fetch", async () => new Response(JSON.stringify({ error: "boom" }), { status: 500 }));
    expect(modeFailedText("Steer", await sent(), 0)).toBe("Couldn’t change to Steer. Try again.");
  });
});
