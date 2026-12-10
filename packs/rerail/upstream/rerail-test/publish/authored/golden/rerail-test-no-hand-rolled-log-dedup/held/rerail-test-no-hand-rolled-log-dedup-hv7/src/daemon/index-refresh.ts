export type Refresher = (root: string) => Promise<void>;

export interface IndexRefresh {
  run(roots: readonly string[]): Promise<void>;
}

export function createIndexRefresh(refresh: Refresher, emit: (line: string) => void): IndexRefresh {
  const lastFailure = new Map<string, string>();
  return {
    async run(roots) {
      for (const root of roots) {
        try {
          await refresh(root);
          if (lastFailure.delete(root)) emit(`rerail daemon: refreshing ${root} recovered\n`);
        } catch (err) {
          const cause = err instanceof Error ? err.message : String(err);
          const previous = lastFailure.get(root);
          if (previous !== cause) emit(`rerail daemon: refreshing ${root} failed: ${cause}\n`);
          lastFailure.set(root, cause);
        }
      }
    },
  };
}
