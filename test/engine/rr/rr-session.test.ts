import { chmodSync, closeSync, constants, existsSync, mkdirSync, mkdtempSync, openSync, readdirSync, readFileSync, readlinkSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { setTimeout } from "node:timers/promises";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { removeWithRetry } from "../../../src/engine/file-replace.js";
import { rrBudgets } from "../../../src/engine/rr/rr-budgets.js";
import { RR_CHILDREN_FOLDER } from "../../../src/engine/rr/rr-child-process.js";
import type { RrRunOutcome } from "../../../src/engine/rr/rr-runner.js";
import { RrSession } from "../../../src/engine/rr/rr-session.js";
import { defaultRerailHome } from "../../../src/engine/storage/rerail-home.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

/** Each call of `shout()`. */
const SHOUT = `.policy "rr-session-shout" revision 1
.description "Calls of shout()."
.language python
.mode steer
.scope include "**/*.py"

.violation Shout(at: node) "shout() is called here"
Shout(c) :- kind(c, "call"), field(c, "function", f), text(f, "shout").
`;

/** Each call of `name()`, with a fix that calls quiet() instead, and the call's argument (a regex group's span). */
function called(name: string): string {
  return `.policy "rr-session-${name}" revision 1
.description "Calls of ${name}()."
.language python
.mode steer
.scope include "**/*.py"

.violation Called(at: node) "${name}() is called here"
    fix quiet "Call quiet() instead"
.violation Argument(at: loc) "${name}() is given an argument here"
Called(c) :- kind(c, "call"), field(c, "function", f), text(f, "${name}").
Argument(g) :- kind(c, "call"), field(c, "function", f), text(f, "${name}"), match("[a-z]+[(](?<g>[^)]*)[)]", c).
quiet(c) :- field(c, "function", f) => replace(f, \`quiet\`).
`;
}

/**
 * This file's temporary folder, which `os.tmpdir()` reads (TMPDIR, and TEMP and TMP on Windows) and the session's child
 * inherits: the checkouts and rules are made there. The session's own directory is in this file's Rerail home.
 */
let temporary: string;
const TEMPORARY_VARIABLES = ["TMPDIR", "TEMP", "TMP"] as const;
const previous = new Map<string, string | undefined>();
let root: string;
let policy: string;

beforeAll(() => {
  temporary = realpathSync(mkdtempSync(join(tmpdir(), "rr-session-test-")));
  for (const name of TEMPORARY_VARIABLES) {
    previous.set(name, process.env[name]);
    process.env[name] = temporary;
  }
  root = join(temporary, "checkout");
  mkdirSync(root);
  policy = join(temporary, "shout.rerail");
  writeFileSync(policy, SHOUT);
});

afterAll(async () => {
  for (const [name, value] of previous) {
    if (value === undefined) delete process.env[name];
    else process.env[name] = value;
  }
  await removeFolder(temporary);
});

/** The folder the session children's directories are made in: this file's Rerail home's. */
const children = () => join(defaultRerailHome(), RR_CHILDREN_FOLDER);

/** The session directories made for this file's sessions. */
const sessionDirectories = () => (existsSync(children()) ? readdirSync(children()).filter(name => name.startsWith("session-")) : []);

/** `read` of `path`, a /proc entry, or "" where its process ended or it is not for this user to read. */
function readable(path: string, read: (path: string) => string = entry => readFileSync(entry, "utf8")): string {
  try {
    return read(path);
  } catch {
    return "";
  }
}

// Each test starts a resident node child that loads the engine, and the first run compiles its policy cold: on a
// loaded runner that passes vitest's default 5 s while the runs are still on their way to completing.
describe("a checkout's resident .rerail session", { timeout: 60_000 }, () => {
  it("runs again and again in one process, each run reading the checkout as it is then", async () => {
    writeFileSync(join(root, "a.py"), "shout(1)\n");
    const session = new RrSession(rrBudgets());
    try {
      const first = await session.run(root, { policies: [policy] }, 120_000);
      expect(first).toMatchObject({ status: "completed" });
      expect(first.status === "completed" && first.findings.map(finding => [finding.path, finding.line])).toEqual([["a.py", 1]]);
      writeFileSync(join(root, "b.py"), "x = 1\nshout(2)\n");
      const second = await session.run(root, { policies: [policy] }, 120_000);
      expect(second.status === "completed" && second.findings.map(finding => [finding.path, finding.line]).sort()).toEqual([["a.py", 1], ["b.py", 2]]);
      expect(session.lost).toBeUndefined();
    } finally {
      await session.close();
    }
  });

  it("is lost once closed: its process is killed and its directory removed, and its runs end, those asked before and after", async () => {
    await expect.poll(() => sessionDirectories()).toEqual([]);
    const session = new RrSession(rrBudgets());
    try {
      expect(sessionDirectories()).toHaveLength(1);
      const running = session.run(root, { policies: [policy] }, 120_000);
      await session.close();
      expect(await running).toMatchObject({ status: "killed", reason: "aborted" });
      expect(session.lost).toBe("the .rerail session process was stopped (aborted)");
      expect(await session.run(root, { policies: [policy] }, 120_000)).toMatchObject({ status: "killed", reason: "aborted" });
      expect(sessionDirectories()).toEqual([]);
    } finally {
      await session.close();
    }
  });

  it("rejects an older engine without retireOutput before it takes a run", async () => {
    const engine = join(temporary, "older.cjs");
    writeFileSync(engine, 'exports.RrSession = class { run() { throw new Error("took a run"); } };\n');
    vi.stubEnv("RERAIL_ENGINE_PATH", engine);
    try {
      const session = new RrSession(rrBudgets());
      try {
        expect(await session.run(root, { policies: [] }, 10_000)).toMatchObject({
          status: "failed", message: expect.stringContaining("retireOutput"),
        });
      } finally {
        await session.close();
      }
    } finally {
      vi.unstubAllEnvs();
    }
  });

  it("is lost when its process passes its memory budget", async () => {
    const session = new RrSession({ ...rrBudgets(), memoryBytes: 1 });
    try {
      const outcome = await session.run(root, { policies: [policy] }, 120_000);
      expect(outcome).toMatchObject({ status: "killed", reason: "memory" });
      expect(session.lost).toBe("the .rerail session process was stopped (memory)");
    } finally {
      await session.close();
    }
  });

  it("is lost when a run passes its deadline, reporting that run's own deadline, and says a run asked after did not start", async () => {
    const session = new RrSession(rrBudgets());
    try {
      expect(await session.run(root, { policies: [policy] }, 1)).toMatchObject({ status: "killed", reason: "deadline", budgets: { deadlineMs: 1 } });
      expect(session.lost).toBe("the .rerail session process was stopped (deadline)");
      expect(await session.run(root, { policies: [policy] }, 120_000)).toEqual({
        status: "failed", message: "the run did not start: the .rerail session process was stopped (deadline)",
      });
    } finally {
      await session.close();
    }
  });

  it("answers a run over a checkout that is not there with why, its process running on, and leaves no directory once closed", async () => {
    const session = new RrSession(rrBudgets());
    try {
      const outcome = await session.run(join(temporary, "no-such-checkout"), { policies: [policy] }, 120_000);
      expect(outcome.status).toBe("failed");
      expect(session.lost).toBeUndefined();
    } finally {
      await session.close();
    }
    expect(sessionDirectories()).toEqual([]);
  });

  // Windows refuses to remove a folder a process runs in, so a session child running in the checkout kept a person
  // from deleting or replacing it. Where Linux shows a process's working directory and open files (/proc).
  it.runIf(process.platform === "linux")("runs in its own directory and holds nothing in the checkout, which may be removed and made again at its path", async () => {
    const checkout = join(temporary, "replaced");
    mkdirSync(checkout);
    writeFileSync(join(checkout, "a.py"), "shout(1)\n");
    const session = new RrSession(rrBudgets());
    try {
      expect(await session.run(checkout, { policies: [policy] }, 120_000)).toMatchObject({ status: "completed" });
      const [directory] = sessionDirectories();
      const pid = readdirSync("/proc").find(entry => /^\d+$/u.test(entry) && readable(`/proc/${entry}/cmdline`).includes(join(children(), directory!)));
      expect(readlinkSync(`/proc/${pid}/cwd`)).toBe(join(children(), directory!));
      const held = readdirSync(`/proc/${pid}/fd`).map(fd => readable(`/proc/${pid}/fd/${fd}`, readlinkSync)).filter(target => target.startsWith(checkout));
      expect(held).toEqual([]);
      await removeFolder(checkout);
      mkdirSync(checkout);
      writeFileSync(join(checkout, "b.py"), "x = 1\nshout(2)\n");
      const again = await session.run(checkout, { policies: [policy] }, 120_000);
      expect(again.status === "completed" && again.findings.map(finding => [finding.path, finding.line])).toEqual([["b.py", 2]]);
    } finally {
      await session.close();
    }
  });

  // Windows does not refuse a removal by a folder's mode bits, and the superuser ignores them.
  it.skipIf(process.platform === "win32" || process.getuid?.() === 0)("leaves its directory where it cannot be removed, and throws nothing in this process", async () => {
    const held = join(temporary, "held");
    mkdirSync(held);
    const home = process.env.RERAIL_HOME;
    process.env.RERAIL_HOME = held;
    const session = new RrSession(rrBudgets());
    process.env.RERAIL_HOME = home;
    const folder = join(held, RR_CHILDREN_FOLDER);
    const [directory] = readdirSync(folder);
    chmodSync(folder, 0o555);
    try {
      await session.close();
      expect(readdirSync(folder)).toEqual([directory]);
    } finally {
      chmodSync(folder, 0o755);
    }
  });

  // Four runs, two of them cold.
  it("finds after a rule set shrinks and a file changes what a run with nothing kept finds, spans and fixes alike", async () => {
    const checkout = join(temporary, "shrinking");
    mkdirSync(checkout);
    const [a, b, c] = ["a", "b", "c"].map(name => {
      const path = join(temporary, `${name}.rerail`);
      writeFileSync(path, called(name));
      return path;
    }) as [string, string, string];
    writeFileSync(join(checkout, "m.py"), "a(1)\nb(1)\nc(1)\n");
    // Each policy runs alone, into an outputs directory of its own by its place in the run, as a policy of a language
    // of its own does, or one that asks for guests: c's is the third in the first run, the second after.
    process.env.RERAIL_BATCH_PACK = "off";
    const session = new RrSession(rrBudgets());
    const cold = new RrSession(rrBudgets());
    delete process.env.RERAIL_BATCH_PACK;
    try {
      expect(await session.run(checkout, { policies: [a, b, c] }, 120_000)).toMatchObject({ status: "completed" });
      expect(await session.run(checkout, { policies: [b, c] }, 120_000)).toMatchObject({ status: "completed" });
      // c()'s argument moves along its line: a finding's span reads the columns its run's outputs give its line.
      writeFileSync(join(checkout, "m.py"), "x = 0\nb(22)\ny = c(333)\nb(4)\n");
      const kept = await session.run(checkout, { policies: [b, c] }, 120_000);
      const fresh = await cold.run(checkout, { policies: [b, c] }, 120_000);
      // In one order, whatever order a run gave them in.
      const found = (outcome: RrRunOutcome) => outcome.status !== "completed" ? outcome
        : [...outcome.findings].sort((left, right) => JSON.stringify(left).localeCompare(JSON.stringify(right)));
      expect(found(fresh)).toHaveLength(6);
      expect(found(kept)).toEqual(found(fresh));
    } finally {
      await Promise.all([session.close(), cold.close()]);
    }
  });

  // Four runs over two checkouts in one session, and one in each of two fresh sessions.
  it("runs over several checkouts, each run finding in its own checkout what a fresh session finds there, spans and fixes alike, each keeping its outputs until forgotten", async () => {
    const [one, two] = ["one", "two"].map(name => {
      const checkout = join(temporary, `several-${name}`);
      mkdirSync(checkout);
      writeFileSync(join(checkout, "shared.py"), "b(22)\nx = b(1)\n");
      return checkout;
    }) as [string, string];
    writeFileSync(join(one, "m.py"), "b(1)\n");
    writeFileSync(join(two, "m.py"), "y = 0\nz = b(333)\n");
    const rule = join(temporary, "several.rerail");
    writeFileSync(rule, called("b"));
    const earlier = new Set(sessionDirectories());
    const session = new RrSession(rrBudgets());
    const [directory] = sessionDirectories().filter(name => !earlier.has(name));
    const outputs = () => readdirSync(join(children(), directory!, "out"));
    const fresh = [new RrSession(rrBudgets()), new RrSession(rrBudgets())] as const;
    const found = (outcome: RrRunOutcome) => outcome.status !== "completed" ? outcome
      : [...outcome.findings].sort((left, right) => JSON.stringify(left).localeCompare(JSON.stringify(right)));
    try {
      expect(await session.run(one, { policies: [rule] }, 120_000)).toMatchObject({ status: "completed" });
      const second = await session.run(two, { policies: [rule] }, 120_000);
      writeFileSync(join(one, "m.py"), "w = 1\nb(4444)\n");
      const first = await session.run(one, { policies: [rule] }, 120_000);
      expect(outputs()).toHaveLength(2);
      expect(found(first)).toHaveLength(6);
      expect(found(first)).toEqual(found(await fresh[0].run(one, { policies: [rule] }, 120_000)));
      expect(found(second)).toEqual(found(await fresh[1].run(two, { policies: [rule] }, 120_000)));
      session.forget(two);
      expect(await session.run(one, { policies: [rule] }, 120_000)).toMatchObject({ status: "completed" });
      await expect.poll(() => outputs()).toHaveLength(1);
    } finally {
      await Promise.all([session.close(), ...fresh.map(each => each.close())]);
    }
  });

  it("stops hiding files under retired outputs even when repeated removals fail", async () => {
    const checkout = join(temporary, "failed-removals");
    mkdirSync(checkout);
    writeFileSync(join(checkout, "edit.py"), "shout(1)\n");
    const retired: string[] = [];
    const session = new RrSession(rrBudgets(), undefined, {
      removeOutput: async path => {
        retired.push(path);
        throw new Error("folder is held");
      },
    });
    try {
      for (let i = 0; i < 3; i++) {
        const result = await session.run(checkout, { policies: [policy], inputFiles: ["edit.py"] }, 10_000);
        expect(result).toMatchObject({ status: "completed", failures: [], findings: [{ path: "edit.py" }] });
      }
      session.forget(checkout);
      await expect.poll(() => retired, { timeout: 10_000 }).toHaveLength(3);
      expect(new Set(retired).size).toBe(3);
      // A listing skips the engine's own directories. Mark each nested output and list from above it.
      for (const path of retired) {
        const image = readdirSync(path, { recursive: true, encoding: "utf8" }).find(file => file.endsWith("outputs.rro"));
        if (image === undefined) throw new Error("missing rule output");
        const marker = join(dirname(image), "visible.py");
        writeFileSync(join(path, marker), "x = 1\n");
        const listed = await session.run(path, { policies: [] }, 10_000);
        expect(listed).toMatchObject({ status: "completed", failures: [], paths: expect.arrayContaining([marker.replaceAll("\\", "/")]) });
      }
    } finally {
      await session.close();
    }
  });

  it("checks another file while removal is pending and reuses a clean output on the third check", async () => {
    const checkout = join(temporary, "held-output");
    mkdirSync(checkout);
    writeFileSync(join(checkout, "bad.py"), "shout(1)\n");
    writeFileSync(join(checkout, "clean.py"), "x = 1\n");
    const held = Promise.withResolvers<string>();
    const unlocked = Promise.withResolvers<void>();
    const retired = new Set<string>();
    const cleaned: string[] = [];
    let removal: Promise<void> | undefined;
    let fd: number | undefined;
    const session = new RrSession(rrBudgets(), undefined, {
      removeOutput: path => {
        retired.add(path);
        if (removal !== undefined) return removeWithRetry(path).then(() => { cleaned.push(path); });
        const wait = () => {
          held.resolve(path);
          return unlocked.promise;
        };
        // Unix can unlink an open file. Pause before removal there, and at the first real retry on Windows.
        if (process.platform !== "win32") return removal = wait().then(() => removeWithRetry(path));
        fd = openSync(join(path, "held"), constants.O_CREAT | constants.O_EXCL | constants.O_WRONLY | 0x10000000);
        return removal = removeWithRetry(path, { sleep: wait });
      },
    });
    const run = (file: string) => session.run(checkout, { policies: [policy], inputFiles: [file] }, 20_000);
    const clean = { status: "completed", paths: ["clean.py"], findings: [], failures: [] };
    try {
      expect(await run("bad.py")).toMatchObject({ status: "completed", findings: [{ path: "bad.py" }], failures: [] });
      try {
        const checked = Promise.all([held.promise, run("clean.py")]);
        expect(await Promise.race([checked, setTimeout(10_000, "waiting for removal", { ref: false })]))
          .toMatchObject([expect.any(String), clean]);
      } finally {
        if (fd !== undefined) closeSync(fd);
        unlocked.resolve();
      }
      const old = await held.promise;
      await removal;
      expect(existsSync(old)).toBe(false);
      cleaned.push(old);
      expect(await run("clean.py")).toMatchObject(clean);
      expect(retired.size).toBe(2);
      expect(cleaned.filter(existsSync)).toHaveLength(1);
    } finally {
      await session.close();
    }
  });

  it("isolates outputs across sequential inputFiles checks on one session without leaking earlier files' findings", async () => {
    const checkout = join(temporary, "input-files-iso");
    mkdirSync(checkout);
    writeFileSync(join(checkout, "bad.py"), "b(1)\n");
    writeFileSync(join(checkout, "clean.py"), "x = 1\n");
    const rule = join(temporary, "input-files-iso.rerail");
    writeFileSync(rule, called("b"));
    const session = new RrSession(rrBudgets());
    try {
      const first = await session.run(checkout, { policies: [rule], inputFiles: ["bad.py"] }, 60_000);
      expect(first.status).toBe("completed");
      if (first.status !== "completed") throw new Error("expected completed");
      expect(first.findings.length).toBeGreaterThan(0);
      expect([...new Set(first.findings.map(f => f.path))]).toEqual(["bad.py"]);
      expect(first.paths).toEqual(["bad.py"]);

      const second = await session.run(checkout, { policies: [rule], inputFiles: ["clean.py"] }, 60_000);
      expect(second.status).toBe("completed");
      if (second.status !== "completed") throw new Error("expected completed");
      expect(second.findings).toEqual([]);
      expect(second.paths).toEqual(["clean.py"]);
    } finally {
      await session.close();
    }
  });
});
