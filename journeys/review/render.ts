/**
 * The journey review's HTML: one page per reviewed journey, with its score arc, each step's input beside the product's
 * output and its measures on every platform, and an index page that strings the journeys into the overall flow in one
 * table: a block per journey, a row per platform with a square per step, and a column per run, this run's beside
 * earlier runs'. Pure functions of the
 * review data: no file, clock or network is read, every product text is escaped, and images are inlined, so a page has
 * no external asset. The platform switch is CSS alone, so a page read from a downloaded artifact needs no script.
 */
import { attentionLine, formatMs, isBlank, judgeJourney, maxPoints, needsAttention, overage, type BudgetStatus, type MeasurePoints, type StepVerdict, type Tone } from "./compare.js";
import { REFERENCE_PLATFORM, REVIEW_PLATFORMS, type JourneySpec, type ReviewRecord, type Screenshot, type SteerArrival, type StepInput, type StepRecord, type StepSpec, type Where } from "./types.js";

/** Where the pages came from, for each page's footer. */
export interface RunInfo {
  /** The journeys run's page, such as `https://github.com/<owner>/<repo>/actions/runs/<id>`. */
  runUrl?: string;
  /** The commit whose journeys ran. */
  commit?: string;
  /** The branch the run was on (`GITHUB_REF_NAME`); absent on a tag (release) run. */
  branch?: string;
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

/** One platform's column of a journey: its record and verdicts, or none when the journey did not run there. */
interface PlatformView {
  platform: string;
  record?: ReviewRecord;
  verdicts?: StepVerdict[];
}

/** How a score's tone reads, and its icon: the state carries a shape as well as a colour. */
const FEELINGS: Record<Tone, { icon: keyof typeof ICONS; word: string }> = {
  2: { icon: "star", word: "delighted" },
  1: { icon: "check", word: "optimal" },
  0: { icon: "dash", word: "within acceptable" },
  [-1]: { icon: "alert", word: "over budget" },
  [-2]: { icon: "cross", word: "failed" },
};

/** A budget status's icon in the measures table. */
const STATUS_ICONS: Partial<Record<BudgetStatus, keyof typeof ICONS>> = { optimal: "check", acceptable: "dash", over: "alert" };

const STATUS_WORDS: Record<BudgetStatus, string> = {
  optimal: "within optimal",
  acceptable: "within acceptable",
  over: "over budget",
  "not-measured": "not measured",
  "not-compared": "not compared",
};

/**
 * The release a candidate's core version is: its version tag (`v<core>`), which published it; or, for a build of main
 * no tag published, a canary build (`<next>-canary.<N>`, which the nightly journeys test, release-canary.yml) or a
 * local build (`<next>-main.g<commit>`, `scripts/release/candidates/main-build.mjs`), the tag of the release expected
 * to publish what main holds (`v<next>`), with the build's version.
 */
export function releaseCandidate(core: string): { tag: string; build?: string } {
  const main = /^(\d+\.\d+\.\d+)-(?:main\.g[0-9a-f]+|canary\.\d+)$/u.exec(core);
  return main === null ? { tag: `v${core}` } : { tag: `v${main[1]}`, build: core };
}

/** A journey page's name of the candidate: the release's tag, and the build's version for a build of main. */
function candidateName(core: string): string {
  const { tag, build } = releaseCandidate(core);
  return build === undefined ? `Release candidate ${tag}` : `Release candidate ${tag}, build ${build}`;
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

/** A platform as a CSS identifier, for the platform switch's selectors. */
const platformKey = (platform: string): string => platform.replace(/[^A-Za-z0-9-]/gu, "_");

/**
 * The review of `spec` from its records, one per platform: the reference platform's record is the primary one when
 * there is one, otherwise the first by platform name.
 */
export function reviewJourney(spec: JourneySpec, records: readonly ReviewRecord[]): JourneyReview {
  const sorted = [...records].sort((a, b) => a.platform.localeCompare(b.platform));
  const primary = sorted.find((record) => record.platform === REFERENCE_PLATFORM) ?? sorted[0];
  if (primary === undefined) throw new Error(`no review record of ${spec.id}`);
  return { spec, primary, others: sorted.filter((record) => record !== primary), verdicts: judgeJourney(spec, primary.steps) };
}

/** The platforms the pages show: the journeys' platforms in order, then any other a record is from. */
function platformsOf(records: readonly ReviewRecord[]): string[] {
  const extra = [...new Set(records.map((record) => record.platform))].filter((platform) => !REVIEW_PLATFORMS.includes(platform)).sort();
  return [...REVIEW_PLATFORMS, ...extra];
}

/** Each platform's column of `review`, every platform's steps judged on their own measures against the same budgets. */
function platformViews(review: JourneyReview, platforms: readonly string[]): PlatformView[] {
  return platforms.map((platform) => {
    if (platform === review.primary.platform) return { platform, record: review.primary, verdicts: review.verdicts };
    const record = review.others.find((each) => each.platform === platform);
    return record === undefined ? { platform } : { platform, record, verdicts: judgeJourney(review.spec, record.steps) };
  });
}

/** What hurts most: the steps that failed or went over budget, lowest score first, then furthest over budget; at most five. */
export function hurtsMost(verdicts: readonly StepVerdict[]): StepVerdict[] {
  return verdicts
    .map((verdict, index) => ({ verdict, index }))
    .filter(({ verdict }) => verdict.tone < 0)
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
    [verdict.steer === "over", () => "Steer the agent in the answer to the edit's own result."],
    [verdict.response === "over", () => `Bring the response from ${formatMs(record.responseMs!)} under ${formatMs(spec.budget.responseMs!.optimal)}.`],
    [verdict.interactions === "over", () => `Bring it from ${record.interactions} interactions to ${spec.budget.interactions.optimal}.`],
  ];
  return reasons.find(([applies]) => applies)?.[1]() ?? "No fix proposed yet.";
}

function stepNumber(review: JourneyReview, verdict: StepVerdict): number {
  return review.verdicts.indexOf(verdict) + 1;
}

const sign = (score: number): string => (score > 0 ? `+${score}` : score < 0 ? `−${-score}` : "0");

// ---- product output ---------------------------------------------------------------------------------------------

/** One answer of a coding agent's hook, as the product wrote it. */
export interface HookResponse {
  /** The hook event it answered, when the answer names it. */
  event?: string;
  /** `systemMessage`: what the agent's interface shows the person. */
  shown?: string;
  /** `hookSpecificOutput.additionalContext`: what the agent is told. */
  told?: string;
  /** Any other field of the answer, as JSON. */
  other?: string;
}

/**
 * The hook answers in a step's product text, in order: the recorder joins each call's answer with a blank line, and an
 * empty answer (`{}`) is a hook that said nothing. Undefined when the text is not hook answers, so it shows as written.
 */
export function hookResponses(text: string): HookResponse[] | undefined {
  if (!text.trimStart().startsWith("{")) return undefined;
  const answers = text.trim().split(/\n\s*\n/u).map(hookResponse);
  return answers.every((answer): answer is HookResponse => answer !== undefined) ? answers : undefined;
}

/** A JSON object, or undefined for anything else. */
function jsonObject(text: string): Record<string, unknown> | undefined {
  try {
    const parsed: unknown = JSON.parse(text);
    return typeof parsed === "object" && parsed !== null && !Array.isArray(parsed) ? (parsed as Record<string, unknown>) : undefined;
  } catch {
    return undefined;
  }
}

/** `value` as a field of `name` when it is a string that says something. */
const said = <K extends string>(name: K, value: unknown): Partial<Record<K, string>> => (typeof value === "string" && value !== "" ? ({ [name]: value } as Record<K, string>) : {});

/** One hook answer, or undefined when `chunk` is not a JSON object. */
function hookResponse(chunk: string): HookResponse | undefined {
  const parsed = jsonObject(chunk);
  if (parsed === undefined) return undefined;
  const { systemMessage, hookSpecificOutput, ...rest } = parsed;
  const { hookEventName, additionalContext, ...specificRest } = jsonObject(JSON.stringify(hookSpecificOutput ?? {})) ?? {};
  const other = Object.keys(specificRest).length === 0 ? rest : { ...rest, hookSpecificOutput: specificRest };
  return { ...said("event", hookEventName), ...said("shown", systemMessage), ...said("told", additionalContext), ...(Object.keys(other).length === 0 ? {} : { other: JSON.stringify(other, null, 2) }) };
}

const silent = (answer: HookResponse): boolean => answer.shown === undefined && answer.told === undefined && answer.other === undefined;

/** An xterm 256-colour index as a hex colour. */
function xterm256(index: number): string {
  const basic = ["#000000", "#cd3131", "#0dbc79", "#e5e510", "#2472c8", "#bc3fbc", "#11a8cd", "#e5e5e5", "#666666", "#f14c4c", "#23d18b", "#f5f543", "#3b8eea", "#d670d6", "#29b8db", "#ffffff"];
  if (index < 16) return basic[index] ?? "#e5e5e5";
  const hex = (value: number): string => value.toString(16).padStart(2, "0");
  if (index >= 232) return `#${hex(8 + (index - 232) * 10).repeat(3)}`;
  const cube = index - 16;
  const level = (value: number): number => (value === 0 ? 0 : 55 + value * 40);
  return `#${hex(level(Math.floor(cube / 36)))}${hex(level(Math.floor(cube / 6) % 6))}${hex(level(cube % 6))}`;
}

/**
 * Terminal text with its colour codes (SGR: 256-colour and true-colour foregrounds, bold, dim, resets) as escaped HTML
 * spans; any other escape sequence is dropped.
 */
export function ansiToHtml(text: string): string {
  let state: SgrState = {};
  let html = "";
  // OSC sequences (an OSC 8 link's address, which Rerail's steers write) and every CSI sequence but SGR are dropped.
  const plain = text.replace(/\u001b\][^\u0007\u001b]*(?:\u0007|\u001b\\)/gu, "").replace(/\u001b\[[0-?]*[ -/]*[@-ln-~]/gu, "");
  const parts = plain.split(/\u001b\[([0-9;]*)m/u);
  parts.forEach((part, index) => {
    if (index % 2 === 1) state = applySgr(state, part === "" ? [0] : part.split(";").map(Number));
    else if (part !== "") html += styled(state, escapeHtml(part));
  });
  return html;
}

/** The text style the colour codes so far leave. */
interface SgrState {
  colour?: string | undefined;
  bold?: boolean;
  dim?: boolean;
}

const byte = (value: number | undefined): number => Math.max(0, Math.min(255, value ?? 0));

/** What one SGR code does to the style, from its place in `codes`; how many codes after it it used. */
const SGR: Array<[(code: number, next: number | undefined) => boolean, (codes: number[], at: number) => [Partial<SgrState>, number]]> = [
  [(code) => code === 0, () => [{ colour: undefined, bold: false, dim: false }, 0]],
  [(code) => code === 1, () => [{ bold: true }, 0]],
  [(code) => code === 2, () => [{ dim: true }, 0]],
  [(code) => code === 22, () => [{ bold: false, dim: false }, 0]],
  [(code) => code === 39, () => [{ colour: undefined }, 0]],
  [(code) => code >= 30 && code <= 37, (codes, at) => [{ colour: xterm256(codes[at]! - 30) }, 0]],
  [(code) => code >= 90 && code <= 97, (codes, at) => [{ colour: xterm256(codes[at]! - 82) }, 0]],
  [(code, next) => code === 38 && next === 5, (codes, at) => [{ colour: xterm256(byte(codes[at + 2] ?? 7)) }, 2]],
  [(code, next) => code === 38 && next === 2, (codes, at) => [{ colour: `rgb(${codes.slice(at + 2, at + 5).map(byte).join(",")})` }, 4]],
];

/** The style after the SGR codes `codes`; a code it does not know is skipped. */
function applySgr(state: SgrState, codes: number[]): SgrState {
  let next = { ...state };
  for (let at = 0; at < codes.length; at++) {
    const rule = SGR.find(([applies]) => applies(codes[at]!, codes[at + 1]));
    if (rule === undefined) continue;
    const [change, used] = rule[1](codes, at);
    next = { ...next, ...change };
    at += used;
  }
  return next;
}

/** Escaped `html` in a span of `state`'s style, or as it is when the style is plain. */
function styled(state: SgrState, html: string): string {
  const style = [state.colour === undefined ? "" : `color:${state.colour}`, state.bold === true ? "font-weight:700" : "", state.dim === true ? "opacity:.65" : ""].filter((each) => each !== "").join(";");
  return style === "" ? html : `<span style="${style}">${html}</span>`;
}

// ---- icons: drawn here, so a page has no asset ------------------------------------------------------------------

const ICONS: Record<Where | "rerail" | "back" | "check" | "cross" | "dash" | "alert" | "star" | "fix", string> = {
  Terminal: `<path d="M4 5h16a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1Z"/><path d="m7 10 3 2-3 2M12 15h5"/>`,
  "Coding agent": `<path d="M12 3v3M8 21h8M6 7h12a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2Z"/><circle cx="9.5" cy="12.5" r="1"/><circle cx="14.5" cy="12.5" r="1"/>`,
  Dashboard: `<path d="M4 5h16a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1ZM9 5v14"/>`,
  rerail: `<path d="m12 3 9 9-9 9-9-9Z"/>`,
  back: `<path d="m15 6-6 6 6 6"/>`,
  check: `<path d="m5 12.5 4.5 4.5L19 7.5"/>`,
  cross: `<path d="m6.5 6.5 11 11M17.5 6.5l-11 11"/>`,
  dash: `<path d="M7 12h10"/>`,
  alert: `<path d="M12 4 2.5 20h19Z"/><path d="M12 10v4.5M12 17.2v.1"/>`,
  star: `<path d="m12 3.5 2.6 5.3 5.9.9-4.3 4.1 1 5.8-5.2-2.7-5.2 2.7 1-5.8-4.3-4.1 5.9-.9Z"/>`,
  fix: `<path d="M14.5 6.5a4 4 0 0 0-5.3 5.3L4 17v3h3l5.2-5.2a4 4 0 0 0 5.3-5.3l-2.4 2.4-2.6-.6-.6-2.6Z"/>`,
};

const icon = (name: keyof typeof ICONS, extra = ""): string =>
  `<svg class="ico${extra === "" ? "" : ` ${extra}`}" viewBox="0 0 24 24" aria-hidden="true">${ICONS[name]}</svg>`;

const ACTOR: Record<Where, string> = { Terminal: "You, in a terminal", "Coding agent": "The coding agent", Dashboard: "You, in the dashboard" };

// ---- the arc ----------------------------------------------------------------------------------------------------

/**
 * Where the arc's steps sit in an SVG of `width` by `height`, inside `margin` (left, right, top, bottom), for scores
 * from `low` to `high`.
 */
function arcGeometry(count: number, width: number, height: number, margin: [number, number, number, number], [low, high]: [number, number]) {
  const [left, right, top, bottom] = margin;
  const x = (index: number): number => left + (count === 1 ? (width - left - right) / 2 : (index * (width - left - right)) / (count - 1));
  const y = (score: number): number => top + ((high - score) * (height - top - bottom)) / (high - low);
  const bands = `<rect class="band-good" x="${left}" y="${top}" width="${width - left - right}" height="${y(0) - top}" rx="6"/><rect class="band-bad" x="${left}" y="${y(0)}" width="${width - left - right}" height="${y(low) - y(0)}" rx="6"/>`;
  return { x, y, left, right, bands };
}

function curve(verdicts: readonly StepVerdict[], x: (index: number) => number, y: (score: number) => number): string {
  return `<path class="curve" d="${verdicts.map((verdict, index) => `${index === 0 ? "M" : "L"}${x(index).toFixed(1)},${y(verdict.score).toFixed(1)}`).join(" ")}"/>`;
}

/**
 * The page's score arc: a band above zero, a band below, a numbered dot per step linking to its card. It runs from −2,
 * a failed step, to the most points any of the steps can score.
 */
function arcSvg(verdicts: readonly StepVerdict[]): string {
  const low = Math.min(-2, ...verdicts.map((verdict) => verdict.score));
  const high = Math.max(2, ...verdicts.map((verdict) => Math.max(verdict.score, maxPoints(verdict.spec))));
  const [width, height] = [900, 60 + 34 * (high - low)];
  const { x, y, left, right, bands } = arcGeometry(verdicts.length, width, height, [44, 24, 20, 20], [low, high]);
  const grid = Array.from({ length: high - low + 1 }, (_, at) => high - at).map((score) => `<line class="grid${score === 0 ? " zero" : ""}" x1="${left}" x2="${width - right}" y1="${y(score)}" y2="${y(score)}"/><text class="axis" x="${left - 12}" y="${y(score) + 4}" text-anchor="end">${sign(score)}</text>`).join("");
  const dots = verdicts
    .map((verdict, index) => {
      const hollow = isBlank(verdict) ? " hollow" : "";
      return `<a href="#step-${index + 1}" aria-label="Step ${index + 1}: ${escapeHtml(verdict.spec.title)}, scored ${sign(verdict.score)}"><circle class="dot s${verdict.tone}${hollow}" cx="${x(index)}" cy="${y(verdict.score)}" r="13"/><text class="dotnum" x="${x(index)}" y="${y(verdict.score) + 4.5}" text-anchor="middle">${index + 1}</text></a>`;
    })
    .join("");
  return `<svg viewBox="0 0 ${width} ${height}" role="img" aria-label="Each step's score, from ${sign(low)} to ${sign(high)}">${bands}${grid}${curve(verdicts, x, y)}${dots}</svg>`;
}

// ---- a step -----------------------------------------------------------------------------------------------------

function screenshotFigure(shot: Screenshot): string {
  const clamp = (value: number): number => Math.min(100, Math.max(0, value));
  const pins = shot.pins.map((pin, index) => `<span class="pin" style="left:${clamp((pin.x / shot.width) * 100).toFixed(2)}%;top:${clamp((pin.y / shot.height) * 100).toFixed(2)}%">${index + 1}</span>`).join("");
  const labels = shot.pins.length === 0 ? "" : `<ol class="pins">${shot.pins.map((pin) => `<li>${escapeHtml(pin.label)}</li>`).join("")}</ol>`;
  return `<figure class="shot"><figcaption>Dashboard, ${Number(shot.width)}×${Number(shot.height)} viewport</figcaption><div class="frame"><img src="data:image/png;base64,${shot.png.replace(/[^A-Za-z0-9+/=]/gu, "")}" alt="The dashboard at this step"/>${pins}</div>${labels}</figure>`;
}

/** What happened, said from the record and the verdict. */
function whatHappened(verdict: StepVerdict): string {
  const { record } = verdict;
  if (record === undefined) return "The run did not reach this step: an earlier step or the journey's set-up failed.";
  const parts: Array<[boolean, () => string]> = [
    [!record.passed, () => `It failed: ${(record.failure ?? "an assertion of the step did not hold").replace(/\.$/u, "")}.`],
    [record.steer !== undefined, () => STEER_HAPPENED[record.steer!]],
    [record.responseMs !== undefined, () => `Answered in ${formatMs(record.responseMs!)}.`],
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

/** The step's input: who acted, the exact input where the step's file names it, and what they did. */
function inputPanel(spec: StepSpec): string {
  const exact = spec.input === undefined ? "" : `<pre class="input-exact ${spec.input.kind}">${INPUT_MARK[spec.input.kind]}${escapeHtml(spec.input.text)}</pre>`;
  return `<section class="io input"><h4>${icon(spec.where)}${ACTOR[spec.where]}</h4>${exact}<p class="did">${escapeHtml(spec.did)}</p></section>`;
}

/** What goes before an input, as the place it is given shows it: a shell prompt before a command, a caret before what is typed in answer. */
const INPUT_MARK: Record<StepInput["kind"], string> = {
  command: `<span class="prompt" aria-hidden="true">$</span>`,
  answer: `<span class="prompt" aria-hidden="true">›</span>`,
  prompt: `<span class="prompt" aria-hidden="true">›</span>`,
  call: "",
  click: "",
};

/** Hook answers: what the person sees, what the agent is told, and the hooks that said nothing, in order. */
function hookOutput(answers: readonly HookResponse[], verdict: StepVerdict): string {
  // Runs of answers that said nothing are one line each; every other answer is a block of its own.
  const runs: Array<HookResponse | number> = [];
  for (const answer of answers) {
    const last = runs.at(-1);
    if (!silent(answer)) runs.push(answer);
    else if (typeof last === "number") runs[runs.length - 1] = last + 1;
    else runs.push(1);
  }
  const blocks = runs.map((run) => (typeof run === "number" ? silentLine(run) : hookBlock(run)));
  return `${answers.every(silent) ? silenceVerdict(verdict) : ""}${blocks.join("")}`;
}

const silentLine = (count: number): string => `<p class="hook-silent"><code>{}</code>${count === 1 ? "One hook call answered nothing." : `${count} hook calls answered nothing.`}</p>`;

/** A part of a hook answer under the name of who it is for, or nothing when the answer has no such part. */
const saidTo = (to: string, body: string | undefined, render: (text: string) => string, kind: string): string =>
  body === undefined ? "" : `<div class="said"><span class="said-to">${to}</span><pre class="${kind}">${render(body)}</pre></div>`;

function hookBlock(answer: HookResponse): string {
  const event = answer.event === undefined ? "" : `<span class="hook-event">${escapeHtml(answer.event)} hook</span>`;
  return `<div class="hook">${event}${saidTo("Shown to you", answer.shown, ansiToHtml, "term-line")}${saidTo("Told to the agent", answer.told, escapeHtml, "told")}${saidTo("Other fields", answer.other, escapeHtml, "told")}</div>`;
}

/** A step whose hooks all said nothing: silent where a steer was expected, or silent and whether the step's checks held. */
function silenceVerdict(verdict: StepVerdict): string {
  if (verdict.spec.budget.steer !== undefined && verdict.record?.steer === "none") return `<p class="quiet missed">${icon("cross")}Rerail stayed silent, where a steer was expected.</p>`;
  return verdict.record?.passed === true
    ? `<p class="quiet">${icon("check")}Rerail stayed silent, and the step's checks held.</p>`
    : `<p class="quiet missed">${icon("cross")}Rerail stayed silent, and the step's checks failed.</p>`;
}

/** The product's output at a step on one platform, said plainly whatever form it took. */
function outputBody(verdict: StepVerdict): string {
  const { record } = verdict;
  if (record === undefined) return `<p class="empty">${icon("dash")}The run did not reach this step.</p>`;
  const text = record.productText ?? "";
  if (text !== "") {
    const answers = verdict.spec.where === "Coding agent" ? hookResponses(text) : undefined;
    return answers === undefined ? `<pre class="term">${ansiToHtml(text)}</pre>` : hookOutput(answers, verdict);
  }
  if (record.screenshot !== undefined) return `<p class="empty">${icon("Dashboard")}The dashboard view, with its pins, is below.</p>`;
  return `<p class="empty">${icon("dash")}No output was recorded for this step: the run measured its time and interactions only.</p>`;
}

/** The step's outcome on one platform: what was expected and what happened. */
function outcome(verdict: StepVerdict): string {
  const state = outcomeState(verdict);
  const mark = icon(({ held: "check", strained: "alert", broke: "cross", unrun: "dash" } as const)[state]);
  const personNote = verdict.spec.score === undefined ? "" : `<span class="note">A person scored it: ${escapeHtml(verdict.spec.score.reason)}</span>`;
  return `<dl class="outcome"><div><dt>Expected</dt><dd>${escapeHtml(verdict.spec.expected)}</dd></div><div class="${state}"><dt>What happened</dt><dd>${mark}<span>${escapeHtml(whatHappened(verdict))}${personNote}</span></dd></div></dl>`;
}

/**
 * How the step went on a platform: it held, it passed with a measure over budget (strained), it failed (broke), or the
 * run never reached it.
 */
function outcomeState(verdict: StepVerdict): "held" | "strained" | "broke" | "unrun" {
  const { record } = verdict;
  if (record === undefined) return "unrun";
  if (!record.passed) return "broke";
  return needsAttention(verdict) ? "strained" : "held";
}

/** A table cell of one measure on one platform, coloured by its budget status. */
function cell(platform: string, value: string, status: BudgetStatus | "neutral", title = "", glyph?: keyof typeof ICONS): string {
  const mark = glyph ?? (status === "neutral" ? undefined : STATUS_ICONS[status]);
  return `<td data-os="${platformKey(platform)}" class="m-${status}"${title === "" ? "" : ` title="${escapeHtml(title)}"`}>${mark === undefined ? "" : icon(mark)}${escapeHtml(value)}</td>`;
}

/** The step's measures on every platform, each against its budget. */
function measures(views: readonly PlatformView[], index: number): string {
  const verdictOn = (view: PlatformView): StepVerdict | undefined => view.verdicts?.[index];
  const spec = views.find((view) => view.verdicts !== undefined)!.verdicts![index]!.spec;
  const { responseMs, interactions, steer } = spec.budget;
  const head = `<tr><th scope="col">Measure</th><th scope="col">Budget<small>optimal / acceptable</small></th>${views.map((view) => `<th scope="col" data-os="${platformKey(view.platform)}">${escapeHtml(platformName(view.platform))}${view.record === undefined ? "<small>not run</small>" : ""}</th>`).join("")}</tr>`;
  const row = (label: string, budget: string, each: (view: PlatformView, verdict: StepVerdict | undefined) => string): string =>
    `<tr><th scope="row">${label}</th><td class="budget">${escapeHtml(budget)}</td>${views.map((view) => each(view, verdictOn(view))).join("")}</tr>`;
  const none = (view: PlatformView): string => cell(view.platform, "—", "neutral", view.record === undefined ? `Not run on ${platformName(view.platform)}` : "The run did not reach this step");
  const rows = [
    row("Result", "passes", (view, verdict) => {
      const record = verdict?.record;
      if (record === undefined) return none(view);
      return record.passed ? cell(view.platform, "Passed", "optimal") : cell(view.platform, "Failed", "over", record.failure ?? "", "cross");
    }),
  ];
  if (responseMs !== undefined)
    rows.push(
      row("Response", `${formatMs(responseMs.optimal)} / ${formatMs(responseMs.acceptable)}`, (view, verdict) => {
        const ms = verdict?.record?.responseMs;
        if (verdict?.record === undefined) return none(view);
        if (ms === undefined) return cell(view.platform, "not measured", "not-measured");
        return cell(view.platform, formatMs(ms), verdict.response, STATUS_WORDS[verdict.response]);
      }),
    );
  rows.push(row("Interactions", `${interactions.optimal} / ${interactions.acceptable}`, (view, verdict) => (verdict?.record === undefined ? none(view) : cell(view.platform, String(verdict.record.interactions), verdict.interactions, STATUS_WORDS[verdict.interactions]))));
  if (steer !== undefined)
    rows.push(
      row("Steer", "at its result / late", (view, verdict) => {
        if (verdict?.record === undefined) return none(view);
        const arrival = verdict.record.steer;
        return arrival === undefined ? cell(view.platform, "not measured", "not-measured") : cell(view.platform, STEER_VALUE[arrival], verdict.steer, STATUS_WORDS[verdict.steer]);
      }),
    );
  return `<div class="measures"><table><thead>${head}</thead><tbody>${rows.join("")}</tbody></table></div>`;
}

function fixBlock(verdict: StepVerdict): string {
  if (verdict.record === undefined) return `<div class="fix unrun"><span class="k">The fix</span>Not known: the run did not reach this step.</div>`;
  if (!needsAttention(verdict) && verdict.score >= 0) return `<div class="fix none"><span class="k">The fix</span>Nothing to fix: within budget.</div>`;
  return `<div class="fix">${icon("fix")}<div><span class="k">The fix</span>${escapeHtml(verdict.spec.fix ?? "No fix proposed yet: for design and product to fill in, in the journey's file in journeys/review/steps/.")}</div></div>`;
}

/** One platform's part of a step: its output beside the input, then what happened, shown when that platform is picked. */
function stepOnPlatform(view: PlatformView, index: number): string {
  const verdict = view.verdicts?.[index];
  const key = platformKey(view.platform);
  if (verdict === undefined) return `<div class="os-view" data-os="${key}"><p class="empty not-run">${icon("dash")}This journey did not run on ${escapeHtml(platformName(view.platform))} in this run.</p></div>`;
  const shot = verdict.record?.screenshot === undefined ? "" : screenshotFigure(verdict.record.screenshot);
  return `<div class="os-view" data-os="${key}"><section class="io output"><h4>${icon("rerail", "brandmark")}Rerail's output<span class="on-os">on ${escapeHtml(platformName(view.platform))}</span></h4>${outputBody(verdict)}</section>${outcome(verdict)}${shot}</div>`;
}

/** The fix on each platform the journey ran on, shown with the picked one: a step can fail on one and hold on another. */
function fixOnPlatforms(views: readonly PlatformView[], index: number): string {
  return views.map((view) => (view.verdicts?.[index] === undefined ? "" : `<div class="os-view" data-os="${platformKey(view.platform)}">${fixBlock(view.verdicts[index]!)}</div>`)).join("");
}

/** A measure's value and budget, for its badge's tooltip: `19 s; optimal 30 s, acceptable 45 s`. */
function measureDetail(verdict: StepVerdict, part: MeasurePoints): string {
  const { record, spec } = verdict;
  const within = (value: string, optimal: string, acceptable: string): string => `${value}; optimal ${optimal}, acceptable ${acceptable}`;
  switch (part.measure) {
    case "result":
      return record?.passed === false ? `Failed: ${record.failure ?? "an assertion of the step"}. A failed step scores −2, whatever its other measures.` : `Expected: ${spec.expected}`;
    case "response": {
      const budget = spec.budget.responseMs!;
      return record?.responseMs === undefined ? "No response time was recorded" : within(formatMs(record.responseMs), formatMs(budget.optimal), formatMs(budget.acceptable));
    }
    case "interactions":
      return within(`${record?.interactions ?? 0} interactions`, String(spec.budget.interactions.optimal), String(spec.budget.interactions.acceptable));
    case "steer":
      return record?.steer === undefined ? "No steer was recorded" : `The steer came ${STEER_VALUE[record.steer] === "none" ? "never" : STEER_VALUE[record.steer]}`;
  }
}

/** A step's badges on one platform: one per measure with its points and why, then the step's score. */
function scoreBadges(verdict: StepVerdict): string {
  const tone = (points: number): number => (points > 0 ? 1 : points < 0 ? (points <= -2 ? -2 : -1) : 0);
  const total = `<span class="chip total s${verdict.tone}" title="${escapeHtml(verdict.scoredBy === "person" ? `A person scored it: ${verdict.spec.score!.reason}` : "The sum of the step's measures")}">${verdict.scoredBy === "person" ? "Scored by a person" : "Step score"} <b>${sign(verdict.score)}</b></span>`;
  if (verdict.record === undefined) return `<span class="chip">${icon("dash")}Not reached</span>`;
  const parts = verdict.points.map((part) => `<span class="chip feel s${tone(part.points)}" title="${escapeHtml(measureDetail(verdict, part))}">${escapeHtml(part.why)} <b>${sign(part.points)}</b></span>`);
  return [...parts, total].join("");
}

function stepCard(views: readonly PlatformView[], verdict: StepVerdict, index: number): string {
  const { spec } = verdict;
  // The badge and the score follow the picked platform; a platform the journey did not run on keeps the primary's.
  const onEach = (render: (each: StepVerdict) => string): string => views.map((view) => `<span class="os-inline" data-os="${platformKey(view.platform)}">${render(view.verdicts?.[index] ?? verdict)}</span>`).join("");
  const badge = onEach((each) => `<span class="num ${isBlank(each) ? "blank" : `s${each.tone}`}">${index + 1}</span>`);
  const chip = onEach(scoreBadges);
  return `<article class="step" id="step-${index + 1}">
<header>${badge}<div><h3>${escapeHtml(spec.title)}</h3><p class="chips"><span class="chip where">${icon(spec.where)}${escapeHtml(spec.where)}</span>${chip}</p></div></header>
<div class="exchange">${inputPanel(spec)}<span class="arrow" aria-hidden="true"></span><div class="per-os">${views.map((view) => stepOnPlatform(view, index)).join("")}</div></div>
${measures(views, index)}
${fixOnPlatforms(views, index)}
</article>`;
}

// ---- the platform switch ----------------------------------------------------------------------------------------

/** The CSS that shows the picked platform's parts and marks its column; generated, as the platforms come from the records. */
function switchStyle(platforms: readonly string[]): string {
  return platforms
    .map((platform) => {
      const key = platformKey(platform);
      return `main:has(#os-${key}:checked) .os-view[data-os="${key}"]{display:block}main:has(#os-${key}:checked) .os-inline[data-os="${key}"]{display:contents}main:has(#os-${key}:checked) [data-os="${key}"]:is(td,th){background:var(--brand-subtle);box-shadow:inset 0 0 0 9999px var(--brand-subtle)}main:has(#os-${key}:checked) label[for="os-${key}"]{background:var(--card);color:var(--foreground);box-shadow:var(--lift)}`;
    })
    .join("");
}

/** The switch: a segment per platform, with what passed there. */
function platformSwitch(views: readonly PlatformView[], selected: string, label: string): string {
  const inputs = views.map((view) => `<input type="radio" name="os" class="os-radio" id="os-${platformKey(view.platform)}"${view.platform === selected ? " checked" : ""}${view.record === undefined ? " disabled" : ""}>`).join("");
  const segments = views
    .map((view) => {
      const key = platformKey(view.platform);
      if (view.verdicts === undefined) return `<label for="os-${key}" class="seg off"><b>${escapeHtml(platformName(view.platform))}</b><small>not run</small></label>`;
      const ran = view.verdicts.filter((verdict) => verdict.record !== undefined);
      const passed = ran.filter((verdict) => verdict.record!.passed).length;
      const attention = view.verdicts.filter(needsAttention).length;
      return `<label for="os-${key}" class="seg"><b>${escapeHtml(platformName(view.platform))}</b><small>${attention === 0 ? icon("check", "pip ok") : icon("alert", "pip bad")}${passed} of ${view.verdicts.length} passed${attention === 0 ? "" : `, ${attention} need${attention === 1 ? "s" : ""} attention`}</small></label>`;
    })
    .join("");
  return `${inputs}<div class="switch" role="group" aria-label="${escapeHtml(label)}">${segments}</div>`;
}

// ---- pages ------------------------------------------------------------------------------------------------------

const STYLE = `:root{--background:#F8F9FF;--foreground:#2E2D34;--card:#FDFCFD;--muted:#E8E8ED;--muted-foreground:#646076;--subtle-foreground:#8e8c99;--border:#E6E7EF;--border-strong:#00000021;--subtle:#0000000a;
--brand:#4D5FDA;--brand-foreground:#4957c7;--brand-subtle:#4d5fda12;--brand-tint:#4d5fda1f;--navy:#232B5F;
--good:#4D5FDA;--good-foreground:#4957c7;--good-subtle:#4d5fda14;--friction:#B5739B;--friction-foreground:#8F4F76;--friction-subtle:#ECDAE48C;--stuck:#7E2A5C;--stuck-foreground:#7E2A5C;--stuck-subtle:#7e2a5c14;--neutral:#8e8c99;--acceptable:#A7B0EE;
--term-bg:#1C2148;--term-fg:#E4E6F7;--term-dim:#9097C4;
--radius:6px;--radius-xl:10px;--card-shadow:0 1px 4px #e6e7ef99;--lift:0 1px 2px #2e2d3414,0 2px 8px -2px #4d5fda26;
--font-sans:-apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,Oxygen,Ubuntu,Cantarell,"Helvetica Neue",sans-serif;--font-mono:ui-monospace,SFMono-Regular,"SF Mono",Menlo,Consolas,monospace;
--canvas:radial-gradient(125% 115% at 100% 100%,color-mix(in srgb,var(--brand) 16%,var(--background)) 0%,color-mix(in srgb,var(--brand) 8%,var(--background)) 45%,var(--background) 100%)}
*{box-sizing:border-box}html{background:var(--background)}
body{margin:0;min-height:100vh;background:var(--canvas) fixed;color:var(--foreground);font:14.5px/1.55 var(--font-sans);-webkit-font-smoothing:antialiased}
a{color:var(--brand-foreground);text-decoration-thickness:1px;text-underline-offset:3px}
a:focus-visible,label:focus-within,summary:focus-visible{outline:2px solid var(--brand);outline-offset:2px;border-radius:var(--radius)}
.ico{display:inline-block;width:16px;height:16px;flex:none;fill:none;stroke:currentColor;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round;vertical-align:-3px}
.brandmark{fill:var(--brand);stroke:none}
.topbar{position:sticky;top:0;z-index:20;background:color-mix(in srgb,var(--background) 82%,transparent);-webkit-backdrop-filter:blur(14px) saturate(1.5);backdrop-filter:blur(14px) saturate(1.5);border-bottom:1px solid var(--border)}
.topbar .in{max-width:1120px;margin:0 auto;padding:12px 28px;display:flex;align-items:center;gap:10px 18px;flex-wrap:wrap}
.wordmark{display:inline-flex;align-items:center;gap:8px;font-size:20px;font-weight:400;letter-spacing:-.01em;color:var(--brand-foreground);text-decoration:none}
.wordmark .nera{width:24px;height:24px;flex:none}
.product{font-size:14px;color:var(--muted-foreground);padding-left:18px;border-left:1px solid var(--border)}
.by{margin-left:auto;font-size:12.5px;color:var(--subtle-foreground)}
.cand{display:inline-flex;align-items:center;gap:8px;font-size:12.5px;color:var(--muted-foreground)}
.cand b{padding:2px 10px;border-radius:999px;background:var(--brand-tint);color:var(--brand-foreground);font-weight:600}
.cand code{font:12px var(--font-mono)}
main{max-width:1120px;margin:0 auto;padding:28px 28px 72px}
h1{font-size:30px;line-height:1.15;letter-spacing:-.02em;font-weight:650;margin:6px 0 14px}
h2{font-size:17px;letter-spacing:-.01em;margin:0 0 10px}h3{margin:0;font-size:17px;letter-spacing:-.01em;line-height:1.3}
.crumb{display:inline-flex;align-items:center;gap:4px;font-size:13px;text-decoration:none}.crumb:hover{text-decoration:underline}
.lede{font-size:15px;color:var(--muted-foreground);margin:-4px 0 22px;max-width:70ch}
.persona{display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:1px;margin:0 0 22px;background:var(--border);border:1px solid var(--border);border-radius:var(--radius-xl);overflow:hidden}
.persona div{background:var(--card);padding:12px 16px}.persona dt,.k{display:block;font-size:12px;font-weight:600;color:var(--muted-foreground);margin-bottom:2px}.persona dd{margin:0}
.os-radio{position:absolute;opacity:0;pointer-events:none}
.switch{position:sticky;top:64px;z-index:10;display:flex;flex-wrap:wrap;justify-content:center;gap:4px;padding:4px;margin:0 auto 22px;background:color-mix(in srgb,var(--muted) 88%,transparent);-webkit-backdrop-filter:blur(12px);backdrop-filter:blur(12px);border-radius:12px;width:fit-content;max-width:100%;box-shadow:0 6px 18px -10px #232b5f40}
.seg{display:grid;gap:1px;padding:8px 16px;border-radius:9px;cursor:pointer;color:var(--muted-foreground);min-width:170px;transition:background .12s,box-shadow .12s}
.seg:hover{color:var(--foreground)}.seg b{font-weight:600;font-size:14px}.seg small{font-size:12px;display:inline-flex;align-items:center;gap:6px}
.seg.off{cursor:default;opacity:.55}
.seg .pip{width:13px;height:13px;stroke-width:2.2}.pip.ok{color:var(--good-foreground)}.pip.bad{color:var(--stuck-foreground)}
.panel,.step,.tops section,.matrix{background:var(--card);border:1px solid var(--border);border-radius:var(--radius-xl);box-shadow:var(--card-shadow)}
.panel{padding:18px 18px 8px;margin-bottom:28px}svg{display:block}.panel svg,.os-view>svg{width:100%;height:auto}
.band-good{fill:var(--good-subtle)}.band-bad{fill:var(--stuck-subtle)}.grid{stroke:var(--border);stroke-width:1}.grid.zero{stroke:var(--neutral);stroke-dasharray:4 4}
.axis{font-size:12px;fill:var(--muted-foreground)}.curve{fill:none;stroke:var(--navy);stroke-width:2.5;stroke-linejoin:round;opacity:.85}
.dot{stroke:var(--card);stroke-width:2.5}.dot.s1,.dot.s2{fill:var(--good)}.dot.s0{fill:var(--acceptable)}.dot.s-1{fill:var(--friction)}.dot.s-2{fill:var(--stuck)}
.dot.hollow{fill:var(--card);stroke:var(--neutral);stroke-dasharray:3 2}.dot.hollow+.dotnum{fill:var(--muted-foreground)}.dot.s0+.dotnum{fill:var(--navy)}.dotnum{font-size:12px;font-weight:700;fill:#fff;pointer-events:none}
.legend{display:flex;gap:6px 18px;font-size:12px;color:var(--muted-foreground);padding:8px 4px 6px;flex-wrap:wrap}
.os-view,.os-inline{display:none}
.step{padding:20px 22px;margin-bottom:18px;scroll-margin-top:136px}
.step>header{display:grid;grid-template-columns:auto 1fr;gap:14px;align-items:center;margin-bottom:16px}
.num{display:inline-grid;place-items:center;width:34px;height:34px;border-radius:50%;color:#fff;font-weight:700;font-variant-numeric:tabular-nums}
.num.s1,.num.s2{background:var(--good)}.num.s0{background:var(--acceptable);color:var(--navy)}.num.blank{background:transparent;color:var(--muted-foreground);box-shadow:inset 0 0 0 1.5px var(--border)}.num.s-1{background:var(--friction)}.num.s-2{background:var(--stuck)}
.chips{display:flex;flex-wrap:wrap;gap:6px;margin:5px 0 0}
.chip{display:inline-flex;align-items:center;gap:5px;padding:1px 9px;border-radius:999px;font-size:12px;background:var(--subtle);color:var(--muted-foreground)}
.chip .ico{width:13px;height:13px;vertical-align:0}.chip.feel.s1,.chip.feel.s2{background:var(--good-subtle);color:var(--good-foreground)}.chip.feel.s-1{background:var(--friction-subtle);color:var(--friction-foreground)}.chip.feel.s-2{background:var(--stuck-subtle);color:var(--stuck-foreground)}
.chip b{font-weight:700;font-variant-numeric:tabular-nums}.chip.feel.s0{background:color-mix(in srgb,var(--acceptable) 22%,transparent);color:#6F7BD3}.chip.total{background:var(--card);color:var(--foreground);box-shadow:inset 0 0 0 1.5px var(--acceptable)}.chip.total.s1,.chip.total.s2{box-shadow:inset 0 0 0 1.5px var(--good)}.chip.total.s-1{box-shadow:inset 0 0 0 1.5px var(--friction)}.chip.total.s-2{box-shadow:inset 0 0 0 1.5px var(--stuck)}
.scoring{font-size:13px;color:var(--muted-foreground);margin:-4px 0 10px;max-width:100ch}.scoring b{color:var(--foreground);font-variant-numeric:tabular-nums}
.exchange{display:grid;grid-template-columns:minmax(0,5fr) 22px minmax(0,8fr);align-items:start}
.arrow{align-self:stretch;position:relative}.arrow::before{content:"";position:absolute;top:34px;left:3px;right:3px;height:2px;background:var(--brand);opacity:.35}.arrow::after{content:"";position:absolute;top:30px;right:1px;border:5px solid transparent;border-left-color:color-mix(in srgb,var(--brand) 45%,var(--card))}
.io{border-radius:8px;padding:12px 14px}.io h4{margin:0 0 8px;font-size:12.5px;font-weight:600;color:var(--muted-foreground);display:flex;align-items:center;gap:6px}
.input{background:var(--brand-subtle);border:1px solid var(--brand-tint)}.input h4{color:var(--brand-foreground)}
.input-exact{margin:0 0 8px;padding:8px 10px;background:var(--card);border:1px solid var(--brand-tint);border-radius:var(--radius);font:12.5px/1.5 var(--font-mono);white-space:pre-wrap;overflow-wrap:anywhere;color:var(--foreground)}
.prompt{color:var(--brand);margin-right:8px;user-select:none}
.did{margin:0;font-size:13.5px}
.output{border:1px solid var(--border);background:var(--background)}.on-os{margin-left:auto;font-weight:400;color:var(--subtle-foreground)}
.term,.term-line{margin:0;background:var(--term-bg);color:var(--term-fg);border-radius:var(--radius);padding:12px 14px;font:12.5px/1.55 var(--font-mono);overflow:auto;max-height:420px}
.term{white-space:pre}.term-line{padding:9px 12px;white-space:pre-wrap;overflow-wrap:anywhere}
.hook{border-left:2px solid var(--brand-tint);padding:2px 0 2px 12px;margin:10px 0}.hook:first-child{margin-top:0}
.hook-event{display:inline-block;font:11.5px var(--font-mono);color:var(--muted-foreground);margin-bottom:6px}
.said+.said{margin-top:8px}.said-to{display:block;font-size:12px;font-weight:600;color:var(--muted-foreground);margin-bottom:4px}
.told{margin:0;padding:9px 12px;background:var(--card);border:1px solid var(--border);border-radius:var(--radius);font:12.5px/1.55 var(--font-mono);white-space:pre-wrap;overflow-wrap:anywhere;max-height:260px;overflow:auto}
.hook-silent{display:flex;align-items:center;gap:8px;margin:8px 0 0;font-size:12.5px;color:var(--muted-foreground)}
.hook-silent code{font:11.5px var(--font-mono);padding:1px 6px;border-radius:4px;background:var(--subtle)}
.quiet{display:flex;gap:8px;align-items:flex-start;margin:0 0 4px;font-weight:550;color:var(--good-foreground)}.quiet.missed{color:var(--stuck-foreground)}.quiet .ico{margin-top:3px}
.empty{display:flex;gap:8px;align-items:flex-start;margin:0;color:var(--muted-foreground);font-size:13.5px}.empty .ico{margin-top:3px}
.not-run{padding:12px 14px;border:1px dashed var(--border-strong);border-radius:8px}
.outcome{display:grid;grid-template-columns:1fr 1fr;gap:10px;margin:12px 0 0}.outcome div{padding:0 2px}.outcome dt{font-size:12px;font-weight:600;color:var(--muted-foreground)}.outcome dd{margin:2px 0 0;font-size:13.5px}
.outcome .held dd,.outcome .strained dd,.outcome .broke dd,.outcome .unrun dd{display:flex;gap:6px;align-items:flex-start}.outcome .strained .ico{color:var(--friction-foreground)}.outcome dd .ico{margin-top:3px}
.outcome .held .ico{color:var(--good-foreground)}.outcome .broke dd{color:var(--stuck-foreground)}.outcome .unrun dd{color:var(--muted-foreground)}
.note{display:block;font-size:12px;color:var(--muted-foreground);margin-top:3px}
.measures{margin-top:16px;overflow-x:auto}
.measures table{width:100%;border-collapse:collapse;font-size:13px;font-variant-numeric:tabular-nums}
.measures th,.measures td{text-align:left;padding:7px 10px;border-bottom:1px solid var(--border);white-space:nowrap}
.measures thead th{font-size:12px;font-weight:600;color:var(--muted-foreground);vertical-align:bottom}.measures th small{display:block;font-weight:400;color:var(--subtle-foreground)}
.measures tbody th{font-weight:500;color:var(--muted-foreground)}.measures tbody tr:last-child>*{border-bottom:0}.budget{color:var(--muted-foreground)}
.m-optimal{color:var(--good-foreground);font-weight:600}.m-acceptable{color:#6F7BD3;font-weight:600}.m-over{color:var(--stuck-foreground);font-weight:600}.m-not-measured,.m-neutral{color:var(--muted-foreground)}
.measures td .ico{width:14px;height:14px;margin-right:6px;stroke-width:2.2;vertical-align:-2px}
figure{margin:14px 0 0}figcaption{font-size:12px;font-weight:600;color:var(--muted-foreground);margin-bottom:6px}
.frame{position:relative;border:1px solid var(--border);border-radius:8px;overflow:hidden}.frame img{display:block;width:100%;height:auto}
.pin{position:absolute;transform:translate(-50%,-50%);width:26px;height:26px;border-radius:50%;background:var(--brand);color:#fff;font-weight:700;font-size:13px;display:grid;place-items:center;box-shadow:0 0 0 3px #fff,0 2px 8px rgba(35,43,95,.35)}
.pins{margin:8px 0 0;padding-left:22px;font-size:13.5px}
.fix{display:flex;gap:10px;margin-top:16px;border-radius:8px;padding:10px 14px;background:var(--brand-subtle);border:1px solid var(--brand-tint)}.fix>.ico{color:var(--brand);margin-top:2px}
.fix.none{display:block;background:var(--good-subtle);border-color:transparent}.fix.unrun{display:block;background:var(--subtle);border-color:transparent}
.tops{display:grid;grid-template-columns:1fr 1fr;gap:18px;margin:30px 0}.tops section{padding:18px 22px}
.tops ol{margin:0;padding-left:20px}.tops li{margin:6px 0}
.unknown{font-size:13px;color:var(--muted-foreground)}
.matrix{overflow-x:auto;margin-bottom:20px}
.matrix table{width:100%;border-collapse:collapse;font-size:13.5px}
.matrix th,.matrix td{padding:12px 16px;border-bottom:1px solid var(--border);text-align:left;vertical-align:top}
.matrix tbody tr:last-child>*{border-bottom:0}
.matrix thead th{font-size:12px;font-weight:600;color:var(--muted-foreground);background:var(--background);position:sticky;top:0}
.matrix thead th b{display:block;font-size:14px;color:var(--foreground)}.matrix thead th small{font-weight:400}
.matrix tbody th{font-weight:400;min-width:260px;max-width:380px}.matrix tbody th a{font-weight:600;font-size:14.5px;text-decoration:none;color:var(--foreground)}.matrix tbody th a:hover{color:var(--brand-foreground);text-decoration:underline}
.matrix .sub{display:block;font-size:12.5px;color:var(--muted-foreground);margin-top:2px}
.sq{display:grid;place-items:center;width:16px;height:16px;border-radius:4px;background:var(--neutral);color:#fff}.sq .ico{width:11px;height:11px;stroke-width:2.6}.sq:hover{transform:scale(1.25);box-shadow:var(--lift)}
.sq.s1,.sq.s2{background:var(--good)}.sq.s0{background:var(--acceptable);color:var(--navy)}.sq.s-1{background:var(--friction)}.sq.s-2{background:var(--stuck)}
.cellnote{font-size:12px;color:var(--muted-foreground)}.cellnote.bad{color:var(--stuck-foreground)}
.na{color:var(--subtle-foreground);font-size:12.5px}
.sq.none{background:transparent;box-shadow:inset 0 0 0 1.5px var(--border)}.sq.worse{box-shadow:0 0 0 2px var(--card),0 0 0 3.5px var(--stuck)}
.history table{width:auto;min-width:100%}.history th,.history td{padding:3px 8px;border-bottom:0}.history tbody tr.first>*{border-top:1px solid var(--border);padding-top:10px}.history tbody tr:last-child>*{padding-bottom:10px}
.history thead th{white-space:nowrap}.history thead th.run{text-align:left;font-size:12px}.history thead th.run small{display:block;max-width:150px;overflow:hidden;text-overflow:ellipsis;font-weight:400;color:var(--subtle-foreground);font-family:var(--font-mono);font-size:11px}
.history .now{background:var(--brand-subtle)}.history thead th.now{background:color-mix(in srgb,var(--brand) 10%,var(--background))}
.history tbody th.journey{vertical-align:top;min-width:240px;max-width:340px;font-weight:400}.history th.journey .cellnote{display:block;margin-top:2px}
.history tbody th.os{font-weight:400;font-size:12px;color:var(--muted-foreground);white-space:nowrap;min-width:0;max-width:none;vertical-align:middle}
.history .strip{display:flex;gap:3px}.history .strip .sq{width:14px;height:14px;border-radius:3px;flex:none}.history .strip .sq .ico{width:10px;height:10px}
.history td.release,.history th.release{box-shadow:inset -1px 0 0 var(--border);padding-right:12px}.history td.then{padding:3px 4px 3px 12px}.history td.then .strip{gap:1px}.history td.then .strip .sq{width:6px;border-radius:1.5px}.history td.then .strip .sq .ico{display:none}.history td.then .sq.worse{box-shadow:0 4px 0 -1px var(--stuck)}
.history .frozen{position:sticky;z-index:1;box-sizing:border-box;background:var(--card)}.history thead .frozen{z-index:3;background:var(--background)}
.history .frozen.journey{left:0;width:250px;min-width:250px;max-width:250px}.history .frozen.os{left:250px;width:96px;min-width:96px;max-width:96px}
.history .frozen.now{left:346px;background:color-mix(in srgb,var(--brand) 6%,var(--card));box-shadow:inset -1px 0 0 var(--border)}.history thead .frozen.now{background:color-mix(in srgb,var(--brand) 10%,var(--background))}
.sr{position:absolute;width:1px;height:1px;overflow:hidden;clip:rect(0 0 0 0)}
.key{display:flex;flex-wrap:wrap;gap:6px 18px;font-size:12px;color:var(--muted-foreground);margin:0 0 6px}.keynote{font-size:12px;color:var(--muted-foreground);margin:0 0 14px;max-width:90ch}.key span{display:inline-flex;align-items:center;gap:6px}.key .sq{width:14px;height:14px;border-radius:3px}.key .sq .ico{width:10px;height:10px}.key .sq:hover{transform:none;box-shadow:none}
footer{font-size:12.5px;color:var(--muted-foreground);border-top:1px solid var(--border);padding-top:16px;margin-top:36px;max-width:90ch}
@media (max-width:820px){main,.topbar .in{padding-left:16px;padding-right:16px}.by,.cand code,.product{display:none}.switch{position:static;width:100%}.seg{padding:6px 10px}.matrix tbody th{min-width:150px}h1{font-size:25px}.tops,.outcome{grid-template-columns:1fr}.exchange{grid-template-columns:1fr}.arrow{height:14px}.arrow::before,.arrow::after{display:none}.seg{min-width:0;flex:1}}
@media (prefers-reduced-motion:reduce){*{transition:none!important}}`;

/** Nera's mark (`plugins/codex/assets/logo.png`): the lavender n on the navy tile, drawn so a page has no asset. */
const NERA_MARK = `<svg viewBox="0 0 1024 1024" class="nera" aria-hidden="true"><defs><linearGradient id="mark-n" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#EADAE6"/><stop offset="1" stop-color="#D3C6E2"/></linearGradient></defs><rect width="1024" height="1024" rx="200" fill="#21246C"/><path fill="url(#mark-n)" d="M244 216h101v56c52-36 112-54 180-54 143 0 258 115 258 258v327H683V480c0-89-72-161-161-161-97 0-177 79-177 176v308H244Z"/></svg>`;

/** The mark as the tab's icon, inlined. */
const FAVICON = `data:image/svg+xml,${encodeURIComponent(NERA_MARK.replace(' class="nera" aria-hidden="true"', ' xmlns="http://www.w3.org/2000/svg"'))}`;

function topbar(core: string | undefined): string {
  const candidate =
    core === undefined
      ? ""
      : (() => {
          const { tag, build } = releaseCandidate(core);
          return `<span class="cand"><b>${escapeHtml(tag)}</b>${build === undefined ? "" : `<code>${escapeHtml(build)}</code>`}</span>`;
        })();
  return `<header class="topbar"><div class="in"><a class="wordmark" href="index.html">${NERA_MARK}Rerail</a><span class="product">Journey review</span>${candidate}<span class="by">Nera</span></div></header>`;
}

function page(title: string, core: string | undefined, body: string, extraStyle = ""): string {
  return `<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="robots" content="noindex">
<title>${escapeHtml(title)}</title>
<link rel="icon" href="${FAVICON}">
<style>${STYLE}${extraStyle}</style>
</head>
<body>
${topbar(core)}
<main>
${body}
</main>
</body>
</html>
`;
}

function footer(run: RunInfo, platform: string): string {
  const from = run.runUrl === undefined ? "a journeys run" : `<a href="${escapeHtml(run.runUrl)}">journeys run</a>`;
  return `<footer>Built ${escapeHtml(run.builtAt)} by journeys/review/build.ts from the review data of ${from}${run.commit === undefined ? "" : ` at commit ${escapeHtml(run.commit.slice(0, 10))}`}. Scores and the arc are from ${escapeHtml(platformName(platform))} unless another platform is picked. Response times are measured where the product answers, and compared with the budgets in journeys/review/steps.ts on ${escapeHtml(platformName(REFERENCE_PLATFORM))} only; interactions and steers on every platform. Scores are derived from those budgets and the step's checks, not felt; a score a person set says so. Tokens, one-time codes, dashboard links and sandbox paths are removed before anything is written.</footer>`;
}

/** One journey's page. */
export function renderJourney(review: JourneyReview, run: RunInfo): string {
  const { spec, primary, verdicts } = review;
  const platforms = platformsOf([primary, ...review.others]);
  const views = platformViews(review, platforms);
  const unknown = primary.steps.filter((step: StepRecord) => !spec.steps.some((each) => each.id === step.id)).map((step) => step.id);
  const hurts = hurtsMost(verdicts);
  const mistake = spec.mistake === undefined ? "" : `<div><dt>The mistake</dt><dd>${escapeHtml(spec.mistake)}</dd></div>`;
  const arcs = views.map((view) => (view.verdicts === undefined ? "" : `<div class="os-view" data-os="${platformKey(view.platform)}">${arcSvg(view.verdicts)}</div>`)).join("");
  const body = `<a class="crumb" href="index.html">${icon("back")}All journeys</a>
<h1>${escapeHtml(spec.name)}</h1>
<p class="lede">${escapeHtml(spec.title)}. ${escapeHtml(candidateName(primary.core))}. ${verdicts.length} steps, each with its input, Rerail's output and its measures on every platform.</p>
<dl class="persona"><div><dt>Who</dt><dd>${escapeHtml(spec.who)}</dd></div><div><dt>Goal</dt><dd>${escapeHtml(spec.goal)}</dd></div>${mistake}</dl>
${platformSwitch(views, primary.platform, "Show the run on")}
<section class="panel"><h2>User experience score, step by step</h2><p class="scoring">A step scores a point for each measure: <b>+1</b> for the expected output (a failed step scores <b>−2</b> on its own); a response time <b>+1</b> within optimal, <b>0</b> within acceptable, <b>−1</b> over; interactions <b>+1</b> within optimal, <b>0</b> within acceptable, <b>−1</b> over; a steer <b>+1</b> at the edit's result, <b>0</b> late, <b>−1</b> none. Every platform is held to the same budgets.</p>${arcs}<div class="legend"><span>Above the line: above zero</span><span>Below: below zero</span><span>Hollow dot: not reached, or a measure not recorded</span></div></section>
${verdicts.map((verdict, index) => stepCard(views, verdict, index)).join("\n")}
${unknown.length === 0 ? "" : `<p class="unknown">The run recorded steps journeys/review/steps/${escapeHtml(spec.id)}.ts has no entry for: ${unknown.map(escapeHtml).join(", ")}.</p>`}
<div class="tops"><section><h2>What hurts most</h2>${hurts.length === 0 ? "<p>Nothing: no step failed or went over budget.</p>" : `<ol>${hurts.map((verdict) => `<li><a href="#step-${stepNumber(review, verdict)}">${stepNumber(review, verdict)}. ${escapeHtml(verdict.spec.title)}</a>: ${escapeHtml(attentionLine(verdict) || `scored ${sign(verdict.score)}`)}</li>`).join("")}</ol>`}</section>
<section><h2>What would make it happy</h2>${hurts.length === 0 ? "<p>Keeping every step within budget.</p>" : `<ol>${hurts.map((verdict) => `<li>${escapeHtml(wouldHelp(verdict))} <a href="#step-${stepNumber(review, verdict)}">Step ${stepNumber(review, verdict)}</a>.</li>`).join("")}</ol>`}</section></div>
${footer(run, primary.platform)}`;
  return page(`Journey review · ${spec.name}`, primary.core, body, switchStyle(platforms));
}

/** A run whose review data the index shows beside this run's, so a step that got worse stands out. */
export interface HistoryRun {
  /** The run's page, which its column's heading links to. */
  runUrl?: string;
  /** The commit whose journeys ran. */
  commit?: string;
  /** The branch the run was on; the heading names it when it is not main. */
  branch?: string;
  /** When its review was built, ISO 8601. */
  builtAt: string;
  records: ReviewRecord[];
}

/** The most earlier runs the index shows. */
export const HISTORY_RUNS = 10;

const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/** An ISO 8601 time as a column heading reads it, in UTC: `2026-12-10T08:45:06Z` reads `Dec 10, 08:45`. */
export function shortTime(iso: string): string {
  const match = /^\d{4}-(\d{2})-(\d{2})T(\d{2}:\d{2})/u.exec(iso);
  return match === null ? iso : `${MONTHS[Number(match[1]) - 1] ?? match[1]} ${Number(match[2])}, ${match[3]}`;
}

/** The reviews of `records`, one per spec that has any, judged with this run's budgets so every column reads alike. */
export function reviewsOf(specs: readonly JourneySpec[], records: readonly ReviewRecord[]): JourneyReview[] {
  return specs.flatMap((spec) => {
    const own = records.filter((record) => record.journey === spec.id);
    return own.length === 0 ? [] : [reviewJourney(spec, own)];
  });
}

/** One column of the index: a run's verdicts by journey, then platform. A journey or platform with no record is absent. */
interface Column {
  /** This run's column links each square to its step's card; an earlier run's to that run's page. */
  current: boolean;
  /** The latest release's run, the column right after this run's: what a square is compared with for the regression ring. */
  release: boolean;
  run: { runUrl?: string; commit?: string; branch?: string; builtAt: string };
  /** The core version its records are of, such as `0.2.7-main.g4d417f3`; each, should they differ; none without records. */
  versions: string[];
  verdicts: Map<string, Map<string, StepVerdict[]>>;
}

function columnOf(reviews: readonly JourneyReview[], platforms: readonly string[], current: boolean, run: Column["run"], release = false): Column {
  const verdicts = new Map(
    reviews.map((review) => [review.spec.id, new Map(platformViews(review, platforms).flatMap((view) => (view.verdicts === undefined ? [] : [[view.platform, view.verdicts] as const])))] as const),
  );
  const versions = [...new Set(reviews.flatMap((review) => [review.primary, ...review.others].map((record) => record.core)))];
  return { current, release, run, versions, verdicts };
}

/** A column's heading: when it ran, linking to the run, and the version it tested, with its branch when that is not main. */
function columnHead(column: Column): string {
  const when = column.current ? "This run" : column.release ? "Latest release" : shortTime(column.run.builtAt);
  const linked = column.run.runUrl === undefined || column.current ? escapeHtml(when) : `<a href="${escapeHtml(column.run.runUrl)}">${escapeHtml(when)}</a>`;
  const branch = column.run.branch === undefined || column.run.branch === "main" ? "" : column.run.branch;
  const under = [column.current || column.release ? shortTime(column.run.builtAt) : "", ...column.versions, branch].filter((part) => part !== "").map(escapeHtml).join("<br>");
  return `<th scope="col" class="run${column.current ? " now frozen" : column.release ? " release" : ""}"${branch === "" ? "" : ` title="${escapeHtml(branch)}"`}>${linked}<small>${under}</small></th>`;
}

/** What a square's tooltip says happened at a step. */
function squareWhat(verdict: StepVerdict): string {
  if (verdict.record === undefined) return "not reached";
  if (isBlank(verdict)) return `a measure not recorded, scored ${sign(verdict.score)}`;
  return `${needsAttention(verdict) ? attentionLine(verdict) : FEELINGS[verdict.tone].word}, scored ${sign(verdict.score)}`;
}

/**
 * A step's square in one run, coloured by its score there, with what happened in its tooltip. It is ringed when the
 * step reads worse than in the latest release's run (`release`, its verdict and version): a regression.
 */
function historySquare(spec: JourneySpec, index: number, platform: string, column: Column, verdict: StepVerdict | undefined, release: { verdict: StepVerdict; version: string } | undefined): string {
  const step = spec.steps[index]!;
  const where = `${platformName(platform)}${column.current ? "" : column.release ? ", latest release" : `, ${shortTime(column.run.builtAt)}`}`;
  if (verdict === undefined) {
    const name = escapeHtml(`${index + 1}. ${step.title} (${where}): no data`);
    return `<i class="sq none" title="${name}" aria-label="${name}"></i>`;
  }
  const ran = !isBlank(verdict);
  const worse = ran && release !== undefined && verdict.score < release.verdict.score;
  const name = escapeHtml(`${index + 1}. ${step.title} (${where}): ${squareWhat(verdict)}${worse ? `, worse than in ${release.version}, the latest release` : ""}`);
  const glyph = ran ? icon(FEELINGS[verdict.tone].icon) : "";
  const classes = `sq ${ran ? `s${verdict.tone}` : "none"}${worse ? " worse" : ""}`;
  const href = column.current ? `${pageFile(spec.id)}#step-${index + 1}` : column.run.runUrl;
  return href === undefined ? `<i class="${classes}" title="${name}" aria-label="${name}">${glyph}</i>` : `<a class="${classes}" href="${escapeHtml(href)}" title="${name}" aria-label="${name}">${glyph}</a>`;
}

/** The step's verdict on `platform` in `column`, when the column's run has a record of the journey there. */
const verdictIn = (column: Column, spec: JourneySpec, platform: string, index: number): StepVerdict | undefined => column.verdicts.get(spec.id)?.get(platform)?.[index];

/**
 * The step on `platform` in the latest release's run, for the regression ring of every other column; none where that
 * run did not reach it, or there is no such run.
 */
function releaseReached(columns: readonly Column[], spec: JourneySpec, platform: string, index: number): { verdict: StepVerdict; version: string } | undefined {
  const release = columns.find((column) => column.release);
  const verdict = release === undefined ? undefined : verdictIn(release, spec, platform, index);
  return release === undefined || verdict?.record === undefined ? undefined : { verdict, version: release.versions.join(", ") };
}

/** Under a journey's title: how many steps need attention in this run, and how many it never reached. */
function cellNote(attention: number, unrun: number): string {
  const parts = [attention === 0 ? "" : `${attention} need${attention === 1 ? "s" : ""} attention`, unrun === 0 ? "" : `${unrun} not run`].filter((part) => part !== "");
  return parts.length > 0 ? parts.join(", ") : "Every step within budget";
}

/** A journey's note under its title: this run's state on the reference platform, or that it has no data. */
function journeyNote(spec: JourneySpec, columns: readonly Column[], reviewed: boolean): { text: string; bad: boolean } {
  const byPlatform = columns[0]!.verdicts.get(spec.id);
  if (!reviewed || byPlatform === undefined) return { text: "No review data in this run", bad: true };
  const [platform, verdicts] = byPlatform.has(REFERENCE_PLATFORM) ? [REFERENCE_PLATFORM, byPlatform.get(REFERENCE_PLATFORM)!] : [...byPlatform.entries()][0]!;
  const attention = verdicts.filter(needsAttention).length;
  const unrun = verdicts.filter((verdict) => verdict.record === undefined).length;
  return { text: `${cellNote(attention, unrun)} on ${platformName(platform)}`, bad: attention > 0 };
}

/**
 * A journey's rows: one per platform, its title spanning them, and in each run's column the platform's squares, a step
 * each in order, so the steps line up from platform to platform and from run to run.
 */
function journeyRows(spec: JourneySpec, platforms: readonly string[], columns: readonly Column[], reviewed: boolean): string {
  const note = journeyNote(spec, columns, reviewed);
  const title = reviewed ? `<a href="${pageFile(spec.id)}" title="${escapeHtml(spec.title)}">${escapeHtml(spec.name)}</a>` : `<b title="${escapeHtml(spec.title)}">${escapeHtml(spec.name)}</b>`;
  const head = `<th scope="rowgroup" rowspan="${platforms.length}" class="journey frozen">${title}<span class="sub">${spec.steps.length} steps</span><span class="cellnote${note.bad ? " bad" : ""}">${escapeHtml(note.text)}</span></th>`;
  const rows = platforms.map((platform, row) => {
    const cells = columns
      .map((column) => {
        const squares = spec.steps.map((_, index) => historySquare(spec, index, platform, column, verdictIn(column, spec, platform, index), column.release ? undefined : releaseReached(columns, spec, platform, index))).join("");
        return `<td class="${column.current ? "now frozen" : column.release ? "then release" : "then"}"><div class="strip">${squares}</div></td>`;
      })
      .join("");
    return `<tr class="${row === 0 ? "first" : ""}">${row === 0 ? head : ""}<th scope="row" class="os frozen">${escapeHtml(platformName(platform))}</th>${cells}</tr>`;
  });
  return `<tbody>${rows.join("")}</tbody>`;
}

/**
 * The index: one table, a block of rows per reviewed journey in the overall flow's order, a row per platform in it, and
 * a column per run: this run's first, then `release`, the run of the version npm's `latest` points at, which every other
 * column is compared with for regressions, beside it, then up to {@link HISTORY_RUNS} earlier runs, newest first; each
 * judged with this run's budgets. A cell is the platform's steps in that run, a square each, so a journey reads as a tight matrix of
 * platforms by steps, run by run. `specs` is every reviewed journey, in that order; one with no review in this run is
 * listed with no data, as is any step an earlier run did not record.
 */
export function renderIndex(reviews: readonly JourneyReview[], specs: readonly JourneySpec[], run: RunInfo, history: readonly HistoryRun[] = [], release?: HistoryRun): string {
  const ordered = [...specs, ...reviews.map((review) => review.spec).filter((spec) => !specs.includes(spec))];
  const reviewed = new Set(reviews.map((review) => review.spec.id));
  const records = reviews.flatMap((review) => [review.primary, ...review.others]);
  const earlier = [...history].sort((a, b) => b.builtAt.localeCompare(a.builtAt)).slice(0, HISTORY_RUNS);
  const platforms = platformsOf([...records, ...earlier.flatMap((each) => each.records), ...(release?.records ?? [])]);
  const columns = [
    columnOf(reviews, platforms, true, run),
    ...(release === undefined ? [] : [columnOf(reviewsOf(ordered, release.records), platforms, false, release, true)]),
    ...earlier.map((each) => columnOf(reviewsOf(ordered, each.records), platforms, false, each)),
  ];
  // Named from every record of the release's run, so the key names it even where none is of a journey reviewed now.
  const releaseVersion = release === undefined ? undefined : [...new Set(release.records.map((record) => record.core))].join(", ") || "of no version";
  const shown = platforms.filter((platform) => columns.some((column) => [...column.verdicts.values()].some((byPlatform) => byPlatform.has(platform))));
  const rowsOf = shown.length === 0 ? [REFERENCE_PLATFORM] : shown;
  // Every record of a run is of one candidate; were they not, each is named, so no page passes one off as another.
  const cores = [...new Set(records.map((record) => record.core))];
  const tags = [...new Set(cores.map((core) => releaseCandidate(core).tag))];
  const compared = releaseVersion === undefined ? "" : `, then the run of the latest release, ${escapeHtml(releaseVersion)}, which a square is compared with`;
  const rest = `${compared}${earlier.length === 0 ? "" : `, then the ${earlier.length === 1 ? "run" : `${earlier.length} runs`} before this one, newest first`}`;
  const candidate =
    cores.length === 0
      ? `<h1>The overall flow, journey by journey</h1>`
      : `<h1>Release candidate ${tags.map(escapeHtml).join(", ")}</h1>
<p class="lede">${cores.map((core) => escapeHtml(candidateLine(core))).join("<br>")} The journeys in the order a person meets them, a row per platform with a square per step: this run's first${rest}.</p>`;
  const keySquare = (tone: Tone): string => `<i class="sq s${tone}">${icon(FEELINGS[tone].icon)}</i>`;
  const key = `<div class="key"><span>${keySquare(1)}Optimal</span><span>${keySquare(0)}Within acceptable</span><span>${keySquare(-1)}Over budget</span><span>${keySquare(-2)}Failed</span><span><i class="sq none"></i>Not reached, not measured or no data</span><span><i class="sq s-1 worse"></i>${releaseVersion === undefined ? "Worse than the latest release (no run of it to compare with)" : `Worse than the latest release, ${escapeHtml(releaseVersion)}`}</span></div><p class="keynote">A square shows the step's least good measure, every platform against the same budgets: optimal when every measure is, within acceptable when one only reaches acceptable (it still passed), over budget when one is over. A step with a measure the run did not record is blank, unless it failed or went over budget. A step's page shows each measure's points and the step's score. Earlier runs are judged with this run's budgets. A ringed square scored less than the same step on the same platform in the latest release's run: a regression against what people have now.</p>`;
  const body = `${candidate}
${key}
<div class="matrix history"><table><thead><tr><th scope="col" class="journey frozen">Journey</th><th scope="col" class="os frozen"><span class="sr">Platform</span></th>${columns.map(columnHead).join("")}</tr></thead>
${ordered.map((spec) => journeyRows(spec, rowsOf, columns, reviewed.has(spec.id))).join("\n")}</table></div>
${footer(run, reviews[0]?.primary.platform ?? REFERENCE_PLATFORM)}`;
  return page(tags.length === 0 ? "Journey review" : `Journey review · ${tags.join(", ")}`, cores.length === 1 ? cores[0] : undefined, body);
}
