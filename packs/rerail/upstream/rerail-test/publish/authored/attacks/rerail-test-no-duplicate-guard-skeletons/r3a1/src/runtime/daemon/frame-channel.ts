import type { Socket } from "node:net";

export class FrameChannel {
  #closed = false;
  readonly #socket: Socket;

  constructor(socket: Socket) {
    this.#socket = socket;
    socket.on("data", chunk => this.#receive(chunk));
  }

  #receive(chunk: Buffer): void {
    try {
      const frame = JSON.parse(chunk.toString("utf8")) as { type: string };
      this.#socket.write(`${JSON.stringify({ type: "ack", of: frame.type })}\n`);
    } catch (error) {
      this.close(error instanceof Error ? error.message : String(error));
    }
  }

  close(reason: string): void {
    if (this.#closed) return;
    this.#closed = true;
    this.#socket.write(`${JSON.stringify({ type: "bye", reason })}\n`);
    this.#socket.end();
  }
}
