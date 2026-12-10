import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import Database from "better-sqlite3";
import { afterEach, describe, expect, it, vi } from "vitest";
import { NativeSessionServer } from "../../src/daemon/native-session-server.js";
import { removeFolder, startTestRepository } from "../helpers/repository.js";

describe("native session server database refusal", () => {
  let root: string | undefined;
  let server: NativeSessionServer | undefined;

  afterEach(async () => {
    await server?.close();
    vi.unstubAllEnvs();
    if (root) await removeFolder(root);
  });

  it("calls onDatabaseRefused when a newer Rerail raises the daemon's own database floor", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-native-refused-"));
    vi.stubEnv("RERAIL_HOME", join(root, "home"));
    const databasePath = join(root, "rerail.sqlite");
    startTestRepository(root, databasePath);
    const refused = vi.fn<(refusal: string) => void>();
    server = new NativeSessionServer({ workspaceRoot: root, modelPath: resolve("model"), databasePath, onDatabaseRefused: refused });
    const later = new Database(databasePath);
    try {
      later.exec("PRAGMA user_version = 1000;");
      await vi.waitFor(() => expect(refused).toHaveBeenCalledWith(expect.stringContaining("schema v1000")), { timeout: 15_000 });
    } finally {
      later.close();
    }
  }, 30_000);
});
