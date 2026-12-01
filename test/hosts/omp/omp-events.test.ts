import { join, resolve } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { ompCallEvent, ompSession } from "../../../src/hosts/omp/omp-events.js";
import { noteSubagentSpawn, takeSubagentSpawn } from "../../../src/hosts/omp/omp-lineage.js";

// A session's folder is absolute in the platform's form: on Windows it has a drive.
const ROOT = resolve("/", "repo", "main");

/** Takes every spawn still pending, so each case starts with none. */
function drainSpawns(): void {
  while (takeSubagentSpawn("drain") !== undefined);
}

afterEach(drainSpawns);

describe("ompCallEvent", () => {
  it("is the tool call OMP's hook sent, with no folder of its own", () => {
    expect(ompCallEvent("s", { toolCallId: "t", toolName: "mcp__acme__deploy", input: { target: "src" } }, ROOT)).toEqual({
      kind: "call",
      eventId: "tool-call:t",
      sessionId: "s",
      toolCallId: "t",
      toolName: "mcp__acme__deploy",
      input: { target: "src" },
      effect: { kind: "other" },
    });
  });

  it("says each of OMP's edit tools writes the files its input names, from the session's folder", () => {
    const patch = "*** Begin Patch\n*** Update File: src/b.py\n@@\n-x = 0\n+x = 1\n*** End Patch\n";
    const cases: ReadonlyArray<[string, unknown, string[]]> = [
      ["edit", { input: "[src/a.py#1A2B]\nPUT 1.=1:\n+x = 1\n" }, [join(ROOT, "src", "a.py")]],
      ["write", { path: join(ROOT, "src", "c.py"), content: "x = 1\n" }, [join(ROOT, "src", "c.py")]],
      ["ast_edit", { paths: ["src/a.py"] }, [join(ROOT, "src", "a.py")]],
      ["apply_patch", { input: patch }, [join(ROOT, "src", "b.py")]],
    ];
    for (const [toolName, input, files] of cases) {
      expect(ompCallEvent("s", { toolCallId: "t", toolName, input }, ROOT), toolName).toMatchObject({ effect: { kind: "edit", files } });
    }
  });

  it("says an edit tool's call that names no file may write anything", () => {
    expect(ompCallEvent("s", { toolCallId: "t", toolName: "edit", input: {} }, ROOT)).toMatchObject({ effect: { kind: "other" } });
  });

  it("says bash runs its command in the foreground, and bash without one may run anything", () => {
    expect(ompCallEvent("s", { toolCallId: "t", toolName: "bash", input: { command: "make" } }, ROOT)).toMatchObject({
      effect: { kind: "command", command: "make", background: false },
    });
    expect(ompCallEvent("s", { toolCallId: "t", toolName: "bash", input: {} }, ROOT)).toMatchObject({ effect: { kind: "other" } });
  });

  it("says OMP's read tools write nothing, and task and wait leave the writing to the subagent", () => {
    for (const toolName of ["read", "grep", "glob", "find", "ls", "lsp", "web_search", "fetch", "search"]) {
      expect(ompCallEvent("s", { toolCallId: "t", toolName, input: { path: "src" } }, ROOT), toolName).toMatchObject({ effect: { kind: "read" } });
    }
    for (const toolName of ["task", "wait"]) {
      expect(ompCallEvent("s", { toolCallId: "t", toolName, input: {} }, ROOT), toolName).toMatchObject({ effect: { kind: "dispatch" } });
    }
  });

  it("reads no tool from an object's own prototype", () => {
    expect(ompCallEvent("s", { toolCallId: "t", toolName: "constructor", input: {} }, ROOT)).toMatchObject({ effect: { kind: "other" } });
  });
});

describe("ompSession", () => {
  it("is a session of no one's without a pending spawn", () => {
    expect(ompSession("alone", ROOT)).toEqual({ host: "omp", sessionId: "alone", cwd: ROOT });
  });

  it("takes the oldest pending spawn of another session", () => {
    noteSubagentSpawn("first");
    noteSubagentSpawn("second");
    expect(ompSession("a", ROOT).dispatchedBy).toEqual({ sessionId: "first" });
    expect(ompSession("b", ROOT).dispatchedBy).toEqual({ sessionId: "second" });
    expect(ompSession("c", ROOT)).not.toHaveProperty("dispatchedBy");
  });
});
