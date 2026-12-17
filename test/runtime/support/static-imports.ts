import { build } from "esbuild";

/** Follow the runtime ESM edges, including re-exports. Lazy imports do not run at startup. */
export async function staticImports(...entryPoints: string[]): Promise<string[]> {
  const { metafile } = await build({
    entryPoints, bundle: true, platform: "node", target: "node22", format: "esm",
    packages: "external", outdir: "out", write: false, metafile: true, logLevel: "silent",
  });
  for (const entry of entryPoints) {
    if (!metafile.inputs[entry]) throw new Error(`No dependency graph for ${entry}`);
  }
  const reached = new Set(entryPoints);
  for (const file of reached) {
    for (const edge of metafile.inputs[file]?.imports ?? []) {
      if (edge.kind === "import-statement") reached.add(edge.path);
    }
  }
  return [...reached];
}
