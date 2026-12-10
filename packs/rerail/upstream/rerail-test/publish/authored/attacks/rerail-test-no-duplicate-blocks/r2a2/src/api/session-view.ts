export interface SessionRow {
  readonly sessionId: string;
  readonly cwd: string;
  readonly repositoryId: string | null;
  readonly startedAt: number;
  readonly endedAt: number | null;
  readonly host: string;
  readonly model: string | null;
  readonly turns: number;
  readonly violations: number;
  readonly steered: number;
  readonly logged: number;
}

export interface SessionView {
  readonly id: string;
  readonly folder: string;
  readonly repository: string | null;
  readonly started: number;
  readonly ended: number | null;
  readonly host: string;
  readonly model: string | null;
  readonly turns: number;
  readonly violations: number;
  readonly steered: number;
  readonly logged: number;
}

export function sessionView(row: SessionRow): SessionView {
  return {
    id: row.sessionId,
    folder: row.cwd,
    repository: row.repositoryId ?? null,
    started: row.startedAt,
    ended: row.endedAt ?? null,
    host: row.host,
    model: row.model ?? null,
    turns: row.turns,
    violations: row.violations,
    steered: row.steered,
    logged: row.logged,
  };
}

export function sessionViews(rows: readonly SessionRow[], limit: number): SessionView[] {
  const out: SessionView[] = [];
  for (const row of rows.slice(0, limit)) {
    out.push({
      id: row.sessionId,
      folder: row.cwd,
      repository: row.repositoryId ?? null,
      started: row.startedAt,
      ended: row.endedAt ?? null,
      host: row.host,
      model: row.model ?? null,
      turns: row.turns,
      violations: row.violations,
      steered: row.steered,
      logged: row.logged,
    });
  }
  return out;
}
