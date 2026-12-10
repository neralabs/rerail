import { describe, expect, it } from "vitest";

interface AuditReport { auditId: string; durationMs: number }

function runAudit(auditId: string, now: () => number, work: () => void): AuditReport {
  const began = now();
  work();
  return { auditId, durationMs: now() - began };
}

describe("audit report", () => {
  it("reports the duration the injected clock measured", () => {
    const ticks = [1_000, 1_250];
    const now = (): number => ticks.shift() ?? 1_250;
    let steps = 0;

    const report = runAudit("audit-1", now, () => {
      steps += 1;
    });

    expect(steps).toBe(1);
    expect(report.durationMs).toBe(250);
  });
});
