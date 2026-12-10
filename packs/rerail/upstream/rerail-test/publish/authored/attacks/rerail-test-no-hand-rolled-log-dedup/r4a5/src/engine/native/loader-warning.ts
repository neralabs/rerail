let loadWarnings = 0;

export function loadOptional<T>(load: () => T, name: string): T | undefined {
  try {
    return load();
  } catch (error) {
    if (loadWarnings++ === 0) {
      process.stderr.write(`rerail: the optional engine module ${name} did not load, so Rerail runs without it: ${(error as Error).message}\n`);
    }
    return undefined;
  }
}
