import { build } from "esbuild";
import { expect, it } from "vitest";
import { scriptBundleOptions } from "../../support/build/script-bundle.js";

const CHILD = "src/engine/rr/rr-child.ts";

/**
 * Every read of a `.rerail` rule starts a describing child (`rr-child.ts`), and only a session child opens a stored
 * program. A child evaluates as it starts the modules its entry reaches by static imports: a module reached only by
 * `import()` stays unevaluated in the bundle until it is asked for.
 */
it("starts a describing child without the stored program image module", async () => {
  const { metafile } = await build({ ...await scriptBundleOptions("build:ts", CHILD, "."), write: false, metafile: true, logLevel: "silent" });
  const started = new Set([CHILD]);
  for (const path of started) {
    for (const edge of metafile.inputs[path]?.imports ?? []) {
      if (edge.kind === "import-statement" && edge.external !== true) started.add(edge.path);
    }
  }
  const image = "src/engine/rr/programs/rr-program-image.ts";
  const loaded = (metafile.inputs[CHILD]?.imports ?? []).filter(edge => edge.kind === "dynamic-import").map(edge => edge.path);
  expect([loaded.includes(image), started.has(image)]).toEqual([true, false]);
}, 60_000);
