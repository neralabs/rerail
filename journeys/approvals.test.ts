import { describe, expect, it } from "vitest";
import { predatesApprovalRemoval } from "./support/approvals.js";

describe("whether a candidate predates the approval guard's removal", () => {
  it("skips the approval-free checks on 0.2.2 and on a prerelease of the first release without the guard", () => {
    expect(predatesApprovalRemoval("0.2.2")).toBe(true);
    expect(predatesApprovalRemoval("0.2.3-next.0")).toBe(true);
  });

  it("runs them on the first release without the guard and on every later one", () => {
    expect(predatesApprovalRemoval("0.2.3")).toBe(false);
    expect(predatesApprovalRemoval("0.3.0")).toBe(false);
  });
});
