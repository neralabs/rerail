/**
 * Who a change is attributed to (docs/attribution-registry.md, "Attribution"): once, with every claim in view, in
 * this order. A file an edit tool named in a call that ended well is that call's agent's. Else a file a running
 * command writes to by name (a redirect, `sed -i`, `tee`, a copy's destination) is that command's. Else the change goes
 * to the agents with a call running in its checkout (by the folder the hook names, or a leading `cd`), those that work
 * there before those that reached in. A call running in another checkout never claims it. Two or more left is a tie.
 * A change with no claim is unattributed (unattributed.test.ts). Rerail shapes no tool use to make this easier.
 */
import { appendFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { CheckoutCodeRuleRouter } from "../../../src/engine/code-rule/checkout-code-rule-router.js";
import { shellWord } from "../../../src/engine/command-line.js";
import { BREAKS, CLEAN, RULE, type Scene, type SceneOptions, scene } from "./support/attribution-scene.js";
import { after } from "./support/slices.js";

let open: Scene | undefined;
afterEach(async () => {
  await open?.close();
  open = undefined;
});

async function opened(options?: SceneOptions): Promise<Scene> {
  open = await scene(options);
  return open;
}

describe("a change made with an edit tool", () => {
  it("steers its session at the write's result, from one audit of its own", { timeout: 60_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    const file = join(s.main, "src", "own.py");
    expect((await a.write(file, BREAKS)).steers).toHaveLength(1);
    const audits = s.auditsOf(file);
    expect(audits).toEqual([expect.objectContaining({ sessionId: "a", mode: "steer" })]);
    // Its claimant's evidence is the call whose result checked the write (decision 0801).
    expect(s.evidence(audits[0]!.auditId)).toEqual([["a", "tool-call", expect.stringMatching(/^write-/u)]]);
  });

  after("claims")("is its session's alone, though another session's command ran as it was written (#1028)", { timeout: 60_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    const b = await s.session("b", s.main);
    const file = join(s.main, "src", "named.py");
    const command = await b.shell("sleep 8; echo done");
    expect((await a.write(file, BREAKS)).steers).toHaveLength(1);
    const told = [await command.end(), await b.turnEnd(), await b.next()];
    expect(told.flatMap(answer => answer.steers)).toEqual([]);
    expect(s.auditsOf(file)).toEqual([expect.objectContaining({ sessionId: "a", mode: "steer" })]);
  });

  after("claims")("is its session's alone in another worktree too, where the other session's command ran", { timeout: 60_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.worktrees[0]);
    const b = await s.session("b", s.main);
    const file = join(s.worktrees[0], "src", "named.py");
    const command = await b.shell("sleep 8; echo done", { cwd: s.worktrees[0] });
    expect((await a.write(file, BREAKS)).steers).toHaveLength(1);
    const told = [await command.end(), await b.turnEnd(), await b.next()];
    expect(told.flatMap(answer => answer.steers)).toEqual([]);
    expect(s.auditsOf(file)).toEqual([expect.objectContaining({ sessionId: "a", mode: "steer" })]);
  });
});

