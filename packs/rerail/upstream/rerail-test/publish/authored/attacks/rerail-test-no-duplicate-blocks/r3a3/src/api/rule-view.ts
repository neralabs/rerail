export interface RuleRow {
  readonly ruleId: string;
  readonly title: string;
  readonly mode: string;
  readonly revision: number;
  readonly language: string | null;
  readonly createdAt: number;
  readonly updatedAt: number | null;
  readonly author: string | null;
  readonly findings: number;
  readonly steered: number;
  readonly logged: number;
}

export interface RuleView {
  readonly id: string;
  readonly title: string;
  readonly mode: string;
  readonly revision: number;
  readonly language: string | null;
  readonly created: number;
  readonly updated: number | null;
  readonly author: string | null;
  readonly findings: number;
  readonly steered: number;
  readonly logged: number;
}

export function ruleView(row: RuleRow): RuleView {
  return {
    id: row.ruleId,
    title: row.title,
    mode: row.mode,
    revision: row.revision,
    language: row.language ?? null,
    created: row.createdAt,
    updated: row.updatedAt ?? null,
    author: row.author ?? null,
    findings: row.findings,
    steered: row.steered,
    logged: row.logged,
  };
}

export function ruleViews(rules: readonly RuleRow[]): RuleView[] {
  return rules.map(r => ({
    id: r.ruleId,
    title: r.title,
    mode: r.mode,
    revision: r.revision,
    language: r.language ?? null,
    created: r.createdAt,
    updated: r.updatedAt ?? null,
    author: r.author ?? null,
    findings: r.findings,
    steered: r.steered,
    logged: r.logged,
  }));
}
