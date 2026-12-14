/**
 * Builds the journey review from the review data a journeys run wrote: an index and one page per reviewed journey, and
 * the lines the run summary gets. Informational only: it exits 0 whatever is over budget.
 *
 *   node --import tsx journeys/review/build.ts --in <folder of review JSON> --out <folder> [--summary <file to append to>]
 *     [--output <file to append to>] [--history <folder>] [--release <folder>] [--data <folder>]
 *
 * `--output` names the step's GitHub output file, which gets `headline=`: the summary's head (`reviewHeadline`), which
 * the nightly's tracking issue shows beside the pages' link.
 *
 * It reads every `*.json` under `--in` that is a review record (`<journey>.<platform>.json`), at any depth, since each
 * job's results are downloaded into a folder of their own. The run's address comes from GitHub's own variables.
 *
 * `--data` names a folder to write this run's review data to, for later runs' history: its `run.json` and its records,
 * without screenshots or the product's output. `--history` names a folder of earlier runs' such folders, one each; the
 * index shows their steps beside this run's (`readHistory`). A folder that holds no `run.json` is left out.
 * `--release` names a folder of such folders of runs of the latest release, the version npm's `latest` points at: the
 * index shows the newest right after this run, and rings each step of the other runs that scored less than there
 * (`readRelease`).
 */
import { existsSync, mkdirSync, readdirSync, readFileSync, appendFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { attentionLine, needsAttention } from "./compare.js";
import { pageFile, platformName, renderIndex, renderJourney, reviewJourney, type HistoryRun, type JourneyReview, type RunInfo } from "./render.js";
import { REVIEWED_JOURNEYS } from "./steps.js";
import { REFERENCE_PLATFORM, type JourneySpec, type ReviewRecord } from "./types.js";

/** The artifact the pages are uploaded as, which the summary names. */
export const REVIEW_ARTIFACT = "journeys-review";

function isReviewRecord(value: unknown): value is ReviewRecord {
  if (typeof value !== "object" || value === null) return false;
  const record = value as Partial<ReviewRecord>;
  const isStep = (step: unknown): boolean => typeof step === "object" && step !== null && typeof (step as { id?: unknown }).id === "string";
  return typeof record.journey === "string" && typeof record.platform === "string" && typeof record.core === "string" && Array.isArray(record.steps) && record.steps.every(isStep);
}

/** A review record's file name, `<journey>.<platform>.json`. */
const RECORD_FILE = new RegExp(`^(?:${REVIEWED_JOURNEYS.map((journey) => journey.id).join("|")})\\.[^.]+\\.json$`, "u");

/** Leaves out the file at `path`, warning why when it is named as a review record. */
function leftOut(path: string, name: string, why: string): undefined {
  if (RECORD_FILE.test(name)) console.warn(`journey review: ${path} is left out, as ${why}`);
  return undefined;
}

/** The review record in the file at `path`; none when it is not one, with a warning when it is named as one. */
function readRecord(path: string, name: string): ReviewRecord | undefined {
  let parsed: unknown;
  try {
    parsed = JSON.parse(readFileSync(path, "utf8"));
  } catch (error) {
    return leftOut(path, name, `it could not be read as JSON: ${error instanceof Error ? error.message : String(error)}`);
  }
  return isReviewRecord(parsed) ? withoutKnownBugs(parsed) : leftOut(path, name, "it is not a review record");
}

/**
 * A record written while journeys still had known bugs: a step that ran into one (`knownBug: "#<issue>"`) passed only
 * because its check let the bug's failure through, so it reads as failed, as the same step fails now. Earlier runs'
 * history keeps such records for up to 90 days.
 */
function withoutKnownBugs(record: ReviewRecord): ReviewRecord {
  const steps = record.steps.map((step) => {
    const { knownBug, ...rest } = step as typeof step & { knownBug?: unknown };
    return typeof knownBug === "string" ? { ...rest, passed: false, failure: rest.failure ?? `known bug ${knownBug}` } : step;
  });
  return { ...record, steps };
}

/** Every review record in `folder`, at any depth; a JSON file that is not one (vitest's report) is skipped. */
export function readRecords(folder: string): ReviewRecord[] {
  const records: ReviewRecord[] = [];
  // No job uploaded anything (every one was cancelled): no records, and the pages say so.
  if (!existsSync(folder)) return records;
  for (const entry of readdirSync(folder, { withFileTypes: true, recursive: true })) {
    const record = entry.isFile() && entry.name.endsWith(".json") ? readRecord(join(entry.parentPath, entry.name), entry.name) : undefined;
    if (record !== undefined) records.push(record);
  }
  return records;
}

/** The file in a run's data folder that says which run it is (`--data`, `--history`). */
export const RUN_FILE = "run.json";

/** An earlier run's data folder, as `writeData` wrote it; none when it holds no readable `run.json`. */
function readHistoryRun(folder: string): HistoryRun | undefined {
  const file = join(folder, RUN_FILE);
  if (!existsSync(file)) return undefined;
  let parsed: unknown;
  try {
    parsed = JSON.parse(readFileSync(file, "utf8"));
  } catch (error) {
    console.warn(`journey review: ${file} is left out, as it could not be read as JSON: ${error instanceof Error ? error.message : String(error)}`);
    return undefined;
  }
  const run = typeof parsed === "object" && parsed !== null && !Array.isArray(parsed) ? (parsed as Record<string, unknown>) : {};
  if (typeof run.builtAt !== "string") {
    console.warn(`journey review: ${file} is left out, as it names no time the run was built (builtAt)`);
    return undefined;
  }
  const text = (value: unknown): string | undefined => (typeof value === "string" && value !== "" ? value : undefined);
  const [runUrl, commit, branch] = [text(run.runUrl), text(run.commit), text(run.branch)];
  return { builtAt: run.builtAt, ...(runUrl === undefined ? {} : { runUrl }), ...(commit === undefined ? {} : { commit }), ...(branch === undefined ? {} : { branch }), records: readRecords(folder) };
}

/**
 * The latest release's run in `folder`, which holds the data of runs of that version (`--release`): the newest of
 * them; none where it holds none.
 */
export function readRelease(folder: string): HistoryRun | undefined {
  return readHistory(folder).sort((a, b) => b.builtAt.localeCompare(a.builtAt))[0];
}

/** The earlier runs in `folder`: one per folder in it that holds a `run.json`. None when there is no such folder. */
export function readHistory(folder: string): HistoryRun[] {
  if (!existsSync(folder)) return [];
  return readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
    const run = entry.isDirectory() ? readHistoryRun(join(folder, entry.name)) : undefined;
    return run === undefined ? [] : [run];
  });
}

