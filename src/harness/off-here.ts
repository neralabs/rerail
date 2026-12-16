import type { RerailHost } from "../engine/adapter-contract.js";
import { isHomeFolder } from "../engine/catalog/checkout-control.js";
import { repositoryIdentityLocation } from "../engine/catalog/repository-identity.js";
import { workspaceNeverStarted } from "../runtime/daemon/start-state.js";
import { offHereLine } from "./off-here-line.js";

/**
 * Whether a session starting in `workspace`, where Rerail does not run, is in a Git repository nobody ever started
 * Rerail in, stopped it in, or set up (`workspaceNeverStarted`), so the person can be told it is off there and how to
 * turn it on. A repository the person stopped stays quiet, as do a folder outside Git and the home folder, which set-up
 * refuses as a repository. It reads the database itself, since the daemon answers only a start state, in which never
 * started and stopped are both `stopped`; it writes nothing and starts no daemon.
 */
export function rerailNeverStartedHere(workspace: string, databasePath?: string): boolean {
  const location = repositoryIdentityLocation(workspace);
  return location.git && !isHomeFolder(location.workspaceRoot) && workspaceNeverStarted(location, databasePath);
}

/**
 * What a session that starts in `workspace` tells the person about Rerail being off there (`offHereLine`), only where
 * Rerail was never started (`rerailNeverStartedHere`); undefined anywhere else. It never throws: every host's session
 * start calls it before anything else, where a failure would put an error in a session Rerail does not even run in, so
 * a doubt (Git that cannot be asked, a database that cannot be read) leaves the person told nothing.
 */
export function offHereNote(host: RerailHost, workspace: string, databasePath?: string): string | undefined {
  try {
    return rerailNeverStartedHere(workspace, databasePath) ? offHereLine(host) : undefined;
  } catch {
    return undefined;
  }
}
