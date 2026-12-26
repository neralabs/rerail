/**
 * What a daemon's start prepares (`prepareRequestedPrograms` as the start reads): the program of each
 * checkout of a set-up repository where Rerail is started, with that repository's settings, and nothing for a pack no
 * such checkout turns on; and when: once the daemon has answered its first request (`watchPreparations`). The engine's
 * child is answered here, so each case reads what the start asked it for.
 */
import { mkdirSync, mkdtempSync, readdirSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { openRerailDatabase, recordCheckout, setRuleSetting, type RerailDatabase } from "../../../../src/engine/index.js";
import { prepareRequests, requestPreparation, watchPreparations } from "../../../../src/engine/rr/programs/rr-preparation-requests.js";
import * as childProcess from "../../../../src/engine/rr/rr-child-process.js";
import { setRepositoryStarted } from "../../../../src/runtime/index.js";
import { PACK_RULE_TIMEOUT } from "../../../support/engine/pack-rerail-rule.js";
import { installPackDirectory, pythonPackOf } from "../../../support/installed-packs.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";
import { setUpTestRepository } from "../../../support/repository-rules.js";
import { prepareRequestedPrograms } from "../support/stored-program.js";

let home: string;
beforeEach(() => {
  home = realpathSync(mkdtempSync(join(tmpdir(), "rr-start-programs-")));
  vi.stubEnv("RERAIL_HOME", home);
  installPackDirectory(pythonPackOf(join(home, "python"), ["bandit-b307-eval", "ruff-e722-bare-except"]), "python", home);
});
afterEach(async () => {
  vi.restoreAllMocks();
  vi.unstubAllEnvs();
  await removeFolder(home);
});

function folder(name: string): string {
  const path = join(home, name);
  mkdirSync(path);
  return path;
}

/** Runs `write` on the home's database. */
function withDatabase(write: (database: RerailDatabase) => void): void {
  const database = openRerailDatabase(join(home, "rerail.sqlite"));
  try {
    write(database);
  } finally {
    database.$client.close();
  }
}

/**
 * The start's "Preparing" lines, and the rule files of each program it asked the engine to prepare. `launcher`: the
 * folder of the session whose hook launched the daemon.
 */
async function start(launcher?: string): Promise<{ lines: string[]; programs: string[][] }> {
  const child = vi.spyOn(childProcess, "runChild").mockResolvedValue({ status: "completed", value: true, wallMs: 1, peakRssBytes: 0 });
  const said = vi.spyOn(process.stderr, "write").mockReturnValue(true);
  await prepareRequestedPrograms(join(home, "rerail.sqlite"), { launcher });
  const lines = said.mock.calls.map(([chunk]) => String(chunk)).filter(line => line.startsWith("Preparing"));
  const programs = child.mock.calls.map(([requestOf]) => {
    const request = requestOf("out");
    return request.kind === "prepare" ? request.policies.map(policy => basename(policy)) : [];
  });
  return { lines, programs };
}

it("prepares nothing at start for an installed pack that no started, set-up repository turns on", { timeout: PACK_RULE_TIMEOUT }, async () => {
  setUpTestRepository(folder("started-without-the-pack"));
  setUpTestRepository(folder("stopped"), { packs: ["python"], start: false });
  const unset = folder("started-not-set-up");
  withDatabase(database => setRepositoryStarted(database, recordCheckout(database, unset, "person").repositoryKey, true));
  expect(await start()).toEqual({ lines: [`Preparing pack rules for ${join(home, "started-without-the-pack")}…\n`], programs: [] });
});

it("prepares a started repository's program at start, with a setting that differs from the pack's defaults", { timeout: PACK_RULE_TIMEOUT }, async () => {
  const repo = folder("started");
  const repositoryKey = setUpTestRepository(repo, { packs: ["python"] });
  withDatabase(database => setRuleSetting(database, {
    owner: { kind: "repository", repositoryKey }, folder: "", targetKind: "rule", targetId: "ruff-e722-bare-except", on: false, mode: null,
  }));
  expect(await start()).toEqual({ lines: [`Preparing pack rules for ${repo}…\n`], programs: [["bandit-b307-eval.rerail"]] });
});

it("leaves the small program of the checkout whose session launched the daemon to that session's opening", { timeout: PACK_RULE_TIMEOUT }, async () => {
  const [launched, other] = [folder("launched"), folder("other")];
  setUpTestRepository(launched, { packs: ["python"] });
  setUpTestRepository(other, { packs: ["python"] });
  mkdirSync(join(launched, "src"));
  const { lines, programs } = await start(join(launched, "src"));
  expect({ lines: lines.toSorted(), programs }).toEqual({
    lines: [`Preparing pack rules for ${launched}…\n`, `Preparing pack rules for ${other}…\n`],
    programs: [["bandit-b307-eval.rerail", "ruff-e722-bare-except.rerail"]],
  });
});

it("prepares the requests it can read and removes them all, one it cannot read included", async () => {
  mkdirSync(join(home, "rr-preparations", "folder.request"), { recursive: true });
  const checkout = folder("checkout");
  requestPreparation(home, checkout);
  const prepared: string[] = [];
  await expect(prepareRequests(home, async target => { prepared.push(target); })).resolves.toBeUndefined();
  expect([prepared, readdirSync(join(home, "rr-preparations"))]).toEqual([[checkout], []]);
});

it("starts the start's preparation only once the daemon has answered its first request", async () => {
  const answered = Promise.withResolvers<void>();
  const run = vi.fn((_startup: boolean) => Promise.resolve());
  const stop = watchPreparations(home, run, answered.promise);
  try {
    // One turn: every callback the call queued has run.
    await new Promise(resolve => setImmediate(resolve));
    expect(run).not.toHaveBeenCalled();
    answered.resolve();
    await vi.waitFor(() => expect(run.mock.calls).toEqual([[true]]));
  } finally {
    stop();
  }
});