describe("a change made by a command", () => {
  it("steers the session whose command ran as it was written", { timeout: 60_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    const b = await s.session("b", s.main);
    const file = join(s.main, "src", "made.py");
    const told = await a.run("python3 gen.py", () => writeFile(file, BREAKS), { touches: file });
    expect([...told.steers, ...(await a.next()).steers]).toHaveLength(1);
    expect([...(await b.turnEnd()).steers, ...(await b.next()).steers]).toEqual([]);
    expect(s.auditsOf(file)).toEqual([expect.objectContaining({ sessionId: "a", mode: "steer" })]);
  });

  // A call that ran in the change's checkout outranks one that ran elsewhere: a long command in one checkout does not
  // take a write another session's command made in its own.
  it("is the session's whose call ran in its checkout, though another session's long command ran elsewhere", { timeout: 60_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    const b = await s.session("b", s.worktrees[0]);
    const file = join(s.worktrees[0], "src", "made.py");
    const tests = await a.shell("npm test");
    const told = await b.run("python3 gen.py", () => writeFile(file, BREAKS), { touches: file });
    expect([...told.steers, ...(await b.next()).steers]).toHaveLength(1);
    expect([...(await tests.end()).steers, ...(await a.turnEnd()).steers, ...(await a.next()).steers]).toEqual([]);
    expect(s.auditsOf(file)).toEqual([expect.objectContaining({ sessionId: "b", mode: "steer" })]);
  });

  // The worktree is another session's folder: only one reader that weighs every session's claims finds it A's.
  after("claims", "oneReader")("in another worktree is the session's whose command `cd`s there (#1030)", { timeout: 60_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    const b = await s.session("b", s.worktrees[0]);
    const file = join(s.worktrees[0], "src", "made.py");
    // The hook names the main checkout: the command `cd`s itself. The folder is one quoted word, as a POSIX shell reads a
    // Windows path's backslashes as escapes.
    const told = await a.run(`cd ${shellWord("posix", s.worktrees[0])} && python3 gen.py`, () => writeFile(file, BREAKS), { touches: file });
    expect([...told.steers, ...(await a.next()).steers]).toHaveLength(1);
    expect([...(await b.turnEnd()).steers, ...(await b.next()).steers]).toEqual([]);
    expect(s.auditsOf(file)).toEqual([expect.objectContaining({ sessionId: "a", mode: "steer" })]);
  });

  it("is never taken by a long command that runs in another checkout", { timeout: 60_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    const b = await s.session("b", s.worktrees[0]);
    const file = join(s.worktrees[0], "src", "person.py");
    const tests = await a.shell("npm test");
    await s.personWrites(file, BREAKS);
    const told = [await tests.end(), await a.turnEnd(), await a.next(), await b.turnEnd(), await b.next()];
    expect(told.flatMap(answer => answer.steers)).toEqual([]);
  });

  after("claims")("that writes a file by name is its command's alone, though another session's command ran too", { timeout: 60_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    const b = await s.session("b", s.main);
    const file = join(s.main, "src", "out.py");
    const writer = await a.shell("python3 gen.py > src/out.py");
    const other = await b.shell("make lint");
    await s.writes(file, BREAKS);
    // The other command's result comes first, and still does not take it.
    expect([...(await other.end()).steers, ...(await b.turnEnd()).steers, ...(await b.next()).steers]).toEqual([]);
    expect([...(await writer.end()).steers, ...(await a.next()).steers]).toHaveLength(1);
    const audits = s.auditsOf(file);
    expect(audits).toEqual([expect.objectContaining({ sessionId: "a", mode: "steer" })]);
    expect(s.evidence(audits[0]!.auditId)).toEqual([["a", "command-target", expect.stringMatching(/^shell-/u)]]);
  });

  after("claims", "oneReader", "figures")("while two sessions' calls ran is a tie: one audit steers both, and records it", { timeout: 60_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    const b = await s.session("b", s.main);
    const file = join(s.main, "src", "tied.py");
    const first = await a.shell("make");
    const second = await b.shell("make");
    await s.writes(file, BREAKS);
    const toldA = [await first.end(), await a.next()];
    const toldB = [await second.end(), await b.next()];
    expect(toldA.flatMap(answer => answer.steers)).toHaveLength(1);
    expect(toldB.flatMap(answer => answer.steers)).toHaveLength(1);
    const audits = s.auditsOf(file);
    expect(audits).toEqual([expect.objectContaining({ attribution: "tie", mode: "steer" })]);
    expect(s.claimants(audits[0]!.auditId)).toEqual(["a", "b"]);
    // Each claimant keeps what put it in the tie: its command, running in the checkout it works in (decision 0801).
    expect(s.evidence(audits[0]!.auditId)).toEqual([
      ["a", "in-checkout", expect.stringMatching(/^shell-/u)], ["b", "in-checkout", expect.stringMatching(/^shell-/u)],
    ]);
  });

  after("claims", "oneReader", "figures")("an edit tool's call that failed names nothing: with another session's command running, it is a tie", { timeout: 60_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    const b = await s.session("b", s.main);
    const file = join(s.main, "src", "failed.py");
    const command = await b.shell("make");
    const write = await a.beginWrite(file, BREAKS);
    // A failed result says nothing of what the tool wrote: the file is judged by who had a call running.
    expect((await write.end({ failed: true })).steers).toEqual([]);
    // Each claimant is steered once, at its own next delivery point from the change on: its turn's end or its next call.
    const toldB = [await command.end()];
    const toldA = [await a.turnEnd()];
    toldB.push(await b.turnEnd());
    toldA.push(await a.next());
    toldB.push(await b.next());
    expect(toldA.flatMap(answer => answer.steers)).toHaveLength(1);
    expect(toldB.flatMap(answer => answer.steers)).toHaveLength(1);
    const audits = s.auditsOf(file);
    expect(audits).toEqual([expect.objectContaining({ attribution: "tie" })]);
    expect(s.claimants(audits[0]!.auditId)).toEqual(["a", "b"]);
  });

  // The other claimant's session takes the tied text as its own, in its evaluator too: the steer its subagent was owed,
  // which the session's next edit of the file dropped before the subagent's next call, comes with that edit, as the
  // steer of an edit of the session's own would.
  after("claims", "oneReader", "agents")("a tie's steer its other claimant never heard comes with its session's next edit of the file", { timeout: 90_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    const b = await s.session("b", s.main);
    const c = await s.session("c", s.main);
    const { subagent, done } = await b.dispatch("helper");
    const file = join(s.main, "src", "tied.py");
    const first = await a.shell("make");
    const second = await subagent.shell("make");
    await s.writes(file, BREAKS);
    // A third session's turn finds the change while both commands run: the first claimant's evaluator audits it.
    await c.turnEnd();
    await s.settle();
    // The subagent's command is still running: no answer of its own carries the steer before the session's edit.
    const toldB = [await b.write(file, `${BREAKS}z = 3\n`), await second.end(), await subagent.next(), await done(), await b.next()];
    const toldA = [await first.end(), await a.next()];
    expect(toldA.flatMap(answer => answer.steers)).toHaveLength(1);
    expect(toldB.flatMap(answer => answer.steers)).toHaveLength(1);
    expect(s.auditsOf(file).map(audit => [audit.sessionId, audit.attribution])).toEqual([[null, "tie"], ["b", "writer"]]);
  });

  // Its session's reader went with its suspension: another session's reader finds the change, and it is still the
  // agent's whose command wrote it. Nothing goes to the session that found it; the steer waits in the writer's ledger.
  after("claims", "oneReader", "figures")("found once the session whose command wrote it was suspended is recorded as that session's, and steers no other", { timeout: 90_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    const b = await s.session("b", s.main);
    const file = join(s.main, "src", "away.py");
    await b.shell("python3 gen.py");
    await s.writes(file, BREAKS);
    await b.suspend();
    expect([...(await a.turnEnd()).steers, ...(await a.next()).steers]).toEqual([]);
    expect(s.auditsOf(file)).toEqual([expect.objectContaining({ sessionId: "b", attribution: "writer", mode: "steer" })]);
    expect((await b.next()).steers).toHaveLength(1);
    expect([...(await b.next()).steers, ...(await a.next()).steers]).toEqual([]);
    expect(s.auditsOf(file)).toHaveLength(1);
  });

  // The daemon's hook server and native session server keep their suspended sessions apart: the steer reaches the
  // writer's ledger through the daemon's readers, whichever engine service suspended it.
  after("claims", "oneReader", "figures")("found once another engine service suspended the session whose command wrote it waits in that session's ledger", { timeout: 90_000 }, async () => {
    const s = await opened({ servicePerFolder: true });
    const a = await s.session("a", s.main);
    const b = await s.session("b", join(s.main, "src"));
    const file = join(s.main, "src", "away.py");
    await b.shell("python3 gen.py");
    await s.writes(file, BREAKS);
    await b.suspend();
    expect([...(await a.turnEnd()).steers, ...(await a.next()).steers]).toEqual([]);
    expect(s.auditsOf(file)).toEqual([expect.objectContaining({ sessionId: "b", attribution: "writer", mode: "steer" })]);
    expect((await b.next()).steers).toHaveLength(1);
    expect((await b.next()).steers).toEqual([]);
  });

  // Reopening in its own runtime, the session's evaluator is still opening as another session's reader finds the
  // change: no reader holds it yet, and its runtime queues the steer for its next answer.
  after("claims", "oneReader", "figures")("found while the session whose command wrote it reopens in another runtime reaches it at its next answer", { timeout: 90_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    const b = await s.session("b", join(s.main, "src"));
    const file = join(s.main, "src", "away.py");
    await b.shell("python3 gen.py");
    await s.writes(file, BREAKS);
    await b.suspend();
    // The evaluator the session's next event opens waits until the other session's turn has found the change.
    const entered = Promise.withResolvers<void>();
    const gate = Promise.withResolvers<void>();
    const openRouter = CheckoutCodeRuleRouter.prototype.openWorkspace;
    const held = vi.spyOn(CheckoutCodeRuleRouter.prototype, "openWorkspace").mockImplementationOnce(async function (this: CheckoutCodeRuleRouter, sessionId: string) {
      entered.resolve();
      await gate.promise;
      await openRouter.call(this, sessionId);
    });
    try {
      const resumed = b.next();
      await entered.promise;
      expect((await a.turnEnd()).steers).toEqual([]);
      gate.resolve();
      // Its turn's end waits for its evaluator to open, as a reopened session's boundaries do.
      expect([...(await resumed).steers, ...(await b.turnEnd()).steers, ...(await b.next()).steers]).toHaveLength(1);
    } finally {
      gate.resolve();
      held.mockRestore();
    }
    expect(s.auditsOf(file)).toEqual([expect.objectContaining({ sessionId: "b", attribution: "writer" })]);
  });

  // #1459: a session's call made while its rules still open was claimed only once they had, so another session's reader
  // that found the write first recorded it as no agent's, and no session was steered. OMP waits at no boundary for its
  // rules, as a hook host's call that waited its bound out does not.
  after("claims", "oneReader", "figures")("made while its session's rules still open, found first by another session, steers that session once", { timeout: 90_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    const file = join(s.main, "src", "early.py");
    // The new session's evaluator stays opening until the other session's turn has found the change.
    const entered = Promise.withResolvers<void>();
    const gate = Promise.withResolvers<void>();
    const openRouter = CheckoutCodeRuleRouter.prototype.openWorkspace;
    const held = vi.spyOn(CheckoutCodeRuleRouter.prototype, "openWorkspace").mockImplementationOnce(async function (this: CheckoutCodeRuleRouter, sessionId: string) {
      entered.resolve();
      await gate.promise;
      await openRouter.call(this, sessionId);
    });
    try {
      const b = await s.session("b", s.main, { host: "omp", firstTurn: false, rulesOpen: false });
      await entered.promise;
      expect((await b.write(file, BREAKS)).steers).toEqual([]);
      expect([...(await a.turnEnd()).steers, ...(await a.next()).steers]).toEqual([]);
      expect(s.auditsOf(file)).toEqual([expect.objectContaining({ sessionId: "b", attribution: "writer", mode: "steer" })]);
      gate.resolve();
      // OMP's answers go on without the session's rules while they open, and a steer pending for it rides an answer only
      // once they have: the case waits for its evaluator to open, which can outlast its next answers.
      await b.rulesOpened();
      expect([...(await b.next()).steers, ...(await b.turnEnd()).steers, ...(await b.next()).steers]).toHaveLength(1);
    } finally {
      gate.resolve();
      held.mockRestore();
    }
    expect(s.auditsOf(file)).toHaveLength(1);
  });

  // The session back from a suspension joins the reader still open, which handed meanwhile what another writer did to
  // a file the session holds: the session takes that text, and its next command is measured from it.
  after("oneReader", "unattributed")("of a session back from a suspension is measured from what another writer left in the file meanwhile", { timeout: 90_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    const b = await s.session("b", s.main);
    const file = join(s.main, "src", "away.py");
    await b.write(file, CLEAN);
    await b.suspend();
    await s.personWrites(file, `${BREAKS}${CLEAN}`);
    await a.turnEnd();
    await s.settle();
    const told = await b.run("python3 gen.py", () => appendFile(file, "y = 2\n"), { touches: file });
    expect([...told.steers, ...(await b.next()).steers]).toEqual([]);
    // The other writer's change is audited by no one, and the command's is measured from what it left: no finding.
    expect(s.auditsOf(file).map(audit => [audit.sessionId, audit.attribution, audit.ruleIds])).toEqual([
      ["b", "writer", []],
      ["b", "writer", []],
    ]);
  });
});

