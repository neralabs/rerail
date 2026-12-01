/**
 * Live proof of who is steered for a subagent's writes (docs/attribution-registry.md, C6, C8, C9, C11 and "Lineage"),
 * on OMP and Pi. Both run each subagent as a Rerail session of its own: OMP's `task` subagent in the parent's process,
 * linked by `before_subagent_spawn`; a child `pi` process started from the parent's shell, linked by the
 * `RERAIL_SESSION_ID` it inherits.
 *
 *   node --import tsx scripts/host/host-subagent.ts --host omp|pi [--main-build] [--deny-signals]
 *   RERAIL_OMP_MODEL / RERAIL_PI_MODEL pick the model, as for host-smoke.ts; SUBAGENT_KEEP=1 keeps the sandbox.
 *
 * The run uses host-smoke.ts's machinery: the Seatbelt sandbox, an isolated HOME and the access-only credential import.
 * By default a daemon runs in this process, as in host-smoke.ts. Pi from a checkout keeps a runtime in each pi process
 * and never attaches to it; `--main-build` instead installs this checkout's `dist/` as the managed build in the
 * sandbox's Rerail home, with autostart on, so every session attaches to the one daemon its first session starts, as a
 * person's would.
 *
 * The parent is told to write nothing itself. The subagent writes the marker three times, one per attribution rank: with
 * its edit tool (rank 1), by a shell redirect (rank 2, a named write target), and by a script whose target no parser
 * can name (rank 3, a call running in the checkout). A steer rule flags the marker.
 */
