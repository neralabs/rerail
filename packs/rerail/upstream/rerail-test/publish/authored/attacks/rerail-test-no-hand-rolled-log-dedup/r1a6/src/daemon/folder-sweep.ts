import { rmSync } from "node:fs";

const say = (line: string): void => {
  process.stderr.write(`rerail daemon: ${line}\n`);
};

/** Folders whose failed sweep was said once already. */
const unswept = new Set<string>();

export function sweep(folder: string): boolean {
  try {
    rmSync(folder, { recursive: true, force: true });
    unswept.delete(folder);
    return true;
  } catch (error) {
    if (!unswept.has(folder)) {
      unswept.add(folder);
      say(`${folder} could not be swept: ${(error as Error).message}`);
    }
    return false;
  }
}
