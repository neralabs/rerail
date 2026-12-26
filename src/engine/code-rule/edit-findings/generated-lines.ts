/**
 * Which of a file's violations an edit generated: in `ai-output` scope those on the lines the edit wrote since an
 * earlier text of the file (its preimage), in any other scope the whole file's. Every path that turns an edit's
 * findings into what the agent is told shares this choice: the native evaluation and the `.rerail` runs.
 */
import { diffLines } from "diff";
import type { AuditScope } from "../../audit/audit.js";
import type { CodeRuleEdit, CodeRuleViolation } from "../code-rule.js";

type ByteRange = { start: number; end: number };

/** The earlier source an ai-output edit's generated lines are measured from. */
export type ReportBase = Pick<CodeRuleEdit, "previousText" | "previousReadError">;

function generatedRanges(previousText: string, generatedText: string): ByteRange[] {
  const ranges: ByteRange[] = [];
  let offset = 0;
  for (const change of diffLines(previousText, generatedText)) {
    const bytes = Buffer.byteLength(change.value);
    if (change.added) ranges.push({ start: offset, end: offset + bytes });
    if (!change.removed) offset += bytes;
  }
  return ranges;
}

/**
 * Byte ranges in `diskText` corresponding to lines this edit added (`previousText -> generatedText`) that survived
 * unchanged after another writer modified the file on disk (`generatedText -> diskText`).
 */
function projectedGeneratedRanges(previousText: string, generatedText: string, diskText: string): ByteRange[] {
  const ranges = generatedRanges(previousText, generatedText);
  if (ranges.length === 0) return ranges;
  const projected: ByteRange[] = [];
  let genOffset = 0;
  let diskOffset = 0;
  for (const change of diffLines(generatedText, diskText)) {
    const bytes = Buffer.byteLength(change.value);
    if (change.added) diskOffset += bytes;
    else if (change.removed) genOffset += bytes;
    else {
      projectHunk(ranges, projected, { start: genOffset, end: genOffset + bytes }, diskOffset - genOffset);
      genOffset += bytes;
      diskOffset += bytes;
    }
  }
  return projected;
}

/** Only the overlap with this unchanged hunk belongs to the session on disk. */
function projectHunk(ranges: readonly ByteRange[], projected: ByteRange[], hunk: ByteRange, delta: number): void {
  for (const range of ranges) {
    const start = Math.max(range.start, hunk.start);
    const end = Math.min(range.end, hunk.end);
    if (start < end) projected.push({ start: start + delta, end: end + delta });
  }
}

/** Leave the tie's additions and replacements in the preimage: its evaluator already reported them.
 * Only unchanged lines the earlier writer added still need to count as generated on the next write. */
export function afterReportedTie(base: ReportBase, tie: CodeRuleEdit): ReportBase {
  const { previousText, generatedText } = tie;
  if (previousText === undefined || generatedText === undefined) return tie;
  const ranges = projectedGeneratedRanges(base.previousText ?? "", previousText, generatedText);
  const text = Buffer.from(generatedText);
  let kept = "";
  let at = 0;
  for (const { start, end } of ranges) {
    kept += text.toString("utf8", at, start);
    at = end;
  }
  return { previousText: kept + text.toString("utf8", at) };
}

/** Whether any generated lines of `edit` since `base` still survive unchanged in `diskText`. */
export function hasSurvivingGeneratedLines(scope: AuditScope, edit: CodeRuleEdit, base: ReportBase, diskText: string): boolean {
  if (reportsWholeFile(scope, edit, base)) return true;
  return projectedGeneratedRanges(base.previousText ?? "", edit.generatedText!, diskText).length > 0;
}

/**
 * Whether an ai-output edit generated `violation`: its span meets a generated range. A violation with no span is about
 * the whole file (a `file.path` match, a `file` query), which the edit generated only by creating the file.
 */
function generatedBy(violation: CodeRuleViolation, ranges: readonly ByteRange[], created: boolean): boolean {
  if (violation.span === undefined) return created;
  const { startByte, endByte } = violation.span;
  return ranges.some(({ start, end }) =>
    startByte === endByte ? start <= startByte && startByte <= end : startByte < end && start < endByte,
  );
}

/**
 * Whether the edit reports its whole file: in touched-files scope, for a deleted file, and where the text it wrote or
 * the earlier one is unknown (a shell write to a file the session never saw change and Git cannot supply).
 */
export function reportsWholeFile(scope: AuditScope, edit: CodeRuleEdit, base: ReportBase): boolean {
  return scope === "touched-files" || edit.deleted === true || edit.generatedText === undefined || base.previousReadError !== undefined;
}

/**
 * An edit's violations among `violations`: in touched-files scope every one in its file, otherwise those in the lines
 * it generated since `base` (its own preimage unless given), projected onto `diskText` when another writer modified
 * the file on disk while leaving some of this edit's lines intact.
 */
export function editViolations(
  scope: AuditScope,
  edit: CodeRuleEdit,
  violations: readonly CodeRuleViolation[],
  base: ReportBase = edit,
  diskText?: string,
): CodeRuleViolation[] {
  const pathViolations = violations.filter((violation) => violation.path === edit.path);
  if (reportsWholeFile(scope, edit, base)) return pathViolations;
  const ranges = diskText === undefined || diskText === edit.generatedText
    ? generatedRanges(base.previousText ?? "", edit.generatedText!)
    : projectedGeneratedRanges(base.previousText ?? "", edit.generatedText!, diskText);
  // A new file has no earlier text and no error reading one.
  const created = base.previousText === undefined;
  return pathViolations.filter((violation) => generatedBy(violation, ranges, created));
}