/**
 * Writes this run's review data into `folder` for later runs' history: `run.json`, and each record without its steps'
 * screenshots and product output, which the history never shows.
 */
export function writeData(records: readonly ReviewRecord[], folder: string, run: RunInfo): void {
  mkdirSync(folder, { recursive: true });
  writeFileSync(join(folder, RUN_FILE), `${JSON.stringify(run, null, 2)}\n`);
  for (const record of records) {
    const steps = record.steps.map(({ screenshot: _screenshot, productText: _productText, ...step }) => step);
    writeFileSync(join(folder, `${record.journey}.${record.platform}.json`), `${JSON.stringify({ ...record, steps }, null, 2)}\n`);
  }
}

const counted = (count: number, one: string, many: string): string => `${count} ${count === 1 ? one : many}`;

/** The summary's head: the steps that need attention and the journeys with no reference data, or that all is within budget. */
function headLine(steps: number, journeys: number): string {
  const parts = [steps > 0 ? `${counted(steps, "step needs", "steps need")} attention` : "", journeys > 0 ? `${counted(journeys, "journey has", "journeys have")} no data` : ""];
  return parts.filter((part) => part !== "").join(", ") || "every step within budget";
}

/**
 * The review in a head line and the lines under it, worked out once for the run summary and the tracking issue: what
 * needs attention on the reference platform and each reviewed journey with no data there (`missing` wrote no record at
 * all: its set-up failed before its first step, or its job never ran); or, with nothing to compare, why.
 */
function outcome(reviews: readonly JourneyReview[], missing: readonly JourneySpec[]): { headline: string; details: string[] } {
  const where = platformName(REFERENCE_PLATFORM);
  if (reviews.length === 0) return { headline: "no review data in this run", details: [] };
  const reference = reviews.filter((review) => review.primary.platform === REFERENCE_PLATFORM);
  if (reference.length === 0) return { headline: `no ${where} data, so nothing compared with the budgets`, details: [] };
  const attention = reference.flatMap((review) => review.verdicts.filter(needsAttention).map((verdict) => `- ${review.spec.id}, ${verdict.spec.title}: ${attentionLine(verdict)}`));
  const unmeasured = [...reviews.filter((review) => !reference.includes(review)).map((review) => review.spec), ...missing].map((spec) => `- ${spec.id}: no ${where} data`);
  return { headline: `${headLine(attention.length, unmeasured.length)} on ${where}`, details: [...attention, ...unmeasured] };
}

