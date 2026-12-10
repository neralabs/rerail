import type { Socket } from "node:net";

/** One client connection to the daemon; it warns that client once if it speaks an older protocol. */
export class ClientConnection {
  #warnedVersions = new Set<number>();
  readonly #socket: Socket;

  constructor(socket: Socket) {
    this.#socket = socket;
  }

  /** Warns this client, once per protocol version it sends, that the version is deprecated. */
  noteOldProtocol(version: number): void {
    if (this.#warnedVersions.has(version)) return;
    this.#warnedVersions.add(version);
    console.warn(`rerail: client ${this.#socket.remoteAddress ?? "local"} uses protocol ${version}, which a later daemon drops`);
  }
}
