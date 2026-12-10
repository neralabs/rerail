/**
 * A local build of core: the tarballs package.yml packs (core's and its engine packages'), described as a registry
 * holds a version once it is published to `next`. `npm run journeys -- --build <folder>` indexes the folder once
 * ({@link indexBuild}) and every sandbox's candidate registry serves that index beside npmjs's own packages
 * (candidate-registry.ts), so the journeys install a build no registry has as people install a release: `npx` from a
 * registry, the managed install, and its `npm audit signatures` step.
 *
 * That step is why each version is signed. The index holds a key pair's public half, which the candidate registry adds
 * to the keys npmjs lists (`/-/npm/v1/keys`), and each version's registry signature made with the private half, which
 * is dropped once the index is written. Nothing is published, and the key signs nothing but this index.
 */
import { execFileSync } from "node:child_process";
import { createHash, generateKeyPairSync, sign, type KeyObject } from "node:crypto";
import { readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { CORE_PACKAGE } from "../candidate-set.js";

/** A key a registry signs its packages with, as `/-/npm/v1/keys` lists it. */
export interface RegistryKey {
  expires: null;
  keyid: string;
  keytype: string;
  scheme: string;
  key: string;
}

/** One package of the build: its tarball, and its version's entry in the package's packument. */
export interface BuildPackage {
  name: string;
  version: string;
  /** The tarball's absolute path. */
  file: string;
  size: number;
  /** The packed package.json with what a registry adds on publish: `_id`, `dist`, and the marks npm reads before it fetches the tarball. */
  manifest: Record<string, unknown>;
}

export interface LocalBuild {
  /** Core's version in the build. */
  core: string;
  key: RegistryKey;
  /** When the build was indexed (ISO 8601): the time its versions were published, as far as a packument says. */
  indexedAt: string;
  packages: BuildPackage[];
}

/** A packument, as far as the candidate registry changes one. */
export interface PackumentDocument {
  "dist-tags"?: Record<string, string>;
  versions?: Record<string, unknown>;
  time?: Record<string, string>;
  [field: string]: unknown;
}

/** The id of the build's key: a name npmjs gives none of its own, whose ids are hashes of the keys. */
const KEY_ID = "SHA256:rerail-journeys-local-build";

const NPMJS = "https://registry.npmjs.org";

/** The scripts whose presence a registry marks on a version (`hasInstallScript`). */
const INSTALL_SCRIPTS = ["preinstall", "install", "postinstall"];

/**
 * What tar prints for `tarball`: its list of files (`-tzf`), or the text of `member` (`-xzOf`). tar runs in the
 * tarball's folder and gets its bare name: GNU tar, first on PATH in Git Bash on Windows, reads the `C:` of an absolute
 * path as a remote host (scripts/release/shrinkwrap-pack.mjs reads a tarball the same way). A tarball tar cannot read
 * throws.
 */
function tar(mode: "-tzf" | "-xzOf", tarball: string, member?: string): string {
  try {
    return execFileSync("tar", [mode, basename(tarball), ...(member === undefined ? [] : [member])], { cwd: dirname(tarball), encoding: "utf8", maxBuffer: 64 * 1024 * 1024, stdio: ["ignore", "pipe", "pipe"] });
  } catch (error) {
    const said = String((error as { stderr?: unknown }).stderr ?? "").trim() || (error instanceof Error ? error.message : String(error));
    throw new Error(`${tarball} could not be read as a tarball: ${said}`);
  }
}

/** The files `tarball` packs, by their paths in it. */
function packedFiles(tarball: string): Set<string> {
  return new Set(tar("-tzf", tarball).split(/\r?\n/u).filter((path) => path !== ""));
}

/**
 * The text of `file` in the package `tarball` packs, or undefined when it packs none, which `packed` (its files) says:
 * a failure of tar's is never read as a missing file.
 */
function packedText(tarball: string, packed: Set<string>, file: string): string | undefined {
  return packed.has(`package/${file}`) ? tar("-xzOf", tarball, `package/${file}`) : undefined;
}

/** The tarball's file name as npm names a published one: the package's name without its scope, and the version. */
function publishedFileName(name: string, version: string): string {
  return `${name.slice(name.indexOf("/") + 1)}-${version}.tgz`;
}

/** The path a registry serves the package's tarball at. */
export function tarballPath(built: Pick<BuildPackage, "name" | "version">): string {
  return `/${built.name}/-/${publishedFileName(built.name, built.version)}`;
}

/** The marks a registry sets on a version from what its tarball holds, which npm reads before fetching the tarball. */
function publishMarks(packed: Set<string>, scripts: Record<string, unknown>): Record<string, true> {
  return {
    // npm reads a dependency's shrinkwrap only when its registry marks the version so, and core's pins its engine packages.
    ...(packed.has("package/npm-shrinkwrap.json") ? { _hasShrinkwrap: true as const } : {}),
    ...(INSTALL_SCRIPTS.some((script) => scripts[script] !== undefined) ? { hasInstallScript: true as const } : {}),
  };
}

/** One tarball of the build as a registry holds a published version, signed with `privateKey`. */
function indexTarball(tarball: string, privateKey: KeyObject): BuildPackage {
  const files = packedFiles(tarball);
  const text = packedText(tarball, files, "package.json");
  if (text === undefined) throw new Error(`${tarball} holds no package/package.json: it is not a tarball npm pack wrote`);
  const packed = JSON.parse(text) as { name: string; version: string; scripts?: Record<string, unknown> };
  const bytes = readFileSync(tarball);
  const integrity = `sha512-${createHash("sha512").update(bytes).digest("base64")}`;
  const { name, version } = packed;
  const manifest = {
    ...packed,
    _id: `${name}@${version}`,
    ...publishMarks(files, packed.scripts ?? {}),
    dist: {
      integrity,
      shasum: createHash("sha1").update(bytes).digest("hex"),
      // npmjs's own address, as in every packument it serves: npm asks its configured registry, a sandbox's candidate
      // registry, for a tarball npmjs's address names.
      tarball: `${NPMJS}${tarballPath(packed)}`,
      // What `npm audit signatures` verifies: the registry's signature of the package's name, version and integrity.
      signatures: [{ keyid: KEY_ID, sig: sign("sha256", Buffer.from(`${name}@${version}:${integrity}`), privateKey).toString("base64") }],
    },
  };
  return { name, version, file: tarball, size: statSync(tarball).size, manifest };
}

/**
 * Indexes the build in `folder`: every `*.tgz` there, each signed with a key made for this index. Throws unless the
 * folder holds core's tarball, since a build is a build of core.
 */
export function indexBuild(folder: string): LocalBuild {
  const root = resolve(folder);
  const { publicKey, privateKey } = generateKeyPairSync("ec", { namedCurve: "P-256" });
  const key: RegistryKey = { expires: null, keyid: KEY_ID, keytype: "ecdsa-sha2-nistp256", scheme: "ecdsa-sha2-nistp256", key: publicKey.export({ format: "der", type: "spki" }).toString("base64") };
  const packages = readdirSync(root).filter((name) => name.endsWith(".tgz")).sort().map((name) => indexTarball(join(root, name), privateKey));
  const core = packages.find((built) => built.name === CORE_PACKAGE);
  if (core === undefined) throw new Error(`${root} holds no tarball of ${CORE_PACKAGE}: --build takes the folder package.yml uploads as rerail-package (core's tarball and its engine packages')`);
  return { core: core.version, key, indexedAt: new Date().toISOString(), packages };
}

export function writeBuild(build: LocalBuild, file: string): void {
  writeFileSync(file, `${JSON.stringify(build, null, 2)}\n`);
}

export function readBuild(file: string): LocalBuild {
  return JSON.parse(readFileSync(file, "utf8")) as LocalBuild;
}

/**
 * The packument of `built`'s package with the build's version added, as npmjs would serve it once the version is
 * published to `next`; `packument` is npmjs's own, or undefined for a package npmjs has none of.
 */
export function withBuildVersion(packument: PackumentDocument | undefined, built: BuildPackage, publishedAt: string): PackumentDocument {
  const published = packument ?? { _id: built.name, name: built.name };
  return {
    ...published,
    versions: { ...published.versions, [built.version]: built.manifest },
    "dist-tags": { ...published["dist-tags"], next: built.version },
    // Only a full packument lists times; the one npm installs from does not.
    ...(published.time === undefined ? {} : { time: { ...published.time, [built.version]: publishedAt, modified: publishedAt } }),
  };
}

/** The registry's signing keys (`/-/npm/v1/keys`) with the build's key added; `listed` is npmjs's answer, or undefined for none. */
export function withBuildKey(listed: { keys?: unknown[] } | undefined, key: RegistryKey): { keys: unknown[] } {
  return { ...listed, keys: [...(listed?.keys ?? []), key] };
}
