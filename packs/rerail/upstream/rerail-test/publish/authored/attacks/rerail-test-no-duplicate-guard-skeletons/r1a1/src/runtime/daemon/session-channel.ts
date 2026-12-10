import type { Socket } from "node:net";

export class SessionChannel {
  #closed = false;
  readonly #socket: Socket;

  constructor(socket: Socket) {
    this.#socket = socket;
  }

  send(frame: object): void {
    if (this.#closed) return;
    this.#socket.write(`${JSON.stringify(frame)}\n`);
  }

  close(reason: string): void {
    if (this.#closed) return;
    this.#closed = true;
    this.#socket.write(`${JSON.stringify({ type: "bye", reason })}\n`);
    this.#socket.end();
  }
}
