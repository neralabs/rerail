import { describe, expect, it } from "vitest";
import { KNOWN_BUGS, knownBug, knownBugTest } from "./support/known-bugs.js";

describe("a known bug's check", () => {
  it("passes while the bug holds: its assertion fails after the steps before it succeeded", async () => {
    const check = knownBugTest("known bug #1", async (bug) => {
      const shown = "audit unavailable";
      bug.expectFixed(() => expect(shown).not.toContain("audit unavailable"));
    });
    await expect(check()).resolves.toBeUndefined();
  });

  it("fails, naming the error, when the body fails before it reaches the bug's assertion", async () => {
    const check = knownBugTest("known bug #1", async (bug) => {
      throw new Error("the daemon is not running");
      bug.expectFixed(() => expect(true).toBe(false));
    });
    await expect(check()).rejects.toThrow(/known bug #1: failed before reaching the bug's assertion.*the daemon is not running/su);
  });

  it("fails when a precondition's own assertion fails before the bug's assertion", async () => {
    const check = knownBugTest("known bug #1", async (bug) => {
      expect({ status: 500 }, "the API answers").toEqual({ status: 200 });
      bug.expectFixed(() => expect(true).toBe(false));
    });
    await expect(check()).rejects.toThrow(/failed before reaching the bug's assertion/u);
  });

  it("fails once the bug is fixed: the assertion passes", async () => {
    const check = knownBugTest("known bug #1", async (bug) => {
      bug.expectFixed(() => expect("rules on").not.toContain("audit unavailable"));
    });
    await expect(check()).rejects.toThrow(/known bug #1 no longer holds/u);
  });

  it("fails when the body never reaches the bug's assertion", async () => {
    const check = knownBugTest("known bug #1", async () => undefined);
    await expect(check()).rejects.toThrow(/never reached the bug's assertion/u);
  });

  it("fails when the bug's assertion throws something other than an assertion failure", async () => {
    const check = knownBugTest("known bug #1", async (bug) => {
      const audit = undefined as { status: string } | undefined;
      bug.expectFixed(() => expect(audit!.status).toBe("completed"));
    });
    await expect(check()).rejects.toThrow(/threw TypeError, not an assertion failure/u);
  });

  it("fails when the bug's assertion is asynchronous", async () => {
    const check = knownBugTest("known bug #1", async (bug) => {
      bug.expectFixed((async () => expect(true).toBe(false)) as unknown as () => void);
    });
    await expect(check()).rejects.toThrow(/must be synchronous/u);
  });

  it("fails when the body catches the bug's assertion failure and goes on", async () => {
    const check = knownBugTest("known bug #1", async (bug) => {
      try {
        bug.expectFixed(() => expect(true).toBe(false));
      } catch {
        // swallowed
      }
    });
    await expect(check()).rejects.toThrow(/caught the bug's assertion failure/u);
  });

  it("fails when the body asserts the bug twice", async () => {
    const check = knownBugTest("known bug #1", async (bug) => {
      bug.expectFixed(() => expect(true).toBe(true));
      bug.expectFixed(() => expect(true).toBe(true));
    });
    await expect(check()).rejects.toThrow(/once/u);
  });
});

describe("the known bugs", () => {
  it("lists each issue once", () => {
    expect(new Set(KNOWN_BUGS).size).toBe(KNOWN_BUGS.length);
  });

  it("refuses an issue that KNOWN_BUGS does not list", () => {
    expect(() => knownBug(999_999, "not a known bug", async () => undefined)).toThrow(/999999 is not in KNOWN_BUGS/u);
  });
});
