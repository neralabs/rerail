import { z } from "zod";
import { MIGRATION_NOTICE_ORDER } from "../engine/migration/pending-migrations.js";
import { RULE_MODES } from "../engine/catalog/rule-mode.js";
import { RULE_PACK_CATEGORIES, RULE_RISKS, ruleDimensionsSchema } from "../engine/catalog/rule-packs.js";
import { RULE_TAGS } from "../engine/catalog/rule-schema.js";
import { RULE_KINDS } from "../engine/storage/schema.js";
import { inactiveRuleSchema } from "./repository-contracts.js";

const packLanguagesSchema = z.array(z.string())
  .describe("The languages the pack is for, by their ids in the language registry (languages/*.json), the one it is filed under first. When its pack.json does not say (a pack from before the field, a folder of rules without pack.json), the languages its rules read, as each rule's languages on GET /api/repository/rules; empty for a pack whose rules read none.");

const ruleExampleSchema = z.object({
  path: z.string().optional(),
  text: z.string(),
  with: z.array(z.object({ path: z.string(), text: z.string() }).strict()).optional()
    .describe("For a rule written in .rerail that reads across files: the other files of the example's repository."),
}).strict();

export const rulePackSchema = z.object({
  id: z.string(),
  name: z.string(),
  version: z.string().nullable().describe("The installed version of the pack's npm package."),
  packageName: z.string().nullable()
    .describe("The pack's npm package: @neralabs/rerail-pack-<id> for Rerail's own, else a third party's rerail-pack-<id> or @<scope>/rerail-pack-<id>; null for a pack directory without one."),
  publisher: z.string()
    .describe("Who publishes the pack: rerail for Rerail's own; else the npm scope (@acme), or the package name when it has no scope. Rerail has not reviewed a third party's pack."),
  installedFrom: z.enum(["folder", "tarball"]).optional()
    .describe("Set when the pack was installed from a folder or a tarball on this computer (rerail packs add <folder>), not from the npm registry: its package.json names it, and no one published it."),
  repositoryPath: z.string().optional()
    .describe("Set for a pack the repository keeps and lists in its .rerail configuration, .rerail/rerail.json or .rerail/packs.json (a custom pack), with a checkout: the path the file's entry gives, relative to the repository's root (api/.rerail), whether the folder has its own pack.json or not. Absent for every other pack, a published pack the file lists by id included."),
  category: z.enum(RULE_PACK_CATEGORIES),
  languages: packLanguagesSchema,
  covers: z.string(),
  reason: z.string().describe("The pack's own summary of what makes it fit; the reason for a repository comes from the recommendations."),
  honourSuppressionComments: z.boolean().describe("Whether the pack's rules honour their linters' suppression comments (# noqa, eslint-disable)."),
  rules: z.array(z.object({
    id: z.string(),
    kind: z.enum(RULE_KINDS).describe("A code rule checks source files; a conversation rule watches the coding agent's tool calls."),
    title: z.string(),
    group: z.string().describe("The group the rule is filed under inside its pack, e.g. Complexity or api."),
    mode: z.enum(RULE_MODES).describe("The rule mode the pack starts it in."),
    on: z.boolean().describe("Whether the pack starts the rule on."),
    heldOff: z.string().optional().describe("Why a reviewer holds the rule off though upstream turns it on; set-up never turns it on from the repository's lint config."),
    examples: z.object({ caught: ruleExampleSchema, passes: ruleExampleSchema }).strict().optional()
      .describe("One example the rule catches and one it lets pass, where the pack has them."),
    dimensions: ruleDimensionsSchema.optional()
      .describe("Where the pack gives them: what goes wrong when the rule is broken (risk), where its code lives (layer), the worst realistic outcome (severity), and the hazard id packs share when they catch the same thing in different stacks."),
    tags: z.array(z.enum(RULE_TAGS)).optional()
      .describe("The topics a person looks for the rule by, from Rerail's fixed list, where its pack or its document gives them."),
    inactive: inactiveRuleSchema.optional(),
  }).strict()),
}).strict();

export const skippedRulePackSchema = z.object({
  path: z.string().describe("The installed pack's directory."),
  packageName: z.string().nullable(),
  version: z.string().nullable(),
  reason: z.string().describe("Why the pack was left out, e.g. a core range that excludes this Rerail, or a rule the engine rejects."),
  beingRead: z.literal(true).optional()
    .describe("Set when it is left out only while Rerail reads a .rerail rule file of it: nothing is wrong with it, and it loads once that read is done (seconds)."),
}).strict();

export const rulePackListSchema = z.object({
  packs: z.array(rulePackSchema),
  skipped: z.array(skippedRulePackSchema).describe("Installed packs left out because they failed a check; the others load."),
});

export const publishedRulePacksSchema = z.object({
  repositoryKey: z.string(),
  checkoutPath: z.string().describe("The checkout the packs were matched against, as for the recommendations."),
  readAt: z.number().int().nullable().describe("When npm listed the packs (epoch ms); null when they could not be read."),
  unread: z.string().optional().describe("Why the published packs could not be read, for example npm could not reach its registry; set exactly when readAt is null."),
  packs: z.array(z.object({
    id: z.string(),
    name: z.string(),
    category: z.enum(RULE_PACK_CATEGORIES),
    languages: packLanguagesSchema,
    covers: z.string(),
    publisher: z.string().describe("As for an installed pack: rerail for Rerail's own, else the npm scope or package name."),
    packageName: z.string(),
    version: z.string().describe("The version offered: npm's under the update channel's tag, or the installed one where it stands in (npm cannot give the pack, or the one installed is newer)."),
    ruleCount: z.number().int().positive().describe("The rules on once the pack is added."),
    risks: z.partialRecord(z.enum(RULE_RISKS), z.number().int().positive())
      .describe("How many of the rules on once the pack is added guard against each risk (their dimensions), by risk; a risk none of them has is left out, and a pack whose rules give no dimensions has {}."),
    installedVersion: z.string().nullable().describe("The version of this package this Rerail loads now; null when it is not installed."),
    reason: z.string().optional().describe("Why the pack is suggested for the checkout; absent when it does not fit it."),
    folder: z.string().optional().describe("Folder to add the pack in, as for the recommendations; absent when it does not fit."),
  }).strict()),
});

export const pendingMigrationsSchema = z.object({
  repositoryKey: z.string(),
  checkoutPath: z.string().describe("The checkout looked at: the target's, else the main checkout on disk, else the most recently seen."),
  pending: z.array(z.object({
    step: z.enum(MIGRATION_NOTICE_ORDER).describe("The source-migration step, or installed-packs for the global first-use pack refresh; --only excludes that refresh."),
    scope: z.enum(["machine", "repository"]).describe("machine: this computer's Rerail home and database, applied by rerail migrate --apply; repository: the checkout's files the team commits, applied with --repository-files once everyone who scans the repository runs this Rerail."),
    summary: z.string().describe("What the step has to do, in one line."),
  }).strict()),
  command: z.string().describe("The command that shows the plan, run in the checkout: rerail migrate."),
}).strict();

export const rulePackRecommendationsSchema = z.object({
  repositoryKey: z.string(),
  checkoutPath: z.string().describe("The checkout that was scanned: the target's, else the main checkout on disk, else the most recently seen."),
  recommendations: z.array(z.object({
    packId: z.string(),
    ruleCount: z.number().int().positive(),
    reason: z.string(),
    folder: z.string().describe("Folder to add the pack in, relative to the repository root; \"\" is the whole repository."),
  }).strict()),
});
