import { randomUUID } from "node:crypto";
import { createServer, type Server } from "node:http";
import type { AddressInfo } from "node:net";
import { mkdir, mkdtemp, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { AdapterDelivery } from "../../src/engine/index.js";
import {
  hookSessionStartNote,
  linkHookDeliveries,
  readHookRepositoryState,
} from "../../src/presentation/hook-presentation.js";
import { DAEMON_ACCESS_HEADER, DAEMON_STATE_FILE, type DaemonState } from "../../src/runtime/index.js";
import { removeFolder } from "../support/platform/remove-folder.js";

const dirs: string[] = [];
const servers: Server[] = [];

afterEach(async () => {
  vi.restoreAllMocks();
  vi.unstubAllEnvs();
  await Promise.all(servers.splice(0).map(s => new Promise<void>(resolve => s.close(() => resolve()))));
  while (dirs.length > 0) await removeFolder(dirs.pop()!);
});

async function startPresentationServer(
  respond: (url: string, access: string | undefined) => { status: number; body: string },
): Promise<{ home: string; workspace: string; token: string }> {
  const root = await mkdtemp(join(tmpdir(), "rerail-hook-pres-"));
  dirs.push(root);
  const home = join(root, "home");
  const workspace = join(root, "repo");
  await mkdir(home, { recursive: true });
  await mkdir(workspace, { recursive: true });
  const token = randomUUID();

  const server = createServer((req, res) => {
    const out = respond(req.url ?? "/", req.headers[DAEMON_ACCESS_HEADER] as string | undefined);
    res.writeHead(out.status, { "content-type": "application/json" }).end(out.body);
  });
  await new Promise<void>(resolve => server.listen(0, "127.0.0.1", resolve));
  servers.push(server);
  const { port } = server.address() as AddressInfo;

  const state: DaemonState = {
    pid: process.pid,
    host: "127.0.0.1",
    port,
    url: `http://127.0.0.1:${port}/`,
    version: "0.2.7",
    databasePath: join(home, "rerail.sqlite"),
    kernelSocketPath: process.platform === "win32" ? `\\\\.\\pipe\\rerail-test-${randomUUID()}` : join(home, "engine.sock"),
    ui: "dev",
    startedAt: Date.now() - 1_000,
    packageRoot: root,
    accessToken: token,
  };
  await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify(state));
  vi.stubEnv("RERAIL_HOME", home);
  return { home, workspace, token };
}

describe("hook presentation fast paths", () => {
  it("reads repository start state over node:http without calling globalThis.fetch", async () => {
    const seen: Array<{ url: string; access: string | undefined }> = [];
    const { workspace, token } = await startPresentationServer((url, access) => {
      seen.push({ url, access });
      return {
        status: 200,
        body: JSON.stringify({ presence: "compact", repositoryState: "started", scope: null }),
      };
    });
    const fetchSpy = vi.spyOn(globalThis, "fetch").mockRejectedValue(new Error("fetch must not be used on loopback HTTP"));

    const result = await readHookRepositoryState(workspace, "claude-code");
    expect(result).toBe("started");
    expect(fetchSpy).not.toHaveBeenCalled();
    expect(seen).toHaveLength(1);
    expect(seen[0]!.access).toBe(token);
    expect(seen[0]!.url).toContain("/api/presentation?");
    expect(seen[0]!.url).toContain("host=claude-code");
  });

  it.each([
    { label: "non-200 status", status: 500, body: "{}" },
    { label: "malformed JSON", status: 200, body: "not-json" },
    { label: "invalid repositoryState", status: 200, body: JSON.stringify({ presence: "compact", repositoryState: "bogus" }) },
    { label: "invalid presence", status: 200, body: JSON.stringify({ presence: "bogus", repositoryState: "started" }) },
  ])("returns null on $label", async ({ status, body }) => {
    const { workspace } = await startPresentationServer(() => ({ status, body }));
    expect(await readHookRepositoryState(workspace, "codex")).toBeNull();
  });

  it("links deliveries and builds session start note from answered facts without HTTP", async () => {
    const fetchSpy = vi.spyOn(globalThis, "fetch").mockRejectedValue(new Error("unexpected fetch"));
    const sampleDelivery: AdapterDelivery = {
      sessionId: "s1",
      requested: "steer",
      mechanism: "additional-context",
      content: "Fix it.",
      ruleIds: ["r1"],
      rules: [{ id: "r1", state: "steered" }],
    };
    const linked = await linkHookDeliveries(
      [sampleDelivery],
      "/tmp/repo",
      { dashboard: "http://127.0.0.1:4242/?repository=k" },
    );
    expect(linked[0]!.rules[0]!.url).toContain("http://127.0.0.1:4242/");

    const note = await hookSessionStartNote(
      { host: "claude-code", sessionId: "s1", cwd: "/tmp/repo" },
      { dashboard: "http://127.0.0.1:4242/?repository=k", sessionNote: { setUp: true, ruleCount: 3 } },
    );
    expect(note).toContain("3");
    expect(fetchSpy).not.toHaveBeenCalled();
  });
});
