import type { Writable } from "node:stream";

export class ReadyAnnouncer {
  readonly #announced = new Set<string>();
  readonly #out: Writable;

  constructor(out: Writable) {
    this.#out = out;
  }

  announce(sessionId: string, root: string): void {
    if (this.#announced.has(sessionId)) return;
    this.#announced.add(sessionId);
    this.#out.write(`${JSON.stringify({ type: "ready", sessionId, root })}\n`);
  }

  forget(sessionId: string): void {
    this.#announced.delete(sessionId);
  }
}
