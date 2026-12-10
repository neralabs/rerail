import type { Socket } from "node:net";

export class SocketWatch {
  #stalled = false;

  constructor(readonly socket: Socket, readonly name: string) {
    socket.on("drain", () => this.#resumed());
  }

  /** The socket's buffer filled: said once until it drains, then said again on the next stall. */
  stalled(): void {
    if (this.#stalled) return;
    this.#stalled = true;
    process.stderr.write(`rerail: ${this.name} is not reading its pipe\n`);
  }

  #resumed(): void {
    this.#stalled = false;
  }
}
