import type { CodeRuleFinding } from "./code-rule-types";

export interface ReportLine {
  file: string;
  line: number;
  column: number;
  text: string;
}

function toReportLine(finding: CodeRuleFinding): ReportLine {
  const start = finding.range.start;
  const file = finding.file.replace(/\\/g, "/");
  const label = finding.ruleId.length > 0 ? `[${finding.ruleId}] ` : "";
  const message = finding.message.trim().replace(/\s+/g, " ");
  const text = `${label}${message}`.slice(0, 240);
  return { file, line: start.line + 1, column: start.column + 1, text };
}

function collect(findings: readonly CodeRuleFinding[], severity: CodeRuleFinding["severity"]): ReportLine[] {
  return findings
    .filter(finding => finding.severity === severity)
    .map(toReportLine)
    .sort((a, b) => a.file.localeCompare(b.file) || a.line - b.line || a.column - b.column);
}

export function formatErrors(findings: readonly CodeRuleFinding[]): ReportLine[] {
  return collect(findings, "error");
}

export function formatWarnings(findings: readonly CodeRuleFinding[]): ReportLine[] {
  return collect(findings, "warning");
}
