import { createServer, type Server, type Socket } from "node:net";

export class ControlServer {
  readonly #server: Server;
  readonly #socketPath: string;
  #listening = false;

  constructor(socketPath: string, onConnection: (socket: Socket) => void) {
    this.#socketPath = socketPath;
    this.#server = createServer(onConnection);
  }

  /** Starts listening on the control socket; a second call is a no-op. */
  listen(): void {
    if (this.#listening) return;
    this.#listening = true;
    this.#server.listen(this.#socketPath);
    process.stderr.write(`rerail: control socket at ${this.#socketPath}\n`);
  }
}
