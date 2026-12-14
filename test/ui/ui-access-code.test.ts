import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ACCESS_KEY, adoptAccessCode, get } from "../../ui/api.js";

/** This origin's storage, holding the capability of a link opened before. */
let stored: Map<string, string>;
/** The codes the test daemon issued and not yet exchanged. */
let issued: Set<string>;
/** The `x-rerail-access` each `/healthz` read carried. */
let sent: Array<string | null>;
/** Whether the test daemon answers at all. */
let answering: boolean;

const WORKING = "working-capability";
const CURRENT = "current-capability";

beforeEach(() => {
  stored = new Map([[ACCESS_KEY, WORKING]]);
  issued = new Set(["issued-code"]);
  sent = [];
  answering = true;
  vi.stubGlobal("location", { origin: "http://127.0.0.1:4000" });
  vi.stubGlobal("localStorage", {
    getItem: (key: string) => stored.get(key) ?? null,
    setItem: (key: string, value: string) => void stored.set(key, value),
  });
  vi.stubGlobal("fetch", async (input: URL, init: RequestInit = {}) => {
    if (!answering) throw new TypeError("fetch failed");
    const url = new URL(input);
    const headers = new Headers(init.headers);
    if (url.pathname === "/access/token" && init.method === "POST") {
      const code = headers.get("x-rerail-access-code") ?? "";
      if (!issued.delete(code)) return new Response(JSON.stringify({ error: "access-code-invalid" }), { status: 401 });
      return new Response(JSON.stringify({ accessToken: CURRENT }), { status: 200 });
    }
    if (url.pathname === "/healthz") {
      sent.push(headers.get("x-rerail-access"));
      return new Response(JSON.stringify({ status: "ok" }), { status: 200 });
    }
    throw new Error(`unexpected ${url.pathname}`);
  });
});

afterEach(() => {
  vi.unstubAllGlobals();
});

// Any web page can send the browser to the dashboard's address with a value of its choosing in the link.
describe("the code in the link that opened the dashboard", () => {
  it("leaves the capability this browser holds in place when the daemon refuses the code", async () => {
    expect(await adoptAccessCode("attacker-chosen-value")).toBe(false);

    expect(stored.get(ACCESS_KEY)).toBe(WORKING);
    await get("/healthz");
    expect(sent).toEqual([WORKING]);
  });

  it("stores the capability the daemon gives for a code it issued, and that code works once", async () => {
    expect(await adoptAccessCode("issued-code")).toBe(true);
    expect(stored.get(ACCESS_KEY)).toBe(CURRENT);

    // The same link again, from the browser's history: refused, and what the page holds stays.
    expect(await adoptAccessCode("issued-code")).toBe(false);
    expect(stored.get(ACCESS_KEY)).toBe(CURRENT);
    await get("/healthz");
    expect(sent).toEqual([CURRENT]);
  });

  it("leaves the capability in place when the daemon does not answer, and asks nothing without a code", async () => {
    answering = false;
    expect(await adoptAccessCode("issued-code")).toBe(false);
    answering = true;
    expect(await adoptAccessCode("")).toBe(false);
    expect(await adoptAccessCode(undefined)).toBe(false);

    expect(stored.get(ACCESS_KEY)).toBe(WORKING);
    expect(issued).toEqual(new Set(["issued-code"]));
  });
});
