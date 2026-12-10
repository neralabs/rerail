import { describe, expect, it, vi } from "vitest";
import { startTray } from "../../src/daemon/tray.js";
import { fakeDaemon, fakeIcon } from "../support/tray.js";

describe("the tray icon", () => {
  it("logs a failed status read once while the daemon keeps failing", async () => {
    const daemon = fakeDaemon();
    const icon = fakeIcon();
    const log = vi.fn();
    daemon.failStatus("ECONNREFUSED", 3);
    const tray = await startTray({ daemon, icon, log, pollMs: 5 });
    await vi.waitFor(() => expect(daemon.statusReads).toBeGreaterThanOrEqual(3));
    expect(log).toHaveBeenCalledTimes(1);
    expect(log.mock.calls[0]?.[0]).toContain("connection refused");
    expect(icon.state).toBe("unreachable");
    await tray.stop();
  });

  it("logs a failed status read once while the daemon keeps timing out", async () => {
    const daemon = fakeDaemon();
    const icon = fakeIcon();
    const log = vi.fn();
    daemon.failStatus("ETIMEDOUT", 3);
    const tray = await startTray({ daemon, icon, log, pollMs: 5 });
    await vi.waitFor(() => expect(daemon.statusReads).toBeGreaterThanOrEqual(3));
    expect(log).toHaveBeenCalledTimes(1);
    expect(log.mock.calls[0]?.[0]).toContain("timed out");
    expect(icon.state).toBe("unreachable");
    await tray.stop();
  });
});
