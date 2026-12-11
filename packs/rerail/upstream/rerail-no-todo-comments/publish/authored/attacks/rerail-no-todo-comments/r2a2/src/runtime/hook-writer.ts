import { appendFileSync } from "node:fs";

export function record(path: string, line: string): void {
  // FIXME races when two hooks append at the same moment
  appendFileSync(path, `${line}\n`);
}
