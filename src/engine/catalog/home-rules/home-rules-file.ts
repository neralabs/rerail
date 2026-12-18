/**
 * Personal rules in the Rerail home (decision 0797 §4, #1608): rule files in `$RERAIL_HOME/rules/`, read as a
 * repository's `.rerail/rules/` is, and `$RERAIL_HOME/rules.json`, which says where each runs. The files are the rule;
 * the `library_rules` row is how this Rerail runs it (`home-rule-sync.ts` keeps the two in step).
 *
 * `rules.json` turns the folder on: without it `rules/` is never read, so a Rerail home that is the person's own home
 * folder (`RERAIL_HOME=$HOME`) never takes an unrelated `~/rules/` for rules.
 */
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { z } from "zod";
import { compareDeterministicStrings, stableJsonText } from "../../stable-json.js";

/** In the Rerail home: the personal rule files. */
export const HOME_RULES_FOLDER = "rules";
/** In the Rerail home: where each personal rule runs; its presence turns `rules/` on. */
export const HOME_RULES_FILE = "rules.json";
/** In the Rerail home: the database's version of a rule whose file and row both changed, for the person to compare. */
export const HOME_RULES_CONFLICTS_FOLDER = "rules-conflicts";
/** In the Rerail home: a rule file the sync removed because its row was removed (by an older Rerail), kept for the person. */
export const HOME_RULES_REMOVED_FOLDER = "rules-removed";
/** `rules.json`'s schema id. */
export const HOME_RULES_SCHEMA = "rerail.home-rules/1";

/** One rule's entry in `rules.json`. */
const homeRuleEntrySchema = z.strictObject({
  /** Repository key (`repositories.repository_key`) → folders it runs at (`""` the whole repository). */
  repositories: z.record(z.string().min(1), z.array(z.string())).default({}),
  /** The By Rerail rule this rule is an edited copy of (`library_rules.copied_from_rule_id`). */
  copiedFrom: z.string().min(1).optional(),
  /** The person chose to keep this rule personal: `rerail migrate` no longer offers to move it into a repository. */
  personal: z.literal(true).optional(),
});
export type HomeRuleEntry = z.infer<typeof homeRuleEntrySchema>;

const homeRulesFileSchema = z.strictObject({
  schema: z.literal(HOME_RULES_SCHEMA),
  rules: z.record(z.string().min(1), homeRuleEntrySchema).default({}),
});
export type HomeRulesFile = z.infer<typeof homeRulesFileSchema>;

/** What reading `rules.json` gives: none there, the file, or why it cannot be read (then nothing is synced). */
export type HomeRulesFileRead =
  | { readonly state: "absent" }
  | { readonly state: "invalid"; readonly reason: string }
  | { readonly state: "ok"; readonly file: HomeRulesFile; readonly text: string };

export function homeRulesFolder(home: string): string {
  return join(home, HOME_RULES_FOLDER);
}

export function homeRulesFilePath(home: string): string {
  return join(home, HOME_RULES_FILE);
}

/** `rules.json` in `home`, read and checked. */
export function readHomeRulesFile(home: string): HomeRulesFileRead {
  const path = homeRulesFilePath(home);
  let text: string;
  try {
    text = readFileSync(path, "utf8");
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return { state: "absent" };
    return { state: "invalid", reason: `${path} cannot be read: ${(error as Error).message}` };
  }
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch (error) {
    return { state: "invalid", reason: `${path} is not JSON: ${(error as Error).message}` };
  }
  const checked = homeRulesFileSchema.safeParse(parsed);
  if (!checked.success) {
    const issue = checked.error.issues[0];
    return { state: "invalid", reason: `${path}: ${issue === undefined ? "invalid" : `${issue.path.join(".") || "(top)"}: ${issue.message}`}` };
  }
  return { state: "ok", file: checked.data, text };
}

/** An entry with its repositories' folders sorted and unique, and repositories in key order: one text per meaning. */
export function normalEntry(entry: HomeRuleEntry): HomeRuleEntry {
  const repositories = Object.fromEntries(Object.entries(entry.repositories)
    .filter(([, folders]) => folders.length > 0)
    .sort(([left], [right]) => compareDeterministicStrings(left, right))
    .map(([key, folders]) => [key, [...new Set(folders)].sort(compareDeterministicStrings)]));
  return {
    repositories,
    ...(entry.copiedFrom === undefined ? {} : { copiedFrom: entry.copiedFrom }),
    ...(entry.personal === undefined ? {} : { personal: entry.personal }),
  };
}

/** `rules.json`'s text for `rules`, by rule id, two-space indented. */
export function homeRulesFileText(rules: Readonly<Record<string, HomeRuleEntry>>): string {
  const sorted = Object.fromEntries(Object.entries(rules)
    .sort(([left], [right]) => compareDeterministicStrings(left, right))
    .map(([id, entry]) => [id, normalEntry(entry)]));
  return `${JSON.stringify({ schema: HOME_RULES_SCHEMA, rules: sorted }, null, 2)}\n`;
}

/** The digest the sync records for "nothing there": no file, no entry, no row. */
export const ABSENT = "absent";

export function digestOf(value: unknown): string {
  const text = stableJsonText(value);
  if (text === undefined) throw new TypeError("digest of a value that is not JSON");
  return `sha256:${createHash("sha256").update(text).digest("hex")}`;
}

/** The digest of a rule file's text with the text of each file it includes (null for one not there). */
export function textDigest(text: string | undefined, helpers: Readonly<Record<string, string | null>>): string {
  if (text === undefined) return ABSENT;
  return digestOf({ text: text.replace(/\r\n/gu, "\n"), helpers });
}

/**
 * The digest of what an entry says about running the rule on this machine: the repositories it knows (`known`) with
 * their folders, and the rule it copies. A repository this machine has not recorded is left out, so recording it later
 * reads as a change of the file; `personal` is a choice about migrating, not about the rule, and is left out too.
 */
export function entryDigest(entry: HomeRuleEntry | undefined, known: ReadonlySet<string>): string {
  if (entry === undefined) return ABSENT;
  const normal = normalEntry(entry);
  const repositories = Object.fromEntries(Object.entries(normal.repositories).filter(([key]) => known.has(key)));
  return digestOf({ repositories, copiedFrom: normal.copiedFrom ?? null });
}
