import { describe, expect, it } from "vitest";
import { violationOwner } from "../../ui/format.js";

describe("who a violation is credited to", () => {
  it("is the session it was found in, which its button opens", () => {
    expect(violationOwner({ sessionId: "5f1c0a2e-0b7d-4c1e-9a3f-29b2d96d0c11", host: "claude-code", attribution: "writer" }))
      .toEqual({ session: "5f1c0a2e-0b7d-4c1e-9a3f-29b2d96d0c11", label: "claude-29b2d96d", title: "Open this session", claimants: [] });
  });

  it("is no session for a change no agent claimed, with nothing to open", () => {
    expect(violationOwner({ sessionId: null, host: null, attribution: "unattributed" })).toEqual({
      session: null, label: "No session · unattributed",
      title: "No agent claimed this change, so no one was steered. It stays out of the rule’s figures.", claimants: [],
    });
  });

  it("lists each agent of a tie, each opening its own session", () => {
    const owner = violationOwner({
      sessionId: null, host: null, attribution: "tie",
      claimants: [{ sessionId: "aaaa-11111111" }, { sessionId: "bbbb-22222222", agentId: "agent-3f9c0d1e7" }],
    });

    expect(owner).toMatchObject({ session: null, label: "Tie" });
    expect(owner.claimants).toEqual([
      { session: "aaaa-11111111", label: "session-11111111", title: "Open this session" },
      { session: "bbbb-22222222", label: "session-22222222 · agent-3f", title: "Open this session" },
    ]);
  });

  // "Repository" read as a repository scan, which the history leaves out (`origin: "scan"`).
  it("is no session, with none to open, for one the repository's own audit recorded before attribution", () => {
    expect(violationOwner({ sessionId: null, host: null, attribution: null }))
      .toEqual({ session: null, label: "No session", title: "Found in another worktree; no session made this change", claimants: [] });
  });
});
