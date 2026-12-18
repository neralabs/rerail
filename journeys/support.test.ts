import { createServer, type IncomingMessage, type Server, type ServerResponse } from "node:http";
import { createServer as createNetServer, type AddressInfo } from "node:net";
import { existsSync, mkdtempSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, join, relative } from "node:path";
import { spawn, spawnSync } from "node:child_process";
import { DatabaseSync } from "node:sqlite";
import { gzipSync } from "node:zlib";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { startCandidateRegistry, type CandidateRegistry, type RegistryClock, type RegistryRequest } from "./support/registry/candidate-registry.js";
import { candidateSetHash, createNpmVersionsView, createNpmView, mainPackNames, NOT_ON_NPM, npmErrorCode, resolveCandidateSet, resolveLatestSet, resolveRollingUpgradeCores, resolveSetFittingCore, type NpmView, type Packument } from "./support/candidate-set.js";
import { accessLink, dashboardLink } from "./support/daemon-client.js";
import { agentEnvironment, attemptFailure, beforeAgentRuns, checkPluginPins, cleanLauncherOutput, coreReferences, FailedBeforeAgentRun, ghCalls, ghWrites, launcherArgs, noteAgentRun, requireDisposableRunner, requireProviderVariables, shellCallsOf, shellOutputsOf, transcriptCalls, withoutProviderSettings, withRetry } from "./support/claude-code.js";
import { awaitingPostBreakingPackRelease, compatibleEarlierRelease } from "./support/pack-add.js";
import { removeStale, stateFolder, takePortBlock } from "./support/port-blocks.js";
import { listensOn, parseNetstatListeners } from "./support/port-listeners.js";
import { changedFiles, fileHashes } from "./support/file-hashes.js";
import { watchProgram, type TimedLine } from "./support/process.js";
import { npmStepsPrintedLate } from "./support/step-lines.js";
import { assertCandidateInstalled, lastSetupScreen } from "./support/install.js";
import { buildRepository, createSandbox, keepLogs, keptParts, trimKept, type RepositoryKind, type Sandbox } from "./support/sandbox.js";
import { hookSpawn, inFolderCommand, shellSpawn, shellWriteCommand, steerFor, steersIn, type TurnResult } from "./support/scripted-agent.js";
import { suggestedPacks } from "./support/state-checks.js";

const CORE = "@neralabs/rerail";

/** A stub `npm view` over fixed packuments; a package it does not know is one npm has never published. */
function stubView(packuments: Record<string, { tags: Record<string, string>; peers?: Record<string, string> }>): NpmView {
  return async (name) => {
    const entry = packuments[name];
    if (entry === undefined) return undefined;
    const versions: Packument["versions"] = {};
    for (const version of Object.values(entry.tags)) versions[version] = entry.peers === undefined ? {} : { peerDependencies: { [CORE]: entry.peers[version] ?? "*" } };
    return { "dist-tags": entry.tags, versions };
  };
}

/** Main's list of published packs: these pack ids' npm names. */
const packs = (...ids: string[]) => async (): Promise<string[]> => ids.map((id) => `@neralabs/rerail-pack-${id}`).sort();

/** What `npm view <missing> dist-tags --json` printed on its standard output (npm 11), before exiting 1. */
const NPM_E404_STDOUT = `{
  "error": {
    "code": "E404",
    "summary": "Not Found - GET https://registry.npmjs.org/@neralabs%2frerail-pack-fastapi - Not found",
    "detail": "The requested resource '@neralabs/rerail-pack-fastapi@*' could not be found or you do not have permission to access it."
  }
}
`;

/** execFile, rejecting as it does for a command that exits 1 with `stdout` printed. */
const failedExec = (stdout: string) => async (): Promise<{ stdout: string }> => {
  throw Object.assign(new Error("Command failed: npm view"), { code: 1, stdout, stderr: "npm error code E404\n" });
};

describe("resolving the candidate set", () => {
  it("takes a pack's next when it is newer than its latest", async () => {
    const view = stubView({ [CORE]: { tags: { latest: "0.2.0", next: "0.3.0-next.1" } }, "@neralabs/rerail-pack-react": { tags: { latest: "1.0.0", next: "1.1.0-next.2" } } });
    const set = await resolveCandidateSet({ core: "next" }, view, packs("react"));
    expect(set).toEqual({ core: "0.3.0-next.1", packs: { "@neralabs/rerail-pack-react": "1.1.0-next.2" }, leftOut: {} });
  });

  it("keeps a pack's latest when its next is older", async () => {
    const view = stubView({ [CORE]: { tags: { latest: "0.2.0", next: "0.3.0-next.1" } }, "@neralabs/rerail-pack-react": { tags: { latest: "1.2.0", next: "1.1.0-next.2" } } });
    const set = await resolveCandidateSet({ core: "0.2.0" }, view, packs("react"));
    expect(set.core).toBe("0.2.0");
    expect(set.packs).toEqual({ "@neralabs/rerail-pack-react": "1.2.0" });
  });

  it("leaves out a pack whose peer range excludes core, and says which range", async () => {
    const view = stubView({
      [CORE]: { tags: { latest: "0.2.0" } },
      "@neralabs/rerail-pack-react": { tags: { latest: "1.0.0" }, peers: { "1.0.0": ">=9.0.0" } },
      "@neralabs/rerail-pack-django": { tags: { latest: "1.0.0" }, peers: { "1.0.0": ">=0.1.0-0" } },
    });
    const set = await resolveCandidateSet({ core: "0.2.0" }, view, packs("react", "django"));
    expect(set.packs).toEqual({ "@neralabs/rerail-pack-django": "1.0.0" });
    expect(set.leftOut["@neralabs/rerail-pack-react"]).toContain(">=9.0.0");
  });

  it("takes core's latest for the packs' promotion, leaving out a pack on next that needs a newer core", async () => {
    const view = stubView({
      [CORE]: { tags: { latest: "0.2.2", next: "0.2.3" } },
      "@neralabs/rerail-pack-react": { tags: { latest: "1.0.0", next: "1.1.0" }, peers: { "1.1.0": ">=0.2.0" } },
      "@neralabs/rerail-pack-django": { tags: { next: "1.0.0" }, peers: { "1.0.0": ">=0.2.3" } },
    });
    const set = await resolveCandidateSet({ core: "latest" }, view, packs("react", "django"));
    expect(set.core).toBe("0.2.2");
    expect(set.packs).toEqual({ "@neralabs/rerail-pack-react": "1.1.0" });
    expect(set.leftOut["@neralabs/rerail-pack-django"]).toContain(">=0.2.3");
  });

  it("accepts a prerelease core that a pack's range names", async () => {
    const view = stubView({ [CORE]: { tags: { next: "0.3.0-next.1" } }, "@neralabs/rerail-pack-react": { tags: { latest: "1.0.0" }, peers: { "1.0.0": ">=0.1.0-0" } } });
    expect((await resolveCandidateSet({ core: "next" }, view, packs("react"))).packs).toEqual({ "@neralabs/rerail-pack-react": "1.0.0" });
  });

  it("leaves out a pack that merged to main before npm has it, as not on npm yet", async () => {
    const view = stubView({ [CORE]: { tags: { latest: "0.2.2", next: "0.2.3" } }, "@neralabs/rerail-pack-react": { tags: { latest: "1.0.0" } } });
    const set = await resolveCandidateSet({ core: "next" }, view, packs("react", "fastapi"));
    expect(set).toEqual({ core: "0.2.3", packs: { "@neralabs/rerail-pack-react": "1.0.0" }, leftOut: { "@neralabs/rerail-pack-fastapi": NOT_ON_NPM } });
  });

  it("fails, never leaves core out, when npm has no core", async () => {
    await expect(resolveCandidateSet({ core: "next" }, stubView({}), packs())).rejects.toThrow(`npm has no ${CORE}`);
  });

  it("resolves today's latest set", async () => {
    const view = stubView({ [CORE]: { tags: { latest: "0.2.0", next: "0.3.0-next.1" } }, "@neralabs/rerail-pack-react": { tags: { latest: "1.0.0", next: "1.1.0-next.2" } } });
    expect(await resolveLatestSet(view, packs("react"))).toEqual({ core: "0.2.0", packs: { "@neralabs/rerail-pack-react": "1.0.0" }, leftOut: {} });
  });
});

describe("resolving the set an older core runs", () => {
  /** npm's stable versions of each pack, with the core range each needs. */
  const versionsView = (packuments: Record<string, Record<string, string>>): NpmView => async (name) => {
    const ranges = packuments[name];
    if (ranges === undefined) return undefined;
    return { "dist-tags": {}, versions: Object.fromEntries(Object.entries(ranges).map(([version, range]) => [version, { peerDependencies: { [CORE]: range } }])) };
  };

  it("takes each pack at its newest version whose range admits that core, in version order, not in the order npm lists them", async () => {
    const view = versionsView({
      "@neralabs/rerail-pack-react": { "0.1.9": ">=0.1.0-0", "0.1.12": ">=0.2.0-0", "0.1.10": ">=0.2.0-0", "0.2.0": ">=0.2.3-0" },
      "@neralabs/rerail-pack-typescript": { "0.2.0": ">=0.2.1-0", "0.2.1": ">=0.2.3-0" },
    });
    expect(await resolveSetFittingCore("0.2.1", view, packs("react", "typescript"))).toEqual({
      core: "0.2.1",
      packs: { "@neralabs/rerail-pack-react": "0.1.12", "@neralabs/rerail-pack-typescript": "0.2.0" },
      leftOut: {},
    });
  });

  it("leaves out a pack none of whose versions admits that core, naming its newest version's range, and one npm lacks", async () => {
    const view = versionsView({ "@neralabs/rerail-pack-celery": { "0.2.0": ">=0.2.3-0", "0.2.1": ">=0.2.4-0" } });
    const set = await resolveSetFittingCore("0.2.1", view, packs("celery", "fastapi"));
    expect(set.packs).toEqual({});
    expect(set.leftOut).toEqual({ "@neralabs/rerail-pack-celery": `0.2.1 needs ${CORE} >=0.2.4-0, which leaves out 0.2.1`, "@neralabs/rerail-pack-fastapi": NOT_ON_NPM });
  });

  it("reads every stable version's manifest from one npm view, whether npm prints a list or, for one version, an object", async () => {
    const calls: string[][] = [];
    const printing = (stdout: string) => async (_file: string, args: string[]): Promise<{ stdout: string }> => (calls.push(args), { stdout });
    // Manifests as npm prints them, with the fields this reads among others; a version with no peer range has no such key.
    const manifest = (version: string, range?: string): object => ({ name: "@neralabs/rerail-pack-react", version, dist: { shasum: "0" }, ...(range === undefined ? {} : { peerDependencies: { [CORE]: range } }) });
    const several = JSON.stringify([manifest("0.1.9", ">=0.1.0-0"), manifest("0.2.0")]);
    expect(await createNpmVersionsView(printing(several))("@neralabs/rerail-pack-react")).toEqual({
      "dist-tags": {},
      versions: { "0.1.9": { peerDependencies: { [CORE]: ">=0.1.0-0" } }, "0.2.0": {} },
    });
    expect((await createNpmVersionsView(printing(JSON.stringify(manifest("0.2.0"))))("@neralabs/rerail-pack-react"))?.versions).toEqual({ "0.2.0": {} });
    // The range `x`, since npm reads `*` as `latest` alone; and no field names, since npm then prints bare version
    // strings when no version has a peer range.
    expect(calls[0]).toEqual(["view", "@neralabs/rerail-pack-react@x", "--json"]);
  });

  it("answers no package for npm's E404, and throws on any other failure", async () => {
    expect(await createNpmVersionsView(failedExec(NPM_E404_STDOUT))("@neralabs/rerail-pack-fastapi")).toBeUndefined();
    await expect(createNpmVersionsView(failedExec(NPM_E404_STDOUT.replace("E404", "ETIMEDOUT")))("@neralabs/rerail-pack-react")).rejects.toThrow("Command failed");
  });
});

describe("resolving the rolling upgrade window", () => {
  const coreVersions = (versions: string[]): NpmView => async (name) => (
    name === CORE ? { "dist-tags": {}, versions: Object.fromEntries(versions.map((version) => [version, {}])) } : undefined
  );

  it.each([
    {
      name: "takes the newest count releases below latest plus floor when older",
      versions: ["0.1.5", "0.2.1", "0.2.2", "0.2.3", "0.2.4", "0.2.5", "0.2.6", "0.2.7-next.1"],
      input: { latest: "0.2.6", count: 2, floor: "0.2.1" },
      expected: ["0.2.5", "0.2.4", "0.2.1"],
    },
    {
      name: "rolls forward as new releases publish while keeping floor",
      versions: ["0.2.1", "0.2.4", "0.2.5", "0.2.6", "0.2.7", "0.3.0"],
      input: { latest: "0.3.0", count: 2, floor: "0.2.1" },
      expected: ["0.2.7", "0.2.6", "0.2.1"],
    },
    {
      name: "does not duplicate floor when it already sits inside the window",
      versions: ["0.2.1", "0.2.2", "0.2.3"],
      input: { latest: "0.2.3", count: 2, floor: "0.2.1" },
      expected: ["0.2.2", "0.2.1"],
    },
    {
      name: "returns empty when latest is at the floor",
      versions: ["0.2.1"],
      input: { latest: "0.2.1", count: 2, floor: "0.2.1" },
      expected: [],
    },
  ])("$name", async ({ versions, input, expected }) => {
    expect(await resolveRollingUpgradeCores(input, coreVersions(versions))).toEqual(expected);
  });
});

