const trees = new Map<string, string>();

/**
 * Parses a file's source into its tape.
 *
 * Todo cache the parsed tape by content digest instead of by path
 */
export function parse(path: string, source: string): string {
  const tape = `${path}:${source.length}`;
  trees.set(path, tape);
  return tape;
}
