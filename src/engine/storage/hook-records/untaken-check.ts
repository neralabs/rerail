import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

/** The Rerail home's untaken events folder (`untaken-events.ts`). */
export const UNTAKEN_EVENTS_DIR = "untaken-events";

/** In the folder: the name of the newest event the daemon has taken, which hooks count nothing up to. */
const TAKEN_MARK = "taken";

/** In the folder: the mark a daemon writes as its watch opens on it, which is the folder's id (`untakenFolderId`). */
export const UNTAKEN_WATCH_MARK = "watched";

const UNTAKEN = /^(\d{13})-(\d+)-(\d+)-(\d+)-(\d+)\.json$/u;

export interface UntakenName {
  name: string;
  order: readonly number[];
  bytes: number;
}

export function untakenFolder(home: string): string {
  return join(home, UNTAKEN_EVENTS_DIR);
}

export function parsedUntakenName(name: string): UntakenName | undefined {
  const match = UNTAKEN.exec(name);
  return match === null ? undefined : { name, order: match.slice(1, 5).map(Number), bytes: Number(match[5]) };
}

/** First by arrival, then by daemon, hook and count: the order the hooks met their events. */
export function earlierUntaken(a: Pick<UntakenName, "order">, b: Pick<UntakenName, "order">): number {
  const differs = a.order.findIndex((value, index) => value !== b.order[index]);
  return differs === -1 ? 0 : a.order[differs]! - b.order[differs]!;
}

/** The names in `home`'s untaken folder; none when the folder is missing or cannot be read. */
function folderNames(home: string): string[] {
  try {
    return readdirSync(untakenFolder(home));
  } catch {
    return [];
  }
}

/** The untaken events in `home`, oldest first; none when the folder is missing or cannot be read. */
export function untakenNames(home: string): UntakenName[] {
  return folderNames(home).map(parsedUntakenName).filter(name => name !== undefined).sort(earlierUntaken);
}

/** The newest event the daemon has taken from `home`'s folder; undefined when it has taken none there. */
export function takenMark(home: string): UntakenName | undefined {
  try {
    return parsedUntakenName(readFileSync(join(untakenFolder(home), TAKEN_MARK), "utf8").trim());
  } catch {
    return undefined;
  }
}

/** The events of `home` no daemon has begun to take: those after the taken mark. */
export function waitingUntakenNames(home: string): UntakenName[] {
  const names = untakenNames(home);
  const mark = names.length === 0 ? undefined : takenMark(home);
  return mark === undefined ? names : names.filter(name => earlierUntaken(name, mark) > 0);
}

/**
 * The identity of the untaken folder at `home` as it stands, which a daemon names in its state file while it watches
 * that folder: the mark the daemon wrote in it as its watch opened (`UNTAKEN_WATCH_MARK`); undefined when there is no
 * folder, or no daemon marked the one there.
 */
export function untakenFolderId(home: string): string | undefined {
  try {
    return readFileSync(join(untakenFolder(home), UNTAKEN_WATCH_MARK), "utf8") || undefined;
  } catch {
    return undefined;
  }
}

/**
 * Whether `home` holds an event a hook left for the daemon `daemonPid` that no daemon has begun to take, in the folder
 * `folderId` names: the one that daemon watches. A folder removed, moved or made again since is another folder.
 */
export function untakenFor(home: string, daemonPid: number, folderId: string): boolean {
  return untakenFolderId(home) === folderId && waitingUntakenNames(home).some(entry => entry.order[1] === daemonPid);
}

/** What waits in `home` for the daemon `daemonPid`: how many events, and when the first of them came (epoch ms). */
export interface UntakenWaiting {
  events: number;
  since: number;
}

/** The events left in `home` for the daemon `daemonPid` that it has not begun to take; undefined when there are none. */
export function untakenWaiting(home: string, daemonPid: number): UntakenWaiting | undefined {
  const waiting = waitingUntakenNames(home).filter(entry => entry.order[1] === daemonPid);
  const first = waiting[0];
  return first === undefined ? undefined : { events: waiting.length, since: first.order[0]! };
}
