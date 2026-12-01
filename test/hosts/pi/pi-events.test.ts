import { join, resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { passLineage, piCallEvent, piSession } from "../../../src/hosts/pi/pi-events.js";

// A session's folder is absolute in the platform's form: on Windows it has a drive.
const ROOT = resolve("/", "repo", "main");

/** The effect Pi's adapter gives a call of `toolName` with `input`, in a session at `ROOT`. */
function effectOf(toolName: string, input: unknown): unknown {
  const event = piCallEvent("s", { toolCallId: "t", toolName, input }, ROOT);
  return event.kind === "call" ? event.effect : undefined;
}

describe("Pi's call events", () => {
  it("keeps the call as Pi sent it, with no folder of its own", () => {
    const event = piCallEvent("s", { toolCallId: "t", toolName: "bash", input: { command: "make" } }, ROOT);
    expect(event).toEqual({
      kind: "call", eventId: "tool-call:t", sessionId: "s", toolCallId: "t", toolName: "bash", input: { command: "make" },
      effect: { kind: "command", command: "make", shell: "posix", background: false },
    });
  });

  it("says edit and write write the file they name, relative ones from the session's folder", () => {
    expect(effectOf("edit", { path: "src/a.py", oldText: "x = 0", newText: "x = 1" })).toEqual({ kind: "edit", files: [join(ROOT, "src", "a.py")] });
    expect(effectOf("write", { path: resolve("/", "elsewhere", "b.py"), content: "y = 1\n" })).toEqual({ kind: "edit", files: [resolve("/", "elsewhere", "b.py")] });
  });

  it("says an edit naming no file, or a shell call with no command, may write anything", () => {
    expect(effectOf("edit", {})).toEqual({ kind: "other" });
    expect(effectOf("bash", { command: "  " })).toEqual({ kind: "other" });
  });

  it.each(["read", "grep", "find", "ls"])("says %s writes nothing", toolName => {
    expect(effectOf(toolName, { path: "src" })).toEqual({ kind: "read" });
  });

  // `rerail_fix`'s child pi runs with no extensions, so it is no session: its writes are the calling session's.
  it("says rerail_fix, like any other tool, may write anything", () => {
    expect(effectOf("rerail_fix", { violations: [] })).toEqual({ kind: "other" });
    expect(effectOf("deploy", { target: "src" })).toEqual({ kind: "other" });
  });
});

describe("Pi's session lineage", () => {
  it("names the inherited session only when it is another, nonblank one", () => {
    expect(piSession("child", ROOT, { RERAIL_SESSION_ID: "parent" })).toEqual({ host: "pi", sessionId: "child", cwd: ROOT, dispatchedBy: { sessionId: "parent" } });
    expect(piSession("child", ROOT, { RERAIL_SESSION_ID: " " })).toEqual({ host: "pi", sessionId: "child", cwd: ROOT });
    expect(piSession("child", ROOT, { RERAIL_SESSION_ID: "child" })).toEqual({ host: "pi", sessionId: "child", cwd: ROOT });
  });

  it("names its own session for the processes it starts", () => {
    const environment: NodeJS.ProcessEnv = {};
    passLineage(environment, "parent");
    expect(piSession("child", ROOT, environment)).toMatchObject({ dispatchedBy: { sessionId: "parent" } });
  });
});
