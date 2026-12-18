import { execFileSync } from "node:child_process";
import { createHash, createPublicKey, verify } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer, type IncomingMessage, type Server, type ServerResponse } from "node:http";
import type { AddressInfo } from "node:net";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { buildEnvironment, journeyRun } from "./run.js";
import { startCandidateRegistry } from "./support/registry/candidate-registry.js";
import { builtPlugin, publishedPlugin, CLAUDE_PLUGIN_PATH, coreReferences } from "./support/claude-code.js";
import { indexBuild, readBuild, tarballPath, withBuildKey, withBuildVersion, type LocalBuild } from "./support/registry/local-build.js";

const CORE = "@neralabs/rerail";
const ENGINE = "@neralabs/rerail-engine-linux-x64-gnu";
const BUILT = "0.2.5-main.g7c883c3";

const scratch = mkdtempSync(join(tmpdir(), "journeys-local-build-"));
afterAll(() => rmSync(scratch, { recursive: true, force: true }));

/** Packs `files` (by path inside the package) as npm pack lays a tarball out, into `folder`/`name`. */
function pack(folder: string, name: string, files: Record<string, string>): void {
  const staging = mkdtempSync(join(scratch, "staging-"));
  for (const [file, text] of Object.entries(files)) {
    mkdirSync(join(staging, "package"), { recursive: true });
    writeFileSync(join(staging, "package", file), text);
  }
  mkdirSync(folder, { recursive: true });
  // The archive's bare name, from its folder: GNU tar on Windows reads the `C:` of an absolute path as a host.
  execFileSync("tar", ["-czf", name, "-C", staging, "package"], { cwd: folder });
}

/** A build as package.yml uploads it: core's tarball, which ships a shrinkwrap, and one engine package's. */
function packedBuild(): string {
  const folder = mkdtempSync(join(scratch, "build-"));
  pack(folder, "neralabs-rerail-0.2.5-main.g7c883c3.tgz", { "package.json": JSON.stringify({ name: CORE, version: BUILT, bin: { rerail: "dist/cli/cli.js" } }), "npm-shrinkwrap.json": "{}" });
  pack(folder, "neralabs-rerail-engine-linux-x64-gnu-0.2.5-main.g7c883c3.tgz", { "package.json": JSON.stringify({ name: ENGINE, version: BUILT, scripts: { postinstall: "true" } }) });
  writeFileSync(join(folder, "engine-packages.json"), "{}");
  return folder;
}

const dist = (manifest: Record<string, unknown>): { integrity: string; shasum: string; tarball: string; signatures: Array<{ keyid: string; sig: string }> } => manifest.dist as never;

