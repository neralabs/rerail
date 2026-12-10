import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { runBridge } from "../../src/api/mcp-bridge.js";

function jsonResponse(status: number, body: unknown): Response {
  return new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });
}

describe("the bridge's health checks", () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  it("keeps every wait of a call when the first health check is slow", async () => {
    // The new daemon answers its first health check after 1.5 s, and every later one at once.
    const firstCheck = Promise.withResolvers<void>();
    let checks = 0;
    const health = async (): Promise<Response> => {
      checks += 1;
      if (checks === 1) {
        firstCheck.resolve();
        await new Promise((resolve) => setTimeout(resolve, 1_500));
      }
      return jsonResponse(200, { status: "ok", pid: process.pid });
    };
    const refused = async (): Promise<Response> => {
      throw new TypeError("fetch failed");
    };
    const pending = runBridge(["ping"], [refused], { health });
    await firstCheck.promise;
    await vi.advanceTimersByTimeAsync(1_500);
    const run = await pending;
    expect(run.stdout).toHaveLength(1);
    expect(checks).toBe(2);
  });
});
