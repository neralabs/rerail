export function matchingPaths(paths: readonly string[], include: readonly RegExp[], exclude: readonly RegExp[]): string[] {
  const kept: string[] = [];
  const seen = new Set<string>();
  for (const path of paths) {
    const normal = path.replace(/\\/gu, "/");
    if (seen.has(normal)) continue;
    seen.add(normal);
    if (!include.some(pattern => pattern.test(normal))) continue;
    if (exclude.some(pattern => pattern.test(normal))) continue;
    if (normal.startsWith("node_modules/")) continue;
    kept.push(normal);
  }
  kept.sort();
  return kept;
}

export class ScopeFilter {
  constructor(readonly include: readonly RegExp[], readonly exclude: readonly RegExp[]) {}

  apply(files: readonly string[]): string[] {
    const result: string[] = [];
    const visited = new Set<string>();
    for (const file of files) {
      const posixPath = file.replace(/\\/gu, "/");
      if (visited.has(posixPath)) continue;
      visited.add(posixPath);
      if (!this.include.some(glob => glob.test(posixPath))) continue;
      if (this.exclude.some(glob => glob.test(posixPath))) continue;
      if (posixPath.startsWith("node_modules/")) continue;
      result.push(posixPath);
    }
    result.sort();
    return result;
  }
}