/** The run summary's lines for `outcome`: its head line, where the pages are when any were built, and its details. */
function summaryOf({ headline, details }: { headline: string; details: string[] }, built: boolean): string[] {
  return built ? [`Journey review: ${headline} · pages in the artifact ${REVIEW_ARTIFACT}`, ...details] : [`Journey review: ${headline}.`];
}

/** The review in one line: what needs attention on the reference platform, or why nothing was compared. */
export function reviewHeadline(reviews: readonly JourneyReview[], missing: readonly JourneySpec[] = []): string {
  return outcome(reviews, missing).headline;
}

/** The run summary's lines: the head line, where the pages are, what needs attention and the journeys with no data. */
export function summaryLines(reviews: readonly JourneyReview[], missing: readonly JourneySpec[] = []): string[] {
  return summaryOf(outcome(reviews, missing), reviews.length > 0);
}

/**
 * Writes `index.html` and a page per reviewed journey with records into `out`, and answers the summary's lines and the
 * headline. The index shows `release`, the latest release's run, right after this one, as the run each square is
 * compared with for regressions, then `history`'s runs.
 */
export function buildReview(records: readonly ReviewRecord[], out: string, run: RunInfo, history: readonly HistoryRun[] = [], release?: HistoryRun): { summary: string[]; headline: string } {
  mkdirSync(out, { recursive: true });
  const reviews: JourneyReview[] = [];
  for (const spec of REVIEWED_JOURNEYS) {
    const own = records.filter((record) => record.journey === spec.id);
    if (own.length === 0) continue;
    const review = reviewJourney(spec, own);
    reviews.push(review);
    writeFileSync(join(out, pageFile(spec.id)), renderJourney(review, run));
  }
  const missing = REVIEWED_JOURNEYS.filter((spec) => !reviews.some((review) => review.spec === spec));
  writeFileSync(join(out, "index.html"), renderIndex(reviews, REVIEWED_JOURNEYS, run, history, release));
  const result = outcome(reviews, missing);
  return { summary: summaryOf(result, reviews.length > 0), headline: result.headline };
}

function argument(args: readonly string[], name: string): string | undefined {
  const index = args.indexOf(name);
  return index === -1 ? undefined : args[index + 1];
}

/** The run's address, commit and branch, from the variables GitHub Actions and the workflow set. A run of a tag (a release) names no branch. */
export function runInfo(env: NodeJS.ProcessEnv, builtAt: string): RunInfo {
  const { GITHUB_SERVER_URL: server, GITHUB_REPOSITORY: repository, GITHUB_RUN_ID: runId, JOURNEYS_COMMIT: commit } = env;
  const branch = env.GITHUB_REF_TYPE === "branch" ? env.GITHUB_REF_NAME : undefined;
  const runUrl = server && repository && runId ? `${server}/${repository}/actions/runs/${runId}` : undefined;
  return { builtAt, ...(runUrl === undefined ? {} : { runUrl }), ...(commit ? { commit } : {}), ...(branch ? { branch } : {}) };
}

function main(args: readonly string[]): void {
  const input = argument(args, "--in");
  const out = argument(args, "--out");
  if (input === undefined || out === undefined) throw new Error("usage: build.ts --in <folder> --out <folder> [--summary <file>] [--output <file>] [--history <folder>] [--release <folder>] [--data <folder>]");
  const records = readRecords(input);
  const run = runInfo(process.env, new Date().toISOString());
  // This run's data is written first, so later runs' history has it whatever the earlier runs' data holds.
  const data = argument(args, "--data");
  if (data !== undefined) writeData(records, data, run);
  const historyFolder = argument(args, "--history");
  const releaseFolder = argument(args, "--release");
  const { summary: lines, headline } = buildReview(records, out, run, historyFolder === undefined ? [] : readHistory(historyFolder), releaseFolder === undefined ? undefined : readRelease(releaseFolder));
  const summary = argument(args, "--summary");
  if (summary !== undefined) appendFileSync(summary, `\n${lines.join("\n")}\n`);
  const output = argument(args, "--output");
  if (output !== undefined) appendFileSync(output, `headline=${headline}\n`);
  console.log(lines.join("\n"));
}

if (process.argv[1] !== undefined && import.meta.url === pathToFileURL(process.argv[1]).href) main(process.argv.slice(2));
