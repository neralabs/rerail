/**
 * Checks of the state a scripted journey reaches, shared with the agent tier, which reaches the same state through a
 * real coding agent: what a fresh install leaves (`flows/first-day.journey.ts` and `checks/pack-recommendations.journey.ts`), and what each slash command's
 * CLI form does (`flows/first-day.journey.ts`). A check reads the daemon's API, files and `rerail state`, or
 * what the product printed: the scripted tier runs a form itself, and the agent tier reads what Claude Code's run of it
 * printed in a tool call's result.
 */
import { spawnSync } from "node:child_process";
import { readFileSync, realpathSync } from "node:fs";
import { join } from "node:path";
import { expect as expectPage } from "@playwright/test";
import { expect } from "vitest";
import type { CandidateSet } from "./candidate-set.js";
import { daemonClient } from "./daemon-client.js";
import { openDashboard, type OpenedDashboard } from "./dashboard.js";
import type { Sandbox } from "./sandbox.js";

/** The npm scope and prefix of every rule pack. */
export const PACK_PREFIX = "@neralabs/rerail-pack-";

/** A rule as its pack's `pack.json` ships it. */
export interface PackRule {
  id: string;
  on?: boolean;
  examples?: { caught: { path: string; text: string }; passes: { path: string; text: string } };
}

/** A rule's figures in `GET /api/rules/activity`, as far as the journeys read them. */
export interface RuleActivity {
  /** Its violations in range (decision 0793), on a daemon since #1430. */
  violations?: number;
  /** The same figure on an earlier daemon, by its earlier name. */
  distinctViolations?: number;
  sessions: number;
  [figure: string]: unknown;
}

/** A rule's violations in `GET /api/rules/activity`, by either name: #1430 renamed `distinctViolations` to `violations`. */
export const violationsOf = (activity: RuleActivity): number => activity.violations ?? activity.distinctViolations ?? 0;

/**
 * `activity` with its violations under the name a daemon since #1430 gives them, so the figures of a daemon from
 * before and after an update compare field by field.
 */
export function withCurrentNames(activity: RuleActivity): RuleActivity {
  const { distinctViolations, ...rest } = activity;
  return distinctViolations === undefined ? activity : { violations: distinctViolations, ...rest };
}

/** A rule as `GET /api/repository/rules` lists it for the repository. */
export interface EffectiveRule {
  rule: { id: string; scope?: { include: string[]; exclude: string[] } };
  source: { kind: string; id: string };
  /** The folder the rule's pack, or the rule, was added at: it checks files in it. */
  folder: string;
  on: boolean;
  mode: string;
  configError: string | null;
  inactive?: { code: string; reason: string };
  copiedFromRuleId?: string | null;
  updatedAt?: number | null;
  /** On a candidate that predates the approval guard's removal: whether the rule's approval was given. */
  approval?: { approved: boolean };
}

/** Whether a file at `path`, relative to the repository, is in `folder` (`""` is the whole repository). */
const inFolder = (path: string, folder: string): boolean => folder === "" || path.startsWith(`${folder}/`);

/** Whether both of `rule`'s examples, what it catches and its fix, are files of `language`, by their paths. */
export const examplesIn = (rule: PackRule, language: RegExp): boolean =>
  rule.examples !== undefined && [rule.examples.caught.path, rule.examples.passes.path].every((path) => language.test(path));

/**
 * The pack rule a session is checked with, of `packRules` (the recommended packs' rules as they ship): one that steers
 * in the repository (`rules`, as `GET /api/repository/rules` lists them) and ships an example of what it catches and of
 * its fix, both in the folder its pack was added at, so the rule checks them. One whose examples are in the
 * repository's own `language` first, then by id; undefined when none does.
 */
