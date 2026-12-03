import type { AgentRef } from "../../engine/adapter-contract.js";

/**
 * OMP's subagents are sessions of their own, started in the same process: the parent session's extension sees the
 * spawn (`before_subagent_spawn`), and the child's own extension then starts a session. The spawns not yet taken by a
 * session wait here, oldest first. They live on `globalThis` so each copy of this module OMP loads shares them.
 */
interface PendingSpawn {
  readonly parentSessionId: string;
  readonly at: number;
}

/** A spawn no session took within this long started none Rerail sees. */
const SPAWN_LIFETIME_MS = 60_000;

const SPAWNS = Symbol.for("rerail.omp.spawns");

function pendingSpawns(): PendingSpawn[] {
  const holder = globalThis as { [SPAWNS]?: PendingSpawn[] };
  holder[SPAWNS] ??= [];
  return holder[SPAWNS];
}

/** Drops the spawns too old for a session to take. */
function dropExpired(spawns: PendingSpawn[], now: number): void {
  while (spawns.length > 0 && now - spawns[0]!.at > SPAWN_LIFETIME_MS) spawns.shift();
}

/** The session `parentSessionId` is about to spawn a subagent. */
export function noteSubagentSpawn(parentSessionId: string): void {
  const spawns = pendingSpawns();
  const now = Date.now();
  dropExpired(spawns, now);
  spawns.push({ parentSessionId, at: now });
}

/**
 * The session whose spawn started `childSessionId`: the oldest pending spawn of another session, which it takes. A
 * session never takes its own spawn, so a parent that starts a session of its own leaves it for the child.
 */
export function takeSubagentSpawn(childSessionId: string): AgentRef | undefined {
  const spawns = pendingSpawns();
  dropExpired(spawns, Date.now());
  const index = spawns.findIndex(spawn => spawn.parentSessionId !== childSessionId);
  if (index < 0) return undefined;
  const [spawn] = spawns.splice(index, 1);
  return { sessionId: spawn!.parentSessionId };
}
