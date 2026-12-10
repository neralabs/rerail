import type { AuditAttribution } from "../engine/storage/schema.js";

/**
 * The audit summary the HTTP API's `/v1/audits` route answers with. Frozen: clients built against v1 read exactly
 * these fields, so a change to the current shape never reaches them.
 */
export interface AuditSummaryV1 {
  readonly id: string;
  readonly sessionId: string | null;
  readonly repositoryId: string | null;
  readonly workspaceRoot: string;
  readonly startedAt: number;
  readonly finishedAt: number | null;
  readonly mode: "log" | "steer" | "block";
  readonly revision: number;
  readonly paths: readonly string[];
  readonly violationCount: number;
  readonly steered: boolean;
}

/** The current audit summary (`/v2/audits`): the v1 fields as they stand today, and the audit's attribution. */
export interface AuditSummary {
  readonly id: string;
  readonly sessionId: string | null;
  readonly repositoryId: string | null;
  readonly workspaceRoot: string;
  readonly startedAt: number;
  readonly finishedAt: number | null;
  readonly mode: "log" | "steer" | "block";
  readonly revision: number;
  readonly paths: readonly string[];
  readonly violationCount: number;
  readonly steered: boolean;
  readonly attribution: AuditAttribution | null;
}

/** The v1 view of a current summary: the attribution is left out. */
export function toV1(summary: AuditSummary): AuditSummaryV1 {
  const { attribution: _attribution, ...v1 } = summary;
  return v1;
}
