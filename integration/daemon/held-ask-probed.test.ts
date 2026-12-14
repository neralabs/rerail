/**
 * A session's held `await-deliveries` through the daemon `rerail daemon start` starts, as OMP and Pi hold it. The system
 * probes the daemon's end of that connection (TCP keepalive) once it has carried nothing for a while, so a client that
 * leaves with no close (its network dropped, its machine asleep) still ends the ask, and its session's lease runs
 * again. Linux, where `ss` shows each connection's keepalive timer; Windows and macOS give no such view of a connection.
 */
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, test, vi } from "vitest";
import { makePlace, PACKAGE_ROOT, removePlaces, rerail } from "../support/rerail-place.js";

/** The lease a session keeps with no request of it (`NATIVE_SESSION_LEASE_MS`): probes start well before it ends. */
const LEASE_MS = 60_000;

afterEach(removePlaces);

/** Each established connection the daemon accepted on `port`: its keepalive timer in ms, or undefined when it has none. */
function daemonEnds(port: string): Array<number | undefined> {
  const lines = execFileSync("ss", ["-tnoH", "state", "established", `( sport = :${port} )`], { encoding: "utf8" }).trim().split("\n").filter(Boolean);
  return lines.map(line => {
    const timer = /timer:\(keepalive,(?:(\d+)min)?(?:([\d.]+)sec)?(?:([\d.]+)ms)?/u.exec(line);
    if (timer === null) return undefined;
    return Number(timer[1] ?? 0) * 60_000 + Number(timer[2] ?? 0) * 1_000 + Number(timer[3] ?? 0);
  });
}

describe.runIf(process.platform === "linux")("a session's held ask through a daemon process", () => {
  test("is probed by the system after less than a lease of quiet", async () => {
    const place = makePlace({ autostart: "0" });
    expect((await rerail(PACKAGE_ROOT, place, ["daemon", "start", "--port", "0", "--workspace-root", place.repo])).code).toBe(0);
    const state = JSON.parse(readFileSync(join(place.home, "daemon.json"), "utf8")) as { url: string; accessToken: string; nativeToken: string };
    const send = (body: object): Promise<Response> => fetch(new URL("/native/session", state.url), {
      method: "POST",
      headers: { "content-type": "application/json", "x-rerail-access": state.accessToken, authorization: `Bearer ${state.nativeToken}` },
      body: JSON.stringify({ workspaceRoot: place.repo, sessionId: "probed", host: "pi", ...body }),
    });
    expect((await send({ operation: "initialize", entries: [], input: { cwd: place.repo } })).status).toBe(200);
    expect((await send({ operation: "poll" })).status).toBe(200);
    const asking = send({ operation: "await-deliveries" }).catch(() => undefined);
    // Each connection the daemon accepted shows in `ss` as it is accepted: the probe's timer is read until every one has it.
    const port = new URL(state.url).port;

    await vi.waitFor(() => {
      const ends = daemonEnds(port);
      expect(ends.length).toBeGreaterThanOrEqual(1);
      expect(ends.every(timer => timer !== undefined && timer > 0 && timer < LEASE_MS), `keepalive timers (ms) of the daemon's ends: ${JSON.stringify(ends)}`).toBe(true);
    }, { timeout: 5_000, interval: 100 });
    await rerail(PACKAGE_ROOT, place, ["daemon", "stop"]);
    await asking;
  }, 60_000);
});