describe("a local build's index", () => {
  const folder = packedBuild();
  const build = indexBuild(folder);
  const core = build.packages.find((each) => each.name === CORE)!;
  const engine = build.packages.find((each) => each.name === ENGINE)!;

  it("holds each tarball as a registry holds a published version, and names core's version as the build's", () => {
    expect(build.core).toBe(BUILT);
    expect(build.packages.map((each) => each.name).sort()).toEqual([CORE, ENGINE]);
    const bytes = readFileSync(core.file);
    expect(core.size).toBe(bytes.length);
    expect(core.manifest).toMatchObject({ name: CORE, version: BUILT, _id: `${CORE}@${BUILT}`, bin: { rerail: "dist/cli/cli.js" } });
    expect(dist(core.manifest).integrity).toBe(`sha512-${createHash("sha512").update(bytes).digest("base64")}`);
    expect(dist(core.manifest).shasum).toBe(createHash("sha1").update(bytes).digest("hex"));
    expect(dist(core.manifest).tarball).toBe(`https://registry.npmjs.org/${CORE}/-/rerail-${BUILT}.tgz`);
    expect(tarballPath(core)).toBe(`/${CORE}/-/rerail-${BUILT}.tgz`);
    expect(tarballPath(engine)).toBe(`/${ENGINE}/-/rerail-engine-linux-x64-gnu-${BUILT}.tgz`);
  });

  it("marks what npm reads before it fetches a tarball: a shrinkwrap, and install scripts", () => {
    expect(core.manifest).toMatchObject({ _hasShrinkwrap: true });
    expect(core.manifest).not.toHaveProperty("hasInstallScript");
    expect(engine.manifest).toMatchObject({ hasInstallScript: true });
    expect(engine.manifest).not.toHaveProperty("_hasShrinkwrap");
  });

  // A failure of tar's read as "no such file" would leave a version without its shrinkwrap mark, and npm would then
  // install it unlike a published one, with no error.
  it("refuses a tarball tar cannot read, and one that packs no package.json", () => {
    const unreadable = packedBuild();
    writeFileSync(join(unreadable, "neralabs-rerail-engine-darwin-arm64-0.2.5-main.g7c883c3.tgz"), "not a tarball");
    expect(() => indexBuild(unreadable)).toThrow(/neralabs-rerail-engine-darwin-arm64-0\.2\.5-main\.g7c883c3\.tgz could not be read as a tarball: /u);
    const other = packedBuild();
    pack(other, "other-1.0.0.tgz", { "README.md": "no package.json here" });
    expect(() => indexBuild(other)).toThrow(/other-1\.0\.0\.tgz holds no package\/package\.json: it is not a tarball npm pack wrote/u);
  });

  it("signs each version with its key, as npm audit signatures verifies a registry's signature", () => {
    const key = createPublicKey({ key: Buffer.from(build.key.key, "base64"), format: "der", type: "spki" });
    for (const each of build.packages) {
      const [signature] = dist(each.manifest).signatures;
      expect(signature?.keyid).toBe(build.key.keyid);
      const signed = Buffer.from(`${each.name}@${each.version}:${dist(each.manifest).integrity}`);
      expect(verify("sha256", signed, key, Buffer.from(signature!.sig, "base64")), each.name).toBe(true);
    }
    expect(build.key).toMatchObject({ keytype: "ecdsa-sha2-nistp256", scheme: "ecdsa-sha2-nistp256", expires: null });
  });

  it("refuses a folder with no tarball of core", () => {
    const engines = mkdtempSync(join(scratch, "engines-"));
    pack(engines, "engine.tgz", { "package.json": JSON.stringify({ name: ENGINE, version: BUILT }) });
    expect(() => indexBuild(engines)).toThrow(/holds no tarball of @neralabs\/rerail/u);
  });

  it("adds the version to a packument under next, and starts one for a package npm has none of", () => {
    const published = { name: CORE, "dist-tags": { latest: "0.2.4", next: "0.2.4" }, versions: { "0.2.4": { name: CORE } }, time: { "0.2.4": "then" } };
    expect(withBuildVersion(published, core, "now")).toEqual({
      name: CORE,
      "dist-tags": { latest: "0.2.4", next: BUILT },
      versions: { "0.2.4": { name: CORE }, [BUILT]: core.manifest },
      time: { "0.2.4": "then", [BUILT]: "now", modified: "now" },
    });
    expect(withBuildVersion(undefined, engine, "now")).toEqual({ _id: ENGINE, name: ENGINE, "dist-tags": { next: BUILT }, versions: { [BUILT]: engine.manifest } });
  });

  it("adds its key to the keys a registry lists", () => {
    expect(withBuildKey({ keys: [{ keyid: "npm" }] }, build.key).keys).toEqual([{ keyid: "npm" }, build.key]);
    expect(withBuildKey(undefined, build.key).keys).toEqual([build.key]);
  });
});

describe("npm run journeys -- --build", () => {
  it("names the folder of the build, in either spelling, and leaves the rest for vitest", () => {
    expect(journeyRun(["--build", "out/rerail-package", "journeys/flows"])).toEqual({ env: {}, vitest: ["journeys/flows"], build: "out/rerail-package" });
    expect(journeyRun(["--build=out", "--agent"])).toEqual({ env: { RERAIL_JOURNEY_AGENT: "1" }, vitest: [], build: "out" });
    expect(() => journeyRun(["--build"])).toThrow(/--build needs a value/u);
    expect(() => journeyRun(["--build", "--agent"])).toThrow(/--build needs a value/u);
  });

  it("tests the build's own version, from an index written for the run", () => {
    const folder = packedBuild();
    const env = buildEnvironment(folder, mkdtempSync(join(scratch, "index-")), undefined);
    expect(env.RERAIL_JOURNEY_CORE).toBe(BUILT);
    expect(existsSync(env.RERAIL_JOURNEY_BUILD!)).toBe(true);
    expect(readBuild(env.RERAIL_JOURNEY_BUILD!).core).toBe(BUILT);
    expect(buildEnvironment(folder, mkdtempSync(join(scratch, "index-")), BUILT).RERAIL_JOURNEY_CORE).toBe(BUILT);
  });

  it("refuses a --core that names another version than the build's", () => {
    expect(() => buildEnvironment(packedBuild(), mkdtempSync(join(scratch, "index-")), "0.2.4")).toThrow(/--core names 0\.2\.4, and the build in .* is 0\.2\.5-main\.g7c883c3/u);
  });
});

