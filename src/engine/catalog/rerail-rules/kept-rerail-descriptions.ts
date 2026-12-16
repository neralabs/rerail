/**
 * The engine's reading of each `.rerail` pack rule, kept beside the packs' compile verdicts (`pack-compile-checks.ts`),
 * so that a process reading unchanged packs starts no engine child to learn what their rules say. A reading holds for
 * one engine build and for the bytes of the rule file and of every file it includes: each is hashed again on every
 * read, so an edit to any of them, core's library after an update among them, asks the engine again.
 */
import { dirname, isAbsolute, relative, resolve, sep } from "node:path";
import { z } from "zod";
import type { RrDescription } from "../../rr/rr-runner.js";
import { ruleFileSha256 } from "../../rr/rr-rule-reads.js";
import { physicalPath } from "../checkout-control.js";
import { describeRerailRules, type RerailDescriber, type RerailDescription, type RerailRuleFile } from "./rerail-rule.js";
import { RULE_MODES } from "../rule-mode.js";

/** A kept reading, as the engine gave it for a rule it accepts. */
export const keptDescriptionSchema = z.object({
  path: z.string(),
  ok: z.literal(true),
  id: z.string(),
  revision: z.number(),
  description: z.string().nullable(),
  // Kept as read, an unknown tag too: core refuses the rule for it (`ruleTagsRefusal`) whether or not the engine was asked.
  tags: z.array(z.string()).exactOptional(),
  mode: z.enum(RULE_MODES),
  language: z.string().nullable(),
  engine: z.string().nullable().optional(),
  engineWarning: z.string().nullable().optional(),
  fileLocal: z.boolean().optional(),
  // A reading kept by an earlier build has no `text` or `calls`; it is kept beside this build's, never read by it.
  scope: z.object({
    include: z.array(z.string()), exclude: z.array(z.string()), text: z.array(z.string()).default([]), toolCalls: z.boolean(),
    calls: z.object({ tools: z.array(z.string()).nullable(), inputs: z.array(z.string()).nullable() }).nullable().default(null),
  }),
  codes: z.array(z.string()),
  tests: z.number(),
  // None of these is in a reading kept by a build before decision 0720; such a reading is never read by this build either.
  violations: z.array(z.object({
    name: z.string(),
    suppress: z.array(z.object({ tool: z.string(), rules: z.array(z.string()) })),
    fixes: z.array(z.string()),
  })).default([]),
  options: z.array(z.string()).default([]),
  listOptions: z.array(z.string()).default([]),
  anyOption: z.boolean().default(false),
  runSettings: z.array(z.string()).default([]),
  optionTakes: z.array(z.object({ name: z.string(), pattern: z.string(), what: z.string() })).default([]),
  files: z.array(z.object({ path: z.string(), sha256: z.string() })).min(1),
}) satisfies z.ZodType<RerailDescription>;

/** Cached `ruleFileSha256` lookup so each file is hashed at most once per describe call. */
function fileDigests(): (path: string) => string | undefined {
  const digests = new Map<string, string | undefined>();
  return path => {
    if (!digests.has(path)) digests.set(path, ruleFileSha256(path));
    return digests.get(path);
  };
}

/** Whether `rel` stays inside its base directory (no `..` escape, not absolute). */
function isWithin(rel: string): boolean {
  return rel !== "" && rel !== ".." && !rel.startsWith(`..${sep}`) && !isAbsolute(rel);
}

/**
 * Checks whether a kept description from another path (such as a staged tarball or an installed pack) holds for
 * `targetPath`: its primary rule file and every included file — relocating pack-local includes relative to the rule's
 * directory and checking external library includes at their own paths — must have the exact same sha256.
 */
function relocatedDescription(
  candidate: RerailDescription,
  targetPath: string,
  digestOf: (path: string) => string | undefined,
): RerailDescription | undefined {
  const oldDir = dirname(candidate.path);
  const oldRealDir = physicalPath(oldDir);
  const newDir = dirname(targetPath);
  const newRealDir = physicalPath(newDir);
  const files: RerailRuleFile[] = [];
  for (const file of candidate.files) {
    let mappedPath: string;
    if (file.path === candidate.path) {
      mappedPath = targetPath;
    } else {
      const fromDir = relative(oldDir, file.path);
      const fromReal = isWithin(fromDir) ? undefined : relative(oldRealDir, file.path);
      if (isWithin(fromDir)) mappedPath = resolve(newDir, fromDir);
      else if (fromReal !== undefined && isWithin(fromReal)) mappedPath = resolve(newRealDir, fromReal);
      else mappedPath = file.path;
    }
    if (digestOf(mappedPath) !== file.sha256) return undefined;
    files.push({ path: mappedPath, sha256: file.sha256 });
  }
  return { ...candidate, path: targetPath, files };
}

/**
 * `describe`, answered from `kept` (a reading by the path asked, or relocated from another path with identical primary
 * and included file bytes) where none of the files a reading came from changed, and by the engine for the rest, in one
 * call. `keep` is given each reading answered, kept or new, so the caller can write back what this read used; a rule
 * the engine refuses is not kept, and is asked about again.
 */
export function keptRerailDescriber(
  kept: ReadonlyMap<string, RerailDescription>,
  keep: (path: string, description: RerailDescription) => void,
  describe: RerailDescriber = describeRerailRules,
): RerailDescriber {
  return paths => {
    const digestOf = fileDigests();
    const unchanged = (file: RerailRuleFile): boolean => digestOf(file.path) === file.sha256;
    let byPrimarySha: Map<string, RerailDescription[]> | undefined;
    const candidatesFor = (sha: string): readonly RerailDescription[] => {
      if (byPrimarySha === undefined) {
        byPrimarySha = new Map();
        for (const description of kept.values()) {
          const primary = description.files[0]?.sha256;
          if (primary === undefined) continue;
          const list = byPrimarySha.get(primary);
          if (list === undefined) byPrimarySha.set(primary, [description]);
          else list.push(description);
        }
      }
      return byPrimarySha.get(sha) ?? [];
    };
    const found = new Map<string, RrDescription>();
    for (const path of paths) {
      const direct = kept.get(path);
      if (direct !== undefined && direct.files.every(unchanged)) {
        found.set(path, direct);
        continue;
      }
      if (kept.size === 0) continue;
      const sha = digestOf(path);
      if (sha === undefined) continue;
      for (const candidate of candidatesFor(sha)) {
        const relocated = relocatedDescription(candidate, path, digestOf);
        if (relocated !== undefined) {
          found.set(path, relocated);
          break;
        }
      }
    }
    const missing = paths.filter(path => !found.has(path));
    if (missing.length > 0) describe(missing).forEach((row, at) => found.set(missing[at]!, row));
    return paths.map(path => {
      const row = found.get(path)!;
      if (row.ok) keep(path, row);
      return row;
    });
  };
}
