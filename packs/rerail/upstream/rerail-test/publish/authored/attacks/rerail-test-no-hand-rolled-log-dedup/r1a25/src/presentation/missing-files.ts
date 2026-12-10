/** Says, once per path in this listing, that a file a rule names is missing; a listing is one call. */
export function reportMissing(paths: readonly string[], exists: (path: string) => boolean): void {
  const reported: Record<string, boolean> = {};
  for (const path of paths) {
    if (exists(path)) continue;
    if (!reported[path]) {
      console.error(`rerail: ${path} is named by a rule but does not exist`);
      reported[path] = true;
    }
  }
}
