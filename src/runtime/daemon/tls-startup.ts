import { open, readFile } from "node:fs/promises";
import { START_TIMEOUT_MS } from "./daemon-waits.js";

export const TLS_START_CHANNEL = "RERAIL_TLS_START_CHANNEL";
const OPENING = "rerail-tls-opening";
const OPENED = "rerail-tls-opened";

/** An optional channel to the child this start launched, never a PID read from disk. */
export interface TlsStartupChild {
  readonly channel?: { unref(): void } | null;
  on?(event: "message", listener: (notice: unknown) => void): unknown;
}

/** Whether the child last reported a TLS open in progress. Only the daemon enforces its deadline. */
export function watchTlsStartup(child: TlsStartupChild): () => boolean {
  let opening = false;
  child.on?.("message", notice => {
    if (notice === OPENING) opening = true;
    if (notice === OPENED) opening = false;
  });
  child.channel?.unref();
  return () => opening;
}

export type TlsStartupReporter = (opening: boolean) => void;

/** Take the launch marker before reading the inputs or spawning children. The channel never gates an open. */
export function takeTlsStartupReporter(): TlsStartupReporter | undefined {
  const requested = process.env[TLS_START_CHANNEL];
  delete process.env[TLS_START_CHANNEL];
  if (requested !== "1" || process.send === undefined) return undefined;
  return opening => {
    if (process.connected) process.send?.(opening ? OPENING : OPENED, () => undefined);
  };
}

type PemPaths = readonly [cert: string, key: string];
type PemIndex = 0 | 1;

/** Read both PEMs at once. On Unix, watch each actual open, regardless of the path's type or who started the daemon. */
export async function readTlsPem(cert: string, key: string, report?: TlsStartupReporter): Promise<[string, string]> {
  if (process.platform === "win32") return await Promise.all([readFile(cert, "utf8"), readFile(key, "utf8")]);
  return await readWatched([cert, key], report);
}

async function readWatched(paths: PemPaths, report: TlsStartupReporter | undefined): Promise<[string, string]> {
  const watch = watchOpens(paths, report);
  const reads = [readPem(paths[0], () => watch.opened(0)), readPem(paths[1], () => watch.opened(1))] as const;
  try {
    return await Promise.all(reads);
  } catch (error) {
    // Do not reach process.exit while another read can still be in a worker thread.
    await watch.drain(reads, error);
    throw error;
  } finally {
    watch.stop();
  }
}

function watchOpens(paths: PemPaths, report: TlsStartupReporter | undefined) {
  const opening = new Set<PemIndex>([0, 1]);
  let failure = "";
  const timer = setTimeout(() => endTlsWait(`opening ${[...opening].map(index => paths[index]).join(" and ")}.`
    + ` If a path is a named pipe, start its writer before retrying.${failure}`), START_TIMEOUT_MS);
  report?.(true);
  return {
    opened(index: PemIndex) {
      opening.delete(index);
      if (opening.size !== 0) return;
      clearTimeout(timer);
      report?.(false);
    },
    stop: () => clearTimeout(timer),
    async drain(reads: readonly Promise<string>[], error: unknown) {
      failure = `\n${error instanceof Error ? error.message : String(error)}`;
      // An opened pipe can carry on delivering. If its sibling failed, there is no longer a start to finish.
      const drainTimer = setTimeout(() => endTlsWait(`finishing TLS reads after one failed.${failure}`), START_TIMEOUT_MS);
      try {
        await Promise.allSettled(reads);
      } finally {
        clearTimeout(drainTimer);
      }
    },
  };
}

async function readPem(path: string, opened: () => void): Promise<string> {
  const handle = await open(path, "r").finally(opened);
  try {
    return await handle.readFile("utf8");
  } finally {
    await handle.close();
  }
}

function endTlsWait(detail: string): void {
  try {
    // The daemon log is a file, so stderr writes to it synchronously on Unix, through the usual scrubber.
    process.stderr.write(`rerail daemon (pid ${process.pid}): timed out after ${START_TIMEOUT_MS / 1_000}s ${detail}\n`);
  } finally {
    // Node's normal exit joins worker threads, including the thread that is stuck in this open or read.
    process.kill(process.pid, "SIGKILL");
  }
}
