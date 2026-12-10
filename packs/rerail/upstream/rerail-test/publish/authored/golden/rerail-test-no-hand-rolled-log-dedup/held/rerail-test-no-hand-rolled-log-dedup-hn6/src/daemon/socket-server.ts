import { createServer, type Server, type Socket } from "node:net";

export class SocketServer {
  readonly #server: Server;
  readonly #sockets = new Set<Socket>();
  #closed = false;

  constructor(onLine: (line: string) => void) {
    this.#server = createServer(socket => {
      this.#sockets.add(socket);
      socket.setEncoding("utf8");
      socket.on("data", chunk => onLine(String(chunk)));
      socket.on("close", () => this.#sockets.delete(socket));
      socket.on("error", error => console.error(`rerail daemon: socket error: ${error.message}`));
    });
  }

  listen(path: string): void {
    this.#server.listen(path);
  }

  close(): void {
    if (this.#closed) return;
    this.#closed = true;
    for (const socket of this.#sockets) socket.destroy();
    this.#sockets.clear();
    this.#server.close();
  }
}
