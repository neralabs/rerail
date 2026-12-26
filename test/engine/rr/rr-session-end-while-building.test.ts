import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, expect, it, vi } from "vitest";
import { CheckoutCatalogs, SqliteAuditStore } from "../../../src/engine/index.js";
import * as childProcess from "../../../src/engine/rr/rr-child-process.js";
import { groupProgram, prepareLocalProgram } from "../../../src/engine/rr/programs/rr-pack-program.js";
import { activeLocalGroups } from "../../../src/engine/rr/rr-local-checks.js";
import { RerailRuntime, SqliteSessionReader } from "../../../src/runtime/index.js";
import { testEmbedder } from "../../support/hook-events.js";
import { effectOf } from "../../support/engine/tool-effects.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { setUpTestRepository } from "../../support/repository-rules.js";

const folders: string[] = [];
afterEach(async () => {
  vi.restoreAllMocks();
  vi.unstubAllEnvs();
  while (folders.length > 0) await removeFolder(folders.pop()!);
});

/** Whether `signal` aborts before `release` settles: a held build then ends killed, as `runChild` kills its child. */
async function abortedFirst(release: Promise<void>, signal: AbortSignal | undefined): Promise<boolean> {
  const aborted = new Promise<void>(resolve => signal?.addEventListener("abort", () => resolve(), { once: true }));
  if (signal?.aborted !== true) await Promise.race([release, aborted]);
  return signal?.aborted === true;
}

/**
 * The program builds the checkout's sessions ask for, each held until `release`, then stored as the engine's child
 * stores one; a build whose signal aborts first ends killed and stores nothing.
 */
function heldBuilds(home: string) {
  const release = Promise.withResolvers<void>();
  const run = childProcess.runChild;
  const asked = vi.spyOn(childProcess, "runChild").mockImplementation(async (requestOf, options, afterExit) => {
    if (requestOf("out").kind !== "prepare") return await run(requestOf, options, afterExit);
    if (await abortedFirst(release.promise, options.signal)) return { status: "killed", reason: "aborted", wallMs: 1, peakRssBytes: 0 };
    const directory = mkdtempSync(join(home, "child-"));
    mkdirSync(join(directory, "image", "store"), { recursive: true });
    writeFileSync(join(directory, "image", "store", "session.sqlite"), "prepared");
    const outcome = { status: "completed", value: true, wallMs: 1, peakRssBytes: 0 } as const;
    await afterExit?.(directory, outcome);
    return outcome;
  });
  const builds = () => asked.mock.calls.filter(([requestOf]) => requestOf("out").kind === "prepare").length;
  return { builds, release: () => release.resolve() };
}

it("ends a session, opens it again and checks its edit while the build its opening asked for runs, and the build then stores its program", async () => {
  const [root, home] = ["rerail-end-building-", "rerail-end-building-home-"].map(prefix => realpathSync(mkdtempSync(join(tmpdir(), prefix))));
  folders.push(root!, home!);
  vi.stubEnv("RERAIL_HOME", home);
  const databasePath = join(root!, "rerail.sqlite");
  writeFileSync(join(root!, ".gitignore"), "sessions/\nrerail.sqlite*\n");
  mkdirSync(join(root!, ".rerail", "rules"), { recursive: true });
  writeFileSync(join(root!, ".rerail", "rules", "no-print.rerail"), [
    '.policy "no-print" revision 1', '.description "Use logging, not print."', ".language python", ".mode steer",
    '.scope include "**/*.py"', '.violation P(at: node) code "P1" "no print"',
    'P(c) :- kind(c, "call"), field(c, "function", f), text(f, "print").', "",
  ].join("\n"));
  execFileSync("git", ["init", "--quiet"], { cwd: root });
  // Set up and started, with no pack: the checkout's own rules run there.
  setUpTestRepository(root!, {}, databasePath);
  const { builds, release } = heldBuilds(home!);
  const runtime = new RerailRuntime({ storageRoot: join(root!, "sessions"), databasePath, workspaceRoot: root!, autostart: false, embedder: testEmbedder });
  const [audits, sessions, catalogs] = [new SqliteAuditStore(databasePath), new SqliteSessionReader(databasePath), new CheckoutCatalogs(databasePath)];
  const sessionId = "quit-and-resume";
  const session = { host: "claude-code", sessionId, cwd: root! } as const;
  const endedAt = () => sessions.sessionPage({ limit: 10 }).sessions.find(row => row.sessionId === sessionId)?.endedAt ?? null;
  try {
    // The checkout's own rule, file-local: one program, which its worker compiles for the opening.
    const groups = activeLocalGroups(catalogs.catalog(root!).snapshot().rerailRules);
    expect(groups.map(group => group.length)).toEqual([1]);
    await runtime.ingest({ kind: "session-start", eventId: "start", session });
    await runtime.codeRulesOpened(sessionId);
    // The opening's warm-up ended and asked for the program's build.
    await vi.waitFor(() => expect(builds()).toBe(1), { timeout: 60_000 });
    let answered = false;
    const ending = runtime.ingest({ kind: "session-end", eventId: "end", sessionId, session }).then(() => { answered = true; });
    await vi.waitFor(() => expect(answered).toBe(true), { timeout: 10_000 });
    await ending;
    expect(endedAt()).not.toBeNull();

    // The person resumes it: the same session starts again.
    await runtime.ingest({ kind: "session-start", eventId: "resume", session });
    const input = { file_path: join(root!, "a.py"), content: "print(1)\n" };
    await runtime.ingest({ kind: "call", eventId: "write-call", sessionId, toolCallId: "write", toolName: "Write", input, effect: effectOf("Write", input) });
    writeFileSync(join(root!, "a.py"), "print(1)\n");
    await runtime.ingest({ kind: "result", eventId: "write-result", sessionId, toolCallId: "write", toolName: "Write", output: "" });
    await vi.waitFor(() => expect(audits.listViolationHistory({ since: 0, sessionId }).violations.map(entry => entry.violation.path)).toEqual(["a.py"]), { timeout: 30_000 });
    expect(builds()).toBe(1);

    release();
    // Joins the build in the home's line, or reads the program it stored: the quit session's build, not a second one.
    expect({ stored: await prepareLocalProgram(home!, groupProgram(root!, groups[0]!)), builds: builds() }).toEqual({ stored: true, builds: 1 });
  } finally {
    release();
    await runtime.dispose();
    audits.close();
    sessions.close();
    catalogs.close();
  }
}, 150_000);