export function steeringRuleWithExamples(rules: readonly EffectiveRule[], packRules: readonly PackRule[], language: RegExp): PackRule | undefined {
  const steering = new Map(rules.filter((rule) => rule.source.kind === "pack" && rule.on && rule.mode === "steer" && rule.inactive === undefined).map((rule) => [rule.rule.id, rule.folder]));
  const checked = (rule: PackRule): boolean => {
    const folder = steering.get(rule.id);
    return folder !== undefined && rule.examples !== undefined && inFolder(rule.examples.caught.path, folder) && inFolder(rule.examples.passes.path, folder);
  };
  const rank = (rule: PackRule): number => (examplesIn(rule, language) ? 0 : 1);
  return packRules.filter(checked).sort((a, b) => rank(a) - rank(b) || a.id.localeCompare(b.id))[0];
}

/** The installed copy of a pack's `pack.json`, under the Rerail home's packs, with the version installed. */
export function installedPack(sandbox: Sandbox, npmName: string): { version: string; rules: PackRule[] } {
  const folder = join(sandbox.rerailHome, "packs", "node_modules", npmName);
  const { version } = JSON.parse(readFileSync(join(folder, "package.json"), "utf8")) as { version: string };
  const { rules } = JSON.parse(readFileSync(join(folder, "pack.json"), "utf8")) as { rules: PackRule[] };
  return { version, rules };
}

/** The heading `rerail packs recommend` prints over the packs it suggests (`recommendHeading` in `src/cli/packs-cli.ts`). */
const SUGGESTED_HEADING = "Rule packs suggested for ";
/** A suggested pack's line (`discoveredLine`): two spaces, `<npm name>@<version>`, then its rule count in brackets. */
const SUGGESTED_PACK = /^ {2}((?:@[^\s@/]+\/)?[^\s@/]+)@(\S+) \(\d+ rules?\)/u;

/**
 * The packs `rerail packs recommend` printed as suggested, by npm name, with the version it suggests: the lines under
 * its heading `Rule packs suggested for <repository>:`, one per pack, up to the first line that is not one. Every core
 * prints these lines, whether the packs are installed and added or not; the command line it ends with is not read,
 * since it differs by core and is absent once the packs are added (from 0.2.3). No pack where it prints no such
 * heading (`No rule pack matches …`); a heading with no pack line under it throws, since the output is then not what
 * this reads.
 */
export function suggestedPacks(printed: string): Map<string, string> {
  const lines = printed.split(/\r?\n/u);
  const heading = lines.findIndex((line) => line.startsWith(SUGGESTED_HEADING));
  const packs = new Map<string, string>();
  if (heading === -1) return packs;
  for (const line of lines.slice(heading + 1)) {
    const pack = SUGGESTED_PACK.exec(line);
    if (pack === null) break;
    packs.set(pack[1]!, pack[2]!);
  }
  if (packs.size === 0) throw new Error(`rerail packs recommend printed its heading and no suggested pack under it:\n${printed}`);
  return packs;
}

/** The packs `rerail packs recommend` suggests for the sandbox's repository ({@link suggestedPacks}). */
export async function recommendedPacks(sandbox: Sandbox): Promise<Map<string, string>> {
  const run = await sandbox.rerail(["packs", "recommend", "--repo", sandbox.repo]);
  expect(run.status, run.stderr).toBe(0);
  return suggestedPacks(run.stdout);
}

/** The one repository the daemon lists, which set-up started, and its rules in the sandbox's checkout. */
export async function repositoryRules(sandbox: Sandbox): Promise<{ repositoryKey: string; name: string; rules: EffectiveRule[] }> {
  const api = daemonClient(sandbox);
  const { repositories } = await api.get<{ repositories: Array<{ repositoryKey: string; name: string; started: boolean }> }>("/api/repositories");
  expect(repositories).toHaveLength(1);
  const [repository] = repositories;
  const { rules } = await api.get<{ rules: EffectiveRule[] }>("/api/repository/rules", { repository: repository!.repositoryKey, checkout: realpathSync(sandbox.repo) });
  return { repositoryKey: repository!.repositoryKey, name: repository!.name, rules };
}

