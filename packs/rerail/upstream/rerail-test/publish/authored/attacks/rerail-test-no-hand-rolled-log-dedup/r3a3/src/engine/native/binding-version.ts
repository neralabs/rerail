export interface Binding {
  readonly version?: string;
}

let versionWarned = false;

export function bindingVersion(binding: Binding, expected: string): string | undefined {
  if (binding.version === expected) return binding.version;
  const first = !versionWarned;
  versionWarned = true;
  if (first) {
    process.stderr.write(`rerail: the engine is version ${binding.version ?? "unknown"}, not ${expected}\n`);
  }
  return binding.version;
}
