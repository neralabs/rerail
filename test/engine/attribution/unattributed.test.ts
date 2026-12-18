/**
 * A change no session's claim covers (docs/attribution-registry.md, C14 and C18). It is no agent's, so no audit checks
 * it and it steers no one: the working tree's scan at a session's end records it, counted only where the merge base
 * lacks it (decision 0801). A session that had written the file hears of it as a note once the file is quiet, at a
 * boundary that starts no turn. Git's own writes and a checkout's first sight are no one's changes either.
 */
import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { SqliteAuditStore } from "../../../src/engine/audit/audit-store.js";
import type { CodeRuleViolation } from "../../../src/engine/code-rule/code-rule.js";
import { BREAKS, CLEAN, git, RULE, type Scene, scene } from "./support/attribution-scene.js";
import { after } from "./support/slices.js";

let open: Scene | undefined;
afterEach(async () => {
  await open?.close();
  open = undefined;
});

async function opened(): Promise<Scene> {
  open = await scene();
  return open;
}

describe("a change no session made", () => {
  after("unattributed")("in a checkout a session works in is audited by no one, and steers no one", { timeout: 60_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    const file = join(s.main, "src", "person.py");
    await s.personWrites(file, BREAKS);
    expect([...(await a.turnEnd()).steers, ...(await a.next()).steers]).toEqual([]);
    expect(s.auditsOf(file)).toEqual([]);
  });

  after("unattributed")("in a checkout only another session works in is audited by no one as well", { timeout: 60_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    const b = await s.session("b", s.worktrees[0]);
    const file = join(s.worktrees[0], "src", "person.py");
    await s.personWrites(file, BREAKS);
    await Promise.all([a.turnEnd(), b.turnEnd()]);
    expect([...(await a.next()).steers, ...(await b.next()).steers]).toEqual([]);
    expect(s.auditsOf(file)).toEqual([]);
  });

  after("figures", "unattributed")("adds nothing to the rule's figures or its history beside an agent's change", { timeout: 60_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    expect((await a.write(join(s.main, "src", "own.py"), BREAKS)).steers).toHaveLength(1);
    await s.personWrites(join(s.main, "src", "person.py"), BREAKS);
    await a.turnEnd();
    await a.next();
    expect(s.activity()).toMatchObject({ violations: 1, loggedViolations: 0, sessions: 1, unattributedViolations: 0 });
    expect(s.history().map(entry => [entry.violation.path, entry.sessionId, entry.attribution])).toEqual([["src/own.py", "a", "writer"]]);
  });

  after("unattributed")("to a file a session wrote reaches it as a note once the file is quiet, never at its turn's end and never as a steer", { timeout: 60_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    const file = join(s.main, "src", "shared.py");
    await a.write(file, CLEAN);
    await s.personWrites(file, BREAKS);
    // A note at the turn's end would start another turn.
    expect((await a.turnEnd()).deliveries).toEqual([]);
    // The pass that first reads the change cannot tell a person mid-edit from one done: the note waits a pass.
    expect((await a.next()).deliveries).toEqual([]);
    const later = await a.next();
    expect(later.steers).toEqual([]);
    expect(later.deliveries).toEqual([expect.objectContaining({ ruleIds: [], content: expect.stringContaining("src/shared.py") })]);
    expect((await a.next()).deliveries).toEqual([]);
  });

  // Another checkout the session works in, which no session starts in, is read behind the session's own folder: the
  // note waits a pass of the reader that found the change there, as it does in the session's own checkout. The watch
  // tells of the person's write, and the walk of the other checkouts its notice calls for reads the change on the
  // walks' own timer, before or after the turn's end begins its pass: the case waits for that read, so the turn's end
  // is the pass after it.
  after("unattributed")("to a file a session wrote in another checkout it works in reaches it as a note once the file is quiet", { timeout: 60_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    const file = join(s.worktrees[0], "src", "shared.py");
    await a.write(file, CLEAN);
    await a.turnEnd();
    await s.settle();
    await s.personWrites(file, BREAKS);
    // The walk of the other checkouts reads the change on its own timer: the case waits for that read, so the turn's end
    // is the pass after it.
    await s.readBy(a, file, BREAKS);
    await s.settle();
    // The pass after the read finds the file quiet; a note at the turn's end would start another turn.
    expect((await a.turnEnd()).deliveries).toEqual([]);
    const later = await a.next();
    expect(later.steers).toEqual([]);
    expect(later.deliveries).toEqual([expect.objectContaining({ ruleIds: [], content: expect.stringContaining("shared.py") })]);
    expect((await a.next()).deliveries).toEqual([]);
    expect(s.auditsOf(file).map(audit => audit.attribution)).toEqual(["writer"]);
  });

  // The evaluator took the person's text with no audit (`CodeRuleAuditor.adoptEdits`): the session's next shell edit is
  // measured from it, so the person's line is not the agent's, and the agent's own line still steers.
  after("unattributed")("to a file a session wrote is not the session's when it next edits the file from the shell", { timeout: 60_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    const file = join(s.main, "src", "shared.py");
    await a.write(file, CLEAN);
    await a.turnEnd();
    await s.personWrites(file, `${CLEAN}${BREAKS}`);
    // The turn's end reads the person's change in its pass, which steers no one.
    expect((await a.turnEnd()).steers).toEqual([]);
    const clean = await a.run("./tidy.sh", () => writeFile(file, `${CLEAN}${BREAKS}y = 2\n`), { touches: file });
    expect([...clean.steers, ...(await a.next()).steers]).toEqual([]);
    const broken = await a.run("./gen.sh", () => writeFile(file, `${CLEAN}${BREAKS}y = 2\nprint(2)\n`), { touches: file });
    expect([...broken.steers, ...(await a.next()).steers]).toHaveLength(1);
    expect(s.auditsOf(file).map(audit => audit.attribution)).toEqual(["writer", "writer", "writer"]);
  });

  it.each([
    ["a checkout", ["checkout", "--quiet", "other"]],
    ["a fast-forward merge", ["merge", "--quiet", "--ff-only", "other"]],
    ["a rebase", ["rebase", "--quiet", "other"]],
  ])("that Git made, %s by a session's command, records nothing", { timeout: 60_000 }, async (_what, command) => {
    const s = await opened();
    const file = join(s.main, "src", "app.py");
    git(s.main, "checkout", "--quiet", "-b", "other");
    await writeFile(file, BREAKS);
    git(s.main, "commit", "--quiet", "-am", "theirs");
    git(s.main, "checkout", "--quiet", "main");
    const a = await s.session("a", s.main);
    const told = await a.run(`git ${command.join(" ")}`, async () => git(s.main, ...command), { touches: file });
    expect([...told.steers, ...(await a.next()).steers]).toEqual([]);
    expect(s.auditsOf(file)).toEqual([]);
  });

  it("that Git made at a person's hand records nothing", { timeout: 60_000 }, async () => {
    const s = await opened();
    const file = join(s.main, "src", "app.py");
    git(s.main, "checkout", "--quiet", "-b", "other");
    await writeFile(file, BREAKS);
    git(s.main, "commit", "--quiet", "-am", "theirs");
    git(s.main, "checkout", "--quiet", "main");
    const a = await s.session("a", s.main);
    await s.personRuns(async () => git(s.main, "checkout", "--quiet", "other"), file);
    await a.turnEnd();
    await a.next();
    expect(s.auditsOf(file)).toEqual([]);
  });

  it("is never what a checkout held when Rerail first saw it (#533)", { timeout: 90_000 }, async () => {
    const s = await opened();
    // Code already there, committed and not, before any session works in the worktree.
    const committed = join(s.worktrees[1], "src", "committed.py");
    const untracked = join(s.worktrees[1], "src", "untracked.py");
    await writeFile(committed, BREAKS);
    git(s.worktrees[1], "add", "src/committed.py");
    git(s.worktrees[1], "commit", "--quiet", "-m", "existing");
    await writeFile(untracked, BREAKS);
    const a = await s.session("a", s.main);
    // The first call there takes the worktree in; a second session starts in it.
    await a.write(join(s.worktrees[1], "src", "new.py"), CLEAN);
    const b = await s.session("b", s.worktrees[1]);
    await Promise.all([a.turnEnd(), b.turnEnd()]);
    expect([...(await a.next()).steers, ...(await b.next()).steers]).toEqual([]);
    expect([...s.auditsOf(committed), ...s.auditsOf(untracked)]).toEqual([]);
  });
});

