import { appendFileSync } from "node:fs";

const reportedJournals = new Set<string>();

function reportJournalWriteFailure(path: string, error: unknown): void {
  if (!reportedJournals.has(path)) {
    reportedJournals.add(path);
    const reason = error instanceof Error ? error.message : String(error);
    process.stderr.write(`rerail: cannot append to journal ${path}: ${reason}\n`);
  }
}

export function appendJournal(path: string, line: string): void {
  try {
    appendFileSync(path, `${line}\n`);
  } catch (error) {
    reportJournalWriteFailure(path, error);
  }
}
