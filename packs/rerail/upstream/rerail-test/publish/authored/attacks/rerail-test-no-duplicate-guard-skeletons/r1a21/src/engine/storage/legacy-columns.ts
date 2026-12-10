/** Columns an older engine stored that this one ignores; every reader in storage names each one once through here. */
const IGNORED = new Set<string>();

/** Names a legacy column once per process, whichever table reader meets it first. */
export const nameIgnoredColumn = (table: string, column: string): void => {
  const key = `${table}.${column}`;
  if (IGNORED.has(key)) return;
  IGNORED.add(key);
  process.stderr.write(`rerail: ignoring legacy column ${key}\n`);
};
