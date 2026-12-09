/**
 * The journey review's HTML: one page per reviewed journey, with its emotion arc, a card per step and what hurts most,
 * and an index page that strings the journeys into the overall flow. Pure functions of the review data: no file, clock
 * or network is read, every product text is escaped, and images are inlined, so a page has no external asset.
 */
import { attentionLine, formatMs, judgeJourney, needsAttention, overage, type BudgetStatus, type StepVerdict } from "./compare.js";
import { REFERENCE_PLATFORM, type JourneySpec, type ReviewRecord, type Score, type Screenshot, type SteerArrival, type StepRecord } from "./types.js";

/** Where the pages came from, for each page's footer. */
export interface RunInfo {
  /** The journeys run's page, such as `https://github.com/<owner>/<repo>/actions/runs/<id>`. */
  runUrl?: string;
  /** The commit whose journeys ran. */
  commit?: string;
  /** When the pages were built, ISO 8601. */
  builtAt: string;
}

/** A journey's review: its steps judged from the record of the platform the arc shows, and the other platforms'. */
export interface JourneyReview {
  spec: JourneySpec;
  /** The record the arc and the budget statuses come from: the reference platform's when there is one. */
  primary: ReviewRecord;
  /** The other platforms' records, whose response times are shown beside the primary's. */
  others: ReviewRecord[];
  verdicts: StepVerdict[];
}

const FEELINGS: Record<Score, { emoji: string; word: string }> = {
  2: { emoji: "😄", word: "delighted" },
  1: { emoji: "🙂", word: "on track" },
  0: { emoji: "😐", word: "neutral" },
  [-1]: { emoji: "😕", word: "frustrated" },
  [-2]: { emoji: "😣", word: "stuck" },
};

const STATUS_WORDS: Record<BudgetStatus, string> = {
  optimal: "within optimal",
  acceptable: "within acceptable",
  over: "over budget",
  "not-measured": "not measured",
  "not-compared": "not compared",
};

/**
 * The release a candidate's core version is: its version tag (`v<core>`), which published it; or, for a nightly build of
 * main (`<next>-main.g<commit>`, `scripts/release/candidates/main-build.mjs`), which is never published, the tag of the
 * release expected to publish what main holds (`v<next>`), with the build's version.
 */
export function releaseCandidate(core: string): { tag: string; build?: string } {
  const main = /^(\d+\.\d+\.\d+)-main\.g[0-9a-f]+$/u.exec(core);
  return main === null ? { tag: `v${core}` } : { tag: `v${main[1]}`, build: core };
}

/** A journey page's name of the candidate: the release's tag, and the build's version for a build of main. */
function candidateName(core: string): string {
  const { tag, build } = releaseCandidate(core);
  return build === undefined ? `Release candidate ${tag}` : `Release candidate ${tag}, build ${build}`;
}

/** Who the journey is about, their goal, and the coding agent's mistake where one takes part. */
function whoBlock(spec: JourneySpec): string {
  const mistake = spec.mistake === undefined ? "" : `<div><span class="k">The mistake</span>${escapeHtml(spec.mistake)}</div>`;
  return `<div class="who"><div><span class="k">Who</span>${escapeHtml(spec.who)}</div><div><span class="k">Goal</span>${escapeHtml(spec.goal)}</div>${mistake}</div>`;
}

/** Which release the records are of, in a line: the tag, and a build of main as a build for that tag's release. */
function candidateLine(core: string): string {
  const { tag, build } = releaseCandidate(core);
  return build === undefined ? `The version the tag ${tag} published.` : `Not published yet: a build of main, ${build}, for the next release, ${tag}.`;
}

/** The page file of a journey, relative to the index. */
export const pageFile = (journeyId: string): string => `${journeyId}.html`;

