/**
 * F1, fresh install (`.design-release-journeys.md`, "5. Hand-written flows"). The candidate registry's `latest` is the
 * candidate set, as npm will be the day after promotion. A person runs `npx @neralabs/rerail setup` in a new React and
 * TypeScript repository and accepts the defaults: the candidate's core and engine install, the packs set-up recommends
 * install at their candidate versions with no approval asked, the engine is ok, a session in each coding agent is
 * checked by those packs' rules, and the dashboard's Overview shows the repository and its packs.
 *
 * The expectations come from the product: the recommended packs from `rerail packs recommend`, the rules from each
 * installed pack's own `pack.json`, the names from the daemon's API.
 */
import { readFileSync, realpathSync } from "node:fs";
import { join } from "node:path";
import { expect as expectPage } from "@playwright/test";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import { CORE_PACKAGE, type CandidateSet } from "../support/candidate-set.js";
import { daemonClient, readDaemonFile } from "../support/daemon-client.js";
import { openDashboard } from "../support/dashboard.js";
import { setUpRerail } from "../support/install.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Sandbox } from "../support/sandbox.js";
import { scriptedSession, type Host } from "../support/scripted-agent.js";

const HOSTS: Host[] = ["claude-code", "codex", "cursor"];
const PACK_PREFIX = "@neralabs/rerail-pack-";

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
  /** Present for a rule Rerail did not publish: until a person approves it, it runs in Log. */
  approval?: { approved: boolean };
}

/** Whether a file at `path`, relative to the repository, is in `folder` (`""` is the whole repository). */
const inFolder = (path: string, folder: string): boolean => folder === "" || path.startsWith(`${folder}/`);