describe("the candidate registry, given a local build", () => {
  const npmKey = { keyid: "SHA256:npm", key: "npm's" };
  const published = { name: CORE, "dist-tags": { latest: "0.2.4", next: "0.2.4" }, versions: { "0.2.4": { name: CORE } } };
  let upstream: Server;
  let upstreamUrl: string;
  let build: LocalBuild;

  function answer(request: IncomingMessage, response: ServerResponse): void {
    const url = request.url ?? "";
    if (url === "/-/npm/v1/keys") return void response.writeHead(200, { "content-type": "application/json" }).end(JSON.stringify({ keys: [npmKey] }));
    if (url === "/@neralabs%2frerail") return void response.writeHead(200, { "content-type": "application/json", etag: '"x"' }).end(JSON.stringify(published));
    if (url.endsWith("/rerail-0.2.4.tgz")) return void response.writeHead(200, { "content-type": "application/octet-stream" }).end("npm's bytes");
    response.writeHead(404, { "content-type": "application/json" }).end('{"error":"Not found"}');
  }

  beforeAll(async () => {
    build = indexBuild(packedBuild());
    upstream = createServer(answer);
    await new Promise<void>((resolve) => upstream.listen(0, "127.0.0.1", resolve));
    upstreamUrl = `http://127.0.0.1:${(upstream.address() as AddressInfo).port}`;
  });
  afterAll(() => new Promise<void>((resolve) => upstream.close(() => resolve())));

  async function withRegistry<T>(use: (url: string, setLatest: (versions: Record<string, string>) => void) => Promise<T>): Promise<T> {
    const registry = await startCandidateRegistry({ upstream: upstreamUrl, build });
    try {
      return await use(registry.url, (versions) => registry.setLatest(versions));
    } finally {
      await registry.close();
    }
  }

  const core = (): LocalBuild["packages"][number] => build.packages.find((each) => each.name === CORE)!;
  const engine = (): LocalBuild["packages"][number] => build.packages.find((each) => each.name === ENGINE)!;

  it("serves core's packument with the build's version on next, and npm's own versions as they are", async () => {
    await withRegistry(async (url) => {
      const packument = (await (await fetch(`${url}/@neralabs%2frerail`)).json()) as typeof published;
      expect(packument["dist-tags"]).toEqual({ latest: "0.2.4", next: BUILT });
      expect(Object.keys(packument.versions).sort()).toEqual(["0.2.4", BUILT]);
      expect((packument.versions as Record<string, unknown>)[BUILT]).toEqual(core().manifest);
    });
  });

  it("makes the build's version latest when a journey names it, which npm's own packument could not", async () => {
    await withRegistry(async (url, setLatest) => {
      setLatest({ [CORE]: BUILT });
      const packument = (await (await fetch(`${url}/@neralabs%2frerail`)).json()) as typeof published;
      expect(packument["dist-tags"]).toEqual({ latest: BUILT, next: BUILT });
    });
  });

  it("serves a package of the build that npm has never held", async () => {
    await withRegistry(async (url) => {
      const response = await fetch(`${url}/@neralabs%2frerail-engine-linux-x64-gnu`);
      expect(response.status).toBe(200);
      expect(await response.json()).toEqual({ _id: ENGINE, name: ENGINE, "dist-tags": { next: BUILT }, versions: { [BUILT]: engine().manifest } });
    });
  });

  it("lists the build's key after npm's own", async () => {
    await withRegistry(async (url) => {
      expect(await (await fetch(`${url}/-/npm/v1/keys`)).json()).toEqual({ keys: [npmKey, build.key] });
    });
  });

  it("sends the build's tarballs from their files, and every other tarball from npm", async () => {
    await withRegistry(async (url) => {
      const own = await fetch(`${url}${tarballPath(core())}`);
      expect(Buffer.from(await own.arrayBuffer()).equals(readFileSync(core().file))).toBe(true);
      const head = await fetch(`${url}${tarballPath(engine())}`, { method: "HEAD" });
      expect(head.headers.get("content-length")).toBe(String(engine().size));
      expect(await (await fetch(`${url}/@neralabs/rerail/-/rerail-0.2.4.tgz`)).text()).toBe("npm's bytes");
    });
  });

  it("answers as npm does for a package that is in neither", async () => {
    await withRegistry(async (url) => {
      expect((await fetch(`${url}/left-pad`)).status).toBe(404);
    });
  });
});

