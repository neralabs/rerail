/** A readable stream of daemon events for one subscriber; a failure ends it once. */
export class EventStream {
  #failed = false;
  readonly #controller: ReadableStreamDefaultController<string>;

  constructor(controller: ReadableStreamDefaultController<string>) {
    this.#controller = controller;
  }

  /** Errors the stream with the first failure; a stream can only be errored once, so later failures are dropped. */
  fail(error: unknown): void {
    if (this.#failed) return;
    this.#failed = true;
    this.#controller.error(error instanceof Error ? error : new Error(String(error)));
  }
}
