/**
 * A working-tree scan's findings in Rerail's history (decision 0801, item 3): `rerail scan` records them with origin
 * `scan`, the daemon's scan at a session's end with origin `state`. Each audit the scan ran becomes one audit the
 * repository owns, each of its findings with its fingerprint and whether the merge base with the default branch holds
 * it (`atMergeBase`): only the findings the branch introduced count in rule and repository figures, and never in a
 * session's.
 *
 * A finding merges with an agent's finding of the same place by decision 0793's identity: the rule, the checkout and
 * the clause, path, span and code. So each finding is recorded as the daemon records it, the engine's span with its
 * bytes: a `.rerail` policy's span, which the scan reports by line and column alone, is read back from the file.
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { AuditInput, AuditOrigin } from "./audit.js";
import { SqliteAuditStore } from "./audit-store.js";
import type { CodeRuleSourceSpan, CodeRuleViolation } from "../code-rule/code-rule.js";
import { recordsAuditFacts } from "../storage/audit-history.js";
import { openRerailDatabaseAsIs } from "../storage/database.js";
import { lookupCheckout } from "../catalog/repository-registry.js";

/** Where one finding of a scan's report came from: the audit that found it, and the violation as that audit has it. */
interface FindingSource {
  /** The audit, shared by all its findings: one recorded audit each. */
  readonly audit: Omit<AuditInput, "sessionId">;
  readonly violation: CodeRuleViolation;
}

/**
 * Where each finding of one scan of a working tree came from, filled by the scan (`HeadlessScanOptions.findingSources`)
 * for {@link recordScanFindings}: by the finding's own object, which the report holds.
 */
export class FindingSources {
  // not checkout-keyed: a scan's report's finding objects, of one scan of one checkout
  readonly #sources = new Map<object, FindingSource>();

  /** Remembers where `finding`, one violation of the scan's report, came from. */
  remember(finding: object, source: FindingSource): void {
    this.#sources.set(finding, source);
  }

  /** Where `finding` came from; undefined for a finding the scan reported but the history does not take. */
  of(finding: object): FindingSource | undefined {
    return this.#sources.get(finding);
  }
}

/** A 1-based line and column, the column counted in bytes, as a scan reports a position. */
interface Position { readonly line: number; readonly column: number }

/**
 * The engine's span (0-based lines and byte columns, byte offsets, ends exclusive) of `start` to `end` in `text`;
 * undefined where a position is not in it.
 */
export function sourceSpanOf(text: Buffer, start: Position, end: Position): CodeRuleSourceSpan | undefined {
  const lineStarts = [0];
  for (let index = text.indexOf(10); index !== -1; index = text.indexOf(10, index + 1)) lineStarts.push(index + 1);
  const byteAt = ({ line, column }: Position): number | undefined => {
    const lineStart = lineStarts[line - 1];
    const byte = lineStart === undefined ? undefined : lineStart + column - 1;
    return byte === undefined || column < 1 || byte > text.length ? undefined : byte;
  };
  const startByte = byteAt(start), endByte = byteAt(end);
  if (startByte === undefined || endByte === undefined || endByte < startByte) return undefined;
  // In the order of the native run's findings, which name their keys alphabetically: a violation's identity holds its
  // span as JSON text.
  return { endByte, endColumn: end.column - 1, endLine: end.line - 1, startByte, startColumn: start.column - 1, startLine: start.line - 1 };
}

/** Each file of a checkout, read once. */
export function fileReader(root: string): (path: string) => Buffer | undefined {
  const read = new Map<string, Buffer | undefined>();
  return path => {
    if (!read.has(path)) {
      try { read.set(path, readFileSync(join(root, path))); } catch { read.set(path, undefined); }
    }
    return read.get(path);
  };
}

/** What a scan's report says of its findings, as {@link recordScanFindings} reads it. */
interface ScannedFindings {
  readonly status: string;
  readonly rulesSource: { readonly kind: string } | null;
  readonly mergeBase?: { readonly status: string } | null;
  readonly violations: readonly { readonly fingerprint: string; readonly introduced?: boolean }[];
}

/**
 * Records the findings of `report`, a completed scan of a working tree, whose sources the scan put in `sources`, in the
 * database at `databasePath` with `origin`: one audit for each audit of the scan with findings, under `sessionId`, the
 * scan's id (no session owns them). A finding with no `introduced`, as where there is no default branch, is the merge
 * base's: nothing is introduced. Records nothing for a scan the history does not take (`recordable`), or in a file
 * never set up; throws, changing nothing, for a file an earlier build left, which the daemon's start upgrades. Waits
 * while another process, as the daemon, holds the write lock, as long as a record may wait. Returns how many audits it
 * recorded; throws when one could not be written.
 */
export async function recordScanFindings(
  report: ScannedFindings, sources: FindingSources, databasePath: string, origin: Extract<AuditOrigin, "scan" | "state">, sessionId: string,
): Promise<number> {
  const byAudit = recordable(report) ? findingsByAudit(report, sources) : new Map();
  if (byAudit.size === 0) return 0;
  const database = openRerailDatabaseAsIs(databasePath);
  // Checked before the store's writer opens its connection, which would set the file's journal mode.
  if (!recordsAuditFacts(database.$client)) {
    database.$client.close();
    return 0;
  }
  const store = new SqliteAuditStore(databasePath, database, "owned");
  try {
    const started = [...byAudit].flatMap(([audit, violations]) => {
      // The repository a checkout is recorded under owns its audits: one Rerail has no record of has no history.
      const workspaceRoot = lookupCheckout(database, audit.workspaceRoot)?.checkoutPath;
      if (workspaceRoot === undefined) return [];
      const auditId = store.start({ ...audit, workspaceRoot, sessionId, owner: "repository", mode: "log", origin });
      store.finish(auditId, { status: "completed", violations });
      return [auditId];
    });
    if (started.length === 0) return 0;
    const recorded = (await store.finishedOf(started)).length;
    if (recorded < started.length) throw new Error(`${started.length - recorded} of ${started.length} audits were not written: the database's write lock stayed held past what a record may wait`);
    return recorded;
  } finally {
    store.close();
  }
}

/**
 * Whether `report` is a scan whose findings the history takes: it completed, its comparison with the merge base did not
 * fail, and it ran the Rerail home's configuration, the rules and settings the daemon's sessions run. A scan of the
 * packs a repository declares, of `--pack` or of `--rules-ref` ran other rules, or rules a person turned off.
 */
function recordable(report: ScannedFindings): boolean {
  return report.status === "completed" && report.mergeBase?.status !== "failed" && report.rulesSource?.kind === "home";
}

/** The violations of `report`'s findings by the audit that found them, each with its fingerprint and `atMergeBase`. */
function findingsByAudit(report: ScannedFindings, sources: FindingSources): Map<FindingSource["audit"], CodeRuleViolation[]> {
  const byAudit = new Map<FindingSource["audit"], CodeRuleViolation[]>();
  for (const finding of report.violations) {
    const source = sources.of(finding);
    if (source === undefined) continue;
    const violations = byAudit.get(source.audit) ?? [];
    violations.push({ ...source.violation, fingerprint: finding.fingerprint, atMergeBase: finding.introduced !== true });
    byAudit.set(source.audit, violations);
  }
  return byAudit;
}
