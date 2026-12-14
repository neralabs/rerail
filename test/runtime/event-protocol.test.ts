import { describe, expect, it } from "vitest";
import {
  decodeEngineRefusal,
  decodeRerailEventFrame,
  decodeRerailEventResult,
  encodeRerailEventResult,
  RERAIL_EVENT_MAX_FRAME_BYTES,
} from "../../src/runtime/event-protocol.js";
import { engineRequestBody, parseEngineRequest, parseReceiptRequest } from "../../src/runtime/daemon/engine-client.js";

describe("Rerail event protocol", () => {
  it("decodes one strict lifecycle event frame", () => {
    expect(decodeRerailEventFrame(JSON.stringify({
      event: {
        kind: "user-prompt",
        eventId: "session-1:prompt-1",
        sessionId: "session-1",
        text: "Keep the session active",
      },
    }))).toEqual({
      event: {
        kind: "user-prompt",
        eventId: "session-1:prompt-1",
        sessionId: "session-1",
        text: "Keep the session active",
      },
    });
  });

  it("rejects unknown fields and oversized frames", () => {
    expect(() => decodeRerailEventFrame(JSON.stringify({
      event: {
        kind: "session-start",
        eventId: "start",
        session: { host: "claude-code", sessionId: "session-1", cwd: "/workspace" },
        method: "tools/call",
      },
    }))).toThrow();
    expect(() => decodeRerailEventFrame("x".repeat(RERAIL_EVENT_MAX_FRAME_BYTES + 1))).toThrow(/exceeds/);
  });

  it("encodes the minimal correlated result", () => {
    expect(JSON.parse(encodeRerailEventResult({
      eventId: "session-1:prompt-1",
      deliveries: [],
    }))).toEqual({ eventId: "session-1:prompt-1", deliveries: [] });
  });

  it("carries delivery rule ids across the engine socket and requires them", () => {
    const delivery = {
      sessionId: "session-1",
      requested: "steer" as const,
      mechanism: "additional-context" as const,
      content: "No raw SQL.",
      ruleIds: ["rerail:no-raw-sql", "team:api-auth"],
      rules: [{ id: "rerail:no-raw-sql", state: "steered" as const, origin: "From Rerail's own rules." }, { id: "team:api-auth", state: "steered" as const }],
    };
    const encoded = encodeRerailEventResult({ eventId: "session-1:prompt-1", deliveries: [delivery] });
    expect(JSON.parse(encoded).deliveries[0].ruleIds).toEqual(["rerail:no-raw-sql", "team:api-auth"]);
    expect(decodeRerailEventResult(encoded).deliveries).toEqual([delivery]);

    const { ruleIds: _omitted, ...unattributed } = delivery;
    expect(() => decodeRerailEventResult(JSON.stringify({ eventId: "session-1:prompt-1", deliveries: [unattributed] }))).toThrow();
    // A daemon that predates deliveries carrying their rules names none.
    const { rules: _rules, ...older } = delivery;
    expect(decodeRerailEventResult(JSON.stringify({ eventId: "session-1:prompt-1", deliveries: [older] })).deliveries).toEqual([{ ...older, rules: [] }]);
  });

  it("validates engine and receipt requests strictly without Zod", () => {
    const body = engineRequestBody({
      kind: "call",
      eventId: "e1",
      sessionId: "s1",
      toolCallId: "t1",
      toolName: "Write",
      input: { path: "a.ts" },
      effect: { kind: "edit", files: ["/repo/a.ts"] },
    }, { storageRoot: "/tmp/s", modelPath: "/tmp/m", workspaceRoot: "/repo" });
    expect(parseEngineRequest(JSON.parse(body)).event.kind).toBe("call");

    expect(() => parseEngineRequest({ event: { kind: "call", eventId: "e1", sessionId: "s1", toolCallId: "t1", toolName: "Write", input: {}, extra: 1 } })).toThrow();
    expect(() => decodeRerailEventResult(JSON.stringify({ eventId: "e1", deliveries: [], extra: true }))).toThrow();
    expect(decodeEngineRefusal(JSON.stringify({ error: "gone", code: "inactive-session" }))).toEqual({ code: "inactive-session", message: "gone" });
    expect(decodeEngineRefusal(JSON.stringify({ error: "gone", code: "unknown-code" }))).toBeUndefined();
    expect(() => parseReceiptRequest({
      receipt: { session: { host: "claude-code", sessionId: "s1", cwd: "/repo" }, receiptId: "r1", ruleIds: ["a"], extra: 1 },
    })).toThrow();
  });
});
