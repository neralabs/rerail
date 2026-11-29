/** What `rerail status` says of the folder it runs in. */
import { spawnSync } from "node:child_process";
import { chmodSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { pathToFileURL } from "node:url";
import { afterAll, describe, expect, it, type TestContext } from "vitest";
import { PACKAGE_ROOT, RERAIL_DATABASE_FILE, repositoryIdentityLocation } from "../../../src/engine/index.js";
import { symlinkOrSkip } from "../../support/platform/links.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";
import { startTestRepository } from "../../support/started-repository.js";

// By its file URL: the run starts outside the package, where a bare `tsx` does not resolve.
const TSX = pathToFileURL(createRequire(import.meta.url).resolve("tsx")).href;

describe("rerail status", () => {
  const home = mkdtempSync(join(tmpdir(), "rerail-status-home-"));
  // A folder outside every Git repository, as its real path: the message names `process.cwd()`.
  const folder = realpathSync(mkdtempSync(join(tmpdir(), "rerail-status-folder-")));

  afterAll(() => {
    for (const directory of [home, folder]) removeFolderSync(directory);
  });

  it("outside a Git repository, says Rerail works in one and how to start it in one from here", () => {
    // A database makes the install read as set up, so status goes on to the folder instead of saying it is not installed.
    writeFileSync(join(home, RERAIL_DATABASE_FILE), "");
    expect(spawnSync("git", ["-C", folder, "rev-parse", "--git-dir"]).status).not.toBe(0);

    const run = spawnSync(process.execPath, ["--import", TSX, join(PACKAGE_ROOT, "src/cli/cli.ts"), "--rerail-managed-child", "status"], {
      cwd: folder,
      encoding: "utf8",
      env: { ...process.env, RERAIL_HOME: home, HOME: home, RERAIL_AUTOSTART: "0" },
      // The test's own timeout cannot end a synchronous spawn, so a hung child is ended here, before it.
      timeout: 50_000,
    });

    expect(run.stdout.split("\n")[0], run.stderr).toBe(
      `No Git repository here (${folder}). Rerail works in a Git repository: run rerail status inside one, or start Rerail in one with rerail start --repo <folder>.`,
    );
  }, 60_000);

  /** Each state a started clone's id file was put in, and why Rerail refuses it; null where the file is removed. */
  const STATES: ReadonlyArray<readonly [string, (path: string, context: TestContext) => void, string | null]> = [
    ["emptied", path => { writeFileSync(path, ""); }, "malformed Rerail repository identity at <file>"],
    ["given a second line", path => { writeFileSync(path, `${readFileSync(path, "utf8").trim()}\nsecond\n`); }, "malformed Rerail repository identity at <file>"],
    ["cut to 20 characters", path => { writeFileSync(path, readFileSync(path, "utf8").slice(0, 20)); }, "malformed Rerail repository identity at <file>"],
    ["made not readable", (path, context) => {
      if (process.platform === "win32" || process.getuid?.() === 0) context.skip();
      chmodSync(path, 0o000);
    }, "Rerail repository identity at <file> cannot be read: permission denied"],
    ["replaced by a folder", path => { rmSync(path); mkdirSync(path); }, "Rerail repository identity at <file> is not a regular file"],
    ["replaced by a link", (path, context) => {
      writeFileSync(`${path}.elsewhere`, readFileSync(path));
      rmSync(path);
      symlinkOrSkip(context, `${path}.elsewhere`, path);
    }, "Rerail repository identity at <file> is not a regular file"],
    ["removed", path => { rmSync(path); }, null],
  ];

  it.for(STATES)("in a started clone whose id file is %s, says Rerail is on there as recorded and names the file, why and the id it was recorded with, never that it is stopped; a removed file reads as before", { timeout: 60_000 }, ([, damage, refusal], context) => {
    const own = mkdtempSync(join(tmpdir(), "rerail-status-id-home-"));
    const clone = realpathSync(mkdtempSync(join(tmpdir(), "rerail-status-id-clone-")));
    let identityPath = join(clone, ".git", "rerail-repository-id");
    try {
      const git = (...args: string[]) => spawnSync("git", ["-c", "user.name=t", "-c", "user.email=t@t", ...args], { cwd: clone });
      git("init", "-q", "-b", "main");
      git("commit", "-q", "--allow-empty", "-m", "first");
      startTestRepository(clone, join(own, RERAIL_DATABASE_FILE));
      identityPath = repositoryIdentityLocation(clone).identityPath;
      const cloneId = readFileSync(identityPath, "utf8").trim();
      damage(identityPath, context);

      const run = spawnSync(process.execPath, ["--import", TSX, join(PACKAGE_ROOT, "src/cli/cli.ts"), "--rerail-managed-child", "status"], {
        cwd: clone,
        encoding: "utf8",
        env: { ...process.env, RERAIL_HOME: own, HOME: own, RERAIL_AUTOSTART: "0" },
        timeout: 50_000,
      });

      const name = basename(clone);
      expect(run.stdout.split("\n").slice(0, refusal === null ? 1 : 2), run.stderr).toEqual(refusal === null
        ? [`Rerail is stopped in ${name}. Start it with rerail start.`]
        : [
          `Rerail is on in ${name}, as recorded for this checkout.`,
          `Rerail cannot read this clone's id: ${refusal.replace("<file>", identityPath)}. Until that file holds the clone's id again, a session started here is not checked and nothing new is recorded here. This checkout was recorded with the id ${cloneId}.`,
        ]);
    } finally {
      if (lstatSync(identityPath, { throwIfNoEntry: false })?.isFile() === true) chmodSync(identityPath, 0o600);
      for (const directory of [own, clone]) removeFolderSync(directory);
    }
  });

  it("in a clone with no row at its path whose id file is emptied, its repository found by its remote, names the file and why and no recorded id", { timeout: 60_000 }, () => {
    const own = mkdtempSync(join(tmpdir(), "rerail-status-id-home-"));
    const root = realpathSync(mkdtempSync(join(tmpdir(), "rerail-status-id-clones-")));
    try {
      const clone = (name: string): string => {
        const dir = join(root, name);
        mkdirSync(dir);
        const git = (...args: string[]) => spawnSync("git", ["-c", "user.name=t", "-c", "user.email=t@t", ...args], { cwd: dir });
        git("init", "-q", "-b", "main");
        git("commit", "-q", "--allow-empty", "-m", "first");
        git("remote", "add", "origin", "git@github.com:acme/app.git");
        return dir;
      };
      startTestRepository(clone("first"), join(own, RERAIL_DATABASE_FILE));
      const second = clone("second");
      const { identityPath } = repositoryIdentityLocation(second);
      writeFileSync(identityPath, "");

      const run = spawnSync(process.execPath, ["--import", TSX, join(PACKAGE_ROOT, "src/cli/cli.ts"), "--rerail-managed-child", "status"], {
        cwd: second,
        encoding: "utf8",
        env: { ...process.env, RERAIL_HOME: own, HOME: own, RERAIL_AUTOSTART: "0" },
        timeout: 50_000,
      });

      expect(run.stdout.split("\n").slice(0, 2), run.stderr).toEqual([
        "Rerail is on in second.",
        `Rerail cannot read this clone's id: malformed Rerail repository identity at ${identityPath}. Until that file holds the clone's id again, a session started here is not checked and nothing new is recorded here.`,
      ]);
    } finally {
      for (const directory of [own, root]) removeFolderSync(directory);
    }
  });
});