describe("the rule's figures", () => {
  // #1031: one line of one file, steered in one checkout and logged in another, is one violation, and steered.
  // #1426: `src/same.py` in the main checkout and in a worktree are two files. The violation key holds the path as each
  // audit's folder has it, so the two share a key, and they are still two violations: one steered, one Log only.
  after("figures")("count the same line in two checkouts as two violations, the steered one never as Log only", { timeout: 30_000 }, async () => {
    const s = await opened();
    const violation: CodeRuleViolation = {
      id: "sha256:same", ruleId: RULE, clauseId: "print", code: "P", mode: "steer", message: "No print", path: "src/same.py",
      span: { startByte: 0, endByte: 8, startLine: 0, startColumn: 0, endLine: 0, endColumn: 8 }, captures: {}, variables: {},
    };
    const store = new SqliteAuditStore(s.databasePath);
    try {
      for (const [sessionId, workspaceRoot, mode] of [["a", s.main, "steer"], ["b", s.worktrees[0], "log"]] as const) {
        const auditId = store.start({
          sessionId, workspaceRoot, scope: "ai-output", mode, revision: 1, catalogRevision: null,
          ruleRevisions: [{ ruleId: RULE, revision: 1 }], paths: ["src/same.py"],
        });
        store.finish(auditId, { status: "completed", violations: [violation], failures: [] });
      }
      expect(store.ruleActivity(0).get(RULE)).toMatchObject({ violations: 2, loggedViolations: 1 });
      expect(store.listViolationHistory({ since: 0, ruleId: RULE }).total).toBe(2);
    } finally {
      store.close();
    }
  });
});
