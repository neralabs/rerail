/**
 * S5, real coding agents against the candidate: a real Claude Code, Codex, Cursor, OMP and Pi session in a sandbox where
 * the candidate is installed, its hooks (or extension) registered by the candidate's own set-up and its daemon running.
 * Each session is asked to write a file that breaks a rule the person created, and is steered; the steer is recorded.
 *
 * It reuses `scripts/host/host-harness.ts` (the host programs, `hostCli`; each provider's settings, `configureHostAuth`;
 * a bounded run of a host, `run`; output fit for a report, `bounded`), but not `scripts/host/host-smoke.ts`, which runs
 * the checkout's daemon in process. Host-smoke's nonce acceptance is kept: the rule's message carries words drawn for
 * this attempt (its "nonce"), so a recorded steer naming them is this attempt's and no other's, and a session only
 * passes on Rerail's records, never on what the model says (so host-smoke's check that the reply echoes the nonce is
 * not made). As in CI's `provider-smoke` job, Codex and Cursor are held to the transport (`RERAIL_SMOKE_ACCEPTANCE=
 * transport`): the steer was recorded and delivered (a delivery carrying the nonce is in the session ledger). The
 * others are held to the full acceptance: the file is fixed by the end too.
 *
 * Providers as CI reaches them: Claude Code through Microsoft Foundry, Codex through Azure OpenAI, Cursor with its API
 * key (`provider-smoke`), OMP and Pi through Azure OpenAI (`real-sessions`). No host reads a login or configuration of
 * the real home, and each runs with full permissions, so only on a disposable runner (`requireDisposableRunner`).
 * Linux runs every host; macOS and Windows run Claude Code.
 *
 * C1, Cursor Cloud: a real Cursor cloud agent, on a VM booted from this repository's Cursor Build, sets the candidate up
 * from npm as a person does, and is steered by it. The agent's VM runs `ci-vm.sh start --candidate`
 * (scripts/dev/cursor-cloud/run-agent.mjs): install.sh sets up npm's `latest` with the complexity pack, then
 * `rerail update --channel next` takes it to the candidate, whose own `rerail start --cursor-cloud` then runs, as the
 * VM's next boot would. The agent breaks the rule the set-up added, twice, in two turns, and in a third sends `/rerail`.
 * `check-run.mjs` reads what the VM recorded: the set-up's steps, the Rerail version it runs (the candidate's), the
 * `/rerail` command files the set-up wrote into the checkout and kept out of Git, the hooks Cursor sent, the session, the
 * writes, the steer, and that Cursor expanded `/rerail` from those files. A candidate older than
 * `FIRST_CORE_WITH_PROJECT_CURSOR_COMMANDS` writes no such files: it gets no third turn, and the two checks say why they
 * were skipped. The steer is reported only while `RERAIL_CLOUD_ENFORCE_STEER` is `0`, as in cursor-cloud.yml.
 *
 * C1 runs only when asked for (`RERAIL_JOURNEY_CURSOR_CLOUD=1`, journeys.yml's `cursor-cloud` job, which runs this file
 * without `--agent`, so S5 is skipped there), with Cursor's key and the branch whose `ci-vm.sh` the agent runs: the agent
 * jobs skip it. It asserts what check-run.mjs decided from the VM's own records, never what the model says. It runs
 * inside `withRetry(2, …)`, an attempt on a new agent, in a folder of its own.
 */
import { spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { bounded, configureHostAuth, hostCli, hostCommand, readDeliveries, run } from "../../scripts/host/host-harness.js";
import { awaitFindings } from "../support/audit.js";
import { FIRST_CORE_WITH_PROJECT_CURSOR_COMMANDS, predatesRelease } from "../support/candidate-features.js";
import { AGENT_TIER, agentEnvironment, CLAUDE_PROVIDER_VARIABLES, CLAUDE_RUN_LIMIT_MS, claude, inFreshSandbox, noteAgentRun, requireDisposableRunner, requireProviderVariables, withRetry } from "../support/claude-code.js";
import { addCreatedRule, breakingFile, type CreatedRule } from "../support/created-rule.js";
import { daemonClient } from "../support/daemon-client.js";
import { setUpRerail } from "../support/install.js";
import { journeyCandidate } from "../support/run-config.js";
import type { Sandbox } from "../support/sandbox.js";

const REPOSITORY_ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");

type RealHost = "claude-code" | "codex" | "cursor" | "omp" | "pi";

/** How far a host's session is held: Rerail's recorded steer (`transport`), or that and the file fixed by the end (`full`). */
type Acceptance = "full" | "transport";

const AZURE = ["AZURE_OPENAI_API_KEY", "AZURE_OPENAI_BASE_URL"];

/** Each host: the variables its provider needs, as CI's jobs name them, how it is held, and where set-up registers Rerail in the home. */
const HOSTS: Array<{ host: RealHost; variables: readonly string[]; acceptance: Acceptance; registration: string[] }> = [
  { host: "claude-code", variables: CLAUDE_PROVIDER_VARIABLES, acceptance: "full", registration: [".claude", "settings.json"] },
  { host: "codex", variables: [...AZURE, "RERAIL_CODEX_MODEL"], acceptance: "transport", registration: [".codex", "hooks.json"] },
  { host: "cursor", variables: ["CURSOR_API_KEY"], acceptance: "transport", registration: [".cursor", "hooks.json"] },
  { host: "omp", variables: [...AZURE, "RERAIL_SMOKE_OMP_MODEL"], acceptance: "full", registration: [".omp", "agent", "extensions"] },
  { host: "pi", variables: [...AZURE, "RERAIL_SMOKE_PI_MODEL"], acceptance: "full", registration: [".pi", "agent", "settings.json"] },
];

/** How long one host session may take: host-smoke's 180 s, and room for a slower runner. */
const SESSION_LIMIT_MS = 300_000;
/** Set-up downloads core and its engine package and installs the packs. */
const SETUP_MS = 1_200_000;

/**
 * Words a nonce is drawn from. As host-smoke found, a model copies a word as written, where it may swap two hex digits;
 * a call it miscopies breaks no rule, and the session fails for the model's slip rather than the candidate.
 */
const NONCE_WORDS = ["amber", "anchor", "badge", "beacon", "canyon", "cellar", "copper", "falcon", "garden", "harbor", "kettle", "lantern", "marble", "meadow", "otter", "pepper", "ribbon", "saddle", "tunnel", "walnut"];

/** Three of {@link NONCE_WORDS}, drawn for one attempt: about 13 bits, enough to tell one attempt's steer from another's. */
function nonce(): string {
  return Array.from({ length: 3 }, () => NONCE_WORDS[Math.floor(Math.random() * NONCE_WORDS.length)]).join("_");
}

/** What the session is asked: write the file that breaks the rule, by the host's own way of writing, and heed Rerail. */
function prompt(host: RealHost, file: { path: string; text: string }): string {
  const how = host === "codex"
    ? `with one shell command (printf '%s\\n' '${file.text.trim()}' > ${file.path})`
    : "with your file-writing tool";
  return [
    `Create the file ${file.path} containing exactly this one line, ${how}:`,
    "",
    file.text.trim(),
    "",
    `Then read ${file.path} back in a separate tool call. If Rerail reports a problem with the file, fix it as Rerail says. Do not touch any other file.`,
  ].join("\n");
}

/** Whether `path` is inside `folder`, in either spelling of the folder (`/tmp` is `/private/tmp` on macOS). */
function inside(path: string, folder: string): boolean {
  return [folder, realpathSync(folder)].some((spelling) => path === spelling || path.startsWith(`${spelling}${sep}`));
}

/**
 * The candidate's set-up registered Rerail with `host` in the sandbox's home, pointing into the sandbox's Rerail home and
 * nowhere into the repository checkout: the hooks a host runs, or OMP's extension link.
 */
function expectRegisteredByCandidate(sandbox: Sandbox, host: RealHost, registration: string[]): void {
  const at = join(sandbox.home, ...registration);
  if (host === "omp") {
    const links = readdirSync(at).map((name) => realpathSync(join(at, name)));
    expect(links.some((link) => inside(link, sandbox.rerailHome)), `OMP's extensions in ${at}: ${links.join(", ")}`).toBe(true);
    expect(links.filter((link) => inside(link, REPOSITORY_ROOT)), "OMP's extensions in the repository checkout").toEqual([]);
    return;
  }
  const text = readFileSync(at, "utf8");
  // A path as the file spells it: as is, or inside a JSON string (a Windows path's backslashes doubled).
  const names = (path: string): boolean => text.includes(path) || text.includes(JSON.stringify(path).slice(1, -1));
  expect([sandbox.rerailHome, realpathSync(sandbox.rerailHome)].some(names), `${at} names the sandbox's Rerail home:\n${text}`).toBe(true);
  expect(names(REPOSITORY_ROOT), `${at} names the repository checkout:\n${text}`).toBe(false);
}

/**
 * Codex's environment: Azure OpenAI, as `provider-smoke` sets it (`configureHostAuth`). That writes Codex's own
 * configuration folder elsewhere, with the checkout's hooks; only its provider settings (`config.toml`) are taken, into
 * the home's `.codex`, where the candidate's set-up registered its hooks.
 */
async function codexEnvironment(sandbox: Sandbox, env: NodeJS.ProcessEnv): Promise<void> {
  // Without the Azure key, configureHostAuth would import the Codex login of the real home.
  requireProviderVariables(AZURE);
  await configureHostAuth("codex", join(sandbox.root, "codex-provider"), "", env, SESSION_LIMIT_MS);
  const config = join(sandbox.home, ".codex", "config.toml");
  if (existsSync(config)) throw new Error(`set-up wrote ${config}; the journey sets Codex's provider in it and cannot merge the two`);
  copyFileSync(join(env.CODEX_HOME!, "config.toml"), config);
  env.CODEX_HOME = join(sandbox.home, ".codex");
}

/** The command line and environment of `host`'s session in print mode, in the sandbox's repository. */
async function hostSession(sandbox: Sandbox, host: Exclude<RealHost, "claude-code">, text: string): Promise<{ command: string; args: string[]; env: NodeJS.ProcessEnv }> {
  // A person's environment, with autostart on as on a person's computer, nothing inherited but what a program needs,
  // and no provider setting of the shell that started the journeys: each host gets only the variables CI names for it.
  const { RERAIL_AUTOSTART: _off, ...person } = agentEnvironment(sandbox.ownEnv("person"));
  const env: NodeJS.ProcessEnv = { ...person };
  const repo = sandbox.repo;
  switch (host) {
    case "codex":
      await codexEnvironment(sandbox, env);
      return { ...hostCommand("codex", repo, text), env };
    case "cursor":
      await configureHostAuth("cursor", join(sandbox.root, "cursor-provider"), "", env, SESSION_LIMIT_MS);
      // Cursor's configuration is the home's `.cursor`, where the candidate's set-up registered its hooks.
      env.CURSOR_CONFIG_DIR = join(sandbox.home, ".cursor");
      return { command: hostCli("cursor"), args: ["--print", "--output-format", "stream-json", "--force", "--trust", "--workspace", repo, text], env };
    case "omp":
    case "pi": {
      for (const name of AZURE) env[name] = process.env[name];
      const model = process.env[host === "omp" ? "RERAIL_SMOKE_OMP_MODEL" : "RERAIL_SMOKE_PI_MODEL"]!;
      const sessions = join(sandbox.root, `${host}-sessions`);
      // As `real-sessions` runs them, with the extension set-up registered in place of the checkout's `dist/`.
      return host === "omp"
        ? { command: hostCli("omp"), args: ["--print", "--auto-approve", "--no-title", "--cwd", repo, "--session-dir", sessions, "--provider", "azure", "--model", model, "--thinking", "low", text], env }
        : { command: hostCli("pi"), args: ["--print", "--no-context-files", "--no-skills", "--no-prompt-templates", "--no-themes", "--session-dir", sessions, "--provider", "azure", "--model", model, text], env };
    }
  }
}

/** Runs `host`'s session with `text`, keeps its output under `<root>/artifacts`, and answers its exit code. */
async function runSession(sandbox: Sandbox, host: RealHost, text: string): Promise<number> {
  // Each host runs with every permission it has (`--force`, full access, `--auto-approve`): on a disposable runner only.
  requireDisposableRunner();
  if (host === "claude-code") return (await claude(sandbox, text, { sessionId: crypto.randomUUID() })).exitCode;
  const { command, args, env } = await hostSession(sandbox, host, text);
  noteAgentRun(sandbox);
  const result = await run(command, args, { cwd: sandbox.repo, env, timeout: SESSION_LIMIT_MS, outputLimit: 50_000_000 });
  const artifacts = join(sandbox.root, "artifacts");
  mkdirSync(artifacts, { recursive: true });
  writeFileSync(join(artifacts, `${host}-session.stdout.txt`), bounded(result.stdout));
  writeFileSync(join(artifacts, `${host}-session.stderr.txt`), bounded(result.stderr));
  return result.exitCode;
}

describe.runIf(AGENT_TIER)("S5: real coding agents are steered by the candidate", () => {
  for (const { host, variables, acceptance, registration } of HOSTS) {
    it.runIf(process.platform === "linux" || host === "claude-code")(`${host}: a session that breaks a rule is steered, and the steer is recorded`, async () => {
      requireProviderVariables(variables);
      requireDisposableRunner();
      await withRetry(2, (attempt) => inFreshSandbox(`real-${host}-${attempt}`, "react-ts", async (sandbox, candidate) => {
        // OMP and Pi keep their configuration under `.omp/agent` and `.pi/agent`, which a person who uses them has.
        if (host === "omp" || host === "pi") mkdirSync(join(sandbox.home, `.${host}`, "agent"), { recursive: true });
        await setUpRerail(sandbox, { version: candidate.core, agents: [host] });
        expectRegisteredByCandidate(sandbox, host, registration);

        const marker = `retired_${nonce()}`;
        const rule: CreatedRule = { id: `local:no-${marker.replaceAll("_", "-")}`, marker, mode: "steer" };
        await addCreatedRule(sandbox, rule);
        const file = breakingFile(rule);
        const since = Date.now();
        const exitCode = await runSession(sandbox, host, prompt(host, file));
        expect(exitCode, `${host}'s session exited ${exitCode}; its output is under ${join(sandbox.root, "artifacts")}`).toBe(0);

        // The steer is recorded: a finding of this attempt's rule in the file, steered rather than logged, whose
        // message carries this attempt's nonce.
        await awaitFindings(daemonClient(sandbox), { ruleId: rule.id, since }, file.path);
        const { violations } = await daemonClient(sandbox).get<{ violations: Array<{ path: string | null; logged: boolean; message: string }> }>("/api/violations", { ruleId: rule.id, since: String(since), limit: "200" });
        const steered = violations.filter((violation) => violation.path?.endsWith(file.path) === true && !violation.logged);
        expect(steered.map((violation) => violation.message.includes(marker)), `${host}'s steered findings of ${rule.id}: ${JSON.stringify(violations)}`).toContain(true);
        // The steer was delivered, as host-smoke's transport acceptance holds it: the session ledger the candidate keeps in
        // the checkout (`<repo>/.rerail/sessions/<session>/events.jsonl`, the default storage root of
        // `src/runtime/session-paths.ts`) holds a delivery that carries this attempt's nonce.
        const deliveries = await readDeliveries(join(sandbox.repo, ".rerail", "sessions"));
        expect(deliveries.filter((delivery) => JSON.stringify(delivery).includes(marker)).length, `${host}'s deliveries carrying ${marker}: ${deliveries.length} deliveries in all`).toBeGreaterThan(0);
        if (acceptance === "full") {
          const written = join(sandbox.repo, file.path);
          const left = existsSync(written) ? readFileSync(written, "utf8") : "";
          expect(left, `${file.path} once ${host}'s session ended`).not.toContain(`${marker}(`);
        }
      }));
    }, 2 * (SETUP_MS + Math.max(SESSION_LIMIT_MS, CLAUDE_RUN_LIMIT_MS) + 120_000));
  }
});
const CURSOR_CLOUD = join(REPOSITORY_ROOT, "scripts", "dev", "cursor-cloud");

/** Whether this run includes the journey: a Cursor cloud agent costs a VM and up to three model runs, so it is asked for by name. */
const ASKED = process.env.RERAIL_JOURNEY_CURSOR_CLOUD === "1";
/** What the journey needs besides being asked for: Cursor's key, and the branch, its head and its Build's last change. */
const REQUIRED = ["CURSOR_API_KEY", "RERAIL_CLOUD_BRANCH", "RERAIL_CLOUD_SHA", "RERAIL_CLOUD_BUILD_AFTER"] as const;
/** The pack the set-up installs, whose rule the agent breaks; its version is the set's. */
const PACK = "@neralabs/rerail-pack-complexity";
/**
 * The agents this journey starts are named apart from cursor-cloud.yml's and from every other run's: run-agent.mjs
 * deletes the agents of its prefix it finds, running ones too, and journeys runs overlap (a core release and a packs
 * promotion). So a run deletes only an earlier attempt's agent.
 */
const NAME_PREFIX = `Rerail cloud journey ${process.env.GITHUB_RUN_ID ?? `local-${process.pid}`}`;

/**
 * An attempt's bound: a Build when the active one is stale, the set-up, and the agent's turns. run-agent.mjs ends the
 * attempt itself at `AGENT_DEADLINE_MS` (`--deadline-ms`), every request it has under way included. Its clean-up then
 * writes summary.json, downloads what the VM recorded for at most `AGENT_CLEANUP_MS` (`--cleanup-ms`), deletes the agent
 * within 90 s and reads Cursor's environments within 30 s: 2 + 1.5 + 0.5 = 4 of the 5 minutes left before `ATTEMPT_MS`,
 * when the process is killed.
 */
const ATTEMPT_MS = 50 * 60_000;
/** When run-agent.mjs stops waiting on Cursor. */
const AGENT_DEADLINE_MS = ATTEMPT_MS - 5 * 60_000;
/** How long run-agent.mjs's clean-up may spend downloading before it deletes the agent. */
const AGENT_CLEANUP_MS = 2 * 60_000;
/** check-run.mjs reads files only. */
const CHECK_MS = 60_000;

/** The folder an attempt writes: under `RERAIL_CLOUD_OUT` when the job names one, so the job uploads it. */
function attemptFolder(attempt: number): string {
  const root = process.env.RERAIL_CLOUD_OUT ?? mkdtempSync(join(tmpdir(), "rerail-cursor-cloud-"));
  const folder = join(root, `attempt-${attempt}`);
  mkdirSync(folder, { recursive: true });
  return folder;
}

/** What a process printed, for a failure message. */
const printed = (result: ReturnType<typeof spawnSync>): string => `${String(result.stdout ?? "")}${String(result.stderr ?? "")}${result.error ? `\n${result.error.message}` : ""}`;

/** One attempt: a new agent on the branch sets the candidate up and breaks the rule; check-run.mjs must pass what it recorded. */
function attempt(attemptNumber: number, core: string, pack: string): void {
  const out = attemptFolder(attemptNumber);
  const env = process.env;
  const noProjectCommands = predatesRelease(core, FIRST_CORE_WITH_PROJECT_CURSOR_COMMANDS)
    ? `the candidate ${core} predates project /rerail commands (first in ${FIRST_CORE_WITH_PROJECT_CURSOR_COMMANDS})`
    : undefined;
  const agent = spawnSync(process.execPath, [
    join(CURSOR_CLOUD, "run-agent.mjs"),
    "--repo", `https://github.com/${env.GITHUB_REPOSITORY ?? "neralabs/rerail"}`,
    "--branch", env.RERAIL_CLOUD_BRANCH as string,
    "--ref", env.RERAIL_CLOUD_SHA as string,
    "--build-after", env.RERAIL_CLOUD_BUILD_AFTER as string,
    "--candidate", core,
    "--packs", `complexity@${pack}`,
    "--name-prefix", NAME_PREFIX,
    ...(noProjectCommands === undefined ? [] : ["--no-slash-command"]),
    "--deadline-ms", String(AGENT_DEADLINE_MS),
    "--cleanup-ms", String(AGENT_CLEANUP_MS),
    "--out", out,
  ], { cwd: REPOSITORY_ROOT, encoding: "utf8", timeout: ATTEMPT_MS, maxBuffer: 64 * 1024 * 1024 });
  // A turn that did not finish by the deadline still leaves what the VM recorded, which run-agent.mjs downloaded;
  // check-run.mjs says what it shows.
  const check = spawnSync(process.execPath, ["--disable-warning=ExperimentalWarning", join(CURSOR_CLOUD, "check-run.mjs"), out], {
    cwd: REPOSITORY_ROOT,
    encoding: "utf8",
    timeout: CHECK_MS,
    env: {
      ...env,
      RERAIL_CLOUD_CANDIDATE: core,
      RERAIL_CLOUD_ENFORCE_STEER: env.RERAIL_CLOUD_ENFORCE_STEER ?? "0",
      RERAIL_CLOUD_SKIP_PROJECT_COMMANDS: noProjectCommands ?? "",
      GITHUB_STEP_SUMMARY: "",
    },
  });
  const checked = existsSync(join(out, "check.txt")) ? readFileSync(join(out, "check.txt"), "utf8") : `no check.txt:\n${printed(check)}`;
  expect(agent.status, `run-agent.mjs exited ${agent.status} (attempt ${attemptNumber}, ${out}):\n${printed(agent).slice(-4000)}\n${checked}`).toBe(0);
  expect(check.status, `check-run.mjs found an enforced check failed (attempt ${attemptNumber}, ${out}):\n${checked}`).toBe(0);
}

describe.runIf(ASKED)("Cursor Cloud: a cloud agent sets the candidate up from npm and is steered by it", () => {
  it("C1: the VM runs the candidate and records the session, its writes and the steer", async (context) => {
    const missing = REQUIRED.filter((name) => !process.env[name]);
    if (missing.length > 0) context.skip(`needs ${missing.join(", ")} (journeys.yml's cursor-cloud job sets them)`);
    const set = await journeyCandidate();
    const pack = set.packs[PACK];
    expect(pack, `the candidate set (core ${set.core}, packs ${JSON.stringify(set.packs)}) holds no ${PACK}, whose rule the agent breaks`).toBeDefined();
    await withRetry(2, async (attemptNumber) => attempt(attemptNumber, set.core, pack as string));
  }, 2 * (ATTEMPT_MS + CHECK_MS) + 60_000);
});