describe("each change", () => {
  it("is audited once, however many sessions work in its checkout", { timeout: 90_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    const b = await s.session("b", s.main);
    const c = await s.session("c", s.main);
    const file = join(s.main, "src", "app.py");
    await a.run("python3 gen.py", () => appendFile(file, BREAKS), { touches: file });
    await Promise.all([a.turnEnd(), b.turnEnd(), c.turnEnd()]);
    await s.settle();
    expect(s.auditsOf(file)).toEqual([expect.objectContaining({ sessionId: "a" })]);
  });
});

describe("Rerail and the agent's tools", () => {
  // Rerail observes what the agent does and checks the code that comes out; it never pushes an agent off a shell write
  // onto its edit tool, nor stops a call to make its bookkeeping easier.
  it.each([
    ["sed -i", "sed -i 's/x = 1/print(1)/' src/app.py"],
    ["a heredoc", "cat > src/app.py <<'EOF'\nprint(1)\nEOF"],
    ["a redirect", "printf 'print(1)\\n' > src/app.py"],
    ["a one-line script", "python3 -c \"open('src/app.py','w').write('print(1)\\n')\""],
  ])("lets a command that writes source with %s run unhindered, and steers on the code it wrote", { timeout: 60_000 }, async (_how, command) => {
    const s = await opened();
    const a = await s.session("a", s.main);
    const file = join(s.main, "src", "app.py");
    const call = await a.shell(command);
    expect(call.started.deliveries).toEqual([]);
    await s.writes(file, BREAKS);
    const told = [await call.end(), await a.next()];
    expect(told.flatMap(answer => answer.steers)).toHaveLength(1);
    const text = told.flatMap(answer => answer.deliveries.map(delivery => delivery.content)).join("\n");
    expect(text).not.toMatch(/\b(edit tool|Edit tool|Write tool|sed|heredoc|redirect)\b/u);
  });

  it("leaves a clean write alone", { timeout: 60_000 }, async () => {
    const s = await opened();
    const a = await s.session("a", s.main);
    const file = join(s.main, "src", "clean.py");
    expect((await a.write(file, CLEAN)).deliveries).toEqual([]);
  });
});
