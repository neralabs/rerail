/**
 * Notices a session's agent sees about its own checkout. Each session says each notice once: a new session that
 * attaches to the same daemon must hear it again, so the state belongs to the session, not to the process.
 */
export class SessionNotices {
  #staleConfigSaid = false;
  readonly #out: NodeJS.WritableStream;
  readonly #root: string;

  constructor(out: NodeJS.WritableStream, root: string) {
    this.#out = out;
    this.#root = root;
  }

  /** Tells this session once that its checkout's configuration changed after the daemon read it. */
  staleConfig(path: string): void {
    if (this.#staleConfigSaid) return;
    this.#staleConfigSaid = true;
    console.warn(`rerail: ${path} in ${this.#root} changed after this session started; restart the session to read it`);
  }
}
