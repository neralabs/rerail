import { expect, it } from "vitest";
import type { AdapterEvent } from "../../../src/engine/index.js";
import { decodeEventAnswer, decodeRefusal, engineRequestBody } from "../../../src/runtime/daemon/event-wire-reader.js";
import {
  decodeEngineRefusal, decodeRerailEventResult, EngineRequestSchema, type EngineRuntimeConfiguration,
} from "../../../src/runtime/event-protocol.js";

const session = { host: "claude-code", sessionId: "s1", cwd: "/repo", dispatchedBy: { sessionId: "parent" } };
const fields = { eventId: "e1", sessionId: "s1", session };
const tool = { ...fields, toolCallId: "c1", toolName: "Write" };
const call = { kind: "call", ...tool, input: { file: "a.py" } };
const result = { kind: "result", ...tool, output: null };
const ended = { kind: "background-ended", ...fields };
const config = { storageRoot: "/home", modelPath: "/model", databasePath: "/db", workspaceRoot: "/repo" };
const formerDelivery = { sessionId: "s1", requested: "steer", mechanism: "additional-context", content: "Split the function.", ruleIds: ["complexity"] };
const delivery = {
  ...formerDelivery, agentId: "child", toolCallId: "c1", rewound: ["a.py"],
  rules: [{ id: "complexity", title: "Complexity", state: "steered", origin: "project" }],
  conflict: { id: "collision", text: "Both sessions edited a.py.", url: "http://localhost/rules" },
};
const answer = { eventId: "e1", deliveries: [delivery] };

function attempt(read: () => unknown) {
  try {
    return { accepted: true, value: read() };
  } catch {
    return { accepted: false };
  }
}

type Case = [name: string, kind: "request" | "answer" | "refusal", accepted: boolean, input: unknown, configuration?: unknown];
const cases: Case[] = [
  ["session start and explicit configuration", "request", true, { kind: "session-start", eventId: "e1", session }, config],
  ["session end", "request", true, { kind: "session-end", ...fields }],
  ["uncaptured prompt", "request", true, { kind: "user-prompt", ...fields, text: "", captured: false }],
  ["assistant delta", "request", true, { kind: "assistant-delta", ...fields, messageId: "m1", delta: "", final: false }],
  ["assistant message", "request", true, { kind: "assistant-message", ...fields, messageId: "m1", text: "Done." }],
  ["assistant abort", "request", true, { kind: "assistant-abort", ...fields, messageId: "m1" }],
  ["turn end", "request", true, { kind: "turn-end", ...fields, text: "Done." }],
  ["agent start", "request", true, { kind: "agent-start", ...fields, agentId: "child", cwd: undefined }],
  ["agent stop", "request", true, { kind: "agent-stop", ...fields, agentId: "child" }],
  ["background end without a tool ID", "request", true, ended],
  ["background end with an undefined tool ID", "request", false, { ...ended, toolCallId: undefined }],
  ["edit effect", "request", true, { ...call, effect: { kind: "edit", files: ["a.py"] } }],
  ["command effect", "request", true, { ...call, effect: { kind: "command", command: "pwd", shell: "posix", background: false } }],
  ["dispatch effect", "request", true, { ...call, effect: { kind: "dispatch", agentId: "child" } }],
  ["read effect", "request", true, { ...call, effect: { kind: "read" } }],
  ["other effect", "request", true, { ...call, effect: { kind: "other" } }],
  ["known effect with a surplus field", "request", false, { ...call, effect: { kind: "read", files: [] } }],
  ["missing tool input", "request", false, { kind: "call", ...tool }],
  ["explicit undefined tool input", "request", true, { ...call, input: undefined }],
  ["reported file preimages", "request", true, { ...result, reported: [
    { kind: "created", path: "a.py" }, { kind: "text", path: "b.py", text: "" },
    { kind: "diff", path: "c.py", hunks: [{ newStart: 0, oldStart: 1, lines: ["-line"] }] },
  ] }],
  ["fractional diff line", "request", false, { ...result, reported: [{ kind: "diff", path: "a.py", hunks: [{ newStart: 1.5, lines: [] }] }] }],
  ["undefined preimage content", "request", false, { ...result, reported: [{ kind: "created", path: "a.py", content: undefined }] }],
  ["extra configuration field", "request", false, call, { ...config, unknown: true }],
  ["unknown host in a session", "request", false, { ...call, session: { ...session, host: "other" } }],
  ["unknown event kind", "request", false, { ...call, kind: "other" }],
  ["attributed steer with links and conflict", "answer", true, answer],
  ["old steer without rule records", "answer", true, { ...answer, deliveries: [formerDelivery] }],
  ["steer with an invalid rule state", "answer", false, { ...answer, deliveries: [{ ...delivery, rules: [{ id: "complexity", state: "on" }] }] }],
  ["steer with an unknown conflict field", "answer", false, { ...answer, deliveries: [{ ...delivery, conflict: { ...delivery.conflict, other: 1 } }] }],
  ["explicit unknown dashboard and rule count", "answer", true, { ...answer, dashboard: null, sessionNote: { setUp: true, ruleCount: null } }],
  ["known rule count", "answer", true, { ...answer, sessionNote: { setUp: true, ruleCount: 26 } }],
  ["out-of-range rule count", "answer", false, { ...answer, sessionNote: { setUp: true, ruleCount: 2 ** 53 } }],
  ["negative rule count", "answer", false, { ...answer, sessionNote: { setUp: true, ruleCount: -1 } }],
  ["not set up", "answer", true, { ...answer, sessionNote: { setUp: false } }],
  ["checkout not accepted", "answer", true, { ...answer, sessionNote: { setUp: false, accepted: false } }],
  ["nonliteral acceptance", "answer", false, { ...answer, sessionNote: { setUp: false, accepted: true } }],
  ["unknown answer field", "answer", false, { ...answer, extra: 1 }],
  ["typed refusal with an extra field", "refusal", true, { error: "Session is not active", code: "inactive-session", more: 1 }],
  ["older refusal without a code", "refusal", false, { error: "Session is not active" }],
  ["unknown refusal code", "refusal", false, { error: "Session is not active", code: "unknown" }],
];

function compare(input: unknown, kind: Case[1], configuration: unknown) {
  if (kind === "request") {
    const expected = attempt(() => JSON.parse(JSON.stringify(EngineRequestSchema.parse({ event: input, configuration }))));
    // Include invalid boundary inputs a typed adapter cannot construct.
    const actual = attempt(() => JSON.parse(engineRequestBody(input as AdapterEvent, configuration as EngineRuntimeConfiguration | undefined)));
    return [actual, expected];
  }
  const json = JSON.stringify(input);
  if (kind === "answer") return [attempt(() => decodeEventAnswer(json)), attempt(() => decodeRerailEventResult(json))];
  return [decodeRefusal(json), decodeEngineRefusal(json)].map(value => value === undefined ? { accepted: false } : { accepted: true, value });
}

it.each(cases)("matches the event schemas for %s", (_name, kind, accepted, input, configuration) => {
  const [actual, expected] = compare(input, kind, configuration);
  expect(expected).toMatchObject({ accepted });
  expect(actual).toStrictEqual(expected);
});