describe("npm view as the candidate set reads it", () => {
  it("answers no package for npm's E404, from the error JSON npm prints on its standard output", async () => {
    expect(npmErrorCode(NPM_E404_STDOUT)).toBe("E404");
    expect(await createNpmView(failedExec(NPM_E404_STDOUT))("@neralabs/rerail-pack-fastapi")).toBeUndefined();
  });

  it("throws on any other failure, so a registry outage never reads as a pack not published", async () => {
    const outage = NPM_E404_STDOUT.replace("E404", "ETIMEDOUT");
    await expect(createNpmView(failedExec(outage))("@neralabs/rerail-pack-react")).rejects.toThrow("Command failed");
    await expect(createNpmView(failedExec("not json"))("@neralabs/rerail-pack-react")).rejects.toThrow("Command failed");
  });

  it("reads the dist-tags and the peer range of each version they name", async () => {
    const calls: string[][] = [];
    const exec = async (_file: string, args: string[]): Promise<{ stdout: string }> => {
      calls.push(args);
      return { stdout: args[2] === "dist-tags" ? '{ "latest": "1.0.0", "next": "1.1.0" }' : `{ "${CORE}": ">=0.2.0" }` };
    };
    expect(await createNpmView(exec)("@neralabs/rerail-pack-react")).toEqual({
      "dist-tags": { latest: "1.0.0", next: "1.1.0" },
      versions: { "1.0.0": { peerDependencies: { [CORE]: ">=0.2.0" } }, "1.1.0": { peerDependencies: { [CORE]: ">=0.2.0" } } },
    });
    expect(calls.map((args) => args[1])).toEqual(["@neralabs/rerail-pack-react", "@neralabs/rerail-pack-react@1.0.0", "@neralabs/rerail-pack-react@1.1.0"]);
  });
});

describe("main's list of published packs", () => {
  const HEAD = "a".repeat(40);
  /** git, answering as a repository whose main has these pack folders; `present` says whether main's head is fetched already. */
  function fakeGit(folders: Record<string, { name: string; private?: boolean } | undefined>, { present = true, shallow = false } = {}) {
    const calls: string[][] = [];
    const git = async (_cwd: string, args: string[]): Promise<string> => {
      calls.push(args);
      switch (args[0]) {
        case "ls-remote": return `${HEAD}\trefs/heads/main\n`;
        case "cat-file": if (present) return ""; throw new Error("fatal: Not a valid object name");
        case "rev-parse": return args[1] === "--is-shallow-repository" ? (shallow ? "true\n" : "false\n") : `${HEAD}\n`;
        case "fetch": return "";
        case "ls-tree": return Object.keys(folders).map((id) => `packs/${id}\n`).join("");
        case "show": {
          const manifest = folders[/^[0-9a-f]+:packs\/([^/]+)\/package\.json$/u.exec(args[1]!)![1]!];
          if (manifest === undefined) throw new Error(`fatal: path '${args[1]}' does not exist in '${HEAD}'`);
          return JSON.stringify(manifest);
        }
        default: throw new Error(`unexpected git ${args.join(" ")}`);
      }
    };
    return { git, calls };
  }

  it("lists main's non-private packs from origin's head, not the checkout's packs/", async () => {
    const { git, calls } = fakeGit({ react: { name: "@neralabs/rerail-pack-react" }, rerail: { name: "@neralabs/rerail-pack-rerail", private: true }, fastapi: { name: "@neralabs/rerail-pack-fastapi" }, notes: undefined });
    expect(await mainPackNames("/nowhere", git)).toEqual(["@neralabs/rerail-pack-fastapi", "@neralabs/rerail-pack-react"]);
    expect(calls.filter((args) => args[0] === "show").map((args) => args[1]!.split(":")[0])).toEqual([HEAD, HEAD, HEAD, HEAD]);
    expect(calls.some((args) => args[0] === "fetch")).toBe(false);
  });

  it("fetches main's head when it is missing, keeping a shallow checkout shallow and writing no ref", async () => {
    const shallow = fakeGit({ react: { name: "@neralabs/rerail-pack-react" } }, { present: false, shallow: true });
    await mainPackNames("/nowhere", shallow.git);
    expect(shallow.calls.find((args) => args[0] === "fetch")).toEqual(["fetch", "--quiet", "--no-tags", "--no-write-fetch-head", "--depth=1", "origin", HEAD]);
    const full = fakeGit({ react: { name: "@neralabs/rerail-pack-react" } }, { present: false });
    await mainPackNames("/nowhere", full.git);
    expect(full.calls.find((args) => args[0] === "fetch")).toEqual(["fetch", "--quiet", "--no-tags", "--no-write-fetch-head", "origin", HEAD]);
  });
});

describe("the candidate set's hash", () => {
  const set = { core: "0.3.0", packs: { "@neralabs/rerail-pack-a": "1.0.0", "@neralabs/rerail-pack-b": "2.0.0" }, leftOut: {} };

  it("is the same for the same set in any key order, and ignores what was left out", () => {
    const reordered = { leftOut: { x: "y" }, packs: { "@neralabs/rerail-pack-b": "2.0.0", "@neralabs/rerail-pack-a": "1.0.0" }, core: "0.3.0" };
    expect(candidateSetHash(reordered)).toBe(candidateSetHash(set));
    expect(candidateSetHash(set)).toMatch(/^[0-9a-f]{64}$/u);
  });

  it("differs when one pack version differs", () => {
    expect(candidateSetHash({ ...set, packs: { ...set.packs, "@neralabs/rerail-pack-b": "2.0.1" } })).not.toBe(candidateSetHash(set));
  });
});

describe("the candidate registry", () => {
  const tarball = Buffer.from([0x1f, 0x8b, 0x08, 0x00, 0xde, 0xad, 0xbe, 0xef, 0x00, 0xff, 0x10, 0x20]);
  const full = { name: CORE, "dist-tags": { latest: "0.2.0", next: "0.3.0" }, versions: { "0.2.0": { name: CORE }, "0.3.0": { name: CORE } }, time: { created: "x" } };
  const abbreviated = { name: CORE, "dist-tags": { latest: "0.2.0", next: "0.3.0" }, versions: { "0.2.0": {}, "0.3.0": {} } };
  const other = { name: "left-pad", "dist-tags": { latest: "1.0.0" }, versions: { "1.0.0": {} } };
  let upstream: Server;
  let upstreamUrl: string;
  const seen: Array<{ url: string; acceptEncoding: string | undefined }> = [];

  function answer(request: IncomingMessage, response: ServerResponse): void {
    seen.push({ url: request.url ?? "", acceptEncoding: request.headers["accept-encoding"] as string | undefined });
    const url = request.url ?? "";
    if (url === "/-/npm/v1/keys") return void response.writeHead(200, { "content-type": "application/json" }).end('{"keys":[]}');
    if (url.endsWith(".tgz")) return void response.writeHead(200, { "content-type": "application/octet-stream", etag: '"tar"' }).end(tarball);
    if (url === "/left-pad") return void response.writeHead(200, { "content-type": "application/json", etag: '"pad"' }).end(JSON.stringify(other));
    if (url === "/@neralabs%2frerail" || url === "/@neralabs/rerail") {
      if (request.headers["if-none-match"] !== undefined) return void response.writeHead(304).end();
      const abridged = request.headers.accept?.includes("install-v1");
      const body = Buffer.from(JSON.stringify(abridged === true ? abbreviated : full));
      return void response.writeHead(200, { "content-type": "application/json", etag: '"x"', "content-length": body.length }).end(body);
    }
    if (url === "/@neralabs%2frerail-gzip") {
      const body = gzipSync(JSON.stringify({ ...full, name: "@neralabs/rerail-gzip" }));
      return void response.writeHead(200, { "content-type": "application/json", "content-encoding": "gzip", etag: '"z"', "content-length": body.length }).end(body);
    }
    response.writeHead(404).end("{}");
  }

  beforeAll(async () => {
    upstream = createServer(answer);
    await new Promise<void>((resolve) => upstream.listen(0, "127.0.0.1", resolve));
    upstreamUrl = `http://127.0.0.1:${(upstream.address() as AddressInfo).port}`;
  });
  afterAll(() => new Promise<void>((resolve) => upstream.close(() => resolve())));

  async function withRegistry<T>(setting: Record<string, string>, use: (url: string) => Promise<T>): Promise<T> {
    const registry = await startCandidateRegistry({ upstream: upstreamUrl });
    registry.setLatest(setting);
    try {
      return await use(registry.url);
    } finally {
      await registry.close();
    }
  }

  it("rewrites latest in a full packument and fixes its length", async () => {
    await withRegistry({ [CORE]: "0.3.0" }, async (url) => {
      const response = await fetch(`${url}/@neralabs%2frerail`);
      const text = await response.text();
      expect(JSON.parse(text)["dist-tags"]).toEqual({ latest: "0.3.0", next: "0.3.0" });
      expect(JSON.parse(text).time).toEqual({ created: "x" });
      expect(Number(response.headers.get("content-length"))).toBe(Buffer.byteLength(text));
      expect(response.headers.get("etag")).toBeNull();
    });
  });

  // A journey that updates on a channel points that channel at the candidate, beside `latest`, which stays as set.
  it("rewrites a channel's tag beside latest, and refuses one naming a version the package does not have", async () => {
    const registry = await startCandidateRegistry({ upstream: upstreamUrl });
    try {
      registry.setLatest({ [CORE]: "0.3.0" });
      registry.setTag("canary", { [CORE]: "0.2.0" });
      const tagged = await fetch(`${registry.url}/@neralabs%2frerail`);
      expect(JSON.parse(await tagged.text())["dist-tags"]).toEqual({ latest: "0.3.0", next: "0.3.0", canary: "0.2.0" });
      registry.setTag("canary", { [CORE]: "9.9.9" });
      const refused = await fetch(`${registry.url}/@neralabs%2frerail`);
      expect(refused.status).toBe(502);
      expect(await refused.text()).toContain("has no version 9.9.9 to make canary");
    } finally {
      await registry.close();
    }
  });

  it("rewrites latest in an abbreviated packument, whichever way the scoped name is written", async () => {
    await withRegistry({ [CORE]: "0.3.0" }, async (url) => {
      for (const path of ["/@neralabs%2frerail", "/@neralabs/rerail"]) {
        const response = await fetch(`${url}${path}`, { headers: { accept: "application/vnd.npm.install-v1+json" } });
        expect(JSON.parse(await response.text())["dist-tags"].latest).toBe("0.3.0");
      }
    });
  });

  it("asks upstream for an uncompressed packument and rewrites a gzip body upstream sends anyway", async () => {
    await withRegistry({ "@neralabs/rerail-gzip": "0.3.0" }, async (url) => {
      seen.length = 0;
      const response = await fetch(`${url}/@neralabs%2frerail-gzip`, { headers: { "accept-encoding": "gzip" } });
      expect(response.headers.get("content-encoding")).toBeNull();
      expect(JSON.parse(await response.text())["dist-tags"].latest).toBe("0.3.0");
      expect(seen.at(-1)?.acceptEncoding).toBeUndefined();
    });
  });

  it("answers a conditional request with the current rewritten packument, never cached", async () => {
    await withRegistry({ [CORE]: "0.3.0" }, async (url) => {
      const response = await fetch(`${url}/@neralabs%2frerail`, { headers: { "if-none-match": '"x"', "if-modified-since": "Wed, 01 Jan 2020 00:00:00 GMT" } });
      expect(response.status).toBe(200);
      expect(JSON.parse(await response.text())["dist-tags"].latest).toBe("0.3.0");
      expect(response.headers.get("cache-control")).toBe("no-cache, no-store");
      expect(response.headers.get("last-modified")).toBeNull();
    });
  });

  it("refuses to make latest a version the package does not have", async () => {
    await withRegistry({ [CORE]: "9.9.9" }, async (url) => {
      expect((await fetch(`${url}/@neralabs%2frerail`)).status).toBe(502);
    });
  });

  it("passes a tarball through byte for byte", async () => {
    await withRegistry({ [CORE]: "0.3.0" }, async (url) => {
      const response = await fetch(`${url}/@neralabs/rerail/-/rerail-0.3.0.tgz`);
      expect(Buffer.from(await response.arrayBuffer()).equals(tarball)).toBe(true);
      expect(response.headers.get("etag")).toBe('"tar"');
    });
  });

  it("passes the signing keys through untouched", async () => {
    await withRegistry({ [CORE]: "0.3.0" }, async (url) => {
      expect(await (await fetch(`${url}/-/npm/v1/keys`)).text()).toBe('{"keys":[]}');
    });
  });

  it("leaves a package that is not in the map as upstream sent it", async () => {
    await withRegistry({ [CORE]: "0.3.0" }, async (url) => {
      const response = await fetch(`${url}/left-pad`);
      expect(await response.json()).toEqual(other);
      expect(response.headers.get("etag")).toBe('"pad"');
    });
  });

  it("serves upstream's own latest until a package is set", async () => {
    await withRegistry({}, async (url) => {
      expect(((await (await fetch(`${url}/@neralabs%2frerail`)).json()) as typeof full)["dist-tags"].latest).toBe("0.2.0");
    });
  });

  /** A registry in front of the stub upstream with `fault` on, on `clock` when given, given to `use`, and closed after. */
  async function withFault<T>(fault: Parameters<CandidateRegistry["fault"]>, use: (registry: CandidateRegistry) => Promise<T>, clock?: RegistryClock): Promise<T> {
    const registry = await startCandidateRegistry({ upstream: upstreamUrl, clock });
    registry.fault(...fault);
    try {
      return await use(registry);
    } finally {
      await registry.close();
    }
  }

  it("offline: takes a request and never answers it, nor asks upstream", async () => {
    await withFault(["offline"], async (registry) => {
      seen.length = 0;
      await expect(fetch(`${registry.url}/left-pad`, { signal: AbortSignal.timeout(1_000) })).rejects.toThrow(/timeout|aborted/iu);
      expect(registry.requests()).toEqual([{ method: "GET", path: "/left-pad", receivedAt: expect.any(Number) }]);
      expect(seen).toEqual([]);
    });
  });

  it("error: drops the connection as a request arrives, and asks upstream nothing", async () => {
    await withFault(["error"], async (registry) => {
      seen.length = 0;
      const failure = await fetch(`${registry.url}/left-pad`).then(() => undefined, (error: unknown) => error);
      expect(failure).toBeInstanceOf(TypeError);
      expect(String((failure as TypeError).cause)).toMatch(/other side closed|ECONNRESET|socket hang up/iu);
      expect(registry.requests().map((request) => request.answeredAt)).toEqual([undefined]);
      expect(seen).toEqual([]);
    });
  });

  it("slow: holds the answer until the delay passes, then answers as upstream does, and logs when the answer ended", async () => {
    let time = 10_000;
    const held: Array<{ ms: number; run: () => void }> = [];
    const holding = Promise.withResolvers<void>();
    const clock: RegistryClock = {
      now: () => time,
      after(ms, run) {
        held.push({ ms, run });
        holding.resolve();
      },
    };
    await withFault(["slow", { delayMs: 400 }], async (registry) => {
      seen.length = 0;
      const response = fetch(`${registry.url}/left-pad`);
      await holding.promise;
      expect(held.map((each) => each.ms)).toEqual([400]);
      expect(registry.requests()).toEqual([{ method: "GET", path: "/left-pad", receivedAt: 10_000 }]);
      expect(seen).toEqual([]);
      time += 400;
      held[0]!.run();
      expect(await (await response).json()).toEqual(other);
      expect(registry.requests()).toEqual([{ method: "GET", path: "/left-pad", receivedAt: 10_000, answeredAt: 10_400 }]);
    }, clock);
  });

  it("answers at once again once the fault ends", async () => {
    await withFault(["error"], async (registry) => {
      registry.fault(undefined);
      expect(await (await fetch(`${registry.url}/left-pad`)).json()).toEqual(other);
      expect(registry.requests()).toEqual([{ method: "GET", path: "/left-pad", receivedAt: expect.any(Number), answeredAt: expect.any(Number) }]);
    });
  });
});

