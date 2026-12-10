/**
 * A repository's resident `.rerail` session as its checkouts share it (decision 0790): one child (`RrSession`) per
 * repository (its common Git folder; a checkout outside Git is its own) for each `.rerail` pool, whose runs each name
 * the checkout they read. A coding agent's worktrees hold nearly the files of the checkout they were made from, and
 * the engine keys what it keeps of a file by its path in its checkout and its content: a new worktree's first run in
 * the repository's session reruns only what differs from the checkouts run before, where a session of its own would
 * read it all cold (113 s for the TypeScript pack on a 1,769-file repository, 1.5 s in the shared session).
 *
 * Each checkout keeps its own runs (`CheckoutRrSession`): its last findings, its rule set, how long its checks take,
 * its waiting check. The session keeps only the child: started by the first checkout that runs, its runs one at a time
 * (each a turn of the pool), counted once in the pool's memory, and closed when the last checkout using it lets it go.
 * Whatever ends the child (the pool's memory budget, a run that failed in it or passed a budget) ends it for every
 * checkout using it, each of which then starts it again as it would its own.
 */
import type { PoolMember, PoolMemory, PoolPressure } from "./rr-run-slots.js";
import type { ResidentRrSession, StartResidentSession } from "./rr-checkout-session.js";

/** What the repository's session needs of each checkout using it (`CheckoutRrSession`). */
export interface RepositoryRrUser {
  /** The checkout's folder: the root its runs name. */
  readonly root: string;
  /** Whether a run of the checkout holds the pool's turn. */
  readonly busy: boolean;
  /** Whether a check of the checkout waits for its turn. */
  readonly wanted: boolean;
  /**
   * The pool's memory budget ended `session`: where the checkout runs on it, it starts again as after an eviction.
   * Whether it does not start again for its rules (it was started again after an eviction already); undefined where
   * it ran on another child.
   */
  evicted(session: ResidentRrSession): boolean | undefined;
  /** `session` was ended for another checkout's run, as `why` says: where the checkout runs on it, it starts again. */
  ended(session: ResidentRrSession, why: string): void;
  /** A turn starts: where the checkout was removed, it stops using the session. */
  sweep(): void;
}

/** `bytes` in whole MiB. */
export function mib(bytes: number): number {
  return Math.round(bytes / 1024 ** 2);
}

/** Writes `line` to the daemon's log (its standard error): each kill, eviction and check left unchecked, once. */
export function told(line: string): void {
  process.stderr.write(`rerail: .rerail: ${line}\n`);
}

export class RepositoryRrSession implements PoolMember {
  readonly #repository: string;
  readonly #start: StartResidentSession;
  readonly #memory: PoolMemory;
  /** Called once no checkout uses the session: the pool's next checkout of the repository makes another. */
  readonly #dropped: () => void;
  /** The checkouts using the session: those that ran on its child, or will at their next run. */
  readonly #users = new Set<RepositoryRrUser>();
  #session: ResidentRrSession | undefined;
  /** The most the repository's children reported holding: what one takes again when it starts again. */
  #size = 0;

  constructor(repository: string, start: StartResidentSession, memory: PoolMemory, dropped: () => void) {
    this.#repository = repository;
    this.#start = start;
    this.#memory = memory;
    this.#dropped = dropped;
  }

  /** Whether the child lives: the pool's memory budget counts what it holds. */
  get live(): boolean {
    return this.#session !== undefined && this.#session.lost === undefined;
  }

