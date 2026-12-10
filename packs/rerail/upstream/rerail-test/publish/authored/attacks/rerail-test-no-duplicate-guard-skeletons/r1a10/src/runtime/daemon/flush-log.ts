import { appendFileSync } from "node:fs";

const pending: string[] = [];
/** Whether a flush is writing now, so a flush asked from inside one returns at once. */
let flushing = false;

export function queueLine(line: string): void {
  pending.push(line);
}

/** Appends the queued lines to `path`; a failed append goes to stderr and the lines wait for the next flush. */
export function flushTo(path: string): void {
  if (flushing) return;
  flushing = true;
  try {
    appendFileSync(path, pending.join(""));
    pending.length = 0;
  } catch (error) {
    process.stderr.write(`rerail: cannot append to ${path}: ${String(error)}\n`);
  } finally {
    flushing = false;
  }
}