/** Escapes text for HTML element content and attribute values. */
export function escapeHtml(text: string): string {
  return text.replace(/&/gu, "&amp;").replace(/</gu, "&lt;").replace(/>/gu, "&gt;").replace(/"/gu, "&quot;").replace(/'/gu, "&#39;");
}

/** A platform's name for people: `linux-x64` reads `Linux x64`. */
export function platformName(platform: string): string {
  const [os = platform, arch = ""] = platform.split("-");
  const names: Record<string, string> = { linux: "Linux", darwin: "macOS", win32: "Windows" };
  return `${names[os] ?? os} ${arch}`.trim();
}

/**
 * The review of `spec` from its records, one per platform: the reference platform's record is the primary one when
 * there is one, otherwise the first by platform name.
 */
export function reviewJourney(spec: JourneySpec, records: readonly ReviewRecord[]): JourneyReview {
  const sorted = [...records].sort((a, b) => a.platform.localeCompare(b.platform));
  const primary = sorted.find((record) => record.platform === REFERENCE_PLATFORM) ?? sorted[0];
  if (primary === undefined) throw new Error(`no review record of ${spec.id}`);
  return { spec, primary, others: sorted.filter((record) => record !== primary), verdicts: judgeJourney(spec, primary.steps, { reference: primary.platform === REFERENCE_PLATFORM }) };
}

/** What hurts most: the steps below zero, lowest score first, then furthest over budget; at most five. */
export function hurtsMost(verdicts: readonly StepVerdict[]): StepVerdict[] {
  return verdicts
    .map((verdict, index) => ({ verdict, index }))
    .filter(({ verdict }) => verdict.score < 0)
    .sort((a, b) => a.verdict.score - b.verdict.score || overage(b.verdict) - overage(a.verdict) || a.index - b.index)
    .slice(0, 5)
    .map(({ verdict }) => verdict);
}

/** What would make it happy, for one step that hurts: its authored fix, or what reaching its budget would take. */
export function wouldHelp(verdict: StepVerdict): string {
  if (verdict.spec.fix !== undefined) return verdict.spec.fix;
  const { spec, record } = verdict;
  if (record === undefined) return "No fix proposed yet.";
  const reasons: Array<[boolean, () => string]> = [
    [!record.passed, () => `Make “${spec.expected}” hold.`],
    [record.knownBug !== undefined, () => `Fix ${record.knownBug}.`],
    [verdict.steer === "over", () => "Steer the agent in the answer to the edit's own result."],
    [verdict.response === "over", () => `Bring the response from ${formatMs(record.responseMs!)} under ${formatMs(spec.budget.responseMs!.optimal)}.`],
    [verdict.interactions === "over", () => `Bring it from ${record.interactions} interactions to ${spec.budget.interactions.optimal}.`],
  ];
  return reasons.find(([applies]) => applies)?.[1]() ?? "No fix proposed yet.";
}

function stepNumber(review: JourneyReview, verdict: StepVerdict): number {
  return review.verdicts.indexOf(verdict) + 1;
}

const sign = (score: number): string => (score > 0 ? `+${score}` : String(score));

/** Where the arc's steps sit in an SVG of `width` by `height`, inside `margin` (left, right, top, bottom). */
function arcGeometry(count: number, width: number, height: number, margin: [number, number, number, number]) {
  const [left, right, top, bottom] = margin;
  const x = (index: number): number => left + (count === 1 ? (width - left - right) / 2 : (index * (width - left - right)) / (count - 1));
  const y = (score: number): number => top + ((2 - score) * (height - top - bottom)) / 4;
  const bands = `<rect class="band-good" x="${left}" y="${top}" width="${width - left - right}" height="${y(0) - top}"/><rect class="band-bad" x="${left}" y="${y(0)}" width="${width - left - right}" height="${y(-2) - y(0)}"/>`;
  return { x, y, left, right, bands };
}

function curve(verdicts: readonly StepVerdict[], x: (index: number) => number, y: (score: number) => number): string {
  return `<path class="curve" d="${verdicts.map((verdict, index) => `${index === 0 ? "M" : "L"}${x(index).toFixed(1)},${y(verdict.score).toFixed(1)}`).join(" ")}"/>`;
}

/** The page's emotion arc: a green band above zero, a red band below, a numbered dot per step linking to its card. */
function arcSvg(verdicts: readonly StepVerdict[]): string {
  const [width, height] = [900, 220];
  const { x, y, left, right, bands } = arcGeometry(verdicts.length, width, height, [44, 20, 18, 34]);
  const grid = [2, 1, 0, -1, -2].map((score) => `<line class="grid${score === 0 ? " zero" : ""}" x1="${left}" x2="${width - right}" y1="${y(score)}" y2="${y(score)}"/><text class="axis" x="${left - 10}" y="${y(score) + 4}" text-anchor="end">${sign(score)}</text>`).join("");
  const dots = verdicts
    .map((verdict, index) => {
      const hollow = verdict.record?.responseMs === undefined ? " hollow" : "";
      return `<a href="#step-${index + 1}"><circle class="dot s${verdict.score}${hollow}" cx="${x(index)}" cy="${y(verdict.score)}" r="13"/><text class="dotnum" x="${x(index)}" y="${y(verdict.score) + 4.5}" text-anchor="middle">${index + 1}</text></a><text class="axis" x="${x(index)}" y="${height - 10}" text-anchor="middle">${FEELINGS[verdict.score].emoji}</text>`;
    })
    .join("");
  return `<svg viewBox="0 0 ${width} ${height}" role="img" aria-label="How each step felt, from −2 to +2">${bands}${grid}${curve(verdicts, x, y)}${dots}</svg>`;
}

/** The index's small arc of a journey. */
function sparkline(verdicts: readonly StepVerdict[]): string {
  const [width, height] = [280, 70];
  const { x, y, left, right, bands } = arcGeometry(verdicts.length, width, height, [6, 6, 6, 6]);
  const dots = verdicts.map((verdict, index) => `<circle class="dot s${verdict.score}" cx="${x(index)}" cy="${y(verdict.score)}" r="4"/>`).join("");
  return `<svg viewBox="0 0 ${width} ${height}" role="img" aria-label="How each step felt">${bands}<line class="grid zero" x1="${left}" x2="${width - right}" y1="${y(0)}" y2="${y(0)}"/>${curve(verdicts, x, y)}${dots}</svg>`;
}

function metric(label: string, value: string, budget: string, status: BudgetStatus, others: string): string {
  return `<div class="metric ${status}"><span class="k">${label}</span><span class="v">${escapeHtml(value)}</span><span class="b">${escapeHtml(budget)} · ${STATUS_WORDS[status]}</span>${others === "" ? "" : `<span class="b">${escapeHtml(others)}</span>`}</div>`;
}

function otherTimes(review: JourneyReview, stepId: string): string {
  return review.others
    .map((record) => ({ record, step: record.steps.find((step) => step.id === stepId) }))
    .filter(({ step }) => step?.responseMs !== undefined)
    .map(({ record, step }) => `${platformName(record.platform)} ${formatMs(step!.responseMs!)}`)
    .join(" · ");
}

function screenshotFigure(shot: Screenshot): string {
  const clamp = (value: number): number => Math.min(100, Math.max(0, value));
  const pins = shot.pins.map((pin, index) => `<span class="pin" style="left:${clamp((pin.x / shot.width) * 100).toFixed(2)}%;top:${clamp((pin.y / shot.height) * 100).toFixed(2)}%">${index + 1}</span>`).join("");
  const labels = shot.pins.length === 0 ? "" : `<ol class="pins">${shot.pins.map((pin) => `<li>${escapeHtml(pin.label)}</li>`).join("")}</ol>`;
  return `<figure class="shot"><figcaption>Dashboard, ${Number(shot.width)}×${Number(shot.height)} viewport</figcaption><div class="frame"><img src="data:image/png;base64,${shot.png.replace(/[^A-Za-z0-9+/=]/gu, "")}" alt="The dashboard at this step"/>${pins}</div>${labels}</figure>`;
}

/** What happened, said from the record and the verdict; the product's own text follows it on the card. */
function whatHappened(verdict: StepVerdict): string {
  const { record } = verdict;
  if (record === undefined) return "The run did not reach this step: an earlier step or the journey's set-up failed.";
  const parts: Array<[boolean, () => string]> = [
    [!record.passed, () => `It failed: ${(record.failure ?? "an assertion of the step did not hold").replace(/\.$/u, "")}.`],
    [record.steer !== undefined, () => STEER_HAPPENED[record.steer!]],
    [record.responseMs !== undefined, () => `Answered in ${formatMs(record.responseMs!)}.`],
    [record.knownBug !== undefined, () => `It runs into open bug ${record.knownBug}.`],
  ];
  const said = parts.filter(([applies]) => applies).map(([, text]) => text());
  return said.length === 0 ? "As expected." : said.join(" ");
}

const STEER_HAPPENED: Record<SteerArrival, string> = {
  "at-result": "The steer came in the answer to the edit's own result.",
  late: "The steer came late: at the turn's end or the agent's next call, not in the answer to the edit's result.",
  none: "No steer came.",
};
const STEER_VALUE: Record<SteerArrival, string> = { "at-result": "at its result", late: "late", none: "none" };

/** The step's measures, each against its budget. */
function metrics(review: JourneyReview, verdict: StepVerdict): string {
  const { spec, record } = verdict;
  const { responseMs, interactions, steer } = spec.budget;
  const shown: string[] = [];
  if (responseMs !== undefined) shown.push(metric("Response", record?.responseMs === undefined ? "—" : formatMs(record.responseMs), `${formatMs(responseMs.optimal)} / ${formatMs(responseMs.acceptable)}`, verdict.response, otherTimes(review, spec.id)));
  shown.push(metric("Interactions", record === undefined ? "—" : String(record.interactions), `${interactions.optimal} / ${interactions.acceptable}`, verdict.interactions, ""));
  if (steer !== undefined) shown.push(metric("Steer", record?.steer === undefined ? "—" : STEER_VALUE[record.steer], "at its result / late", verdict.steer, ""));
  return shown.join("");
}

function fixBlock(verdict: StepVerdict): string {
  if (verdict.record === undefined) return `<div class="fix unrun"><span class="k">The fix</span>Not known: the run did not reach this step.</div>`;
  if (!needsAttention(verdict) && verdict.score >= 0) return `<div class="fix none"><span class="k">The fix</span>Nothing to fix: within budget.</div>`;
  return `<div class="fix"><span class="k">The fix</span>${escapeHtml(verdict.spec.fix ?? "No fix proposed yet: for design and product to fill in, in the journey's file in journeys/review/steps/.")}</div>`;
}

function productText(record: StepRecord | undefined): string {
  if (record?.productText === undefined || record.productText === "") return "";
  return `<figure class="term"><figcaption>Exact product text</figcaption><pre>${escapeHtml(record.productText)}</pre></figure>`;
}

function stageCard(review: JourneyReview, verdict: StepVerdict, index: number): string {
  const { spec, record } = verdict;
  const feeling = FEELINGS[verdict.score];
  const personNote = spec.score === undefined ? "" : `<span class="note">A person scored it: ${escapeHtml(spec.score.reason)}</span>`;
  return `<article class="stage" id="step-${index + 1}">
<header><span class="num s${verdict.score}">${index + 1}</span><div><h3>${escapeHtml(spec.title)}</h3><p class="meta">${escapeHtml(spec.where)} · <span class="emoji">${feeling.emoji}</span> ${feeling.word} · score ${sign(verdict.score)} <span class="by">${verdict.scoredBy === "person" ? "scored by a person" : "derived"}</span></p></div><div class="metrics">${metrics(review, verdict)}</div></header>
<dl class="story"><dt>What I did</dt><dd>${escapeHtml(spec.did)}</dd><dt>What I expected</dt><dd>${escapeHtml(spec.expected)}</dd><dt>What happened</dt><dd>${escapeHtml(whatHappened(verdict))}${personNote}</dd></dl>
${productText(record)}
${record?.screenshot === undefined ? "" : screenshotFigure(record.screenshot)}
${fixBlock(verdict)}
</article>`;
}

const STYLE = `:root{--bg:#f6f5f2;--ink:#1d1f24;--muted:#626875;--line:#e2e0da;--card:#fff;--good:#1f8a4c;--good-band:#e3f3e9;--bad:#c2410c;--bad-band:#fbe7e1;--warn:#a16207;--accent:#3949ab;--mono:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--ink);font:15px/1.55 -apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,sans-serif}
main{max-width:1040px;margin:0 auto;padding:28px 24px 64px}a{color:var(--accent)}
.eyebrow{font-size:12px;letter-spacing:.08em;text-transform:uppercase;color:var(--muted);margin:0}
h1{font-size:28px;line-height:1.2;margin:4px 0 16px}h2{font-size:18px;margin:0 0 8px}h3{margin:0;font-size:17px}
.who{display:grid;grid-template-columns:repeat(auto-fit,minmax(0,1fr));gap:12px;margin-bottom:22px}
.who div,.panel,.stage,.journey{background:var(--card);border:1px solid var(--line);border-radius:12px}
.who div{padding:12px 14px}.k{display:block;font-size:11px;letter-spacing:.07em;text-transform:uppercase;color:var(--muted);margin-bottom:2px}
.candidate{font-size:15px;color:var(--muted);margin:-8px 0 24px}
.run{display:flex;flex-wrap:wrap;gap:6px 16px;font-size:13px;color:var(--muted);margin:-8px 0 20px}
.panel{padding:16px 16px 6px;margin-bottom:28px}svg{width:100%;height:auto;display:block}
.band-good{fill:var(--good-band)}.band-bad{fill:var(--bad-band)}.grid{stroke:#d9d6cf;stroke-width:1}.grid.zero{stroke:#8d8a84;stroke-dasharray:4 4}
.axis{font-size:12px;fill:var(--muted)}.curve{fill:none;stroke:var(--ink);stroke-width:2.5;stroke-linejoin:round}
.dot{stroke:#fff;stroke-width:2.5}.dot.s1,.dot.s2{fill:var(--good)}.dot.s0{fill:#8d8a84}.dot.s-1{fill:var(--warn)}.dot.s-2{fill:var(--bad)}
.dot.hollow{fill:#fff;stroke:#8d8a84;stroke-dasharray:3 2}.dot.hollow+.dotnum{fill:var(--muted)}.dotnum{font-size:12px;font-weight:700;fill:#fff;pointer-events:none}
.legend{display:flex;gap:16px;font-size:12px;color:var(--muted);padding:6px 4px 8px;flex-wrap:wrap}
.stage{padding:18px 20px;margin-bottom:18px}.stage header{display:grid;grid-template-columns:auto 1fr auto;gap:14px;align-items:start}
.num{display:inline-grid;place-items:center;width:34px;height:34px;border-radius:50%;color:#fff;font-weight:700}
.num.s1,.num.s2{background:var(--good)}.num.s0{background:#8d8a84}.num.s-1{background:var(--warn)}.num.s-2{background:var(--bad)}
.meta{margin:2px 0 0;color:var(--muted);font-size:13px}.by{border:1px solid var(--line);border-radius:999px;padding:0 7px;font-size:11px}
.metrics{display:flex;gap:10px;flex-wrap:wrap;justify-content:flex-end}.metric{border:1px solid var(--line);border-radius:8px;padding:6px 10px;min-width:130px}
.metric .v{display:block;font-size:18px;font-weight:650;font-variant-numeric:tabular-nums}.metric .b{display:block;font-size:11px;color:var(--muted)}
.metric.over .v{color:var(--bad)}.metric.optimal .v{color:var(--good)}.metric.acceptable .v{color:var(--warn)}.metric.not-measured .v{color:var(--muted)}
.story{display:grid;grid-template-columns:150px 1fr;gap:6px 16px;margin:16px 0 4px}.story dt{font-weight:600;color:var(--muted);font-size:13px}.story dd{margin:0}
.note{display:block;font-size:12px;color:var(--muted);margin-top:3px}
figure{margin:14px 0 0}figcaption{font-size:11px;letter-spacing:.07em;text-transform:uppercase;color:var(--muted);margin-bottom:6px}
.term pre{margin:0;background:#16181d;color:#e6e6e6;border-radius:8px;padding:12px 14px;font:12.5px/1.5 var(--mono);overflow:auto;white-space:pre-wrap}
.frame{position:relative;border:1px solid var(--line);border-radius:8px;overflow:hidden}.frame img{display:block;width:100%;height:auto}
.pin{position:absolute;transform:translate(-50%,-50%);width:26px;height:26px;border-radius:50%;background:var(--bad);color:#fff;font-weight:700;font-size:13px;display:grid;place-items:center;box-shadow:0 0 0 3px #fff,0 2px 8px rgba(0,0,0,.3)}
.pins{margin:8px 0 0;padding-left:22px;font-size:13.5px}
.fix{margin-top:14px;border-left:3px solid var(--accent);background:#eef0fb;border-radius:0 8px 8px 0;padding:8px 12px}.fix.none{border-color:var(--good);background:var(--good-band)}.fix.unrun{border-color:#8d8a84;background:#efeee9}
.tops{display:grid;grid-template-columns:1fr 1fr;gap:18px;margin:30px 0}.tops section{background:var(--card);border:1px solid var(--line);border-radius:12px;padding:16px 20px}
.tops ol{margin:0;padding-left:20px}.tops li{margin:6px 0}
.journeys{display:grid;gap:14px}.journey{display:grid;grid-template-columns:2fr 1fr;gap:16px;padding:16px 18px;align-items:center}.journey p{margin:4px 0 0;font-size:13px;color:var(--muted)}
.unknown{font-size:13px;color:var(--muted)}
footer{font-size:12.5px;color:var(--muted);border-top:1px solid var(--line);padding-top:14px}
@media (max-width:760px){.who,.tops,.journey{grid-template-columns:1fr}.stage header{grid-template-columns:auto 1fr}.metrics{grid-column:1/-1;justify-content:flex-start}.story{grid-template-columns:1fr}}`;

function page(title: string, body: string): string {
  return `<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${escapeHtml(title)}</title>
<style>${STYLE}</style>
</head>
<body>
<main>
${body}
</main>
</body>
</html>
`;
}

function footer(run: RunInfo, platform: string): string {
  const from = run.runUrl === undefined ? "a journeys run" : `<a href="${escapeHtml(run.runUrl)}">journeys run</a>`;
  return `<footer>Built ${escapeHtml(run.builtAt)} by journeys/review/build.ts from the review data of ${from}${run.commit === undefined ? "" : ` at commit ${escapeHtml(run.commit.slice(0, 10))}`}. The arc and the budget statuses are from ${escapeHtml(platformName(platform))}. Response times are measured where the product answers, and compared with the budgets in journeys/review/steps.ts on ${escapeHtml(platformName(REFERENCE_PLATFORM))} only; interactions and steers on every platform. Scores are derived from those budgets and the step's checks, not felt; a score a person set says so. Tokens, one-time codes, dashboard links and sandbox paths are removed before anything is written.</footer>`;
}

/** One journey's page. */
export function renderJourney(review: JourneyReview, run: RunInfo): string {
  const { spec, primary, verdicts } = review;
  const attention = verdicts.filter(needsAttention).length;
  const notRun = verdicts.filter((verdict) => verdict.record === undefined).length;
  const unknown = primary.steps.filter((step: StepRecord) => !spec.steps.some((each) => each.id === step.id)).map((step) => step.id);
  const hurts = hurtsMost(verdicts);
  const body = `<p class="eyebrow">Journey review · ${escapeHtml(spec.id)} · <a href="index.html">all journeys</a></p>
<h1>${escapeHtml(spec.title)}</h1>
${whoBlock(spec)}
<div class="run"><span>${escapeHtml(candidateName(primary.core))}</span><span>${escapeHtml(platformName(primary.platform))}${primary.platform === REFERENCE_PLATFORM ? "" : `, not the reference platform (${escapeHtml(platformName(REFERENCE_PLATFORM))}): response times are shown, not compared`}</span><span>${verdicts.length} steps · ${attention} need attention${notRun === 0 ? "" : ` · ${notRun} not run`}</span></div>
<section class="panel"><h2>How it felt, step by step</h2>${arcSvg(verdicts)}<div class="legend"><span>Above the line: on track</span><span>Below: friction</span><span>Hollow dot: no response time measured</span><span>Scores derived from the budgets unless marked “scored by a person”</span></div></section>
${verdicts.map((verdict, index) => stageCard(review, verdict, index)).join("\n")}
${unknown.length === 0 ? "" : `<p class="unknown">The run recorded steps journeys/review/steps/${escapeHtml(spec.id)}.ts has no entry for: ${unknown.map(escapeHtml).join(", ")}.</p>`}
<div class="tops"><section><h2>What hurts most</h2>${hurts.length === 0 ? "<p>Nothing: no step is below zero.</p>" : `<ol>${hurts.map((verdict) => `<li><a href="#step-${stepNumber(review, verdict)}">${stepNumber(review, verdict)}. ${escapeHtml(verdict.spec.title)}</a>: ${escapeHtml(attentionLine(verdict) || FEELINGS[verdict.score].word)}</li>`).join("")}</ol>`}</section>
<section><h2>What would make it happy</h2>${hurts.length === 0 ? "<p>Keeping every step within budget.</p>" : `<ol>${hurts.map((verdict) => `<li>${escapeHtml(wouldHelp(verdict))} <a href="#step-${stepNumber(review, verdict)}">Step ${stepNumber(review, verdict)}</a>.</li>`).join("")}</ol>`}</section></div>
${footer(run, primary.platform)}`;
  return page(`Journey review · ${spec.title}`, body);
}

/** The index: the reviewed journeys in the overall flow's order, each with its arc and what needs attention. */
export function renderIndex(reviews: readonly JourneyReview[], missing: readonly JourneySpec[], run: RunInfo): string {
  const rows = reviews
    .map((review) => {
      const attention = review.verdicts.filter(needsAttention);
      const items = attention.length === 0 ? "<p>Every step within budget.</p>" : `<p>${attention.map((verdict) => `${escapeHtml(verdict.spec.title)}: ${escapeHtml(attentionLine(verdict))}`).join("<br>")}</p>`;
      return `<div class="journey"><div><h3><a href="${pageFile(review.spec.id)}">${escapeHtml(review.spec.title)}</a></h3><p>${escapeHtml(platformName(review.primary.platform))} · core ${escapeHtml(review.primary.core)} · ${review.verdicts.length} steps</p>${items}</div>${sparkline(review.verdicts)}</div>`;
    })
    .join("\n");
  const absent = missing.length === 0 ? "" : `<p class="unknown">No review data from this run for: ${missing.map((spec) => escapeHtml(spec.title)).join("; ")}.</p>`;
  // Every record of a run is of one candidate; were they not, each is named, so no page passes one off as another.
  const cores = [...new Set(reviews.flatMap((review) => [review.primary, ...review.others]).map((record) => record.core))];
  const tags = [...new Set(cores.map((core) => releaseCandidate(core).tag))];
  const candidate =
    cores.length === 0
      ? `<h1>The overall flow, journey by journey</h1>`
      : `<h1>Release candidate ${tags.map(escapeHtml).join(", ")}</h1>
<p class="candidate">${cores.map((core) => escapeHtml(candidateLine(core))).join("<br>")}</p>
<h2>The overall flow, journey by journey</h2>`;
  const body = `<p class="eyebrow">Journey review</p>
${candidate}
<div class="journeys">${rows}</div>
${absent}
${footer(run, reviews[0]?.primary.platform ?? REFERENCE_PLATFORM)}`;
  return page(tags.length === 0 ? "Journey review" : `Journey review · ${tags.join(", ")}`, body);
}
