/**
 * F1, fresh install (`.design-release-journeys.md`, "5. Hand-written flows"). The candidate registry's `latest` is the
 * candidate set, as npm will be the day after promotion. A person runs `npx @neralabs/rerail setup` in a new repository
 * and accepts the defaults, in each kind of first repository: React and TypeScript, Python, a JavaScript project with
 * its own ESLint config, and a Go module that no rule pack covers. The candidate's core and engine install, the packs
 * set-up recommends install at their candidate versions, set-up's summary says how many it added, the engine is ok, a
 * session in each coding agent is checked by those packs' rules, and the dashboard's Overview shows the repository and
 * its packs. In the repository no pack covers, set-up adds none, says so, and a session is checked by no rule.
 *
 * The expectations come from the product: the recommended packs from `rerail packs recommend`, the rules from each
 * installed pack's own `pack.json`, the names from the daemon's API.
 */
import { readFileSync, realpathSync } from "node:fs";
import { basename, join } from "node:path";
import { expect as expectPage } from "@playwright/test";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import { assertNothingAsksForApproval } from "../support/approvals.js";
import { CORE_PACKAGE, type CandidateSet } from "../support/candidate-set.js";
import { daemonClient, readDaemonFile } from "../support/daemon-client.js";
import { openDashboard } from "../support/dashboard.js";
import { setUpRerail, type SetupScreens } from "../support/install.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type RepositoryKind, type Sandbox } from "../support/sandbox.js";
import { scriptedSession, type Host } from "../support/scripted-agent.js";

const HOSTS: Host[] = ["claude-code", "codex", "cursor"];
const PACK_PREFIX = "@neralabs/rerail-pack-";
/** What set-up's summary says in place of the packs' count when it added none. */
const NO_PACKS_ADDED = "no rule packs on yet";

/** npx downloads core and its engine package, and set-up then installs the packs. */
const SETUP_TIMEOUT_MS = 1_200_000;

interface PackRule {
  id: string;
  on?: boolean;
  examples?: { caught: { path: string; text: string }; passes: { path: string; text: string } };
}

interface EffectiveRule {
  rule: { id: string };
  source: { kind: string; id: string };
  /** The folder the pack was added at: the rule checks files in it. */
  folder: string;
  on: boolean;
  mode: string;
  configError: string | null;
  inactive?: { code: string; reason: string };
}

/** Whether a file at `path`, relative to the repository, is in `folder` (`""` is the whole repository). */
const inFolder = (path: string, folder: string): boolean => folder === "" || path.startsWith(`${folder}/`);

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
 * Each kind of first repository: whether a pack covers it, and the file extensions of its own language, whose rules a
 * session is checked with first. The Go module has none: no pack covers it. The ESLint project's config turns on
 * `no-var` (`eslint.config.js` in `support/sandbox.ts`), so set-up must say it read it: that the pack rule porting it
 * starts on.
 */
const FIRST_REPOSITORIES: Array<{ kind: RepositoryKind; covered: boolean; language: RegExp; lintTurnsOn?: string }> = [
  { kind: "react-ts", covered: true, language: /\.[jt]sx?$/u },
  { kind: "python", covered: true, language: /\.py$/u },
  { kind: "eslint", covered: true, language: /\.[jt]sx?$/u, lintTurnsOn: "eslint-no-var" },
  { kind: "no-pack", covered: false, language: /\.go$/u },
];

