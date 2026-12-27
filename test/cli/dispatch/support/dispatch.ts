/**
 * What the command dispatch's test files (test/cli/dispatch/*.test.ts) share: a Rerail home, a Git checkout, a folder
 * outside Git and a checkout with a remote, made for the calling file and removed after it; `rerail` run from the source
 * with that home; the usage `rerail help` prints; and the check of a refusal.
 */
import { spawnSync, type SpawnSyncReturns } from "node:child_process";
import { mkdtempSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, beforeAll, expect } from "vitest";
import { PACKAGE_ROOT } from "../../../../src/engine/index.js";
import { withExperiments } from "../../../support/environment/experiments.js";
import { removeFolderSync } from "../../../support/platform/remove-folder.js";

/** What a dispatch test file's cases use. */
export interface Dispatch {
  /** A Git checkout with no remote. */
  readonly checkout: string;
  /** A folder outside every Git checkout. */
  readonly folder: string;
  /** A Git checkout whose remote names its repository. */
  readonly named: string;
  /** `rerail <args>` from the source, with `input` on its standard input. */
  readonly rerail: (args: readonly string[], input?: string) => SpawnSyncReturns<string>;
  /** Expects `rerail <args>` refused with `message` and nothing else, or with the whole usage after it. */
  readonly refuses: (args: readonly string[], message: string, withUsage: boolean) => void;
  /** What `rerail help` printed, once the file's set-up ran. */
  readonly usage: () => string;
}

/** Sets up the calling file's folders and `rerail`, with the remote sink and event stream on: call it once, in its describe. */
export function useDispatch(): Dispatch {
  withExperiments("REMOTE_SINK", "EVENT_STREAM");
  const home = mkdtempSync(join(tmpdir(), "rerail-dispatch-"));
  // `scan` asks for a Git checkout before it reads its other options, so its cases bring their own: these tests must
  // not depend on the package being run from a checkout.
  const checkout = realpathSync(mkdtempSync(join(tmpdir(), "rerail-dispatch-checkout-")));
  const folder = realpathSync(mkdtempSync(join(tmpdir(), "rerail-dispatch-folder-")));
  // A checkout with a Git remote, which names its repository for `remote exclude` and `include`.
  const named = realpathSync(mkdtempSync(join(tmpdir(), "rerail-dispatch-named-")));
  let usage: string;

  const rerail = (args: readonly string[], input = ""): SpawnSyncReturns<string> =>
    spawnSync(process.execPath, ["--import", "tsx", join(PACKAGE_ROOT, "src/cli/cli.ts"), "--rerail-managed-child", ...args], {
      cwd: PACKAGE_ROOT,
      encoding: "utf8",
      input,
      env: { ...process.env, RERAIL_HOME: home, HOME: home, RERAIL_AUTOSTART: "0" },
    });

  beforeAll(() => {
    expect(spawnSync("git", ["init", "--quiet", checkout]).status).toBe(0);
    expect(spawnSync("git", ["init", "--quiet", named]).status).toBe(0);
    expect(spawnSync("git", ["-C", named, "remote", "add", "origin", "https://github.com/acme/app.git"]).status).toBe(0);
    const help = rerail(["help"]);
    expect(help.status).toBe(0);
    usage = help.stdout;
    expect(usage).toMatch(/^Usage:\n {2}rerail setup /u);
  }, 60_000);

  afterAll(() => {
    for (const directory of [home, checkout, folder, named]) removeFolderSync(directory);
  });

  /** Refused with `message` and nothing else, or with the whole usage after it. */
  const refuses = (args: readonly string[], message: string, withUsage: boolean): void => {
    const run = rerail(args);
    expect(run.stderr).toBe(withUsage ? `rerail: ${message}\n\n${usage}` : `rerail: ${message}\n`);
    expect(run.stdout).toBe("");
    expect(run.status).toBe(1);
  };

  return { checkout, folder, named, rerail, refuses, usage: () => usage };
}
