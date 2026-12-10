import { readFileSync } from "node:fs";

export interface Manifest {
  readonly name: string;
  readonly rules: readonly string[];
}

/** Manifests read once per path; a manifest that does not read is not kept, so the next read tries again and says why. */
export class ManifestCache {
  readonly #manifests = new Map<string, Manifest>();

  read(path: string): Manifest | undefined {
    if (this.#manifests.has(path)) return this.#manifests.get(path);
    try {
      const manifest = JSON.parse(readFileSync(path, "utf8")) as Manifest;
      this.#manifests.set(path, manifest);
      return manifest;
    } catch (error) {
      process.stderr.write(`rerail: cannot read the manifest ${path}: ${error instanceof Error ? error.message : String(error)}\n`);
      return undefined;
    }
  }

  forget(path: string): void {
    this.#manifests.delete(path);
  }
}
