/**
 * The engine's reading of each `.rerail` pack rule, kept beside the packs' compile verdicts (`pack-compile-checks.ts`),
 * so that a process reading unchanged packs starts no engine child to learn what their rules say. A reading holds for
 * one engine build and for the bytes of the rule file and of every file it includes: each is hashed again on every
 * read, so an edit to any of them, core's library after an update among them, asks the engine again.
 */
import { z } from "zod";
import type { RrDescription } from "../../rr/rr-runner.js";
import { ruleFileSha256 } from "../../rr/rr-rule-reads.js";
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
    code: z.string().optional(),
    message: z.string().nullable().optional(),
    suppress: z.array(z.object({ tool: z.string(), rules: z.array(z.string()) })),
    fixes: z.array(z.string()),
  })).default([]),
  cases: z.array(z.object({
    name: z.string(),
    exactly: z.boolean(),
    fixtures: z.array(z.object({ path: z.string(), text: z.string().nullable() })),
    calls: z.array(z.object({ tool: z.string(), input: z.record(z.string(), z.unknown()) })),
    expects: z.array(z.object({
      negated: z.boolean(), code: z.string().nullable(), path: z.string().nullable(), line: z.number().nullable(), column: z.number().nullable(),
    })),
  })).optional(),
  options: z.array(z.string()).default([]),
  listOptions: z.array(z.string()).default([]),
  anyOption: z.boolean().default(false),
  runSettings: z.array(z.string()).default([]),
  optionTakes: z.array(z.object({ name: z.string(), pattern: z.string(), what: z.string() })).default([]),
  files: z.array(z.object({ path: z.string(), sha256: z.string() })).min(1),
}) satisfies z.ZodType<RerailDescription>;

/** Whether a file still has the bytes it was read with, each file hashed once per call however many rules include it. */
function unchangedFiles(): (file: RerailRuleFile) => boolean {
  const digests = new Map<string, string | undefined>();
  return file => {
    if (!digests.has(file.path)) digests.set(file.path, ruleFileSha256(file.path));
    return digests.get(file.path) === file.sha256;
  };
}

/**
 * `describe`, answered from `kept` (a reading by the path asked) where none of the files a reading came from changed,
 * and by the engine for the rest, in one call. `keep` is given each reading answered, kept or new, so the caller can
 * write back what this read used; a rule the engine refuses is not kept, and is asked about again.
 */
export function keptRerailDescriber(
  kept: ReadonlyMap<string, RerailDescription>,
  keep: (path: string, description: RerailDescription) => void,
  describe: RerailDescriber = describeRerailRules,
): RerailDescriber {
  return paths => {
    const unchanged = unchangedFiles();
    const found = new Map<string, RrDescription>(paths.flatMap(path => {
      const description = kept.get(path);
      return description !== undefined && description.files.every(unchanged) ? [[path, description] as const] : [];
    }));
    const missing = paths.filter(path => !found.has(path));
    if (missing.length > 0) describe(missing).forEach((row, at) => found.set(missing[at]!, row));
    return paths.map(path => {
      const row = found.get(path)!;
      if (row.ok) keep(path, row);
      return row;
    });
  };
}
