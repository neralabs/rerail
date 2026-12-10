export function parseEnvLines(input: string[]): Record<string, string> {
  const out: Record<string, string> = {};
  for (const line of input) {
    const trimmed = line.trim();
    if (trimmed.length === 0) continue;
    if (trimmed.startsWith("#")) continue;
    const eq = trimmed.indexOf("=");
    if (eq < 0) throw new Error(`bad line ${trimmed}`);
    const key = trimmed.slice(0, eq).trim();
    const value = trimmed.slice(eq + 1).trim();
    if (value.length === 0) continue;
    if (key in out) throw new Error(`duplicate ${key}`);
    out[key] = value;
  }
  return out;
}

export function parsePropertiesLines(lines: string[]): Record<string, string> {
  const result: Record<string, string> = {};
  for (const raw of lines) {
    const entry = raw.trim();
    if (entry.length === 0) continue;
    if (entry.startsWith("#")) continue;
    const sep = entry.indexOf("=");
    if (sep < 0) throw new Error(`bad line ${entry}`);
    const name = entry.slice(0, sep).trim();
    const val = entry.slice(sep + 1).trim();
    if (val.length === 0) continue;
    if (name in result) throw new Error(`duplicate ${name}`);
    result[name] = val;
  }
  return result;
}
