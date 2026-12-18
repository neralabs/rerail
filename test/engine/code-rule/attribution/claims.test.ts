import { describe, expect, it } from "vitest";
import { type ClaimingCall, MAX_FINISHED_CALLS, MAX_KEPT_CALLS, RELEASED_CALLS_MS, RepositoryClaims } from "../../../../src/engine/code-rule/attribution/claims.js";

const MAIN = "/repo/main";
const W1 = "/repo/w1";
const A = { sessionId: "a" };
const B = { sessionId: "b" };

const edit = (...named: string[]): ClaimingCall => ({ kind: "edit", named, targets: [], folders: [] });
const command = (folders: string[], targets: string[] = []): ClaimingCall => ({ kind: "command", named: [], targets, folders });

/** The sessions `change` is attributed to, in order. */
function claimants(claims: RepositoryClaims, path: string, stamp: number, checkout = MAIN): string[] {
  return claims.claimsOn({ path, checkout, stamp }).agents.map(agent => agent.agentId === undefined ? agent.sessionId : `${agent.sessionId}/${agent.agentId}`);
}

describe("RepositoryClaims", () => {
  it("gives a file an edit tool named to that call's agent alone, though another agent's command ran then (#1028)", () => {
    const claims = new RepositoryClaims();
    claims.begin(B, "shell", 10, command([MAIN]));
    claims.begin(A, "write", 12, edit(`${MAIN}/src/a.py`));
    claims.finish(A, "write", 14, "ok");
    expect(claimants(claims, `${MAIN}/src/a.py`, 13)).toEqual(["a"]);
    // A file it did not name goes by the command.
    expect(claimants(claims, `${MAIN}/src/b.py`, 13)).toEqual(["b"]);
  });

  it("names no write of an edit call that failed, was interrupted or is still running: it goes by time", () => {
    const claims = new RepositoryClaims();
    claims.begin(B, "shell", 10, command([MAIN]));
    claims.begin(A, "failed", 12, edit(`${MAIN}/src/a.py`));
    claims.finish(A, "failed", 14, "failed");
    expect(claimants(claims, `${MAIN}/src/a.py`, 13).sort()).toEqual(["a", "b"]);
    claims.begin(A, "running", 20, edit(`${MAIN}/src/c.py`));
    claims.interrupt("a", 30);
    expect(claimants(claims, `${MAIN}/src/c.py`, 25).sort()).toEqual(["a", "b"]);
  });

  it("gives a file a command writes to by name to that command, though another command ran then", () => {
    const claims = new RepositoryClaims();
    claims.begin(A, "writer", 10, command([MAIN], [`${MAIN}/src/out.py`]));
    claims.begin(B, "lint", 10, command([MAIN]));
    expect(claimants(claims, `${MAIN}/src/out.py`, 15)).toEqual(["a"]);
    expect(claimants(claims, `${MAIN}/src/other.py`, 15).sort()).toEqual(["a", "b"]);
  });

  // #1617: a tie records what each claimant had, so a wrong one can be traced to the call that made it.
  it("gives each claimant the evidence that put it in the deciding rank: its basis and its call that began last there", () => {
    const claims = new RepositoryClaims();
    claims.home(A, MAIN);
    claims.begin(A, "write", 10, edit(`${MAIN}/src/a.py`));
    claims.finish(A, "write", 12, "ok");
    expect(claims.claimsOn({ path: `${MAIN}/src/a.py`, checkout: MAIN, stamp: 11 }).evidence).toEqual([{ agent: A, basis: "edit-tool", callId: "write" }]);

    claims.begin(B, "redirect", 20, command([W1], [`${MAIN}/src/out.py`]));
    expect(claims.claimsOn({ path: `${MAIN}/src/out.py`, checkout: MAIN, stamp: 21 }).evidence).toEqual([{ agent: B, basis: "command-target", callId: "redirect" }]);

    // Presence: A works in the checkout and outranks B, who reached in; A's later call is the one kept.
    claims.begin(A, "first", 30, command([]));
    claims.begin(A, "second", 31, command([]));
    claims.begin(B, "cd", 30, command([MAIN]));
    expect(claims.claimsOn({ path: `${MAIN}/src/c.py`, checkout: MAIN, stamp: 32 }).evidence).toEqual([
      { agent: A, basis: "in-checkout", callId: "second" },
    ]);
    // A declaration names no call: one by an agent that works in the checkout ties with A there.
    const C = { sessionId: "c" };
    claims.home(C, MAIN);
    expect(claims.claimsOn({ path: `${MAIN}/src/c.py`, checkout: MAIN, stamp: 32 }, folder => folder, [C]).evidence).toEqual([
      { agent: A, basis: "in-checkout", callId: "second" },
      { agent: C, basis: "declared" },
    ]);
    // The call kept is the one that began last, not the one seen last: here the later call began first.
    const started = new RepositoryClaims();
    started.home(A, MAIN);
    started.begin(A, "late", 31, command([]));
    started.begin(A, "early", 30, command([]));
    started.finish(A, "early", 33, "ok");
    expect(started.claimsOn({ path: `${MAIN}/src/e.py`, checkout: MAIN, stamp: 32 }).evidence).toEqual([
      { agent: A, basis: "in-checkout", callId: "late" },
    ]);
    // An agent that reached into the checkout from elsewhere, where none works in it.
    const reached = new RepositoryClaims();
    reached.begin(B, "cd", 10, command([MAIN]));
    expect(reached.claimsOn({ path: `${MAIN}/src/d.py`, checkout: MAIN, stamp: 11 }).evidence).toEqual([{ agent: B, basis: "reached-in", callId: "cd" }]);
  });

  it("never gives a change to a call that ran in another checkout", () => {
    const claims = new RepositoryClaims();
    claims.home(A, MAIN);
    claims.begin(A, "tests", 10, command([MAIN]));
    expect(claims.claimsOn({ path: `${W1}/src/a.py`, checkout: W1, stamp: 15 })).toEqual({ agents: [], evidence: [], covering: [A] });
  });

  it("gives a change to the agent that reached in with a cd, when none that works there had a call running (#1030)", () => {
    const claims = new RepositoryClaims();
    claims.home(A, MAIN);
    claims.home(B, W1);
    claims.begin(A, "cd", 10, command([W1]));
    expect(claimants(claims, `${W1}/src/a.py`, 15, W1)).toEqual(["a"]);
  });

  it("puts an agent that works in the checkout before one that reached in", () => {
    const claims = new RepositoryClaims();
    claims.home(A, MAIN);
    claims.home(B, W1);
    claims.begin(A, "watch", 10, command([W1]));
    claims.begin(B, "work", 10, command([W1]));
    expect(claimants(claims, `${W1}/src/a.py`, 15, W1)).toEqual(["b"]);
  });

  it("reads a call that names no folder as one in its agent's home", () => {
    const claims = new RepositoryClaims();
    claims.home(A, W1);
    claims.begin(A, "bash", 10, command([]));
    expect(claimants(claims, `${W1}/src/a.py`, 15, W1)).toEqual(["a"]);
    expect(claimants(claims, `${MAIN}/src/a.py`, 15)).toEqual([]);
  });

  it("tells subagents of one session apart", () => {
    const claims = new RepositoryClaims();
    const first = { sessionId: "a", agentId: "first" };
    const second = { sessionId: "a", agentId: "second" };
    claims.begin(first, "writer", 10, command([MAIN], [`${MAIN}/src/out.py`]));
    claims.begin(second, "lint", 10, command([MAIN]));
    expect(claimants(claims, `${MAIN}/src/out.py`, 15)).toEqual(["a/first"]);
  });

  it(`keeps at most ${MAX_FINISHED_CALLS} finished calls an agent, forgetting the oldest`, () => {
    const claims = new RepositoryClaims();
    for (let call = 0; call <= MAX_FINISHED_CALLS; call += 1) {
      claims.begin(A, `call-${call}`, call * 10, command([MAIN]));
      claims.finish(A, `call-${call}`, call * 10 + 1, "ok");
    }
    expect(claimants(claims, `${MAIN}/a.py`, 0)).toEqual([]);
    expect(claimants(claims, `${MAIN}/a.py`, 10)).toEqual(["a"]);
  });

  it(`keeps at most ${MAX_KEPT_CALLS} finished calls across every agent, forgetting those that ended first`, () => {
    const claims = new RepositoryClaims();
    const agents = MAX_KEPT_CALLS / MAX_FINISHED_CALLS + 1;
    for (let agent = 0; agent < agents; agent += 1) {
      for (let call = 0; call < MAX_FINISHED_CALLS; call += 1) {
        const at = (agent * MAX_FINISHED_CALLS + call) * 10;
        claims.begin({ sessionId: `s${agent}` }, `call-${call}`, at, command([MAIN]));
        claims.finish({ sessionId: `s${agent}` }, `call-${call}`, at + 1, "ok");
      }
    }
    // The first agent's calls ended first: every one went, and the next agent's first call is kept.
    expect(claimants(claims, `${MAIN}/a.py`, (MAX_FINISHED_CALLS - 1) * 10)).toEqual([]);
    expect(claimants(claims, `${MAIN}/a.py`, MAX_FINISHED_CALLS * 10)).toEqual(["s1"]);
  });

  it("forgets a released session's homes, not what its calls covered", () => {
    const claims = new RepositoryClaims();
    claims.home(A, MAIN);
    claims.begin(A, "bash", 10, command([]));
    claims.finish(A, "bash", 20, "ok");
    claims.release("a", 30);
    expect(claims.claimsOn({ path: `${MAIN}/a.py`, checkout: MAIN, stamp: 15 })).toEqual({ agents: [], evidence: [], covering: [A] });
  });

  it(`forgets a released session's calls ${RELEASED_CALLS_MS} ms after its release, running or finished`, () => {
    const claims = new RepositoryClaims();
    claims.begin(A, "bash", 10, command([MAIN]));
    claims.finish(A, "bash", 20, "ok");
    claims.begin(A, "server", 25, command([MAIN]));
    claims.release("a", 30);
    claims.begin(B, "lint", 30 + RELEASED_CALLS_MS - 1, command([W1]));
    expect(claimants(claims, `${MAIN}/a.py`, 15)).toEqual(["a"]);
    claims.begin(B, "test", 30 + RELEASED_CALLS_MS, command([W1]));
    expect(claims.claimsOn({ path: `${MAIN}/a.py`, checkout: MAIN, stamp: 15 })).toEqual({ agents: [], evidence: [], covering: [] });
    expect(claims.claimsOn({ path: `${MAIN}/a.py`, checkout: MAIN, stamp: 26 })).toEqual({ agents: [], evidence: [], covering: [] });
  });

  it("keeps the calls of a session released and back before they would go", () => {
    const claims = new RepositoryClaims();
    claims.begin(A, "bash", 10, command([MAIN]));
    claims.finish(A, "bash", 20, "ok");
    claims.release("a", 30);
    // A suspended session that opens again works where it started.
    claims.home(A, MAIN);
    claims.begin(B, "lint", 30 + RELEASED_CALLS_MS, command([W1]));
    expect(claimants(claims, `${MAIN}/a.py`, 15)).toEqual(["a"]);
    // Its subagent's call brings it back too, though it has no home in this repository.
    claims.release("a", 40);
    claims.begin({ sessionId: "a", agentId: "x" }, "edit", 50, edit(`${MAIN}/b.py`));
    claims.begin(B, "test", 40 + RELEASED_CALLS_MS, command([W1]));
    expect(claimants(claims, `${MAIN}/a.py`, 15)).toEqual(["a"]);
  });

  it("with no stamp, gives a change to the calls that ran at some time since the read that last saw the file", () => {
    const claims = new RepositoryClaims();
    claims.begin(A, "shell", 10, command([MAIN]));
    claims.finish(A, "shell", 20, "ok");
    claims.begin(B, "later", 40, command([MAIN]));
    claims.finish(B, "later", 50, "ok");
    const gone = (since: number, stamp: number) => claims.claimsOn({ path: `${MAIN}/a.py`, checkout: MAIN, stamp, since }).agents;
    expect(gone(15, 30)).toEqual([A]);
    expect(gone(25, 30)).toEqual([]);
    expect(gone(5, 45)).toEqual([A, B]);
  });

  // Found live on OMP and Pi: the parent's `wait`, or the command that started the child, ran across the child's write.
  it("never gives a change only presence claims to the session that started the session whose call ran too", () => {
    const claims = new RepositoryClaims();
    claims.home(A, MAIN);
    claims.home(B, MAIN);
    claims.dispatched("b", A);
    claims.begin(A, "starts-b", 10, command([MAIN]));
    claims.begin(B, "script", 12, command([MAIN]));
    expect(claimants(claims, `${MAIN}/src/made.py`, 13)).toEqual(["b"]);
    // Through a session in between, too.
    claims.home({ sessionId: "c" }, MAIN);
    claims.dispatched("c", B);
    claims.begin({ sessionId: "c" }, "script", 20, command([MAIN]));
    expect(claimants(claims, `${MAIN}/src/deeper.py`, 21)).toEqual(["c"]);
    // Alone, the session that started another still claims what its own call wrote.
    claims.finish(B, "script", 14, "ok");
    expect(claimants(claims, `${MAIN}/src/later.py`, 15)).toEqual(["a"]);
  });

  it("never gives a change only presence claims to a subagent's main agent beside the subagent", () => {
    const claims = new RepositoryClaims();
    claims.home(A, MAIN);
    claims.begin(A, "build", 10, command([MAIN]));
    claims.begin({ sessionId: "a", agentId: "x" }, "script", 12, command([MAIN]));
    expect(claimants(claims, `${MAIN}/src/made.py`, 13)).toEqual(["a/x"]);
  });

  it("keeps a session that started another a claimant where its command names the file", () => {
    const claims = new RepositoryClaims();
    claims.dispatched("b", A);
    claims.begin(A, "writer", 10, command([MAIN], [`${MAIN}/src/out.py`]));
    claims.begin(B, "script", 10, command([MAIN]));
    expect(claimants(claims, `${MAIN}/src/out.py`, 15)).toEqual(["a"]);
  });

  it("forgets a session's lineage when it is released", () => {
    const claims = new RepositoryClaims();
    claims.dispatched("b", A);
    claims.release("b", 5);
    claims.begin(A, "starts-b", 10, command([MAIN]));
    claims.begin(B, "script", 12, command([MAIN]));
    expect(claimants(claims, `${MAIN}/src/made.py`, 13).sort()).toEqual(["a", "b"]);
  });

  it("holds a session live from its first home to its release, whatever its subagents' homes", () => {
    const claims = new RepositoryClaims();
    expect(claims.live("a")).toBe(false);
    claims.home(A, MAIN);
    claims.home({ sessionId: "a", agentId: "sub" }, W1);
    expect([claims.live("a"), claims.live("b")]).toEqual([true, false]);
    claims.release("a", 20);
    expect(claims.live("a")).toBe(false);
  });
});
