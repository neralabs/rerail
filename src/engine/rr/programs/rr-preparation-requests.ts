/** Commands leave requests in the Rerail home so a stopped daemon can read them at startup. */
import { randomUUID } from "node:crypto";
import { mkdirSync, watch, type FSWatcher } from "node:fs";
import { readdir, readFile, unlink } from "node:fs/promises";
import { isAbsolute, join, resolve } from "node:path";
import { linkNewFileSync } from "../../file-replace.js";

function requests(home: string): string {
  const directory = join(home, "rr-preparations");
  mkdirSync(directory, { recursive: true, mode: 0o700 });
  return directory;
}

/** A failed request cannot undo an installation or setting. A worker can always prepare its own program. */
function report(error: unknown): void {
  process.stderr.write(`rerail: pack preparation request failed: ${error instanceof Error ? error.message : String(error)}\n`);
}

/** An empty request means the installed packs. Otherwise only the checkout path crosses processes, never rule text. */
export function requestPreparation(home: string, folder?: string): void {
  try {
    linkNewFileSync(join(requests(home), `${randomUUID()}.request`), folder === undefined ? "" : resolve(folder), 0o600);
  } catch (error) {
    report(error);
  }
}

/** Prepare defaults first so a checkout that uses them shares the installed pack's image. */
async function selections(files: string[], checkouts: readonly string[]): Promise<Set<string>> {
  const folders = new Set(checkouts);
  let installed = false;
  for (const file of files) {
    const folder = await readFile(file, "utf8");
    if (folder === "") installed = true;
    else if (isAbsolute(folder)) folders.add(folder);
  }
  return installed ? new Set(["", ...folders]) : folders;
}

/**
 * A write during preparation gets a new name, so completing this batch cannot lose it. `checkouts`: folders prepared
 * with the requests, as if each had asked.
 */
export async function prepareRequests(home: string, prepare: (folder: string) => Promise<void>, checkouts: readonly string[] = []): Promise<void> {
  const directory = requests(home);
  const files = (await readdir(directory)).filter(name => name.endsWith(".request")).map(name => join(directory, name));
  for (const target of await selections(files, checkouts)) await prepare(target).catch(report);
  for (const file of files) await unlink(file);
}

// not checkout-keyed: per Rerail home, settled as its daemon closes (`watchPreparations`' stop), kept while the process lives.
const closing = new Map<string, PromiseWithResolvers<void>>();

function closingOf(home: string): PromiseWithResolvers<void> {
  const known = closing.get(home) ?? Promise.withResolvers<void>();
  closing.set(home, known);
  return known;
}

/**
 * Once `builds` have ended, or the daemon's close has begun (`watchPreparations`' stop): a session's own close, with the
 * daemon staying up, waits for the builds it asked for, and the daemon's close for none. Each build is then left to the
 * process's end, which kills its child before it stores anything and lets the home's lock go.
 */
export async function preparationsEnded(home: string, builds: Iterable<Promise<boolean>>): Promise<void> {
  await Promise.race([Promise.allSettled(builds), closingOf(home).promise]);
}

/**
 * Watch before the first read. Collapse notifications while a build runs into one more read, without polling at idle.
 * The start's read (`run(true)`) waits for `answered`, the daemon's first answer; a command's request is read at once.
 */
export function watchPreparations(home: string, run: (startup: boolean) => Promise<void>, answered: Promise<void> = Promise.resolve()): () => void {
  let watcher: FSWatcher | undefined;
  let pending = false;
  let running = false;
  let startOwed = false;
  let stopped = false;
  async function drain(): Promise<void> {
    if (running) {
      pending = true;
      return;
    }
    running = true;
    do {
      pending = false;
      const startup = startOwed;
      startOwed = false;
      await run(startup).catch(report);
    } while (pending);
    running = false;
  }
  try {
    watcher = watch(requests(home), { persistent: false }, () => void drain());
    watcher.on("error", report);
  } catch (error) {
    report(error);
  }
  void answered.then(() => {
    startOwed = !stopped;
    if (startOwed) void drain();
  });
  return () => {
    stopped = true;
    watcher?.close();
    pending = false;
    // The daemon's close then waits for no build, its sessions' closes included.
    closingOf(home).resolve();
  };
}
