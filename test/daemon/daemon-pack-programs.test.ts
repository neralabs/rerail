/**
 * A daemon started ahead of any session prepares the program of each installed pack, as installation does, so the
 * first session's first edit finds it stored rather than preparing it on that edit's deadline.
 */
import { mkdtempSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, it, vi } from "vitest";
import { serveRerailDaemon } from "../../src/daemon/daemon.js";
import type { TrayDaemon } from "../../src/daemon/tray.js";
import type { RuleCatalog } from "../../src/engine/index.js";
import { DAEMON_STATE_FILE } from "../../src/runtime/index.js";
import { installPackDirectory, pythonPackOf } from "../support/installed-packs.js";
import { removeFolder } from "../support/platform/remove-folder.js";
import { until } from "../support/processes/daemon-home.js";

// The daemon's preparation of its installed packs, passed through and watched: the home, the packs its catalog holds,
// and the packs it prepares.
const prepares = vi.hoisted(() => vi.fn<(home: string, packs: string[], installed: string[]) => void>());
type Prepare = (home: string, catalog: RuleCatalog, installed: readonly { id: string }[]) => Promise<void>;
vi.mock("../../src/engine/rr/programs/rr-pack-program.js", async importOriginal => {
  const actual = await importOriginal<{ prepareInstalledPacks: Prepare }>();
  return { ...actual, prepareInstalledPacks: async (...[home, catalog, installed]: Parameters<Prepare>) => {
    prepares(home, [...catalog.packs.keys()], installed.map(pack => pack.id));
    await actual.prepareInstalledPacks(home, catalog, installed);
  } };
});

it("prepares each installed pack's program at its start, once it has said which packs it runs", { timeout: 60_000 }, async () => {
  const home = realpathSync(mkdtempSync(join(tmpdir(), "dp-")));
  vi.stubEnv("RERAIL_HOME", home);
  // Linked as `rerail packs add <folder>` leaves it, with nothing prepared.
  installPackDirectory(pythonPackOf(join(home, "python"), ["bandit-b307-eval"]), "python", home);
  // The daemon's way out ends the process; here it only says it would.
  const exit = vi.spyOn(process, "exit").mockImplementation((() => undefined) as never);
  const said = vi.spyOn(process.stdout, "write");
  const tray: { daemon?: TrayDaemon } = {};
  try {
    // `--dev` serves the committed page: a checkout's tests have no built one. The tray is how a test stops it.
    await serveRerailDaemon(["--port", "0", "--dev", "--workspace-root", home, "--state-file", join(home, DAEMON_STATE_FILE)], {
      tray: given => {
        tray.daemon = given;
        return { close: () => undefined };
      },
    });
    await until(() => said.mock.calls.some(([chunk]) => String(chunk).startsWith("rule packs: ")), 30_000, "the daemon's line of its packs");
    expect(prepares.mock.calls).toEqual([[home, ["python"], ["python"]]]);
  } finally {
    const { daemon } = tray;
    if (daemon !== undefined) {
      daemon.stop();
      await until(() => exit.mock.calls.length > 0, 30_000, "the daemon's close");
      process.removeListener("SIGTERM", daemon.stop);
      process.removeListener("SIGINT", daemon.stop);
    }
    vi.restoreAllMocks();
    vi.unstubAllEnvs();
    await removeFolder(home);
  }
});
