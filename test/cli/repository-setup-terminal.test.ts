/** Set-up in a terminal: the person answers each question there. */
import { EventEmitter } from "node:events";
import { existsSync, mkdirSync, type FSWatcher } from "node:fs";
import { basename, join } from "node:path";
import { setImmediate as setImmediatePromise } from "node:timers/promises";
import { afterEach, describe, expect, it, vi } from "vitest";

// Set-up fetches rule packs through the fake environment's store: this repository's TypeScript pack.
// The pack matcher's scan, passed through and watched: a run that must read no code never scans the repository.
const readsRepository = vi.hoisted(() => vi.fn<(root: string) => void>());
vi.mock("../../src/engine/catalog/rule-pack-matcher.js", async (importOriginal) => {
  const actual = await importOriginal<{ scanRepository: (root: string) => unknown }>();
  return { ...actual, scanRepository: (root: string) => (readsRepository(root), actual.scanRepository(root)) };
});
import { createRerailApi, DatabaseApiStores, operations } from "../../src/api/index.js";
import { runSetup, startRerail } from "../../src/cli/repository-setup.js";
import { TerminalInput, type TerminalInputStream } from "../../src/cli/setup-menu.js";
import { openRerailDatabase, recordCheckout, setUpRepository } from "../../src/engine/index.js";
import { setRepositoryStarted, stopRerail, workspaceStartState } from "../../src/runtime/index.js";
import { installedPackVersion } from "../../src/setup/index.js";
import { removeInstalledPacks } from "../support/installed-packs.js";
import { fakeSetupEnvironment } from "../support/fake-setup-environment.js";
import { removeFixtures, TS_PACKS, fixture, gitRepository, stripAnsi, type Recorded, agentIo, terminalIo, request, selected, enabledRules, expectUntouched, SETUP_TIMEOUT_MS, TYPESCRIPT, offerReview } from "../support/repository-setup.js";
import { stubUserHome } from "../support/user-home.js";

afterEach(async () => {
  readsRepository.mockClear();
  removeInstalledPacks();
  vi.unstubAllEnvs();
  await removeFixtures();
});