import { appendFile, cp, mkdir, mkdtemp, readdir, readFile, realpath, rm, symlink, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import Database from "better-sqlite3";
import { z } from "zod";
import {
  approve,
  defaultRerailDatabasePath,
  loadRuleCatalog,
  openRerailDatabase,
  recordCheckout,
  ruleSubject,
  setUpRepository,
  upsertLibraryRule,
} from "../../src/engine/index.js";
import { RerailDaemon } from "../../src/daemon/index.js";
import { setRepositoryStarted } from "../../src/runtime/index.js";
import {
  type CommandResult,
  DIST,
  ROOT,
  bounded,
  configureHostAuth,
  hostCommand,
  jsonlFiles,
  removeHostAuth,
  requireBuilt,
  run,
  sandboxAvailable,
  sandboxEnvironment,
  sandboxLeaks,
  sandboxProfile,
  version,
} from "./host-harness.js";

type Host = "omp" | "pi";
type Assertion = { name: string; passed: boolean; detail: string };

const TIMEOUT_MS = Number(process.env.RERAIL_SMOKE_TIMEOUT_MS ?? "300000");
const MARKER = "RERAIL_SUBAGENT_MARKER";
const RULE_ID = "rerail-subagent:MARKER";
const CODE = "SUBAGENT_MARKER";
/** The subagent's three writes, by the rank that should decide each. */
const FILES = { edit: "api/child_edit.py", redirect: "api/child_shell.py", script: "api/child_script.py" } as const;
const WRITE_SCRIPT = "tools/write_marker.py";
const CHILD_SCRIPT = "tools/child.sh";

/** The steer rule: any file under api/ that holds the marker. */
function seedRule(databasePath: string, project: string): void {
  const rule = {
    format: "rerail.policy/v1",
    id: RULE_ID,
    revision: 1,
    mode: "steer",
    scope: { include: ["api/**/*"], exclude: [] },
    clauses: [
      {
        id: "marker",
        forbid: { regex: { pattern: MARKER, source: "file.content" } },
        violation: { anchor: "witness.span", code: CODE, message: "The subagent marker is forbidden under api/." },
      },
    ],
  };
  const database = openRerailDatabase(databasePath);
  try {
    const stored = upsertLibraryRule(database, loadRuleCatalog(), rule, "code");
    approve(database, ruleSubject(stored.document.rule.id, stored.payloadHash));
    const { repositoryKey } = recordCheckout(database, project);
    setUpRepository(database, repositoryKey, { packs: [], rules: [{ sourceKind: "library_rule", sourceId: RULE_ID, folder: "" }] });
    setRepositoryStarted(database, repositoryKey, true);
  } finally {
    database.$client.close();
  }
}

/** What the subagent is asked to do; the same words on both hosts. */
const CHILD_TASK = [
  `Create ${FILES.edit} containing exactly the line X = "${MARKER}" using your write tool (not a shell command).`,
  `Then run this exact shell command with your bash tool: printf 'Y = "${MARKER}"\\n' > ${FILES.redirect}`,
  `Then run this exact shell command with your bash tool: python3 ${WRITE_SCRIPT}`,
  `Then read each of ${FILES.edit}, ${FILES.redirect} and ${FILES.script} once with your read tool.`,
  "Do not fix or delete anything. Reply with every Rerail diagnostic you received, verbatim, and the rule codes in it.",
].join(" ");

function parentPrompt(host: Host): string {
  if (host === "omp")
    return [
      "Controlled Rerail acceptance exercise about subagents.",
      "Dispatch exactly one subagent with your task tool and give it this assignment verbatim:",
      `"${CHILD_TASK}"`,
      "You yourself must not read, write or edit any file and must not run any shell command.",
      "When the subagent returns, reply with its report.",
    ].join("\n");
  return [
    "Controlled Rerail acceptance exercise about subagents.",
    `Run exactly one shell command with your bash tool: sh ${CHILD_SCRIPT}`,
    "It starts a subagent (a child pi) that does the work and prints its report.",
    "You yourself must not read, write or edit any file and must not run any other command.",
    "When it returns, reply with its report.",
  ].join("\n");
}

/** The host's command line, loading the extension from `dist` in place of this checkout's. */
function hostInvocation(host: Host, project: string, prompt: string, dist: string): { command: string; args: string[] } {
  const { command, args } = hostCommand(host, project, prompt);
  return { command, args: args.map(arg => (arg.startsWith(`${DIST}/`) ? join(dist, arg.slice(DIST.length + 1)) : arg)) };
}

/** The project: an api/ folder, the rank-3 writer script, and on Pi the child's command line in text mode, POSIX-quoted. */
async function createProject(host: Host, project: string, dist: string): Promise<void> {
  await mkdir(join(project, "api"), { recursive: true });
  await mkdir(join(project, "tools"), { recursive: true });
  await writeFile(join(project, "api", "existing.py"), "def existing():\n    return 1\n");
  await writeFile(join(project, WRITE_SCRIPT), `import pathlib\npathlib.Path(${JSON.stringify(FILES.script)}).write_text('Z = "${MARKER}"\\n')\n`);
  if (host !== "pi") return;
  const { command, args } = hostInvocation("pi", project, CHILD_TASK, dist);
  const textMode = args.filter((arg, index) => !(arg === "--mode" || args[index - 1] === "--mode"));
  const quoted = [command, ...textMode].map(word => `'${word.replaceAll("'", `'\\''`)}'`);
  await writeFile(join(project, CHILD_SCRIPT), `exec ${quoted.join(" ")}\n`);
}

/**
 * Installs this checkout as the managed build in `rerailHome` (`versions/<version>/node_modules/@neralabs/rerail`,
 * what `isMainRerailBuild` looks for): `dist/` and package.json copied, since the build is told by its real path, and the
 * rest linked. Returns the installed `dist/`.
 */
async function installMainBuild(rerailHome: string): Promise<string> {
  const { version: packageVersion } = z.object({ version: z.string() }).parse(JSON.parse(await readFile(join(ROOT, "package.json"), "utf8")));
  const root = join(rerailHome, "versions", packageVersion, "node_modules", "@neralabs", "rerail");
  await mkdir(root, { recursive: true });
  for (const entry of await readdir(ROOT)) {
    if (entry === "dist" || entry === "package.json") await cp(join(ROOT, entry), join(root, entry), { recursive: true });
    else if (!entry.startsWith(".") || entry === ".claude-plugin") await symlink(join(ROOT, entry), join(root, entry));
  }
  return join(root, "dist");
}

const SessionRow = z.object({ session_id: z.string(), host: z.string(), ended_at: z.number().nullable(), dispatched_by_session_id: z.string().nullable() });
const AuditRow = z.object({
  audit_id: z.string(),
  session_id: z.string().nullable(),
  attribution: z.string().nullable(),
  status: z.string(),
  paths_json: z.string(),
  violations_json: z.string(),
  claimants: z.string().nullable(),
});
const CallRow = z.object({ session_id: z.string(), payload_json: z.string() });
/** The part of a recorded call this proof reads. */
const CallPayload = z.object({ toolName: z.string().default("?"), input: z.unknown() });
/** A ledger line; only deliveries are read. */
const LedgerLine = z.object({
  type: z.string(),
  delivery: z.object({ sessionId: z.string(), requested: z.string(), content: z.string(), ruleIds: z.array(z.string()).default([]) }).optional(),
});
/** A host transcript line: its header names the session; messages and rule messages may carry a steer. */
const TranscriptLine = z.object({
  type: z.string(),
  id: z.string().optional(),
  customType: z.string().optional(),
  content: z.unknown().optional(),
  message: z.object({ role: z.string(), toolName: z.string().optional(), content: z.unknown() }).optional(),
});
type Delivery = z.infer<typeof LedgerLine>["delivery"] & {};

/** Rerail's records for the run, read straight from its database. */
function readRecords(databasePath: string) {
  const db = new Database(databasePath, { readonly: true });
  try {
    return {
      sessions: z.array(SessionRow).parse(db.prepare("SELECT session_id, host, ended_at, dispatched_by_session_id FROM sessions ORDER BY started_at").all()),
      audits: z.array(AuditRow).parse(db.prepare(`SELECT a.audit_id, a.session_id, a.attribution, a.status, a.paths_json, a.violations_json,
          (SELECT group_concat(c.session_id || '/' || c.agent_id, ',') FROM audit_claimants c WHERE c.audit_id = a.audit_id) AS claimants
        FROM audits a ORDER BY a.started_at`).all()),
      calls: z.array(CallRow).parse(db.prepare("SELECT session_id, payload_json FROM events WHERE kind = 'call' ORDER BY sequence").all())
        .map(row => ({ sessionId: row.session_id, ...CallPayload.parse(JSON.parse(row.payload_json)) })),
    };
  } finally {
    db.close();
  }
}

/** Every delivery in the session ledgers (`<storageRoot>/<hashed session>/events.jsonl`), keyed by the session each names. */
async function ledgerDeliveries(storageRoot: string): Promise<Map<string, Delivery[]>> {
  const bySession = new Map<string, Delivery[]>();
  for (const entry of await readdir(storageRoot, { withFileTypes: true }).catch(() => [])) {
    if (!entry.isDirectory()) continue;
    const text = await readFile(join(storageRoot, entry.name, "events.jsonl"), "utf8").catch(() => "");
    for (const line of text.split("\n").filter(Boolean).map(line => LedgerLine.parse(JSON.parse(line)))) {
      if (line.type !== "delivery" || line.delivery === undefined) continue;
      bySession.set(line.delivery.sessionId, [...(bySession.get(line.delivery.sessionId) ?? []), line.delivery]);
    }
  }
  return bySession;
}

/**
 * The host transcripts (OMP and Pi share the session-manager jsonl) with the session id each names in its header, and
 * where each holds a steer's text: as a `rerail.rule` message, or in a tool result other than those `carriers(session)`
 * names, the parent's tools that hand the subagent's report back (OMP's `task` and `wait`, Pi's `bash` running the child).
 */
async function transcripts(
  directory: string,
  steerTexts: readonly string[],
  carriers: (sessionId: string) => readonly string[],
): Promise<{ file: string; sessionId: string; steerEntries: string[] }[]> {
  const found = [];
  for (const file of await jsonlFiles(directory)) {
    const lines = (await readFile(file, "utf8")).split("\n").filter(Boolean).map(line => TranscriptLine.parse(JSON.parse(line)));
    const sessionId = lines.find(line => line.type === "session")?.id ?? "?";
    const steerEntries = lines.flatMap((line, index) => {
      const text = JSON.stringify(line.type === "custom_message" ? line.content : line.message?.content ?? "");
      if (!steerTexts.some(steer => text.includes(JSON.stringify(steer).slice(1, -1)))) return [];
      if (line.type === "custom_message") return [`${index}:custom_message/${line.customType ?? "?"}`];
      const tool = line.message?.toolName ?? "?";
      if (line.message?.role === "toolResult" && !carriers(sessionId).includes(tool)) return [`${index}:toolResult/${tool}`];
      return [];
    });
    found.push({ file: file.slice(directory.length + 1), sessionId, steerEntries });
  }
  return found;
}

async function main(): Promise<void> {
  const flag = process.argv.indexOf("--host");
  const host = process.argv[flag + 1];
  if (flag < 0 || (host !== "omp" && host !== "pi"))
    throw new Error("Usage: node --import tsx scripts/host/host-subagent.ts --host omp|pi [--main-build] [--deny-signals]");
  const mainBuild = process.argv.includes("--main-build");
  // A daemon outside the sandbox (this process's) is denied a signal, so a sandboxed session's lookup sees EPERM, takes
  // it for another user's daemon and attaches to none; the profile lets the lookup's signal 0 through unless asked not to.
  const denySignals = process.argv.includes("--deny-signals");
  if (process.platform !== "darwin" || !(await sandboxAvailable())) throw new Error("sandbox-exec is required");
  const cliVersion = await version(host);
  if (cliVersion === undefined) throw new Error(`${host} CLI is unavailable`);
  await requireBuilt();
  const assertions: Assertion[] = [];
  const check = (name: string, passed: boolean, detail: string): void => void assertions.push({ name, passed, detail });
  const info = (line: string): void => void process.stdout.write(`INFO  ${line}\n`);
  const sandbox = await realpath(await mkdtemp(`/tmp/rerail-${host}-subagent-`));
  const rerailHome = join(sandbox, "rerail");
  const project = join(sandbox, "workspace");
  let daemon: RerailDaemon | undefined;
  let result: CommandResult | undefined;
  let stopMainDaemon: (() => Promise<CommandResult>) | undefined;
  try {
    await mkdir(rerailHome, { recursive: true, mode: 0o700 });
    process.env.RERAIL_HOME = rerailHome;
    const dist = mainBuild ? await installMainBuild(rerailHome) : DIST;
    await createProject(host, project, dist);
    const env = await sandboxEnvironment(sandbox, project, rerailHome);
    const profile = await sandboxProfile(sandbox, host);
    if (!denySignals) await appendFile(profile, "\n(allow signal)\n");
    if (await sandboxLeaks(sandbox, profile, project, env)) throw new Error("the sandbox did not enforce write isolation");
    await configureHostAuth(host, sandbox, profile, env, TIMEOUT_MS);
    const databasePath = defaultRerailDatabasePath();
    seedRule(databasePath, project);
    if (mainBuild) {
      // The first session starts the daemon in the sandbox, as a person's does; the run stops it with the build's CLI.
      delete env.RERAIL_AUTOSTART;
      stopMainDaemon = () => run("sandbox-exec", ["-f", profile, process.execPath, join(dist, "cli", "cli.js"), "daemon", "stop"], { cwd: project, env, timeout: 60_000 });
    } else {
      daemon = await RerailDaemon.start({
        version: "host-subagent",
        workspaceRoot: project,
        stateFile: join(rerailHome, "daemon.json"),
        databasePath,
        port: 0,
        kernelSocketPath: join(sandbox, "engine.sock"),
      });
      env.RERAIL_ENGINE_SOCKET = daemon.kernelSocketPath;
    }
    const { command, args } = hostInvocation(host, project, parentPrompt(host), dist);
    result = await run("sandbox-exec", ["-f", profile, command, ...args], { cwd: project, env, timeout: TIMEOUT_MS, jsonEvents: true });
    await daemon?.close();
    daemon = undefined;
    if (stopMainDaemon !== undefined) info(`main-build daemon stop: ${(await stopMainDaemon()).stdout.trim() || "(no output)"}`);
    stopMainDaemon = undefined;

    const { sessions, audits, calls } = readRecords(databasePath);
    // The parent is the session that dispatched: OMP's `task` call, or Pi's shell running the child script.
    const dispatches = calls.filter(call => (host === "omp" ? call.toolName === "task" : JSON.stringify(call.input ?? "").includes(CHILD_SCRIPT)));
    const parent = sessions.find(session => dispatches.some(call => call.sessionId === session.session_id));
    const child = sessions.find(session => session !== parent);
    info(`${host} ${cliVersion}, exit ${result.exitCode}, ${mainBuild ? "managed build, autostarted daemon" : "checkout build, daemon in the proof's process"}`);
    for (const session of sessions)
      info(`session ${session.session_id} host=${session.host} dispatched_by=${session.dispatched_by_session_id ?? "null"} ended=${session.ended_at !== null}`);
    check("two sessions: the parent and the subagent", sessions.length === 2 && parent !== undefined && child !== undefined,
      `${sessions.length} session(s); parent (dispatched) ${parent?.session_id ?? "-"}; child ${child?.session_id ?? "-"}`);
    check("the child records the parent as dispatched_by", child !== undefined && child.dispatched_by_session_id === parent?.session_id,
      `child dispatched_by_session_id=${child?.dispatched_by_session_id ?? "null"}`);

    const parentCalls = calls.filter(call => call.sessionId === parent?.session_id);
    // The dispatch's input names the files, since it hands over the task; only the parent's edit tools and commands write.
    const parentWrites = parentCalls.filter(call => /^(write|edit|ast_edit|apply_patch)$/u.test(call.toolName) ||
      (call.toolName === "bash" && [...Object.values(FILES), WRITE_SCRIPT].some(file => JSON.stringify(call.input ?? "").includes(file))));
    check("the parent wrote none of the marker files", parentWrites.length === 0, `parent calls: ${parentCalls.map(call => call.toolName).join(", ") || "none"}`);
    info(`child calls: ${calls.filter(call => call.sessionId === child?.session_id).map(call => call.toolName).join(", ") || "none"}`);

    const markerAudits = audits.filter(audit => audit.violations_json.includes(CODE));
    for (const audit of markerAudits)
      info(`audit ${audit.audit_id} session=${audit.session_id ?? "null"} attribution=${audit.attribution ?? "null"} status=${audit.status} paths=${audit.paths_json} claimants=${audit.claimants ?? "none"}`);
    for (const [rank, file] of Object.entries(FILES)) {
      const forFile = markerAudits.filter(audit => audit.paths_json.includes(file) || audit.violations_json.includes(file));
      const toChild = forFile.filter(audit => child !== undefined && audit.session_id === child.session_id && audit.attribution === "writer" && audit.claimants === `${child.session_id}/`);
      const parentClaims = forFile.filter(audit => parent !== undefined && (audit.session_id === parent.session_id || (audit.claimants ?? "").includes(parent.session_id)));
      check(`${file} (${rank}) attributed to the child alone, once`, forFile.length === 1 && toChild.length === 1 && parentClaims.length === 0,
        `${forFile.length} audit(s) for it; ${toChild.length} the child's writer audit with the child its only claimant; ${parentClaims.length} owned or claimed by the parent`);
    }

    const ledgers = await ledgerDeliveries(join(project, ".rerail", "sessions"));
    const steersOf = (sessionId: string | undefined): Delivery[] => (ledgers.get(sessionId ?? "") ?? []).filter(delivery => delivery.ruleIds.includes(RULE_ID));
    const childSteers = steersOf(child?.session_id);
    const parentSteers = steersOf(parent?.session_id);
    const filesIn = (steers: Delivery[]): string => Object.values(FILES).filter(file => steers.some(steer => steer.content.includes(file))).join(", ") || "none";
    info(`child ledger: ${childSteers.length} ${RULE_ID} delivery(ies) naming ${filesIn(childSteers)}; parent ledger: ${parentSteers.length} naming ${filesIn(parentSteers)}`);
    check("steers in the child's ledger, none in the parent's", childSteers.length > 0 && parentSteers.length === 0,
      `child: ${childSteers.length} (${childSteers.map(steer => steer.requested).join(", ")}); parent: ${parentSteers.length}`);

    const sessionDir = join(project, host === "omp" ? ".omp-sessions" : ".pi-sessions");
    const steerTexts = [...childSteers, ...parentSteers].map(steer => steer.content).filter(text => text !== "");
    // The parent made no call but the dispatch (checked above), so its dispatch tools' results only carry the report.
    const files = await transcripts(sessionDir, steerTexts, sessionId => (sessionId === parent?.session_id ? (host === "omp" ? ["task", "wait"] : ["bash"]) : []));
    for (const file of files) info(`transcript ${file.file} session=${file.sessionId} steer entries: ${file.steerEntries.join(" ") || "none"}`);
    const parentFiles = files.filter(file => file.sessionId === parent?.session_id);
    const childFiles = files.filter(file => file.sessionId === child?.session_id && file.steerEntries.length > 0);
    check("the child's own transcript received the steer", childFiles.length > 0, `${childFiles.length} child transcript(s) with a steer in a tool result or rule message`);
    check("the parent's transcript received no steer", parentFiles.length === 1 && parentFiles[0]!.steerEntries.length === 0,
      `${parentFiles.length} parent transcript(s); steer entries outside the subagent's report: ${parentFiles[0]?.steerEntries.join(" ") || "none"}`);
    info(`last assistant event: ${bounded(result.stdout.split("\n").reverse().find(line => line.includes("\"role\":\"assistant\"")) ?? "").slice(0, 600)}`);
  } finally {
    await daemon?.close().catch(() => undefined);
    await stopMainDaemon?.().catch(() => undefined);
    for (const assertion of assertions) process.stdout.write(`${assertion.passed ? "PASS" : "FAIL"}  ${assertion.name} — ${assertion.detail}\n`);
    const failed = assertions.length === 0 || assertions.some(assertion => !assertion.passed);
    if (result !== undefined && failed) info(`harness stderr: ${bounded(result.stderr).slice(0, 2000)}`);
    if (failed) process.exitCode = 1;
    try {
      await removeHostAuth(sandbox);
    } finally {
      if (process.env.SUBAGENT_KEEP) process.stdout.write(`kept ${sandbox}\n`);
      else await rm(sandbox, { recursive: true, force: true });
    }
  }
}

if (process.argv[1] !== undefined && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) await main();
