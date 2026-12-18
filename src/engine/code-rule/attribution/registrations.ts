/**
 * The checkouts each live session works in (docs/attribution-registry.md, C1–C3), and so the ones the engine watches and
 * reads: the checkout a session starts in, each checkout one of its calls ran in (by the folder its hook names, or a
 * leading `cd`, `pushd` or `git -C`), and each checkout an edit tool named a file in. When a walk finds a reached
 * checkout gone, the session lets go of it. A later walk can register a checkout again at the same path. The session's
 * end or suspension lets go of all its checkouts at once. The last release stops the watch. Checkouts are physical top
 * folders.
 */

/** Where the registrations watch a checkout from its first registration to its last release (`FolderPlaces`). */
export interface CheckoutHold {
  hold(checkout: string): void;
  release(checkout: string): void;
}

/** One session's registrations, as its bridge registers and reads them. */
export interface SessionCheckouts {
  /** The session works in `checkout`. */
  register(checkout: string): void;
  /** A walk found `checkout` gone. */
  unregister?(checkout: string): void;
  /** Every checkout the session works in, the one it started in among them. */
  registered(): ReadonlySet<string>;
}

export class CheckoutRegistrations {
  readonly #hold: CheckoutHold | undefined;
  /** By session, the checkouts it works in. */
  readonly #bySession = new Map<string, Set<string>>();
  /** By checkout, the sessions working in it. */
  readonly #byCheckout = new Map<string, Set<string>>();

  constructor(hold?: CheckoutHold) {
    this.#hold = hold;
  }

  /**
   * `session` works in `checkout`. Held again at each registration, so a checkout whose watch ended (it was moved, or the
   * engine let go of it) is watched again at the next call that works there.
   */
  register(session: string, checkout: string): void {
    let checkouts = this.#bySession.get(session);
    if (checkouts === undefined) this.#bySession.set(session, (checkouts = new Set()));
    checkouts.add(checkout);
    let sessions = this.#byCheckout.get(checkout);
    if (sessions === undefined) this.#byCheckout.set(checkout, (sessions = new Set()));
    sessions.add(session);
    this.#hold?.hold(checkout);
  }

  /** Releases `session`'s hold on a reached checkout a walk found gone. */
  unregister(session: string, checkout: string): void {
    const checkouts = this.#bySession.get(session);
    if (checkouts === undefined || !checkouts.delete(checkout)) return;
    if (checkouts.size === 0) this.#bySession.delete(session);
    this.#releaseHold(session, checkout);
  }

  /** `session` ended or was suspended: it lets go of every checkout it works in. */
  release(session: string): void {
    const checkouts = this.#bySession.get(session);
    if (checkouts === undefined) return;
    this.#bySession.delete(session);
    for (const checkout of checkouts) this.#releaseHold(session, checkout);
  }

  #releaseHold(session: string, checkout: string): void {
    const sessions = this.#byCheckout.get(checkout);
    sessions?.delete(session);
    if (sessions !== undefined && sessions.size > 0) return;
    this.#byCheckout.delete(checkout);
    this.#hold?.release(checkout);
  }

  /** The checkouts `session` works in. */
  of(session: string): ReadonlySet<string> {
    return this.#bySession.get(session) ?? new Set();
  }

  /** Every checkout some live session works in. */
  registered(): ReadonlySet<string> {
    return new Set(this.#byCheckout.keys());
  }
}

/** A session's registrations kept by its bridge alone, where no runtime shares them. */
export function ownCheckouts(): SessionCheckouts {
  const checkouts = new Set<string>();
  return {
    register: checkout => void checkouts.add(checkout),
    unregister: checkout => void checkouts.delete(checkout),
    registered: () => checkouts,
  };
}