describe("set-up in a terminal", { timeout: SETUP_TIMEOUT_MS }, () => {
  it("says yes, starts with the recommended packs, and shows the summary straight away", async () => {
    const setup = await fixture();
    const environment = fakeSetupEnvironment();
    const io = terminalIo(["", "1"]);
    expect(await runSetup(io, request(setup, environment))).toMatchObject({ status: "started" });
    expect(io.left).toEqual([]);
    expect(selected(setup)).toEqual(TS_PACKS);
    expect(io.text()).not.toContain("Enter to see the summary.");
    expect(io.text()).toContain("Try it");
    expect(io.text()).toContain("Good to know");
    expect(io.text()).not.toContain("optional");
    // A person at a terminal gets the dashboard in their browser, which the daemon opens.
    expect(environment.pages).toMatchObject([{ repoRoot: setup.repo, page: "rules", open: "open" }]);
  });

  it("shows the link and says why when no browser can open", async () => {
    const setup = await fixture();
    const io = terminalIo(["", "1"]);
    expect(await runSetup(io, request(setup, fakeSetupEnvironment({ browser: false })))).toMatchObject({ status: "started" });
    expect(stripAnsi(io.text())).toContain("http://127.0.0.1:4737/#rules");
    expect(stripAnsi(io.text())).toContain("Couldn’t open your browser. Run rerail manage in a terminal to open it.");
  });

  it("says which numbers it takes when a typed answer names none, then asks again", async () => {
    const setup = await fixture();
    const io = terminalIo(["9", "maybe", "", "1"]);
    expect(await runSetup(io, request(setup, fakeSetupEnvironment()))).toMatchObject({ status: "started" });
    expect(io.said.map(stripAnsi).filter(text => text === "Type a number from 1 to 3.")).toHaveLength(2);
  });

  it("asks through the terminal's menu where it has one, drawing the answers there and not in the question", async () => {
    const setup = await fixture();
    const frames: string[] = [];
    const picks = [0, 0];
    const io: Recorded = {
      ...terminalIo([]),
      choose: async menu => {
        frames.push(stripAnsi(menu.frame(1)));
        return picks.shift();
      },
    };
    expect(await runSetup(io, request(setup, fakeSetupEnvironment()))).toMatchObject({ status: "started" });
    expect(selected(setup)).toEqual(TS_PACKS);
    expect(frames).toHaveLength(2);
    expect(frames[0]).toMatch(/^  1\. Yes, scan acme-api.*\n❯ 2\. Scan a different repo…/u);
    expect(frames[0]).toMatch(/\n\n↑↓ to move, Enter to choose, or type a number: $/u);
    expect(stripAnsi(io.text())).toContain("Step 1 of 2 · Find rule packs for acme-api?");
    expect(stripAnsi(io.text())).not.toContain("1. Yes, scan acme-api");
  });

  it("stops, as when input ends, when the menu is cancelled", async () => {
    const setup = await fixture();
    const io: Recorded = { ...terminalIo([]), choose: async () => undefined };
    expect(await runSetup(io, request(setup, fakeSetupEnvironment()))).toMatchObject({ status: "cancelled" });
    expectUntouched(setup);
  });

  // One set-up per test: each test's time limit, SETUP_TIMEOUT_MS, is for one, and a loaded Windows run takes up to
  // about 9 s for each.
  describe("numbers the main flow's questions, counting the sessions question only when it is asked", () => {
    it("as two steps where the sessions question was answered before", async () => {
      const setup = await fixture();
      const approved = terminalIo(["", "1"]);
      await runSetup(approved, request(setup, fakeSetupEnvironment()));
      expect(approved.text()).toContain("Step 1 of 2 · Find rule packs for acme-api?");
      expect(approved.text()).toContain("Step 2 of 2 · Start Rerail in acme-api with this rule pack?");
    });

    it("as three steps where it is asked", async () => {
      const fresh = await fixture();
      const asked = terminalIo(["", "", "1"]);
      await runSetup(asked, request(fresh, fakeSetupEnvironment({ sessionsApproved: false })));
      expect(asked.text()).toContain("Step 1 of 3 · OK for Rerail to read your coding agent sessions?");
      expect(asked.text()).toContain("Step 2 of 3 · Find rule packs for acme-api?");
      expect(asked.text()).toContain("Step 3 of 3 · Start Rerail in acme-api with this rule pack?");
    });

    // A folder named with --repo is the go-ahead to read it: no read-repo question to count.
    it("as two steps where it is asked and --repo names the folder", async () => {
      const named = await fixture();
      const other = gitRepository(join(named.root, "landing-page"));
      const repo = terminalIo(["", "1"]);
      await runSetup(repo, request(named, fakeSetupEnvironment({ sessionsApproved: false }), { repo: other }));
      expect(repo.text()).toContain("Step 1 of 2 · OK for Rerail to read your coding agent sessions?");
      expect(repo.text()).toContain("Step 2 of 2 · Start Rerail in landing-page with this rule pack?");
      expect(repo.text()).not.toContain("Find rule packs for");
    });
  });

  it("installs, connects and turns on nothing when the person answers not now", async () => {
    const setup = await fixture();
    const environment = fakeSetupEnvironment();
    const io = terminalIo(["", "3"]);
    expect(await runSetup(io, request(setup, environment))).toEqual({ status: "not-now" });
    expect(io.left).toEqual([]);
    expect(io.text()).toContain("Set-up stopped. No rule packs were installed and nothing was turned on.");
    expect(io.text()).toContain("rerail start");
    expect(environment.connections).toEqual([]);
    expect(installedPackVersion("typescript", environment.packs.home)).toBeNull();
    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("stopped");
    expectUntouched(setup);
  });

  it("reads a different folder instead, leaving this one untouched", async () => {
    const setup = await fixture();
    const other = gitRepository(join(setup.root, "landing-page"));
    const io = terminalIo(["2", join(setup.root, "missing"), other, "1"]);
    await runSetup(io, request(setup, fakeSetupEnvironment()));
    expect(io.text()).toContain(`There is no folder at ${join(setup.root, "missing")}.`);
    expect(workspaceStartState(other, setup.databasePath)).toBe("started");
    expect(selected(setup, other)).toEqual(TS_PACKS);
    expectUntouched(setup);
  });

  it("starts with every pack off when the person picks packs themselves", async () => {
    const setup = await fixture();
    const environment = fakeSetupEnvironment();
    // "I'll pick rule packs myself", then "None for now" from every pack set-up fetched.
    const io = terminalIo(["3", "2"]);
    expect(await runSetup(io, request(setup, environment))).toMatchObject({ status: "started", ruleCount: 0 });
    expect(stripAnsi(io.text())).toContain("Rerail is on in acme-api · no rule packs on yet");
    expect(selected(setup)).toEqual([]);
    expect(enabledRules(setup)).toBe(0);
    expect(environment.connections).toEqual([{ agents: ["claude-code", "cursor"], repoRoot: setup.repo }]);
  });

  it("takes a typed folder where there is no repo", async () => {
    const setup = await fixture();
    const plain = join(setup.root, "downloads");
    mkdirSync(plain);
    const io = terminalIo(["1", setup.repo, "1"]);
    await runSetup(io, request(setup, fakeSetupEnvironment(), { cwd: plain }));
    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("started");
    expect(existsSync(join(plain, ".rerail"))).toBe(false);
  });

  it("numbers the no-repo question as the scan step, and a folder typed there goes straight to the last step", async () => {
    const setup = await fixture();
    const plain = join(setup.root, "downloads");
    mkdirSync(plain);
    // A folder that is not there is asked for again, without changing the count.
    const approved = terminalIo(["1", join(setup.root, "missing"), setup.repo, "1"]);
    await runSetup(approved, request(setup, fakeSetupEnvironment(), { cwd: plain }));
    const steps = (io: Recorded): string[] => stripAnsi(io.text()).match(/Step \d of \d · [^\n]+/gu) ?? [];
    expect(steps(approved)).toEqual(["Step 1 of 2 · Which project do you want to start with?", "Step 2 of 2 · Start Rerail in acme-api with this rule pack?"]);
    expect(approved.text()).toContain("There is no folder at");

    const fresh = await fixture();
    const elsewhere = join(fresh.root, "downloads");
    mkdirSync(elsewhere);
    const asked = terminalIo(["", "1", fresh.repo, "1"]);
    await runSetup(asked, request(fresh, fakeSetupEnvironment({ sessionsApproved: false }), { cwd: elsewhere }));
    expect(steps(asked)).toEqual([
      "Step 1 of 3 · OK for Rerail to read your coding agent sessions?",
      "Step 2 of 3 · Which project do you want to start with?",
      "Step 3 of 3 · Start Rerail in acme-api with this rule pack?",
    ]);

    // A `--repo` folder that is not there asks which project, counted the same way.
    const third = await fixture();
    const named = terminalIo(["1", third.repo, "1"]);
    await runSetup(named, request(third, fakeSetupEnvironment(), { cwd: third.root, repo: join(third.root, "missing") }));
    expect(steps(named)).toEqual(["Step 1 of 2 · Which project do you want to start with?", "Step 2 of 2 · Start Rerail in acme-api with this rule pack?"]);
  });

  it("counts only the questions it will ask: no scan step where an earlier set-up offered the review", async () => {
    const setup = await fixture();
    offerReview(setup);
    const io = terminalIo(["", "1"]);
    expect(await runSetup(io, request(setup, fakeSetupEnvironment({ sessionsApproved: false })))).toMatchObject({ status: "started" });
    expect(stripAnsi(io.text()).match(/Step \d of \d · [^\n]+/gu)).toEqual([
      "Step 1 of 2 · OK for Rerail to read your coding agent sessions?",
      "Step 2 of 2 · Start Rerail in acme-api with this rule pack?",
    ]);
  });

  it("numbers the no-repo question as the scan step when --repo names the home folder", async () => {
    const setup = await fixture();
    const home = join(setup.root, "user");
    mkdirSync(home);
    stubUserHome(home);
    const io = terminalIo(["1", setup.repo, "1"]);
    expect(await runSetup(io, request(setup, fakeSetupEnvironment(), { cwd: setup.root, repo: home }))).toMatchObject({ status: "started" });
    expect(io.text()).toContain("Start Rerail inside a repository, not your home folder.");
    expect(stripAnsi(io.text()).match(/Step \d of \d · [^\n]+/gu)).toEqual([
      "Step 1 of 2 · Which project do you want to start with?",
      "Step 2 of 2 · Start Rerail in acme-api with this rule pack?",
    ]);
  });

  it("refuses the home folder typed at the folder prompt, from either question that offers one", async () => {
    const setup = await fixture();
    const home = join(setup.root, "user");
    mkdirSync(home);
    stubUserHome(home);
    const plain = join(setup.root, "downloads");
    mkdirSync(plain);
    const environment = fakeSetupEnvironment();

    // Where there is no repo ("Type the folder…"), and instead of the repo set-up ran in ("Scan a different repo…").
    const noRepo = terminalIo(["1", "~"]);
    expect(await runSetup(noRepo, request(setup, environment, { cwd: plain }))).toEqual({ status: "cancelled" });
    const otherFolder = terminalIo(["2", home]);
    expect(await runSetup(otherFolder, request(setup, environment))).toEqual({ status: "cancelled" });
    for (const io of [noRepo, otherFolder]) {
      expect(io.text()).toContain("Start Rerail inside a repository, not your home folder.");
      expect(io.text()).toContain("Which project do you want to start with?");
    }
    expect(readsRepository).not.toHaveBeenCalled();
    expect(existsSync(setup.databasePath)).toBe(false);
  });

  it("skips for now where there is no repo: connected, on nowhere", async () => {
    const setup = await fixture();
    const plain = join(setup.root, "downloads");
    mkdirSync(plain);
    const environment = fakeSetupEnvironment();
    const io = terminalIo(["2"]);
    expect(await runSetup(io, request(setup, environment, { cwd: plain }))).toEqual({ status: "skipped" });
    expect(io.text()).toContain("Open a new session in one of your repos and type /rerail-start.");
    expect(environment.connections).toEqual([{ agents: ["claude-code", "cursor"], repoRoot: undefined }]);
    expect(existsSync(setup.databasePath)).toBe(false);
  });

  it("shows the summary when input ends as soon as Rerail is on", async () => {
    const setup = await fixture();
    const io = terminalIo(["", "1"]);
    expect(await runSetup(io, request(setup, fakeSetupEnvironment()))).toMatchObject({ status: "started" });
    expect(io.text()).toContain("Manage    http://127.0.0.1:4737/");
  });

  it("reports a cancelled first start, and refuses a folder that is not there", async () => {
    const setup = await fixture();
    const environment = fakeSetupEnvironment();
    const report = await startRerail(setup.repo, terminalIo([]), { databasePath: setup.databasePath, environment });
    expect(report).toMatchObject({ previous: "stopped", setUpRan: true, cancelled: true });
    expectUntouched(setup);

    const missing = join(setup.root, "acme-apu");
    await expect(startRerail(missing, terminalIo(["3"]), { databasePath: setup.databasePath, environment })).rejects.toThrow("There is no folder at");
    expect(existsSync(missing)).toBe(false);
  });

  it("changes nothing when input ends before an answer", async () => {
    const setup = await fixture();
    const environment = fakeSetupEnvironment();
    expect(await runSetup(terminalIo(["1"]), request(setup, environment))).toEqual({ status: "cancelled" });
    expectUntouched(setup);
    expect(existsSync(setup.databasePath)).toBe(false);
    expect(environment.connections).toEqual([]);
  });

  it("does not set a stopped repository up again", async () => {
    const setup = await fixture();
    await runSetup(agentIo(), request(setup, fakeSetupEnvironment(), { answer: "start", repo: setup.repo, packs: TYPESCRIPT }));
    stopRerail(setup.repo, agentIo(), { databasePath: setup.databasePath });
    const io = terminalIo([]);
    expect(await runSetup(io, request(setup, fakeSetupEnvironment()))).toMatchObject({ status: "stopped" });
    expect(io.text()).toContain("Rerail is set up in acme-api, and stopped there. Start it again with rerail start.");
    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("stopped");
  });
});

