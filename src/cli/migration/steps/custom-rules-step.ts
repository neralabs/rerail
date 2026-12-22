/**
 * `rerail migrate`'s custom-rules step: a rule an earlier Rerail kept in this computer's database (`library_rules`) and
 * ran in the repository `rerail migrate` runs in is either the team's, to move into that checkout's `.rerail/rules/`
 * (decision 0797 §3, through the code `rerail rules move` moves rules with), or the person's own, kept in the Rerail
 * home's `rules/` (the `personal-rules` step before this one writes it there). The data cannot tell the two apart, so
 * the step asks (`team:<rule id>`, answered `team` or `personal`) and never guesses: unanswered, nothing is written into
 * the repository and the rule stays personal. `personal` is recorded in `rules.json` so it is not asked again.
 *
 * What is never the team's: an edited copy of a By Rerail rule, a rule switched off in the repository (a file cannot say
 * off yet, 0800 §8), and a row this Rerail cannot read. They stay personal, reported with why.
 */
import { existsSync } from "node:fs";
import { join } from "node:path";
import { homeRulesFilePath, homeRulesFileText, readHomeRulesFile, type HomeRuleEntry } from "../../../engine/catalog/home-rules/home-rules-file.js";
import { withHomeRulesLock } from "../../../engine/catalog/home-rules/home-rule-sync.js";
import {
  findMovableLibraryRules,
  migrateLibraryRulesToCheckout,
  type MigrationWriteResult,
  type RepositoryMigrationPlan,
} from "../../../engine/catalog/migration/rule-migration.js";
import { lookupCheckout } from "../../../engine/catalog/repository-registry.js";
import { loadRuleCatalog } from "../../../engine/catalog/rule-catalog.js";
import { checkRepositoryManifest, REPOSITORY_MANIFEST_FILE } from "../../../engine/catalog/repository-rules/repository-manifest.js";
import { WORKTREE_RULES_FOLDER } from "../../../engine/catalog/worktree-pack.js";
import { openRerailDatabase, RERAIL_DATABASE_FILE } from "../../../engine/storage/database.js";
import {
  plannedWrite,
  type MigrationItem,
  type MigrationQuestion,
  type PlannedFile,
  type StepPlan,
  type UpgradeContext,
  type UpgradeStep,
} from "../../../engine/migration/upgrade-migration.js";

const NOTHING: StepPlan = { pending: false, lines: [], files: [], database: false, items: [], questions: [] };

/** The question that asks where one rule goes, and its answers. */
const questionId = (ruleId: string): string => `team:${ruleId}`;
const TEAM = "team";
const PERSONAL = "personal";

/** What the step decided for the repository at `root`: the items, the moves (rule ids) and the rules kept personal by answer. */
interface CustomRulesDecision {
  readonly displayName: string;
  readonly items: MigrationItem[];
  readonly questions: MigrationQuestion[];
  readonly team: string[];
  readonly personal: string[];
  readonly dryRun: MigrationWriteResult | undefined;
}

/** `rules.json`'s entries, or none where it is absent or cannot be read (the personal-rules step reports that). */
function homeEntries(home: string): Record<string, HomeRuleEntry> {
  const read = readHomeRulesFile(home);
  return read.state === "ok" ? { ...read.file.rules } : {};
}

async function decide(context: UpgradeContext, root: string): Promise<CustomRulesDecision | undefined> {
  const path = join(context.home, RERAIL_DATABASE_FILE);
  if (!existsSync(path)) return undefined;
  const db = openRerailDatabase(path, { readonly: true });
  try {
    const checkout = lookupCheckout(db, root);
    if (checkout === undefined) return undefined;
    const installed = loadRuleCatalog(context.home, context.coreVersion);
    const [plan]: RepositoryMigrationPlan[] = await findMovableLibraryRules(db, installed, { repositoryKey: checkout.repositoryKey });
    if (plan === undefined) return undefined;
    const entries = homeEntries(context.home);
    const items: MigrationItem[] = plan.skipped.map(rule => ({
      kind: "rule",
      id: rule.ruleId,
      outcome: "keep",
      from: "database",
      to: "home",
      reason: `It stays a personal rule: ${rule.detail}`,
    }));
    const questions: MigrationQuestion[] = [];
    const team: string[] = [];
    const personal: string[] = [];
    const candidates = plan.movable.map(rule => rule.ruleId);
    const dryRun = candidates.length === 0
      ? undefined
      : await migrateLibraryRulesToCheckout(db, installed, { repositoryKey: checkout.repositoryKey, checkoutPath: root, ruleIds: candidates, dryRun: true });
    for (const rule of plan.movable) {
      const id = rule.ruleId;
      const present = dryRun?.alreadyInRepo.find(entry => entry.ruleId === id);
      const failed = dryRun?.failed.find(entry => entry.ruleId === id);
      const planned = dryRun?.written.find(entry => entry.ruleId === id);
      if (present !== undefined) {
        items.push({
          kind: "rule",
          id,
          outcome: "keep",
          from: "database",
          ...(present.relativePath === undefined ? {} : { to: present.relativePath }),
          reason: present.differs === true
            ? `${present.relativePath ?? WORKTREE_RULES_FOLDER} holds this rule with other text: the repository's rule runs here, not the database's copy, which stays a personal rule elsewhere.`
            : `${present.relativePath ?? WORKTREE_RULES_FOLDER} holds it already; the database's copy is retired once it is on the default branch.`,
        });
        continue;
      }
      if (failed !== undefined) {
        items.push({ kind: "rule", id, outcome: "refuse", from: "database", reason: failed.reason, fix: "Mend what the reason names, then run rerail migrate again; until then it stays a personal rule." });
        continue;
      }
      if (entries[id]?.personal === true) {
        items.push({ kind: "rule", id, outcome: "keep", from: "database", to: "home", reason: "You chose to keep it a personal rule (rules.json says personal)." });
        continue;
      }
      const answer = context.answers.get(questionId(id));
      if (answer === TEAM && planned !== undefined) {
        team.push(id);
        items.push({
          kind: "rule",
          id,
          outcome: "move",
          from: "database",
          to: planned.relativePath,
          ...(planned.warnings.length === 0 ? {} : { reason: planned.warnings.join(" ") }),
        });
      } else if (answer === PERSONAL) {
        personal.push(id);
        items.push({ kind: "rule", id, outcome: "keep", from: "database", to: "home", reason: "You chose to keep it a personal rule; rules.json records it, so it is not asked again." });
      } else {
        questions.push({
          id: questionId(id),
          prompt: `Rule ${id} (${rule.title}) runs in ${plan.displayName} from this computer's database. Move it into ${WORKTREE_RULES_FOLDER}/ for the whole team (team), or keep it yours alone in the Rerail home's rules/ (personal)?`,
          choices: [TEAM, PERSONAL],
        });
        items.push({
          kind: "rule",
          id,
          outcome: "keep",
          from: "database",
          to: "home",
          reason: `Unanswered, it stays a personal rule and nothing is written into the repository${answer === undefined ? "" : ` (the answer "${answer}" is neither team nor personal)`}.`,
          fix: `rerail migrate --repository-files --choose ${questionId(id)}=team (or =personal)`,
        });
      }
    }
    return { displayName: plan.displayName, items, questions, team, personal, dryRun };
  } finally {
    db.$client.close();
  }
}

