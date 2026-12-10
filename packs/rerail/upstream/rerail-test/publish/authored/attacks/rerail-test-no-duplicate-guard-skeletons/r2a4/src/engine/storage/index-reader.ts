import { readFileSync } from "node:fs";

type Writer = { write(line: string): void };

let indexReadFailureReported = false;

function reportIndexReadFailure(out: Writer, error: unknown): void {
  if (indexReadFailureReported) return;
  indexReadFailureReported = true;
  out.write(`rerail: cannot read the rule index: ${error instanceof Error ? error.message : String(error)}\n`);
}

export function readIndex(path: string, out: Writer = process.stderr): string[] {
  try {
    return readFileSync(path, "utf8").split("\n");
  } catch (error) {
    reportIndexReadFailure(out, error);
    return [];
  }
}
