import { describe, expect, it } from "vitest";
import { setTimeout as sleep } from "node:timers/promises";

class Migration {
  private done = false;
  start(): void {
    setTimeout(() => {
      this.done = true;
    }, 30);
  }
  finished(): boolean {
    return this.done;
  }
}

async function waitFor(check: () => boolean, deadlineMs: number): Promise<boolean> {
  const deadline = Date.now() + deadlineMs;
  while (Date.now() < deadline) {
    if (check()) return true;
    await sleep(10);
  }
  return check();
}

describe("daemon migration", () => {
  it("finishes the background migration", async () => {
    const migration = new Migration();
    migration.start();
    expect(await waitFor(() => migration.finished(), 10_000)).toBe(true);
  }, 60_000);
});
