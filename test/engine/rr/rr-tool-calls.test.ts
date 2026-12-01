import { describe, expect, it } from "vitest";
import { rerailCallsOf, type RerailDescription } from "../../../src/engine/catalog/rerail-rules/rerail-rule.js";
import { rerailRuleMayFind } from "../../../src/engine/rr/rr-tool-calls.js";

/** A call of `tool` with the arguments `input`. */
const call = (tool: string, input: Record<string, unknown>) => ({ id: "1", tool, input });

/** A document of a rule that reads tool calls, whose findings the engine states can be at `calls`. */
const reading = (calls: RerailDescription["scope"]["calls"]): RerailDescription => ({
  path: "/p/rules/r.rerail", ok: true, id: "r", revision: 1, description: null, mode: "steer", language: null,
  scope: { include: [], exclude: [], text: [], toolCalls: true, calls },
  codes: ["r"], tests: 0, violations: [], options: [], listOptions: [], anyOption: false, runSettings: [], optionTakes: [], files: [{ path: "/p/rules/r.rerail", sha256: "0" }],
});

describe("which calls a .rerail rule that reads tool calls can be found at", () => {
  it("is any call where the engine leaves both open", () => {
    expect(rerailRuleMayFind({ calls: { tools: null, inputs: null } }, call("Read", {}))).toBe(true);
  });

  it("is a call of one of its tools", () => {
    const bash = { calls: { tools: ["Bash"], inputs: null } };
    expect(rerailRuleMayFind(bash, call("Bash", {}))).toBe(true);
    expect(rerailRuleMayFind(bash, call("Shell", {}))).toBe(false);
  });

  it("is a call with a string at one of the arguments it reads, a nested one by its dotted path, through no array, as the run's rows are made", () => {
    const branch = { calls: { tools: null, inputs: ["command", "options.branch"] } };
    expect(rerailRuleMayFind(branch, call("Bash", { command: "ls" }))).toBe(true);
    expect(rerailRuleMayFind(branch, call("Git", { options: { branch: "main" } }))).toBe(true);
    expect(rerailRuleMayFind(branch, call("Bash", { command: 1 }))).toBe(false);
    expect(rerailRuleMayFind(branch, call("Git", { "options.branch": "main" }))).toBe(false);
    expect(rerailRuleMayFind(branch, call("Git", { options: [{ branch: "main" }] }))).toBe(false);
    expect(rerailRuleMayFind({ calls: { tools: null, inputs: ["toString"] } }, call("Bash", {}))).toBe(false);
    expect(rerailRuleMayFind({ calls: { tools: null, inputs: [] } }, call("Bash", { command: "ls" }))).toBe(false);
  });

  it("is, for a rule of several documents, a call any of them can be found at; any call where one leaves it open or states none", () => {
    expect(rerailCallsOf([reading({ tools: ["Bash"], inputs: ["command"] }), reading({ tools: ["Shell"], inputs: ["script", "command"] })])).toEqual({ tools: ["Bash", "Shell"], inputs: ["command", "script"] });
    expect(rerailCallsOf([reading({ tools: ["Bash"], inputs: ["command"] }), reading({ tools: null, inputs: ["path"] })])).toEqual({ tools: null, inputs: ["command", "path"] });
    expect(rerailCallsOf([reading({ tools: ["Bash"], inputs: ["command"] }), reading(null)])).toEqual({ tools: null, inputs: null });
  });
});
