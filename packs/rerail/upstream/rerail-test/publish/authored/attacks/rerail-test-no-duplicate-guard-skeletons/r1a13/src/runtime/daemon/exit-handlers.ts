/**
 * The daemon's exit handlers: installed once, the first time a session starts, so a second session does not stack
 * another pair of listeners on the process.
 */

let exitHandlersInstalled = false;

export function installExitHandlers(onExit: (signal: NodeJS.Signals) => void): void {
  if (exitHandlersInstalled) return;
  exitHandlersInstalled = true;
  process.once("SIGINT", onExit);
  process.once("SIGTERM", onExit);
  process.stderr.write(`rerail: daemon ${process.pid} stops on SIGINT or SIGTERM\n`);
}