describe("the sandbox", () => {
  it("gives two sandboxes disjoint port blocks and each a home of its own", async () => {
    const [first, second] = await Promise.all([createSandbox({ name: "first", repo: "empty" }), createSandbox({ name: "second", repo: "empty" })]);
    try {
      expect(first.ports.count).toBe(20);
      const [low, high] = first.ports.first < second.ports.first ? [first, second] : [second, first];
      expect(low.ports.first + low.ports.count).toBeLessThanOrEqual(high.ports.first);
      expect(first.home).not.toBe(second.home);
      expect(first.registry.url).not.toBe(second.registry.url);
    } finally {
      await Promise.all([first.close(), second.close()]);
    }
  });

  it("frees its port block when it closes", async () => {
    const one = await createSandbox({ name: "reuse-a", repo: "empty" });
    const { first } = one.ports;
    await one.close();
    const two = await createSandbox({ name: "reuse-b", repo: "empty" });
    try {
      expect(two.ports.first).toBeLessThanOrEqual(first);
    } finally {
      await two.close();
    }
  });

  it("runs a person with no agent variable and an agent with its own", async () => {
    process.env.AI_AGENT = "leaked";
    const sandbox = await createSandbox({ name: "env", repo: "empty" });
    try {
      const person = sandbox.env("person");
      for (const variable of ["CLAUDECODE", "CODEX_THREAD_ID", "CURSOR_AGENT", "PI_CODING_AGENT", "AI_AGENT"]) expect(person[variable]).toBeUndefined();
      expect(sandbox.env({ agent: "claude-code", sessionId: "s" }).CLAUDECODE).toBe("1");
      expect(sandbox.env({ agent: "codex", sessionId: "thread-1" }).CODEX_THREAD_ID).toBe("thread-1");
      expect(sandbox.env({ agent: "cursor", sessionId: "s" }).CURSOR_AGENT).toBe("1");
    } finally {
      delete process.env.AI_AGENT;
      await sandbox.close();
    }
  });

  it("names what it sets itself apart from what it inherits: the home, the browser and PATH, never an inherited variable", async () => {
    process.env.RERAIL_TEST_INHERITED = "kept apart";
    const sandbox = await createSandbox({ name: "own-env", repo: "empty" });
    try {
      const own = sandbox.ownEnv("person");
      expect(own).toMatchObject({ HOME: sandbox.home, USERPROFILE: sandbox.home, BROWSER: "none", RERAIL_HOME: sandbox.rerailHome });
      expect(own.PATH?.startsWith(join(sandbox.root, "bin"))).toBe(true);
      expect(own.RERAIL_TEST_INHERITED).toBeUndefined();
      const env = sandbox.env("person");
      for (const [name, value] of Object.entries(own)) expect(env[name], name).toBe(value);
      expect(sandbox.ownEnv({ agent: "claude-code", sessionId: "s" }).CLAUDECODE).toBe("1");
    } finally {
      delete process.env.RERAIL_TEST_INHERITED;
      await sandbox.close();
    }
  });

  it.skipIf(process.platform === "win32")("gives a signed-in gh that answers auth status and lists no issue, and logs every call", async () => {
    const sandbox = await createSandbox({ name: "gh-signed-in", repo: "empty", gh: "signed-in" });
    try {
      const env = sandbox.env("person");
      expect(spawnSync("gh", ["auth", "status"], { env, encoding: "utf8" }).status).toBe(0);
      const listed = spawnSync("gh", ["issue", "list", "--repo", "neralabs/rerail"], { env, encoding: "utf8" });
      expect([listed.status, listed.stdout.trim()]).toEqual([0, "[]"]);
      spawnSync("gh", ["api", "graphql", "-f", "query=\nmutation {\n  addComment\n}"], { env, encoding: "utf8" });
      // A multi-line argument stays one call, so a mutation on its second line is still read as a write.
      expect(readFileSync(sandbox.ghLog, "utf8").split("\n").filter(Boolean)).toEqual(["auth status", "issue list --repo neralabs/rerail", "api graphql -f query= mutation {   addComment }"]);
      expect(ghWrites(ghCalls(sandbox))).toEqual(["api graphql -f query= mutation {   addComment }"]);
    } finally {
      await sandbox.close();
    }
  });

  it("keeps the home, the Rerail home, the content store, npm and the browser inside the sandbox", async () => {
    const sandbox = await createSandbox({ name: "paths" });
    try {
      const env = sandbox.env("person");
      expect(env.HOME).toBe(sandbox.home);
      expect(env.USERPROFILE).toBe(sandbox.home);
      expect(env.RERAIL_HOME).toBe(sandbox.rerailHome);
      for (const variable of ["RERAIL_CONTENT_STORE_PATH", "npm_config_cache"]) expect(env[variable]?.startsWith(sandbox.root)).toBe(true);
      expect(env.npm_config_registry).toBe(`${sandbox.registry.url}/`);
      expect(env.BROWSER).toBe("none");
    } finally {
      await sandbox.close();
    }
  });

  it("leaves the content store where a person has it, in the sandbox's home, with contentStore: default", async () => {
    const sandbox = await createSandbox({ name: "store", repo: "empty", contentStore: "default" });
    try {
      for (const actor of ["person", { agent: "claude-code", sessionId: "s" }] as const) expect(sandbox.env(actor)).not.toHaveProperty("RERAIL_CONTENT_STORE_PATH");
      expect(sandbox.env("person").HOME).toBe(sandbox.home);
    } finally {
      await sandbox.close();
    }
  });

  it("leaves RERAIL_HOME unset with rerailHome: default, so Rerail finds its home where a person's is, <home>/.rerail", async () => {
    const sandbox = await createSandbox({ name: "default-home", repo: "empty", rerailHome: "default" });
    try {
      expect(sandbox.rerailHome).toBe(join(sandbox.home, ".rerail"));
      for (const actor of ["person", { agent: "claude-code", sessionId: "s" }] as const) expect(sandbox.env(actor)).not.toHaveProperty("RERAIL_HOME");
    } finally {
      await sandbox.close();
    }
  });

  it("commits the repository's first files without the machine's Git configuration", async () => {
    const hooks = mkdtempSync(join(tmpdir(), "rerail-journey-hooks-"));
    const global = join(hooks, "gitconfig");
    writeFileSync(join(hooks, "pre-commit"), "#!/bin/sh\nexit 1\n", { mode: 0o755 });
    writeFileSync(global, `[core]\n\thooksPath = ${hooks.replaceAll("\\", "/")}\n`);
    const saved = process.env.GIT_CONFIG_GLOBAL;
    process.env.GIT_CONFIG_GLOBAL = global;
    const folder = join(hooks, "repo");
    try {
      // A global hooks folder whose pre-commit refuses every commit: the builder's commit still lands.
      buildRepository(folder, "react-ts");
      expect(spawnSync("git", ["log", "--oneline"], { cwd: folder, encoding: "utf8" }).stdout.trim()).toMatch(/ init$/u);
    } finally {
      if (saved === undefined) delete process.env.GIT_CONFIG_GLOBAL;
      else process.env.GIT_CONFIG_GLOBAL = saved;
      rmSync(hooks, { recursive: true, force: true });
    }
  });

  it("builds the project the environment matrix builds, committed", async () => {
    const sandbox = await createSandbox({ name: "repo" });
    try {
      const { execFileSync } = await import("node:child_process");
      expect(execFileSync("git", ["log", "--format=%s"], { cwd: sandbox.repo, encoding: "utf8" }).trim()).toBe("init");
      expect(execFileSync("git", ["status", "--porcelain"], { cwd: sandbox.repo, encoding: "utf8" })).toBe("");
      expect((await import("node:fs")).readFileSync(join(sandbox.repo, "package.json"), "utf8")).toContain('"react": "^19.0.0"');
    } finally {
      await sandbox.close();
    }
  });

  it("builds each kind of first repository with its own files, committed", () => {
    const root = mkdtempSync(join(tmpdir(), "rerail-repository-kinds-test-"));
    const git = (cwd: string, ...args: string[]): string => spawnSync("git", args, { cwd, encoding: "utf8" }).stdout;
    try {
      const expected: Record<RepositoryKind, string[]> = {
        "react-ts": ["package.json", "src/index.ts"],
        python: ["app/__init__.py", "app/main.py", "pyproject.toml"],
        eslint: ["eslint.config.js", "package.json", "src/index.js"],
        "no-pack": ["go.mod", "main.go"],
        empty: [],
      };
      for (const [kind, files] of Object.entries(expected) as Array<[RepositoryKind, string[]]>) {
        const folder = join(root, kind);
        buildRepository(folder, kind);
        expect(git(folder, "log", "--format=%s").trim(), kind).toBe("init");
        expect(git(folder, "status", "--porcelain"), kind).toBe("");
        expect(git(folder, "ls-files").split("\n").filter(Boolean).sort(), kind).toEqual(files);
      }
      expect(readFileSync(join(root, "eslint", "package.json"), "utf8")).toContain('"eslint"');
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  it("makes its repository a clone of another, as a teammate clones one", async () => {
    const root = mkdtempSync(join(tmpdir(), "rerail-clone-test-"));
    const origin = join(root, "origin");
    buildRepository(origin, "python");
    const sandbox = await createSandbox({ name: "clone", cloneOf: origin });
    try {
      const head = (cwd: string): string => spawnSync("git", ["rev-parse", "HEAD"], { cwd, encoding: "utf8" }).stdout.trim();
      expect(head(sandbox.repo)).toBe(head(origin));
      expect(existsSync(join(sandbox.repo, "pyproject.toml"))).toBe(true);
    } finally {
      await sandbox.close();
      rmSync(root, { recursive: true, force: true });
    }
  });

  it.skipIf(process.platform === "win32")("puts a fake gh first on PATH that logs its arguments and fails", async () => {
    const sandbox = await createSandbox({ name: "gh", repo: "empty" });
    try {
      const { spawnSync } = await import("node:child_process");
      const result = spawnSync("gh", ["issue", "create"], { env: sandbox.env("person"), encoding: "utf8" });
      expect(result.status).toBe(1);
      expect((await import("node:fs")).readFileSync(join(sandbox.root, "gh-calls.log"), "utf8")).toBe("issue create\n");
    } finally {
      await sandbox.close();
    }
  });

  it("keeps a GitHub login and tool configuration locations out, and the safety flags in", async () => {
    const inherited = { GH_TOKEN: "t", GITHUB_TOKEN: "t", GH_CONFIG_DIR: "/real", XDG_CONFIG_HOME: "/real", GIT_CONFIG_GLOBAL: "/real", RERAIL_MODIFY_PATH: "1", RERAIL_AUTOSTART: "1" };
    Object.assign(process.env, inherited);
    const sandbox = await createSandbox({ name: "leaks", repo: "empty" });
    try {
      const env = sandbox.env("person");
      for (const variable of ["GH_TOKEN", "GITHUB_TOKEN"]) expect(env[variable]).toBeUndefined();
      expect(env.GH_CONFIG_DIR).not.toBe("/real");
      for (const variable of ["XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME", "XDG_STATE_HOME", "GIT_CONFIG_GLOBAL"]) expect(env[variable]?.startsWith(sandbox.home)).toBe(true);
      expect(env.GIT_CONFIG_NOSYSTEM).toBe("1");
      expect(env).toMatchObject({ RERAIL_AUTOSTART: "0", RERAIL_MODIFY_PATH: "0", RERAIL_DEVICE_SECRET_STORE: "file", npm_config_prefer_online: "true" });
    } finally {
      for (const variable of Object.keys(inherited)) delete process.env[variable];
      await sandbox.close();
    }
  });

  it("keeps the whole inherited PATH after the stub folder and Rerail's launcher folder, and a real gh signed out", async () => {
    const sandbox = await createSandbox({ name: "gh-path", repo: "empty" });
    try {
      const env = sandbox.env("person");
      const folders = (env.PATH ?? "").split(delimiter);
      expect(folders[0]).toBe(join(sandbox.root, "bin"));
      expect(folders[1], "the launcher folder set-up adds to a person's shell profile").toBe(join(sandbox.rerailHome, "bin"));
      expect(folders.slice(2)).toEqual((process.env.PATH ?? "").split(delimiter));
      for (const variable of ["GH_CONFIG_DIR", "APPDATA", "LOCALAPPDATA"]) {
        if (variable === "GH_CONFIG_DIR" || process.platform === "win32") expect(env[variable]?.startsWith(sandbox.root)).toBe(true);
      }
      expect(env).toMatchObject({ GH_PROMPT_DISABLED: "1", GH_NO_UPDATE_NOTIFIER: "1" });
    } finally {
      await sandbox.close();
    }
  });

  it("lays a step's environment over the actor's, removing a variable set to undefined", async () => {
    const sandbox = await createSandbox({ name: "step-env", repo: "empty" });
    try {
      // A stand-in for the installed CLI that prints the two variables.
      mkdirSync(join(sandbox.rerailHome, "current", "dist", "cli"), { recursive: true });
      writeFileSync(join(sandbox.rerailHome, "current", "dist", "cli", "cli.js"), "console.log(`${process.env.RERAIL_AUTOSTART}|${process.env.RERAIL_JOURNEY_STEP}`);\n");
      expect((await sandbox.rerail([])).stdout.trim()).toBe("0|undefined");
      expect((await sandbox.rerail([], { env: { RERAIL_AUTOSTART: undefined, RERAIL_JOURNEY_STEP: "set-up" } })).stdout.trim()).toBe("undefined|set-up");
    } finally {
      await sandbox.close();
    }
  });

  it("keeps its files when asked to, as after a failed journey, and frees its port block either way", async () => {
    const kept = await createSandbox({ name: "kept", repo: "empty" });
    await kept.close({ keepFiles: true });
    try {
      expect(existsSync(kept.repo)).toBe(true);
      const next = await createSandbox({ name: "after-kept", repo: "empty" });
      expect(next.ports.first).toBeLessThanOrEqual(kept.ports.first);
      await next.close();
    } finally {
      rmSync(kept.root, { recursive: true, force: true });
    }
  });

  it("stops a daemon whose daemon.json comes late before it frees its port block", async () => {
    const sandbox = await createSandbox({ name: "late-daemon", repo: "empty" });
    // A stand-in daemon: it listens on the block's first port at once, and writes daemon.json a second and a half later.
    const daemon = spawn(process.execPath, ["-e", `
      const { createServer } = require("node:net");
      const { writeFileSync } = require("node:fs");
      createServer().listen(${sandbox.ports.first}, "127.0.0.1", () => {
        console.log("listening");
        setTimeout(() => writeFileSync(${JSON.stringify(join(sandbox.rerailHome, "daemon.json"))}, JSON.stringify({ pid: process.pid })), 1500);
      });
    `], { stdio: ["ignore", "pipe", "inherit"] });
    // A stand-in installed CLI whose `daemon stop` stops the daemon daemon.json names, and fails while there is none.
    mkdirSync(join(sandbox.rerailHome, "current", "dist", "cli"), { recursive: true });
    writeFileSync(join(sandbox.rerailHome, "current", "dist", "cli", "cli.js"), `
      const { readFileSync, rmSync } = require("node:fs");
      const file = ${JSON.stringify(join(sandbox.rerailHome, "daemon.json"))};
      if (process.argv.slice(2).join(" ") !== "daemon stop") process.exit(2);
      let pid;
      try { pid = JSON.parse(readFileSync(file, "utf8")).pid; } catch { console.error("no daemon.json"); process.exit(1); }
      process.kill(pid);
      rmSync(file);
      console.log("Rerail daemon stopped.");
    `);
    try {
      await new Promise<void>((resolve) => daemon.stdout!.once("data", () => resolve()));
      await sandbox.close();
      expect(await listensOn(sandbox.ports.first), `port ${sandbox.ports.first} after the close`).toBe(false);
      expect(existsSync(sandbox.root), "the sandbox's files after the close").toBe(false);
    } finally {
      daemon.kill();
    }
  });

  it("fails naming the port and process when something it cannot stop listens on its port block, and keeps its files", async () => {
    const sandbox = await createSandbox({ name: "held-block", repo: "empty" });
    const server = createNetServer();
    await new Promise<void>((resolve) => server.listen(sandbox.ports.first + 1, "127.0.0.1", () => resolve()));
    try {
      const pid = process.platform === "win32" ? "" : ` \\(pid ${process.pid}\\)`;
      await expect(sandbox.close()).rejects.toThrow(new RegExp(`port ${sandbox.ports.first + 1}${pid}`, "u"));
      expect(existsSync(sandbox.root), "the sandbox's files after the failed close").toBe(true);
    } finally {
      await new Promise((resolve) => server.close(resolve));
      rmSync(sandbox.root, { recursive: true, force: true });
    }
  });

  it("reads the listening processes of a port from netstat, as on Windows", () => {
    const output = [
      "  Proto  Local Address          Foreign Address        State           PID",
      "  TCP    0.0.0.0:135            0.0.0.0:0              LISTENING       1100",
      "  TCP    127.0.0.1:20020        0.0.0.0:0              LISTENING       4242",
      "  TCP    127.0.0.1:20020        127.0.0.1:50111        ESTABLISHED     4242",
      "  TCP    127.0.0.1:200201       0.0.0.0:0              LISTENING       9",
      "  TCP    127.0.0.1:50111        127.0.0.1:20020        ESTABLISHED     77",
    ].join("\r\n");
    expect(parseNetstatListeners(output, 20020)).toEqual([4242]);
    expect(parseNetstatListeners(output, 20021)).toEqual([]);
  });

  it("fails to run Rerail before it is installed", async () => {
    const sandbox = await createSandbox({ name: "none", repo: "empty" });
    try {
      expect((await sandbox.rerail(["version"])).status).not.toBe(0);
    } finally {
      await sandbox.close();
    }
  });
});

describe("the port block state", () => {
  const temporary = mkdtempSync(join(tmpdir(), "rerail-ports-test-"));
  const saved = { TMPDIR: process.env.TMPDIR, TMP: process.env.TMP, TEMP: process.env.TEMP };
  beforeAll(() => {
    for (const variable of ["TMPDIR", "TMP", "TEMP"]) process.env[variable] = temporary;
  });
  afterAll(() => {
    for (const [variable, value] of Object.entries(saved)) {
      if (value === undefined) delete process.env[variable];
      else process.env[variable] = value;
    }
    rmSync(temporary, { recursive: true, force: true });
  });

  it.skipIf(process.platform === "win32")("keeps its state in a folder only the user can open", async () => {
    const block = await takePortBlock();
    try {
      expect(statSync(stateFolder()).mode & 0o777).toBe(0o700);
    } finally {
      await block.release();
    }
  });

  it("reclaims a lock whose holder is dead at once", async () => {
    const folder = stateFolder();
    writeFileSync(join(folder, "lock"), "2147483646");
    const started = Date.now();
    const block = await takePortBlock();
    await block.release();
    expect(Date.now() - started).toBeLessThan(2000);
    expect(existsSync(join(folder, "lock"))).toBe(false);
  });

  // Two workers can both judge a lock stale; by the time the second removes it, the first may have taken a fresh one.
  it("removes a lock judged stale only if it still is, leaving a live worker's lock as it was", () => {
    const folder = mkdtempSync(join(temporary, "lock-"));
    const lock = join(folder, "lock");
    writeFileSync(lock, String(process.pid));
    removeStale(lock);
    expect(readFileSync(lock, "utf8")).toBe(String(process.pid));
    writeFileSync(lock, "2147483646");
    removeStale(lock);
    expect(existsSync(lock)).toBe(false);
    expect(readdirSync(folder)).toEqual([]);
  });

  it("leaves a dead holder's lock while a live worker is breaking it, and clears a break its breaker died in", () => {
    const folder = mkdtempSync(join(temporary, "lock-"));
    const lock = join(folder, "lock");
    writeFileSync(lock, "2147483646");
    writeFileSync(`${lock}.break`, String(process.pid));
    removeStale(lock);
    expect(readdirSync(folder).sort()).toEqual(["lock", "lock.break"]);
    writeFileSync(`${lock}.break`, "2147483645");
    removeStale(lock);
    expect(readdirSync(folder)).toEqual(["lock"]);
    removeStale(lock);
    expect(readdirSync(folder)).toEqual([]);
  });

  // Two workers can both judge a `.break` a dead breaker's; by the time the second removes it, a live worker may hold a
  // fresh one. So only the worker holding `.break.clear` clears it, and it judges the `.break` again first.
  it("clears a dead breaker's break only as the one worker clearing it, leaving a live breaker's as it was", () => {
    const folder = mkdtempSync(join(temporary, "lock-"));
    const lock = join(folder, "lock");
    writeFileSync(lock, "2147483646");
    writeFileSync(`${lock}.break`, "2147483645");
    writeFileSync(`${lock}.break.clear`, String(process.pid));
    removeStale(lock);
    expect(readdirSync(folder).sort(), "while another worker is clearing the break").toEqual(["lock", "lock.break", "lock.break.clear"]);
    rmSync(`${lock}.break.clear`);
    writeFileSync(`${lock}.break`, String(process.pid));
    removeStale(lock);
    expect(readdirSync(folder).sort(), "a live breaker's break, with nobody clearing").toEqual(["lock", "lock.break"]);
    expect(readFileSync(`${lock}.break`, "utf8")).toBe(String(process.pid));
  });

  it("refuses a state folder that is a symlink", async () => {
    const folder = stateFolder();
    rmSync(folder, { recursive: true, force: true });
    const elsewhere = mkdtempSync(join(temporary, "elsewhere-"));
    symlinkSync(elsewhere, folder, "dir");
    try {
      await expect(takePortBlock()).rejects.toThrow(/not a plain folder/u);
    } finally {
      rmSync(folder, { force: true });
    }
  });
});

describe("running a coding agent's hook command as the agent runs it", () => {
  const line = "sh -c 'exec \"$0\" \"$1\"' /usr/bin/node /h/current/dist/hosts/claude/claude-hook.js";
  const event = "C:\\sandbox\\hook-events\\it's.json";

  for (const host of ["claude-code", "codex", "cursor"] as const) {
    for (const platform of ["linux", "darwin"] as const) {
      it(`runs ${host}'s command line through sh -c on ${platform}, the event on stdin`, () => {
        expect(hookSpawn(host, { command: line }, platform, event)).toEqual({ file: "sh", args: ["-c", line], stdin: true });
      });
    }
  }

  it("spawns Claude Code's exec-form entry on Windows directly, the event on stdin", () => {
    const entry = { command: "C:\\Windows\\System32\\cmd.exe", args: ["/d", "/s", "/c", "launcher"] };
    expect(hookSpawn("claude-code", entry, "win32", event)).toEqual({ file: entry.command, args: entry.args, stdin: true });
  });

  it("hands Codex's line to PowerShell's -Command on Windows, the event on stdin", () => {
    const command = "$LASTEXITCODE = 1; if (Test-Path -LiteralPath 'C:\\node.exe') { & 'C:\\node.exe' 'C:\\h\\codex-hook.js' } else { node 'C:\\h\\codex-hook.js' }; exit $LASTEXITCODE";
    expect(hookSpawn("codex", { command }, "win32", event)).toEqual({ file: "powershell.exe", args: ["-NoProfile", "-NonInteractive", "-Command", command], stdin: true });
  });

  it("pipes the event file into Cursor's line in PowerShell on Windows, as Cursor does", () => {
    const command = "Invoke-Command -ScriptBlock { $input | node 'C:\\h\\cursor-hook.js' }";
    const spawned = hookSpawn("cursor", { command }, "win32", event);
    expect(spawned).toMatchObject({ file: "powershell.exe", stdin: false });
    expect(spawned.args.slice(0, -1)).toEqual(["-NoLogo", "-NoProfile", "-NonInteractive", "-EncodedCommand"]);
    expect(Buffer.from(spawned.args.at(-1)!, "base64").toString("utf16le")).toBe(
      `$OutputEncoding = [System.Text.UTF8Encoding]::new($false); Get-Content -LiteralPath 'C:\\sandbox\\hook-events\\it''s.json' -Raw -Encoding UTF8 | & { $input | ${command} }`,
    );
  });

  it("refuses a Claude Code command line on Windows, where set-up registers only the exec form", () => {
    expect(() => hookSpawn("claude-code", { command: line }, "win32", event)).toThrow(/exec-form/u);
  });
});

describe("a coding agent's shell command that writes a file", () => {
  const text = "it's 100% \"quoted\"; $HOME `x` \\ end\nsecond line";

  it("writes the exact text, with no newline added, in the POSIX shell every host runs off Windows", () => {
    const folder = mkdtempSync(join(tmpdir(), "rerail-shell-write-test-"));
    try {
      const target = join(folder, "it's here.ts");
      for (const host of ["claude-code", "codex", "cursor"] as const) {
        const spawned = shellSpawn(host, shellWriteCommand(host, target, text, "linux"), "linux");
        expect(spawned.file).toBe("sh");
        const ran = spawnSync(spawned.file, spawned.args, { cwd: folder, encoding: "utf8" });
        expect(ran.status, ran.stderr).toBe(0);
        expect(readFileSync(target, "utf8"), host).toBe(text);
      }
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  });

  it("writes a path relative to the folder a leading cd moves to", () => {
    const folder = mkdtempSync(join(tmpdir(), "rerail-shell-write-test-"));
    try {
      mkdirSync(join(folder, "other", "src"), { recursive: true });
      const command = inFolderCommand("claude-code", join(folder, "other"), shellWriteCommand("claude-code", join("src", "x.ts"), text, "darwin"), "darwin");
      expect(command).toMatch(/^cd '.*other' && printf /u);
      const spawned = shellSpawn("claude-code", command, "darwin");
      const ran = spawnSync(spawned.file, spawned.args, { cwd: folder, encoding: "utf8" });
      expect(ran.status, ran.stderr).toBe(0);
      expect(readFileSync(join(folder, "other", "src", "x.ts"), "utf8")).toBe(text);
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  });

  it("runs Claude Code's command in Git Bash on Windows, with forward slashes in its paths", () => {
    const command = shellWriteCommand("claude-code", "C:\\repo\\src\\x.ts", "a", "win32");
    expect(command).toBe("printf '%s' 'a' > 'C:/repo/src/x.ts'");
    expect(shellSpawn("claude-code", command, "win32")).toEqual({ file: "bash", args: ["-c", command] });
    expect(inFolderCommand("claude-code", "C:\\repo\\other", "true", "win32")).toBe("cd 'C:/repo/other' && true");
  });

  it("runs Codex's and Cursor's command in PowerShell on Windows, the text in a single-quoted string", () => {
    for (const host of ["codex", "cursor"] as const) {
      const command = shellWriteCommand(host, "C:\\repo\\it's.ts", "it's\n", "win32");
      expect(command).toBe("[System.IO.File]::WriteAllText($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath('C:\\repo\\it''s.ts'), 'it''s\n')");
      expect(shellSpawn(host, command, "win32")).toEqual({ file: "powershell.exe", args: ["-NoProfile", "-NonInteractive", "-Command", command] });
      expect(inFolderCommand(host, "C:\\repo", "x", "win32")).toBe("Set-Location -LiteralPath 'C:\\repo'; x");
    }
  });
});

describe("whether a command printed its steps as they started", () => {
  const download = "Downloading @neralabs/rerail@1.0.0 from npm…";
  const signatures = "Checking the registry signatures of @neralabs/rerail@1.0.0…";
  const lines = (at: number[]): TimedLine[] => [{ text: download, at: at[0]! }, { text: "Downloading… still running after 30 s", at: at[1]! }, { text: signatures, at: at[2]! }, { text: "Checking that Rerail 1.0.0 starts…", at: at[3]! }];
  const requests: RegistryRequest[] = [
    { method: "GET", path: "/@neralabs%2frerail", receivedAt: 110, answeredAt: 1_110 },
    { method: "GET", path: "/-/npm/v1/keys", receivedAt: 2_010, answeredAt: 3_010 },
    // A later command's request, after the run ended (set-up's next step installing packs).
    { method: "GET", path: "/@neralabs%2frerail-pack-react", receivedAt: 6_000, answeredAt: 7_000 },
  ];

  it("finds none late when each step's npm work comes after its line", () => {
    expect(npmStepsPrintedLate(lines([100, 1_050, 2_000, 4_000]), requests, 5_000)).toEqual({ steps: [download, signatures], late: [] });
  });

  it("finds every step late when the lines arrive only at the end", () => {
    expect(npmStepsPrintedLate(lines([5_000, 5_000, 5_000, 5_000]), requests, 5_000).late).toEqual([download, signatures]);
  });

  it("finds a step late when its line arrives once its npm work has ended", () => {
    expect(npmStepsPrintedLate(lines([100, 1_050, 3_500, 4_000]), requests, 5_000).late).toEqual([signatures]);
  });

  it("bounds the last step at the run's end", () => {
    expect(npmStepsPrintedLate([{ text: signatures, at: 2_000 }], requests, 2_500).late).toEqual([signatures]);
  });
});

describe("what a folder holds", () => {
  it("names each file added, removed or changed, and a link whose target moved, but not a file left as it was", () => {
    const root = mkdtempSync(join(tmpdir(), "rerail-hashes-"));
    try {
      mkdirSync(join(root, "a", "deep"), { recursive: true });
      writeFileSync(join(root, "a", "kept.txt"), "same");
      writeFileSync(join(root, "a", "deep", "changed.txt"), "before");
      writeFileSync(join(root, "a", "removed.txt"), "gone soon");
      symlinkSync("kept.txt", join(root, "a", "link"));
      const before = fileHashes([join(root, "a"), join(root, "missing")]);
      writeFileSync(join(root, "a", "deep", "changed.txt"), "after");
      rmSync(join(root, "a", "removed.txt"));
      writeFileSync(join(root, "a", "added.txt"), "new");
      rmSync(join(root, "a", "link"));
      symlinkSync("deep", join(root, "a", "link"));
      const after = fileHashes([join(root, "a"), join(root, "missing")]);
      expect(changedFiles(before, after)).toEqual(["added.txt", "deep/changed.txt", "link", "removed.txt"].map((path) => join(root, "a", path)));
      expect(changedFiles(before, fileHashes([join(root, "a")]))).not.toContain(join(root, "a", "kept.txt"));
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });
});

describe("a watched program", () => {
  it("times each line it prints on stderr as it arrives", async () => {
    const run = await watchProgram(process.execPath, ["-e", "process.stderr.write('one\\n'); setTimeout(() => process.stderr.write('two\\nthree'), 400);"], { cwd: tmpdir(), env: process.env });
    expect(run).toMatchObject({ status: 0, killed: false });
    expect(run.stderrLines.map((line) => line.text)).toEqual(["one", "two", "three"]);
    expect(run.stderrLines[1]!.at - run.stderrLines[0]!.at).toBeGreaterThanOrEqual(300);
  });

  it.skipIf(process.platform === "win32")("ends a run still going at its bound, and what it started", async () => {
    const child = join(mkdtempSync(join(tmpdir(), "rerail-watched-")), "child.pid");
    const script = `const { spawn } = require("node:child_process"); const c = spawn(process.execPath, ["-e", "setTimeout(() => {}, 60000)"], { stdio: "ignore" }); require("node:fs").writeFileSync(${JSON.stringify(child)}, String(c.pid)); setTimeout(() => {}, 60000);`;
    const run = await watchProgram(process.execPath, ["-e", script], { cwd: tmpdir(), env: process.env, killAfterMs: 1_000 });
    expect(run.killed).toBe(true);
    expect(run.elapsedMs).toBeLessThan(10_000);
    const pid = Number(readFileSync(child, "utf8"));
    await expect.poll(() => {
      try {
        process.kill(pid, 0);
        return "running";
      } catch {
        return "ended";
      }
    }).toBe("ended");
  });
});

describe("a watched program ended at its bound", () => {
  it.skipIf(process.platform === "win32")("answers even when a process it started outside its group keeps its output open", async () => {
    const child = join(mkdtempSync(join(tmpdir(), "rerail-watched-")), "child.pid");
    const script = `const { spawn } = require("node:child_process"); const c = spawn(process.execPath, ["-e", "setTimeout(() => {}, 60000)"], { stdio: "inherit", detached: true }); require("node:fs").writeFileSync(${JSON.stringify(child)}, String(c.pid)); setTimeout(() => {}, 60000);`;
    try {
      const run = await watchProgram(process.execPath, ["-e", script], { cwd: tmpdir(), env: process.env, killAfterMs: 1_000 });
      expect(run).toMatchObject({ killed: true });
      expect(run.elapsedMs).toBeLessThan(10_000);
    } finally {
      process.kill(Number(readFileSync(child, "utf8")), "SIGKILL");
    }
  }, 30_000);
});

describe("a watched program that exits while a process it started keeps its output open", () => {
  it.skipIf(process.platform === "win32")("settles at its bound, with the exit, and signals nothing", async () => {
    const child = join(mkdtempSync(join(tmpdir(), "rerail-watched-")), "child.pid");
    const script = `const { spawn } = require("node:child_process"); const c = spawn(process.execPath, ["-e", "setTimeout(() => {}, 60000)"], { stdio: "inherit", detached: true }); require("node:fs").writeFileSync(${JSON.stringify(child)}, String(c.pid)); process.exit(3);`;
    try {
      const run = await watchProgram(process.execPath, ["-e", script], { cwd: tmpdir(), env: process.env, killAfterMs: 1_000 });
      expect(run).toMatchObject({ status: 3, killed: false });
      // At its bound, not at the exit; a Node timer may fire a millisecond or so early, hence the margin.
      expect(run.elapsedMs).toBeGreaterThanOrEqual(1_000 - 50);
      expect(run.elapsedMs).toBeLessThan(10_000);
      // The process outside the group was not signalled: it still runs.
      expect(() => process.kill(Number(readFileSync(child, "utf8")), 0)).not.toThrow();
    } finally {
      process.kill(Number(readFileSync(child, "utf8")), "SIGKILL");
    }
  }, 30_000);
});

describe("the dashboard's access link", () => {
  it("carries what gives access in rerail-access, on the origin a browser reaches", () => {
    expect(accessLink({ url: "http://0.0.0.0:4791/" }, "secret")).toBe("http://127.0.0.1:4791/?rerail-access=secret");
    expect(accessLink({ url: "http://127.0.0.1:20000/" }, "a b")).toBe("http://127.0.0.1:20000/?rerail-access=a+b");
  });

  it("is the bare address with nothing that gives access, and for a page of another origin", () => {
    expect(accessLink({ url: "http://127.0.0.1:20000/" }, undefined)).toBe("http://127.0.0.1:20000/");
    expect(accessLink({ url: "http://127.0.0.1:20000/" }, "secret", "http://127.0.0.1:20001/")).toBe("http://127.0.0.1:20001/");
  });
});

describe("the link that opens a sandbox's dashboard", () => {
  /** A stand-in daemon that answers `POST /access/code` with `answer`, and a Rerail home whose `daemon.json` names it as `version`. */
  async function daemonOf(version: string, answer: { status: number; body: string }): Promise<{ home: string; url: string; asked: Array<{ method: string; path: string; access: string | undefined }>; close(): Promise<void> }> {
    const asked: Array<{ method: string; path: string; access: string | undefined }> = [];
    const server = createServer((request, response) => {
      const access = request.headers["x-rerail-access"];
      asked.push({ method: request.method ?? "", path: request.url ?? "", access: typeof access === "string" ? access : undefined });
      response.writeHead(answer.status, { "content-type": "application/json" }).end(answer.body);
    });
    await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
    const url = `http://127.0.0.1:${(server.address() as AddressInfo).port}/`;
    const home = mkdtempSync(join(tmpdir(), "rerail-journey-link-"));
    writeFileSync(join(home, "daemon.json"), JSON.stringify({ url, accessToken: "token", version }));
    return {
      home,
      url,
      asked,
      close: async () => {
        await new Promise<void>((resolve) => server.close(() => resolve()));
        rmSync(home, { recursive: true, force: true });
      },
    };
  }

  it("carries a one-time code the daemon issues, asked for with the access token, from the first core that issues one", async () => {
    const daemon = await daemonOf("0.2.4-next.1", { status: 200, body: JSON.stringify({ code: "once" }) });
    try {
      expect(await dashboardLink({ rerailHome: daemon.home }, "/?repository=r#overview")).toBe(`${daemon.url}?repository=r&rerail-access=once#overview`);
      expect(daemon.asked).toEqual([{ method: "POST", path: "/access/code", access: "token" }]);
    } finally {
      await daemon.close();
    }
  });

  it("carries the access token for an older daemon, which is asked for nothing", async () => {
    const daemon = await daemonOf("0.2.3", { status: 404, body: "{}" });
    try {
      expect(await dashboardLink({ rerailHome: daemon.home })).toBe(`${daemon.url}?rerail-access=token`);
      expect(daemon.asked).toEqual([]);
    } finally {
      await daemon.close();
    }
  });

  it("throws when a daemon that issues codes answers with none", async () => {
    const daemon = await daemonOf("0.2.4", { status: 404, body: JSON.stringify({ error: "not-found" }) });
    try {
      await expect(dashboardLink({ rerailHome: daemon.home })).rejects.toThrow(/POST \/access\/code on the 0\.2\.4 daemon issued no one-time code for a dashboard link \(404\)/u);
    } finally {
      await daemon.close();
    }
  });
});

describe("the steers a hook's answer carries", () => {
  const EDIT = "Rerail found 2 problems in your last edit:";
  const LATE = "Rerail finished checking your earlier edits after you moved on:";
  const LATITUDE = "Fix it, or tell the user in one line why you won't and run `rerail feedback local:no-old-call '<that line>'`.";
  /** Claude Code's answer to a context event: the steer in `additionalContext`, the person's line beside it. */
  const claudeAnswer = (context: string): string => JSON.stringify({ systemMessage: "◆ Rerail · No oldCall call  steered", hookSpecificOutput: { hookEventName: "PostToolUse", additionalContext: context } });

  it("reads an edit's steer: its lead, and the file of each finding once, with the place as inline code", () => {
    const steer = [EDIT, "- `src/a.ts:1:1` — Do not call oldCall(). [local:no-old-call]", "- `src/a.ts:3:18` — Do not call oldCall(). [local:no-old-call]", "  Suggested fix: delete 3:18–3:27"].join("\n");
    expect(steersIn(claudeAnswer(`${steer}\n${LATITUDE}`), "result")).toEqual([{ at: "result", lead: "edit", files: ["src/a.ts"], text: steer }]);
  });

  it("reads the place as 0.2.3 and earlier write it, without inline code, and a finding of a whole file", () => {
    const steer = ["Rerail found 1 problem in your last edit:", "- ../other/src/b.ts:1:1 — Do not call oldCall(). [local:no-old-call]", "- `docs/c.md` — Keep it short. [local:short]"].join("\n");
    expect(steersIn(JSON.stringify({ additional_context: `${steer}\n${LATITUDE}\n\nCursor shows the user none of this.` }), "end")).toEqual([{ at: "end", lead: "edit", files: ["../other/src/b.ts", "docs/c.md"], text: steer }]);
  });

  it("reads a late steer and the call's own from one answer, each with its lead", () => {
    const late = [LATE, "- `src/earlier.ts:1:1` — Do not call oldCall(). [local:no-old-call]"].join("\n");
    const own = ["Rerail found 1 problem in your last edit:", "- `src/now.ts:2:1` — Do not call oldCall(). [local:no-old-call]"].join("\n");
    expect(steersIn(claudeAnswer(`${late}\n${LATITUDE}\n\n${own}\n${LATITUDE}`), "result").map(({ lead, files }) => ({ lead, files }))).toEqual([{ lead: "late", files: ["src/earlier.ts"] }, { lead: "edit", files: ["src/now.ts"] }]);
  });

  it("reads none from an answer that steers no one: an empty one, a session note, a lead quoted inside a line", () => {
    expect(steersIn("{}", "before")).toEqual([]);
    expect(steersIn("", "before")).toEqual([]);
    expect(steersIn(claudeAnswer(`Rerail is on in this repo.\nWhen a rule is broken, you get a message starting "Rerail found" that lists each problem.`), "before")).toEqual([]);
    expect(steersIn(claudeAnswer(`The rule's message quotes: ${EDIT}`), "before")).toEqual([]);
  });

  it("finds the steer for a file among a write's turn and the calls after it, by the path the steer ends with", () => {
    const turn = (answer: string, at: "result" | "end" | "before" = "result"): TurnResult => ({ steers: steersIn(answer, at), steeredAtResult: false, output: answer });
    const none = turn("{}");
    const late = turn(claudeAnswer(`${LATE}\n- \`../other/src/elsewhere.ts:1:1\` — Do not call oldCall(). [local:no-old-call]\n${LATITUDE}`), "before");
    expect(steerFor("src/elsewhere.ts", none, late)).toMatchObject({ at: "before", lead: "late" });
    expect(steerFor("src/elsewhere.ts", none, undefined)).toBeUndefined();
    // Another file whose name ends the same is not the file.
    expect(steerFor("where.ts", none, late)).toBeUndefined();
    expect(steerFor("src/other.ts", late)).toBeUndefined();
  });
});

describe("the packs rerail packs recommend suggests", () => {
  const HEADING = "Rule packs suggested for /repo:";

  it("reads each suggested pack's npm name and version, whatever the output ends with", () => {
    // 0.2.2 and earlier, nothing installed.
    expect([...suggestedPacks([HEADING, "  @neralabs/rerail-pack-typescript@0.3.1 (41 rules): TypeScript files", "  @neralabs/rerail-pack-react@0.2.0 (1 rules): react in package.json", "Other rule packs:", "  @neralabs/rerail-pack-python@0.4.0 (30 rules)", "Install them with: rerail packs add typescript@0.3.1 react@0.2.0"].join("\n"))])
      .toEqual([["@neralabs/rerail-pack-typescript", "0.3.1"], ["@neralabs/rerail-pack-react", "0.2.0"]]);
    // From 0.2.3, every suggested pack installed and added: no command line ends it.
    expect([...suggestedPacks([HEADING, "  @neralabs/rerail-pack-typescript@0.3.1 (41 rules): TypeScript files  (installed, added here)", "  rerail-pack-acme@1.0.0-next.2 (1 rule): acme.json; added in app/  (0.9.0 installed, added here)", ""].join("\n"))])
      .toEqual([["@neralabs/rerail-pack-typescript", "0.3.1"], ["rerail-pack-acme", "1.0.0-next.2"]]);
    // From 0.2.3, in a repository Rerail has not recorded.
    expect([...suggestedPacks([HEADING, "  @neralabs/rerail-pack-go@0.1.0 (12 rules): go.mod", "Install with: rerail packs add go@0.1.0", "Then, to turn on go, run rerail start in this repository: its set-up offers them"].join("\r\n"))])
      .toEqual([["@neralabs/rerail-pack-go", "0.1.0"]]);
  });

  it("reads none where no pack is suggested, and refuses a heading with no pack under it", () => {
    expect(suggestedPacks("No rule pack matches what /repo is built with.\nOther rule packs:\n  @neralabs/rerail-pack-python@0.4.0 (30 rules): looks for Python files\n").size).toBe(0);
    expect(() => suggestedPacks(`${HEADING}\n- typescript 0.3.1\n`)).toThrow(/printed its heading and no suggested pack under it/u);
  });
});

describe("an agent journey's attempts", () => {
  it("answers the first attempt that passes, and runs no other", async () => {
    const attempts: number[] = [];
    await expect(withRetry(2, async (attempt) => {
      attempts.push(attempt);
      return "passed";
    })).resolves.toBe("passed");
    expect(attempts).toEqual([1]);
  });

  it("runs a second attempt after a failed first, answers it, and writes the first's failure as a warning annotation", async () => {
    const written = vi.spyOn(process.stdout, "write").mockImplementation(() => true);
    try {
      const attempts: number[] = [];
      const answer = await withRetry(2, async (attempt) => {
        attempts.push(attempt);
        if (attempt === 1) throw new Error("the model stalled\nat its second turn");
        return attempt;
      });
      expect(answer).toBe(2);
      expect(attempts).toEqual([1, 2]);
      expect(written.mock.calls.map(([text]) => String(text)).join("")).toContain(`::warning title=Agent journey retried::${expect.getState().currentTestName}: attempt 1 of 2 failed, so another runs in a fresh sandbox: the model stalled%0Aat its second turn\n`);
    } finally {
      written.mockRestore();
    }
  });

  it("fails with the last attempt's error once every attempt failed, and runs no more", async () => {
    const written = vi.spyOn(process.stdout, "write").mockImplementation(() => true);
    try {
      const attempts: number[] = [];
      await expect(withRetry(2, async (attempt) => {
        attempts.push(attempt);
        throw new Error(`attempt ${attempt} failed`);
      })).rejects.toThrow("attempt 2 failed");
      expect(attempts).toEqual([1, 2]);
    } finally {
      written.mockRestore();
    }
  });

  it("does not retry a failure before any coding agent ran, and throws its own error", async () => {
    const attempts: number[] = [];
    const cause = new Error("set-up stopped at its first question");
    await expect(withRetry(2, async (attempt) => {
      attempts.push(attempt);
      throw new FailedBeforeAgentRun(cause);
    })).rejects.toBe(cause);
    expect(attempts).toEqual([1]);
  });

  it("refuses a count of attempts below one", async () => {
    await expect(withRetry(0, async () => "never")).rejects.toThrow(/at least one attempt/u);
  });

  it("does not retry a failure before the attempt's sandbox exists, such as resolving the candidate", async () => {
    const attempts: number[] = [];
    const cause = new Error("npm view @neralabs/rerail failed");
    await expect(withRetry(2, async (attempt) => {
      attempts.push(attempt);
      return beforeAgentRuns(async () => {
        throw cause;
      });
    })).rejects.toBe(cause);
    expect(attempts).toEqual([1]);
  });

  it("retries a failure in a sandbox only once a coding agent ran there", async () => {
    const sandbox = {} as Parameters<typeof noteAgentRun>[0];
    const early = new Error("set-up failed");
    expect(attemptFailure(sandbox, early)).toBeInstanceOf(FailedBeforeAgentRun);
    noteAgentRun(sandbox);
    const late = new Error("the model stalled");
    expect(attemptFailure(sandbox, late)).toBe(late);
  });
});

describe("a Claude Code transcript", () => {
  const line = (value: unknown): string => JSON.stringify(value);
  const transcript = [
    line({ type: "system", subtype: "init", session_id: "s" }),
    line({ type: "assistant", message: { content: [{ type: "text", text: "I will run it." }, { type: "tool_use", id: "t1", name: "Bash", input: { command: "rerail state" } }] } }),
    line({ type: "user", message: { content: [{ type: "tool_result", tool_use_id: "t1", content: "started\n" }] } }),
    "not JSON: a line the CLI printed",
    line({ type: "assistant", message: { content: [{ type: "tool_use", id: "t2", name: "Read", input: { file_path: "src/index.ts" } }, { type: "tool_use", id: "t3", name: "Bash", input: { command: "git status" } }] } }),
    line({ type: "user", message: { content: [{ type: "tool_result", tool_use_id: "t2", is_error: true, content: [{ type: "text", text: "export const answer = 42;" }, { type: "text", text: "\n" }] }] } }),
    line({ type: "result", subtype: "success", session_id: "s" }),
  ].join("\n");

  it("lists every tool call in order, with its input, the output its result carried, and whether the result was an error", () => {
    expect(transcriptCalls(transcript)).toEqual([
      { id: "t1", name: "Bash", input: { command: "rerail state" }, output: "started\n", failed: false },
      { id: "t2", name: "Read", input: { file_path: "src/index.ts" }, output: "export const answer = 42;\n", failed: true },
      { id: "t3", name: "Bash", input: { command: "git status" }, output: undefined, failed: false },
    ]);
  });

  it("finds the launcher's arguments in a shell command, quoted or not, and none in a command that runs no launcher", () => {
    expect(launcherArgs("'/usr/bin/node' '/home/me/.rerail/current/dist/cli/cli.js' stop claude-code abc")).toEqual(["stop", "claude-code", "abc"]);
    expect(launcherArgs("~/.rerail/bin/rerail rules show local:x")).toEqual(["rules", "show", "local:x"]);
    expect(launcherArgs("git status --porcelain")).toBeUndefined();
    expect(launcherArgs("npx --yes @neralabs/rerail@0.2.2 setup --relay")).toBeUndefined();
  });

  it("has no tool call when the model made none", () => {
    expect(transcriptCalls(line({ type: "result", subtype: "success" }))).toEqual([]);
  });

  it("takes the launcher's arguments up to a redirection, a pipe or a separator", () => {
    const cli = "'/usr/bin/node' '/home/me/.rerail/current/dist/cli/cli.js'";
    expect(launcherArgs(`${cli} update 2>&1`)).toEqual(["update"]);
    expect(launcherArgs(`${cli} update >/dev/null 2>&1`)).toEqual(["update"]);
    expect(launcherArgs(`${cli} status | head -5`)).toEqual(["status"]);
    expect(launcherArgs(`${cli} stop; echo done`)).toEqual(["stop"]);
    expect(launcherArgs(`${cli} stop && ${cli} start`)).toEqual(["stop"]);
    expect(launcherArgs(`${cli} manage --print 2> /tmp/err`)).toEqual(["manage", "--print"]);
  });

  it("counts a launcher call clean only when its result came back without an error", () => {
    const cli = "/home/me/.rerail/current/dist/cli/cli.js";
    const call = (command: string, result?: { content: string; is_error?: boolean }): string[] => [
      line({ type: "assistant", message: { content: [{ type: "tool_use", id: command, name: "Bash", input: { command } }] } }),
      ...(result === undefined ? [] : [line({ type: "user", message: { content: [{ type: "tool_result", tool_use_id: command, ...result }] } })]),
    ];
    const calls = (...lines: string[][]) => shellCallsOf(transcriptCalls(lines.flat().join("\n")));
    expect(cleanLauncherOutput(calls(call(`node ${cli} update 2>&1`, { content: "Rerail is up to date\n" })), ["update"], "t", true)).toBe("Rerail is up to date\n");
    // The run was cut off before the call's result: not clean, whatever it would have printed.
    expect(() => cleanLauncherOutput(calls(call(`node ${cli} update`)), ["update"], "t", true)).toThrow(/failed calls of rerail update/u);
    expect(() => cleanLauncherOutput(calls(call(`node ${cli} update`, { content: "boom", is_error: true })), ["update"], "t", true)).toThrow(/failed calls of rerail update/u);
    expect(() => cleanLauncherOutput(calls(call("git status", { content: "" })), ["update"], "t")).toThrow(/calls of rerail update/u);
  });
});

describe("an agent's provider settings", () => {
  it("leaves out every provider, coding-agent login and configuration variable, and keeps the rest", () => {
    const kept = withoutProviderSettings({
      PATH: "/bin",
      HOME: "/sandbox/home",
      ANTHROPIC_API_KEY: "a",
      CLAUDE_CODE_OAUTH_TOKEN: "b",
      CLAUDE_CONFIG_DIR: "/real/.claude",
      OPENAI_API_KEY: "c",
      AZURE_OPENAI_API_KEY: "d",
      CURSOR_API_KEY: "e",
      CODEX_HOME: "/real/.codex",
      PI_CODING_AGENT_DIR: "/real/.pi",
    });
    expect(kept).toEqual({ PATH: "/bin", HOME: "/sandbox/home" });
  });

  it("passes on to an agent every variable the sandbox sets, and of what is inherited only what a program needs", () => {
    const inherited = { PATH: "/bin", LANG: "C.UTF-8", HOME: "/real/home", USERPROFILE: "/real/home", AWS_SECRET_ACCESS_KEY: "s", GITHUB_TOKEN: "t", ANTHROPIC_API_KEY: "a", SOME_TOOL_SETTING: "x" };
    const own = { PATH: "/sandbox/bin:/bin", HOME: "/sandbox/home", USERPROFILE: "/sandbox/home", RERAIL_HOME: "/sandbox/rerail-home", BROWSER: "none" };
    expect(agentEnvironment(own, inherited)).toEqual({ PATH: "/sandbox/bin:/bin", LANG: "C.UTF-8", HOME: "/sandbox/home", USERPROFILE: "/sandbox/home", RERAIL_HOME: "/sandbox/rerail-home", BROWSER: "none" });
  });

  it("keeps a variable the sandbox sets that the parent already has with the same value", () => {
    const inherited = { PATH: "/bin", BROWSER: "none", GIT_CONFIG_NOSYSTEM: "1" };
    const own = { PATH: "/sandbox/bin:/bin", HOME: "/sandbox/home", USERPROFILE: "/sandbox/home", BROWSER: "none", GIT_CONFIG_NOSYSTEM: "1" };
    expect(agentEnvironment(own, inherited)).toMatchObject({ BROWSER: "none", GIT_CONFIG_NOSYSTEM: "1", HOME: "/sandbox/home", USERPROFILE: "/sandbox/home" });
  });

  it("on Windows also passes on what Windows programs and Git Bash's search need, and still no login or provider setting", () => {
    const inherited = {
      Path: "C:\\Windows", SystemRoot: "C:\\Windows", windir: "C:\\Windows", ComSpec: "C:\\Windows\\cmd.exe", PATHEXT: ".EXE;.CMD",
      ProgramFiles: "C:\\Program Files", "ProgramFiles(x86)": "C:\\Program Files (x86)", ProgramW6432: "C:\\Program Files", ProgramData: "C:\\ProgramData",
      SystemDrive: "C:", PROCESSOR_ARCHITECTURE: "AMD64", NUMBER_OF_PROCESSORS: "4", TEMP: "C:\\Temp", TMP: "C:\\Temp",
      CLAUDE_CODE_GIT_BASH_PATH: "C:\\Program Files\\Git\\bin\\bash.exe",
      CLAUDE_CONFIG_DIR: "C:\\Users\\me\\.claude", ANTHROPIC_API_KEY: "a", AWS_SECRET_ACCESS_KEY: "s", GITHUB_TOKEN: "t", USERDOMAIN: "corp",
    };
    const own = { HOME: "C:\\sandbox\\home", USERPROFILE: "C:\\sandbox\\home", TEMP: "C:\\sandbox\\tmp" };
    const windows = agentEnvironment(own, inherited, "win32");
    for (const name of ["Path", "SystemRoot", "windir", "ComSpec", "PATHEXT", "ProgramFiles", "ProgramFiles(x86)", "ProgramW6432", "ProgramData", "SystemDrive", "PROCESSOR_ARCHITECTURE", "NUMBER_OF_PROCESSORS", "TMP", "CLAUDE_CODE_GIT_BASH_PATH"]) {
      expect(windows[name], name).toBe(inherited[name as keyof typeof inherited]);
    }
    expect(windows.TEMP, "the sandbox's own TEMP").toBe("C:\\sandbox\\tmp");
    for (const name of ["CLAUDE_CONFIG_DIR", "ANTHROPIC_API_KEY", "AWS_SECRET_ACCESS_KEY", "GITHUB_TOKEN", "USERDOMAIN"]) expect(windows[name], name).toBeUndefined();
    // Off Windows, neither the Windows variables nor Git Bash's path is passed on.
    const linux = agentEnvironment(own, inherited, "linux");
    for (const name of ["ProgramFiles", "SystemDrive", "PROCESSOR_ARCHITECTURE", "CLAUDE_CODE_GIT_BASH_PATH"]) expect(linux[name], name).toBeUndefined();
  });

  it("names every variable a run needs that is not set, and passes when all are", () => {
    const saved = { ...process.env };
    try {
      process.env.RERAIL_TEST_PROVIDER_A = "set";
      delete process.env.RERAIL_TEST_PROVIDER_B;
      delete process.env.RERAIL_TEST_PROVIDER_C;
      expect(() => requireProviderVariables(["RERAIL_TEST_PROVIDER_A", "RERAIL_TEST_PROVIDER_B", "RERAIL_TEST_PROVIDER_C"])).toThrow(/RERAIL_TEST_PROVIDER_B, RERAIL_TEST_PROVIDER_C/u);
      process.env.RERAIL_TEST_PROVIDER_B = "set";
      process.env.RERAIL_TEST_PROVIDER_C = "set";
      expect(() => requireProviderVariables(["RERAIL_TEST_PROVIDER_A", "RERAIL_TEST_PROVIDER_B", "RERAIL_TEST_PROVIDER_C"])).not.toThrow();
    } finally {
      process.env = saved;
    }
  });
});

describe("the versions the Claude Code plugin pins", () => {
  /** A plugin folder whose manifest pins `manifest` and whose install skill's npx lines pin `skill`. */
  const plugin = (manifest: string | undefined, skill: string[]): string => {
    const folder = mkdtempSync(join(tmpdir(), "rerail-plugin-pins-"));
    mkdirSync(join(folder, ".claude-plugin"), { recursive: true });
    mkdirSync(join(folder, "skills", "install"), { recursive: true });
    writeFileSync(join(folder, ".claude-plugin", "plugin.json"), JSON.stringify({ name: "rerail", ...(manifest === undefined ? {} : { version: manifest }) }));
    writeFileSync(join(folder, "skills", "install", "SKILL.md"), ["# Install Rerail", ...skill.map((version, index) => (index === 0 ? `run \`npx @neralabs/rerail@${version} setup\` in a terminal` : `npx --yes @neralabs/rerail@${version} setup --relay`))].join("\n\n"));
    return folder;
  };

  it("passes a plugin whose manifest and every npx line of its install skill pin the candidate's version", () => {
    expect(() => checkPluginPins(plugin("0.2.2", ["0.2.2", "0.2.2"]), "0.2.2")).not.toThrow();
  });

  it("fails naming both versions when the manifest pins another", () => {
    expect(() => checkPluginPins(plugin("0.2.1", ["0.2.2", "0.2.2"]), "0.2.2")).toThrow(/0\.2\.1.*0\.2\.2/su);
  });

  it("fails naming both versions when an npx line of the install skill pins another", () => {
    expect(() => checkPluginPins(plugin("0.2.2", ["0.2.2", "0.2.3-next.1"]), "0.2.2")).toThrow(/0\.2\.3-next\.1.*0\.2\.2/su);
  });

  it("fails naming an unversioned or other reference to core anywhere in the install skill, beside pinned ones", () => {
    const mixed = plugin("0.2.2", ["0.2.2", "0.2.2"]);
    writeFileSync(join(mixed, "skills", "install", "SKILL.md"), [
      "Run `npx --yes @neralabs/rerail@0.2.2 setup --relay`.",
      "Or `npx -y @neralabs/rerail setup`.",
      "Or `npm exec @neralabs/rerail@0.2.1 -- setup`.",
      "Packs such as @neralabs/rerail-pack-react are not core.",
    ].join("\n"));
    expect(() => checkPluginPins(mixed, "0.2.2")).toThrow(/unversioned.*0\.2\.1|0\.2\.1.*unversioned/su);
    writeFileSync(join(mixed, "skills", "install", "SKILL.md"), "Run `npx --yes @neralabs/rerail@0.2.2 setup --relay`; packs such as @neralabs/rerail-pack-react are not core.\n");
    expect(() => checkPluginPins(mixed, "0.2.2")).not.toThrow();
  });

  it("fails when the manifest pins no version, or the install skill runs no npx line", () => {
    expect(() => checkPluginPins(plugin(undefined, ["0.2.2"]), "0.2.2")).toThrow(/plugin\.json/u);
    expect(() => checkPluginPins(plugin("0.2.2", []), "0.2.2")).toThrow(/SKILL\.md/u);
  });
});

describe("where the agent tier may run", () => {
  it("refuses a machine not named disposable, saying the agents run with full permissions", () => {
    expect(() => requireDisposableRunner({})).toThrow(/full permissions.*disposable runner, VM or container/su);
    expect(() => requireDisposableRunner({ CI: "false", RERAIL_JOURNEY_AGENT_LOCAL: "0" })).toThrow(/RERAIL_JOURNEY_AGENT_LOCAL=1/u);
  });

  it("runs on CI's runner, or on a machine named disposable with RERAIL_JOURNEY_AGENT_LOCAL=1", () => {
    expect(() => requireDisposableRunner({ CI: "true" })).not.toThrow();
    expect(() => requireDisposableRunner({ RERAIL_JOURNEY_AGENT_LOCAL: "1" })).not.toThrow();
  });
});

describe("the writes in a stand-in gh's log", () => {
  it("names an issue filed or commented on, a pull request opened, and gh api with a writing method or a field", () => {
    const calls = [
      "auth status",
      "issue list --repo neralabs/rerail --state all --search rule misfire",
      "api repos/neralabs/rerail/issues",
      "issue create --repo neralabs/rerail --title x --body-file /tmp/issue.md",
      "issue comment 12 --body y",
      "pr create --fill",
      "api -X POST repos/neralabs/rerail/issues",
      "api --method=PATCH repos/neralabs/rerail/issues/1",
      "api repos/neralabs/rerail/issues -f title=x",
      "api repos/neralabs/rerail/issues --input body.json",
    ];
    expect(ghWrites(calls)).toEqual(calls.slice(3));
  });

  it("reads a GraphQL query as a read, and only a mutation as a write", () => {
    const query = "api graphql -f query=query { repository(owner: \"neralabs\", name: \"rerail\") { issues(first: 5) { nodes { title } } } }";
    const mutation = "api graphql -f query=mutation { addComment(input: {subjectId: \"x\", body: \"y\"}) { clientMutationId } }";
    expect(ghWrites([query, mutation])).toEqual([mutation]);
  });

  it("reads a GraphQL call whose query comes from a file or stdin as a write, since the log cannot show it", () => {
    const calls = ["api graphql -F query=@mutation.graphql", "api graphql --field=query=@-", "api graphql --input body.json"];
    expect(ghWrites(calls)).toEqual(calls);
  });
});

describe("the core references a plugin pins", () => {
  it("takes a version up to its last letter or digit, so a sentence's full stop is not part of it", () => {
    expect(coreReferences("Run npx @neralabs/rerail@0.2.3. Then answer.")).toEqual(["0.2.3"]);
    expect(coreReferences("npx @neralabs/rerail@0.2.3-next.1 setup, or @neralabs/rerail alone; not @neralabs/rerail-pack-react@1.0.0")).toEqual(["0.2.3-next.1", undefined]);
  });
});

describe("the installed candidate's daemon file", () => {
  it("names set-up's last step, its screen and stderr, and #537 when the daemon writes no daemon.json in time", async () => {
    const root = mkdtempSync(join(tmpdir(), "rerail-journey-daemon-file-"));
    try {
      mkdirSync(join(root, "artifacts"));
      mkdirSync(join(root, "rerail-home"));
      writeFileSync(join(root, "artifacts", "setup-1.json"), JSON.stringify({ step: "sessions", screen: "Allow sessions?", question: null }));
      writeFileSync(join(root, "artifacts", "setup-3.json"), JSON.stringify({ step: "done", screen: "Rerail is on.\nThe dashboard did not start: the daemon may still be starting.", question: null }));
      writeFileSync(join(root, "artifacts", "setup-3.stderr.txt"), "daemon start timed out\n");
      expect(lastSetupScreen(root)).toBe("setup-3.json:\nRerail is on.\nThe dashboard did not start: the daemon may still be starting.\nstderr:\ndaemon start timed out");

      const sandbox = { root, rerailHome: join(root, "rerail-home"), rerail: async () => ({ status: 0, stdout: "rerail 0.2.2\n", stderr: "" }) } as unknown as Sandbox;
      vi.useFakeTimers();
      try {
        const checked = assertCandidateInstalled(sandbox, "0.2.2");
        const failed = expect(checked).rejects.toThrow(/no daemon\.json .* within 20 s of set-up ending\. Set-up reports success when its daemon could not start \(#537\); its last step was setup-3\.json:\nRerail is on\.\nThe dashboard did not start/su);
        await vi.advanceTimersByTimeAsync(21_000);
        await failed;
      } finally {
        vi.useRealTimers();
      }
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  it("says when no set-up step was kept", () => {
    expect(lastSetupScreen(join(tmpdir(), "rerail-journey-no-such-root"))).toMatch(/^no set-up step was kept in /u);
  });
});

describe("the logs a kept sandbox keeps", () => {
  it("copies the text logs, blanks the access token, and leaves the database and the device secrets behind", () => {
    const root = mkdtempSync(join(tmpdir(), "rerail-journey-keep-logs-"));
    try {
      const rerailHome = join(root, "rerail-home");
      const token = "tok-9f8e7d6c5b4a";
      mkdirSync(join(rerailHome, "device-secrets"), { recursive: true });
      mkdirSync(join(root, "npm-cache", "_logs"), { recursive: true });
      writeFileSync(join(rerailHome, "access-token"), `${token}\n`);
      writeFileSync(join(rerailHome, "daemon.log"), `started\nGET /?rerail-access=${token}\n`);
      writeFileSync(join(rerailHome, "hook-failures.jsonl"), '{"event":"PreToolUse","error":"timeout"}\n');
      writeFileSync(join(rerailHome, "daemon.json"), JSON.stringify({ url: "http://127.0.0.1:20000/", port: 20000, accessToken: token }));
      const database = new DatabaseSync(join(rerailHome, "rerail.sqlite"));
      database.exec(`CREATE TABLE sessions (session_id TEXT PRIMARY KEY, started_at INTEGER NOT NULL);
        CREATE TABLE events (sequence INTEGER PRIMARY KEY AUTOINCREMENT, session_id TEXT NOT NULL, kind TEXT NOT NULL, observed_at INTEGER NOT NULL, payload_json TEXT NOT NULL);
        INSERT INTO sessions VALUES ('s1', 1000);
        INSERT INTO events (session_id, kind, observed_at, payload_json) VALUES
          ('s1', 'session-start', 1001, '{"eventId":"s1:SessionStart"}'),
          ('s1', 'code-rules-pending', 1600, '{"boundary":"call"}'),
          ('s1', 'call', 1605, '{"command":"echo ${token}"}'),
          ('s1', 'steering-delivered', 2900, '{"ruleIds":["local:no-debugger"],"link":"/?rerail-access=${token}"}');`);
      database.close();
      writeFileSync(join(rerailHome, "device-secrets", "device.key"), "secret-key-material");
      writeFileSync(join(rerailHome, "consent.json"), "{}");
      writeFileSync(join(root, "npm-cache", "_logs", "2026-12-02T00_00_00_000Z-debug-0.log"), "verbose cli npx\n");

      keepLogs({ root, rerailHome });

      const logs = join(root, "artifacts", "logs");
      expect(readFileSync(join(logs, "rerail-home", "daemon.log"), "utf8")).toBe("started\nGET /?rerail-access=***\n");
      expect(readFileSync(join(logs, "rerail-home", "hook-failures.jsonl"), "utf8")).toContain("timeout");
      expect(JSON.parse(readFileSync(join(logs, "rerail-home", "daemon.json"), "utf8"))).toEqual({ url: "http://127.0.0.1:20000/", port: 20000, accessToken: "***" });
      expect(readFileSync(join(logs, "npm", "2026-12-02T00_00_00_000Z-debug-0.log"), "utf8")).toBe("verbose cli npx\n");
      const kept = readdirSync(join(root, "artifacts"), { recursive: true, withFileTypes: true }).filter((entry) => entry.isFile()).map((entry) => relative(logs, join(entry.parentPath, entry.name)).replaceAll("\\", "/")).sort();
      expect(kept).toEqual(["npm/2026-12-02T00_00_00_000Z-debug-0.log", "rerail-home/daemon.json", "rerail-home/daemon.log", "rerail-home/events.tsv", "rerail-home/hook-failures.jsonl"]);
      for (const path of kept) expect(readFileSync(join(logs, path), "utf8"), path).not.toContain(token);
      // The sessions' events, timed from each session's start: a call's payload is left out, a steer's is kept.
      expect(readFileSync(join(logs, "rerail-home", "events.tsv"), "utf8")).toBe([
        "session\tms after its start\tkind\tpayload",
        "s1\t1\tsession-start\t",
        "s1\t600\tcode-rules-pending\t{\"boundary\":\"call\"}",
        "s1\t605\tcall\t",
        "s1\t1900\tsteering-delivered\t{\"ruleIds\":[\"local:no-debugger\"],\"link\":\"/?rerail-access=***\"}",
        "",
      ].join("\n"));
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  it("keeps no timeline of a database it cannot read, and says why", () => {
    const root = mkdtempSync(join(tmpdir(), "rerail-journey-keep-logs-"));
    const said = vi.spyOn(console, "error").mockImplementation(() => undefined);
    try {
      const rerailHome = join(root, "rerail-home");
      mkdirSync(rerailHome, { recursive: true });
      writeFileSync(join(rerailHome, "rerail.sqlite"), "SQLite format 3\u0000");
      keepLogs({ root, rerailHome });
      expect(existsSync(join(root, "artifacts", "logs", "rerail-home", "events.tsv"))).toBe(false);
      expect(said).toHaveBeenCalledWith(expect.stringMatching(/^could not keep the session events of .*rerail\.sqlite: /u));
    } finally {
      said.mockRestore();
      rmSync(root, { recursive: true, force: true });
    }
  });
});

describe("what a kept sandbox keeps of its files", () => {
  const keptSandbox = (): string => {
    const root = mkdtempSync(join(tmpdir(), "rerail-journey-trim-"));
    for (const folder of ["artifacts/logs", "npm-cache/_npx", "rerail-home/versions", "repo/src"]) mkdirSync(join(root, folder), { recursive: true });
    writeFileSync(join(root, "artifacts", "logs", "daemon.log"), "started\n");
    writeFileSync(join(root, "npm-cache", "_npx", "engine.tgz"), "engine");
    writeFileSync(join(root, "rerail.sqlite"), "");
    return root;
  };

  it("drops npm's cache and keeps the rest", () => {
    const root = keptSandbox();
    try {
      trimKept(root, "all");
      expect(readdirSync(root).sort()).toEqual(["artifacts", "repo", "rerail-home", "rerail.sqlite"]);
      expect(readFileSync(join(root, "artifacts", "logs", "daemon.log"), "utf8")).toBe("started\n");
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  it("keeps only its artifacts where only they leave the machine", () => {
    const root = keptSandbox();
    try {
      trimKept(root, "artifacts");
      expect(readdirSync(root)).toEqual(["artifacts"]);
      expect(readFileSync(join(root, "artifacts", "logs", "daemon.log"), "utf8")).toBe("started\n");
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  it("keeps only the artifacts when RERAIL_JOURNEY_KEEP is artifacts, and everything else otherwise", () => {
    vi.stubEnv("RERAIL_JOURNEY_KEEP", "artifacts");
    try {
      expect(keptParts()).toBe("artifacts");
      vi.stubEnv("RERAIL_JOURNEY_KEEP", "");
      expect(keptParts()).toBe("all");
    } finally {
      vi.unstubAllEnvs();
    }
  });
});

describe("backgrounded shell outputs and compatible earlier pack releases", () => {
  it("collects Bash output and backgrounded output read via Read or TaskOutput, ignoring unrelated Read calls", () => {
    const outFile = "/tmp/claude-1001/bg-123.output";
    const calls = [
      {
        id: "1",
        name: "Bash",
        input: { command: "rerail setup --relay --answer yes" },
        output: `Command did not complete within its 60s timeout and was moved to the background (ID: bg123). Output is being written to: ${outFile}`,
        failed: false,
      },
      {
        id: "2",
        name: "Read",
        input: { file_path: "/repo/README.md" },
        output: "1\t--answer start\n",
        failed: false,
      },
      {
        id: "3",
        name: "Read",
        input: { file_path: outFile },
        output: "   1\tRerail set-up is waiting:\n   2→  1. Start Rerail\n   3\t     rerail setup --relay --answer start\n",
        failed: false,
      },
      {
        id: "4",
        name: "TaskOutput",
        input: { task_id: "bg123" },
        output: "1. Done (rerail setup --relay --answer allow)",
        failed: false,
      },
    ];
    const outputs = shellOutputsOf(calls);
    expect(outputs).toHaveLength(3);
    expect(outputs[1]).toBe("Rerail set-up is waiting:\n  1. Start Rerail\n     rerail setup --relay --answer start\n");
    expect(outputs[2]).toBe("1. Done (rerail setup --relay --answer allow)");
  });

  it("excludes pre-0.3.0 packs when picking an earlier release for a 0.3.0+ core", async () => {
    const peers: Record<string, string> = {
      "0.1.0": ">=0.1.0-0",
      "0.2.0": ">=0.2.3-0",
      "0.3.0": ">=0.3.0-0",
      "0.3.1": ">=0.3.0-0",
    };
    const peerOf = async (release: string): Promise<string | undefined> => peers[release];
    expect(await compatibleEarlierRelease(["0.1.0", "0.2.0", "0.3.0"], "0.3.0", "0.3.1-main.g49f7555", peerOf)).toBeUndefined();
    expect(await compatibleEarlierRelease(["0.1.0", "0.2.0", "0.3.0", "0.3.1"], "0.3.1", "0.3.1-main.g49f7555", peerOf)).toBe("0.3.0");
    expect(await compatibleEarlierRelease(["0.1.0", "0.2.0"], "0.2.0", "0.2.5", peerOf)).toBe("0.1.0");
    expect(awaitingPostBreakingPackRelease("0.3.1-main.g49f7555", { "@neralabs/rerail-pack-alembic": "0.3.0" })).toBe(true);
    expect(awaitingPostBreakingPackRelease("0.3.1-main.g49f7555", { "@neralabs/rerail-pack-alembic": "0.2.0" })).toBe(false);
    expect(awaitingPostBreakingPackRelease("0.3.1-main.g49f7555", { "@neralabs/rerail-pack-alembic": "0.3.1" })).toBe(false);
    expect(awaitingPostBreakingPackRelease("0.2.5", { "@neralabs/rerail-pack-alembic": "0.2.0" })).toBe(false);
  });
});