  /** Whether a run of a checkout using it holds the pool's turn: its child computes, and is never ended for memory. */
  get busy(): boolean {
    return [...this.#users].some(user => user.busy);
  }

  /** Whether a check of a checkout using it waits for its turn: the memory budget ends it only after those none waits for. */
  get wanted(): boolean {
    return [...this.#users].some(user => user.wanted);
  }

  /** The most its children reported holding. */
  get size(): number {
    return this.#size;
  }

  /** How many checkouts use it. */
  get users(): number {
    return this.#users.size;
  }

  /**
   * The child `user` runs on: the one that lives, else one started now (a child that ended on its own stays with the
   * checkouts that ran on it, which it lost). Throws, `user` then using none, where the child cannot start.
   */
  open(user: RepositoryRrUser): ResidentRrSession {
    if (!this.live) {
      const session = this.#start(bytes => this.#measured(session, bytes));
      this.#session = session;
    }
    this.#users.add(user);
    return this.#session!;
  }

  /** A run of a checkout using it starts: it is the pool's most recently used. */
  used(): void {
    this.#memory.used(this);
  }

  /**
   * `user` uses the session no more: its outputs are removed, and with the last checkout the child is killed and the
   * session dropped. Resolves once that child has exited.
   */
  async leave(user: RepositoryRrUser): Promise<void> {
    this.#users.delete(user);
    if (this.#users.size > 0) return this.#session?.forget(user.root);
    const session = this.#session;
    this.#session = undefined;
    this.#memory.left(this);
    this.#dropped();
    await session?.close();
  }

  /**
   * `session` was ended for `by`'s run, as `why` says: the session needs another child, and every other checkout that
   * ran on it starts it again. Nothing where it is no longer the child.
   */
  ended(session: ResidentRrSession, by: RepositoryRrUser, why: string): void {
    if (this.#session !== session) return;
    this.#session = undefined;
    this.#memory.left(this);
    for (const user of this.#users) if (user !== by) user.ended(session, why);
    void session.close();
  }

  /**
   * The pool's memory budget ends the child, which no checkout's run holds the turn of: each checkout using it starts
   * it again where what it held fits. The daemon's log is told once.
   */
  evict(pressure: PoolPressure): void {
    const session = this.#session;
    if (session === undefined) return;
    const wanted = this.wanted;
    this.#session = undefined;
    const users = [...this.#users];
    const again = users.filter(user => user.evicted(session) === true).map(user => user.root);
    const serving = users.length === 1 && users[0]!.root === this.#repository ? "" : `; it served ${users.map(user => user.root).join(", ")}`;
    told(`${this.#repository}: the session was ended for memory: the .rerail children of this process held ${mib(pressure.heldBytes)} MiB together (${pressure.children} children), past their budget of ${mib(pressure.budgetBytes)} MiB, and it ${wanted ? "had a check waiting, but every session with none had been ended" : "had no check waiting and was the least recently used"}${serving}${again.length > 0 ? `; it had been started again after an eviction already for ${again.join(", ")}, so it does not start again there until the rules change` : ""}`);
    void session.close();
  }

  /** A turn starts: each checkout using it that was removed stops using it, the last one letting the child go. */
  sweep(): void {
    for (const user of [...this.#users]) user.sweep();
  }

  /** `session`'s child reported holding `bytes`: the memory budget reads it while that child is the repository's. */
  #measured(session: ResidentRrSession, bytes: number): void {
    if (session !== this.#session) return;
    this.#size = Math.max(this.#size, bytes);
    this.#memory.measured(this, bytes);
  }
}

/** Each pool's repository sessions, by repository. */
const pools = new WeakMap<PoolMemory, Map<string, RepositoryRrSession>>();

/**
 * The session of `repository` in the pool whose memory is `memory`, made where none is: its child, when it starts, is
 * `start`'s.
 */
export function repositoryRrSession(memory: PoolMemory, repository: string, start: StartResidentSession): RepositoryRrSession {
  let repositories = pools.get(memory);
  if (repositories === undefined) {
    repositories = new Map();
    pools.set(memory, repositories);
  }
  const found = repositories.get(repository);
  if (found !== undefined) return found;
  const made: RepositoryRrSession = new RepositoryRrSession(repository, start, memory, () => {
    if (repositories.get(repository) === made) repositories.delete(repository);
  });
  repositories.set(repository, made);
  return made;
}
