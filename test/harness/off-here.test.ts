import { existsSync } from "node:fs";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import type { RerailHost } from "../../src/engine/index.js";
import { offHereLine } from "../../src/harness/off-here-line.js";
import { offHereNote } from "../../src/harness/off-here.js";
import { hookOptions, temporaryDirectories } from "../support/hook-events.js";
import { gitRepository } from "../support/repository-setup.js";
import { startTestRepository, stopTestRepository } from "../support/started-repository.js";

const temporaryDirectory = temporaryDirectories("rerail-off-here-");

const hosts: ReadonlyArray<{ host: RerailHost; line: string }> = [
  { host: "claude-code", line: "Rerail ○ off in this repo · /rerail-start turns it on · /rerail-stop hides this note" },
  { host: "codex", line: "Rerail ○ off in this repo · $rerail-start turns it on · $rerail-stop hides this note" },
  { host: "cursor", line: "Rerail ○ off in this repo · /rerail-start turns it on · /rerail-stop hides this note" },
  { host: "omp", line: "Rerail ○ off in this repo · /rerail-start turns it on · /rerail-stop hides this note" },
  { host: "pi", line: "Rerail ○ off in this repo · /rerail-start turns it on · /rerail-stop hides this note" },
];

/** A scratch folder with its own database path, and nothing started in it. */
async function scratch(): Promise<{ root: string; databasePath: string }> {
  const root = await temporaryDirectory({ started: false });
  return { root, databasePath: hookOptions(root).databasePath! };
}

describe.each(hosts)("the note a $host session shows where Rerail is off", ({ host, line }) => {
  it("is the host's line, with its own command sigil", () => {
    expect(offHereLine(host)).toBe(line);
  });

  it("is shown in a Git repository, or a folder of one, nobody ever started Rerail in, and creates no database", async () => {
    const { root, databasePath } = await scratch();
    const repository = gitRepository(join(root, "acme-api"));
    const nested = join(repository, "src");
    await mkdir(nested);

    expect(offHereNote(host, repository, databasePath)).toBe(line);
    expect(offHereNote(host, nested, databasePath)).toBe(line);
    expect(existsSync(databasePath)).toBe(false);

    // Another repository started in the same database leaves this one never started.
    startTestRepository(gitRepository(join(root, "acme-web")), databasePath);
    expect(offHereNote(host, nested, databasePath)).toBe(line);
  });

  it("is not shown in a repository Rerail is started in", async () => {
    const { root, databasePath } = await scratch();
    const repository = gitRepository(join(root, "acme-api"));
    startTestRepository(repository, databasePath);
    expect(offHereNote(host, repository, databasePath)).toBeUndefined();
  });

  it("is not shown in a repository the person stopped Rerail in", async () => {
    const { root, databasePath } = await scratch();
    const repository = gitRepository(join(root, "acme-api"));
    startTestRepository(repository, databasePath);
    stopTestRepository(repository, databasePath);
    expect(offHereNote(host, repository, databasePath)).toBeUndefined();
  });

  it("is not shown in a folder outside Git", async () => {
    const { root, databasePath } = await scratch();
    const folder = join(root, "notes");
    await mkdir(folder);
    expect(offHereNote(host, folder, databasePath)).toBeUndefined();
  });

  it("is not shown in the home folder, even where it is a Git repository", async () => {
    const { root, databasePath } = await scratch();
    const home = gitRepository(join(root, "me"));
    const saved = { HOME: process.env.HOME, USERPROFILE: process.env.USERPROFILE };
    process.env.HOME = home;
    process.env.USERPROFILE = home;
    try {
      expect(offHereNote(host, home, databasePath)).toBeUndefined();
    } finally {
      for (const [name, value] of Object.entries(saved)) {
        if (value === undefined) delete process.env[name];
        else process.env[name] = value;
      }
    }
  });

  it("is not shown where the database cannot be read", async () => {
    const { root, databasePath } = await scratch();
    const repository = gitRepository(join(root, "acme-api"));
    await writeFile(databasePath, "not a database, but a file someone left here\n".repeat(200));
    expect(offHereNote(host, repository, databasePath)).toBeUndefined();
  });
});
