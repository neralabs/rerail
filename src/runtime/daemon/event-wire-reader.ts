import { RERAIL_HOSTS, STEER_STRATEGIES, type AdapterEvent } from "../../engine/adapter-contract.js";
import { RULE_MODES } from "../../engine/catalog/rule-mode.js";
import type { EngineRuntimeConfiguration, RerailEventSuccessFrame } from "../event-protocol.js";
import { RERAIL_EVENT_ERROR_CODES, RERAIL_EVENT_MAX_FRAME_BYTES, type RerailEventErrorCode } from "./event-wire.js";

// The command hooks need only the JSON event contract. The daemon keeps its Zod schemas for
// requests and stream frames. event-wire-reader.test.ts checks these readers against those schemas.
const ABSENT = Symbol("absent field");
type ReadField = (value: unknown) => unknown;
type Fields = Readonly<Record<string, ReadField>>;

function invalid(expected: string): never {
  throw new TypeError(`Invalid event frame: expected ${expected}`);
}

function record(value: unknown): Record<string, unknown> {
  if (typeof value !== "object" || value === null || Array.isArray(value)) invalid("an object");
  return value as Record<string, unknown>;
}

function rejectExtraFields(input: Record<string, unknown>, fields: Fields): void {
  for (const key in input) if (!Object.hasOwn(fields, key)) invalid(`no extra field ${key}`);
}

function object(fields: Fields, strict = true): (value: unknown) => Record<string, unknown> {
  const readers = Object.entries(fields);
  return value => {
    const input = record(value);
    const output: Record<string, unknown> = {};
    if (strict) rejectExtraFields(input, fields);
    for (const [key, read] of readers) {
      const next = read(key in input ? input[key] : ABSENT);
      if (next !== ABSENT) output[key] = next;
    }
    return output;
  };
}

function variant(tag: string, variants: Readonly<Record<string, ReadField>>): ReadField {
  return value => {
    const key = record(value)[tag];
    if (typeof key !== "string" || !Object.hasOwn(variants, key)) invalid(`a known ${tag}`);
    return variants[key]!(value);
  };
}

function oneOf<T>(...values: readonly T[]): (value: unknown) => T {
  return value => {
    for (const allowed of values) if (value === allowed) return allowed;
    return invalid("a known value");
  };
}

const anyValue: ReadField = value => value === ABSENT ? invalid("a field") : value;
const text = (value: unknown): string => typeof value === "string" ? value : invalid("text");
const nonempty = (value: unknown): string => typeof value === "string" && value.length > 0 ? value : invalid("nonempty text");
const flag = oneOf(true, false);
const integer = (value: unknown): number => typeof value === "number" && Number.isSafeInteger(value) ? value : invalid("an integer");
const count = (value: unknown): number => {
  const number = integer(value);
  return number >= 0 ? number : invalid("a nonnegative count");
};
const nullable = (read: ReadField): ReadField => value => value === null ? null : read(value);
const optional = (read: ReadField): ReadField => value => value === ABSENT || value === undefined ? value : read(value);
const exact = (read: ReadField): ReadField => value => value === ABSENT ? value : read(value);
const array = (read: ReadField): ReadField => value => Array.isArray(value) ? Array.from(value, read) : invalid("an array");