/**
 * Every pack recommended for the repository is installed at its candidate version and listed by `rerail packs list`.
 * Answers the packs recommended. A recommended pack the candidate set leaves out has no candidate version, so it fails
 * here with the set's reason.
 */
export async function expectRecommendedPacksInstalled(sandbox: Sandbox, candidate: CandidateSet): Promise<Map<string, string>> {
  const packs = await recommendedPacks(sandbox);
  const list = await sandbox.rerail(["packs", "list"]);
  expect(list.status, list.stderr).toBe(0);
  for (const [npmName, version] of packs) {
    const leftOut = candidate.leftOut[npmName];
    expect(version, leftOut === undefined ? npmName : `${npmName}, left out of the candidate set: ${leftOut}`).toBe(candidate.packs[npmName]);
    expect(installedPack(sandbox, npmName).version, npmName).toBe(version);
    expect(list.stdout).toContain(`  ${npmName.slice(PACK_PREFIX.length)}@${version}  `);
  }
  return packs;
}

/**
 * What set-up's question about the packs says the repository's own lint config does to their rules, under "From your
 * lint config": each rule it names, on or off (`eslint-no-var starts on  eslint.config.js: …`), and how many others it
 * turns on and off (`35 rules start off  eslint.config.js does not turn it on`). With no lint config read, nothing.
 */
function lintConfigStatement(screen: string): { named: Map<string, boolean>; counted: { on: number; off: number } } {
  const named = new Map<string, boolean>();
  const counted = { on: 0, off: 0 };
  const lines = screen.split("\n");
  const from = lines.findIndex((line) => line.trim().startsWith("From your lint config"));
  if (from === -1) return { named, counted };
  for (const line of lines.slice(from + 1)) {
    const count = /^\s+(\d+) rules? starts? (on|off)\b/u.exec(line);
    const rule = /^\s+(\S+) starts (on|off)\b/u.exec(line);
    if (count !== null) counted[count[2] as "on" | "off"] += Number(count[1]);
    else if (rule !== null) named.set(rule[1]!, rule[2] === "on");
    else break;
  }
  return { named, counted };
}

/**
 * Each pack rule against what its pack ships and what set-up said the lint config does: `unexpected` names a rule on
 * that does not run, or one the lint config names that is not as it said; `changedUnnamed` counts the rules turned on
 * and off from their pack's value that it does not name, which its counts must account for.
 */
function compareWithLintConfig(
  pairs: Array<{ shipped: PackRule; effective: EffectiveRule }>,
  lint: ReturnType<typeof lintConfigStatement>,
): { unexpected: string[]; changedUnnamed: { on: number; off: number } } {
  const runsWhenOn = ({ effective }: { effective: EffectiveRule }): boolean => !effective.on || (effective.inactive === undefined && effective.configError === null);
  const unexpected = pairs.filter((pair) => !runsWhenOn(pair)).map(({ effective }) => `${effective.rule.id}: on, but ${effective.inactive?.reason ?? effective.configError}`);
  const changedUnnamed = { on: 0, off: 0 };
  for (const { shipped, effective } of pairs) {
    const stated = lint.named.get(shipped.id);
    if (effective.on === (stated ?? shipped.on !== false)) continue;
    if (stated === undefined) changedUnnamed[effective.on ? "on" : "off"]++;
    else unexpected.push(`${shipped.id}: on ${effective.on}, though set-up said the lint config turns it ${stated ? "on" : "off"}`);
  }
  return { unexpected, changedUnnamed };
}

/**
 * The repository is set up and started in the sandbox's checkout, and runs every rule the recommended packs start on,
 * as its lint config sets them: on as its pack ships it, unless set-up's packs question (`packsScreen`) said the
 * repository's lint config sets it, by name or among the rules it counts. A rule on that does not run, inactive or with
 * a configuration error, is never expected. `lintTurnsOn` names a rule the lint config turns on, which set-up must say
 * it read.
 */
