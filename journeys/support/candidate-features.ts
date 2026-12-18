/**
 * What a candidate does by its core version. A journey decides which behaviour to expect from the version alone, never
 * by probing for the behaviour, so a release that loses it fails instead of being skipped. Each feature names the first
 * core release that has it; a prerelease of that release counts as that release, since it is cut from main once the
 * feature is there (0.2.3-next.1 is 0.2.3 here).
 *
 * A hand-written journey of a feature that main has and no release yet does gates its checks on a `FIRST_CORE_*`
 * constant here (journeys/README.md, "A journey for a feature not released yet").
 */
import { lt, parse } from "semver";
import type { Sandbox } from "./sandbox.js";

/**
 * Whether core `version` is older than `first`, comparing only the release (major.minor.patch): a prerelease of `first`
 * is not older, and a prerelease of an earlier release is.
 */
export function predatesRelease(version: string, first: string): boolean {
  const parsed = parse(version);
  if (parsed === null) throw new Error(`${version} is not a core version`);
  return lt(`${parsed.major}.${parsed.minor}.${parsed.patch}`, first);
}

/** The core version of the candidate installed in the sandbox (`rerail version` prints `rerail <version>`). */
export async function candidateCoreVersion(sandbox: Pick<Sandbox, "rerail">): Promise<string> {
  const printed = await sandbox.rerail(["version"]);
  const version = /^rerail (\S+)/u.exec(printed.stdout.trim())?.[1];
  if (printed.status !== 0 || version === undefined) throw new Error(`rerail version printed ${JSON.stringify(printed.stdout.trim())} (exit ${printed.status})\n${printed.stderr}`);
  return version;
}

/**
 * The first core release whose engine ships in its own npm packages, one per system and processor, which core pins as
 * optional dependencies (PR #1009, 9574674c5f; v0.2.0 lacks it, and 0.2.0 never reached npm). An older core bundles
 * every system's engine in its own `native/` folder.
 */
export const FIRST_CORE_WITH_ENGINE_PACKAGES = "0.2.1";

/**
 * The first core release with `GET /api/rule-packs/published`, the packs Add rule packs offers; an older core answers
 * 404 (PR #1045, 31b8c5d4e5, first tagged in v0.2.3).
 */
export const FIRST_CORE_WITH_PUBLISHED_PACKS = "0.2.3";

/**
 * The first core release without the approval guard: nothing asks for an approval, and every rule and pack runs as set
 * (PR #1298, c7a6039437, first tagged in v0.2.3).
 */
export const FIRST_CORE_WITHOUT_APPROVAL_GUARD = "0.2.3";

/**
 * The first core release that reads each change once and gives it to the agent that made it: a write in another
 * worktree, by a Cursor session running there (#1325) or a `cd <worktree> && …` command (#1030), is its writer's; a
 * write during another session's shell call is not that session's too (#1028); and `git stash pop` steers no one (#1326).
 * It also reads Codex's edit tool (`apply_patch`) and has `rerail provenance claim` and `dispatch` (PR #1295, 348c37acfc,
 * first tagged in v0.2.3).
 */
export const FIRST_CORE_ATTRIBUTING_EACH_CHANGE_TO_ITS_AGENT = "0.2.3";

/**
 * The first core release whose `rerail rules add` takes a `.rerail` rule; an older one takes a draft's JSON alone
 * (PR #1232, cee2bdc297, first tagged in v0.2.3).
 */
export const FIRST_CORE_ADDING_RERAIL_RULES = "0.2.3";

/**
 * The first core release whose `/rerail-create` writes a code rule as a `.rerail` file; an older one writes a JSON
 * document (PR #1234, b2761659ff, first tagged in v0.2.3).
 */
export const FIRST_CORE_CREATING_RERAIL_RULES = "0.2.3";

/**
 * The first core release whose dashboard link carries a one-time code the daemon issues (`POST /access/code`), which
 * the page exchanges once for the access token; an older one's link carries the token itself, and has no such route
 * (741e8e5d2c, first tagged in v0.2.4).
 */
