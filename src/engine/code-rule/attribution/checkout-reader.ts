/**
 * One reader per checkout a live session works in (docs/attribution-registry.md, C5 and C13). The sessions that start
 * in one folder share its reader: one tree of what was last read there, one notice cursor, one view of Git, one
 * first-sight baseline and one read watermark (`State`, which `CodeRuleBridge` holds). A session that joins takes the
 * folder as it was last read and lists nothing; a reader lives from its first session's start to its last session's
 * end or suspension, as the sessions' registrations do (`CheckoutRegistrations`). Its reads run through the first of
 * its sessions still open (`reading`), so one leaving hands the reading on with nothing read again.
 *
 * A reader hands each change it finds once, as `(checkout, path, stamp, digest before, digest after)`, after Git's
 * verdicts and first sight, to the agents the repository's claims attribute it to (`RepositoryClaims`). The readers
 * keep, by file, the change last handed (`hand`), so a change two readers find (a session opened below its checkout's
 * top folder, two sessions' walks of one checkout no session starts in) or that an edit tool's own result already
 * checked is handed no second time.
 */
import type { AgentRef } from "../../adapter-contract.js";
import type { SteerMetadata } from "../code-rule.js";
import { AUDIT_MAX_FILES } from "../code-rule-enforcer.js";

/**
 * The most files whose last handed change the readers keep; past this the oldest go, and a change there may be handed
 * again. As many as one walk reads, so a checkout walked whole keeps every file's.
 */
export const MAX_HANDED_FILES = AUDIT_MAX_FILES;

/** One checkout's reader: its folder (physical), what it holds of it, and the sessions sharing it, in the order they joined. */
export interface CheckoutReader<State, Member> {
  readonly root: string;
  readonly state: State;
  readonly members: readonly Member[];
}

/** A change a reader found, or an edit tool's result checked: the file (absolute), its checkout, its stamp and digests. */
export interface HandedChange {
  readonly checkout: string;
  readonly path: string;
  /** When the file was written, on the filesystem's clock; undefined where nothing says (a file gone whose folder could not be stamped). */
  readonly stamp: number | undefined;
  /** What the reader last saw of the file; undefined for a file new to it. */
  readonly before: string | undefined;
  /** The digest it holds now; undefined for a file gone, or one that could not be read. */
  readonly after: string | undefined;
}

/** The change last handed at a file: its stamp and the digest it left, and once attributed, the agents it went to. */
export interface LastHanded extends Pick<HandedChange, "stamp" | "after"> {
  /** None until attributed; empty for a change no agent claims. */
  readonly agents?: readonly AgentRef[];
}

/**
 * A steer an audit another session's evaluator ran found for the agents of a session no reader holds (suspended, or
 * its evaluator still opening): the steer's files (absolute), the session's agents it is for (undefined for its own),
 * and the steer as that audit sent it.
 */
export interface UnheldSteer {
  readonly files: readonly string[];
  readonly agents: readonly (string | undefined)[];
  readonly content: string;
  readonly metadata: SteerMetadata;
}

/** Gives a session no reader holds a steer for its agents: its runtime while it is open, its ledger while suspended. */
export type SessionOwner = (steer: UnheldSteer) => Promise<void>;

interface Kept<State, Member> {
  readonly root: string;
  readonly state: State;
  members: Member[];
}

export class CheckoutReaders<State, Member> {
  /** By folder (physical). */
  readonly #readers = new Map<string, Kept<State, Member>>();
  /** Each open session's member, by session id: a reader hands a change to the sessions it is attributed to. */
  readonly #sessions = new Map<string, Member>();
  /** By file (absolute), the stamp and digest of the change last handed, oldest first. */
  readonly #handed = new Map<string, LastHanded>();
  /**
   * Who gives each session a steer while no reader holds it (`SessionOwner`), by session id: whatever runtime or engine
   * service of the daemon holds it, as the readers are the daemon's. None for a session that ended.
   */
  readonly #owners = new Map<string, SessionOwner>();

  /** `owner` gives `sessionId` its steers from now on, in place of the one before. */
  own(sessionId: string, owner: SessionOwner): void {
    this.#owners.set(sessionId, owner);
  }

