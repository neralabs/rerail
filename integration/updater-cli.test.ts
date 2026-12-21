import { afterAll, afterEach, beforeAll, describe, expect, test } from "vitest";
import { execFile, spawn } from "node:child_process";
import { chmod, cp, mkdir, mkdtemp, readdir, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { delimiter, join, resolve } from "node:path";
import { text } from "node:stream/consumers";
import { pathToFileURL } from "node:url";
import { promisify } from "node:util";
import {
  libraryRules,
  nativePlatformSuffix,
  openRerailDatabase,
  recordCheckout,
  RERAIL_PACK_CORE_FLOOR,
  setUpRepository,
  type StoredLibraryDocument,
} from "../src/engine/index.js";
import { runNpm, setRepositoryStarted } from "../src/runtime/index.js";
import { installPackDirectory, thirdPartyPack } from "../test/support/installed-packs.js";
import { removeFolder } from "../test/support/platform/remove-folder.js";

const temporaryDirectories: string[] = [];
/** Each command the test ran and how long it took, so a slow run says where the time went, not just that it ran out. */
const commandTimes: Array<[string, number]> = [];
/** Two thirds of the 60 s a test gets for its CLI runs; the pack and install have their own budget and are not counted. */
const SLOW_RUN_MS = 40_000;
/** This checkout's own CLI, as built (`npm run build`), run by an absolute path from a folder outside the checkout. */
const THIS_CLI = resolve("dist", "cli", "cli.js");
afterEach(async () => {
  // A test that timed out keeps running, and its CLI children may still be writing under the directory: removeFolder
  // then names each one still running there.
  await Promise.all(temporaryDirectories.splice(0).map(path => removeFolder(path)));
  const total = commandTimes.reduce((sum, [, ms]) => sum + ms, 0);
  if (total > SLOW_RUN_MS) {
    const lines = commandTimes.map(([command, ms]) => `  ${String(ms).padStart(6)} ms  ${command}`);
    process.stderr.write(`updater-cli: ${total} ms spent in ${commandTimes.length} commands:\n${lines.join("\n")}\n`);
  }
  commandTimes.length = 0;
});

interface PackageManifest {
  name: string;
  version: string;
}

interface CommandResult {
  exitCode: number;
  stdout: string;
  stderr: string;
}

async function packageManifest(root = "."): Promise<PackageManifest> {
  const value = JSON.parse(await readFile(join(root, "package.json"), "utf8")) as Record<string, unknown>;
  if (typeof value.name !== "string" || typeof value.version !== "string") throw new Error("Invalid package manifest");
  return { name: value.name, version: value.version };
}

/**
 * A copy, in `folder`, of what `npm pack` packs from this checkout, with the lockfile and scripts its prepack and
 * postpack run on. npm runs those in the folder it packs, and they rewrite package.json and the plugin manifests in
 * place (scripts/release/shrinkwrap-pack.mjs, scripts/build/stamp-plugin-versions.mjs): packed in the checkout, the
 * CLI and daemon another integration file runs from it meanwhile read a package.json half written, and fail.
 */
async function packageSource(folder: string): Promise<string> {
  const { stdout } = await runNpm(["pack", "--dry-run", "--json", "--ignore-scripts"]);
  const [{ files }] = JSON.parse(stdout) as [{ files: Array<{ path: string }> }];
  for (const path of [...files.map(file => file.path), "package-lock.json", "scripts"]) await cp(path, join(folder, path), { recursive: true });
  return folder;
}

function laterPatch(version: string, steps: number): string {
  const match = /^(\d+)\.(\d+)\.(\d+)(?:[-+].*)?$/u.exec(version);
  if (match === null) throw new Error(`Expected a semver package version, got ${version}`);
  const [, major, minor, patch] = match;
  return `${major}.${minor}.${Number(patch) + steps}`;
}

/**
 * Runs `command` in `cwd` with `environment`. A person runs Rerail from a folder of their own, so `cwd` is required: a
 * command left in this checkout reads its `.rerail/rerail.json`, whose channel and packs a person's install never sees.
 */
async function run(command: readonly string[], environment: NodeJS.ProcessEnv, cwd: string): Promise<CommandResult> {
  const [executable, ...args] = command;
  if (executable === undefined) throw new Error("Expected a command to run");
  const started = Date.now();
  const child = spawn(executable, args, {
    env: environment,
    cwd,
    stdio: ["ignore", "pipe", "pipe"],
  });
  const [stdout, stderr, exitCode] = await Promise.all([
    text(child.stdout),
    text(child.stderr),
    new Promise<number>((resolve, reject) => {
      child.once("error", reject);
      child.once("close", code => resolve(code ?? 1));
    }),
  ]);
  // The launcher's path is the same in every command; its arguments are what tell them apart.
  commandTimes.push([[executable, ...args].map(part => part.replace(/^.*\/(?=[^/]+$)/u, "")).join(" "), Date.now() - started]);
  return { exitCode, stdout, stderr };
}

/**
 * A core package as a registry holds it. Like a released core, it pins `enginePackage`, the engine package of this
 * machine, in the shrinkwrap it ships: the updater holds the engine npm installed to that integrity.
 */
async function createPackageFixture(source: string, root: string, version: string, valid: boolean, enginePackage: string): Promise<string> {
  const packageRoot = join(root, version);
  await mkdir(packageRoot, { recursive: true });
  await writeFile(join(packageRoot, "package.json"), `${JSON.stringify({
    name: valid ? "@neralabs/rerail" : "@fixture/rejected-rerail",
    version,
    type: "module",
  })}\n`);
  await writeFile(join(packageRoot, "npm-shrinkwrap.json"), `${JSON.stringify({
    packages: { [`node_modules/${enginePackage}`]: { version, integrity: `sha512-engine-of-${version}` } },
  })}\n`);
  if (!valid) return packageRoot;

  const dist = join(packageRoot, "dist");
  await mkdir(join(dist, "cli"), { recursive: true });
  await mkdir(join(dist, "harness"));
  const sourceCli = pathToFileURL(join(source, "dist", "cli", "cli.js")).href;
  await Promise.all([
    writeFile(join(dist, "index.js"), "export function nativeHealth() { return { ok: true }; }\n"),
    writeFile(join(dist, "harness", "event-stream.js"), [
      'import { mkdirSync, readFileSync } from "node:fs";',
      'import { join } from "node:path";',
      'const lines = readFileSync(0, "utf8").trimEnd().split("\\n");',
      "const request = JSON.parse(lines.at(-1));",
      "// The health check requires the session to have opened under the storage root.",
      'mkdirSync(join(process.env.RERAIL_STORAGE_ROOT, "session"), { recursive: true });',
      'process.stdout.write(JSON.stringify({ eventId: request.event.eventId, deliveries: [] }) + "\\n");',
      "",
    ].join("\n")),
    writeFile(join(dist, "cli", "cli.js"), [
      'import { writeFileSync } from "node:fs";',
      'const managedChildArgument = "--rerail-managed-child";',
      "if (process.argv[2] !== managedChildArgument) process.argv.splice(2, 0, managedChildArgument);",
      'if (process.env.RERAIL_LAUNCH_MARKER !== undefined) {',
      `  writeFileSync(process.env.RERAIL_LAUNCH_MARKER, ${JSON.stringify(version)});`,
      "}",
      "// The packaged CLI path is selected when the fixture is created.",
      `await import(${JSON.stringify(sourceCli)});`,
      "",
    ].join("\n")),
  ]);
  return packageRoot;
}

/**
 * Installs pack packages (a `package.json` each) into `home`'s packs as npm records them from the registry; with `keep`,
 * beside the packs already recorded there.
 */
async function installRegistryPacks(home: string, packs: Record<string, string>, { keep = false } = {}): Promise<void> {
  const prefix = join(home, "packs");
  for (const [packageName, version] of Object.entries(packs)) {
    await mkdir(join(prefix, "node_modules", ...packageName.split("/")), { recursive: true });
    await writeFile(join(prefix, "node_modules", ...packageName.split("/"), "package.json"), JSON.stringify({ name: packageName, version }));
  }
  const recorded = keep ? (JSON.parse(await readFile(join(prefix, "package.json"), "utf8")) as { dependencies: Record<string, string> }).dependencies : {};
  await writeFile(join(prefix, "package.json"), JSON.stringify({ dependencies: { ...recorded, ...packs } }));
}

/** Pack versions npm serves in the local registry: their dist-tags, core ranges and folders (`RERAIL_PACK_REGISTRY`). */
function packRegistry(root: string): string {
  const fits = ">=0.0.0-0";
  // Rerail's own packs from 0.3.0 on: a core at or past 0.3.0 offers none of its own whose range admits an older core.
  const ownFits = `>=${RERAIL_PACK_CORE_FLOOR}-0`;
  const at = (packageName: string, id: string, version: string, range = fits) => ({ range, folder: thirdPartyPack(join(root, "pack-registry"), packageName, id, version, range) });
  return JSON.stringify({
    "@acme/rerail-pack-sql": { tags: { latest: "0.9.0" }, versions: { "0.2.0": { range: fits }, "0.9.0": at("@acme/rerail-pack-sql", "sql", "0.9.0") } },
    "@neralabs/rerail-pack-typescript": {
      tags: { latest: "1.0.0" },
      versions: { "0.1.0": { range: ownFits }, "0.9.0": at("@neralabs/rerail-pack-typescript", "typescript", "0.9.0", ownFits), "1.0.0": { range: ">=99.0.0" } },
    },
    // Each version npm has fits; 1.1.0 as published names a core range none of these cores is in.
    "@acme/rerail-pack-lint": {
      tags: { latest: "1.1.0" },
      versions: { "1.0.0": at("@acme/rerail-pack-lint", "lint", "1.0.0"), "1.1.0": { range: fits, folder: thirdPartyPack(join(root, "pack-registry"), "@acme/rerail-pack-lint", "lint", "1.1.0", ">=99.0.0") } },
    },
    "@acme/rerail-pack-fmt": { tags: { latest: "1.1.0" }, versions: { "1.0.0": { range: fits }, "1.1.0": at("@acme/rerail-pack-fmt", "fmt", "1.1.0") } },
    // Published under next only, as set-up installs it.
    "@neralabs/rerail-pack-java": {
      tags: { next: "0.1.0-next.3" },
      versions: { "0.1.0-next.1": { range: ownFits }, "0.1.0-next.3": at("@neralabs/rerail-pack-java", "java", "0.1.0-next.3", ownFits) },
    },
  });
}

async function createLocalRegistry(root: string): Promise<string> {
  const bin = join(root, "bin");
  await mkdir(bin, { recursive: true });
  const fixture = join(bin, "npm-fixture.mjs");
  await writeFile(fixture, `import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
// Rerail puts npm's own options (fetch retries) ahead of the command, as npm accepts them: the command is the first
// argument that is not an option.
const argv = process.argv.slice(2);
const command = argv.findIndex(argument => !argument.startsWith("-"));
const args = command === -1 ? [] : argv.slice(command);
// Rule packs, from RERAIL_PACK_REGISTRY: each package's dist-tags, and each version's folder and core range.
const packRegistry = JSON.parse(process.env.RERAIL_PACK_REGISTRY ?? "{}");
const packOf = spec => spec.slice(0, spec.lastIndexOf("@"));
if (args[0] === "view" && args[1].includes("rerail-pack-") && process.env.RERAIL_PACK_OFFLINE === "1") {
  process.stderr.write("npm error code ECONNREFUSED\\nnpm error network registry offline\\n");
  process.exit(1);
}
if (args[0] === "view" && args[1].includes("rerail-pack-")) {
  const listing = args[2] === "dist-tags";
  const found = packRegistry[listing ? args[1] : packOf(args[1])];
  if (found === undefined) {
    process.stderr.write("npm error code E404\\nnpm error 404 Not Found - " + args[1] + "\\n");
    process.exit(1);
  }
  if (listing) {
    process.stdout.write(JSON.stringify({ "dist-tags": found.tags, versions: Object.keys(found.versions) }) + "\\n");
    process.exit(0);
  }
  const named = args[1].slice(args[1].lastIndexOf("@") + 1).split(" || ").filter(version => version in found.versions);
  const answers = named.map(version => ({ name: packOf(args[1]), version, peerDependencies: { "@neralabs/rerail": found.versions[version].range } }));
  process.stdout.write(JSON.stringify(answers.length === 1 ? answers[0] : answers) + "\\n");
  process.exit(0);
}
if (args[0] === "install" && args.at(-1).includes("rerail-pack-")) {
  // What npm leaves for a pack installed from the registry: its folder in node_modules, and its version recorded.
  const prefix = args[args.indexOf("--prefix") + 1];
  const spec = args.at(-1);
  const packageName = packOf(spec);
  const version = spec.slice(spec.lastIndexOf("@") + 1);
  const installed = join(prefix, "node_modules", ...packageName.split("/"));
  rmSync(installed, { recursive: true, force: true });
  cpSync(packRegistry[packageName].versions[version].folder, installed, { recursive: true });
  const manifest = JSON.parse(readFileSync(join(prefix, "package.json"), "utf8"));
  writeFileSync(join(prefix, "package.json"), JSON.stringify({ ...manifest, dependencies: { ...manifest.dependencies, [packageName]: version } }));
  process.exit(0);
}
if (args[0] === "view") {
  process.stdout.write(JSON.stringify(args[1].endsWith("@rejected") ? process.env.RERAIL_REJECTED_VERSION : process.env.RERAIL_ACCEPTED_VERSION) + "\\n");
  process.exit(0);
}
if (args[0] === "install") {
  const prefix = args[args.indexOf("--prefix") + 1];
  const { name } = JSON.parse(readFileSync(join(process.env.RERAIL_ACCEPTED_PACKAGE, "package.json"), "utf8"));
  // The specs: core's, and with it the engine package's of this machine (installVersion in src/setup/updater.ts).
  const specs = args.filter(argument => argument.startsWith("@"));
  const version = specs.find(spec => spec.startsWith(name + "@")).slice(name.length + 1);
  const source = version === process.env.RERAIL_ACCEPTED_VERSION ? process.env.RERAIL_ACCEPTED_PACKAGE : process.env.RERAIL_REJECTED_PACKAGE;
  // Both packages install where the accepted package's name says, so a rejected one is caught by its identity.
  cpSync(source, join(prefix, "node_modules", ...name.split("/")), { recursive: true });
  // An engine package installs beside core, and npm records it in a lockfile of its own with the integrity of the
  // tarball the registry served: here the one core pins in its shrinkwrap.
  const pinned = JSON.parse(readFileSync(join(source, "npm-shrinkwrap.json"), "utf8")).packages;
  const installed = {};
  for (const spec of specs.filter(spec => !spec.startsWith(name + "@"))) {
    const enginePackage = spec.slice(0, spec.lastIndexOf("@"));
    const location = "node_modules/" + enginePackage;
    mkdirSync(join(prefix, location), { recursive: true });
    writeFileSync(join(prefix, location, "package.json"), JSON.stringify({ name: enginePackage, version }));
    installed[location] = pinned[location];
  }
  writeFileSync(join(prefix, "node_modules", ".package-lock.json"), JSON.stringify({ packages: installed }));
  process.exit(0);
}
if (args[0] === "audit" && args[1] === "signatures") {
  // What npm 11 answers for packages from a registry that publishes no signing keys, as this local one is.
  process.stderr.write("npm error found no dependencies to audit that were installed from a supported registry\\n");
  process.exit(1);
}
process.exit(1);
`);
  const npm = join(bin, "npm");
  // The POSIX shim deliberately exercises launching a runtime-selected fixture path.
  await writeFile(npm, `#!/usr/bin/env node\nawait import(${JSON.stringify(fixture)});\n`);
  await chmod(npm, 0o755);
  // Rerail on Windows runs no npm from PATH: it runs npm's own script under Node, the npm-cli.js that npm_execpath names.
  await writeFile(join(bin, "npm-cli.js"), `await import(${JSON.stringify(pathToFileURL(fixture).href)});\n`);
  return bin;
}

describe("Rerail managed launcher", () => {
  let packageRoot: string | undefined;
  /**
   * This checkout, packed and installed into a consumer directory as `npm install @neralabs/rerail` would install it:
   * core, and beside it the engine package of this machine, which core names at its own version.
   */
  let packaged: { manifest: PackageManifest; root: string; enginePackage: string } | undefined;

  // The packs and the install take the registry's and the runner's time, not the updater's: about 13s locally and
  // twice that in CI, so they have their own budget and the tests' limits cover the CLI alone.
  beforeAll(async () => {
    packageRoot = await mkdtemp(join(tmpdir(), "rerail-launcher-package-"));
    const manifest = await packageManifest();
    // Core's tarball carries no engine. The checkout's engines (native/) are packed as engine packages, and core
    // against them, so it names each at its exact version as a release names all six.
    const engines = join(packageRoot, "engines");
    await promisify(execFile)(process.execPath, ["scripts/release/engine/packages.mjs", "pack", "--out", engines]);
    const packed = JSON.parse(await readFile(join(engines, "engine-packages.json"), "utf8")) as { packages: Array<{ suffix: string; name: string; file: string }> };
    const engine = packed.packages.find(({ suffix }) => suffix === nativePlatformSuffix());
    if (engine === undefined) throw new Error(`native/ has no engine for ${nativePlatformSuffix()}: npm run build:native builds it`);
    const source = await packageSource(join(packageRoot, "source"));
    // npm as Rerail starts it: on Windows npm is a npm.cmd script, which only a shell runs.
    await runNpm(["pack", "--pack-destination", packageRoot], { cwd: source, env: { ...process.env, RERAIL_ENGINE_PACKAGES: engines } });
    const archive = join(packageRoot, `${manifest.name.slice(1).replace("/", "-")}-${manifest.version}.tgz`);
    const consumer = join(packageRoot, "consumer");
    // A clean install from the tarball's declared dependencies, so one missing from package.json fails here; packages
    // already in the npm cache (CI restores it and runs npm ci first) are taken from it instead of the registry. The
    // engine package is on no registry at this version, so its tarball is installed in the same command.
    await runNpm(["install", "--prefer-offline", "--prefix", consumer, "--no-audit", "--no-fund", archive, join(engines, engine.file)]);
    packaged = { manifest, root: join(consumer, "node_modules", ...manifest.name.split("/")), enginePackage: engine.name };
  }, 120_000);

  afterAll(async () => {
    if (packageRoot !== undefined) await removeFolder(packageRoot);
  });

  test("installs the packaged launcher and accepts then rejects deterministic local updates", async () => {
    if (packaged === undefined) throw new Error("The launcher was not packaged and installed");
    const { manifest, root: launcherRoot, enginePackage } = packaged;
    const root = await mkdtemp(join(tmpdir(), "rerail-launcher-"));
    temporaryDirectories.push(root);
    const acceptedVersion = laterPatch(manifest.version, 1);
    const rejectedVersion = laterPatch(manifest.version, 2);
    const accepted = await createPackageFixture(launcherRoot, join(root, "registry"), acceptedVersion, true, enginePackage);
    const rejected = await createPackageFixture(launcherRoot, join(root, "registry"), rejectedVersion, false, enginePackage);
    const bin = await createLocalRegistry(root);
    const home = join(root, "home");
    const userHome = join(root, "user");
    await mkdir(join(userHome, ".claude"), { recursive: true });
    await mkdir(join(userHome, ".cursor"));
    const marker = join(root, "launched-version");
    const environment = {
      // Windows reads a variable's name in any case and takes the first in sort order, so the NPM_EXECPATH npm sets
      // there would win over the npm_execpath below.
      ...Object.fromEntries(Object.entries(process.env).filter(([name]) => name.toLowerCase() !== "npm_execpath")),
      PATH: `${bin}${delimiter}${process.env.PATH ?? ""}`,
      npm_execpath: join(bin, "npm-cli.js"),
      // The coding agents' config: Claude Code connected below, Cursor present but never connected. The home is HOME on
      // POSIX and USERPROFILE on Windows.
      HOME: userHome,
      USERPROFILE: userHome,
      RERAIL_DEVICE_SECRET_STORE: "file",
      RERAIL_HOME: home,
      RERAIL_ACCEPTED_VERSION: acceptedVersion,
      RERAIL_ACCEPTED_PACKAGE: accepted,
      RERAIL_REJECTED_PACKAGE: rejected,
      RERAIL_LAUNCH_MARKER: marker,
      RERAIL_REJECTED_VERSION: rejectedVersion,
      RERAIL_PACK_REGISTRY: packRegistry(root),
    };
    const entrypoint = join(launcherRoot, "dist", "cli", "cli.js");
    const connected = await run(["node", entrypoint, "install", "--root", launcherRoot, "--agents", "claude-code"], environment, root);
    expect(connected.exitCode, connected.stderr).toBe(0);
    // The installed version, for a terminal, without a daemon to ask: `rerail version`, or the flags people try first.
    for (const argument of ["version", "--version", "-v"]) {
      expect(await run(["node", entrypoint, argument], environment, root)).toEqual({ exitCode: 0, stdout: `rerail ${manifest.version}\n`, stderr: "" });
    }
    const commands = join(userHome, ".claude", "commands");
    const showMe = join(commands, "rerail-show-me.md");
    // A command this version adds that the connected Claude Code lacks, as after updating from one without it.
    await rm(showMe);

    /** What an update with nothing newer says on stderr, with a rule pack installed: its steps, and no problem. */
    const nothingNewerSteps = [
      "Checking npm for the newest Rerail on latest…",
      `Checking that Rerail ${acceptedVersion} starts…`,
      "Checking your rule packs for newer versions…",
    ];
    const update = await run(["node", entrypoint, "update"], environment, root);
    // Each step says so as it starts, on stderr, a whole line each off a terminal; this local registry publishes no
    // signing keys, so npm checks no signature and the update says so there too, and goes on.
    expect(update.exitCode).toBe(0);
    expect(update.stderr.split("\n").filter(line => line !== "")).toEqual([
      "Checking npm for the newest Rerail on latest…",
      `Downloading ${manifest.name}@${acceptedVersion} from npm…`,
      `Checking the registry signatures of ${manifest.name}@${acceptedVersion}…`,
      expect.stringContaining("publishes no signing keys"),
      `Checking that Rerail ${acceptedVersion} starts…`,
      `Switching to Rerail ${acceptedVersion}…`,
    ]);
    expect(update.stdout).toContain(`Updated Rerail ${manifest.version} → ${acceptedVersion} in `);
    expect(update.stdout).toContain(" s; new harness sessions will use it.");
    expect(update.stdout).toContain(`Refreshed Rerail in Claude Code:`);
    expect(await readFile(showMe, "utf8")).toContain(join(home, "current", "dist", "cli", "cli.js"));
    expect(await readdir(join(userHome, ".cursor"))).toEqual([]);

    // With nothing newer, update still refreshes the connected coding agents, and still moves each installed rule pack
    // to the newest version that fits: packs are released without core.
    await rm(showMe);
    await installRegistryPacks(home, { "@acme/rerail-pack-sql": "0.2.0", "@neralabs/rerail-pack-typescript": "0.1.0" });
    const current = await run(["node", entrypoint, "update"], environment, root);
    expect(current.exitCode).toBe(0);
    expect(current.stderr.split("\n").filter(line => line !== "")).toEqual([
      ...nothingNewerSteps,
      "Installing @acme/rerail-pack-sql@0.9.0…",
      "Installing @neralabs/rerail-pack-typescript@0.9.0…",
    ]);
    // A third party's pack goes by its package name, and says Rerail has not reviewed it. Typescript's 1.0.0
    // is for a later core, so it moves to 0.9.0.
    expect(current.stdout.endsWith([
      "Updated 2 rule packs; every repository that adds one runs its new rules:",
      "  @acme/rerail-pack-sql 0.2.0 → 0.9.0 (Rerail has not reviewed it)",
      "  typescript 0.1.0 → 0.9.0",
      "",
    ].join("\n"))).toBe(true);
    const packs = JSON.parse(await readFile(join(home, "packs", "package.json"), "utf8")) as { dependencies: Record<string, string> };
    expect(packs.dependencies).toEqual({ "@acme/rerail-pack-sql": "0.9.0", "@neralabs/rerail-pack-typescript": "0.9.0" });
    // A pack the channel has no version of is taken up to its version under next, and its line says so.
    await installRegistryPacks(home, { "@neralabs/rerail-pack-java": "0.1.0-next.1" }, { keep: true });
    const held = await run(["node", entrypoint, "update"], environment, root);
    expect(held.exitCode).toBe(0);
    expect(held.stderr.split("\n").filter(line => line !== "")).toEqual([...nothingNewerSteps, "Installing @neralabs/rerail-pack-java@0.1.0-next.3…"]);
    expect(held.stdout.endsWith([
      "Updated a rule pack; every repository that adds it runs its new rules:",
      "  java 0.1.0-next.1 → 0.1.0-next.3 (from next)",
      "",
    ].join("\n"))).toBe(true);
    // Nothing newer for any pack: the update says so.
    const settled = await run(["node", entrypoint, "update"], environment, root);
    expect(settled.exitCode).toBe(0);
    expect(settled.stderr.split("\n").filter(line => line !== "")).toEqual(nothingNewerSteps);
    expect(settled.stdout.endsWith(`Your rule packs are the newest versions that fit Rerail ${acceptedVersion}.\n`), settled.stdout).toBe(true);
    // A pack whose new version does not load is put back alone: the other still moves, the new core stays active, and
    // the update fails, saying why and how to try again.
    const recordedPacks = await readFile(join(home, "packs", "package.json"), "utf8");
    await installRegistryPacks(home, { "@acme/rerail-pack-fmt": "1.0.0", "@acme/rerail-pack-lint": "1.0.0" }, { keep: true });
    const unloadable = await run(["node", entrypoint, "update"], environment, root);
    expect(unloadable.exitCode).toBe(1);
    expect(unloadable.stderr).toMatch(/rerail: could not update @acme\/rerail-pack-lint to 1\.1\.0: @acme\/rerail-pack-lint@1\.1\.0 cannot be used: .*>=99\.0\.0.*\. Nothing was changed\.\n/u);
    expect(unloadable.stderr.trimEnd().endsWith("Run `rerail packs update` to try again.")).toBe(true);
    expect(unloadable.stdout).toContain("Updated a rule pack; every repository that adds it runs its new rules:\n  @acme/rerail-pack-fmt 1.0.0 → 1.1.0");
    expect((JSON.parse(await readFile(join(home, "packs", "package.json"), "utf8")) as { dependencies: Record<string, string> }).dependencies)
      .toMatchObject({ "@acme/rerail-pack-fmt": "1.1.0", "@acme/rerail-pack-lint": "1.0.0" });
    expect(JSON.parse(await readFile(join(home, "update-state.json"), "utf8"))).toMatchObject({ current: { version: acceptedVersion } });
    // Both go again, so the later updates find every pack current.
    for (const packageName of ["rerail-pack-fmt", "rerail-pack-lint"]) await rm(join(home, "packs", "node_modules", "@acme", packageName), { recursive: true });
    await writeFile(join(home, "packs", "package.json"), recordedPacks);
    expect(await readdir(commands)).toContain("rerail-show-me.md");
    const acceptedState = JSON.parse(await readFile(join(home, "update-state.json"), "utf8")) as Record<string, unknown>;
    expect(acceptedState).toMatchObject({
      current: { version: acceptedVersion },
      previous: { version: manifest.version },
    });

    const dispatched = await run(["node", entrypoint, "update", "check"], environment, root);
    expect(dispatched.exitCode).toBe(0);
    expect(await readFile(marker, "utf8")).toBe(acceptedVersion);

    const launcher = join(home, "bin", process.platform === "win32" ? "rerail.cmd" : "rerail");
    const launchCommand = process.platform === "win32"
      ? ["cmd.exe", "/d", "/s", "/c", launcher, "update", "check"]
      : [launcher, "update", "check"];
    const launched = await run(launchCommand, environment, root);
    expect(launched.exitCode).toBe(0);
    expect(await readFile(marker, "utf8")).toBe(acceptedVersion);
    const rejectedUpdate = await run(["node", entrypoint, "update", "--channel", "rejected"], environment, root);
    expect(rejectedUpdate.exitCode).toBe(1);
    expect(rejectedUpdate.stderr).toContain("Installed package identity mismatch");
    const rejectedState = JSON.parse(await readFile(join(home, "update-state.json"), "utf8")) as Record<string, unknown>;
    expect(rejectedState).toMatchObject({
      current: { version: acceptedVersion },
      previous: { version: manifest.version },
    });

    // The rejected update above left its channel selected; back on latest, nothing is newer and only the refresh runs.
    // A coding agent never connected whose configuration cannot be read is named and left alone: the update succeeds.
    await writeFile(join(userHome, ".cursor", "hooks.json"), "{ not json");
    const unconnected = await run(["node", entrypoint, "update", "--channel", "latest"], environment, root);
    expect(unconnected.exitCode).toBe(0);
    expect(unconnected.stderr.split("\n").filter(line => line !== "")).toEqual(nothingNewerSteps);
    expect(unconnected.stdout).toContain("left Cursor alone");
    expect(await readFile(join(userHome, ".cursor", "hooks.json"), "utf8")).toBe("{ not json");

    // A connected coding agent registration cannot write fails the update, which keeps the version it activated.
    const settingsPath = join(userHome, ".claude", "settings.json");
    const settings = JSON.parse(await readFile(settingsPath, "utf8")) as { hooks: Record<string, unknown> };
    settings.hooks.SessionStart = "not a list";
    await writeFile(settingsPath, JSON.stringify(settings));
    const unwritable = await run(["node", entrypoint, "update"], environment, root);
    expect(unwritable.exitCode).toBe(1);
    expect(unwritable.stderr).toContain(settingsPath);
    expect(unwritable.stderr).toContain("rerail install --refresh");
    expect(JSON.parse(await readFile(join(home, "update-state.json"), "utf8"))).toMatchObject({ current: { version: acceptedVersion } });
  }, 60_000); // Fourteen CLI runs, eight of them updates: about 15 s locally, twice that in CI.

  test("keeps compatible commands available offline, refuses required incompatible packs, and retries refresh later", async () => {
    if (packaged === undefined) throw new Error("The launcher was not packaged and installed");
    const root = await mkdtemp(join(tmpdir(), "rerail-offline-refresh-"));
    temporaryDirectories.push(root);
    const home = join(root, "home");
    const repo = join(root, "repo");
    await mkdir(repo);
    await promisify(execFile)("git", ["init", "--quiet", repo]);
    await writeFile(join(repo, "main.py"), "value = 1\n");
    const name = "@acme/rerail-pack-checks";
    const compatible = thirdPartyPack(join(root, "registry"), name, "checks", "1.0.0", ">=0.3.0");
    const incompatible = thirdPartyPack(join(root, "registry"), name, "checks", "1.0.1", ">=99.0.0");
    const corrected = thirdPartyPack(join(root, "registry"), name, "checks", "1.1.0", ">=0.3.0");
    installPackDirectory(compatible, name, home, "1.0.0");
    const bin = await createLocalRegistry(root);
    const environment = {
      ...Object.fromEntries(Object.entries(process.env).filter(([key]) => key.toLowerCase() !== "npm_execpath")),
      PATH: `${bin}${delimiter}${process.env.PATH ?? ""}`,
      npm_execpath: join(bin, "npm-cli.js"),
      RERAIL_HOME: home,
      RERAIL_AUTOSTART: "0",
      RERAIL_PACK_OFFLINE: "1",
      RERAIL_PACK_REGISTRY: JSON.stringify({
        [name]: { tags: { latest: "1.1.0" }, versions: { "1.0.0": { range: ">=0.3.0" }, "1.0.1": { range: ">=99.0.0" }, "1.1.0": { range: ">=0.3.0", folder: corrected } } },
      }),
    };
    const entrypoint = join(packaged.root, "dist", "cli", "cli.js");
    const receipt = join(home, "pack-refresh", `${packaged.manifest.version}.json`);
    const scanned = await run(["node", entrypoint, "scan", "--repo", repo, "--pack", "checks", "--json"], environment, root);
    expect(scanned.exitCode, scanned.stderr).toBe(0);
    expect(JSON.parse(scanned.stdout)).toMatchObject({ status: "completed", packs: [{ id: "checks", version: "1.0.0" }] });
    expect(JSON.parse(scanned.stdout).rules.map((rule: { ruleId: string }) => rule.ruleId)).toContain("checks-pass-statement");
    expect(scanned.stderr).toContain("refresh");
    expect(await readFile(receipt, "utf8").catch(() => undefined)).toBeUndefined();
    const managed = await run(["node", entrypoint, "manage", "--print"], environment, root);
    expect(managed.exitCode, managed.stderr).toBe(3);
    expect(managed.stdout).toContain("Rerail is not running");

    const database = openRerailDatabase(join(home, "rerail.sqlite"));
    try {
      const { repositoryKey } = recordCheckout(database, repo, "person");
      setUpRepository(database, repositoryKey, { packs: [{ packId: "checks", folder: "" }] });
      setRepositoryStarted(database, repositoryKey, true);
    } finally {
      database.$client.close();
    }
    const homeCompatible = await run(["node", entrypoint, "scan", "--repo", repo, "--json"], environment, root);
    expect(homeCompatible.exitCode, homeCompatible.stderr).toBe(0);
    expect(JSON.parse(homeCompatible.stdout).rules.map((rule: { ruleId: string }) => rule.ruleId)).toContain("checks-pass-statement");
    installPackDirectory(incompatible, name, home, "1.0.1");
    const homeRefused = await run(["node", entrypoint, "scan", "--repo", repo, "--json"], environment, root);
    expect(homeRefused.exitCode).toBe(1);
    expect(homeRefused.stderr).toContain("Required pack checks cannot be used");
    expect(homeRefused.stderr).toContain(">=99.0.0");
    const refused = await run(["node", entrypoint, "scan", "--repo", repo, "--pack", "checks", "--json"], environment, root);
    expect(refused.exitCode).toBe(1);
    expect(refused.stderr).toContain(">=99.0.0");
    expect(refused.stderr).toContain("checks");
    expect(await readFile(receipt, "utf8").catch(() => undefined)).toBeUndefined();

    const updated = await run(["node", entrypoint, "scan", "--repo", repo, "--pack", "checks", "--json"], { ...environment, RERAIL_PACK_OFFLINE: "0" }, root);
    expect(updated.exitCode, updated.stderr).toBe(0);
    expect(JSON.parse(updated.stdout)).toMatchObject({ status: "completed", packs: [{ id: "checks", version: "1.1.0" }] });
    expect(JSON.parse(await readFile(receipt, "utf8"))).toMatchObject({ coreVersion: packaged.manifest.version });
  }, 30_000);

  test("keeps status available when the active managed CLI is missing", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-launcher-"));
    temporaryDirectories.push(root);
    const manifest = await packageManifest();
    const missingVersion = laterPatch(manifest.version, 1);
    const home = join(root, "home");
    await mkdir(home, { recursive: true });
    await writeFile(join(home, "update-state.json"), `${JSON.stringify({
      schemaVersion: 1,
      channel: "latest",
      current: { version: missingVersion, packageRoot: join(root, "missing") },
      previous: { version: manifest.version, packageRoot: resolve(".") },
    })}\n`);
    const environment = { ...process.env, RERAIL_HOME: home };

    const status = await run(["node", THIS_CLI, "update", "status"], environment, root);
    expect(status).toMatchObject({ exitCode: 0, stderr: "" });
    expect(status.stdout).toContain(`Current: ${missingVersion}`);
    // A command the missing launcher would have run says how to get Rerail back.
    const forwarded = await run(["node", THIS_CLI, "update", "check"], environment, root);
    expect(forwarded.exitCode).toBe(1);
    expect(forwarded.stderr).toContain(`Active Rerail launcher is missing: ${join(root, "missing", "dist", "cli", "cli.js")}. Run npx ${manifest.name} setup`);
  });
});

