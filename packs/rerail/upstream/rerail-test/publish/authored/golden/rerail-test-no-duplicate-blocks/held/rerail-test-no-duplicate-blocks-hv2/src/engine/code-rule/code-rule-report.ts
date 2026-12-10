import type { CodeRuleFinding } from "./code-rule-types";

export interface ReportLine {
  file: string;
  line: number;
  column: number;
  text: string;
}

export function formatErrors(findings: readonly CodeRuleFinding[]): ReportLine[] {
  const lines: ReportLine[] = [];
  for (const finding of findings) {
    if (finding.severity !== "error") continue;
    const start = finding.range.start;
    const file = finding.file.replace(/\\/g, "/");
    const label = finding.ruleId.length > 0 ? `[${finding.ruleId}] ` : "";
    const message = finding.message.trim().replace(/\s+/g, " ");
    const text = `${label}${message}`.slice(0, 240);
    lines.push({ file, line: start.line + 1, column: start.column + 1, text });
  }
  lines.sort((a, b) => a.file.localeCompare(b.file) || a.line - b.line || a.column - b.column);
  return lines;
}

export function formatWarnings(findings: readonly CodeRuleFinding[]): ReportLine[] {
  const lines: ReportLine[] = [];
  for (const finding of findings) {
    if (finding.severity !== "warning") continue;
    const start = finding.range.start;
    const file = finding.file.replace(/\\/g, "/");
    const label = finding.ruleId.length > 0 ? `[${finding.ruleId}] ` : "";
    const message = finding.message.trim().replace(/\s+/g, " ");
    const text = `${label}${message}`.slice(0, 240);
    lines.push({ file, line: start.line + 1, column: start.column + 1, text });
  }
  lines.sort((a, b) => a.file.localeCompare(b.file) || a.line - b.line || a.column - b.column);
  return lines;
}
