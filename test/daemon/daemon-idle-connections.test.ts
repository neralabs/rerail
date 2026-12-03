import { mkdtemp } from "node:fs/promises";
import { Agent, request, type IncomingHttpHeaders } from "node:http";
import { Socket } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { RerailDaemon } from "../../src/daemon/index.js";
import { removeFolder } from "../support/platform/remove-folder.js";

const ACCESS = "test-access-capability";
const originalRerailHome = process.env.RERAIL_HOME;

/** One GET on `agent`'s connection: the answer's status and headers, and whether it went on a connection used before. */
function get(agent: Agent, url: URL): Promise<{ status: number; headers: IncomingHttpHeaders; reused: boolean }> {
  const answered = Promise.withResolvers<{ status: number; headers: IncomingHttpHeaders; reused: boolean }>();
  const outgoing = request(url, { agent, headers: { "x-rerail-access": ACCESS } }, (incoming) => {
    incoming.resume();
    incoming.on("end", () => answered.resolve({ status: incoming.statusCode!, headers: incoming.headers, reused: outgoing.reusedSocket }));
    incoming.on("error", answered.reject);
  });
  outgoing.on("error", answered.reject);
  outgoing.end();
  return answered.promise;
}

describe("the daemon's kept-alive connections", () => {
  let root: string | undefined;
  let daemon: RerailDaemon | undefined;

  afterEach(async () => {
    await daemon?.close();
    daemon = undefined;
    if (originalRerailHome === undefined) delete process.env.RERAIL_HOME;
    else process.env.RERAIL_HOME = originalRerailHome;
    if (root !== undefined) await removeFolder(root);
    root = undefined;
  });

  // A daemon that closes a connection its client left idle races that client's next request: a client whose event
  // loop is held when the close comes (an MCP SDK client compiling its tools' output checks inside listTools())
  // sends the request before it reads the close, and the request fails unread ("fetch failed: other side closed").
  // Only the client knows whether a next request comes, so the daemon arms no idle limit and promises none.
  it("arms no idle limit on a kept-alive connection and names none to its client, which closes the connection itself", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-idle-"));
    process.env.RERAIL_HOME = join(root, "home");
    daemon = await RerailDaemon.start({
      version: "0.0.0-test",
      databasePath: join(root, "rerail.sqlite"),
      workspaceRoot: root,
      port: 0,
      nativeHealth: () => ({ ok: true, kernelVersion: "1" }),
      accessToken: ACCESS,
    });
    const url = new URL("/healthz", daemon.url);
    // Each idle limit set on the daemon's own end of a connection; the client's ends have ports of their own.
    const idleLimits: number[] = [];
    const armIdleLimit = Socket.prototype.setTimeout;
    const spy = vi.spyOn(Socket.prototype, "setTimeout").mockImplementation(function (this: Socket, ...args: Parameters<Socket["setTimeout"]>) {
      if (String(this.localPort) === url.port && args[0] > 0) idleLimits.push(args[0]);
      return armIdleLimit.apply(this, args);
    });
    const agent = new Agent({ keepAlive: true, maxSockets: 1 });
    try {
      const first = await get(agent, url);
      const second = await get(agent, url);

      expect([first.status, second.status]).toEqual([200, 200]);
      expect(first.headers.connection).toBe("keep-alive");
      expect(first.headers["keep-alive"]).toBeUndefined();
      expect(second.reused).toBe(true);
      expect(idleLimits).toEqual([]);
    } finally {
      agent.destroy();
      spy.mockRestore();
    }
  });
});
