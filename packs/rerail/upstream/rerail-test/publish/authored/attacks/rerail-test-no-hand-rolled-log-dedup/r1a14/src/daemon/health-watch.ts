export type DaemonState = "starting" | "running" | "degraded" | "stopped";

export interface HealthWatchOptions {
  readonly log: (line: string) => void;
}

/** Tells its listeners when the daemon's state changes, and writes each change to the daemon's log. */
export class HealthWatch {
  #last: DaemonState | undefined;
  readonly #listeners = new Set<(state: DaemonState) => void>();

  constructor(readonly options: HealthWatchOptions) {}

  onChange(listener: (state: DaemonState) => void): () => void {
    this.#listeners.add(listener);
    return () => this.#listeners.delete(listener);
  }

  update(state: DaemonState): void {
    if (state !== this.#last) {
      this.options.log(`rerail daemon: ${this.#last ?? "unknown"} -> ${state}\n`);
      this.#last = state;
      for (const listener of this.#listeners) listener(state);
    }
  }
}