export async function expectStartedWithPackRules(sandbox: Sandbox, packsScreen: string, lintTurnsOn?: string): Promise<void> {
  const { repositoryKey, rules } = await repositoryRules(sandbox);
  const context = await daemonClient(sandbox).get<{ repository: { setUp: boolean }; clones: Array<{ checkouts: Array<{ checkoutPath: string; state: string }> }> }>("/api/repository", { repository: repositoryKey });
  expect(context.repository.setUp).toBe(true);
  expect(context.clones.flatMap((clone) => clone.checkouts)).toEqual([expect.objectContaining({ checkoutPath: realpathSync(sandbox.repo), state: "started" })]);
  const pairs: Array<{ shipped: PackRule; effective: EffectiveRule }> = [];
  for (const npmName of (await recommendedPacks(sandbox)).keys()) {
    const packId = npmName.slice(PACK_PREFIX.length);
    const listed = new Map(rules.filter((rule) => rule.source.kind === "pack" && rule.source.id === packId).map((rule) => [rule.rule.id, rule]));
    const shipped = installedPack(sandbox, npmName).rules;
    expect([...listed.keys()].sort(), packId).toEqual(shipped.map((rule) => rule.id).sort());
    pairs.push(...shipped.map((rule) => ({ shipped: rule, effective: listed.get(rule.id)! })));
  }
  const lint = lintConfigStatement(packsScreen);
  if (lintTurnsOn !== undefined) {
    // The repository's lint config was read: set-up says what it does, and names the rule the config turns on.
    expect(lint.named.size + lint.counted.on + lint.counted.off, `rules set-up says the lint config sets, on its packs question:\n${packsScreen}`).toBeGreaterThan(0);
    expect(lint.named.get(lintTurnsOn), `what set-up says the lint config does to ${lintTurnsOn}`).toBe(true);
  }
  const { unexpected, changedUnnamed } = compareWithLintConfig(pairs, lint);
  expect(unexpected, "rules that do not run as their pack and the lint config set them").toEqual([]);
  expect(changedUnnamed, "rules turned on and off from their pack's value that set-up's lint config lines do not name, against the counts it gave").toEqual(lint.counted);
}

/**
 * The daemon lists exactly the recommended packs, and the dashboard, opened from the access link a person opens with no
 * view named, shows the repository's Overview, with the repository and each pack. `drawn` is given the page once all of
 * it shows, before it closes.
 */
