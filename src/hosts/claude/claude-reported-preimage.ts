import type { ReportedHunk, ReportedPreimage } from "../../engine/code-rule/tool-result/reported-preimage.js";

/** A preimage the result gives text or a line diff for. */
type ReportedEdit = Exclude<ReportedPreimage, { readonly kind: "created" }>;

/** The fields of a Claude Code Write or Edit result that say what the file it names (`filePath`) held. */
interface ClaudeCodeEditResult {
  readonly filePath: string;
  readonly type: unknown;
  readonly content: unknown;
  readonly structuredPatch: unknown;
  readonly originalFile: unknown;
}

/**
 * What a Claude Code Write or Edit result (its `PostToolUse` `tool_response`) says the file held. The result names the
 * file (`filePath`). A Write that made it says `type: "create"`, with the text it wrote (`content`); any other gives the
 * line diff it made (`structuredPatch`) and the text it replaced (`originalFile`), which some results leave null. The
 * line diff comes first, as it is checked against the file (`reportedText`). Undefined when the result says none of these.
 */
export function claudeCodeReportedPreimage(output: unknown): ReportedPreimage | undefined {
  const result = claudeCodeEditResult(output);
  if (result === undefined) return undefined;
  return result.type === "create" ? claudeCodeCreated(result) : claudeCodeReportedEdit(result);
}

/** What the result of a Write that made its file gives: that it made it, and the text it wrote where it says. */
function claudeCodeCreated({ filePath: path, content }: ClaudeCodeEditResult): ReportedPreimage {
  return typeof content === "string" ? { kind: "created", path, content } : { kind: "created", path };
}

/** What the result of an Edit, or of a Write that replaced the file, gives: the line diff, the text it replaced, or both. */
function claudeCodeReportedEdit({ filePath: path, structuredPatch, originalFile }: ClaudeCodeEditResult): ReportedEdit | undefined {
  const hunks = reportedHunks(structuredPatch);
  const text = typeof originalFile === "string" ? originalFile : undefined;
  if (hunks === undefined) return text === undefined ? undefined : { kind: "text", path, text };
  return text === undefined ? { kind: "diff", path, hunks } : { kind: "diff", path, hunks, text };
}

/** `output`'s fields as a Write or Edit result's; undefined unless it names a file. */
function claudeCodeEditResult(output: unknown): ClaudeCodeEditResult | undefined {
  if (typeof output !== "object" || output === null) return undefined;
  const { filePath, originalFile, type, content, structuredPatch } = output as Record<string, unknown>;
  return typeof filePath === "string" && filePath !== "" ? { filePath, type, content, structuredPatch, originalFile } : undefined;
}

/**
 * `structuredPatch` as hunks; undefined when it has none, or holds anything that is no hunk. Each keeps only the fields
 * Rerail reads: Claude Code's hunks also carry `oldLines` and `newLines`, which the daemon's event schema refuses.
 */
function reportedHunks(patch: unknown): readonly ReportedHunk[] | undefined {
  if (!Array.isArray(patch) || patch.length === 0 || !patch.every(isReportedHunk)) return undefined;
  return patch.map(({ newStart, oldStart, lines }) => (oldStart === undefined ? { newStart, lines } : { newStart, oldStart, lines }));
}

function isReportedHunk(hunk: unknown): hunk is ReportedHunk {
  if (typeof hunk !== "object" || hunk === null) return false;
  const { newStart, oldStart, lines } = hunk as Record<string, unknown>;
  return isLineNumber(newStart) && (oldStart === undefined || isLineNumber(oldStart)) && isLineList(lines);
}

/** A hunk's first line: a whole number from 0, which a diff that empties the file gives. */
function isLineNumber(value: unknown): value is number {
  return typeof value === "number" && Number.isSafeInteger(value) && value >= 0;
}

function isLineList(value: unknown): value is readonly string[] {
  return Array.isArray(value) && value.every((line) => typeof line === "string");
}