/** A minimal silent TTY stream for driving `TerminalInput` while an external start resolves its menu. */
function silentTty(): TerminalInputStream & { raw: boolean[] } {
  const stream = Object.assign(new EventEmitter(), {
    raw: [] as boolean[],
    setRawMode(raw: boolean) { stream.raw.push(raw); },
    setEncoding() {},
    pause() {},
    resume() {},
  });
  return stream;
}

/** A fake `fs.watch` for deterministic `externalStartWatch` tests: `notify()` delivers a `-wal` notice and flushes it. */
function fakeDatabaseWatch(databasePath: string): {
  readonly externalStartWatch: { readonly watch: typeof import("node:fs").watch; readonly beatMs: number };
  notify(): Promise<void>;
} {
  const listeners: Array<(event: string, filename: string | null) => void> = [];
  const watch = ((_path: unknown, _options: unknown, listener?: (event: string, filename: string | null) => void) => {
    if (listener !== undefined) listeners.push(listener);
    return Object.assign(new EventEmitter(), { close() {} }) as unknown as FSWatcher;
  }) as unknown as typeof import("node:fs").watch;
  const wal = `${basename(databasePath)}-wal`;
  return {
    externalStartWatch: { watch, beatMs: 60_000 },
    async notify() {
      for (const listener of listeners) listener("change", wal);
      // Let `databaseChangeFeed`'s `setImmediate` flush run `check()`.
      await setImmediatePromise();
      await setImmediatePromise();
    },
  };
}

