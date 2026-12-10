import { existsSync } from "node:fs";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { RerailHost } from "../../src/engine/index.js";
import { offHereLine } from "../../src/harness/off-here-line.js";
import { offHereNote } from "../../src/harness/off-here.js";
import { hookOptions, temporaryDirectories } from "../support/hook-events.js";
import { gitRepository } from "../support/repository-setup.js";
import { startTestRepository, stopTestRepository } from "../support/started-repository.js";
import { stubUserHome } from "../support/user-home.js";

const temporaryDirectory = temporaryDirectories("rerail-off-here-");
afterEach(() => {
  vi.unstubAllEnvs();
});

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

describe("the note a session shows where Rerail is off", () => {
  it.each(hosts)("gives $host its own command sigil", ({ host, line }) => {
    expect(offHereLine(host)).toBe(line);
  });

  it("is shown for every host in a Git repository, or a folder of one, nobody ever started Rerail in, and creates no database", async () => {
    const { root, databasePath } = await scratch();
    const repository = gitRepository(join(root, "acme-api"));
    const nested = join(repository, "src");
    await mkdir(nested);

    for (const { host, line } of hosts) {
      expect(offHereNote(host, repository, databasePath), host).toBe(line);
      expect(offHereNote(host, nested, databasePath), host).toBe(line);
    }
    expect(existsSync(databasePath)).toBe(false);

    // Another repository started in the same database leaves this one never started.
    startTestRepository(gitRepository(join(root, "acme-web")), databasePath);
    for (const { host, line } of hosts) expect(offHereNote(host, nested, databasePath), host).toBe(line);
  });

  it("is not shown in a repository Rerail is started in", async () => {
    const { root, databasePath } = await scratch();
    const repository = gitRepository(join(root, "acme-api"));
    startTestRepository(repository, databasePath);
    for (const { host } of hosts) expect(offHereNote(host, repository, databasePath), host).toBeUndefined();
  });

  it("is not shown in a repository the person stopped Rerail in", async () => {
    const { root, databasePath } = await scratch();
    const repository = gitRepository(join(root, "acme-api"));
    startTestRepository(repository, databasePath);
    stopTestRepository(repository, databasePath);
    for (const { host } of hosts) expect(offHereNote(host, repository, databasePath), host).toBeUndefined();
  });

  it("is not shown in a folder outside Git", async () => {
    const { root, databasePath } = await scratch();
    const folder = join(root, "notes");
    await mkdir(folder);
    for (const { host } of hosts) expect(offHereNote(host, folder, databasePath), host).toBeUndefined();
  });

  it("is not shown in the home folder, even where it is a Git repository", async () => {
    const { root, databasePath } = await scratch();
    const home = gitRepository(join(root, "me"));
    stubUserHome(home);
    for (const { host } of hosts) expect(offHereNote(host, home, databasePath), host).toBeUndefined();
  });

  it("is not shown where the database cannot be read", async () => {
    const { root, databasePath } = await scratch();
    const repository = gitRepository(join(root, "acme-api"));
    await writeFile(databasePath, "not a database, but a file someone left here\n".repeat(200));
    for (const { host } of hosts) expect(offHereNote(host, repository, databasePath), host).toBeUndefined();
  });
});
