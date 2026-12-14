import { it } from "vitest";

/**
 * The pull requests of docs/attribution-registry.md ("Order of work"), and whether each has landed. A case that waits
 * for a slice runs as `it.fails` until it lands: it holds the slice's acceptance in the tree, fails the run the moment
 * the behaviour arrives without the slice being marked, and passes as an ordinary case once it is. The pull request
 * that lands a slice sets it to `true` here, and every case it names must then pass.
 */
export const LANDED = {
  /** 0. The harness boundary: adapters give calls' effects, folders and agents as facts; the core names no coding agent. */
  boundary: true,
  /** 1. One claims registry per repository; a call's reach (its folder, a leading `cd`, the files its command writes to). */
  claims: true,
  /** 2. Claims and steers by agent: a subagent's change steers the subagent, never the agent that dispatched it. */
  agents: true,
  /** 3. Provenance a program registers: a session's lineage, background commands, `rerail provenance claim`. */
  provenance: true,
  /** 4. Why an audit ran in Log, who it was attributed to, and rule figures that count only agents' work. */
  figures: true,
  /** 5. The engine watches the checkouts sessions work in, and no other. */
  registered: true,
  /** 6. One reader per checkout: each change is read, attributed, audited and recorded once. */
  oneReader: true,
  /** 7. A change no session made in a registered checkout is audited, shown, and counted apart. */
  unattributed: true,
} as const;

export type Slice = keyof typeof LANDED;

/** A case: its name, its time limit, its body. */
type Case = (name: string, options: { timeout: number }, body: () => Promise<void>) => void;

/** `it` once every one of `slices` has landed, `it.fails` until then. */
export function after(...slices: Slice[]): Case {
  const landed = slices.every(slice => LANDED[slice]);
  return (name, options, body) => (landed ? it(name, options, body) : it.fails(name, options, body));
}