describe("fresh install of the candidate", () => {
  let sandbox: Sandbox | undefined;
  let candidate: CandidateSet;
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
    sandbox = await createSandbox({ name: "fresh-install" });
    sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    await setUpRerail(sandbox, { version: candidate.core, agents: HOSTS });
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    if (sandbox === undefined) return;
    await sandbox.rerail(["daemon", "stop"]);
    // A failed journey keeps its sandbox: set-up's steps, the daemon's log and database, the dashboard's trace.
    if (failed) console.error(`fresh-install failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 120_000);

  it("runs the candidate's daemon on the port set-up was given, and status says the engine is ok", async () => {
    expect(readDaemonFile(installed()).port).toBe(installed().ports.first);
    const status = await installed().rerail(["status"]);
    expect(status.status, status.stderr).toBe(0);
    expect(status.stdout).toContain("Engine: ok");
  });

  it("installs every pack recommended for the repository at its candidate version, and asks for no approval", async () => {
    const packs = await recommended();
    expect(packs.size).toBeGreaterThan(0);
    const list = await installed().rerail(["packs", "list"]);
    expect(list.status, list.stderr).toBe(0);
    for (const [npmName, version] of packs) {
      expect(version, npmName).toBe(candidate.packs[npmName]);
      expect(installedPack(npmName).version, npmName).toBe(version);
      expect(list.stdout).toContain(`  ${npmName.slice(PACK_PREFIX.length)}@${version}  `);
    }
    expect(list.stdout).not.toMatch(/approv/iu);
    // Rerail's own packs need no person's approval: the daemon names none that waits.
    const { packs: listed } = await daemonClient(installed()).get<{ packs: Array<{ id: string; approval?: { approved: boolean } }> }>("/api/rule-packs");
    expect(listed.filter((pack) => pack.approval !== undefined && !pack.approval.approved).map((pack) => pack.id)).toEqual([]);
  });

  it("starts the repository in its checkout and runs there every rule the recommended packs start on", async () => {
    const { repositoryKey, rules } = await repositoryRules();
    const context = await daemonClient(installed()).get<{ repository: { setUp: boolean }; clones: Array<{ checkouts: Array<{ checkoutPath: string; state: string }> }> }>("/api/repository", { repository: repositoryKey });
    expect(context.repository.setUp).toBe(true);
    expect(context.clones.flatMap((clone) => clone.checkouts)).toEqual([expect.objectContaining({ checkoutPath: realpathSync(installed().repo), state: "started" })]);
    for (const npmName of (await recommended()).keys()) {
      const packId = npmName.slice(PACK_PREFIX.length);
      const listed = new Map(rules.filter((rule) => rule.source.kind === "pack" && rule.source.id === packId).map((rule) => [rule.rule.id, rule]));
      const shipped = installedPack(npmName).rules;
      expect([...listed.keys()].sort(), packId).toEqual(shipped.map((rule) => rule.id).sort());
      const notRunning = shipped
        .filter((rule) => rule.on !== false)
        .map((rule) => listed.get(rule.id)!)
        .filter((rule) => !rule.on || rule.inactive !== undefined || rule.configError !== null)
        .map((rule) => `${rule.rule.id}: on ${rule.on}, ${rule.inactive?.reason ?? rule.configError ?? ""}`);
      expect(notRunning, packId).toEqual([]);
    }
  });

  it("checks a session in each coding agent with a TypeScript or JavaScript rule of the recommended packs, and has nothing waiting for approval", async () => {
    const api = daemonClient(installed());
    const { rules } = await repositoryRules();
    // A rule that steers here and ships, in the installed pack, an example of what it catches and its fix, both in the
    // folder its pack was added at. One whose examples are TypeScript, then JavaScript, the repository's own languages,
    // so a grammar of theirs that does not load fails here; another language only when no such rule ships.
    const steering = new Map(rules.filter((rule) => rule.source.kind === "pack" && rule.on && rule.mode === "steer" && rule.inactive === undefined).map((rule) => [rule.rule.id, rule.folder]));
    const checked = (rule: PackRule): boolean => {
      const folder = steering.get(rule.id);
      return folder !== undefined && rule.examples !== undefined && inFolder(rule.examples.caught.path, folder) && inFolder(rule.examples.passes.path, folder);
    };
    const languageRank = (rule: PackRule): number => {
      const paths = [rule.examples!.caught.path, rule.examples!.passes.path];
      if (paths.every((path) => /\.tsx?$/u.test(path))) return 0;
      return paths.every((path) => /\.jsx?$/u.test(path)) ? 1 : 2;
    };
    const [rule] = [...(await recommended()).keys()]
      .flatMap((npmName) => installedPack(npmName).rules)
      .filter(checked)
      .sort((a, b) => languageRank(a) - languageRank(b) || a.id.localeCompare(b.id));
    expect(rule, "a steering rule with examples in the recommended packs").toBeDefined();
    const language = languageRank(rule!) < 2 ? "a TypeScript or JavaScript rule" : "no TypeScript or JavaScript rule ships examples, so another language's rule";
    if (languageRank(rule!) === 2) console.warn(`fresh-install: ${language}: ${rule!.id}`);
    const { caught, passes } = rule!.examples!;

    for (const host of HOSTS) {
      const sessionId = `fresh-install-${host}`;
      const session = scriptedSession(installed(), host, sessionId);
      await session.start();
      const { sessions } = await api.get<{ sessions: Array<{ sessionId: string }> }>("/api/sessions");
      expect(sessions.map((recorded) => recorded.sessionId), host).toContain(sessionId);

      const steered = await session.write(caught.path, caught.text);
      expect(steered.steered, `${host} on ${language}, ${rule!.id}'s caught example ${caught.path}:\n${steered.output}`).toBe(true);
      expect(steered.output, host).toContain(rule!.id);
      const fixed = await session.write(passes.path, passes.text);
      expect(fixed.steered, `${host} on ${language}, ${rule!.id}'s fix ${passes.path}:\n${fixed.output}`).toBe(false);
      await session.stop();
    }

    const summary = await installed().rerail(["session", "claude-code", "fresh-install-claude-code"]);
    expect(summary.status, summary.stderr).toBe(0);
    expect(summary.stdout).toContain("Rerail is on in this repo");
    expect(summary.stdout).not.toContain("to approve");
    // The count `rerail session` leaves out at 0 and when it is not known: here it must be known, and 0.
    const presented = await api.get<{ context?: { session: { hud: { awaitingApproval?: number | null } } | null } }>("/api/presentation", {
      repository: realpathSync(installed().repo),
      host: "claude-code",
      sessionId: "fresh-install-claude-code",
      onDemand: "true",
    });
    expect(presented.context?.session?.hud.awaitingApproval).toBe(0);
    expect(rules.filter((each) => each.on && each.approval !== undefined && !each.approval.approved).map((each) => each.rule.id)).toEqual([]);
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
});
