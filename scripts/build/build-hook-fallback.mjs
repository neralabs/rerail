import { stat } from "node:fs/promises";
import { build } from "esbuild";
import { ENTRY_POINTS } from "../../dist/engine/package-root.js";

// Use the same path here and in the hook's lazy import. esbuild doesn't see that import.
const outfile = ENTRY_POINTS.hookFallback;
await build({
  entryPoints: ["src/harness/hook-fallback.ts"],
  bundle: true,
  platform: "node",
  target: "node22",
  format: "esm",
  external: ["better-sqlite3"],
  outfile,
});
if (!(await stat(outfile)).isFile()) throw new Error(`Missing hook fallback bundle: ${outfile}`);
