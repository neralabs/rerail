import { describe, expect, it } from "vitest";
import { renderRerailSummary, type RerailSummaryInput } from "../../src/harness/rerail-summary.js";

type SessionPresentation = NonNullable<RerailSummaryInput["presentation"]>;

const summary = (status: SessionPresentation["status"]): string =>
  renderRerailSummary({
    presentation: { status } as SessionPresentation,
    repositoryState: null,
    ruleCount: null,
    rulesUrl: null,
    repositoryName: "acme-web",
    sigil: "/",
  } satisfies RerailSummaryInput);

describe("/rerail for a session Rerail has not read", () => {
  it("says a starting session is not recorded yet", () => {
    expect(summary("starting")).toContain("This session is not recorded yet; ask again after your next message.");
  });

  it("says an unavailable session could not be read, not that it is still starting", () => {
    const text = summary("unavailable");
    expect(text).toContain("This session could not be read.");
    expect(text).not.toContain("not recorded yet");
  });

  it("says a daemon that did not answer in time is running, and gives no advice to start it", () => {
    const noSession = renderRerailSummary({
      presentation: null, repositoryState: "not-answering", ruleCount: null, rulesUrl: null, repositoryName: "acme-web", sigil: "/",
    });
    for (const text of [summary("not-answering"), noSession]) {
      expect(text.split("\n").slice(0, 2)).toEqual([
        "● Rerail is running, but its daemon did not answer in time.",
        "  Ask again in a moment; if it keeps happening, run `rerail status` in a terminal.",
      ]);
      expect(text).not.toContain("rerail daemon start");
    }
  });
});

const NOT_ACCEPTED_LINES = [
  "○ Rerail is on in acme-web, but no rules are checked: a coding agent's session recorded this checkout, and no person accepted it.",
  "  Accept it with `rerail start` here, in a terminal of your own.",
];

describe("/rerail in a checkout no person accepted", () => {
  it("says to run rerail start in the person's own terminal where /rerail-start runs in the agent's session (Claude Code, Cursor, Codex)", () => {
    const text = renderRerailSummary({
      presentation: { status: "not-set-up", accepted: false } as SessionPresentation,
      repositoryState: null, ruleCount: null, rulesUrl: null, repositoryName: "acme-web", sigil: "/",
    });
    expect(text.split("\n").slice(0, 2)).toEqual(NOT_ACCEPTED_LINES);
    expect(text.split("\n\n")[0]).not.toContain("rerail-start");
  });

  it("names /rerail-start first where it runs as the person (OMP and Pi)", () => {
    const text = renderRerailSummary({
      presentation: { status: "not-set-up", accepted: false } as SessionPresentation,
      repositoryState: null, ruleCount: null, rulesUrl: null, repositoryName: "acme-web", sigil: "/", startAccepts: true,
    });
    expect(text.split("\n").slice(0, 2)).toEqual([
      NOT_ACCEPTED_LINES[0], "  Accept it with /rerail-start, or `rerail start` here in a terminal of your own.",
    ]);
  });
});

describe("/rerail without a session", () => {
  const headline = (repositoryState: RerailSummaryInput["repositoryState"]): string[] => renderRerailSummary({
    presentation: null, repositoryState, ruleCount: 26, rulesUrl: "http://127.0.0.1:4737/#rules", repositoryName: "acme-web", sigil: "/",
  }).split("\n\n")[0]!.split("\n");

  it("gives each repository state its own headline", () => {
    expect(headline(null)).toEqual(["✕ Rerail is not running.", "  Start it with `rerail daemon start` in a terminal."]);
    expect(headline("not-answering")[0]).toBe("● Rerail is running, but its daemon did not answer in time.");
    expect(headline("not-set-up")).toEqual([
      "○ Rerail is on in acme-web, which is not set up yet: no rules are checked.", "  Set it up with /rerail-start (rerail start).",
    ]);
    expect(headline("stopped")).toEqual(["○ Rerail is not on in acme-web.", "  Start it with /rerail-start."]);
    const notAccepted = renderRerailSummary({
      presentation: null, repositoryState: "not-set-up", accepted: false, ruleCount: null, rulesUrl: null, repositoryName: "acme-web", sigil: "/",
    }).split("\n").slice(0, 2);
    expect(notAccepted).toEqual(NOT_ACCEPTED_LINES);
    expect(headline("started")).toEqual([
      "● Rerail is on in this repo · acme-web",
      "  26 rules",
      "  Manage rules → http://127.0.0.1:4737/#rules",
    ]);
  });

  it("renders audit failure items from presentation when the session is on", () => {
    const text = renderRerailSummary({
      presentation: {
        status: "on",
        text: "",
        parts: [],
        presence: "compact",
        repositoryState: "started",
        counts: { rules: 109, steered: 0 },
        health: ["audit failed: policy rule local:test-timeout-within-suite (library) is skipped: line 46: RR324"],
        url: "http://127.0.0.1:4737/#sessions",
      },
      repositoryState: null,
      ruleCount: null,
      rulesUrl: null,
      repositoryName: "acme-web",
      sigil: "/",
    });
    expect(text).toContain("  ! audit failed: policy rule local:test-timeout-within-suite (library) is skipped: line 46: RR324");
  });
});
