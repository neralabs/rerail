import { mkdirSync, mkdtempSync, readdirSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { rrBudgets } from "../../../src/engine/rr/rr-budgets.js";
import { RrSession } from "../../../src/engine/rr/rr-session.js";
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

/**
 * This file's temporary folder, which `os.tmpdir()` reads (TMPDIR, and TEMP and TMP on Windows) and the session's child
 * inherits: its session directory is made there and nowhere else.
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

/** The session directories in this file's temporary folder. */
const sessionDirectories = () => readdirSync(temporary).filter(name => name.startsWith("rerail-rr-session-"));

describe("a checkout's resident .rerail session", () => {
  it("runs again and again in one process, each run reading the checkout as it is then", async () => {
    writeFileSync(join(root, "a.py"), "shout(1)\n");
    const session = new RrSession(root, rrBudgets());
    try {
      const first = await session.run({ policies: [policy] }, 120_000);
      expect(first).toMatchObject({ status: "completed" });
      expect(first.status === "completed" && first.findings.map(finding => [finding.path, finding.line])).toEqual([["a.py", 1]]);
      writeFileSync(join(root, "b.py"), "x = 1\nshout(2)\n");
      const second = await session.run({ policies: [policy] }, 120_000);
      expect(second.status === "completed" && second.findings.map(finding => [finding.path, finding.line]).sort()).toEqual([["a.py", 1], ["b.py", 2]]);
      expect(session.lost).toBeUndefined();
    } finally {
      await session.close();
    }
  });

  it("is lost once closed: its process is killed and its directory removed, and its runs end, those asked before and after", async () => {
    await expect.poll(() => sessionDirectories()).toEqual([]);
    const session = new RrSession(root, rrBudgets());
    try {
      expect(sessionDirectories()).toHaveLength(1);
      const running = session.run({ policies: [policy] }, 120_000);
      await session.close();
      expect(await running).toMatchObject({ status: "killed", reason: "aborted" });
      expect(session.lost).toBe("the .rerail session process was stopped (aborted)");
      expect(await session.run({ policies: [policy] }, 120_000)).toMatchObject({ status: "killed", reason: "aborted" });
      expect(sessionDirectories()).toEqual([]);
    } finally {
      await session.close();
    }
  });

  it("is lost when its process passes its memory budget", async () => {
    const session = new RrSession(root, { ...rrBudgets(), memoryBytes: 1 });
    try {
      const outcome = await session.run({ policies: [policy] }, 120_000);
      expect(outcome).toMatchObject({ status: "killed", reason: "memory" });
      expect(session.lost).toBe("the .rerail session process was stopped (memory)");
    } finally {
      await session.close();
    }
  });

  it("is lost when a run passes its deadline", async () => {
    const session = new RrSession(root, rrBudgets());
    try {
      expect(await session.run({ policies: [policy] }, 1)).toMatchObject({ status: "killed", reason: "deadline" });
      expect(session.lost).toBe("the .rerail session process was stopped (deadline)");
    } finally {
      await session.close();
    }
  });

  it("says why when its process cannot start, and leaves no directory", async () => {
    const session = new RrSession(join(temporary, "no-such-checkout"), rrBudgets());
    const outcome = await session.run({ policies: [policy] }, 120_000);
    expect(outcome.status).toBe("failed");
    expect(session.lost).toMatch(/^the \.rerail session process (exited|did not start)/);
    await expect.poll(() => sessionDirectories()).toEqual([]);
  });
});