export async function expectOverviewShowsPacks(sandbox: Sandbox, drawn?: (dashboard: OpenedDashboard) => Promise<void>): Promise<void> {
  const { name } = await repositoryRules(sandbox);
  const { packs } = await daemonClient(sandbox).get<{ packs: Array<{ id: string; name: string }> }>("/api/rule-packs");
  const recommendedIds = [...(await recommendedPacks(sandbox)).keys()].map((npmName) => npmName.slice(PACK_PREFIX.length));
  expect(packs.map((pack) => pack.id).sort()).toEqual([...recommendedIds].sort());
  const dashboard = await openDashboard(sandbox);
  try {
    const { page } = dashboard;
    await expectPage(page).toHaveURL(/#overview$/u);
    await expectPage(page.locator("#content .rollhead h2")).toHaveText("Overview");
    await expectPage(page.locator("#repopick")).toHaveText(name);
    for (const pack of packs) await expectPage(page.locator("#sidenav"), pack.id).toContainText(pack.name);
    await drawn?.(dashboard);
  } finally {
    await dashboard.close();
  }
}

/** How a coding agent names a slash command: `/rerail-stop` in Claude Code and Cursor, `$rerail-stop` in Codex. */
export type Sigil = "/" | "$";

/** What `rerail state` prints for the sandbox's repository: `started` or `stopped`. */
export async function rerailState(sandbox: Sandbox): Promise<string> {
  const printed = await sandbox.rerail(["state"]);
  expect(printed.status, `rerail state\n${printed.stdout}\n${printed.stderr}`).toBe(0);
  return printed.stdout.trim();
}

/**
 * `git status --porcelain` in the sandbox's repository, as the person runs it (the sandbox's Git configuration, not the
 * machine's). A Git that fails throws: its empty output would read as a clean tree on both sides of a comparison.
 */
export function gitPorcelain(sandbox: Sandbox): string {
  const status = spawnSync("git", ["status", "--porcelain"], { cwd: sandbox.repo, env: sandbox.env("person"), encoding: "utf8" });
  if (status.error !== undefined) throw new Error(`git status --porcelain in ${sandbox.repo} did not run: ${status.error.message}`);
  if (status.status !== 0) throw new Error(`git status --porcelain in ${sandbox.repo} ${status.signal === null ? `exited ${status.status}` : `was killed by ${status.signal}`}:\n${status.stderr}`);
  return status.stdout;
}

/** `/rerail` and `/rerail-help` print every other command of `names` (the candidate's) with the host's sigil, and `rerail status`. */
export function expectListsEveryCommand(printed: string, sigil: Sigil, names: readonly string[]): void {
  for (const other of names.filter((each) => each !== "rerail")) expect(printed, other).toContain(`${sigil}${other}`);
  expect(printed).toContain("rerail status");
}

/** `/rerail-manage` prints a link to the dashboard, which answers 200. */
export async function expectDashboardLinkAnswers(printed: string): Promise<void> {
  const link = /https?:\/\/\S+/u.exec(printed)?.[0];
  expect(link, printed).toBeDefined();
  // The page's own files need no access (`PUBLIC_PAGE_FILE` in `src/api/http.ts`), so the link is fetched as printed:
  // a one-time code it may carry is left for the browser that opens it.
  const response = await fetch(link!);
  expect(response.status).toBe(200);
}

/** `/rerail-show-me`'s demo rule `ruleId` steered session `sessionId` once: one violation of it, steered, not logged. */
export async function expectDemoSteeredOnce(sandbox: Sandbox, sessionId: string, ruleId: string): Promise<void> {
  const { violations } = await daemonClient(sandbox).get<{ violations: Array<{ ruleId: string; logged: boolean }> }>("/api/violations", { sessionId, since: "0", limit: "200" });
  expect(violations.filter((violation) => violation.ruleId === ruleId && !violation.logged), "the session's own steered violation of the demo rule").toHaveLength(1);
}

/**
 * A real agent's `/rerail-show-me` session was steered by the demo rule `ruleId`: at least one steered finding (an agent
 * may write the violating file more than once), and every steered finding of the session is the demo rule's.
 */
export async function expectDemoSteered(sandbox: Sandbox, sessionId: string, ruleId: string): Promise<void> {
  const { violations } = await daemonClient(sandbox).get<{ violations: Array<{ ruleId: string; logged: boolean }> }>("/api/violations", { sessionId, since: "0", limit: "200" });
  const steered = violations.filter((violation) => !violation.logged).map((violation) => violation.ruleId);
  expect(steered.length, "the session's steered findings").toBeGreaterThan(0);
  expect(steered.filter((each) => each !== ruleId), "the session's steered findings of rules other than the demo rule").toEqual([]);
}

/** `rerail update check` (`/rerail-update`'s check) says whether an update is available. */
export function expectUpdateChecked(printed: string): void {
  expect(printed).toMatch(/^Update available: /mu);
}

/** `/rerail-uninstall` starts with a dry run, which says so and removes nothing: the repository is still started. */
export async function expectDryRunRemovedNothing(sandbox: Sandbox, printed: string): Promise<void> {
  expect(printed).toContain("(dry run)");
  expect(await rerailState(sandbox)).toBe("started");
}