describe("external start resolves a waiting terminal prompt", { timeout: SETUP_TIMEOUT_MS }, () => {
  it("resolves a waiting confirm menu when POST /api/repository/start starts a recorded-but-not-set-up repository", async () => {
    const setup = await fixture();
    // Recorded but not set up, and stopped (review offered lands straight on "Start Rerail in acme-api?").
    const { repositoryKey } = offerReview(setup);
    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("stopped");

    const stores = new DatabaseApiStores(setup.databasePath, {
      health: () => ({ pid: process.pid, database: { path: setup.databasePath, exists: true }, native: { ok: true } }),
      origin: () => "http://127.0.0.1:4737",
    });
    const app = createRerailApi(stores, operations, { version: "0.0.0-test" });

    const tty = silentTty();
    const written: string[] = [];
    const said: string[] = [];
    const menuDrawn = Promise.withResolvers<void>();
    const input = new TerminalInput(tty, text => {
      written.push(text);
      if (text.includes("Yes, start Rerail")) menuDrawn.resolve();
    }, () => {}, () => 80, async () => { await setImmediatePromise(); });
    const io: Recorded = {
      lane: "terminal",
      said,
      say: text => { said.push(text); },
      ask: (prompt, signal) => input.line(prompt, signal),
      choose: (menu, signal) => input.choose(menu, signal),
      text: () => said.join("\n"),
    };
    const dbWatch = fakeDatabaseWatch(setup.databasePath);
    const environment = fakeSetupEnvironment();
    try {
      const pending = startRerail(setup.repo, io, {
        databasePath: setup.databasePath,
        environment,
        externalStartWatch: dbWatch.externalStartWatch,
      });
      await menuDrawn.promise;

      const response = await app.request("/api/repository/start", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ repository: repositoryKey, scope: "repository" }),
      });
      expect(response.status).toBe(200);
      expect(await response.json()).toMatchObject({ repository: { state: "not-set-up", started: true, setUp: false } });
      await dbWatch.notify();

      const report = await pending;
      expect(report).toMatchObject({ previous: "stopped", setUpRan: true, cancelled: false, status: "started" });
      expect(tty.raw.at(-1)).toBe(false);
      expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("started");
      expect(selected(setup)).toEqual(TS_PACKS);
      expect(stripAnsi(io.text())).toContain("Rerail was started in acme-api outside this terminal");
      expect(stripAnsi(io.text())).toContain("Rerail is on in acme-api");
      // Started from the dashboard, so the CLI prints the link without popping open a second browser tab.
      expect(environment.pages).toMatchObject([{ repoRoot: setup.repo, page: "rules", open: "link" }]);
    } finally {
      input.close();
      stores.close();
    }
  });

  it("keeps an external set-up's packs when the repository is set up and started from outside while waiting on read-repo", async () => {
    const setup = await fixture();
    const database = openRerailDatabase(setup.databasePath);
    const { repositoryKey } = recordCheckout(database, setup.repo, "person");
    database.$client.close();

    const dbWatch = fakeDatabaseWatch(setup.databasePath);
    const promptWaiting = Promise.withResolvers<void>();
    const said: string[] = [];
    const io: Recorded = {
      lane: "terminal",
      said,
      say: text => { said.push(text); },
      choose: (_menu, signal) => new Promise(resolve => {
        promptWaiting.resolve();
        if (signal?.aborted) { resolve(undefined); return; }
        signal?.addEventListener("abort", () => resolve(undefined), { once: true });
      }),
      text: () => said.join("\n"),
    };
    const environment = fakeSetupEnvironment();
    const pending = startRerail(setup.repo, io, {
      databasePath: setup.databasePath,
      environment,
      externalStartWatch: dbWatch.externalStartWatch,
    });
    await promptWaiting.promise;

    // Dashboard (or another terminal) sets up the repo with no packs and starts it.
    const writer = openRerailDatabase(setup.databasePath);
    try {
      setUpRepository(writer, repositoryKey, { packs: [] });
      setRepositoryStarted(writer, repositoryKey, true);
    } finally {
      writer.$client.close();
    }
    await dbWatch.notify();

    const report = await pending;
    expect(report).toMatchObject({ setUpRan: true, cancelled: false, status: "started" });
    expect(readsRepository).not.toHaveBeenCalled();
    expect(selected(setup)).toEqual([]);
    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("started");
    expect(environment.connections).toEqual([{ agents: ["claude-code", "cursor"], repoRoot: setup.repo }]);
    expect(stripAnsi(io.text())).toContain("Rerail was started in acme-api outside this terminal.");
    expect(environment.pages).toMatchObject([{ repoRoot: setup.repo, page: "rules", open: "link" }]);
  });

  it("leaves a waiting read-repo prompt open when started without set-up from outside, resolving only once set up", async () => {
    const setup = await fixture();
    const database = openRerailDatabase(setup.databasePath);
    const { repositoryKey } = recordCheckout(database, setup.repo, "person");
    database.$client.close();

    const dbWatch = fakeDatabaseWatch(setup.databasePath);
    const promptWaiting = Promise.withResolvers<AbortSignal | undefined>();
    const said: string[] = [];
    const io: Recorded = {
      lane: "terminal",
      said,
      say: text => { said.push(text); },
      choose: (_menu, signal) => new Promise(resolve => {
        promptWaiting.resolve(signal);
        if (signal?.aborted) { resolve(undefined); return; }
        signal?.addEventListener("abort", () => resolve(undefined), { once: true });
      }),
      text: () => said.join("\n"),
    };
    const environment = fakeSetupEnvironment();
    const pending = startRerail(setup.repo, io, {
      databasePath: setup.databasePath,
      environment,
      externalStartWatch: dbWatch.externalStartWatch,
    });
    const signal = await promptWaiting.promise;

    // Starting without set-up (`not-set-up`) must not write agent config or mark the repo set up from read-repo.
    const startWriter = openRerailDatabase(setup.databasePath);
    try {
      setRepositoryStarted(startWriter, repositoryKey, true);
    } finally {
      startWriter.$client.close();
    }
    await dbWatch.notify();
    expect(signal?.aborted).toBe(false);
    expect(readsRepository).not.toHaveBeenCalled();
    expect(environment.connections).toEqual([]);
    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("not-set-up");

    // Once set up externally, state becomes `started` and the prompt resolves cleanly.
    const setUpWriter = openRerailDatabase(setup.databasePath);
    try {
      setUpRepository(setUpWriter, repositoryKey, { packs: [] });
    } finally {
      setUpWriter.$client.close();
    }
    await dbWatch.notify();

    const report = await pending;
    expect(report).toMatchObject({ setUpRan: true, cancelled: false, status: "started", ruleCount: 0 });
    expect(readsRepository).not.toHaveBeenCalled();
    expect(selected(setup)).toEqual([]);
    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("started");
    expect(environment.connections).toEqual([{ agents: ["claude-code", "cursor"], repoRoot: setup.repo }]);
    expect(environment.pages).toMatchObject([{ repoRoot: setup.repo, page: "rules", open: "link" }]);
  });

  it("does not auto-resolve at the confirm question when the repository was already not-set-up before start ran, until set up externally", async () => {
    const setup = await fixture();
    const database = openRerailDatabase(setup.databasePath);
    const { repositoryKey } = recordCheckout(database, setup.repo, "person");
    setRepositoryStarted(database, repositoryKey, true);
    database.$client.close();
    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("not-set-up");

    const other = gitRepository(join(setup.root, "other-repo"));
    const dbWatch = fakeDatabaseWatch(setup.databasePath);
    const confirmWaiting = Promise.withResolvers<AbortSignal | undefined>();
    const said: string[] = [];
    let promptCount = 0;
    const io: Recorded = {
      lane: "terminal",
      said,
      say: text => { said.push(text); },
      choose: (menu, signal) => {
        promptCount += 1;
        // Advance past read-repo so the test exercises confirmLoop (`resolveOnNotSetUp: true`).
        if (promptCount === 1) return Promise.resolve(0);
        expect(stripAnsi(menu.frame(0))).toContain("Yes, start Rerail");
        return new Promise(resolve => {
          confirmWaiting.resolve(signal);
          if (signal?.aborted) { resolve(undefined); return; }
          signal?.addEventListener("abort", () => resolve(undefined), { once: true });
        });
      },
      text: () => said.join("\n"),
    };
    const environment = fakeSetupEnvironment();
    const pending = startRerail(setup.repo, io, {
      databasePath: setup.databasePath,
      environment,
      externalStartWatch: dbWatch.externalStartWatch,
    });
    const signal = await confirmWaiting.promise;
    expect(signal?.aborted).toBe(false);

    // Starting a different repository does not resolve acme-api's confirm prompt, even after the watcher handles the commit.
    const writer = openRerailDatabase(setup.databasePath);
    try {
      const otherCheckout = recordCheckout(writer, other, "person");
      setUpRepository(writer, otherCheckout.repositoryKey, { packs: [] });
      setRepositoryStarted(writer, otherCheckout.repositoryKey, true);
    } finally {
      writer.$client.close();
    }
    await dbWatch.notify();
    expect(signal?.aborted).toBe(false);

    // Completing set-up for acme-api itself (while already started) transitions it to "started" and resolves the prompt.
    const setUpWriter = openRerailDatabase(setup.databasePath);
    try {
      setUpRepository(setUpWriter, repositoryKey, { packs: [] });
    } finally {
      setUpWriter.$client.close();
    }
    await dbWatch.notify();

    const report = await pending;
    expect(report).toMatchObject({ previous: "not-set-up", setUpRan: true, cancelled: false, status: "started" });
    expect(selected(setup)).toEqual([]);
    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("started");
  });

  it("leaves the Change rule packs prompt open on an outside not-set-up start, resolving only once set up", async () => {
    const setup = await fixture();
    const { repositoryKey } = offerReview(setup);
    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("stopped");

    const dbWatch = fakeDatabaseWatch(setup.databasePath);
    const askWaiting = Promise.withResolvers<AbortSignal | undefined>();
    const said: string[] = [];
    const io: Recorded = {
      lane: "terminal",
      said,
      say: text => { said.push(text); },
      // Pick "2. Change rule packs…" so the person is typing custom packs rather than confirming the offered set.
      choose: async () => 1,
      ask: (_prompt, signal) => new Promise(resolve => {
        askWaiting.resolve(signal);
        if (signal?.aborted) { resolve(undefined); return; }
        signal?.addEventListener("abort", () => resolve(undefined), { once: true });
      }),
      text: () => said.join("\n"),
    };
    const environment = fakeSetupEnvironment();
    const pending = startRerail(setup.repo, io, {
      databasePath: setup.databasePath,
      environment,
      externalStartWatch: dbWatch.externalStartWatch,
    });
    const signal = await askWaiting.promise;

    // Outside start without set-up must not install the declined recommended packs.
    const startWriter = openRerailDatabase(setup.databasePath);
    try {
      setRepositoryStarted(startWriter, repositoryKey, true);
    } finally {
      startWriter.$client.close();
    }
    await dbWatch.notify();
    expect(signal?.aborted).toBe(false);
    expect(selected(setup)).toEqual([]);
    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("not-set-up");

    // Once set up externally, state becomes `started` and the prompt resolves keeping the external set-up.
    const setUpWriter = openRerailDatabase(setup.databasePath);
    try {
      setUpRepository(setUpWriter, repositoryKey, { packs: [] });
    } finally {
      setUpWriter.$client.close();
    }
    await dbWatch.notify();

    const report = await pending;
    expect(report).toMatchObject({ setUpRan: true, cancelled: false, status: "started", ruleCount: 0 });
    expect(selected(setup)).toEqual([]);
    expect(workspaceStartState(setup.repo, setup.databasePath)).toBe("started");
    expect(environment.connections).toEqual([{ agents: ["claude-code", "cursor"], repoRoot: setup.repo }]);
  });
});
