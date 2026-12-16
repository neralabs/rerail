#!/usr/bin/env node
// The GPU kernels packages (decision 0651): the fixed GPU kernels compiled ahead of time, one npm package per
// generation of GPUs and system, `@neralabs/rerail-kernels-<family>`. They are no dependency of core: npm cannot tell
// a GPU, so `rerail setup` installs the one the machine's GPU needs, at core's exact version
// (src/setup/gpu-kernels.ts). The engine's table is the only list of them (`rerail_ukl::target::PACKAGES`), and the
// release's kernels job ships each with `rerail-engine kernels ship <dir> --package <name>`, which writes its kernels
// (`gpu/`) and a package.json of the table's name, `os`, `cpu` and `files`.
//
// `pack` completes each such folder at core's version (license, repository, a README, the notices), packs it, and
// writes the manifest of what it packed (KERNELS_PACKAGES_FILE) beside the engine packages' tarballs.
// `publish` publishes each before core, under core's dist-tag: a core on npm never names a kernels version npm lacks.
// Core pins none of them, so nothing is read back; setup checks the registry signature of the one it installs.
//
// Nothing here needs node_modules.
//
//   node scripts/release/kernels/packages.mjs pack --from <folder of shipped packages> --out <folder>
//   RELEASE_VERSION=<version> RELEASE_CHANNEL=<dist-tag> node scripts/release/kernels/packages.mjs publish <folder>
//   node scripts/release/kernels/packages.mjs specs <folder> [<dist-tag>]
import { execFileSync, spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { npmCommand } from "../../build/ensure-sqlite.mjs";
import { alreadyOnRegistry, REGISTRY } from "../packs.mjs";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..", "..");

/** The manifest `pack` writes beside the tarballs: `{ version, packages: [{ name, version, file }] }`. */
export const KERNELS_PACKAGES_FILE = "kernels-packages.json";

/** The name every kernels package has: the engine's table's (`rerail_ukl::target::PACKAGES`). */
const KERNELS_NAME = /^@neralabs\/rerail-kernels-[a-z0-9-]+$/u;
const SYSTEMS = { darwin: "macOS", linux: "Linux", win32: "Windows" };

/** Files of the repository every kernels package carries. */
const NOTICES = ["LICENSE", "NOTICE"];

function readJson(path) {
  return JSON.parse(readFileSync(path, "utf8"));
}

/**
 * A kernels package's package.json at core's version: `shipped`, the one `kernels ship --package` wrote, with what
 * core's gives. `repository` must be this repository's, or npm refuses the provenance. It has no scripts, no
 * dependencies and nothing to import: the engine reads its `gpu/`.
 */
export function kernelsPackageJson(shipped, core) {
  if (!KERNELS_NAME.test(shipped?.name ?? "")) throw new Error(`${shipped?.name} is no kernels package's name`);
  const systems = `${SYSTEMS[shipped.os[0]] ?? shipped.os[0]} on ${shipped.cpu.join(" and ")}`;
  return {
    name: shipped.name,
    version: core.version,
    description: `Rerail's fixed GPU kernels, compiled ahead of time for ${systems}. Rerail's set-up installs the one a GPU needs; install ${core.name}, not this package.`,
    license: core.license,
    repository: core.repository,
    os: shipped.os,
    cpu: shipped.cpu,
    // npm packs LICENSE, README.md and package.json whatever `files` says, and NOTICE only where it names it.
    files: ["gpu", "NOTICE"],
    publishConfig: { access: "public" },
  };
}

/** A kernels package's README.md: what it is, and that core is the package to install. */
function kernelsPackageReadme(packageJson, core) {
  return [
    `# ${packageJson.name}`,
    "",
    `The fixed GPU kernels of [Rerail](${core.homepage}), compiled ahead of time for one generation of GPUs, so Rerail does not compile them the first time it uses them.`,
    "",
    `\`rerail setup\` installs the package the machine's GPU needs, at the version of [\`${core.name}\`](https://www.npmjs.com/package/${core.name}) it runs. Install \`${core.name}\`, not this package.`,
    "",
  ].join("\n");
}

/**
 * Packs each kernels package `from` holds (a folder per package, as `kernels ship --package` left it) into `out`, at
 * the version of core's package.json in `root`, and writes the manifest there. Throws where `from` holds none.
 */
export function packKernelsPackages({ root = ROOT, from, out }) {
  const folders = readdirSync(from, { withFileTypes: true }).filter((entry) => entry.isDirectory() && existsSync(join(from, entry.name, "package.json")));
  if (folders.length === 0) throw new Error(`${from} holds no kernels package: the kernels job ships each with rerail-engine kernels ship <dir> --package <name>`);
  const core = readJson(join(root, "package.json"));
  mkdirSync(out, { recursive: true });
  rmSync(join(out, KERNELS_PACKAGES_FILE), { force: true });
  const packages = folders.map(({ name }) => {
    const folder = join(from, name);
    const packageJson = kernelsPackageJson(readJson(join(folder, "package.json")), core);
    writeFileSync(join(folder, "package.json"), `${JSON.stringify(packageJson, null, 2)}\n`);
    writeFileSync(join(folder, "README.md"), kernelsPackageReadme(packageJson, core));
    for (const notice of NOTICES) copyFileSync(join(root, notice), join(folder, notice));
    const [command, ...leading] = npmCommand();
    const pack = [...leading, "pack", "--json", "--ignore-scripts", "--pack-destination", out];
    const [{ filename }] = JSON.parse(execFileSync(command, pack, { cwd: folder, encoding: "utf8", stdio: ["ignore", "pipe", "inherit"] }));
    if (!existsSync(join(out, filename))) throw new Error(`npm pack named ${filename} for ${packageJson.name}, and ${out} has no such file`);
    return { name: packageJson.name, version: core.version, file: filename };
  });
  const names = packages.map(({ name }) => name);
  const twice = names.find((name, index) => names.indexOf(name) !== index);
  if (twice !== undefined) throw new Error(`${from} holds ${twice} twice`);
  const manifest = { version: core.version, packages };
  writeFileSync(join(out, KERNELS_PACKAGES_FILE), `${JSON.stringify(manifest, null, 2)}\n`);
  return manifest;
}

/** Why `entry` of the manifest in `folder` is not a kernels package at `version` packed there, or undefined. */
function manifestEntryProblem({ name, version: entryVersion, file }, version, folder) {
  if (!KERNELS_NAME.test(name ?? "") || entryVersion !== version) return `${name}@${entryVersion} is not a kernels package at ${version}`;
  if (!existsSync(join(folder, file ?? ""))) return `${folder} has no ${file}, which it lists for ${name}`;
  return undefined;
}

/** The manifest `pack` wrote in `folder`, or null where it wrote none. Throws on one whose tarballs are not there. */
export function readKernelsManifest(folder) {
  const path = join(folder, KERNELS_PACKAGES_FILE);
  if (!existsSync(path)) return null;
  const manifest = readJson(path);
  if (typeof manifest?.version !== "string" || !Array.isArray(manifest.packages)) throw new Error(`${path}: it has no version or no packages`);
  const problem = manifest.packages.map((entry) => manifestEntryProblem(entry, manifest.version, folder)).find((found) => found !== undefined);
  if (problem !== undefined) throw new Error(`${path}: ${problem}`);
  return manifest;
}

/**
 * The GPU kernels packages in `manifest`, as the dist-tag check names a package: `<name>@<version>`, or
 * `<name>@<version>:<dist-tag>` with `distTag`.
 */
export function kernelsSpecs(manifest, distTag) {
  return manifest.packages.map(({ name, version }) => `${name}@${version}${distTag === undefined ? "" : `:${distTag}`}`);
}

/**
 * Publishes the kernels packages `manifest` lists under `distTag`. Every name is asked first: trusted publishing can
 * only be configured for a package that exists, so a name never published stops the run before anything is published
 * (docs/publishing-the-engine-packages.md). A version npm already has (this job run again) is left as it is.
 *
 * `steps` does the I/O: `exists(name)` resolves to whether npm knows the package, and `publish(file, distTag)` returns
 * `{ ok, output }`.
 */
export async function publishKernelsPackages(manifest, distTag, steps) {
  await requirePublishedNames(manifest.packages, steps);
  for (const entry of manifest.packages) publishEntry(entry, distTag, steps);
}

/** Throws unless npm knows every package of `packages`, each asked before anything is published. */
async function requirePublishedNames(packages, steps) {
  const first = [];
  for (const { name } of packages) {
    if (!(await steps.exists(name))) first.push(name);
  }
  if (first.length === 0) return;
  throw new Error(`First publish needed: npm has no public package named ${first.join(", ")}. Publish each by hand and configure its trusted publisher (docs/publishing-the-engine-packages.md), then run this job again`);
}

/** Publishes one manifest entry under `distTag`; a version npm already has is left as it is. */
function publishEntry({ name, version, file }, distTag, steps) {
  const published = steps.publish(file, distTag);
  if (!published.ok && !alreadyOnRegistry(published.output)) throw new Error(`npm publish ${name}@${version} failed`);
  steps.log(published.ok ? `published ${name}@${version} under ${distTag}` : `${name}@${version} is already on npm (a re-run): not published again`);
}

/**
 * Whether npm has a public package `name`, asked anonymously. A scoped name npm never had answers 401 there, not 404
 * (engine/release.mjs's `readEngineDistTags`), so both mean none; any other failure throws.
 */
async function npmKnows(name) {
  const response = await fetch(`${REGISTRY}/-/package/${name.replace("/", "%2f")}/dist-tags`, { headers: { accept: "application/json" } });
  if (response.status === 401 || response.status === 404) return false;
  if (!response.ok) throw new Error(`${name}'s dist-tags answer an anonymous request with ${response.status}`);
  return true;
}

/** Runs npm publish for one tarball, with provenance as for core; whether it succeeded, and its error output. */
function publish(path, distTag) {
  const run = spawnSync("npm", ["publish", path, "--registry", REGISTRY, "--access", "public", "--tag", distTag, "--provenance"], { stdio: ["inherit", "inherit", "pipe"], encoding: "utf8" });
  process.stderr.write(run.stderr ?? "");
  if (run.error !== undefined) throw run.error;
  return { ok: run.status === 0, output: run.stderr };
}

/** The `publish` command: the folder's manifest checked against the release, then each package published. */
async function publishFolder(directory) {
  const { RELEASE_VERSION: version = "", RELEASE_CHANNEL: channel = "" } = process.env;
  if (version === "" || channel === "") throw new Error("RELEASE_VERSION and RELEASE_CHANNEL name what the run releases, and one is empty");
  const folder = resolve(directory);
  const manifest = readKernelsManifest(folder);
  if (manifest === null) throw new Error(`${folder} has no ${KERNELS_PACKAGES_FILE}: the package job packs the kernels packages`);
  if (manifest.version !== version) throw new Error(`${folder} holds the kernels packages of ${manifest.version}, and the run releases ${version}`);
  await publishKernelsPackages(manifest, channel, {
    exists: npmKnows,
    publish: (file, distTag) => publish(join(folder, file), distTag),
    log: (line) => console.log(line),
  });
  console.log(`npm has the ${manifest.packages.length} GPU kernels packages of ${version}: core can be published.`);
}

const USAGE = "usage: kernels/packages.mjs pack --from <folder> --out <folder> | publish <folder> | specs <folder> [<dist-tag>]";

/** Whether Node was started on this file (engine/release.mjs's `startedOnThisFile`). */
function startedOnThisFile() {
  if (process.argv[1] === undefined) return false;
  try {
    return realpathSync(fileURLToPath(import.meta.url)) === realpathSync(process.argv[1]);
  } catch {
    return false;
  }
}

if (startedOnThisFile()) {
  const [mode, ...rest] = process.argv.slice(2);
  try {
    if (mode === "pack") {
      const { values } = parseArgs({ args: rest, options: { from: { type: "string" }, out: { type: "string" } } });
      if (values.from === undefined || values.out === undefined) throw new Error(USAGE);
      const manifest = packKernelsPackages({ from: resolve(values.from), out: resolve(values.out) });
      for (const { name, file } of manifest.packages) console.log(`${name}: ${file}`);
    } else if (mode === "publish" && rest[0] !== undefined) {
      await publishFolder(rest[0]);
    } else if (mode === "specs" && rest[0] !== undefined) {
      const folder = resolve(rest[0]);
      const manifest = readKernelsManifest(folder);
      if (manifest === null) throw new Error(`${folder} has no ${KERNELS_PACKAGES_FILE}: the package job packs the kernels packages`);
      console.log(kernelsSpecs(manifest, rest[1]).join(" "));
    } else {
      process.stderr.write(`${USAGE}\n`);
      process.exit(2);
    }
  } catch (error) {
    console.log(`::error title=GPU kernels packages::${error instanceof Error ? error.message : String(error)}. This run publishes no core.`);
    process.exit(1);
  }
}
