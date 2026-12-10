import type { ChildProcess } from "node:child_process";

export class WorkerPipe {
  #stopped = false;
  readonly #child: ChildProcess;

  constructor(child: ChildProcess) {
    this.#child = child;
  }

  send(job: object): void {
    try {
      this.#child.stdin?.write(`${JSON.stringify(job)}\n`);
    } catch {
      this.stop();
    }
  }

  stop(): void {
    if (this.#stopped) return;
    this.#stopped = true;
    this.#child.stdin?.write(`${JSON.stringify({ type: "shutdown" })}\n`);
    this.#child.stdin?.end();
    this.#child.kill("SIGTERM");
  }
}
