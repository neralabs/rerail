import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, readdirSync, rmSync, mkdirSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, describe, expect, it, vi } from "vitest";
import { JOURNEYS } from "./manifest.js";
import { buildReview, readHistory, readRecords, readRelease, reviewHeadline, runInfo, summaryLines, writeData } from "./review/build.js";
import { attentionLine, budgetStatus, formatMs, isBlank, judgeStep, maxPoints, overage } from "./review/compare.js";
import { journeyReview } from "./review/recorder.js";
import { redactText } from "./review/redact.js";
import { sandboxRedaction } from "./review/sandbox-review.js";
import { reviewedSetUp } from "./review/setup-steps.js";
import type { SetupProgress, SetupScreens } from "./support/install.js";
import { ansiToHtml, escapeHtml, HISTORY_RUNS, hookResponses, hurtsMost, releaseCandidate, renderIndex, renderJourney, reviewJourney, shortTime, wouldHelp, type HistoryRun } from "./review/render.js";
import { REVIEWED_JOURNEYS, reviewedJourney } from "./review/steps.js";
import type { JourneySpec, ReviewRecord, StepRecord, StepSpec } from "./review/types.js";

const RUN = { builtAt: "2026-12-07T00:00:00.000Z" };

/** A step with a 1 s / 10 s response budget, one interaction, and optionally a steer. */
const spec = (overrides: Partial<StepSpec> = {}): StepSpec => ({
  id: "scan",
  title: "Let it scan the repo",
  where: "Terminal",
  did: "Answered yes.",
  expected: "Suggested packs.",
  budget: { responseMs: { optimal: 1_000, acceptable: 10_000 }, interactions: { optimal: 1, acceptable: 1 } },
  ...overrides,
});
/** A step's record; an override set to undefined leaves its field out. */
const ran = (overrides: { [K in keyof StepRecord]?: StepRecord[K] | undefined } = {}): StepRecord =>
  Object.fromEntries(Object.entries({ id: "scan", interactions: 1, responseMs: 500, passed: true, ...overrides }).filter(([, value]) => value !== undefined)) as unknown as StepRecord;

const JOURNEY: JourneySpec = {
  id: "first-day",
  name: "Installation and Setup",
  title: "The first day",
  who: "A developer.",
  goal: "Turn Rerail on.",
  mistake: "The agent breaks a rule.",
  steps: [
    spec({ id: "a", title: "Step A" }),
    spec({ id: "b", title: "Step B" }),
    spec({ id: "c", title: "Step C", budget: { interactions: { optimal: 1, acceptable: 1 }, steer: true } }),
    spec({ id: "d", title: "Step D" }),
  ],
};
const record = (steps: StepRecord[], platform = "linux-x64"): ReviewRecord => ({ journey: "first-day", platform, core: "0.2.4", steps });

const folders: string[] = [];
const scratch = (): string => {
  const folder = mkdtempSync(join(tmpdir(), "journey-review-"));
  folders.push(folder);
  return folder;
};
afterEach(() => {
  for (const folder of folders.splice(0)) rmSync(folder, { recursive: true, force: true });
});

describe("the reviewed journeys' steps and budgets", () => {
  it("names only journeys the manifest has, each step once, with every optimal threshold within its acceptable one", () => {
    const manifest = new Set(JOURNEYS.map((journey) => journey.id));
    for (const journey of REVIEWED_JOURNEYS) {
      expect(manifest, journey.id).toContain(journey.id);
      const ids = journey.steps.map((step) => step.id);
      expect(ids.length, `${journey.id}'s steps`).toBeGreaterThan(0);
      expect(new Set(ids).size, `${journey.id}'s step ids`).toBe(ids.length);
      for (const step of journey.steps) {
        const { responseMs, interactions } = step.budget;
        if (responseMs !== undefined) expect(responseMs.optimal, `${journey.id}/${step.id}`).toBeLessThanOrEqual(responseMs.acceptable);
        expect(interactions.optimal, `${journey.id}/${step.id}`).toBeLessThanOrEqual(interactions.acceptable);
      }
    }
    // The overall flow's order, the index page's.
    expect(REVIEWED_JOURNEYS.map((journey) => journey.id)).toEqual([
      "first-day",
      "own-rules",
      "agent-skills",
      "packs",
      "team",
      "working-day",
      "update-and-leave",
    ]);
  });
});

describe("the budget check", () => {
  it("puts a value at a threshold within it, and says when a measure is missing or has no budget", () => {
    const threshold = { optimal: 1_000, acceptable: 10_000 };
    expect(budgetStatus(1_000, threshold)).toBe("optimal");
    expect(budgetStatus(1_001, threshold)).toBe("acceptable");
    expect(budgetStatus(10_000, threshold)).toBe("acceptable");
    expect(budgetStatus(10_001, threshold)).toBe("over");
    expect(budgetStatus(undefined, threshold)).toBe("not-measured");
    expect(budgetStatus(5, undefined)).toBe("not-compared");
  });

  it("scores a point for each measure: the expected output, then each measure +1 within optimal, 0 within acceptable, −1 over", () => {
    const judged = (record: StepRecord | undefined, step = spec()) => judgeStep(step, record);
    expect(judged(ran()).points).toEqual([
      { measure: "result", points: 1, why: "Expected output" },
      { measure: "response", points: 1, why: "Optimal response time" },
      { measure: "interactions", points: 1, why: "Within the interaction budget" },
    ]);
    expect(judged(ran())).toMatchObject({ score: 3, tone: 1, scoredBy: "measures" });
    expect(judged(ran({ responseMs: 5_000 })), "an acceptable time adds nothing, and the step still passed").toMatchObject({ score: 2, tone: 0 });
    expect(judged(ran({ responseMs: undefined })), "a time not measured adds nothing").toMatchObject({ score: 2 });
    expect(isBlank(judged(ran({ responseMs: undefined }))), "and a step that passed with it shows blank").toBe(true);
    expect(isBlank(judged(ran({ responseMs: undefined, interactions: 2 }))), "unless a measure is over budget").toBe(false);
    expect(isBlank(judged(ran({ responseMs: undefined, passed: false }))), "or it failed").toBe(false);
    expect(isBlank(judged(undefined))).toBe(true);
    expect(isBlank(judged(ran()))).toBe(false);
    expect(judged(ran({ responseMs: 17_000 }))).toMatchObject({ score: 1, tone: -1 });
    expect(judged(ran({ interactions: 2 })).points[2]).toEqual({ measure: "interactions", points: -1, why: "Over the interaction budget" });
    expect(judged(ran({ responseMs: 17_000, interactions: 2 }))).toMatchObject({ score: -1, tone: -1 });
    expect(judged(undefined), "a step the run never reached").toMatchObject({ points: [], score: 0 });
  });

  it("scores a failed step −2 on its own, whatever its other measures", () => {
    expect(judgeStep(spec(), ran({ passed: false, failure: "expected true" }))).toMatchObject({ points: [{ measure: "result", points: -2, why: "Not the expected output" }], score: -2, tone: -2 });
  });

  it("judges a steer: +1 at its result, 0 late, −1 none", () => {
    const steered = spec({ budget: { interactions: { optimal: 1, acceptable: 1 }, steer: true } });
    const judged = (steer: StepRecord["steer"]) => judgeStep(steered, ran({ responseMs: undefined, steer }));
    expect(judged("at-result")).toMatchObject({ steer: "optimal", score: 3 });
    expect(judged("late")).toMatchObject({ steer: "acceptable", score: 2 });
    expect(judged("none")).toMatchObject({ steer: "over", score: 1, tone: -1 });
    expect(judged("none").points.at(-1)).toEqual({ measure: "steer", points: -1, why: "No steer" });
    expect(attentionLine(judged("none"))).toBe("no steer");
    expect(maxPoints(steered)).toBe(3);
    expect(maxPoints(spec())).toBe(3);
  });

  it("takes a person's score in place of the measures' sum, and says so", () => {
    const scored = spec({ score: { value: 2, reason: "the suggestions read well" } });
    expect(judgeStep(scored, ran({ responseMs: 17_000 }))).toMatchObject({ score: 2, tone: 2, scoredBy: "person", response: "over" });
  });

  it("says what is over budget in one line, and how far", () => {
    const verdict = judgeStep(spec(), ran({ responseMs: 17_000 }));
    expect(attentionLine(verdict)).toBe("17 s (acceptable 10 s)");
    expect(overage(verdict)).toBeCloseTo(1.7);
    expect(formatMs(340)).toBe("340 ms");
    expect(formatMs(2_190)).toBe("2.2 s");
  });
});

