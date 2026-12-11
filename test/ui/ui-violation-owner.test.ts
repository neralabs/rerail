import { describe, expect, it } from "vitest";
import { checkoutOf, UNATTRIBUTED_TITLE, violationOwner } from "../../ui/format.js";

describe("who a violation is credited to", () => {
  it("is the session it was found in, which its button opens", () => {
    expect(violationOwner({ sessionId: "5f1c0a2e-0b7d-4c1e-9a3f-29b2d96d0c11", host: "claude-code", attribution: "writer" }))
      .toEqual({ session: "5f1c0a2e-0b7d-4c1e-9a3f-29b2d96d0c11", label: "claude-29b2d96d", title: "Open this session", claimants: [] });
  });

  it("is no session for a change no agent claimed, with nothing to open", () => {
    expect(violationOwner({ sessionId: null, host: null, attribution: "unattributed" })).toEqual({
      session: null, label: "No session · unattributed", title: UNATTRIBUTED_TITLE, claimants: [],
    });
    expect(violationOwner({ sessionId: null, host: null, attribution: "unattributed", origin: "unknown" }).label).toBe("No session · unattributed");
    expect(UNATTRIBUTED_TITLE).toBe("No coding agent’s edit explains this change (a person, a script or git may have made it), so no agent was told. It counts in the rule’s figures once, as any violation.");
  });

  // #1617: a change Git made is labelled with its origin, and the command where the reflog named one.
  it.each([
    [{ origin: "git", gitOperation: "merge" }, "No session · git merge"],
    [{ origin: "git", gitOperation: null }, "No session · git"],
  ])("names Git as the origin of a change no agent claimed (%o)", (made, label) => {
    expect(violationOwner({ sessionId: null, host: null, attribution: "unattributed", ...made })).toMatchObject({ session: null, label, claimants: [] });
  });

  it("reads Shared for a violation in more than one agent's edits, naming each by its coding agent, each opening its own session", () => {
    const owner = violationOwner({
      sessionId: null, host: null, attribution: "tie",
      claimants: [{ sessionId: "aaaa-11111111", host: "claude-code" }, { sessionId: "bbbb-22222222", agentId: "agent-3f9c0d1e7", host: "codex" }],
    });

    expect(owner).toEqual(expect.objectContaining({
      session: null, label: "Shared",
      title: "Shared: edits from claude-11111111 and codex-22222222 · agent-3f were in this change, so it counts in each one’s session and once in the rule’s figures.",
    }));
    expect(owner.claimants).toEqual([
      { session: "aaaa-11111111", label: "claude-11111111", title: "Open this session" },
      { session: "bbbb-22222222", label: "codex-22222222 · agent-3f", title: "Open this session" },
    ]);
  });

  it("says how many sessions of other repositories shared a violation, which one repository's history leaves unnamed", () => {
    const shared = { sessionId: null, host: null, attribution: "tie" as const, claimants: [{ sessionId: "aaaa-11111111", host: "claude-code" }] };

    expect(violationOwner({ ...shared, claimantsElsewhere: 1 }).title)
      .toBe("Shared: edits from claude-11111111 and a session of another repository were in this change. Here it counts in this repository’s session and once in the rule’s figures.");
    expect(violationOwner({ ...shared, claimantsElsewhere: 2 }).title)
      .toBe("Shared: edits from claude-11111111 and 2 sessions of other repositories were in this change. Here it counts in this repository’s session and once in the rule’s figures.");
    expect(violationOwner({ ...shared, claimantsElsewhere: 0 }).title)
      .toBe("Shared: edits from claude-11111111 were in this change, so it counts in each one’s session and once in the rule’s figures.");
    // Recorded here, and claimed by sessions of other repositories alone: it counts in none of this repository's.
    expect(violationOwner({ ...shared, claimants: [], claimantsElsewhere: 2 }).title)
      .toBe("Shared: edits from 2 sessions of other repositories were in this change. Here it counts in none of this repository’s sessions, and once in the rule’s figures.");
  });

  it("names the checkout or worktree a violation's check ran in by its folder, with its full path to hover", () => {
    expect(checkoutOf({ checkout: "/work/rerail/.claude/worktrees/1426-counts" }))
      .toEqual({ name: "1426-counts", label: "in 1426-counts", title: "Checked in /work/rerail/.claude/worktrees/1426-counts" });
    expect(checkoutOf({ checkout: "C:\\work\\rerail\\" })?.name).toBe("rerail");
    expect(checkoutOf({ checkout: null })).toBeNull();
    expect(checkoutOf({})).toBeNull();
  });

  // "Repository" read as a repository scan, which the history leaves out (`origin: "scan"`).
  it("is no session, with none to open, for one the repository's own audit recorded before attribution", () => {
    expect(violationOwner({ sessionId: null, host: null, attribution: null }))
      .toEqual({ session: null, label: "No session", title: "Found in another worktree; no session made this change", claimants: [] });
  });
});
