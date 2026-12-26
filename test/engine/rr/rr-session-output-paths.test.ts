import { ChildProcess } from "node:child_process";
import { rm } from "node:fs/promises";
import { join } from "node:path";
import { setImmediate, setTimeout } from "node:timers/promises";
import { expect, it, vi } from "vitest";
import { FOLDER_REMOVAL_RETRIES } from "../../../src/engine/file-replace.js";
import { localWorkerBudgets, rrBudgets } from "../../../src/engine/rr/rr-budgets.js";
import { RrSession } from "../../../src/engine/rr/rr-session.js";
import { holdRemovals } from "../../support/platform/held-removal.js";

vi.mock("node:fs/promises", { spy: true });
vi.mock("node:timers/promises", { spy: true });

function outputOf(message: object) {
  if (!("run" in message)) throw new Error("expected a run");
  const run = message.run;
  if (typeof run !== "object" || run === null || !("out" in run) || typeof run.out !== "string") throw new Error("expected an output path");
  return { ...run, out: run.out };
}

// Only the failed removals leave a finding. Reading that path again would report it for a clean checkout.
function worker() {
  const child = new ChildProcess();
  const paths: string[] = [];
  const retired: string[] = [];
  let dirty: string | undefined;
  let releasing = false;
  const release = vi.fn(() => true);
  child.send = (message: unknown) => {
    if (typeof message !== "object" || message === null || !("id" in message)) throw new Error("expected a request");
    expect(releasing, "the worker must finish releasing the output before the next request").toBe(false);
    if ("retireOutput" in message && typeof message.retireOutput === "string") {
      retired.push(message.retireOutput);
      releasing = true;
      void setImmediate().then(() => {
        releasing = false;
        child.emit("message", release() ? { id: message.id, ok: true, value: null } : { id: message.id, ok: false, message: "release refused" });
      });
      return true;
    }
    const run = outputOf(message);
    paths.push(run.out);
    if ("root" in run && run.root === "bad") dirty = run.out;
    const findings = run.out === dirty ? [{ path: "bad.py", message: "shout() is called here" }] : [];
    child.emit("message", { id: message.id, ok: true, value: { findings, failures: [], files: 1 } });
    return true;
  };
  const closed = vi.fn();
  child.once("close", closed);
  const exit = () => child.emit("close", 0, null);
  child.kill = exit;
  return { paths, retired, release, closed, exit, start: () => ({ child, directory: join("scratch", "worker"), removed: Promise.resolve() }) };
}

it("stops a missing image's preparation and the file's check at the one deadline the run was given", async () => {
  vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout", "performance"] });
  const fake = worker();
  const { child } = fake.start();
  const send = child.send;
  const inputs: unknown[] = [];
  child.send = message => {
    if (typeof message === "object" && message !== null && "id" in message && "openProgram" in message) {
      return child.emit("message", { id: message.id, ok: true, value: false });
    }
    if (typeof message === "object" && message !== null && "run" in message) {
      const run = outputOf(message);
      if ("inputFiles" in run) inputs.push(run.inputFiles);
      // The preparation takes 40 s of the run's 60 s, and the file's check 30 s more.
      vi.advanceTimersByTime(inputs.length === 1 ? 40_000 : 30_000);
      if (inputs.length === 1 && "id" in message) {
        // An error from one policy in the empty run is not the result of checking the file with the others.
        const failures = [{ policy: "other", message: "invalid rule" }];
        return child.emit("message", { id: message.id, ok: true, value: { findings: [], failures, files: 0 } });
      }
    }
    return send(message);
  };
  const session = new RrSession(localWorkerBudgets(), undefined, { start: fake.start, removeOutput: async () => undefined });
  try {
    const answer = await session.run("repo", { policies: ["rule", "other"], programKey: "a".repeat(64), inputFiles: ["edit.py"] }, 60_000);
    expect([inputs, answer]).toMatchObject([[[], ["edit.py"]], { status: "killed", reason: "deadline", budgets: { deadlineMs: 60_000 } }]);
  } finally {
    vi.useRealTimers();
    await session.close();
  }
});

it("prepares a private batch only on the first edit of its dialect and scope, and only from a sample in no folder", async () => {
  const fake = worker();
  const { child } = fake.start();
  const send = child.send;
  const samples: unknown[] = [];
  child.send = (message: unknown) => {
    if (typeof message !== "object" || message === null || !("id" in message)) throw new Error("expected a request");
    if ("openProgram" in message) return child.emit("message", { id: message.id, ok: true, value: false });
    if ("samples" in message && message.samples !== undefined) samples.push(message.samples);
    return send(message);
  };
  const session = new RrSession(localWorkerBudgets(), undefined, { start: fake.start, removeOutput: async () => undefined });
  const rule = (path: string, include: string[], exclude: string[] = []) => ({ files: [], config: null, documents: [{ path, language: "typescript", scope: { include, exclude, text: [] } }] });
  const programRules = [rule("all", []), rule("tests", ["**/*.test.ts"]), rule("sources", [], ["**/test/**"])];
  const key = "a".repeat(64);
  try {
    // Only a file under test/ selects the batch without "sources", and no file in no folder does: the child refuses a
    // sample in a folder, which would fail that edit's check, so the edit sends none.
    for (const [index, path] of ["first.js", "next.js", "source.ts", "source.test.ts", "test/source.ts"].entries()) {
      const programKey = index === 0 ? key : { resident: key };
      await session.run("repo", { policies: ["all", "tests", "sources"], programRules, programKey, inputFiles: [path] }, 60_000);
    }
    expect(samples).toEqual([["x.js"], ["x.ts"], ["x.test.ts"]]);
  } finally {
    await session.close();
  }
});

