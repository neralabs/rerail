import { createHash } from "node:crypto";
import { chmod, mkdir, readFile, realpath, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
  codeRuleSchema,
  languageFor,
  NativeCodeRuleEnforcer,
  SqliteAuditControlStore,
  type AdapterDelivery,
  type CodeRuleAuditor,
  type RerailHost,
  type SteerStrategy,
} from "../../src/engine/index.js";
import { HOOK_EDIT_CHECK_MS, RerailRuntime, type RerailRuntimeOptions } from "../../src/runtime/runtime.js";
import { inResultWindow } from "../support/engine/edit-result.js";
import { temporaryDirectories, testEmbedder } from "../support/hook-events.js";
import { testCodeRuleCatalog } from "../support/repository-rules.js";
import { steerLatitude } from "../support/steers.js";
import { linkFolder } from "../support/platform/links.js";
import { literal } from "../support/platform/text-patterns.js";
import { effectOf } from "../support/engine/tool-effects.js";
import { claudeCodeReportedPreimage } from "../../src/hosts/claude/index.js";

const temporaryDirectory = temporaryDirectories("rerail-steer-strategy-");

afterEach(() => {
  vi.unstubAllEnvs();
});

/** One steer rule flagging `NEEDLE` in any Python source. */
function needleCatalog() {
  return testCodeRuleCatalog([codeRuleSchema.parse({
    format: "rerail.policy/v1", id: "test:needle", revision: 1, mode: "steer",
    scope: { include: ["**/*.py"], exclude: [] },
    clauses: [{
      id: "needle",
      violation: { code: "NEEDLE", anchor: "witness.span", message: "No needle" },
      forbid: { regex: { pattern: "NEEDLE", source: "file.content" } },
    }],
  })]);
}

/**
 * A session in a fresh checkout whose saved steer strategy is `strategy` (none saved when undefined), with `files`
 * there before it starts, and the experimental switch on unless `experimental` is false. `call` begins a write of one
 * file or several, and `edit` writes a file through a tool call and answers with the result's deliveries.
 */
async function strategySession(options: {
  strategy?: SteerStrategy;
  host: RerailHost;
  files?: Readonly<Record<string, string>>;
  createAuditor?: RerailRuntimeOptions["createAuditor"];
  deliverBackground?: RerailRuntimeOptions["deliverBackground"];
  experimental?: boolean;
}) {
  vi.stubEnv("RERAIL_EXPERIMENTAL_STEER_STRATEGIES", options.experimental === false ? "" : "1");
  const root = await realpath(await temporaryDirectory());
  for (const [path, text] of Object.entries(options.files ?? {})) {
    await mkdir(dirname(join(root, path)), { recursive: true });
    await writeFile(join(root, path), text);
  }
  const databasePath = join(root, "rerail.sqlite");
  if (options.strategy !== undefined) {
    // Saved before any session exists there, as the benchmark seeds a checkout.
    const controls = new SqliteAuditControlStore(databasePath);
    controls.updateWorkspaceSettings(root, { steerStrategy: options.strategy });
    controls.close();
  }
  const runtime = new RerailRuntime({
    storageRoot: join(root, "sessions"), databasePath, workspaceRoot: root, autostart: false, embedder: testEmbedder,
    createAuditor: options.createAuditor ?? (auditorOptions => new NativeCodeRuleEnforcer(needleCatalog(), auditorOptions)),
    ...(options.deliverBackground === undefined ? {} : { deliverBackground: options.deliverBackground }),
  });
  const sessionId = "strategy";
  await runtime.ingest({ kind: "session-start", eventId: "start", session: { host: options.host, sessionId, cwd: root } });
  // A boundary reached while the evaluator is still opening goes on without code rules.
  await runtime.codeRulesOpened(sessionId);
  let event = 0;
  const call = (toolCallId: string, path: string | readonly string[]) => {
    const input = typeof path === "string" ? { path, content: "" } : { paths: path };
    return runtime.ingest({ kind: "call", eventId: `call-${++event}`, sessionId, toolCallId, toolName: "write", input, effect: effectOf("write", input) });
  };
  // Claude Code's adapter reads what its result says the file held before; no other agent's result says it.
  const result = (toolCallId: string, output: unknown = "written") => {
    const reported = options.host === "claude-code" ? claudeCodeReportedPreimage(output) : undefined;
    return inResultWindow(() => runtime.ingest({
      kind: "result", eventId: `result-${++event}`, sessionId, toolCallId, toolName: "write", output,
      ...(reported === undefined ? {} : { reported: [reported] }),
    }));
  };
  return {
    root,
    runtime,
    call,
    result,
    edit: async (toolCallId: string, path: string, text: string) => {
      await call(toolCallId, path);
      await writeFile(join(root, path), text);
      return await result(toolCallId);
    },
    turnEnd: () => runtime.ingest({ kind: "turn-end", eventId: `turn-${++event}`, sessionId, text: "done" }),
    prompt: () => runtime.ingest({ kind: "user-prompt", eventId: `prompt-${++event}`, sessionId, text: "next" }),
    /** The deliveries the session's ledger recorded. */
    ledger: async (): Promise<AdapterDelivery[]> => {
      const directory = createHash("sha256").update(sessionId).digest("hex");
      const lines = (await readFile(join(root, "sessions", directory, "events.jsonl"), "utf8")).split("\n").filter(Boolean);
      return lines.map(line => JSON.parse(line) as { type: string; delivery?: AdapterDelivery })
        .flatMap(entry => (entry.type === "delivery" && entry.delivery !== undefined ? [entry.delivery] : []));
    },
  };
}

