// collectPacked and collectTarballs in scripts/release/packs.mjs: the one folder of tarballs and manifest the tag and
// publish jobs read, gathered from the release workflow's per-pack validate jobs, and refused unless it holds exactly
// the packs the plan named.

import { mkdirSync, mkdtempSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { collectPacked, collectTarballs } from "../../scripts/release/packs.mjs";
import { removeFolderSync } from "../support/platform/remove-folder.ts";

const entry = (id, version = "0.1.0") => ({ id, name: `@neralabs/rerail-pack-${id}`, version, file: `neralabs-rerail-pack-${id}-${version}.tgz` });
const part = (folder, ...ids) => ({ folder, manifest: ids.map((id) => entry(id)) });

describe("collectPacked", () => {
  it("joins each job's manifest into one, in the plan's order whatever order the jobs' folders come in", () => {
    const collected = collectPacked([part("packed-vue", "vue"), part("packed-python", "python"), part("packed-django", "django")], ["django", "python", "vue"]);
    expect(collected.map(({ entry: packed }) => packed.id)).toEqual(["django", "python", "vue"]);
    expect(collected[1]).toEqual({ folder: "packed-python", entry: entry("python") });
  });

  it("refuses a planned pack no job packed, naming it, so the publish never goes out short", () => {
    expect(() => collectPacked([part("packed-python", "python")], ["python", "vue"])).toThrow("vue was planned but not packed");
  });

  it("refuses a pack the plan did not name and a pack packed twice", () => {
    expect(() => collectPacked([part("packed-python", "python"), part("packed-vue", "vue")], ["python"])).toThrow("vue was packed but not planned");
    expect(() => collectPacked([part("a", "python"), part("b", "python")], ["python"])).toThrow("python was packed twice, in a and b");
  });
});

describe("collectTarballs", () => {
  let scratch;
  afterEach(() => removeFolderSync(scratch));

  /** A downloaded artifact folder per pack, as packs-pack.ts wrote it; `tarball: false` leaves the tarball out. */
  function parts(packs) {
    scratch = mkdtempSync(join(tmpdir(), "rerail-packs-collect-"));
    for (const { id, tarball = true } of packs) {
      const folder = join(scratch, "parts", `packed-${id}`);
      mkdirSync(folder, { recursive: true });
      writeFileSync(join(folder, "manifest.json"), JSON.stringify([entry(id)]));
      if (tarball) writeFileSync(join(folder, entry(id).file), id);
    }
    return join(scratch, "parts");
  }
  const collect = (from, ...ids) => collectTarballs(from, join(scratch, "out"), ...ids);

  it("copies every tarball into one folder beside one manifest, as packs-tag.mjs and packs-publish.mjs read it", () => {
    collect(parts([{ id: "vue" }, { id: "python" }]), "python", "vue");
    const out = join(scratch, "out");
    expect(readdirSync(out).sort()).toEqual(["manifest.json", entry("python").file, entry("vue").file]);
    expect(JSON.parse(readFileSync(join(out, "manifest.json"), "utf8"))).toEqual([entry("python"), entry("vue")]);
    expect(readFileSync(join(out, entry("vue").file), "utf8")).toBe("vue");
  });

  it("fails on a manifest naming a tarball its folder does not hold", () => {
    expect(() => collect(parts([{ id: "python", tarball: false }]), "python")).toThrow(`python: its manifest names ${entry("python").file}`);
  });
});