export const FIRST_CORE_WITH_DASHBOARD_LINK_CODES = "0.2.4";

/**
 * The first core release that files a checkout a coding agent's session reaches first, by its remote alone, under the
 * repository Rerail already knows by that remote without running its rules there, until a person accepts it
 * (`rerail start` there, or `POST /api/checkouts/accept`). An older one runs the repository's rules there at once, and
 * has no such route (741e8e5d2c, first tagged in v0.2.4).
 */
export const FIRST_CORE_ACCEPTING_RECORDED_CHECKOUTS = "0.2.4";

/**
 * The first core release whose daemon reads `.rerail` rule files in a child process, and answers a file it has no
 * reading of yet as still being read (741e8e5d2c, first tagged in v0.2.4). From it, `rerail rules add` returns before
 * a `.rerail` rule is listed (#1440); an older one lists the rule by then.
 */
export const FIRST_CORE_READING_RERAIL_FILES_IN_A_CHILD_PROCESS = "0.2.4";

/**
 * The first core release that keeps the engine's reading of a rule created by you beside its folder, so its daemon lists
 * a `.rerail` rule as soon as `rerail rules add` returns (7019dd95ce, decision 0784, first tagged in v0.2.5). From
 * FIRST_CORE_READING_RERAIL_FILES_IN_A_CHILD_PROCESS until it, the rule is listed a second or two late (#1440).
 */
export const FIRST_CORE_LISTING_RERAIL_RULES_WHEN_ADDED = "0.2.5";

/**
 * The first core release whose rule sheet on the dashboard sets a rule's mode (its Steer · Log only choice), as
 * set-up's tips say it does; an older one's sheet shows the mode read-only and hands the change to the coding agent
 * (PR #1428, 47e8f97d0e, #731, first tagged in v0.2.4).
 */
export const FIRST_CORE_SETTING_A_RULE_MODE_IN_THE_DASHBOARD = "0.2.4";

/**
 * The first core release whose dashboard says a rule's mode change in one line, "Changed from Steer to Log"; an older
 * one says what the new mode does ("… is Log only: Rerail records its violations …") (#1513, d654e462c6, first tagged
 * in v0.2.6).
 */
export const FIRST_CORE_TOASTING_A_MODE_CHANGE_IN_ONE_LINE = "0.2.6";

/**
 * The first core release whose dashboard calls the Log mode Log only where it names a rule's mode, as in its toast
 * "Changed from Log only to Steer"; an older one's says Log there (#1528, 11f474a775, first tagged in v0.3.0-beta.1).
 * Its Steer · Log only choice said Log only before and after.
 */
export const FIRST_CORE_CALLING_THE_MODE_LOG_ONLY = "0.3.0";

/**
 * The first core release whose dashboard calls the mode Log everywhere, in its Steer · Log choice and its toast
 * "Changed from Steer to Log" (PR #1435, first tagged in v0.3.1). `FIRST_CORE_CALLING_THE_MODE_LOG_ONLY_AGAIN` ends it.
 */
export const FIRST_CORE_CALLING_THE_MODE_LOG = "0.3.1";

/**
 * The first core release whose dashboard calls the mode Log only again everywhere, as before
 * `FIRST_CORE_CALLING_THE_MODE_LOG` (PR #1693, after v0.3.1; not yet tagged).
 */
export const FIRST_CORE_CALLING_THE_MODE_LOG_ONLY_AGAIN = "0.3.2";

/**
 * The first core release whose `rerail packs add` adds the pack to the repository of the checkout it runs in. From it,
 * `rerail packs recommend` says which suggested packs are added here and ends with the command for the others, or
 * with none; an older one always ends `Install them with: rerail packs add …` (PR #1198, 959ae92e57, first tagged in
 * v0.2.3).
 */
export const FIRST_CORE_ATTACHING_ON_ADD = "0.2.3";

