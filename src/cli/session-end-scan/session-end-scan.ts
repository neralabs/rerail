/**
 * The scan the daemon runs of a checkout's working tree when a session there ends (decision 0801, item 3), in a child
 * process it starts (`runtime/daemon/session-end-scans.ts`): what changed since the merge base of `HEAD` with the
 * default branch, under the rules and settings of the daemon's Rerail home, recorded in its database with origin
 * `state`. Changes no agent made reach the history this way, and only this way.
 */
import { mergeBaseOf } from "../../engine/audit/merge-base.js";
import { FindingSources, recordScanFindings } from "../../engine/audit/scan-history.js";
import { leaveInheritedRepository } from "../../engine/git.js";
import type { SessionEndScanPayload } from "../../runtime/daemon/session-end-scans.js";
import { runHeadlessScan } from "../headless-scan.js";

/**
 * Scans `payload.checkout` and records its findings: how many audits it recorded, none where the checkout has no
 * default branch or shares no history with it (nothing can be introduced). Throws when the scan or the record failed.
 */
export async function runSessionEndScan(payload: SessionEndScanPayload, version: string): Promise<number> {
  leaveInheritedRepository();
  const mergeBase = mergeBaseOf(payload.checkout);
  if (mergeBase === undefined) return 0;
  const findingSources = new FindingSources();
  const report = await runHeadlessScan({
    repo: payload.checkout, scope: "git-diff", base: mergeBase.ref, packs: [], rr: [], version,
    databasePath: payload.databasePath, homeConfiguration: true, ruleDocuments: new Map(), findingSources,
  });
  if (report.status !== "completed") throw new Error(`the scan ${report.status}: ${report.failures.map(failure => failure.message).join("; ") || "no failure recorded"}`);
  if (report.mergeBase?.status === "failed") throw new Error("the comparison with the merge base failed");
  return await recordScanFindings(report, findingSources, payload.databasePath, "state", `scan-${report.scanId}`);
}