  /** `sessionId` has no owner from now on, unless another than `owner` (when given) took it since. */
  disown(sessionId: string, owner?: SessionOwner): void {
    if (owner === undefined || this.#owners.get(sessionId) === owner) this.#owners.delete(sessionId);
  }

  /** Who gives `sessionId` its steers; undefined for a session that ended, or that no runtime of the daemon held. */
  ownerOf(sessionId: string): SessionOwner | undefined {
    return this.#owners.get(sessionId);
  }

  /** The reader of `root`, if a session works there. */
  at(root: string): CheckoutReader<State, Member> | undefined {
    return this.#readers.get(root);
  }

  /** The readers still held by open sessions. */
  active(): Iterable<CheckoutReader<State, Member>> {
    return this.#readers.values();
  }

  /** Whether some session's reader reads `root`. */
  reads(root: string): boolean {
    return this.#readers.has(root);
  }

  /**
   * `member` joins the reader of `root`, made with `open` where none reads it yet. `opened` says whether it was made now:
   * a session that joins one already there takes the folder as it was last read.
   */
  join(root: string, member: Member, open: () => State): { reader: CheckoutReader<State, Member>; opened: boolean } {
    const known = this.#readers.get(root);
    if (known !== undefined) {
      known.members = [...known.members, member];
      return { reader: known, opened: false };
    }
    const reader: Kept<State, Member> = { root, state: open(), members: [member] };
    this.#readers.set(root, reader);
    return { reader, opened: true };
  }

  /** `member` leaves `reader`; true when it was the last, and the reader is gone. */
  leave(reader: CheckoutReader<State, Member>, member: Member): boolean {
    const kept = this.#readers.get(reader.root);
    if (kept !== reader) return true;
    kept.members = kept.members.filter(other => other !== member);
    if (kept.members.length > 0) return false;
    this.#readers.delete(reader.root);
    return true;
  }

  /** No session joins `reader` from now on: its last session is closing, and one opening there makes a new reader. */
  drop(reader: CheckoutReader<State, Member>): void {
    if (this.#readers.get(reader.root) === reader) this.#readers.delete(reader.root);
  }

  /** `member` is the open session `sessionId`'s, until `exit`. */
  enter(sessionId: string, member: Member): void {
    this.#sessions.set(sessionId, member);
  }

  exit(sessionId: string, member: Member): void {
    if (this.#sessions.get(sessionId) === member) this.#sessions.delete(sessionId);
  }

  /** The member of the open session `sessionId`; undefined once it closed. */
  session(sessionId: string): Member | undefined {
    return this.#sessions.get(sessionId);
  }

  /** Every open session's member. */
  sessions(): Iterable<Member> {
    return this.#sessions.values();
  }

  /**
   * Whether `change` is new to the readers: false when the change last handed for its file is this one, which a reader,
   * or the edit tool's result that checked it, handed already (`sameChange`). Kept as handed either way.
   */
  hand(change: HandedChange): boolean {
    const last = this.#handed.get(change.path);
    const handed = last === undefined || !sameChange(last, change);
    this.#handed.delete(change.path);
    this.#handed.set(change.path, last !== undefined && !handed ? { ...last, stamp: change.stamp } : { stamp: change.stamp, after: change.after });
    if (this.#handed.size > MAX_HANDED_FILES) this.#handed.delete(this.#handed.keys().next().value!);
    return handed;
  }

  /** The change last handed at `path` (absolute) went to `agents` (`RepositoryClaims.claimsOn`). */
  attributed(path: string, agents: readonly AgentRef[]): void {
    const last = this.#handed.get(path);
    if (last !== undefined) this.#handed.set(path, { ...last, agents });
  }

  /**
   * The change last handed at `path` (absolute), while the readers keep it: what a session back from a suspension takes
   * of a file it held (`CodeRuleBridge`'s `#replayHanded`).
   */
  lastHanded(path: string): LastHanded | undefined {
    return this.#handed.get(path);
  }

  /** A new checkout at a released path can write the same bytes. That is a new change. */
  forgetHanded(released: (path: string) => boolean): void {
    for (const path of this.#handed.keys()) if (released(path)) this.#handed.delete(path);
  }

  /** Forgets that the change at `path` (absolute) was handed: its audit failed, and the next read hands it again. */
  unhand(path: string): void {
    this.#handed.delete(path);
  }
}

/**
 * Whether two readings of a file are one change: the same digest left, at the same stamp. A reading with no stamp (an
 * edit tool's result outside the session folder reads the file with none) is the change of the same digest whatever
 * its stamp; a file gone, or unread, is one change only at the same stamp.
 */
function sameChange(last: Pick<HandedChange, "stamp" | "after">, change: Pick<HandedChange, "stamp" | "after">): boolean {
  if (last.after !== change.after) return false;
  return last.stamp === change.stamp || (change.after !== undefined && (last.stamp === undefined || change.stamp === undefined));
}