describe("redaction", () => {
  it("blanks the token and a one-time code, and removes dashboard links and the sandbox's paths", () => {
    const text = "token tok-0123456789 code 987654\nManage http://127.0.0.1:20040/?repository=x&code=987654#rules\nin /private/tmp/rerail-journey-a/home/.rerail and /private/tmp/rerail-journey-a/repo/src";
    const out = redactText(text, {
      secrets: ["tok-0123456789", "987654", "ab"],
      paths: [
        { path: "/private/tmp/rerail-journey-a", as: "<sandbox>" },
        { path: "/private/tmp/rerail-journey-a/home", as: "~" },
        { path: "/private/tmp/rerail-journey-a/repo", as: "<repo>" },
      ],
    });
    expect(out).toBe("token *** code ***\nManage [dashboard link]\nin ~/.rerail and <repo>/src");
  });

  it("removes both machines' tokens and paths, and this computer's home folder, for a journey with two sandboxes", () => {
    const machine = (name: string, token: string) => {
      const root = join(scratch(), name);
      const sandbox = { root, home: join(root, "home"), repo: join(root, "repo"), rerailHome: join(root, "rerail-home") };
      mkdirSync(sandbox.rerailHome, { recursive: true });
      writeFileSync(join(sandbox.rerailHome, "access-token"), token);
      return sandbox;
    };
    const a = machine("machine-a", "token-of-machine-a");
    const b = machine("machine-b", "token-of-machine-b");
    const redaction = sandboxRedaction([a, b]);
    const text = `${a.repo}/src/x.ts token-of-machine-a ${b.home}/.claude token-of-machine-b ${join(homedir(), ".npm")}`;
    expect(redactText(text, redaction)).toBe(`<repo>/src/x.ts *** ~/.claude *** <home>${sep}.npm`);
    expect(sandboxRedaction(a).secrets).toEqual(["token-of-machine-a"]);
  });

  it("replaces a Windows path written with either slash", () => {
    const out = redactText("C:\\Users\\a\\sandbox\\repo and C:/Users/a/sandbox/repo", { secrets: [], paths: [{ path: "C:\\Users\\a\\sandbox\\repo", as: "<repo>" }] });
    expect(out).toBe("<repo> and <repo>");
  });

  it("replaces a Windows path in a hook's JSON answer, with its backslashes doubled, whatever its case", () => {
    const answer = JSON.stringify({ hookSpecificOutput: { additionalContext: "Rerail found 1 problem in D:\\a\\_temp\\Sandbox\\repo\\src\\a.ts" } });
    const out = redactText(`${answer} d:\\A\\_TEMP\\sandbox\\repo`, { secrets: [], paths: [{ path: "D:\\a\\_temp\\sandbox\\repo", as: "<repo>" }] });
    expect(out).toBe(`${JSON.stringify({ hookSpecificOutput: { additionalContext: "Rerail found 1 problem in <repo>\\src\\a.ts" } })} <repo>`);
    expect(out).not.toMatch(/_temp/iu);
  });
});

