/**
 * Notices one agent session has already been told. Each session hears a notice once; a new session hears it again,
 * so the set lives on the session, not in the process.
 */
export class SessionNotices {
  readonly #told = new Set<string>();
  readonly #out: { write(line: string): void };

  constructor(out: { write(line: string): void }) {
    this.#out = out;
  }

  #tell(key: string, line: string): void {
    if (this.#told.has(key)) return;
    this.#told.add(key);
    this.#out.write(`${line}\n`);
  }

  staleRules(count: number): void {
    this.#tell("stale-rules", `rerail: ${count} rules changed since this session started`);
  }

  offline(): void {
    this.#tell("offline", "rerail: the daemon is not running; edits are not checked");
  }
}
