import { ADAPTER_CAPABILITIES, type RerailHost } from "../engine/adapter-contract.js";

/**
 * The line a session shows where Rerail was never started. Where Rerail is off its hooks and extensions record nothing,
 * so a session there would show no sign of Rerail at all, though the person installed it to run there. The line says
 * so once, with the two commands that answer it in the agent's own sigil: starting Rerail turns it on, and stopping it
 * records the repository as stopped, which is what keeps the line from coming back. It lives apart from `offHereNote`,
 * which reads the database, so OMP's bundle, which Bun loads and which cannot link the SQLite binding, can show it.
 */
export function offHereLine(host: RerailHost): string {
  const sigil = ADAPTER_CAPABILITIES[host].commandSigil;
  return `Rerail ○ off in this repo · ${sigil}rerail-start turns it on · ${sigil}rerail-stop hides this note`;
}
