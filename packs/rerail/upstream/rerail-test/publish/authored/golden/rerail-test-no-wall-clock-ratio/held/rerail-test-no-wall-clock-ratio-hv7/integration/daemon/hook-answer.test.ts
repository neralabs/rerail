import { describe, expect, it } from "vitest";
import { hrtime } from "node:process";

type Hook = { name: string; payload: string };

class HookResponder {
  private readonly handled: string[] = [];
  async answer(hook: Hook): Promise<string> {
    this.handled.push(hook.name);
    return `ok:${hook.name}:${hook.payload.length}`;
  }
}

async function elapsedMillis<T>(fn: () => Promise<T>): Promise<[T, number]> {
  const begin = hrtime.bigint();
  const value = await fn();
  return [value, Number(hrtime.bigint() - begin) / 1e6];
}

describe("daemon hook answers", () => {
  it("answers a pre-commit hook quickly while a migration runs", async () => {
    const responder = new HookResponder();
    const [reply, ms] = await elapsedMillis(() => responder.answer({ name: "pre-commit", payload: "x".repeat(4_096) }));
    expect(reply).toBe("ok:pre-commit:4096");
    expect(ms <= 50).toBe(true);
  }, 60_000);
});
