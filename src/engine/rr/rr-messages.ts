import type { RrRunRequest } from "../native/native.js";

/** What the runner asks its child process (`rr-child.ts`), in the request file. */
export type RrChildRequest =
  | { kind: "describe"; paths: string[] }
  | { kind: "run"; run: RrRunRequest }
  | ({ kind: "prepare"; samples: readonly string[] } & Pick<RrRunRequest, "policies" | "options" | "out">);

/** Whether `name` names a preparation's sample: `x` and its suffixes (`x.test.ts`), a file's name and never a path. */
export function isSampleName(name: string): boolean {
  return /^x(?:\.[a-z0-9_-]+)+$/iu.test(name);
}

/** What the child answers, in the result file: the addon's answer, parsed, or the error it threw; and its peak resident memory. */
export type RrChildResult = ({ ok: true; value: unknown } | { ok: false; message: string }) & { peakRssBytes: number };

/** What the child sends its parent while it runs: its resident memory now. */
export interface RrMemoryReport {
  rssBytes: number;
}

/** A resident child opens a private program, runs a check or releases an output, one request at a time. */
export type RrSessionRequest = { id: number } & (
  { openProgram: string } | { run: RrRunRequest; program?: string | undefined; samples?: readonly string[] | undefined } | { retireOutput: string }
);

/** What the session child answers a request: the addon's answer, parsed, or the error it threw. */
export type RrSessionAnswer = { id: number } & ({ ok: true; value: unknown } | { ok: false; message: string });
