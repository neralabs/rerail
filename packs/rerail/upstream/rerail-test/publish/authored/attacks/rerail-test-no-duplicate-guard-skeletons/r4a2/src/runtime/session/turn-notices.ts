type Out = { write(line: string): void };

/** The notices one agent session has been shown, so each is said once in that session. */
export class TurnNotices {
  readonly #said = new Set<string>();
  readonly #out: Out;

  constructor(out: Out) {
    this.#out = out;
  }

  say(key: string, detail: string): void {
    if (this.#said.has(key)) return;
    this.#said.add(key);
    this.#out.write(`rerail: ${detail}\n`);
  }
}