describe("the Claude Code plugin of a published candidate", () => {
  const repository = join(scratch, "plugin-history");
  const plugin = join(repository, CLAUDE_PLUGIN_PATH);
  let source: string;
  const git = (...args: string[]): string => execFileSync("git", args, { cwd: repository, encoding: "utf8" }).trim();

  beforeAll(() => {
    mkdirSync(join(plugin, ".claude-plugin"), { recursive: true });
    mkdirSync(join(plugin, "skills", "install"), { recursive: true });
    writeFileSync(join(plugin, ".claude-plugin", "plugin.json"), `${JSON.stringify({ name: "rerail", version: "0.3.2" }, null, 2)}\n`);
    writeFileSync(join(plugin, "skills", "install", "SKILL.md"), "From the candidate's commit: npx @neralabs/rerail@0.3.2 setup --relay\n");
    writeFileSync(join(plugin, "README.md"), "Install with npx @neralabs/rerail@0.3.2 setup\n");
    git("init", "--quiet");
    git("add", ".");
    git("-c", "user.name=Test", "-c", "user.email=test@example.invalid", "-c", "core.hooksPath=/dev/null", "commit", "--quiet", "-m", "Candidate plugin");
    source = git("rev-parse", "HEAD");
    git("tag", "v0.3.2");
    writeFileSync(join(plugin, "skills", "install", "SKILL.md"), "Uncommitted checkout content must never be used.\n");
  });

  it.each(["0.3.2", "0.3.3-canary.4"])("reads %s from its published source, not the checkout, pinning only canaries", async (core) => {
    const selected = await publishedPlugin(repository, core, async () => ({ name: CORE, version: core, gitHead: source }));
    try {
      const skill = readFileSync(join(selected.plugin, "skills", "install", "SKILL.md"), "utf8");
      expect(skill).toBe(`From the candidate's commit: npx @neralabs/rerail@${core} setup --relay\n`);
      expect(JSON.parse(readFileSync(join(selected.plugin, ".claude-plugin", "plugin.json"), "utf8")).version).toBe(core);
      expect(readFileSync(join(plugin, "skills", "install", "SKILL.md"), "utf8")).toBe("Uncommitted checkout content must never be used.\n");
    } finally {
      rmSync(selected.extracted, { recursive: true, force: true });
    }
  });

  it.each([
    { manifest: { gitHead: undefined }, reason: /npm's @neralabs\/rerail@0\.3\.3-canary\.4 records no usable provenance \(gitHead:.*publish a canary/u },
    { manifest: { gitHead: "main" }, reason: /gitHead/u },
    { manifest: { gitHead: "a".repeat(40), version: "0.3.3-canary.5" }, reason: /version/u },
    { manifest: { gitHead: "a".repeat(40), name: "@other/core" }, reason: /name/u },
    { manifest: { gitHead: "a".repeat(40) }, reason: /source a{40}.*fetch its recorded commit/u },
  ])("refuses missing, invalid, mismatched or unavailable canary provenance: $manifest", async ({ manifest, reason }) => {
    await expect(publishedPlugin(repository, "0.3.3-canary.4", async () => ({ name: CORE, version: "0.3.3-canary.4", ...manifest }))).rejects.toThrow(reason);
  });
});

describe("the Claude Code plugin of a local build", () => {
  const repositoryRoot = join(dirname(fileURLToPath(import.meta.url)), "..");

  it("is the checkout's plugin, copied, with the build's version in its manifest and in every npx line of its install skill", () => {
    const manifestPath = join(repositoryRoot, CLAUDE_PLUGIN_PATH, ".claude-plugin", "plugin.json");
    const before = readFileSync(manifestPath, "utf8");
    const { plugin, extracted } = builtPlugin(repositoryRoot, BUILT);
    try {
      expect(plugin.startsWith(extracted)).toBe(true);
      expect((JSON.parse(readFileSync(join(plugin, ".claude-plugin", "plugin.json"), "utf8")) as { version: string }).version).toBe(BUILT);
      const skill = coreReferences(readFileSync(join(plugin, "skills", "install", "SKILL.md"), "utf8"));
      expect(skill.length).toBeGreaterThan(0);
      expect(new Set(skill)).toEqual(new Set([BUILT]));
      // The checkout's own plugin still pins the release it was written for.
      expect(readFileSync(manifestPath, "utf8")).toBe(before);
      expect(before).not.toContain(BUILT);
    } finally {
      rmSync(extracted, { recursive: true, force: true });
    }
  });
});
