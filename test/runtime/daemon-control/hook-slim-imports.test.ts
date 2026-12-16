import { readFileSync } from "node:fs";
import { build } from "esbuild";
import { describe, expect, it } from "vitest";
import { predatesProof } from "../../../src/runtime/daemon-control.js";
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
  it("keeps zod, semver and src/engine/git.ts out of daemon-control, event-wire, hook-presentation and session-records", async () => {
    for (const entry of [
      "src/runtime/daemon-control.ts",
      "src/runtime/daemon/event-wire.ts",
      "src/runtime/daemon/hook-presentation.ts",
      "src/hosts/claude/claude-hook.ts",
    ]) {
      const inputs = await bundleInputs(entry);
      const forbidden = inputs.filter(
        file =>
          file.includes("node_modules/zod")
          || file.includes("node_modules/semver")
          || file === "src/engine/git.ts",
      );
      expect(forbidden, entry).toEqual([]);
    }
    const sessionRecords = readFileSync("src/runtime/session-records.ts", "utf8");
    expect(sessionRecords).not.toMatch(/from\s+"zod/u);
    const claudeAdapter = readFileSync("src/hosts/claude/claude-hook-adapter.ts", "utf8");
    expect(claudeAdapter).not.toMatch(/from\s+"\.\.\/\.\.\/presentation\/session-presentation\.js"/u);
  }, 30_000);

  it("keeps hook-host free of session-presentation so it does not drag zod into warm hooks", () => {
    const source = readFileSync("src/harness/hook-host.ts", "utf8");
    expect(source).not.toMatch(/from\s+"\.\.\/presentation\/session-presentation\.js"/u);
  });

  it("avoids top-level ESM node:crypto imports in warm hook modules", () => {
    for (const file of [
      "src/runtime/daemon-control.ts",
      "src/runtime/daemon/engine-proof.ts",
      "src/runtime/daemon/engine-pipe.ts",
      "src/runtime/session-paths.ts",
      "src/harness/hook-adapter.ts",
      "src/engine/adapter-contract.ts",
      "src/engine/file-replace/async.ts",
      "src/engine/storage/hook-records/untaken-events.ts",
    ]) {
      const source = readFileSync(file, "utf8");
      const runtimeImports = source.match(/^import\s+(?!type\b)[^;\n]*from\s+"node:crypto"/gmu) ?? [];
      expect(runtimeImports, file).toEqual([]);
    }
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

  it("checks pre-proof daemon versions identically to semver without importing semver", () => {
    for (const version of ["0.1.4", "0.0.9", "0.1.5-rc.1", "0.1.5-0", "0.1.4+build.1", "v0.1.4", " 0.1.4 "]) {
      expect(predatesProof(version), version).toBe(true);
    }
    for (const version of ["0.1.5", "0.1.5+meta", "0.2.0", "1.0.0", "=0.1.4", "01.0.0", "0.1", "bad", ""]) {
      expect(predatesProof(version), version).toBe(false);
    }
  });
});
