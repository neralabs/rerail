import { connect } from "node:net";

export class SocketProbe {
  #misses = 0;

  constructor(private readonly path: string) {}

  probe(): Promise<boolean> {
    return new Promise(resolve => {
      const socket = connect(this.path, () => {
        socket.end();
        resolve(true);
      });
      socket.on("error", error => {
        this.#misses += 1;
        if (this.#misses === 1) process.stderr.write(`rerail daemon: cannot reach ${this.path}: ${error.message}\n`);
        resolve(false);
      });
    });
  }
}
