import { spawn, type ChildProcess } from "node:child_process";
import { once } from "node:events";
import { join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { pathToFileURL } from "node:url";

/** Another process holding the Rerail database through Rerail's own opener, as the CLI's commands do. */
export interface DatabaseWriter {
  /** Resolves once the process has opened the database; rejects when it ended before. */
  readonly opened: Promise<void>;
  /** Records the repository `key` there in one commit; resolves once the process says the commit returned. */
  commit(key: string): Promise<void>;
  /**
   * Ends the process and waits for it to exit. Once it has opened the database it closes it, as a CLI command's end
   * does; before that it is killed, so a case that ran out of time while the process started (an `afterEach` calls this
   * then) leaves nothing running in the folder it removes.
   */
  close(): Promise<void>;
}

const storage = resolve(import.meta.dirname, "..", "..", "..", "src", "engine", "storage");

/**
 * Opens the database, says "ready", then commits one repository per line it reads, saying "done <key>" after each. It
 * imports the opener's and the schema's own modules, not `src/engine/index.ts`: tsx compiles every module a process
 * imports into its cache under the temporary folder, which each test run makes anew, and the engine's index brings in
 * five times the modules, a start of several seconds on a busy runner, past a case's whole 5 s.
 */
const program = `import { openRerailDatabase } from ${JSON.stringify(pathToFileURL(join(storage, "database.ts")).href)};
import { repositories } from ${JSON.stringify(pathToFileURL(join(storage, "schema.ts")).href)};
import { createInterface } from "node:readline";
const database = openRerailDatabase(process.argv[1]);
process.stdout.write("ready\\n");
for await (const key of createInterface({ input: process.stdin })) {
  database.insert(repositories).values({ repositoryKey: key, displayName: key, configuredAt: null, started: null, createdAt: 1, updatedAt: 1 }).run();
  process.stdout.write("done " + key + "\\n");
}
database.$client.close();
`;

/**
 * Starts a {@link DatabaseWriter} on the database at `databasePath`; await its `opened` before committing. Its commits
 * run `synchronous = NORMAL`, as every commit through `openRerailDatabase` does: each writes the write-ahead log and
 * publishes it to readers without waiting for the disk, and on Windows no watch of the folder hears it until the writer
 * closes the log (`databaseChangeFeed`).
 */
export function startDatabaseWriter(databasePath: string): DatabaseWriter {
  const child: ChildProcess = spawn(process.execPath, ["--import", "tsx", "--input-type=module", "-e", program, databasePath], {
    cwd: resolve(import.meta.dirname, "..", "..", ".."),
    stdio: ["pipe", "pipe", "inherit"],
    windowsHide: true,
  });
  const exited = once(child, "exit").then(([code, signal]) => `ended (${String(code ?? signal)})`);
  const waiting = new Map<string, () => void>();
  let ready = false;
  const started = Promise.withResolvers<void>();
  createInterface({ input: child.stdout! }).on("line", line => {
    if (line === "ready") {
      ready = true;
      started.resolve();
    } else waiting.get(line.slice("done ".length))?.();
  });
  const opened = Promise.race([started.promise, exited.then(end => { throw new Error(`the writer ${end} before it opened the database`); })]);
  // A case that closes the writer before it opened never awaits `opened`; one that awaits it still sees the rejection.
  opened.catch(() => {});
  return {
    opened,
    commit: key => {
      const committed = Promise.withResolvers<void>();
      waiting.set(key, committed.resolve);
      child.stdin!.write(`${key}\n`);
      return committed.promise;
    },
    close: async () => {
      if (child.exitCode !== null || child.signalCode !== null) return;
      if (ready) child.stdin!.end();
      else child.kill("SIGKILL");
      await exited;
    },
  };
}