/** `rules.json` with each of `ids` marked personal, or undefined where nothing changes. */
function personalFileText(home: string, ids: readonly string[]): string | undefined {
  if (ids.length === 0) return undefined;
  const entries = homeEntries(home);
  for (const id of ids) entries[id] = { ...entries[id] ?? { repositories: {} }, personal: true };
  return homeRulesFileText(entries);
}

export const customRulesStep: UpgradeStep = {
  id: "custom-rules",
  title: `Custom rules kept in this computer's database: into ${WORKTREE_RULES_FOLDER}/ (team) or kept personal`,
  scope: "repository",
  async plan(context) {
    const root = context.repository;
    if (root === undefined) return NOTHING;
    const decided = await decide(context, root);
    if (decided === undefined) return NOTHING;
    if (decided.team.length > 0 || decided.questions.length > 0) {
      const gate = checkRepositoryManifest(root, context.coreVersion);
      if (!gate.ok) return {
        ...NOTHING,
        lines: [`Team rules cannot move while ${REPOSITORY_MANIFEST_FILE} is refused: ${gate.reason}`],
        items: [{ kind: "file", id: REPOSITORY_MANIFEST_FILE, outcome: "refuse", from: gate.path, reason: gate.reason, fix: `Fix ${REPOSITORY_MANIFEST_FILE}, then run rerail migrate again; every database rule is preserved.` }],
      };
    }
    const files: PlannedFile[] = [];
    for (const rule of decided.dryRun?.written.filter(entry => decided.team.includes(entry.ruleId)) ?? []) {
      for (const file of rule.files) {
        const planned = plannedWrite(file.path, file.text, file.path.slice(root.length + 1));
        if (planned !== undefined) files.push(planned);
      }
    }
    const personalText = personalFileText(context.home, decided.personal);
    const personalFile = personalText === undefined ? undefined : plannedWrite(homeRulesFilePath(context.home), personalText, "rules.json");
    if (personalFile !== undefined) files.push(personalFile);
    const lines = [
      ...(decided.team.length === 0 ? [] : [`Writes ${decided.team.length === 1 ? "1 rule" : `${decided.team.length} rules`} into ${WORKTREE_RULES_FOLDER}/ of ${decided.displayName}, uncommitted: commit them for the team. The database keeps its copy until the files are on the default branch.`]),
      ...(decided.questions.length === 0 ? [] : [`${decided.questions.length === 1 ? "1 rule needs" : `${decided.questions.length} rules need`} your choice, team or personal; unanswered, they stay personal.`]),
    ];
    return { pending: files.length > 0 || decided.questions.length > 0, lines, files, database: false, items: decided.items, questions: decided.questions };
  },
  async apply(context) {
    const root = context.repository!;
    const decided = await decide(context, root);
    if (decided === undefined) return { lines: [], items: [] };
    const items = [...decided.items];
    if (decided.personal.length > 0) {
      await withHomeRulesLock(context.home, async () => {
        const text = personalFileText(context.home, decided.personal);
        if (text !== undefined) context.writer.write(homeRulesFilePath(context.home), text);
      });
    }
    if (decided.team.length === 0) return { lines: [], items };
    const db = openRerailDatabase(join(context.home, RERAIL_DATABASE_FILE));
    try {
      const checkout = lookupCheckout(db, root)!;
      const result = await migrateLibraryRulesToCheckout(db, loadRuleCatalog(context.home, context.coreVersion), {
        repositoryKey: checkout.repositoryKey,
        checkoutPath: root,
        ruleIds: decided.team,
        writer: context.writer,
      });
      for (const failed of result.failed) {
        const at = items.findIndex(item => item.id === failed.ruleId);
        items[at] = { kind: "rule", id: failed.ruleId, outcome: "refuse", from: "database", reason: failed.reason, fix: "It stays a personal rule; mend what the reason names, then run rerail migrate again." };
      }
      const written = result.written.length;
      return { lines: [`Wrote ${written === 1 ? "1 rule" : `${written} rules`} into ${WORKTREE_RULES_FOLDER}/. Commit them.`], items };
    } finally {
      db.$client.close();
    }
  },
};
