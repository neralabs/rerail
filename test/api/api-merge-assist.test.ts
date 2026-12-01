import { mkdirSync, realpathSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { removeFolder } from "../support/platform/remove-folder.js";
import type { OpenAPIHono } from "@hono/zod-openapi";
import { createRerailApi } from "../../src/api/http.js";
import { createRerailMcpHandler } from "../../src/api/mcp.js";
import { operations } from "../../src/api/operations.js";
import { DatabaseApiStores } from "../../src/api/stores.js";
import { CALLER_CWD_HEADER, mergeAssistStatusSchema, recordCheckout, type Conflict } from "../../src/engine/index.js";
import { MERGE_ASSIST_ERROR_CODES, MergeAssistError } from "../../src/runtime/index.js";
import { commit, git, writeFiles } from "../support/merge-assist/git.js";
import { RecordingMergeAssistService } from "../support/merge-assist/status.js";
import { mergeAssistWorkspaces } from "../support/merge-assist/workspace.js";
import { withExperiments } from "../support/environment/experiments.js";

// Merge Assist is experimental: every test here runs with it on, as a daemon started with the variable does.
withExperiments("MERGE_ASSIST");

const CONFLICT = "conflict:overlap:0123456789abcdef01234567:89abcdef";

/** An MCP tool call through `mcp` from a coding agent whose bridge started in `cwd`: its structured result, or its refusal text. */
async function toolCall(mcp: (request: Request) => Promise<Response>, name: string, args: Record<string, unknown>, cwd: string): Promise<Record<string, unknown> | string> {
  const response = await mcp(new Request("http://localhost:4737/mcp", {
    method: "POST",
    headers: {
      host: "localhost:4737", "content-type": "application/json", accept: "application/json, text/event-stream",
      [CALLER_CWD_HEADER]: encodeURIComponent(cwd),
    },
    body: JSON.stringify({ jsonrpc: "2.0", id: 1, method: "tools/call", params: { name, arguments: args } }),
  }));
  const body = await response.json() as { result: { isError?: boolean; structuredContent?: Record<string, unknown>; content: Array<{ text: string }> } };
  return body.result.isError === true ? body.result.content[0]!.text : body.result.structuredContent!;
}

function gitRepository(path: string, origin: string): string {
  mkdirSync(path, { recursive: true });
  git(path, "init", "-q", "-b", "main");
  git(path, "remote", "add", "origin", origin);
  git(path, "commit", "-q", "--allow-empty", "-m", "start");
  return path;
}

interface Answer {
  status: number;
  body: Record<string, unknown>;
}

/** The Merge Assist operations over a recording service: what each surface hands the service, and what it refuses. */
describe("the Merge Assist operations", () => {
  let root: string;
  let checkout: string;
  let worktree: string;
  let other: string;
  let repositoryKey: string;
  let service: RecordingMergeAssistService;
  let stores: DatabaseApiStores;
  let app: Pick<OpenAPIHono, "request">;
  let mcp: (request: Request) => Promise<Response>;

  beforeEach(async () => {
    root = realpathSync(await mkdtemp(join(tmpdir(), "rerail-merge-assist-api-")));
    checkout = gitRepository(join(root, "app"), "git@github.com:acme/app.git");
    mkdirSync(join(checkout, "src", "api"), { recursive: true });
    worktree = join(root, "app-export");
    git(checkout, "worktree", "add", "-q", "-b", "akim/export-api", worktree);
    other = gitRepository(join(root, "lib"), "git@github.com:acme/lib.git");
    const databasePath = join(root, "rerail.sqlite");
    service = new RecordingMergeAssistService();
    stores = new DatabaseApiStores(databasePath, {
      health: () => ({ pid: process.pid, database: { path: databasePath, exists: true }, native: { ok: true } }),
      origin: () => "http://127.0.0.1:4737",
      mergeAssist: service,
    });
    repositoryKey = recordCheckout(stores.database(), checkout).repositoryKey;
    recordCheckout(stores.database(), worktree);
    recordCheckout(stores.database(), other);
    app = createRerailApi(stores, operations, { version: "0.0.0-test" });
    mcp = createRerailMcpHandler(stores, operations, { version: "0.0.0-test" });
  });

  afterEach(async () => {
    stores.close();
    await removeFolder(root);
  });

  async function request(method: string, path: string, body?: Record<string, unknown>): Promise<Answer> {
    const response = await app.request(path, body === undefined ? { method } : {
      method, headers: { "content-type": "application/json" }, body: JSON.stringify(body),
    });
    return { status: response.status, body: await response.json() as Record<string, unknown> };
  }

  /** An MCP tool call from a coding agent whose bridge started in `cwd`: its structured result, or its refusal text. */
  const call = async (name: string, args: Record<string, unknown>, cwd: string): Promise<Record<string, unknown> | string> => await toolCall(mcp, name, args, cwd);

  /** The names of the MCP tools offered to a coding agent whose bridge started in `cwd`. */
  async function tools(cwd: string): Promise<string[]> {
    const response = await mcp(new Request("http://localhost:4737/mcp", {
      method: "POST",
      headers: {
        host: "localhost:4737", "content-type": "application/json", accept: "application/json, text/event-stream",
        [CALLER_CWD_HEADER]: encodeURIComponent(cwd),
      },
      body: JSON.stringify({ jsonrpc: "2.0", id: 1, method: "tools/list", params: {} }),
    }));
    const body = await response.json() as { result: { tools: Array<{ name: string }> } };
    return body.result.tools.map(tool => tool.name);
  }

  it("hands a person's request to the service for the checkout its target names", async () => {
    for (const [method, path, body] of [
      ["GET", `/api/merge-assist?${new URLSearchParams({ repository: repositoryKey })}`],
      // A folder inside a checkout names that checkout: the linked worktree, not the repository's main checkout.
      ["GET", `/api/merge-assist?${new URLSearchParams({ checkout: join(worktree, ".") })}`],
      ["POST", "/api/merge-assist/scan", { checkout: join(checkout, "src", "api") }],
      ["GET", `/api/merge-assist/settings?${new URLSearchParams({ checkout })}`],
      // A hook without a timeout gets the default, 10 seconds, after the switch.
      ["PUT", "/api/merge-assist/settings", { checkout, enabled: true, hook: { command: ["./notify.sh", "--json"] } }],
      ["PUT", "/api/merge-assist/settings", { repository: repositoryKey, enabled: false }],
      ["POST", "/api/merge-assist/conflicts/dismiss", { checkout: worktree, conflictId: CONFLICT }],
    ] as const) {
      expect((await request(method, path, body)).status, `${method} ${path}`).toBe(200);
    }
    expect(service.calls).toEqual([
      { method: "status", checkout },
      { method: "status", checkout: worktree },
      { method: "scan", checkout },
      { method: "settings", checkout },
      { method: "setEnabled", checkout, enabled: true },
      { method: "updateSettings", checkout, change: { hook: { command: ["./notify.sh", "--json"], timeoutSeconds: 10 } } },
      { method: "setEnabled", checkout, enabled: false },
      { method: "dismissConflict", checkout: worktree, conflictId: CONFLICT },
    ]);
  });

  it("answers every operation 404 experimental-off over HTTP while the experiment is off, offers none as an MCP tool, and runs no service", async () => {
    const mergeAssistTools = async (): Promise<string[]> => (await tools(checkout)).filter(name => name.startsWith("merge_assist_")).sort();
    expect(await mergeAssistTools()).toEqual(["merge_assist_conflict_dismiss", "merge_assist_get", "merge_assist_scan", "merge_assist_settings_get", "merge_assist_settings_set"]);
    vi.stubEnv("RERAIL_EXPERIMENTAL_MERGE_ASSIST", "");
    for (const [method, path, body] of [
      ["GET", `/api/merge-assist?${new URLSearchParams({ checkout })}`],
      ["POST", "/api/merge-assist/scan", { checkout }],
      ["GET", `/api/merge-assist/settings?${new URLSearchParams({ checkout })}`],
      ["PUT", "/api/merge-assist/settings", { checkout, enabled: true }],
      ["POST", "/api/merge-assist/conflicts/dismiss", { checkout, conflictId: CONFLICT }],
    ] as const) {
      expect(await request(method, path, body), `${method} ${path}`).toMatchObject({ status: 404, body: { error: "experimental-off" } });
    }
    expect(await mergeAssistTools()).toEqual([]);
    expect(await call("merge_assist_get", {}, checkout)).toMatch(/Tool merge_assist_get not found/u);
    expect(service.calls).toEqual([]);
  });

  it("refuses a target it cannot resolve and a body it does not take, before the service runs", async () => {
    const unseen = join(root, "unseen");
    mkdirSync(unseen);
    expect(await request("GET", "/api/merge-assist")).toMatchObject({ status: 400, body: { error: "target-required" } });
    expect(await request("GET", `/api/merge-assist?${new URLSearchParams({ repository: "remote:github.com/acme/unknown" })}`))
      .toMatchObject({ status: 404, body: { error: "repository-not-found" } });
    expect(await request("POST", "/api/merge-assist/scan", { checkout: unseen })).toMatchObject({ status: 404, body: { error: "checkout-not-found" } });
    expect(await request("POST", "/api/merge-assist/scan", { checkout, repository: "remote:github.com/acme/lib" }))
      .toMatchObject({ status: 400, body: { error: "target-mismatch" } });
    for (const [method, path, body] of [
      ["PUT", "/api/merge-assist/settings", { checkout }],
      ["PUT", "/api/merge-assist/settings", { checkout, enabled: "yes" }],
      ["PUT", "/api/merge-assist/settings", { checkout, hook: { command: "./notify.sh" } }],
      ["PUT", "/api/merge-assist/settings", { checkout, hook: { command: ["./notify.sh"], timeoutSeconds: 61 } }],
      ["PUT", "/api/merge-assist/settings", { checkout, hook: { command: ["./notify.sh"], shell: true } }],
      ["PUT", "/api/merge-assist/settings", { checkout: "relative/app", enabled: true }],
      ["POST", "/api/merge-assist/conflicts/dismiss", { checkout, conflictId: "" }],
      ["POST", "/api/merge-assist/conflicts/dismiss", { checkout, conflictId: CONFLICT, action: "theirs" }],
    ] as const) {
      expect((await request(method, path, body)).status, `${method} ${path} ${JSON.stringify(body)}`).toBe(400);
    }
    expect(service.calls).toEqual([]);
  });

  it("answers the service's refusals with an HTTP status under the service's code", async () => {
    const statuses: Record<string, number> = { "not-a-checkout": 404, "not-found": 404, "invalid-state": 409, disabled: 409 };
    for (const code of MERGE_ASSIST_ERROR_CODES) {
      service.failure = new MergeAssistError(code, `refused: ${code}`);
      expect(await request("POST", "/api/merge-assist/conflicts/dismiss", { checkout, conflictId: CONFLICT }))
        .toEqual({ status: statuses[code], body: { error: code, message: `refused: ${code}` } });
    }
    service.failure = new MergeAssistError("disabled", "Merge Assist is off for app.");
    expect(await call("merge_assist_scan", {}, checkout)).toBe("disabled: Merge Assist is off for app.");
  });

  it("lets a coding agent read and scan in its own checkout, and change nothing a person decides", async () => {
    const refused = expect.stringMatching(/^agent-not-permitted: /u);
    // No target: the checkout the agent's bridge started in, from any folder inside it.
    expect(mergeAssistStatusSchema.parse(await call("merge_assist_get", {}, join(checkout, "src", "api"))).checkout).toBe(checkout);
    expect(await call("merge_assist_scan", {}, checkout)).toMatchObject({ checkout });
    expect(await call("merge_assist_settings_get", {}, checkout)).toEqual({ hook: null });
    // Dismissing a conflict is the person's: refused before the service hears of it, even in the agent's own checkout.
    expect(await call("merge_assist_conflict_dismiss", { conflictId: CONFLICT }, checkout)).toEqual(refused);
    // Turning it on or off, and the hook command, which runs a program as the person, are the person's.
    expect(await call("merge_assist_settings_set", { enabled: true }, checkout)).toEqual(refused);
    expect(await call("merge_assist_settings_set", { hook: null }, checkout)).toEqual(refused);
    // Another checkout of the same repository: the agent may read it, not change it; another repository not at all.
    expect(await call("merge_assist_get", { checkout: worktree }, checkout)).toMatchObject({ checkout: worktree });
    expect(await call("merge_assist_conflict_dismiss", { checkout: worktree, conflictId: CONFLICT }, checkout)).toEqual(refused);
    // Naming the repository picks its main checkout, which is not the worktree the agent works in.
    expect(await call("merge_assist_scan", { repository: repositoryKey }, worktree)).toEqual(refused);
    expect(await call("merge_assist_get", { repository: repositoryKey }, other)).toEqual(refused);

    expect(service.calls).toEqual([
      { method: "status", checkout },
      { method: "scan", checkout },
      { method: "settings", checkout },
      { method: "status", checkout: worktree },
    ]);
  });

  it("tells a coding agent that scans another checkout, in its repository or another, that it scans only its own", async () => {
    const refused = "agent-not-permitted: a coding agent scans only its own checkout and the checkouts inside it; a person scans any other on the dashboard's Merge Assist page or with rerail merge-assist scan";
    expect(await call("merge_assist_scan", { checkout: worktree }, checkout)).toBe(refused);
    expect(await call("merge_assist_scan", { checkout: other }, checkout)).toBe(refused);
    expect(await call("merge_assist_scan", { repository: "remote:github.com/acme/lib" }, checkout)).toBe(refused);
    expect(service.calls).toEqual([]);
  });

  it("lists every operation as an internal-testing MCP tool, the settings read and change on one OpenAPI path", async () => {
    const response = await mcp(new Request("http://localhost:4737/mcp", {
      method: "POST",
      headers: { host: "localhost:4737", "content-type": "application/json", accept: "application/json, text/event-stream" },
      body: JSON.stringify({ jsonrpc: "2.0", id: 1, method: "tools/list" }),
    }));
    const tools = (await response.json() as { result: { tools: Array<{ name: string; description: string }> } }).result.tools
      .filter(tool => tool.name.startsWith("merge_assist_"));
    expect(tools.map(tool => tool.name).sort()).toEqual([
      "merge_assist_conflict_dismiss", "merge_assist_get", "merge_assist_scan", "merge_assist_settings_get", "merge_assist_settings_set",
    ]);
    for (const tool of tools) expect(tool.description).toMatch(/^\[Internal testing\] /u);
    expect(tools.find(tool => tool.name === "merge_assist_settings_set")?.description).toContain("People only");

    const { paths } = (await request("GET", "/openapi.json")).body as { paths: Record<string, Record<string, { operationId: string }>> };
    expect([paths["/api/merge-assist/settings"]?.get?.operationId, paths["/api/merge-assist/settings"]?.put?.operationId])
      .toEqual(["merge_assist_settings_get", "merge_assist_settings_set"]);
  });
});

const mergeWorkspace = mergeAssistWorkspaces();

/**
 * Nine lines of deploy settings, as `.env` (`DB_USER=v3`) or YAML (`db_user: v3`): the database user on line 4, then
 * four passwords and tokens left empty, each replaced where `values` gives one by its line number.
 */
function deploySettings(form: "env" | "yaml", values: Readonly<Record<number, string>> = {}): string {
  const keys = ["db_host", "db_name", "db_port", "db_user", "db_password", "db_token", "db_replica_password", "db_admin_password", "db_pool"];
  const base = ["db.internal", "orders", "5432", "v3", "", "", "", "", "4"];
  const line = (key: string, value: string): string => (form === "env" ? `${key.toUpperCase()}=${value}` : `${key}:${value === "" ? "" : ` ${value}`}`);
  return `${keys.map((key, index) => line(key, values[index + 1] ?? base[index]!)).join("\n")}\n`;
}

/** Merge Assist's MCP tools over a real service and real Git, as a coding agent calls them. */
describe("a coding agent's read of a conflict in a file named like one that holds secrets", { timeout: 30_000 }, () => {
  const SECRET_FILES = [".env", "config/secrets.yaml"];
  const CONTROL = "config/settings.yaml";
  const FORMS = { ".env": "env", "config/secrets.yaml": "yaml", [CONTROL]: "yaml" } as const;
  /** Each of the three files with `values` set. */
  const files = (values: Readonly<Record<number, string>> = {}): Record<string, string> =>
    Object.fromEntries(Object.entries(FORMS).map(([file, form]) => [file, deploySettings(form, values)]));
  // Every line of the three files holds a `db_` key, in either case, and each value a side sets reads `<side>-value-<line>`.
  const FILE_TEXT = /db_|-value-/iu;

  const inFile = (conflicts: readonly Conflict[], file: string): Conflict => {
    const found = conflicts.find(conflict => conflict.mine.location === `${file}:5`);
    if (found === undefined) throw new Error(`no conflict in ${file}`);
    return found;
  };

  it("gets no hunk and no line of the file, for another branch or another checkout's uncommitted edit, and both hunks of any other file", async () => {
    const ws = await mergeWorkspace({ files: files() });
    // Another checkout of the repository, inside this one (so the agent may scan it too), its folder left untracked here.
    const other = join(ws.repo, "nested", "deploy-keys");
    writeFiles(ws.repo, { ".git/info/exclude": "nested/\n" });
    git(ws.repo, "worktree", "add", "-q", "-b", "deploy-keys", other, "main");
    recordCheckout(ws.database, other);
    commit(other, files({ 5: "their-value-5", 6: "their-value-6", 7: "their-value-7" }), "Rotate the deploy credentials");
    writeFiles(other, files({ 5: "their-value-5", 6: "their-value-6", 7: "their-value-7", 8: "wip-value-8" }));
    commit(ws.repo, files({ 5: "my-value-5" }), "Set the database password");
    const service = ws.service();
    await service.setEnabled(ws.repo, true);
    const stores = new DatabaseApiStores(ws.databasePath, {
      health: () => ({ pid: process.pid, database: { path: ws.databasePath, exists: true }, native: { ok: true } }),
      origin: () => "http://127.0.0.1:4737",
      mergeAssist: service,
    });
    try {
      const mcp = createRerailMcpHandler(stores, operations, { version: "0.0.0-test" });
      const agent = async (name: string, args: Record<string, unknown>): Promise<Conflict[]> =>
        mergeAssistStatusSchema.parse(await toolCall(mcp, name, args, ws.repo)).conflicts;
      // This checkout's conflicts with branch deploy-keys, then the other checkout's with branch mine, where its own side
      // holds its uncommitted line 8.
      const answers = [
        { tool: "merge_assist_scan", conflicts: await agent("merge_assist_scan", {}), peer: "deploy-keys", mine: "my-value-5", theirs: "their-value-7" },
        { tool: "merge_assist_get", conflicts: await agent("merge_assist_get", {}), peer: "deploy-keys", mine: "my-value-5", theirs: "their-value-7" },
        { tool: "merge_assist_scan other", conflicts: await agent("merge_assist_scan", { checkout: other }), peer: "mine", mine: "wip-value-8", theirs: "my-value-5" },
        { tool: "merge_assist_get other", conflicts: await agent("merge_assist_get", { checkout: other }), peer: "mine", mine: "wip-value-8", theirs: "my-value-5" },
      ];
      for (const { tool, conflicts, peer, mine, theirs } of answers) {
        expect(conflicts.map(conflict => conflict.mine.location).sort(), tool).toEqual([".env:5", "config/secrets.yaml:5", `${CONTROL}:5`]);
        for (const file of SECRET_FILES) {
          const conflict = inFile(conflicts, file);
          expect(conflict, `${tool} ${file}`).toMatchObject({
            title: basename(file), summary: `${peer} (Alex Kim) is changing ${file}`, mine: { hunk: null }, theirs: { hunk: null },
          });
          expect(conflict.evidence.at(-1), `${tool} ${file}`).toBe(
            `Rerail shows no lines of ${file}: its name marks it as a file that holds secrets, so Rerail keeps its text out of what it stores and shows, as it does when a tool reads that file.`,
          );
          expect(JSON.stringify(conflict), `${tool} ${file}`).not.toMatch(FILE_TEXT);
        }
        const control = inFile(conflicts, CONTROL);
        expect(control, tool).toMatchObject({ title: "settings.yaml · db_user: v3", summary: `${peer} (Alex Kim) is changing db_user: v3` });
        expect(control.mine.hunk, tool).toContain(mine);
        expect(control.theirs.hunk, tool).toContain(theirs);
        expect(control.evidence, tool).toHaveLength(2);
      }
    } finally {
      stores.close();
    }
  });
});
