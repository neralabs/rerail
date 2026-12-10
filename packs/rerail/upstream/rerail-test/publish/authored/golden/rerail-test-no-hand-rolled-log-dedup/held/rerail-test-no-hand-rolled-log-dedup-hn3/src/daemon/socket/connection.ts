import type { Socket } from "node:net";

export class DaemonConnection {
  private closed = false;

  constructor(private readonly socket: Socket) {
    socket.on("error", (error) => {
      process.stderr.write(`rerail: daemon socket error: ${error.message}\n`);
      this.close();
    });
  }

  send(line: string): void {
    if (this.closed) throw new Error("the daemon connection is closed");
    this.socket.write(`${line}\n`);
  }

  close(): void {
    if (this.closed) return;
    this.closed = true;
    this.socket.end();
    this.socket.destroy();
  }
}
