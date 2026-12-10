export interface AuditStep {
  run(signal: AbortSignal): Promise<void>;
}

/** One audit of a checkout; it can be cancelled from the tray or by a newer edit, and either may ask more than once. */
export class AuditRun {
  readonly #controller = new AbortController();
  #cancelled = false;

  constructor(readonly checkout: string, readonly steps: readonly AuditStep[]) {}

  async start(): Promise<void> {
    for (const step of this.steps) {
      if (this.#cancelled) return;
      await step.run(this.#controller.signal);
    }
  }

  cancel(reason: string): void {
    if (this.#cancelled) return;
    this.#cancelled = true;
    this.#controller.abort();
    console.warn(`rerail: the audit of ${this.checkout} was cancelled: ${reason}`);
  }
}
