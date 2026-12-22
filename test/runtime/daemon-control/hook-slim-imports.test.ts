import { staticImports } from "../support/static-imports.js";
import { build } from "esbuild";
import { describe, expect, it } from "vitest";
import {
  decodeEngineRefusal,
  decodeRerailEventResult,
  encodeEngineRefusal,
  InactiveSessionError,
} from "../../../src/runtime/event-protocol.js";
import {
  CursorToolCallsSchema,
  CursorTranscriptStateSchema,
} from "../../../src/runtime/session-records.js";

async function bundleInputs(entryPoint: string): Promise<string[]> {
  const result = await build({
    entryPoints: [entryPoint],
    bundle: true,
    platform: "node",
    target: "node22",
    format: "esm",
    external: ["better-sqlite3"],
    write: false,
    metafile: true,
    logLevel: "silent",
  });
  return Object.keys(result.metafile.inputs);
}

describe("warm hook dependency hygiene", () => {
  it("keeps zod, semver and src/engine/git.ts out of event-wire, zod out of session records and the footer out of the hook", async () => {
    // The daemon client is main's: it loads semver only for a proof check, so a bundle of it holds semver unread.
    const inputs = await bundleInputs("src/runtime/daemon/event-wire.ts");
    const forbidden = inputs.filter(
      file =>
        file.includes("node_modules/zod")
        || file.includes("node_modules/semver")
        || file === "src/engine/git.ts",
    );
    expect(forbidden).toEqual([]);
    const records = await staticImports("src/runtime/session-records.ts");
    expect(records.filter(path => path.split("/")[0] === "zod")).toEqual([]);
    // Main's engine link builds its requests with the zod schemas, so the hook loads zod as main's does; not the footer.
    const hook = await staticImports("src/hosts/claude/claude-hook-adapter.ts", "src/harness/hook-host.ts");
    expect(hook.filter(path => path === "src/presentation/session-presentation.ts")).toEqual([]);
  }, 30_000);

  it("avoids top-level ESM node:crypto imports in warm hook modules", async () => {
    const imports = await staticImports(
      "src/runtime/daemon-control.ts",
      "src/runtime/daemon/engine-proof.ts",
      "src/runtime/daemon/engine-pipe.ts",
      "src/runtime/session-paths.ts",
      "src/harness/hook-adapter.ts",
      "src/engine/adapter-contract.ts",
      "src/engine/file-replace/async.ts",
      "src/engine/storage/hook-records/untaken-events.ts",
    );
    expect(imports.filter(path => path === "node:crypto" || path === "crypto")).toEqual([]);
  });

  it("keeps Cursor session record schemas strict without zod", () => {
    expect(CursorToolCallsSchema.safeParse([{ key: "k1", toolUseId: "t1" }])).toEqual({
      success: true,
      data: [{ key: "k1", toolUseId: "t1" }],
    });
    expect(CursorToolCallsSchema.element.safeParse({ key: "k1", toolUseId: "t1" })).toEqual({
      success: true,
      data: { key: "k1", toolUseId: "t1" },
    });
    expect(CursorToolCallsSchema.element.safeParse({ key: "k1", toolUseId: "t1", extra: 1 }).success).toBe(false);
    expect(CursorToolCallsSchema.element.safeParse({ key: 1, toolUseId: "t1" }).success).toBe(false);
    expect(CursorToolCallsSchema.safeParse("not-array").success).toBe(false);

    const validMark = { path: "/tmp/t.jsonl", offset: 42, latestAssistantText: "hi", nativeTextMode: false };
    expect(CursorTranscriptStateSchema.safeParse(validMark)).toEqual({ success: true, data: validMark });
    expect(CursorTranscriptStateSchema.safeParse({ ...validMark, path: null }).success).toBe(true);
    expect(CursorTranscriptStateSchema.safeParse({ ...validMark, offset: -1 }).success).toBe(false);
    expect(CursorTranscriptStateSchema.safeParse({ ...validMark, offset: 1.5 }).success).toBe(false);
    expect(CursorTranscriptStateSchema.safeParse({ ...validMark, extra: true }).success).toBe(false);
  });

  it("decodes event result frames and refusals strictly", () => {
    const decoded = decodeRerailEventResult(JSON.stringify({
      eventId: "ev-1",
      deliveries: [{
        sessionId: "s-1",
        requested: "steer",
        mechanism: "additional-context",
        content: "fix it",
        ruleIds: ["r-1"],
      }],
      dashboard: "http://127.0.0.1:4737/",
      sessionNote: { setUp: true, ruleCount: 5 },
    }));
    expect(decoded.eventId).toBe("ev-1");
    expect(decoded.deliveries[0]!.rules).toEqual([]);
    expect(decoded.sessionNote).toEqual({ setUp: true, ruleCount: 5 });

    // Unknown top-level key rejected (strict contract).
    expect(() => decodeRerailEventResult(JSON.stringify({
      eventId: "ev-1",
      deliveries: [],
      unexpected: true,
    }))).toThrow();

    // Unknown delivery key or invalid mode rejected.
    expect(() => decodeRerailEventResult(JSON.stringify({
      eventId: "ev-1",
      deliveries: [{
        sessionId: "s-1",
        requested: "bogus",
        mechanism: "additional-context",
        content: "x",
        ruleIds: [],
      }],
    }))).toThrow();

    // Unaccepted sessionNote shape accepted, invalid accepted value rejected.
    expect(decodeRerailEventResult(JSON.stringify({
      eventId: "ev-2",
      deliveries: [],
      dashboard: null,
      sessionNote: { setUp: false, accepted: false },
    })).sessionNote).toEqual({ setUp: false, accepted: false });
    expect(() => decodeRerailEventResult(JSON.stringify({
      eventId: "ev-2",
      deliveries: [],
      sessionNote: { setUp: false, accepted: true },
    }))).toThrow();

    // Refusal round-trip.
    const encoded = encodeEngineRefusal(new InactiveSessionError("sess-9"));
    expect(decodeEngineRefusal(encoded)).toEqual({ code: "inactive-session", message: "Inactive session: sess-9" });
    expect(decodeEngineRefusal(JSON.stringify({ error: "plain" }))).toBeUndefined();
    expect(decodeEngineRefusal(JSON.stringify({ error: "bad", code: "unknown-code" }))).toBeUndefined();
  });
});
