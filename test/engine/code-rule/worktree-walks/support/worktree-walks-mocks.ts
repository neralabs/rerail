/**
 * Shared Vitest mock state and factories for `test/engine/code-rule/worktree-walks/worktree-walks*.test.ts`.
 *
 * Kept free of runtime imports of the mocked modules (`node:fs/promises`, `walk-read-buffers.js`, `git.js`) so each
 * test file's hoisted `vi.mock(...)` factory can import this module without circular mock dependencies.
 */
import type * as FileSystem from "node:fs/promises";
import { resolve } from "node:path";
import type * as WalkReads from "../../../../../src/engine/code-rule/walk-read-buffers.js";
import type * as Git from "../../../../../src/engine/git.js";

/**
 * How many times a walk read each file whole (`WalkReadBuffers.lend`), by the path it was read at; each path `lstat` was
 * asked about; the listings held back until a test lets them go, by folder; the openings held back the same way, by
 * file; how many times Git listed each checkout's changed files, and read blobs there; what runs just before and just
 * after the next such listing of a checkout, by checkout; the files whose next opening fails as one another process
 * holds does; the folders whose next listing, or every listing until a test clears them, is denied; the bytes of text a
 * read kept of each file (`LentBytes.text`), by the path it was read at.
 */
export const counted = {
  reads: new Map<string, number>(),
  texts: new Map<string, number>(),
  stats: [] as string[],
  held: new Map<string, () => Promise<void>>(),
  heldOpenings: new Map<string, () => Promise<void>>(),
  listings: new Map<string, number>(),
  blobReads: new Map<string, number>(),
  aroundListing: new Map<string, { readonly before: () => void; readonly after: () => void }>(),
  busy: new Set<string>(),
  denied: new Set<string>(),
  unreadable: new Set<string>(),
  heads: 0,
};

export function mockWalkReadBuffers(actual: typeof WalkReads): typeof WalkReads {
  class CountedReadBuffers extends actual.WalkReadBuffers {
    override async lend<T>(absolute: string, size: number, use: (read: WalkReads.LentBytes) => Promise<T>): Promise<T> {
      counted.reads.set(absolute, (counted.reads.get(absolute) ?? 0) + 1);
      return await super.lend(absolute, size, async read => await use({
        bytes: read.bytes,
        text: () => {
          const text = read.text();
          counted.texts.set(absolute, (counted.texts.get(absolute) ?? 0) + Buffer.byteLength(text));
          return text;
        },
      }));
    }
  }
  return { ...actual, WalkReadBuffers: CountedReadBuffers };
}

export function mockFsPromises(actual: typeof FileSystem) {
  return {
    ...actual,
    open: async (...args: Parameters<typeof actual.open>) => {
      if (counted.busy.delete(String(args[0]))) throw Object.assign(new Error("EBUSY: resource busy or locked, open"), { code: "EBUSY" });
      const hold = counted.heldOpenings.get(String(args[0]));
      counted.heldOpenings.delete(String(args[0]));
      await hold?.();
      return await actual.open(...args);
    },
    lstat: async (...args: Parameters<typeof actual.lstat>) => {
      counted.stats.push(String(args[0]));
      return await actual.lstat(...args);
    },
    opendir: async (...args: Parameters<typeof actual.opendir>) => {
      // Named as the walk names the folder, whatever separators it writes on Windows.
      const named = (folder: string): boolean => resolve(folder) === resolve(String(args[0]));
      const denied = [...counted.denied].find(named);
      if ((denied !== undefined && counted.denied.delete(denied)) || [...counted.unreadable].some(named)) {
        throw Object.assign(new Error("EACCES: permission denied, opendir"), { code: "EACCES" });
      }
      const hold = counted.held.get(String(args[0]));
      counted.held.delete(String(args[0]));
      await hold?.();
      return await actual.opendir(...args);
    },
  };
}

export function mockGit(actual: typeof Git): typeof Git {
  return {
    ...actual,
    gitFirstSightListing: async (...args: Parameters<typeof actual.gitFirstSightListing>) => {
      counted.listings.set(args[0], (counted.listings.get(args[0]) ?? 0) + 1);
      const around = counted.aroundListing.get(args[0]);
      counted.aroundListing.delete(args[0]);
      around?.before();
      const listing = await actual.gitFirstSightListing(...args);
      around?.after();
      return listing;
    },
    readGitBlobGroups: async (...args: Parameters<typeof actual.readGitBlobGroups>) => {
      counted.blobReads.set(args[0], (counted.blobReads.get(args[0]) ?? 0) + 1);
      await actual.readGitBlobGroups(...args);
    },
    // Each question of `HEAD` that starts Git: `gitHead`, or a `rev-parse` naming `HEAD`.
    gitHead: async (...args: Parameters<typeof actual.gitHead>) => {
      counted.heads += 1;
      return await actual.gitHead(...args);
    },
    runGitAsync: async (...args: Parameters<typeof actual.runGitAsync>) => {
      if (args[1].includes("rev-parse") && args[1].includes("HEAD")) counted.heads += 1;
      return await actual.runGitAsync(...args);
    },
  };
}