describe("The rewind steer strategy", () => {
  for (const host of ["omp", "claude-code"] as const) {
    it(`rolls back a new file that breaks a rule, and steers in the edit's own result (${host})`, async () => {
      const session = await strategySession({ strategy: "rewind", host });
      try {
        const deliveries = await session.edit("w1", "created.py", "NEEDLE = 1\n");
        expect(deliveries).toEqual([expect.objectContaining({
          strategy: "rewind",
          toolCallId: "w1",
          rewound: ["created.py"],
          ruleIds: ["test:needle"],
          content: [
            "Rerail rolled back these files because the edit breaks the rule below: `created.py`, which the edit created, is deleted. Redo it so it follows the rule; if you decide the rule does not apply, redo it as it was and tell the user in one line why.",
            "",
            "Rerail found 1 problem in your last edit:",
            "- `created.py:1:1` — No needle [test:needle]",
            steerLatitude(host, "test:needle"),
          ].join("\n"),
        })]);
        await expect(readFile(join(session.root, "created.py"))).rejects.toThrow(/ENOENT/u);
        expect(await session.turnEnd()).toEqual([]);
        expect(await session.ledger()).toEqual([expect.objectContaining({ strategy: "rewind", toolCallId: "w1", rewound: ["created.py"] })]);
      } finally {
        await session.runtime.dispose();
      }
    });
  }

  it("puts an existing file back as it was, and the violations it already had steer nothing more", async () => {
    const before = "NEEDLE = 0\n";
    const session = await strategySession({ strategy: "rewind", host: "omp", files: { "existing.py": before } });
    try {
      const deliveries = await session.edit("w1", "existing.py", `${before}NEEDLE = 1\n`);
      expect(deliveries).toEqual([expect.objectContaining({
        strategy: "rewind", toolCallId: "w1", rewound: ["existing.py"],
        content: expect.stringContaining("Rerail rolled back these files because the edit breaks the rule below: `existing.py` is back as before the edit."),
      })]);
      expect(await readFile(join(session.root, "existing.py"), "utf8")).toBe(before);
      // The turn's walk sees Rerail's own write, not an uncaptured edit, and the restored file's own violation is not steered.
      expect(await session.turnEnd()).toEqual([]);
      expect(await session.prompt()).toEqual([]);
      // A later edit is judged against the restored file.
      expect(await session.edit("w2", "existing.py", `${before}NEEDLE = 2\n`)).toEqual([expect.objectContaining({ toolCallId: "w2", rewound: ["existing.py"] })]);
      expect(await readFile(join(session.root, "existing.py"), "utf8")).toBe(before);
    } finally {
      await session.runtime.dispose();
    }
  });

  it("leaves every file with the edit's text, and steers as a message, when one of them cannot be put back", async ({ skip }) => {
    skip(process.platform === "win32", "Windows ignores a folder's read-only mode, so no folder here refuses a new file");
    const session = await strategySession({ strategy: "rewind", host: "omp", files: { "a/x.py": "X = 0\n", "b/y.py": "Y = 0\n" } });
    const locked = join(session.root, "b");
    const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    try {
      await session.call("w1", ["a/x.py", "b/y.py"]);
      await writeFile(join(session.root, "a/x.py"), "X = NEEDLE\n");
      await writeFile(join(session.root, "b/y.py"), "Y = NEEDLE\n");
      // Nothing can be created in `b`, so `b/y.py` cannot be put back once `a/x.py` has been.
      await chmod(locked, 0o555);
      const deliveries = await session.result("w1");
      expect(deliveries).toEqual([expect.objectContaining({ strategy: "message", toolCallId: "w1", content: expect.stringContaining("No needle") })]);
      expect(deliveries[0]).not.toHaveProperty("rewound");
      expect(await readFile(join(session.root, "a/x.py"), "utf8")).toBe("X = NEEDLE\n");
      expect(await readFile(join(session.root, "b/y.py"), "utf8")).toBe("Y = NEEDLE\n");
      expect(stderr).toHaveBeenCalledWith(expect.stringMatching(/^rerail: could not roll back tool call w1: /u));
    } finally {
      stderr.mockRestore();
      await chmod(locked, 0o755);
      await session.runtime.dispose();
    }
  });

  it("leaves the edit in place, and steers as a message, while another call still covers its file", async () => {
    const session = await strategySession({ strategy: "rewind", host: "omp", files: { "shared.py": "S = 0\n" } });
    try {
      await session.call("a", "shared.py");
      await session.call("b", "shared.py");
      await writeFile(join(session.root, "shared.py"), "S = NEEDLE\n");
      await writeFile(join(session.root, "shared.py"), "S = NEEDLE + 1\n");
      const deliveries = await session.result("a");
      expect(deliveries).toEqual([expect.objectContaining({ strategy: "message", toolCallId: "a", content: expect.stringContaining("No needle") })]);
      expect(deliveries[0]).not.toHaveProperty("rewound");
      expect(await readFile(join(session.root, "shared.py"), "utf8")).toBe("S = NEEDLE + 1\n");
    } finally {
      await session.runtime.dispose();
    }
  });

  it("keeps no copy of a secret-like file's text, so it leaves that file as the edit left it and steers as a message", async () => {
    const before = "TOKEN = 'sk-live-0123456789'\n";
    const session = await strategySession({ strategy: "rewind", host: "omp", files: { "secrets.py": before } });
    const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    try {
      const deliveries = await session.edit("w1", "secrets.py", `${before}NEEDLE = 1\n`);
      expect(deliveries).toEqual([expect.objectContaining({ strategy: "message", toolCallId: "w1", ruleIds: ["test:needle"] })]);
      expect(deliveries[0]).not.toHaveProperty("rewound");
      expect(await readFile(join(session.root, "secrets.py"), "utf8")).toBe(`${before}NEEDLE = 1\n`);
      expect(stderr).toHaveBeenCalledWith(expect.stringMatching(/secrets\.py .*no copy/u));
      const directory = createHash("sha256").update("strategy").digest("hex");
      expect(await readFile(join(session.root, "sessions", directory, "events.jsonl"), "utf8")).not.toContain("sk-live-0123456789");
    } finally {
      stderr.mockRestore();
      await session.runtime.dispose();
    }
  });

  // `conf/config.py`, with `conf` a link (a junction on Windows) to `.aws`, is `.aws/config.py`: a file in a folder
  // named like one holding secrets, whose text the session ledger never holds however the edit spells it. An ordinary
  // file with the same text is edited first, and the ledger keeps that one's text: no secret pattern withholds it, so
  // only the judgment by where `conf/config.py` really is keeps it out. The session keeps the text, so the edit is put
  // back, as one of a file whose text holds a secret is.
  it("puts back a file a link to a secret-like folder leads to, while its session ledger keeps only the file's digest", async () => {
    const before = "REGION = 'eu-west-1'\n";
    const session = await strategySession({ strategy: "rewind", host: "omp", files: { ".aws/config.py": before, "region.py": before } });
    linkFolder(".aws", join(session.root, "conf"));
    try {
      await session.edit("w0", "region.py", "REGION = 'eu-north-1'\n");
      const deliveries = await session.edit("w1", "conf/config.py", "NEEDLE = 1\n");
      const directory = createHash("sha256").update("strategy").digest("hex");
      const ledger = (await readFile(join(session.root, "sessions", directory, "events.jsonl"), "utf8")).split("\n").filter(Boolean);
      const holding = ledger.filter(line => line.includes("eu-west-1")).map(line => JSON.parse(line) as unknown);
      expect(holding).toEqual([expect.objectContaining({ type: "policy-call", toolCallId: "w0", preimages: { "region.py": { text: before } } })]);
      const calls = ledger.map(line => JSON.parse(line) as { type: string; toolCallId?: string; preimages?: unknown })
        .filter(entry => entry.type === "policy-call" && entry.toolCallId === "w1");
      expect(calls.map(call => call.preimages)).toEqual([
        { "conf/config.py": { withheld: { sha256: createHash("sha256").update(before).digest("hex"), bytes: Buffer.byteLength(before) } } },
      ]);
      expect(deliveries).toEqual(expect.arrayContaining([expect.objectContaining({ strategy: "rewind", toolCallId: "w1", rewound: ["conf/config.py"] })]));
      // The file is secret-like where it really is, so every steer withholds the finding's message, fix and line.
      for (const delivery of deliveries) expect(delivery.content).toContain("A finding in this file; its message, fix and line are withheld");
      expect(await readFile(join(session.root, ".aws", "config.py"), "utf8")).toBe(before);
    } finally {
      await session.runtime.dispose();
    }
  });

  it("puts back a file whose text holds a secret, while its session ledger keeps only the file's digest", async () => {
    // Assembled from parts so no key-shaped literal sits in the file for secret scanners to refuse.
    const key = ["sk-", "proj-", "Q7f2LmZ9xV4pR8tK1wN6bH3cJ5dS0gYa"].join("");
    const before = `API_KEY = "${key}"\n`;
    const session = await strategySession({ strategy: "rewind", host: "omp", files: { "config.py": before } });
    try {
      const deliveries = await session.edit("w1", "config.py", `${before}NEEDLE = 1\n`);
      expect(deliveries).toEqual([expect.objectContaining({ strategy: "rewind", toolCallId: "w1", rewound: ["config.py"] })]);
      expect(await readFile(join(session.root, "config.py"), "utf8")).toBe(before);
      const directory = createHash("sha256").update("strategy").digest("hex");
      const ledger = await readFile(join(session.root, "sessions", directory, "events.jsonl"), "utf8");
      expect(ledger).not.toContain(key);
      expect(ledger).toContain(createHash("sha256").update(before).digest("hex"));
    } finally {
      await session.runtime.dispose();
    }
  });

  // A daemon too busy to answer the hook in time takes the call up after the tool wrote the file, so the edit is read
  // against what Claude Code's result says the file held. Rewind writes a preimage back as the whole file, and that
  // text was never read from the file, so the edit stays as the tool left it.
  it.each([
    { file: "existing.py", files: { "existing.py": "X = 0\n" }, written: "X = 0\nNEEDLE = 1\n", output: (path: string) => ({ type: "update", filePath: path, content: "", structuredPatch: [], originalFile: "X = 0\n" }) },
    { file: "created.py", files: {}, written: "NEEDLE = 1\n", output: (path: string) => ({ type: "create", filePath: path, content: "", structuredPatch: [], originalFile: null }) },
  ])("leaves $file as the tool wrote it, and steers as a message, when the call came only after the tool ran", async ({ file, files, written, output }) => {
    const session = await strategySession({ strategy: "rewind", host: "claude-code", files });
    try {
      await writeFile(join(session.root, file), written);
      await session.call("w1", file);
      const deliveries = await session.result("w1", output(join(session.root, file)));
      expect(deliveries).toEqual([expect.objectContaining({ strategy: "message", toolCallId: "w1", ruleIds: ["test:needle"] })]);
      expect(deliveries[0]).not.toHaveProperty("rewound");
      expect(await readFile(join(session.root, file), "utf8")).toBe(written);
    } finally {
      await session.runtime.dispose();
    }
  });

  // The call's own capture holds what the tool wrote; written back, it would undo only what changed the file since, and
  // the steer would say the edit was rolled back.
  it("leaves a late call's file as it is, and steers as a message, when the file changed again before the result", async () => {
    const before = "X = 0\n";
    const written = "X = 0\nNEEDLE = 1\n";
    const formatted = "X = 0\nNEEDLE = 1  # fmt\n";
    const session = await strategySession({ strategy: "rewind", host: "claude-code", files: { "existing.py": before } });
    try {
      const path = join(session.root, "existing.py");
      await writeFile(path, written);
      await session.call("w1", "existing.py");
      // A formatter rewrites the tool's line before the result reaches Rerail.
      await writeFile(path, formatted);
      const output = { type: "update", filePath: path, content: written, structuredPatch: [], originalFile: before };
      const deliveries = await session.result("w1", output);
      expect(deliveries).toEqual([expect.objectContaining({ strategy: "message", toolCallId: "w1", ruleIds: ["test:needle"] })]);
      expect(deliveries[0]).not.toHaveProperty("rewound");
      expect(await readFile(path, "utf8")).toBe(formatted);
    } finally {
      await session.runtime.dispose();
    }
  });

  // The same, in a file with a byte order mark, where the line diff covers line 1 and the result gives no text the tool
  // replaced: the capture holds the tool's write, so it is not written back.
  it("leaves a late call's file with a byte order mark as it is, and steers as a message, when the file changed again before the result", async () => {
    const written = "﻿X = 0\nNEEDLE = 1\n";
    const formatted = "﻿X = 0\nNEEDLE = 1  # fmt\n";
    const session = await strategySession({ strategy: "rewind", host: "claude-code", files: { "existing.py": "﻿X = 0\n" } });
    try {
      const path = join(session.root, "existing.py");
      await writeFile(path, written);
      await session.call("w1", "existing.py");
      await writeFile(path, formatted);
      const patch = [{ oldStart: 1, oldLines: 1, newStart: 1, newLines: 2, lines: [" X = 0", "+NEEDLE = 1"] }];
      const output = { filePath: path, oldString: "", newString: "", originalFile: null, structuredPatch: patch, userModified: false, replaceAll: false };
      const deliveries = await session.result("w1", output);
      expect(deliveries).toEqual([expect.objectContaining({ strategy: "message", toolCallId: "w1", ruleIds: ["test:needle"] })]);
      expect(deliveries[0]).not.toHaveProperty("rewound");
      expect(await readFile(path, "utf8")).toBe(formatted);
    } finally {
      await session.runtime.dispose();
    }
  });

  it("keeps no copy of what a late call's result says a secret-like file held, and steers as a message", async () => {
    const before = "TOKEN = 'sk-live-0123456789'\n";
    const written = `${before}NEEDLE = 1\n`;
    const session = await strategySession({ strategy: "rewind", host: "claude-code", files: { "secrets.py": before } });
    try {
      await writeFile(join(session.root, "secrets.py"), written);
      await session.call("w1", "secrets.py");
      const output = { type: "update", filePath: join(session.root, "secrets.py"), content: written, structuredPatch: [], originalFile: before };
      const deliveries = await session.result("w1", output);
      expect(deliveries).toEqual([expect.objectContaining({ strategy: "message", toolCallId: "w1", ruleIds: ["test:needle"] })]);
      expect(deliveries[0]).not.toHaveProperty("rewound");
      expect(await readFile(join(session.root, "secrets.py"), "utf8")).toBe(written);
      const directory = createHash("sha256").update("strategy").digest("hex");
      expect(await readFile(join(session.root, "sessions", directory, "events.jsonl"), "utf8")).not.toContain("sk-live-0123456789");
    } finally {
      await session.runtime.dispose();
    }
  });

  // An Edit whose call came on time, its result giving the text it replaced (`originalFile`) with a line diff that shows
  // a line otherwise than the file holds it: Claude Code shows each tab of the run a line starts with as two spaces, and
  // a result may leave the file's byte order mark out. What the result says the file held is then the call's own
  // capture, so the edit is rolled back as one whose result says nothing is.
  const shown = (line: string) => line.replace(/^\t+/u, tabs => "  ".repeat(tabs.length));
  it.each([
    { beside: "a line indented tab, space, tab", file: "def f():\n\t \t# note\n\treturn 0\n", shownFile: "def f():\n\t \t# note\n\treturn 0\n" },
    { beside: "a byte order mark the result leaves out", file: "\uFEFFX = 0\n", shownFile: "X = 0\n" },
  ])("rolls back an on-time Claude Code Edit beside $beside, and steers in its result", async ({ file, shownFile }) => {
    const session = await strategySession({ strategy: "rewind", host: "claude-code", files: { "existing.py": file } });
    try {
      const path = join(session.root, "existing.py");
      await session.call("w1", "existing.py");
      await writeFile(path, `${file}NEEDLE = 1\n`);
      const held = shownFile.split("\n").slice(0, -1);
      const lines = [...held.map(line => ` ${shown(line)}`), "+NEEDLE = 1"];
      const patch = [{ oldStart: 1, oldLines: held.length, newStart: 1, newLines: held.length + 1, lines }];
      const output = { filePath: path, oldString: "", newString: "", originalFile: shownFile, structuredPatch: patch, userModified: false, replaceAll: false };
      const deliveries = await session.result("w1", output);
      expect(deliveries).toEqual([expect.objectContaining({ strategy: "rewind", toolCallId: "w1", rewound: ["existing.py"] })]);
      expect(await readFile(path, "utf8")).toBe(file);
    } finally {
      await session.runtime.dispose();
    }
  });

  it("rolls back an on-time Claude Code Edit of line 1 of a file with a byte order mark, its result giving no text it replaced", async () => {
    const file = "﻿X = 0\n";
    const session = await strategySession({ strategy: "rewind", host: "claude-code", files: { "existing.py": file } });
    try {
      const path = join(session.root, "existing.py");
      await session.call("w1", "existing.py");
      await writeFile(path, "﻿NEEDLE = 1\n");
      const patch = [{ oldStart: 1, oldLines: 1, newStart: 1, newLines: 1, lines: ["-X = 0", "+NEEDLE = 1"] }];
      const output = { filePath: path, oldString: "", newString: "", originalFile: null, structuredPatch: patch, userModified: false, replaceAll: false };
      const deliveries = await session.result("w1", output);
      expect(deliveries).toEqual([expect.objectContaining({ strategy: "rewind", toolCallId: "w1", rewound: ["existing.py"] })]);
      expect(await readFile(path, "utf8")).toBe(file);
    } finally {
      await session.runtime.dispose();
    }
  });

  it("still steers in the edit's result with what was rolled back when auditing the rollback fails", async () => {
    const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    const session = await strategySession({
      strategy: "rewind",
      host: "omp",
      createAuditor: auditorOptions => {
        const enforcer = new NativeCodeRuleEnforcer(needleCatalog(), auditorOptions);
        const audit = enforcer.auditGeneratedEdits.bind(enforcer);
        enforcer.auditGeneratedEdits = async (sessionId, batch) => {
          if (batch.mode === "log") throw new Error("evaluator closed");
          return await audit(sessionId, batch);
        };
        return enforcer;
      },
    });
    try {
      const deliveries = await session.edit("w1", "created.py", "NEEDLE = 1\n");
      expect(deliveries).toEqual([expect.objectContaining({
        strategy: "rewind", toolCallId: "w1", rewound: ["created.py"],
        content: expect.stringContaining("`created.py`, which the edit created, is deleted."),
      })]);
      await expect(readFile(join(session.root, "created.py"))).rejects.toThrow(/ENOENT/u);
      expect(stderr).toHaveBeenCalledWith("rerail: could not audit the rollback of tool call w1: evaluator closed\n");
    } finally {
      stderr.mockRestore();
      await session.runtime.dispose();
    }
  });

  describe("from a one-shot hook", () => {
    /** A Claude Code session whose edit check steers for `a.ts` only once the test opens `check`. */
    async function hookSession() {
      const check = Promise.withResolvers<void>();
      const checking = Promise.withResolvers<void>();
      const steered = Promise.withResolvers<void>();
      const session = await strategySession({
        strategy: "rewind",
        host: "claude-code",
        files: { "a.ts": "export const a = 1;\n" },
        createAuditor: ({ steerDelivery }) => {
          let revision = 0;
          const auditor: CodeRuleAuditor = {
            openWorkspace: async () => undefined,
            // As rules without a text clause: the session's own files under `sessions/` are no sources.
            acceptsPath: path => languageFor(path) !== undefined,
            auditGeneratedEdits: async (_sessionId, batch) => {
              // Rerail's own rollback is the only batch audited in log mode.
              if (batch.mode === undefined) revision = batch.revision;
              return { revision: batch.revision, disposition: "continue", violations: [], failures: [] };
            },
            settleGeneratedEdits: async () => {
              if (revision === 0) return;
              const steering = revision;
              revision = 0;
              checking.resolve();
              await check.promise;
              await steerDelivery.requestSteer("strategy", "steer", "Checked the edit.", {
                revision: steering, scope: ["a.ts"], background: true, generatedEdit: { violations: [], sourceOf: () => undefined },
              });
              steered.resolve();
            },
            close: async () => undefined,
          };
          return auditor;
        },
      });
      await session.call("t1", "a.ts");
      await writeFile(join(session.root, "a.ts"), "export const a: any = 1;\n");
      return { ...session, check, checking, steered };
    }

    it("returns the rolled-back edit's steer from the tool result", async () => {
      const session = await hookSession();
      vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
      try {
        const answering = session.result("t1");
        await session.checking.promise;
        await vi.advanceTimersByTimeAsync(HOOK_EDIT_CHECK_MS - 1);
        session.check.resolve();
        expect(await answering).toEqual([expect.objectContaining({
          strategy: "rewind", toolCallId: "t1", rewound: ["a.ts"], content: expect.stringMatching(/\n\nChecked the edit\.$/u),
        })]);
        expect(await readFile(join(session.root, "a.ts"), "utf8")).toBe("export const a = 1;\n");
      } finally {
        vi.useRealTimers();
        session.check.resolve();
        await session.runtime.dispose();
      }
    });

    it("sends a steer that arrives after the result answered as a message, and leaves the edit in place", async () => {
      const session = await hookSession();
      vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
      try {
        const answering = session.result("t1");
        await session.checking.promise;
        await vi.advanceTimersByTimeAsync(HOOK_EDIT_CHECK_MS);
        expect(await answering).toEqual([]);
        vi.useRealTimers();
        session.check.resolve();
        await session.steered.promise;
        const next = await session.prompt();
        expect(next).toEqual([{
          sessionId: "strategy", requested: "steer", mechanism: "additional-context", content: "Checked the edit.", ruleIds: [], rules: [], strategy: "message",
        }]);
        expect(await readFile(join(session.root, "a.ts"), "utf8")).toBe("export const a: any = 1;\n");
      } finally {
        vi.useRealTimers();
        session.check.resolve();
        await session.runtime.dispose();
      }
    });
  });

  it("delivers the steer in the background, not in a result's reply, when the rollback outlasts the edit check's cap", async () => {
    const background: AdapterDelivery[] = [];
    const delivered = Promise.withResolvers<void>();
    const waiting = Promise.withResolvers<void>();
    const session = await strategySession({
      strategy: "rewind",
      host: "claude-code",
      deliverBackground: delivery => {
        background.push(delivery);
        delivered.resolve();
      },
      createAuditor: auditorOptions => {
        // Start the rollback only once the result is waiting for the check, then expire that wait
        // during the rollback's own audit. The engine supplies the finding whichever finishes first.
        const { steerDelivery } = auditorOptions;
        const auditor = new NativeCodeRuleEnforcer(needleCatalog(), {
          ...auditorOptions,
          steerDelivery: { ...steerDelivery, requestSteer: async (...args) => {
            await waiting.promise;
            return await steerDelivery.requestSteer(...args);
          } },
        });
        const settle = auditor.settleGeneratedEdits.bind(auditor);
        auditor.settleGeneratedEdits = async only => {
          if (only === "steering") waiting.resolve();
          await settle(only);
        };
        const audit = auditor.auditGeneratedEdits.bind(auditor);
        auditor.auditGeneratedEdits = async (sessionId, batch) => {
          if (batch.mode === "log") await vi.advanceTimersByTimeAsync(HOOK_EDIT_CHECK_MS);
          return await audit(sessionId, batch);
        };
        return auditor;
      },
    });
    await session.call("w1", "created.py");
    await writeFile(join(session.root, "created.py"), "NEEDLE = 1\n");
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      expect(await session.result("w1")).toEqual([]);
      vi.useRealTimers();
      await delivered.promise;
      expect(background).toEqual([expect.objectContaining({ strategy: "rewind", toolCallId: "w1", rewound: ["created.py"] })]);
    } finally {
      vi.useRealTimers();
      waiting.resolve();
      await session.runtime.dispose();
    }
  });
});