describe("the review page", () => {
  const steps = [ran({ id: "a" }), ran({ id: "b", responseMs: 17_000 }), ran({ id: "c", responseMs: undefined, steer: "none", passed: false, failure: "expected the steer" })];

  it("judges every platform's response times against the same budgets", () => {
    const review = reviewJourney(JOURNEY, [record(steps, "darwin-arm64"), record(steps.map((step) => (step.id === "b" ? { ...step, responseMs: 2_000 } : step)))]);
    expect(review.primary.platform).toBe("linux-x64");
    const html = renderJourney(review, RUN);
    expect(html).toMatch(/<td data-os="linux-x64" class="m-acceptable" title="within acceptable"><svg[^>]*>.*?<\/svg>2\.0 s<\/td>/u);
    expect(html).toMatch(/<td data-os="darwin-arm64" class="m-over" title="over budget"><svg[^>]*>.*?<\/svg>17 s<\/td>/u);
    expect(html, "a platform the journey did not run on says so").toContain("This journey did not run on Windows x64 in this run.");
    const noLinux = renderJourney(reviewJourney(JOURNEY, [record(steps, "darwin-arm64")]), RUN);
    expect(noLinux, "a reference column with no record says it did not run").toContain('<th scope="col" data-os="linux-x64">Linux x64<small>not run</small></th>');
    expect(review.verdicts.map((verdict) => verdict.score)).toEqual([3, 2, -2, 0]);
    expect(html, "macOS's step b, at 17 s, has its own badge").toContain('title="17 s; optimal 1.0 s, acceptable 10 s">Response time over budget <b>−1</b></span>');
    expect(html, "Linux's step b, at 2.0 s").toContain('title="2.0 s; optimal 1.0 s, acceptable 10 s">Acceptable response time <b>0</b></span>');
  });

  it("picks the reference platform in the switch, and shows each platform's output and score when it is picked", () => {
    const html = renderJourney(reviewJourney(JOURNEY, [record(steps, "darwin-arm64"), record(steps)]), RUN);
    expect(html).toContain('<input type="radio" name="os" class="os-radio" id="os-linux-x64" checked>');
    expect(html).toContain('<input type="radio" name="os" class="os-radio" id="os-win32-x64" disabled>');
    expect(html).toContain('main:has(#os-darwin-arm64:checked) .os-view[data-os="darwin-arm64"]{display:block}');
    expect(html.match(/<div class="os-view" data-os="darwin-arm64">/gu), "an arc, and per step its output and its fix").toHaveLength(1 + 2 * JOURNEY.steps.length);
  });

  it("names the release candidate on the index: its tag, or for a build of main the tag of the release it is for", () => {
    expect(releaseCandidate("0.2.6")).toEqual({ tag: "v0.2.6" });
    expect(releaseCandidate("0.2.6-next.1")).toEqual({ tag: "v0.2.6-next.1" });
    expect(releaseCandidate("0.2.6-main.g74e8119")).toEqual({ tag: "v0.2.6", build: "0.2.6-main.g74e8119" });
    expect(releaseCandidate("0.3.3-canary.4")).toEqual({ tag: "v0.3.3", build: "0.3.3-canary.4" });
    const of = (core: string): string => renderIndex([reviewJourney(JOURNEY, [{ ...record(steps), core }])], [], RUN);
    const built = of("0.2.6-main.g74e8119");
    expect(built).toContain("<title>Journey review · v0.2.6</title>");
    expect(built).toContain("<h1>Release candidate v0.2.6</h1>");
    expect(built).toContain("Not published yet: a build of main, 0.2.6-main.g74e8119, for the next release, v0.2.6.");
    const tagged = of("0.2.6");
    expect(tagged).toContain("<h1>Release candidate v0.2.6</h1>");
    expect(tagged).toContain("The version the tag v0.2.6 published.");
    expect(renderJourney(reviewJourney(JOURNEY, [{ ...record(steps), core: "0.2.6-main.g74e8119" }]), RUN)).toContain("Release candidate v0.2.6, build 0.2.6-main.g74e8119");
    expect(renderIndex([], [JOURNEY], RUN)).not.toContain("Release candidate");
  });

  it("puts each journey on the index as a row per platform of a square per step, in a column per run: this run's, then the latest release's, then earlier runs newest first", () => {
    const now = reviewJourney(JOURNEY, [record([ran({ id: "a" }), ran({ id: "b", responseMs: 20_000 })]), record([ran({ id: "a" })], "win32-x64")]);
    const earlier = (builtAt: string, steps: StepRecord[], extra: Partial<HistoryRun> = {}): HistoryRun => ({ builtAt, runUrl: `https://example.test/runs/${builtAt.slice(8, 10)}`, records: [record(steps)], ...extra });
    const history = [
      earlier("2026-12-05T07:20:00.000Z", [], { commit: "0123456789abcdef", branch: "a-branch", records: [{ ...record([ran({ id: "a" }), ran({ id: "b" })]), core: "0.2.4-main.g0123456" }] }),
      // A journey the review no longer has keeps its records in earlier runs.
      earlier("2026-12-06T07:20:00.000Z", [], {
        commit: "fedcba9876543210",
        records: [record([ran({ id: "a" }), ran({ id: "b" })]), { journey: "fresh-install", platform: "linux-x64", core: "0.2.4", steps: [ran({ id: "a" })] }],
      }),
    ];
    // The latest release's run, 0.2.3: step B within budget, step C over it.
    const release = earlier("2026-12-01T07:20:00.000Z", [], { records: [{ ...record([ran({ id: "a" }), ran({ id: "b" }), ran({ id: "c", responseMs: 20_000 })]), core: "0.2.3" }] });
    const html = renderIndex([now], [JOURNEY], { ...RUN, commit: "aaaaaaaaaaaa" }, history, release);
    expect(html.match(/<table>/gu), "one table").toHaveLength(1);
    expect(html, "a row or link for a journey the review no longer has").not.toContain("fresh-install");
    // The columns: this run's, the latest release's, then Dec 6's, then Dec 5's, whatever order the history came in, each under the version it tested.
    const heads = [...html.matchAll(/<th scope="col" class="run[^"]*"[^>]*>(.*?)<small>(.*?)<\/small>/gu)].map(([, when = "", under = ""]) => `${when.replace(/<[^>]+>/gu, "")} | ${under}`);
    expect(heads).toEqual(["This run | Dec 7, 00:00<br>0.2.4", "Latest release | Dec 1, 07:20<br>0.2.3", "Dec 6, 07:20 | 0.2.4", "Dec 5, 07:20 | 0.2.4-main.g0123456<br>a-branch"]);
    // A row per platform with data in any run, Linux x64 first, each with a square per step in each run.
    const rows = [...html.matchAll(/<th scope="row" class="os frozen">(.*?)<\/th>(.*?)<\/tr>/gu)];
    expect(rows.map(([, os]) => os)).toEqual(["Linux x64", "Windows x64"]);
    for (const [, , cells = ""] of rows) for (const strip of cells.split('<div class="strip">').slice(1)) expect(strip.match(/class="sq /gu), "a square per step").toHaveLength(JOURNEY.steps.length);
    // Step B went over budget this run, and was within it in the latest release: its square is ringed.
    expect(html).toMatch(/<a class="sq s-1 worse" href="first-day\.html#step-2" title="2\. Step B \(Linux x64\): 20 s \(acceptable 10 s\), scored \+1, worse than in 0\.2\.3, the latest release"/u);
    expect(html, "the key names the release compared with").toContain("Worse than the latest release, 0.2.3");
    // A version from downloaded review data is escaped wherever the index names it.
    const odd = renderIndex([now], [JOURNEY], RUN, [], { ...release, records: [{ ...release.records[0]!, core: "0.2.3<b>" }] });
    expect(odd).not.toContain("0.2.3<b>");
    expect(odd).toContain("the latest release, 0.2.3&lt;b&gt;, which a square is compared with");
    expect(html, "the release's own squares are never ringed").not.toMatch(/latest release\): [^"]*worse/u);
    // Without the latest release's run, a step that only got worse than the runs before it is not ringed.
    const unbased = renderIndex([now], [JOURNEY], RUN, history);
    expect(unbased).not.toContain('class="sq s-1 worse" href');
    expect(unbased).toContain("Worse than the latest release (no run of it to compare with)");
    expect(html, "an earlier run's square links to its run").toContain('href="https://example.test/runs/06" title="1. Step A (Linux x64, Dec 6, 07:20): ');
    expect(html, "a step no earlier run recorded is never worse").not.toMatch(/Step C[^"]*worse/u);
    // Windows x64 has no earlier record: no data there.
    expect(html).toContain('<i class="sq none" title="1. Step A (Windows x64, Dec 6, 07:20): no data"');
    // A journey with no record in this run: listed, with no data in this run's column.
    const missing = renderIndex([], [JOURNEY], RUN, history);
    expect(missing).toContain("No review data in this run");
    expect(missing).toContain('<i class="sq none" title="1. Step A (Linux x64): no data"');
    expect(shortTime("2026-01-02T03:04:05Z")).toBe("Jan 2, 03:04");
  });

  it(`shows at most ${HISTORY_RUNS} earlier runs, the newest`, () => {
    const history = Array.from({ length: HISTORY_RUNS + 2 }, (_, day): HistoryRun => ({ builtAt: `2026-11-${String(day + 10).padStart(2, "0")}T07:00:00.000Z`, records: [record([ran({ id: "a" })])] }));
    const html = renderIndex([reviewJourney(JOURNEY, [record([ran({ id: "a" })])])], [JOURNEY], RUN, history);
    expect(html.match(/<th scope="col" class="run"/gu)).toHaveLength(HISTORY_RUNS);
    expect(html).toContain("Nov 21, 07:00");
    expect(html).not.toContain("Nov 11, 07:00");
  });

  it("shows the coding agent's mistake only for a journey that has one", () => {
    expect(renderJourney(reviewJourney(JOURNEY, [record(steps)]), RUN)).toContain("The mistake");
    const { mistake: _left, ...noAgent } = JOURNEY;
    expect(renderJourney(reviewJourney(noAgent, [record(steps)]), RUN)).not.toContain("The mistake");
  });

  it("marks a step the run never reached as not run, and lists a recorded step steps.ts does not have", () => {
    const html = renderJourney(reviewJourney(JOURNEY, [record([...steps, ran({ id: "renamed" })])]), RUN);
    expect(html).toContain("The run did not reach this step");
    expect(html).toContain("Not known: the run did not reach this step.");
    expect(html.match(/Nothing to fix: within budget\./gu), "only step a ran within budget").toHaveLength(1);
    expect(html).toContain("has no entry for: renamed");
    const failed = renderJourney(reviewJourney(JOURNEY, [record([ran({ id: "a", passed: false, failure: "Nothing of it was run." })])]), RUN);
    expect(failed).toContain("It failed: Nothing of it was run. ");
  });

  it("shows the step's input as it is typed, a command after a shell prompt", () => {
    const typed: JourneySpec = { ...JOURNEY, steps: [spec({ id: "a", input: { kind: "command", text: "rerail packs add <pack>" } }), spec({ id: "b", where: "Coding agent", input: { kind: "call", text: "Claude Code Write src/a.ts" } })] };
    const html = renderJourney(reviewJourney(typed, [record([ran({ id: "a" }), ran({ id: "b" })])]), RUN);
    expect(html).toContain('<pre class="input-exact command"><span class="prompt" aria-hidden="true">$</span>rerail packs add &lt;pack&gt;</pre>');
    expect(html).toContain('<pre class="input-exact call">Claude Code Write src/a.ts</pre>');
    expect(html).toContain("You, in a terminal");
    expect(html).toContain("The coding agent");
  });

  const AGENT: JourneySpec = { ...JOURNEY, steps: JOURNEY.steps.map((step) => ({ ...step, where: "Coding agent" as const })) };

  it("reads a coding agent's hook answers as what the person is shown and what the agent is told", () => {
    const steer = JSON.stringify({ systemMessage: "\u001b[38;5;147mR\u001b[39m steered <b>", hookSpecificOutput: { hookEventName: "PostToolUse", additionalContext: "Rerail found 1 problem <x>" } });
    expect(hookResponses(`{}\n\n{}\n\n${steer}`)).toEqual([{}, {}, { event: "PostToolUse", shown: "\u001b[38;5;147mR\u001b[39m steered <b>", told: "Rerail found 1 problem <x>" }]);
    expect(hookResponses("Scanned repo. {not json}"), "a command's output is not hook answers").toBeUndefined();
    expect(hookResponses("{}\n\n{}\n\n"), "a trailing blank line is not an answer").toEqual([{}, {}]);
    expect(hookResponses('{"a":1}\n\nnot json'), "one answer that is not JSON shows the text as written").toBeUndefined();
    const html = renderJourney(reviewJourney(AGENT, [record([ran({ id: "a", productText: `{}\n\n{}\n\n${steer}` })])]), RUN);
    expect(html).toContain("2 hook calls answered nothing.");
    const terminal = renderJourney(reviewJourney(JOURNEY, [record([ran({ id: "a", productText: steer })])]), RUN);
    expect(terminal, "a command that prints JSON shows it as written").not.toContain("Told to the agent");
    expect(html).toContain('Shown to you</span><pre class="term-line"><span style="color:#afafff">R</span> steered &lt;b&gt;</pre>');
    expect(html).toContain('Told to the agent</span><pre class="told">Rerail found 1 problem &lt;x&gt;</pre>');
  });

  it("says what a step whose hooks said nothing shows: a missed steer, or whether its checks held", () => {
    const silence = "{}\n\n{}";
    const html = renderJourney(reviewJourney(AGENT, [record([ran({ id: "a", productText: silence }), ran({ id: "b" }), ran({ id: "c", steer: "none", productText: silence }), ran({ id: "d", passed: false, productText: silence })])]), RUN);
    expect(html).toContain("Rerail stayed silent, and the step's checks held.");
    expect(html).toContain("Rerail stayed silent, where a steer was expected.");
    expect(html).toContain("Rerail stayed silent, and the step's checks failed.");
    expect(html).toContain("No output was recorded for this step");
  });

  it("turns terminal colour codes into escaped, styled text", () => {
    expect(ansiToHtml("\u001b[1m\u001b[38;2;77;95;218mon\u001b[0m <off>")).toBe('<span style="color:rgb(77,95,218);font-weight:700">on</span> &lt;off&gt;');
    expect(ansiToHtml("\u001b[31mred\u001b[39m\u001b[2K plain")).toBe('<span style="color:#cd3131">red</span> plain');
    expect(ansiToHtml("\u001b[38;5;244mgrey")).toBe('<span style="color:#808080">grey</span>');
    expect(ansiToHtml("why? \u001b]8;;file:///a/b.ts\u0007b.ts\u001b]8;;\u0007 \u001b]8;;x\u001b\\y\u001b]8;;\u001b\\"), "an OSC 8 link keeps its text").toBe("why? b.ts y");
    expect(ansiToHtml("a\u001b[2Mb\u001b[?25hc\u001b[1;2Hd")).toBe("abcd");
  });

  it("escapes the product's text and has no external asset", () => {
    const html = renderJourney(reviewJourney(JOURNEY, [record([ran({ id: "a", productText: '<script>alert("x")</script>' })])]), RUN);
    expect(html).not.toContain("<script>");
    expect(html).toContain(escapeHtml('<script>alert("x")</script>'));
    expect(html).not.toMatch(/(?:src|href)="(?:https?:)?\/\//u);
    expect(html).toContain('class="band-good"');
    expect(html).toContain('class="band-bad"');
    const odd = { png: "", width: '<img src="https://x">' as unknown as number, height: 720, pins: [] };
    expect(renderJourney(reviewJourney(JOURNEY, [record([ran({ id: "a", screenshot: odd })])]), RUN)).toContain("Dashboard, NaN×720 viewport");
  });

  it("puts each pin at its point as a share of the image, inside the frame", () => {
    const screenshot = { png: "iVBORw0KGgo=", width: 1280, height: 720, pins: [{ x: 640, y: 180, label: "the count" }, { x: 2_000, y: -5, label: "off the page" }] };
    const html = renderJourney(reviewJourney(JOURNEY, [record([ran({ id: "a", screenshot })])]), RUN);
    expect(html).toContain('style="left:50.00%;top:25.00%"');
    expect(html).toContain('style="left:100.00%;top:0.00%"');
    expect(html).toContain('src="data:image/png;base64,iVBORw0KGgo="');
  });

  it("orders what hurts most by score, then by how far over budget, at most five, with what would help", () => {
    const many: JourneySpec = { ...JOURNEY, steps: ["a", "b", "c", "d", "e", "f", "g"].map((id) => spec({ id, title: id })) };
    const records = [ran({ id: "a", responseMs: 12_000 }), ran({ id: "b", passed: false }), ran({ id: "c", responseMs: 40_000 }), ran({ id: "d" }), ran({ id: "e", passed: false }), ran({ id: "f", responseMs: 20_000 }), ran({ id: "g", responseMs: 11_000 })];
    const hurts = hurtsMost(reviewJourney(many, [{ ...record(records), journey: many.id }]).verdicts);
    expect(hurts.map((verdict) => verdict.spec.id)).toEqual(["b", "e", "c", "f", "a"]);
    expect(wouldHelp(hurts[2]!)).toBe("Bring the response from 40 s under 1.0 s.");
    expect(wouldHelp(hurts[1]!)).toBe(`Make “${hurts[1]!.spec.expected}” hold.`);
  });
});

describe("building the review", () => {
  it("reads a step an earlier run recorded as running into a known bug as failed", () => {
    const input = scratch();
    const steps = [ran({ id: "a" }), { ...ran({ id: "b" }), knownBug: "#732" }];
    writeFileSync(join(input, "first-day.linux-x64.json"), JSON.stringify(record(steps as StepRecord[])));
    const [read] = readRecords(input);
    expect(read!.steps).toEqual([ran({ id: "a" }), { ...ran({ id: "b" }), passed: false, failure: "known bug #732" }]);
  });

  it("lists a journey by its short name, and shows a step the run never reached blank, as one with no data", () => {
    const html = renderIndex([reviewJourney(JOURNEY, [record([ran({ id: "a" })])])], [JOURNEY], RUN);
    expect(html).toContain('<a href="first-day.html" title="The first day">Installation and Setup</a>');
    expect(html).toContain('<a class="sq none" href="first-day.html#step-2" title="2. Step B (Linux x64): not reached"');
    expect(html).not.toContain("sq unrun");
  });

  it("asks search engines not to index a page", () => {
    expect(renderIndex([], [JOURNEY], RUN)).toContain('<meta name="robots" content="noindex">');
  });

  it("reads records at any depth, skips other JSON, writes a page per journey and the index, and summarizes the reference platform", () => {
    const input = scratch();
    mkdirSync(join(input, "journeys-results-scripted-linux", "review"), { recursive: true });
    writeFileSync(join(input, "journeys-results-scripted-linux", "results.json"), JSON.stringify({ testResults: [] }));
    const fresh = reviewedJourney("first-day")!;
    const steps: StepRecord[] = [ran({ id: "install", responseMs: 40_000 }), ran({ id: "scan", responseMs: 17_000 }), { id: "first-edit", interactions: 1, responseMs: 150, steer: "none", passed: false, failure: "the session is steered" }];
    writeFileSync(join(input, "journeys-results-scripted-linux", "review", "first-day.linux-x64.json"), JSON.stringify(record(steps)));
    // own-rules ran only on macOS; packs' Linux record was cut short by a job killed mid-write.
    mkdirSync(join(input, "journeys-results-scripted-macos", "review"), { recursive: true });
    writeFileSync(join(input, "journeys-results-scripted-macos", "review", "own-rules.darwin-arm64.json"), JSON.stringify({ journey: "own-rules", platform: "darwin-arm64", core: "0.2.4", steps: [ran({ id: "noisy-steered" })] }));
    writeFileSync(join(input, "journeys-results-scripted-linux", "review", "packs.linux-x64.json"), '{"journey": "packs", "pla');
    // team's Linux record is JSON of another shape, as after a change to the recorder.
    writeFileSync(join(input, "journeys-results-scripted-linux", "review", "team.linux-x64.json"), JSON.stringify({ journey: "team", steps: {} }));
    const warned = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const records = readRecords(input);
    expect(warned.mock.calls.map(([line]) => String(line)).sort()).toEqual([
      expect.stringMatching(/packs\.linux-x64\.json is left out, as it could not be read as JSON: /u),
      expect.stringMatching(/team\.linux-x64\.json is left out, as it is not a review record$/u),
    ]);
    warned.mockRestore();
    expect(records.map((each) => each.journey).sort()).toEqual(["first-day", "own-rules"]);
    expect(readRecords(join(input, "no-job-uploaded"))).toEqual([]);

    const out = join(scratch(), "pages");
    const { summary: lines, headline } = buildReview(records, out, RUN);
    // The tracking issue's line: the summary's head without where the pages are.
    expect(headline).toBe("2 steps need attention, 6 journeys have no data on Linux x64");
    expect(readdirSync(out).sort()).toEqual(["first-day.html", "index.html", "own-rules.html"]);
    // A journey with no Linux record is listed, so the head line never reads clean without it.
    expect(lines).toEqual([
      "Journey review: 2 steps need attention, 6 journeys have no data on Linux x64 · pages in the artifact journeys-review",
      `- first-day, ${fresh.steps.find((step) => step.id === "scan")!.title}: 17 s (acceptable 10 s)`,
      `- first-day, ${fresh.steps.find((step) => step.id === "first-edit")!.title}: failed: the session is steered; no steer`,
      "- own-rules: no Linux x64 data",
      ...REVIEWED_JOURNEYS.filter((journey) => !["first-day", "own-rules"].includes(journey.id)).map((journey) => `- ${journey.id}: no Linux x64 data`),
    ]);
    const clean = reviewJourney(fresh, [record([ran({ id: "install", responseMs: 40_000 })])]);
    expect(summaryLines([clean])[0]).toBe("Journey review: every step within budget on Linux x64 · pages in the artifact journeys-review");
    expect(summaryLines([clean], [reviewedJourney("packs")!])[0]).toBe("Journey review: 1 journey has no data on Linux x64 · pages in the artifact journeys-review");
    const index = readFileSync(join(out, "index.html"), "utf8");
    expect(index).toContain('href="first-day.html"');
    expect(index).toContain("No review data in this run");
    expect(index, "a journey with no data is listed once, in the grid").not.toContain("No review data from this run for:");
  });

  it("says nothing was compared when no record is from the reference platform", () => {
    const review = reviewJourney(JOURNEY, [record([ran({ id: "a" })], "win32-x64")]);
    expect(summaryLines([review])).toEqual(["Journey review: no Linux x64 data, so nothing compared with the budgets · pages in the artifact journeys-review"]);
    expect(reviewHeadline([review])).toBe("no Linux x64 data, so nothing compared with the budgets");
    expect(reviewHeadline([])).toBe("no review data in this run");
    expect(summaryLines([])).toEqual(["Journey review: no review data in this run."]);
  });

  it("writes the headline to the step's output file, for the nightly's tracking issue", () => {
    const folder = scratch();
    const output = join(folder, "github-output");
    writeFileSync(output, "earlier=kept\n");
    // From the repository's root, where tsx resolves, whatever folder the tests run from.
    execFileSync(process.execPath, ["--import", "tsx", fileURLToPath(new URL("./review/build.ts", import.meta.url)), "--in", join(folder, "none"), "--out", join(folder, "pages"), "--output", output], {
      cwd: fileURLToPath(new URL("..", import.meta.url)),
      env: { ...process.env, GITHUB_RUN_ID: "" },
    });
    expect(readFileSync(output, "utf8")).toBe("earlier=kept\nheadline=no review data in this run\n");
  });

  it("writes this run's data without screenshots or output, and reads earlier runs' back as history", () => {
    const history = scratch();
    const shot = { png: "iVBOR", width: 1, height: 1, pins: [] };
    writeData([record([ran({ id: "a", productText: "Added.", screenshot: shot })])], join(history, "7"), { ...RUN, runUrl: "https://example.test/runs/7", branch: "main" });
    mkdirSync(join(history, "8"));
    writeFileSync(join(history, "8", "first-day.linux-x64.json"), JSON.stringify(record([ran({ id: "a" })])));
    mkdirSync(join(history, "9"));
    writeFileSync(join(history, "9", "run.json"), "{");
    mkdirSync(join(history, "10"));
    writeFileSync(join(history, "10", "run.json"), "null");
    mkdirSync(join(history, "11"));
    writeFileSync(join(history, "11", "run.json"), JSON.stringify({ runUrl: "https://example.test/runs/11" }));
    // A record with a step that is no object is left out; the run is kept.
    writeFileSync(join(history, "7", "first-day.win32-x64.json"), JSON.stringify({ ...record([ran({ id: "a" })]), platform: "win32-x64", steps: [null] }));
    const warned = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const runs = readHistory(history);
    // Sorted, as the folders are read in no set order: "10" sorts before "7".
    expect(warned.mock.calls.map(([line]) => String(line)).sort()).toEqual([
      expect.stringMatching(/10\/run\.json is left out, as it names no time the run was built/u),
      expect.stringMatching(/11\/run\.json is left out, as it names no time the run was built/u),
      expect.stringMatching(/7\/first-day\.win32-x64\.json is left out, as it is not a review record/u),
      expect.stringMatching(/9\/run\.json is left out, as it could not be read as JSON: /u),
    ]);
    warned.mockRestore();
    expect(runs, "a folder without run.json is no run").toEqual([{ ...RUN, runUrl: "https://example.test/runs/7", branch: "main", records: [record([ran({ id: "a" })])] }]);
    expect(readHistory(join(history, "none"))).toEqual([]);
  });

  it("reads the latest release's run as the newest run in its folder, and none from a folder with none", () => {
    const releases = scratch();
    writeData([{ ...record([ran({ id: "a" })]), core: "0.2.6" }], join(releases, "1"), { builtAt: "2026-12-09T22:00:00.000Z" });
    writeData([{ ...record([ran({ id: "a" })]), core: "0.2.6" }], join(releases, "2"), { builtAt: "2026-12-10T22:00:00.000Z", runUrl: "https://example.test/runs/2" });
    expect(readRelease(releases)).toMatchObject({ builtAt: "2026-12-10T22:00:00.000Z", runUrl: "https://example.test/runs/2" });
    expect(readRelease(join(releases, "none"))).toBeUndefined();
  });

  it("names the run from GitHub's variables", () => {
    const github = { GITHUB_SERVER_URL: "https://github.com", GITHUB_REPOSITORY: "o/r", GITHUB_RUN_ID: "7", JOURNEYS_COMMIT: "abc" };
    expect(runInfo({ ...github, GITHUB_REF_NAME: "main", GITHUB_REF_TYPE: "branch" }, RUN.builtAt)).toEqual({ ...RUN, runUrl: "https://github.com/o/r/actions/runs/7", commit: "abc", branch: "main" });
    expect(runInfo({ ...github, GITHUB_REF_NAME: "v0.2.6", GITHUB_REF_TYPE: "tag" }, RUN.builtAt), "a release run's tag is no branch").toEqual({ ...RUN, runUrl: "https://github.com/o/r/actions/runs/7", commit: "abc" });
    expect(runInfo({}, RUN.builtAt)).toEqual(RUN);
  });
});

const SETUP_IDS = { install: "install", answers: { sessions: "sessions", "read-repo": "scan", "confirm-packs": "start-packs" } };
const ANSWERS = [{ question: "sessions", elapsedMs: 300 }, { question: "repo-config", elapsedMs: 50 }, { question: "read-repo", elapsedMs: 17_000 }, { question: "confirm-packs", elapsedMs: 13_000 }];

/** Fills `progress` as `setUpRerail` does: the first run, its screens, the first `answered` answers, and the question being answered. */
function settingUp(progress: SetupProgress, answered: number, answering?: string): void {
  progress.firstRunElapsedMs = 42_000;
  progress.firstRunStderr = [{ text: "Downloading @neralabs/rerail@0.2.4 from npm…", at: 1 }, { text: "npm notice New major version of npm available!", at: 2 }];
  Object.assign(progress.questions, { sessions: "Allow?", "repo-config": "Use the config?", "read-repo": "Scan?", "confirm-packs": "4 packs suggested" });
  progress.answers.push(...ANSWERS.slice(0, answered));
  if (answering !== undefined) progress.answering = answering;
}

describe("the recorder", () => {
  const redaction = () => ({ secrets: ["tok-0123456789"], paths: [{ path: "/private/tmp/rerail-journey-a/repo", as: "<repo>" }] });

  it("writes nothing without a folder, yet refuses a journey or step steps.ts does not have", async () => {
    const review = journeyReview("first-day", { core: () => "0.2.4", redaction, dir: "" });
    expect(await review.step("sessions", async (step) => step.typed(async () => 7))).toBe(7);
    expect(() => journeyReview("api-routes", { core: () => "0.2.4", redaction })).toThrow("no journey api-routes");
    await expect(review.step("nope", async () => undefined)).rejects.toThrow("journeys/review/steps/first-day.ts has no step nope");
  });

  it("times and counts each action, records an agent call's hooks and steer, and keeps a step that throws as failed", async () => {
    const dir = scratch();
    const review = journeyReview("first-day", { core: () => "0.2.4", redaction, dir, platform: "linux-x64" });
    await review.step("scan", async (step) => {
      await step.typed(async () => undefined);
      step.text("Manage http://127.0.0.1:1/?code=x in /private/tmp/rerail-journey-a/repo with tok-0123456789");
    });
    const runs = [{ event: "SessionStart", startedAt: 0, endedAt: 100 }];
    const session = { hookRuns: () => runs };
    await review.step("first-edit", (step) =>
      step.agentCall(session, async () => {
        // Only the call's own hooks are its time: not the turn's prompt or its end.
        runs.push(
          { event: "UserPromptSubmit", startedAt: 150, endedAt: 190 },
          { event: "PreToolUse", startedAt: 200, endedAt: 260 },
          { event: "PostToolUse", startedAt: 300, endedAt: 340 },
          { event: "Stop", startedAt: 400, endedAt: 900 },
        );
        return { steers: [{}], steeredAtResult: false, output: "Rerail found 1 problem\n" };
      }),
    );
    await expect(review.step("fix", async () => {
      throw new Error("expected false to be true\nmore");
    })).rejects.toThrow("expected false");

    const written = JSON.parse(readFileSync(join(dir, "first-day.linux-x64.json"), "utf8")) as ReviewRecord;
    expect(written.steps.map(({ id, interactions, passed }) => ({ id, interactions, passed }))).toEqual([
      { id: "scan", interactions: 1, passed: true },
      { id: "first-edit", interactions: 1, passed: true },
      { id: "fix", interactions: 0, passed: false },
    ]);
    expect(written.steps[0]!.productText).toBe("Manage [dashboard link] in <repo> with ***");
    expect(written.steps[1]).toMatchObject({ responseMs: 100, steer: "late", productText: "Rerail found 1 problem" });
    expect(written.steps[2]!.failure).toBe("expected false to be true");

    await expect(review.step("overview", async () => {
      throw new Error("set-up stopped at error:\nnpm installed core without its engine.\nmore");
    })).rejects.toThrow();
    const again = JSON.parse(readFileSync(join(dir, "first-day.linux-x64.json"), "utf8")) as ReviewRecord;
    expect(again.steps.at(-1)!.failure).toBe("set-up stopped at error: npm installed core without its engine.");
  });

  it("records a session's start, a click with its result, an action timed elsewhere, and a turn's late steer", async () => {
    const dir = scratch();
    const review = journeyReview("own-rules", { core: () => "0.2.5", redaction, dir, platform: "linux-x64" });
    const runs = [{ event: "SessionStart", startedAt: 0, endedAt: 30 }];
    const session = { hookRuns: () => runs };
    await review.step("noisy-steered", async (step) => {
      await step.sessionEvent(session, async () => {
        runs.push({ event: "SessionStart", startedAt: 40, endedAt: 75 });
        return "Rerail is on in this repo\n";
      });
      await step.agentCall(session, async () => ({ steers: [{}], steeredAtResult: false, output: "late" }));
    });
    expect(await review.step("turn-off", (step) => step.click(async () => "flipped"))).toBe("flipped");
    await review.step("open-sheet", async (step) => step.acted(1_250));
    const written = JSON.parse(readFileSync(join(dir, "own-rules.linux-x64.json"), "utf8")) as ReviewRecord;
    expect(written.core).toBe("0.2.5");
    expect(written.steps[0]).toMatchObject({ id: "noisy-steered", interactions: 1, responseMs: 35, steer: "late" });
    expect(written.steps[1]).toMatchObject({ id: "turn-off", interactions: 1, passed: true });
    expect(written.steps[2]).toMatchObject({ id: "open-sheet", interactions: 1, responseMs: 1_250 });
  });

  it("keeps the time of an action that throws", async () => {
    const dir = scratch();
    const review = journeyReview("own-rules", { core: () => "0.2.4", redaction, dir, platform: "linux-x64" });
    await expect(review.step("turn-off", (step) => step.click(async () => {
      await new Promise((resolve) => setTimeout(resolve, 30));
      throw new Error("the switch never flipped");
    }))).rejects.toThrow("never flipped");
    const runs: Array<{ event: string; startedAt: number; endedAt: number }> = [];
    await expect(review.step("noisy-steered", (step) => step.agentCall({ hookRuns: () => runs }, async () => {
      runs.push({ event: "PreToolUse", startedAt: 0, endedAt: 70 });
      throw new Error("the hook failed");
    }))).rejects.toThrow("the hook failed");
    const written = JSON.parse(readFileSync(join(dir, "own-rules.linux-x64.json"), "utf8")) as ReviewRecord;
    expect(written.steps[0]).toMatchObject({ id: "turn-off", interactions: 1, passed: false, failure: "the switch never flipped" });
    expect(written.steps[0]!.responseMs).toBeGreaterThanOrEqual(25);
    expect(written.steps[1]).toMatchObject({ id: "noisy-steered", interactions: 1, responseMs: 70, passed: false });
    // The file is written whole and renamed into place: nothing half-written is left beside it.
    expect(readdirSync(dir)).toEqual(["own-rules.linux-x64.json"]);
  });

  it("never fails a step or hides its error when a redaction, a screenshot or the write fails", async () => {
    const warned = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    try {
      const blocked = join(scratch(), "a-file");
      writeFileSync(blocked, "");
      const broken = () => {
        throw new Error("no sandbox yet");
      };
      const review = journeyReview("own-rules", { core: () => "0.2.4", redaction: broken, dir: join(blocked, "review"), platform: "linux-x64" });
      const page = { viewportSize: () => ({ width: 10, height: 10 }), screenshot: async () => Promise.reject(new Error("page closed")) };
      await review.step("open-sheet", async (step) => {
        step.text("tok-0123456789");
        await step.screenshot(page as never, []);
      });
      await expect(review.step("quiet", async () => {
        throw new Error("the rule still steered");
      })).rejects.toThrow("the rule still steered");
      expect(warned.mock.calls.map(([line]) => String(line))).toEqual(expect.arrayContaining([
        expect.stringContaining("a text not recorded: no sandbox yet"),
        expect.stringContaining("step open-sheet's screenshot not recorded: page closed"),
        expect.stringContaining("the data not recorded"),
      ]));
    } finally {
      warned.mockRestore();
    }
  });

  it("takes no screenshot when nothing is recorded", async () => {
    const review = journeyReview("own-rules", { core: () => "0.2.4", redaction, dir: "" });
    const page = { viewportSize: vi.fn(() => null), screenshot: vi.fn(async () => Buffer.from("")) };
    await review.step("open-sheet", async (step) => step.screenshot(page as never, []));
    expect(page.screenshot).not.toHaveBeenCalled();
    expect(page.viewportSize).not.toHaveBeenCalled();
  });

  it("runs the steps of a variant the review does not show without writing them", async () => {
    const dir = scratch();
    const review = journeyReview("own-rules", { core: () => "0.2.4", redaction, dir, record: false });
    await review.step("list", async (step) => step.typed(async () => undefined));
    expect(readdirSync(dir)).toEqual([]);
  });

  it("drops an earlier attempt's steps at a retry, so a retry that fails sooner shows only its own", async () => {
    const dir = scratch();
    const review = journeyReview("own-rules", { core: () => "0.2.4", redaction, dir, platform: "linux-x64" });
    const ids = (): string[] => (JSON.parse(readFileSync(join(dir, "own-rules.linux-x64.json"), "utf8")) as ReviewRecord).steps.map((step) => step.id);
    await review.step("decline-steered", async () => undefined);
    await review.step("decline", async () => undefined);
    review.forget(["decline", "list"]);
    expect(ids()).toEqual(["decline-steered"]);
    await review.step("list", async () => undefined);
    expect(ids()).toEqual(["decline-steered", "list"]);
  });

  it("records set-up's run and each question it answered as steps, with the screen each answer brought", async () => {
    const dir = scratch();
    const review = journeyReview("first-day", { core: () => "0.2.4", redaction, dir, platform: "linux-x64" });
    const screens = await reviewedSetUp(review, SETUP_IDS, async (progress) => {
      settingUp(progress, ANSWERS.length);
      return { questions: progress.questions, summary: "Rerail is on", firstRunStderr: [], firstRunEndedAt: 3 };
    });
    expect(screens.summary).toBe("Rerail is on");
    const written = JSON.parse(readFileSync(join(dir, "first-day.linux-x64.json"), "utf8")) as ReviewRecord;
    expect(written.steps.map(({ id, responseMs, interactions, productText }) => ({ id, responseMs, interactions, productText }))).toEqual([
      { id: "install", responseMs: 42_000, interactions: 1, productText: "Downloading @neralabs/rerail@0.2.4 from npm…" },
      { id: "sessions", responseMs: 300, interactions: 1, productText: "Use the config?" },
      { id: "scan", responseMs: 17_000, interactions: 1, productText: "4 packs suggested" },
      { id: "start-packs", responseMs: 13_000, interactions: 1, productText: "Rerail is on" },
    ]);
  });

  it("records a set-up that throws on the step it failed in, and nothing after it", async () => {
    const failing = async (fill: (progress: SetupProgress) => void): Promise<ReviewRecord["steps"]> => {
      const dir = scratch();
      const review = journeyReview("first-day", { core: () => "0.2.4", redaction, dir, platform: "linux-x64" });
      await expect(reviewedSetUp(review, SETUP_IDS, async (progress): Promise<SetupScreens> => {
        fill(progress);
        throw new Error("set-up stopped at error:\nnpm installed core without its engine.");
      })).rejects.toThrow("set-up stopped");
      return (JSON.parse(readFileSync(join(dir, "first-day.linux-x64.json"), "utf8")) as ReviewRecord).steps;
    };
    const summarized = (steps: ReviewRecord["steps"]) => steps.map(({ id, passed, interactions, responseMs }) => ({ id, passed, interactions, responseMs }));

    // Before set-up's first screen: the install.
    const install = await failing(() => undefined);
    expect(summarized(install)).toEqual([{ id: "install", passed: false, interactions: 1, responseMs: expect.any(Number) }]);
    expect(install[0]!.failure).toBe("set-up stopped at error: npm installed core without its engine.");

    // While answering a question the review has a step for: that step, untimed.
    expect(summarized(await failing((progress) => settingUp(progress, 2, "read-repo")))).toEqual([
      { id: "install", passed: true, interactions: 1, responseMs: 42_000 },
      { id: "sessions", passed: true, interactions: 1, responseMs: 300 },
      { id: "scan", passed: false, interactions: 1, responseMs: undefined },
    ]);

    // While answering a question it has none for, or after the last answer: the step whose answer brought it.
    expect(summarized(await failing((progress) => settingUp(progress, 1, "repo-config"))).at(-1)).toEqual({ id: "sessions", passed: false, interactions: 1, responseMs: 300 });
    expect(summarized(await failing((progress) => settingUp(progress, ANSWERS.length))).at(-1)).toEqual({ id: "start-packs", passed: false, interactions: 1, responseMs: 13_000 });
  });

  it("never lets the token, a code, a link or a sandbox path reach the pages", async () => {
    const dir = scratch();
    const review = journeyReview("first-day", { core: () => "0.2.4", redaction: () => ({ secrets: ["tok-0123456789", "code-55aa77"], paths: [{ path: "/private/tmp/rerail-journey-a", as: "<sandbox>" }] }), dir, platform: "linux-x64" });
    const leaky = "tok-0123456789 code-55aa77 http://localhost:20040/#rules /private/tmp/rerail-journey-a/home";
    await review.step("start-packs", async (step) => step.text(leaky)).catch(() => undefined);
    await review.step("overview", async () => {
      throw new Error(leaky);
    }).catch(() => undefined);
    const out = join(scratch(), "pages");
    buildReview(readRecords(dir), out, RUN);
    for (const name of readdirSync(out)) {
      const html = readFileSync(join(out, name), "utf8");
      for (const leak of ["tok-0123456789", "code-55aa77", "localhost:20040", "/private/tmp/rerail-journey-a"]) expect(html, `${name} holds ${leak}`).not.toContain(leak);
    }
  });
});