describe.each(FIRST_REPOSITORIES)("fresh install of the candidate in a $kind repository", ({ kind, covered, language, lintTurnsOn }) => {
  let sandbox: Sandbox | undefined;
  let candidate: CandidateSet;
  let screens: SetupScreens = { questions: {}, summary: "", firstRunStderr: [], firstRunEndedAt: 0 };
  let failed = false;

  /** The sandbox, once set-up has finished in it. */
  const installed = (): Sandbox => {
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };

  /** The installed copy of a pack's `pack.json`, under the Rerail home's packs. */
  const installedPack = (npmName: string): { version: string; rules: PackRule[] } => {
    const folder = join(installed().rerailHome, "packs", "node_modules", npmName);
    const { version } = JSON.parse(readFileSync(join(folder, "package.json"), "utf8")) as { version: string };
    const { rules } = JSON.parse(readFileSync(join(folder, "pack.json"), "utf8")) as { rules: PackRule[] };
    return { version, rules };
  };

  /**
   * The packs `rerail packs recommend` suggests for the repository, by npm name, with the version it would install:
   * the `id@version` words of its last line, `Install them with: rerail packs add …`.
   */
  const recommended = async (): Promise<Map<string, string>> => {
    const run = await installed().rerail(["packs", "recommend", "--repo", installed().repo]);
    expect(run.status, run.stderr).toBe(0);
    const words = /^Install them with: rerail packs add (.+)$/mu.exec(run.stdout)?.[1]?.trim().split(/\s+/u) ?? [];
    return new Map(words.map((word) => {
      const at = word.lastIndexOf("@");
      return [`${PACK_PREFIX}${word.slice(0, at)}`, word.slice(at + 1)];
    }));
  };

  /** The repository set-up started, as the daemon lists it, and its rules there. */
  const repositoryRules = async (): Promise<{ repositoryKey: string; name: string; rules: EffectiveRule[] }> => {
    const api = daemonClient(installed());
    const { repositories } = await api.get<{ repositories: Array<{ repositoryKey: string; name: string; started: boolean }> }>("/api/repositories");
    expect(repositories).toHaveLength(1);
    const [repository] = repositories;
    const { rules } = await api.get<{ rules: EffectiveRule[] }>("/api/repository/rules", { repository: repository!.repositoryKey, checkout: realpathSync(installed().repo) });
    return { repositoryKey: repository!.repositoryKey, name: repository!.name, rules };
  };

  beforeAll(async () => {
    // Failed until set-up finishes: a set-up that throws, or that the hook's timeout cuts short, keeps the sandbox.
    failed = true;
    candidate = await journeyCandidate();
    sandbox = await createSandbox({ name: `fresh-install-${kind}`, repo: kind });
    sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    screens = await setUpRerail(sandbox, { version: candidate.core, agents: HOSTS });
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    if (sandbox === undefined) return;
    await sandbox.rerail(["daemon", "stop"]);
    // A failed journey keeps its sandbox: set-up's steps, the daemon's log and database, the dashboard's trace.
    if (failed) console.error(`fresh-install (${kind}) failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 120_000);

  it("runs the candidate's daemon on the port set-up was given, and status says the engine is ok", async () => {
    expect(readDaemonFile(installed()).port).toBe(installed().ports.first);
    const status = await installed().rerail(["status"]);
    expect(status.status, status.stderr).toBe(0);
    expect(status.stdout).toContain("Engine: ok");
  });

  it("installs every pack recommended for the repository at its candidate version, and set-up's summary says how many it added", async () => {
    const packs = await recommended();
    if (covered) expect(packs.size, "the packs recommended").toBeGreaterThan(0);
    else expect([...packs.keys()], "the packs recommended for a repository no pack covers").toEqual([]);
    // The summary's first line: `Rerail is on in <repository> · <n> rule packs, <m> rules`, or, with none, that none is on.
    const added = packs.size === 0 ? NO_PACKS_ADDED : `${packs.size} rule pack${packs.size === 1 ? "" : "s"}, `;
    expect(screens.summary, "set-up's summary").toContain(`Rerail is on in ${basename(installed().repo)} · ${added}`);
    const list = await installed().rerail(["packs", "list"]);
    expect(list.status, list.stderr).toBe(0);
    for (const [npmName, version] of packs) {
      expect(version, npmName).toBe(candidate.packs[npmName]);
      expect(installedPack(npmName).version, npmName).toBe(version);
      expect(list.stdout).toContain(`  ${npmName.slice(PACK_PREFIX.length)}@${version}  `);
    }
  });

  it("starts the repository in its checkout and runs there every rule the recommended packs start on, as its lint config sets them", async () => {
    const { repositoryKey, rules } = await repositoryRules();
    const context = await daemonClient(installed()).get<{ repository: { setUp: boolean }; clones: Array<{ checkouts: Array<{ checkoutPath: string; state: string }> }> }>("/api/repository", { repository: repositoryKey });
    expect(context.repository.setUp).toBe(true);
    expect(context.clones.flatMap((clone) => clone.checkouts)).toEqual([expect.objectContaining({ checkoutPath: realpathSync(installed().repo), state: "started" })]);
    // Each rule is on as its pack ships it, unless set-up said the repository's lint config sets it: by name, or among
    // the rules it counts. A rule on that does not run, inactive or with a configuration error, is never expected.
    const pairs: Array<{ shipped: PackRule; effective: EffectiveRule }> = [];
    for (const npmName of (await recommended()).keys()) {
      const packId = npmName.slice(PACK_PREFIX.length);
      const listed = new Map(rules.filter((rule) => rule.source.kind === "pack" && rule.source.id === packId).map((rule) => [rule.rule.id, rule]));
      const shipped = installedPack(npmName).rules;
      expect([...listed.keys()].sort(), packId).toEqual(shipped.map((rule) => rule.id).sort());
      pairs.push(...shipped.map((rule) => ({ shipped: rule, effective: listed.get(rule.id)! })));
    }
    const lint = lintConfigStatement(screens.questions["confirm-packs"] ?? "");
    if (lintTurnsOn !== undefined) {
      // The repository's lint config was read: set-up says what it does, and names the rule the config turns on.
      expect(lint.named.size + lint.counted.on + lint.counted.off, `rules set-up says the lint config sets, on its packs question:\n${screens.questions["confirm-packs"]}`).toBeGreaterThan(0);
      expect(lint.named.get(lintTurnsOn), `what set-up says the lint config does to ${lintTurnsOn}`).toBe(true);
    }
    const { unexpected, changedUnnamed } = compareWithLintConfig(pairs, lint);
    expect(unexpected, "rules that do not run as their pack and the lint config set them").toEqual([]);
    expect(changedUnnamed, "rules turned on and off from their pack's value that set-up's lint config lines do not name, against the counts it gave").toEqual(lint.counted);
  });

  it.runIf(covered)("checks a session in each coding agent with a rule of the recommended packs, in the repository's own language", async () => {
    const api = daemonClient(installed());
    const { rules } = await repositoryRules();
    // A rule that steers here and ships, in the installed pack, an example of what it catches and its fix, both in the
    // folder its pack was added at. One whose examples are in the repository's own language, so a grammar of its that
    // does not load fails here; another language only when no such rule ships.
    const steering = new Map(rules.filter((rule) => rule.source.kind === "pack" && rule.on && rule.mode === "steer" && rule.inactive === undefined).map((rule) => [rule.rule.id, rule.folder]));
    const checked = (rule: PackRule): boolean => {
      const folder = steering.get(rule.id);
      return folder !== undefined && rule.examples !== undefined && inFolder(rule.examples.caught.path, folder) && inFolder(rule.examples.passes.path, folder);
    };
    const languageRank = (rule: PackRule): number => ([rule.examples!.caught.path, rule.examples!.passes.path].every((path) => language.test(path)) ? 0 : 1);
    const [rule] = [...(await recommended()).keys()]
      .flatMap((npmName) => installedPack(npmName).rules)
      .filter(checked)
      .sort((a, b) => languageRank(a) - languageRank(b) || a.id.localeCompare(b.id));
    expect(rule, "a steering rule with examples in the recommended packs").toBeDefined();
    const ruleLanguage = languageRank(rule!) === 0 ? `a rule in the ${kind} repository's own language` : `no rule in the ${kind} repository's own language ships examples, so another language's rule`;
    if (languageRank(rule!) === 1) console.warn(`fresh-install: ${ruleLanguage}: ${rule!.id}`);
    const { caught, passes } = rule!.examples!;

    for (const host of HOSTS) {
      const sessionId = `fresh-install-${host}`;
      const session = scriptedSession(installed(), host, sessionId);
      await session.start();
      const { sessions } = await api.get<{ sessions: Array<{ sessionId: string }> }>("/api/sessions");
      expect(sessions.map((recorded) => recorded.sessionId), host).toContain(sessionId);

      // The steer comes in the edit's turn, or at the next call when the audit outlasts the hook's wait.
      const caughtTurn = await session.write(caught.path, caught.text);
      const steered = caughtTurn.steered ? caughtTurn : await session.shell("git status --short");
      expect(steered.steered, `${host} on ${ruleLanguage}, ${rule!.id}'s caught example ${caught.path}:\n${caughtTurn.output}\n${steered.output}`).toBe(true);
      expect(steered.output, host).toContain(rule!.id);
      const fixed = await session.write(passes.path, passes.text);
      expect(fixed.steered, `${host} on ${ruleLanguage}, ${rule!.id}'s fix ${passes.path}:\n${fixed.output}`).toBe(false);
      await session.stop();
    }

    const summary = await installed().rerail(["session", "claude-code", "fresh-install-claude-code"]);
    expect(summary.status, summary.stderr).toBe(0);
    expect(summary.stdout).toContain("Rerail is on in this repo");
  });

  it.runIf(!covered)("checks a session in each coding agent in the repository no pack covers, with no rule to steer it", async () => {
    const api = daemonClient(installed());
    const { rules } = await repositoryRules();
    expect(rules.filter((rule) => rule.on).map((rule) => rule.rule.id), "the rules on in the repository").toEqual([]);
    for (const host of HOSTS) {
      const sessionId = `fresh-install-${host}`;
      const session = scriptedSession(installed(), host, sessionId);
      await session.start();
      const { sessions } = await api.get<{ sessions: Array<{ sessionId: string }> }>("/api/sessions");
      expect(sessions.map((recorded) => recorded.sessionId), host).toContain(sessionId);
      const written = await session.write(`cmd/${host}/main.go`, "package main\n\nfunc main() { println(1) }\n");
      expect(written.steered, `${host}'s write in a repository with no rule on:\n${written.output}`).toBe(false);
      await session.stop();
    }
    const summary = await installed().rerail(["session", "claude-code", "fresh-install-claude-code"]);
    expect(summary.status, summary.stderr).toBe(0);
    expect(summary.stdout).toContain("Rerail is on in this repo");
  });

  it("shows the repository and each of its packs on the dashboard's Overview", async () => {
    const api = daemonClient(installed());
    const { name } = await repositoryRules();
    const { packs } = await api.get<{ packs: Array<{ id: string; name: string }> }>("/api/rule-packs");
    const recommendedIds = [...(await recommended()).keys()].map((npmName) => npmName.slice(PACK_PREFIX.length));
    expect(packs.map((pack) => pack.id).sort()).toEqual([...recommendedIds].sort());

    // The access link a person opens, with no view named: the dashboard opens on the repository's Overview.
    const dashboard = await openDashboard(installed());
    try {
      const { page } = dashboard;
      await expectPage(page).toHaveURL(/#overview$/u);
      await expectPage(page.locator("#content .rollhead h2")).toHaveText("Overview");
      await expectPage(page.locator("#repopick")).toHaveText(name);
      for (const pack of packs) await expectPage(page.locator("#sidenav"), pack.id).toContainText(pack.name);
    } finally {
      await dashboard.close();
    }
  });

  it("asks for no approval in the API, the CLI, the steer or the dashboard", async () => {
    await assertNothingAsksForApproval(installed(), "fresh-install-claude-code");
  });
});
