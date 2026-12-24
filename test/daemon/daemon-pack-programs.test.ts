/**
 * The daemon prepares the programs of repositories started before it starts, and a pack installed while it serves,
 * without waiting for a session.
 */
import { mkdtempSync, readFileSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, it, vi } from "vitest";
import { serveRerailDaemon } from "../../src/daemon/daemon.js";
import type { TrayDaemon } from "../../src/daemon/tray.js";
import { expectStoredProgram, requestPreparation } from "../engine/rr/support/stored-program.js";
import { setUpTestRepository } from "../support/repository-rules.js";
import { DAEMON_STATE_FILE } from "../../src/runtime/index.js";
import { installPackDirectory, pythonPackOf } from "../support/installed-packs.js";
import { removeFolder } from "../support/platform/remove-folder.js";
import { until } from "../support/processes/daemon-home.js";

const prepared = vi.hoisted(() => vi.fn<() => void>());
vi.mock("../../src/engine/rr/programs/rr-pack-program.js", async () => {
  const actual = await vi.importActual<typeof import("../../src/engine/rr/programs/rr-pack-program.js")>("../../src/engine/rr/programs/rr-pack-program.js");
  return { ...actual, prepareInstalledPacks: async (...args: Parameters<typeof actual.prepareInstalledPacks>) => {
    await actual.prepareInstalledPacks(...args);
    prepared();
  } };
});

it("prepares a started repository's program at startup and the installed pack's replacement while serving", { timeout: 60_000 }, async () => {
  const home = realpathSync(mkdtempSync(join(tmpdir(), "dp-")));
  vi.stubEnv("RERAIL_HOME", home);
  // Linked as `rerail packs add <folder>` leaves it, with nothing prepared.
  installPackDirectory(pythonPackOf(join(home, "python"), ["bandit-b307-eval"]), "python", home);
  const checkout = realpathSync(mkdtempSync(join(home, "checkout-")));
  setUpTestRepository(checkout, { packs: ["python"] });
  // The daemon's way out ends the process; here it only says it would.
  const exit = vi.spyOn(process, "exit").mockImplementation((() => undefined) as never);
  const said = vi.spyOn(process.stdout, "write");
  const logged = vi.spyOn(process.stderr, "write");
  const tray: { daemon?: TrayDaemon } = {};
  try {
    // `--dev` serves the committed page: a checkout's tests have no built one. The tray is how a test stops it.
    const stateFile = join(home, DAEMON_STATE_FILE);
    await serveRerailDaemon(["--port", "0", "--dev", "--workspace-root", home, "--state-file", stateFile], {
      tray: given => {
        tray.daemon = given;
        return { close: () => undefined };
      },
    });
    // The start's preparation waits for the daemon's first answer; until then a command's request is prepared alone.
    const lines = (stream: typeof said, head: string) => stream.mock.calls.map(([chunk]) => String(chunk)).filter(line => line.startsWith(head));
    const other = realpathSync(mkdtempSync(join(home, "other-")));
    setUpTestRepository(other, { start: false });
    requestPreparation(home, other);
    await until(() => lines(logged, "Pack rule preparation took").length > 0, 30_000, "the command's preparation");
    // The line of its packs comes as the daemon starts, beside its first answer and the session that opens then.
    await until(() => lines(said, "rule packs: ").length > 0, 30_000, "the daemon's line of its packs");
    expect(lines(logged, "Preparing")).toEqual([`Preparing pack rules for ${other}…\n`]);
    // What starts a daemon asks it first whether it is up.
    const { url, accessToken } = JSON.parse(readFileSync(stateFile, "utf8")) as { url: string; accessToken: string };
    expect((await fetch(new URL("/healthz", url), { headers: { "x-rerail-access": accessToken } })).ok).toBe(true);
    await until(() => lines(logged, "Pack rule preparation took").length > 1, 30_000, "the daemon's preparation");
    await expectStoredProgram(checkout);
    const updated = pythonPackOf(join(home, "updated"), ["bandit-b307-eval", "ruff-e722-bare-except"]);
    // A command runs in a different process, without the daemon's background rule reader.
    installPackDirectory(updated, "python", home);
    requestPreparation(home);
    await vi.waitFor(() => expect(prepared).toHaveBeenCalledTimes(1), { timeout: 30_000 });
    await expectStoredProgram(checkout);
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
