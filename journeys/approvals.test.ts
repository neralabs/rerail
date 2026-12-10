import { describe, expect, it } from "vitest";
import { asksForApproval, predatesApprovalRemoval } from "./support/approvals.js";

describe("whether a candidate predates the approval guard's removal", () => {
  it("skips the approval-free checks on 0.2.2 and on a prerelease of it", () => {
    expect(predatesApprovalRemoval("0.2.2")).toBe(true);
    expect(predatesApprovalRemoval("0.2.2-next.4")).toBe(true);
  });

  it("runs them on the first release without the guard, its prereleases, and every later one", () => {
    expect(predatesApprovalRemoval("0.2.3-next.0")).toBe(false);
    expect(predatesApprovalRemoval("0.2.3")).toBe(false);
    expect(predatesApprovalRemoval("0.3.0")).toBe(false);
  });
});

describe("whether a text is the approval guard speaking", () => {
  it("recognises the guard's lines", () => {
    expect(asksForApproval("1 rule awaiting approval: local:no-console-log")).toBe(true);
    expect(asksForApproval("Run rerail rules approve local:x to approve it.")).toBe(true);
    expect(asksForApproval("It waits for approval.")).toBe(true);
  });

  it("does not take a message that only mentions approvals", () => {
    expect(asksForApproval("Rerail is on in this repo: 12 rules on.")).toBe(false);
    expect(asksForApproval("Rerail found 1 problem in your last edit: the approved list may not be mutated.")).toBe(false);
  });
});
