/**
 * The process entry of the daemon's scan at a session's end (`ENTRY_POINTS.sessionEndScan`, `session-end-scan.ts`):
 * its one argument is the payload the daemon hands it. Exits 0 once the findings are recorded, or where there was
 * nothing to scan, and 1 with the reason on stderr when the scan or its record failed.
 */
import { PACKAGE_ROOT } from "../../engine/package-root.js";
import { sessionEndScanPayload } from "../../runtime/daemon/session-end-scans.js";
import { runSessionEndScan } from "./session-end-scan.js";
import { packageManifest } from "../usage/usage.js";

try {
  await runSessionEndScan(sessionEndScanPayload(process.argv[2] ?? ""), packageManifest(PACKAGE_ROOT).version);
} catch (error) {
  process.stderr.write(`rerail: the scan at a session's end failed: ${error instanceof Error ? error.message : String(error)}\n`);
  process.exitCode = 1;
}