describe("rerail install --refresh", () => {
  test("warns during install --refresh when a registered repository has an incompatible custom .rerail rule", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-refresh-rules-"));
    temporaryDirectories.push(root);
    const home = join(root, "home");
    const userHome = join(root, "user");
    const repo = join(root, "repo");
    await mkdir(join(repo, ".rerail", "rules"), { recursive: true });
    await mkdir(home, { recursive: true });
    await mkdir(userHome, { recursive: true });
    await promisify(execFile)("git", ["init", "--quiet"], { cwd: repo });

    const rr324Source = [
      '.policy "mine:rr324-refresh" revision 1',
      ".language python",
      ".mode steer",
      '.scope include "**/*.py"',
      ".decl seen(x: symbol)",
      'seen(x) :- kind(n, "identifier"), text(n, x).',
      ".decl missing(x: symbol)",
      'missing("flag") :- !seen("flag").',
      '.violation Missing(at: node) code "M1" "flag missing"',
      'Missing(n) :- kind(n, "module"), missing("flag").',
      "",
    ].join("\n");
    await writeFile(join(repo, ".rerail", "rules", "repo-rr324.rerail"), rr324Source.replace("mine:rr324-refresh", "mine:repo-rr324"));

    const db = openRerailDatabase(join(home, "rerail.sqlite"));
    try {
      const now = Date.now();
      const recorded = recordCheckout(db, repo, "person", now);
      db.insert(libraryRules).values({
        ruleId: "mine:rr324-refresh",
        kind: "code",
        document: {
          kind: "rerail",
          rule: { id: "mine:rr324-refresh", source: rr324Source, files: {} },
        } as unknown as StoredLibraryDocument,
        revision: 1,
        payloadHash: "rr324-refresh-hash",
        createdAt: now,
        updatedAt: now,
      }).run();
      setUpRepository(db, recorded.repositoryKey, {
        packs: [],
        rules: [{ sourceKind: "library_rule", sourceId: "mine:rr324-refresh", folder: "" }],
      }, now);
    } finally {
      db.$client.close();
    }

    const environment = {
      ...process.env,
      RERAIL_HOME: home,
      HOME: userHome,
      USERPROFILE: userHome,
    };
    const refreshed = await run(["node", THIS_CLI, "install", "--refresh"], environment, root);
    expect(refreshed.exitCode).toBe(0);
    expect(refreshed.stderr).toContain("Warning: 2 custom rules could not be loaded and are skipped:");
    expect(refreshed.stderr).toContain("  mine:rr324-refresh (");
    expect(refreshed.stderr).toContain("  .rerail/rules/repo-rr324.rerail (");
    expect(refreshed.stderr).toContain("RR324");
    expect(refreshed.stderr).toContain("Run `rerail rules show mine:rr324-refresh`");
  }, 30_000);

});
