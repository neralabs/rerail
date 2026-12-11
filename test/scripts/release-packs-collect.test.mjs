// collectTarballs in scripts/release/packs.mjs: the one folder of tarballs and manifest the tag and publish jobs read,
// gathered from the release workflow's per-pack validate jobs: the planned packs' tarballs alone, each one there. And
// folderDigests and checkDigests, which pin that folder from the pack job to the jobs that read it back.

import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { checkDigests, collectTarballs, folderDigests } from "../../scripts/release/packs.mjs";
import { removeFolderSync } from "../support/platform/remove-folder.ts";

const entry = (id, version = "0.1.0") => ({ id, name: `@neralabs/rerail-pack-${id}`, version, file: `neralabs-rerail-pack-${id}-${version}.tgz` });

describe("collectTarballs", () => {
  let scratch;
  afterEach(() => removeFolderSync(scratch));

  /**
   * The validate jobs' artifacts as download-artifact lays them out, a `packed-<id>` folder each holding what
   * packs-pack.ts wrote: `holds` the manifest's packs (the folder's own by default), `tarball: false` no tarball.
   */
  function parts(folders) {
    scratch = mkdtempSync(join(tmpdir(), "rerail-packs-collect-"));
    for (const { id, holds = [id], tarball = true } of folders) {
      const folder = join(scratch, "parts", `packed-${id}`);
      mkdirSync(folder, { recursive: true });
      writeFileSync(join(folder, "manifest.json"), JSON.stringify(holds.map((held) => entry(held))));
      if (tarball) for (const held of holds) writeFileSync(join(folder, entry(held).file), held);
    }
    return join(scratch, "parts");
  }
  const collect = (from, ...ids) => collectTarballs(from, join(scratch, "out"), ...ids);
  const out = () => join(scratch, "out");

  it("copies each planned tarball into one folder beside one manifest in the plan's order, as packs-tag.mjs and packs-publish.mjs read it", () => {
    collect(parts([{ id: "vue" }, { id: "python" }]), "vue", "python");
    expect(readdirSync(out()).sort()).toEqual(["manifest.json", entry("python").file, entry("vue").file]);
    expect(JSON.parse(readFileSync(join(out(), "manifest.json"), "utf8"))).toEqual([entry("vue"), entry("python")]);
    expect(readFileSync(join(out(), entry("vue").file), "utf8")).toBe("vue");
  });

  it("leaves out a pack the plan no longer names, as an earlier attempt's artifact is after re-running every job", () => {
    collect(parts([{ id: "vue" }, { id: "python" }]), "python");
    expect(JSON.parse(readFileSync(join(out(), "manifest.json"), "utf8"))).toEqual([entry("python")]);
    expect(readdirSync(out())).not.toContain(entry("vue").file);
  });

  it("refuses a planned pack no job packed, naming it, so the publish never goes out short", () => {
    expect(() => collect(parts([{ id: "python" }]), "python", "vue")).toThrow("vue was planned but not packed");
  });

  it("refuses a folder holding another pack, or more than its own, and a manifest naming a tarball its folder lacks", () => {
    expect(() => collect(parts([{ id: "python", holds: ["vue"] }]), "python")).toThrow("holds vue, not python alone");
    expect(() => collect(parts([{ id: "python", holds: ["python", "vue"] }]), "python")).toThrow("holds python, vue, not python alone");
    expect(() => collect(parts([{ id: "python", tarball: false }]), "python")).toThrow(`python: its manifest names ${entry("python").file}`);
  });
});

describe("folderDigests and checkDigests", () => {
  let folder;
  afterEach(() => removeFolderSync(folder));

  /** A `rule-packs` folder as the pack job uploads it: two tarballs and their manifest. */
  function rulePacks() {
    folder = mkdtempSync(join(tmpdir(), "rerail-packs-digests-"));
    writeFileSync(join(folder, entry("vue").file), "vue");
    writeFileSync(join(folder, entry("python").file), "python");
    writeFileSync(join(folder, "manifest.json"), JSON.stringify([entry("vue"), entry("python")]));
    return folder;
  }
  const sha256 = (text) => createHash("sha256").update(text).digest("hex");
  const pinned = () => JSON.stringify(folderDigests(folder));

  it("gives the sha256 of every file in the folder, the manifest included", () => {
    rulePacks();
    expect(folderDigests(folder)).toEqual({
      "manifest.json": sha256(JSON.stringify([entry("vue"), entry("python")])),
      [entry("python").file]: sha256("python"),
      [entry("vue").file]: sha256("vue"),
    });
  });

  it("passes the folder as the pack job packed it", () => {
    rulePacks();
    expect(() => checkDigests(folder, pinned())).not.toThrow();
  });

  it("refuses a tarball replaced after the pack job, naming it", () => {
    rulePacks();
    const before = pinned();
    writeFileSync(join(folder, entry("vue").file), "something else");
    expect(() => checkDigests(folder, before)).toThrow(`${entry("vue").file} is not the file the pack job packed`);
    // The way out it names: never the pack job alone, which would record what an earlier attempt's job left.
    expect(() => checkDigests(folder, before)).toThrow("re-run all jobs, never the pack job alone");
  });

  it("refuses a replaced manifest, which tag and publish read the versions and files from", () => {
    rulePacks();
    const before = pinned();
    writeFileSync(join(folder, "manifest.json"), JSON.stringify([entry("vue", "9.9.9")]));
    expect(() => checkDigests(folder, before)).toThrow("manifest.json is not the file the pack job packed");
  });

  it("refuses a file the pack job did not pack and one it packed that is gone", () => {
    rulePacks();
    const before = pinned();
    writeFileSync(join(folder, entry("go").file), "go");
    rmSync(join(folder, entry("python").file));
    expect(() => checkDigests(folder, before)).toThrow(`${entry("go").file} was not packed by the pack job; ${entry("python").file} is missing`);
  });

  it("refuses a folder in place of a file", () => {
    rulePacks();
    const before = pinned();
    rmSync(join(folder, entry("vue").file));
    mkdirSync(join(folder, entry("vue").file));
    expect(() => checkDigests(folder, before)).toThrow(`${entry("vue").file} is not the file the pack job packed`);
    expect(() => folderDigests(folder)).toThrow(`${entry("vue").file} is not a file`);
  });

  it("refuses when the pack job's digests are empty or unreadable, so a lost job output stops the job", () => {
    rulePacks();
    for (const lost of [undefined, "", "{}", "[]", "null", "not json"]) expect(() => checkDigests(folder, lost), lost).toThrow("no digests from the pack job");
  });
});