const session = object({
  host: oneOf(...RERAIL_HOSTS), sessionId: nonempty, cwd: nonempty,
  dispatchedBy: optional(object({ sessionId: nonempty, agentId: optional(nonempty) })),
});
const sessionEvent = { eventId: nonempty, sessionId: nonempty, session: optional(session) };
const toolEvent = { eventId: nonempty, toolCallId: nonempty, sessionId: nonempty, session: optional(session), toolName: nonempty };
const effect = variant("kind", {
  edit: object({ kind: oneOf("edit"), files: array(nonempty) }),
  command: object({ kind: oneOf("command"), command: text, shell: oneOf("posix", "powershell"), background: flag }),
  dispatch: object({ kind: oneOf("dispatch"), agentId: optional(nonempty) }),
  read: object({ kind: oneOf("read") }),
  other: object({ kind: oneOf("other") }),
});
const preimage = variant("kind", {
  created: object({ kind: oneOf("created"), path: nonempty, content: exact(text) }),
  text: object({ kind: oneOf("text"), path: nonempty, text }),
  diff: object({ kind: oneOf("diff"), path: nonempty, text: exact(text),
    hunks: array(object({ newStart: integer, oldStart: exact(integer), lines: array(text) })) }),
});
const event = variant("kind", {
  "session-start": object({ kind: oneOf("session-start"), eventId: nonempty, session }),
  "session-end": object({ kind: oneOf("session-end"), ...sessionEvent }),
  "user-prompt": object({ kind: oneOf("user-prompt"), ...sessionEvent, text, captured: optional(oneOf(false)) }),
  "assistant-delta": object({ kind: oneOf("assistant-delta"), ...sessionEvent, messageId: nonempty, delta: text, final: flag }),
  "assistant-message": object({ kind: oneOf("assistant-message"), ...sessionEvent, messageId: nonempty, text }),
  "assistant-abort": object({ kind: oneOf("assistant-abort"), ...sessionEvent, messageId: nonempty }),
  call: object({ kind: oneOf("call"), ...toolEvent, input: anyValue, agentId: optional(nonempty), cwd: optional(nonempty), effect: optional(effect) }),
  result: object({ kind: oneOf("result"), ...toolEvent, output: anyValue, failed: optional(flag), reported: optional(array(preimage)) }),
  "turn-end": object({ kind: oneOf("turn-end"), ...sessionEvent, text }),
  "agent-start": object({ kind: oneOf("agent-start"), ...sessionEvent, agentId: nonempty, cwd: optional(nonempty) }),
  "agent-stop": object({ kind: oneOf("agent-stop"), ...sessionEvent, agentId: nonempty }),
  "background-ended": object({ kind: oneOf("background-ended"), eventId: nonempty, toolCallId: exact(nonempty), sessionId: nonempty, session: optional(session) }),
});
const configuration = object({ storageRoot: nonempty, modelPath: nonempty, databasePath: optional(nonempty), workspaceRoot: optional(nonempty) });
const request = object({ event, configuration: optional(configuration) });

/** Keep strict validation at the sending boundary, even when the event goes to the untaken directory. */
export function engineRequestBody(event: AdapterEvent, configuration?: EngineRuntimeConfiguration): string {
  const body = JSON.stringify(request({ event, configuration }));
  if (Buffer.byteLength(body) > RERAIL_EVENT_MAX_FRAME_BYTES) throw new RangeError("Kernel event exceeds frame limit");
  return body;
}

const steerRules = array(object({ id: nonempty, title: optional(text), state: oneOf("steered", "logged"), origin: optional(text), url: optional(text) }));
const conflict = object({ id: nonempty, text, url: optional(text) });
const delivery = object({
  sessionId: nonempty, agentId: exact(nonempty), requested: oneOf(...RULE_MODES),
  mechanism: oneOf("observe", "native-queue", "additional-context", "deferred-context"), content: text, ruleIds: array(text),
  rules: value => value === ABSENT ? [] : steerRules(value), strategy: exact(oneOf(...STEER_STRATEGIES)),
  toolCallId: exact(nonempty), rewound: exact(array(text)), conflict: exact(conflict),
});
const readyNote = object({ setUp: oneOf(true), ruleCount: nullable(count) });
const notReadyNote = object({ setUp: oneOf(false), accepted: exact(oneOf(false)) });
const note: ReadField = value => record(value).setUp === true ? readyNote(value) : notReadyNote(value);
const answer = object({ eventId: nonempty, deliveries: array(delivery), dashboard: exact(nullable(text)), sessionNote: exact(note) });

export function decodeEventAnswer(body: string): RerailEventSuccessFrame {
  // The reader has checked every field, including nested records and unknown keys.
  return answer(JSON.parse(body)) as RerailEventSuccessFrame;
}

const refusal = object({ error: text, code: optional(oneOf(...RERAIL_EVENT_ERROR_CODES)) }, false);

export function decodeRefusal(body: string): { code: RerailEventErrorCode; message: string } | undefined {
  try {
    const { error, code } = refusal(JSON.parse(body));
    if (code === undefined) return undefined;
    // The refusal reader checked the message and the shared set of wire codes.
    return { code: code as RerailEventErrorCode, message: error as string };
  } catch {
    return undefined;
  }
}
