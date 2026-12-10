import { describe, expect, it, vi } from "vitest";
import { pollAuditControl } from "../../src/runtime/index.js";
import { fakeControl } from "../support/audit-control.js";

describe("pollAuditControl logs a failed read once", () => {
  it.each([
    ["EACCES", "permission denied"],
    ["EBUSY", "resource busy"],
  ])("for %s", async (code, said) => {
    const control = fakeControl();
    const log = vi.fn();
    control.failReads(code, 2);
    await pollAuditControl(control, { log });
    await pollAuditControl(control, { log });
    expect(log).toHaveBeenCalledTimes(1);
    expect(log.mock.calls[0]?.[0]).toContain(said);
  });

  it("for EPERM", async () => {
    const control = fakeControl();
    const log = vi.fn();
    control.failReads("EPERM", 2);
    await pollAuditControl(control, { log });
    await pollAuditControl(control, { log });
    expect(log).toHaveBeenCalledTimes(1);
    expect(log.mock.calls[0]?.[0]).toContain("operation not permitted");
  });

  it("for ENOENT", async () => {
    const control = fakeControl();
    const log = vi.fn();
    control.failReads("ENOENT", 2);
    await pollAuditControl(control, { log });
    await pollAuditControl(control, { log });
    expect(log).toHaveBeenCalledTimes(1);
    expect(log.mock.calls[0]?.[0]).toContain("no such file");
  });
});