it("uses at most two output paths over file-local checks in four checkouts and retires the last on forget", async () => {
  const child = worker();
  const removals: string[] = [];
  const session = new RrSession(rrBudgets(), undefined, {
    start: child.start,
    removeOutput: async out => { removals.push(out); },
  });
  try {
    for (const root of ["one", "two", "three", "four"]) {
      const answer = await session.run(root, { policies: [], inputFiles: ["edit.py"] }, 1_000);
      expect(answer.status).toBe("completed");
    }
    expect(child.paths).toHaveLength(4);
    expect(new Set(child.paths).size).toBeLessThanOrEqual(2);
    session.forget("four");
    await vi.waitFor(() => {
      expect(removals).toEqual(child.paths);
      expect(child.retired).toEqual(child.paths);
    });
  } finally {
    await session.close();
  }
});

it("checks while a folder removal is pending, then reuses only the slot whose removal succeeded", async () => {
  const child = worker();
  const started = Promise.withResolvers<string>();
  const held = Promise.withResolvers<void>();
  const session = new RrSession(rrBudgets(), undefined, {
    start: child.start,
    removeOutput: out => {
      if (out !== child.paths[0]) return Promise.resolve();
      started.resolve(out);
      return held.promise;
    },
  });
  try {
    const run = (root: string) => session.run(root, { policies: [] }, 1_000);
    expect(await run("bad")).toMatchObject({ status: "completed", findings: [{ path: "bad.py", message: "shout() is called here" }] });
    session.forget("bad");
    const checked = Promise.all([started.promise, run("clean")]);
    expect(await Promise.race([checked, setTimeout(2_000, "waiting for removal", { ref: false })]))
      .toMatchObject([child.paths[0], { status: "completed", findings: [], failures: [] }]);
    held.reject(new Error("folder is held"));
    await Promise.allSettled([held.promise]);
    expect(await run("another")).toMatchObject({ status: "completed", findings: [], failures: [] });
    session.forget("clean");
    expect(await run("last")).toMatchObject({ status: "completed", findings: [], failures: [] });
    expect(child.paths[3]).toBe(child.paths[1]);
  } finally {
    held.resolve();
    await session.close();
  }
});

it("ends the worker holding unreleased records when it refuses to retire an output", async () => {
  const child = worker();
  const session = new RrSession(rrBudgets(), undefined, { start: child.start, removeOutput: async () => {} });
  try {
    expect((await session.run("first", { policies: [] }, 1_000)).status).toBe("completed");
    child.release.mockReturnValueOnce(false);
    session.forget("first");
    const next = await session.run("next", { policies: [] }, 1_000);
    expect(child.paths).toHaveLength(1);
    expect(child.closed).toHaveBeenCalledOnce();
    expect(next.status).toBe("failed");
    if (next.status === "failed") {
      expect(next.message).toContain("did not start");
      expect(next.message).toContain("release refused");
    }
  } finally {
    // Let close finish even if the session marked itself lost but left the child running.
    child.exit();
    await session.close();
  }
});

it("keeps a dirty output out of use after the default removal exhausts its retries", async () => {
  const child = worker();
  const session = new RrSession(rrBudgets(), undefined, { start: child.start });
  const actual = await vi.importActual<typeof import("node:fs/promises")>("node:fs/promises");
  const refused = holdRemovals(vi.mocked(rm), actual.rm, Infinity);
  // Skip only the backoff. Let the default callback decide when to stop retrying.
  vi.mocked(setTimeout).mockResolvedValue(undefined);
  try {
    const run = (root: string) => session.run(root, { policies: [] }, 1_000);
    expect(await run("bad")).toMatchObject({ status: "completed", findings: [{ path: "bad.py" }] });
    session.forget("bad");
    const attempts = Array(FOLDER_REMOVAL_RETRIES.maxRetries + 1).fill(child.paths[0]);
    await vi.waitFor(() => expect(refused).toEqual(attempts));
    expect(await run("clean")).toMatchObject({ status: "completed", findings: [], failures: [] });
  } finally {
    vi.mocked(setTimeout).mockRestore();
    vi.mocked(rm).mockRestore();
    await session.close();
  }
});
