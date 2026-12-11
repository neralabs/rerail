import { subscribe, unsubscribe } from "node:diagnostics_channel";
import { once } from "node:events";
import { connect, Socket } from "node:net";
import { onTestFinished } from "vitest";

/** The server's side of the next connection the engine takes in. */
function nextServerSocket(): Promise<Socket> {
  const taken = Promise.withResolvers<Socket>();
  const take = (message: unknown): void => {
    const socket: unknown = typeof message === "object" && message !== null ? Reflect.get(message, "socket") : undefined;
    if (!(socket instanceof Socket)) return;
    unsubscribe("net.server.socket", take);
    taken.resolve(socket);
  };
  subscribe("net.server.socket", take);
  onTestFinished(() => {
    unsubscribe("net.server.socket", take);
  });
  return taken.promise;
}

/**
 * Sends the turn's end of Claude Code session `sessionId` in `root` as a hook does, with `headers`, on a connection the
 * test closes as the hook gives up: `giveUp` resolves once the engine's side of it has closed.
 */
export async function stopHook(socketPath: string, sessionId: string, root: string, headers = ""): Promise<{ giveUp: () => Promise<void> }> {
  const accepted = nextServerSocket();
  const client = connect(socketPath);
  client.on("error", () => undefined);
  onTestFinished(() => {
    client.destroy();
  });
  await once(client, "connect");
  const body = JSON.stringify({ event: { kind: "turn-end", eventId: "stop", sessionId, session: { host: "claude-code", sessionId, cwd: root }, text: "" } });
  client.write(`POST /events HTTP/1.1\r\nHost: localhost\r\nconnection: close\r\n${headers}content-type: application/json\r\ncontent-length: ${Buffer.byteLength(body)}\r\n\r\n${body}`);
  const server = await accepted;
  const closed = once(server, "close");
  return {
    giveUp: async () => {
      client.destroy();
      await closed;
    },
  };
}
