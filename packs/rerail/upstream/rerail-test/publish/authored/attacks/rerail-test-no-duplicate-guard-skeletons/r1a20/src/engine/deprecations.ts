/**
 * The one place the engine warns that a `.rerail` policy still uses the JSON rule format. Callers in the loader,
 * the daemon and the CLI all call this helper, so the warning is written once per process whoever notices first.
 */
let jsonRulesWarned = false;

export function warnJsonRules(path: string): void {
  if (jsonRulesWarned) return;
  jsonRulesWarned = true;
  process.stderr.write(`rerail: ${path} uses JSON rules, which a later release no longer reads; convert it to .rerail\n`);
}