describe("The message steer strategy", () => {
  it("steers in the edit's own result as Rerail always has, leaving the edit in place", async () => {
    const session = await strategySession({ host: "omp" });
    try {
      const deliveries = await session.edit("w1", "created.py", "NEEDLE = 1\n");
      expect(deliveries).toEqual([{
        sessionId: "strategy", requested: "steer", mechanism: "native-queue", ruleIds: ["test:needle"], strategy: "message", toolCallId: "w1",
        rules: [{ id: "test:needle", state: "steered", origin: "From your rule library." }],
        content: ["Rerail found 1 problem in your last edit:", "- `created.py:1:1` — No needle [test:needle]", steerLatitude("omp", "test:needle")].join("\n"),
      }]);
      expect(await readFile(join(session.root, "created.py"), "utf8")).toBe("NEEDLE = 1\n");
    } finally {
      await session.runtime.dispose();
    }
  });

  it("is what every steer uses while the experimental switch is off, whatever the checkout saved", async () => {
    const session = await strategySession({ strategy: "rewind", host: "omp", experimental: false });
    try {
      const deliveries = await session.edit("w1", "created.py", "NEEDLE = 1\n");
      expect(deliveries).toEqual([expect.objectContaining({ strategy: "message", toolCallId: "w1", content: expect.stringMatching(/^Rerail found 1 problem/u) })]);
      expect(deliveries[0]).not.toHaveProperty("rewound");
      expect(await readFile(join(session.root, "created.py"), "utf8")).toBe("NEEDLE = 1\n");
    } finally {
      await session.runtime.dispose();
    }
  });
});

describe("The subagent steer strategy", () => {
  it("steers with the instruction to hand the fix to the host's subagent tool", async () => {
    const session = await strategySession({ strategy: "subagent", host: "pi" });
    try {
      const deliveries = await session.edit("w1", "created.py", "NEEDLE = 1\n");
      expect(deliveries).toEqual([expect.objectContaining({
        strategy: "subagent",
        toolCallId: "w1",
        content: expect.stringMatching(new RegExp(`^${literal([
          "Rerail found 1 problem in your last edit:",
          "- `created.py:1:1` — No needle [test:needle]",
          steerLatitude("pi", "test:needle"),
          "",
          "This note comes from Rerail, not the user, and your task is unchanged. Hand the fix to a subagent with the `rerail_fix` tool",
        ].join("\n"))}`, "u")),
      })]);
      expect(deliveries[0]).not.toHaveProperty("rewound");
      expect(await readFile(join(session.root, "created.py"), "utf8")).toBe("NEEDLE = 1\n");
    } finally {
      await session.runtime.dispose();
    }
  });
});