/**
 * The first core release that keeps a new custom rule in the repository's `.rerail/rules/` (PR #1545, f1482d03f3, first
 * tagged in v0.2.6): `rerail rules add` and `PUT /api/library-rules/{id}` refuse a brand-new rule (`409
 * new-rules-in-repo`) and take only an edit of a rule already kept on this computer or a copy of a By Rerail rule, and
 * `rerail rules move`, `POST /api/library-rules/{id}/move` and `/remove-local` move a rule kept on this computer into
 * `.rerail/rules/`. An older core adds a new rule with `rules add`, and lacks those routes (404).
 */
export const FIRST_CORE_WITH_RULE_MIGRATION = "0.2.6";

/**
 * The first core release whose new session's first edit waits for the session's code rules and is steered in the
 * answer to its own result (PR #1549, da9ed56bab, first tagged in v0.2.6). On an older one the rules may still be
 * opening (`code-rules-pending` in the session's events, #623), and the steer comes at the session's next call.
 */
export const FIRST_CORE_STEERING_A_NEW_SESSIONS_FIRST_EDIT = "0.2.6";

// TODO(#1568): set to the first core release that runs a main checkout's `.rerail/rules/` in every checkout once one is tagged.
/**
 * The first core release that runs the rules a main checkout of a repository holds in `.rerail/rules/`, committed or
 * not, in every checkout of that repository (its linked worktrees, its other clones), as Rerail recorded them (#1568);
 * an older one runs a checkout's own rules only in the checkout that holds them.
 */
export const FIRST_CORE_RUNNING_REPOSITORY_RULES_IN_EVERY_CHECKOUT = "0.2.7";

// TODO(#1569): set to the first core release whose `rules export` and `rules import` carry `.rerail/rules/` once one is tagged.
/**
 * The first core release whose `rerail rules export` writes each repository's recorded `.rerail/rules/` rules into the
 * dump (the repository's `rules`, by file name), and whose `rerail rules import` writes them into the `.rerail/rules/` of
 * that repository's main checkout on the importing machine (#1569); an older one exports the library and settings alone.
 */
export const FIRST_CORE_MOVING_REPOSITORY_RULES = "0.2.7";

// TODO(PR 1609): set to the first core release that contains the uninstall's question (PR 1609) once one is tagged.
/**
 * The first core release whose uninstall asks whether to keep the data or remove everything: `rerail install --remove`
 * takes `--keep-data` or `--delete-data`, keeps the data in the Rerail home rather than moving it into a
 * `~/.rerail-clean-*` backup, and the `rerail-uninstall` command file runs a dry run for each answer. An older core
 * knows no `--keep-data`, and its command file runs a bare `install --remove --dry-run`.
 */
export const FIRST_CORE_ASKING_TO_KEEP_OR_REMOVE_DATA = "0.2.7";

/** The dry runs the `rerail-uninstall` command file of core `version` runs before the person answers: one for each answer. */
export function uninstallDryRuns(version: string): string[][] {
  if (predatesRelease(version, FIRST_CORE_ASKING_TO_KEEP_OR_REMOVE_DATA)) return [["install", "--remove", "--dry-run"]];
  return [["install", "--remove", "--keep-data", "--dry-run"], ["install", "--remove", "--delete-data", "--dry-run"]];
}

// Assumes PR 1629 ships in 0.2.7; update if it ships in a later core release.
/**
 * The first core release that turns a `.rerail` rule whose run passed its budget off until the person acts, and says so:
 * the rules answer gives it `inactive` with code `budget-stop`, and `POST /api/repository/rules/try-again` runs it
 * again (#1616, decision 0796); an older core answers that route 404.
 */
export const FIRST_CORE_TURNING_OVER_BUDGET_RULES_OFF = "0.2.7";

// Assumes the #633 fix ships in 0.2.7; update if it ships in a later core release.
/**
 * The first core release whose pack discovery bounds its npm wait so an offline or blackholed registry fails cleanly
 * within a minute and names the registry (#633); an older core waits out npm's 5-minute default twice.
 */
export const FIRST_CORE_BOUNDING_PACK_DISCOVERY = "0.2.7";
