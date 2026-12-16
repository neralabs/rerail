// scripts/release/kernels/packages.mjs: the GPU kernels packages of a release (decision 0651). Each completed at core's
// version and packed, then published before core, every name asked first.

import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { KERNELS_PACKAGES_FILE, kernelsPackageJson, kernelsSpecs, packKernelsPackages, publishKernelsPackages, readKernelsManifest } from "../../scripts/release/kernels/packages.mjs";
import { removeFolderSync } from "../support/platform/remove-folder.ts";

const folders = [];
afterEach(() => {
  for (const folder of folders.splice(0)) removeFolderSync(folder);
});
const temporary = () => {
  const folder = mkdtempSync(join(tmpdir(), "rerail-kernels-release-"));
  folders.push(folder);
  return folder;
};

const CORE = JSON.parse(readFileSync("package.json", "utf8"));
const METAL = { name: "@neralabs/rerail-kernels-metal", os: ["darwin"], cpu: ["arm64"], files: ["gpu"] };

/** A folder as `rerail-engine kernels ship --package` leaves it: its package.json and one kernel. */
function shipped(from, packageJson) {
  const folder = join(from, packageJson.name.split("/")[1]);
  mkdirSync(join(folder, "gpu", "apple7"), { recursive: true });
  writeFileSync(join(folder, "gpu", "apple7", "0123.metallib"), "a kernel");
  writeFileSync(join(folder, "package.json"), JSON.stringify(packageJson));
}

describe("kernelsPackageJson", () => {
  it("keeps the engine table's name, os and cpu, at core's version, license and repository, and holds gpu/ alone", () => {
    expect(kernelsPackageJson(METAL, CORE)).toEqual({
      name: METAL.name,
      version: CORE.version,
      description: `Rerail's fixed GPU kernels, compiled ahead of time for macOS on arm64. Rerail's set-up installs the one a GPU needs; install ${CORE.name}, not this package.`,
      license: CORE.license,
      repository: CORE.repository,
      os: ["darwin"],
      cpu: ["arm64"],
      files: ["gpu", "NOTICE"],
      publishConfig: { access: "public" },
    });
  });

  it("refuses a name that is no kernels package's", () => {
    expect(() => kernelsPackageJson({ ...METAL, name: "@neralabs/rerail-engine-darwin-arm64" }, CORE)).toThrow("is no kernels package's name");
  });
});

describe("packKernelsPackages", () => {
  it("packs each shipped package at core's version beside a manifest that names its tarball", () => {
    const from = temporary();
    const out = temporary();
    shipped(from, METAL);
    shipped(from, { name: "@neralabs/rerail-kernels-cuda-sm8-linux", os: ["linux"], cpu: ["x64", "arm64"], files: ["gpu"] });
    const manifest = packKernelsPackages({ from, out });
    expect(manifest.packages.map(({ name }) => name).sort()).toEqual(["@neralabs/rerail-kernels-cuda-sm8-linux", METAL.name]);
    expect(readKernelsManifest(out)).toEqual(manifest);
    const metal = manifest.packages.find(({ name }) => name === METAL.name);
    // A relative name: Git for Windows' GNU tar reads the `C:` of an absolute path as a remote host.
    const listed = execFileSync("tar", ["-tzf", metal.file], { cwd: out, encoding: "utf8" }).trim().split(/\r?\n/u).sort();
    expect(listed).toEqual(["package/LICENSE", "package/NOTICE", "package/README.md", "package/gpu/apple7/0123.metallib", "package/package.json"]);
  });

  it("refuses a folder with no shipped package", () => {
    expect(() => packKernelsPackages({ from: temporary(), out: temporary() })).toThrow("holds no kernels package");
  });
});

describe("readKernelsManifest", () => {
  it("is null where no kernels packages were packed, and refuses a manifest whose tarball is gone", () => {
    const folder = temporary();
    expect(readKernelsManifest(folder)).toBeNull();
    writeFileSync(join(folder, KERNELS_PACKAGES_FILE), JSON.stringify({ version: "1.2.0", packages: [{ name: METAL.name, version: "1.2.0", file: "metal.tgz" }] }));
    expect(() => readKernelsManifest(folder)).toThrow("has no metal.tgz, which it lists for @neralabs/rerail-kernels-metal");
  });
});

describe("kernelsSpecs", () => {
  it("formats manifest entries with an optional dist-tag for dist-tags-check.mjs", () => {
    const manifest = {
      version: "0.3.1-canary.42",
      packages: [
        { name: METAL.name, version: "0.3.1-canary.42", file: "metal.tgz" },
        { name: "@neralabs/rerail-kernels-amd-cdna-linux", version: "0.3.1-canary.42", file: "cdna.tgz" },
      ],
    };
    expect(kernelsSpecs(manifest)).toEqual([
      "@neralabs/rerail-kernels-metal@0.3.1-canary.42",
      "@neralabs/rerail-kernels-amd-cdna-linux@0.3.1-canary.42",
    ]);
    expect(kernelsSpecs(manifest, "canary")).toEqual([
      "@neralabs/rerail-kernels-metal@0.3.1-canary.42:canary",
      "@neralabs/rerail-kernels-amd-cdna-linux@0.3.1-canary.42:canary",
    ]);
  });
});

describe("publishKernelsPackages", () => {
  const manifest = {
    version: "1.2.0",
    packages: [
      { name: METAL.name, version: "1.2.0", file: "metal.tgz" },
      { name: "@neralabs/rerail-kernels-amd-cdna-linux", version: "1.2.0", file: "cdna.tgz" },
    ],
  };
  const steps = (overrides = {}) => {
    const published = [];
    return {
      published,
      exists: async () => true,
      publish: (file, tag) => {
        published.push(`${file}:${tag}`);
        return { ok: true, output: "" };
      },
      log: () => {},
      ...overrides,
    };
  };

  it("publishes each package under the release's dist-tag", async () => {
    const run = steps();
    await publishKernelsPackages(manifest, "next", run);
    expect(run.published).toEqual(["metal.tgz:next", "cdna.tgz:next"]);
  });

  it("publishes nothing while a name was never published, and names each such one", async () => {
    const run = steps({ exists: async (name) => name === METAL.name });
    await expect(publishKernelsPackages(manifest, "next", run)).rejects.toThrow("First publish needed: npm has no public package named @neralabs/rerail-kernels-amd-cdna-linux.");
    expect(run.published).toEqual([]);
  });

  it("leaves a version npm already has, and fails on any other refusal", async () => {
    const again = steps({ publish: () => ({ ok: false, output: "npm error code E403\nnpm error You cannot publish over the previously published versions: 1.2.0." }) });
    await publishKernelsPackages(manifest, "next", again);
    const refused = steps({ publish: () => ({ ok: false, output: "npm error code E401" }) });
    await expect(publishKernelsPackages(manifest, "next", refused)).rejects.toThrow(`npm publish ${METAL.name}@1.2.0 failed`);
  });
});
