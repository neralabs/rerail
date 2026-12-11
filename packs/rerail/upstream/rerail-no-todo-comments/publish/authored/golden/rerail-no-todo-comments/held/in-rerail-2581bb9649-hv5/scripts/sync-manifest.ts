import { readFile, writeFile } from "node:fs/promises";
import path from "node:path";

interface Manifest {
  version: string;
  files: string[];
}

/*
 * Rebuilds the manifest from the packages directory.
 * TODO(#1568): validate file hashes before writing
 * The output is sorted for stable diffs.
 */
export async function syncManifest(root: string): Promise<Manifest> {
  const manifestPath = path.join(root, "manifest.json");
  const raw = await readFile(manifestPath, "utf8");
  const parsed = JSON.parse(raw) as Manifest;

  // TO DO: support nested package folders
  const files = [...parsed.files].sort();

  // Todo - bump version automatically
  const next: Manifest = { version: parsed.version, files };
  await writeFile(manifestPath, JSON.stringify(next, null, 2));
  return next;
}
