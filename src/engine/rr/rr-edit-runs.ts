/**
 * A session's `.rerail` runs after its edits in one checkout, where the checkout's resident session cannot check them
 * at the edit (`rr-edit-checks.ts`, decision 0727): it was lost, or a file's text on disk is not its edit's. Such a
 * write is gathered; the checkout's queue (`rr-run-queue.ts`) runs the rules that take the gathered files over the
 * whole checkout, on the files on disk, one run at a time. The edit's own check never waits for it: its findings are
 * recorded as an audit of their own and steer at the session's next boundary, as a late steer does.
 *
 * A finding's position is read in the file on disk, while the lines an edit wrote are measured in the text it wrote.
 * So a file whose findings are kept by those lines runs only while the file on disk still holds that text, checked
 * when the run's turn comes and again once it has ended; a file another writer changed meanwhile is owed until this
 * session's next write of it or the turn's end, as a missed turn or a dropped steer is: the check the turn's end starts
 * runs on the text on disk, for the session's lines it still holds. A checkout removed by the turn, or while its run
 * ran (`rr-removed-checkout.ts`), runs nothing more: its files are dropped.
 */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { type Change, diffLines } from "diff";
import { readInCheckout } from "../code-rule/edit-findings/checkout-file.js";
import { MAX_SOURCE_BYTES } from "../code-rule/code-rule-enforcer.js";
import { type AuditFailure, type AuditMode, type AuditOwner, type AuditRecorder, type AuditResult, type AuditScope, isCoverageGap, isSourceGap } from "../audit/audit.js";
import type { CodeRuleEdit, CodeRuleViolation } from "../code-rule/code-rule.js";
import type { RerailRuleEntry } from "../code-rule/code-rule-dsl-catalog.js";
import { editViolations, hasSurvivingGeneratedLines, reportsWholeFile, type ReportBase } from "../code-rule/edit-findings/generated-lines.js";
import { deliverEditSteer, steerByRevision, type SteerDeliveryReport, steerDropped, steerSourceOf, type SteerTarget } from "../code-rule/edit-findings/steer-publication.js";
import { steers } from "../catalog/rule-mode.js";
import type { RrClaim, RrRunOwner, RrRunQueue, RrRunTiming } from "./rr-run-queue.js";
import { rrRunOptions, rrRunPolicies, type RrRunOutcome } from "./rr-runner.js";
import { leftRun, type RrRunEnd, type RrWaited } from "./rr-run-slots.js";
import { insideAny, takes } from "./rr-rule-scope.js";
import { unchangedRules } from "./rr-rule-files.js";
import { checkoutRemoved, removedCheckoutResult } from "./rr-removed-checkout.js";
import { rrRunFailures, rrSourceGapFailures, type RrStopped, rrStoppedFailures, rrViolations } from "./rr-violations.js";
import { stableJsonText } from "../stable-json.js";

/**
 * The deadline of a run after an edit: 5 minutes. A steer later than that reaches an agent that has moved on, so a
 * longer run is not worth its cost. An edit runs a pack's rules over the whole checkout again, with no store kept
 * between runs: the 27 Django rules took 13 s after a one-file edit of a small application and 123 s (4.7 GB) of
 * netbox's, on 16 threads. A laptop gives a run 2 to 4 threads, so a netbox-sized application passes 5 minutes there,
 * and its edits record the rules' budget gaps rather than findings; a scan has the runner's longer default
 * (`rr-audit-run.ts`). `RERAIL_RR_DEADLINE_MS` replaces both.
 */
const EDIT_RUN_DEADLINE_MS = 5 * 60_000;

/**
 * How long a checkout goes without a write before a queued run after edits starts: 10 seconds, unless the agent's turn
 * ends first, which starts it at once. A run reads the whole checkout again (above: over a minute and gigabytes for a
 * small application), so it is not started on the first write of a burst. An agent's writes in one burst come one
 * model step apart, a few seconds; 10 s is the longest a boundary already waits for an edit's own check
 * (`NATIVE_EDIT_CHECK_MS`), so a burst is gathered whole and a lone write waits no longer than its own check could.
 * `RERAIL_RR_QUIET_MS` replaces it.
 */
const EDIT_RUN_QUIET_MS = 10_000;

/** The longest delay a Node timer keeps (2^31 - 1 ms, about 24.8 days); a longer one fires at once. */
const LONGEST_TIMER_MS = 2_147_483_647;

/**
 * When the runs after edits start and how long each may take; `RERAIL_RR_QUIET_MS` (milliseconds) replaces the quiet
 * period. Throws for a value that is no whole number from 1 to `LONGEST_TIMER_MS`.
 */
export function editRunTiming(environment: NodeJS.ProcessEnv = process.env): RrRunTiming {
  const text = environment.RERAIL_RR_QUIET_MS;
  if (text === undefined || text === "") return { deadlineMs: EDIT_RUN_DEADLINE_MS, quietMs: EDIT_RUN_QUIET_MS };
  const quietMs = Number(text);
  if (!Number.isSafeInteger(quietMs) || quietMs <= 0 || quietMs > LONGEST_TIMER_MS)
    throw new Error(`RERAIL_RR_QUIET_MS is ${JSON.stringify(text)}: it takes a whole number of milliseconds from 1 to ${LONGEST_TIMER_MS}`);
  return { deadlineMs: EDIT_RUN_DEADLINE_MS, quietMs };
}

/** A written file waiting for a run: its newest edit, the text its generated lines are measured from, and how it is audited. */
export interface Gathered {
  readonly edit: CodeRuleEdit;
  /** The preimage of the oldest edit of the file since its last run, whose generated lines no run has reported. */
  readonly base: ReportBase;
  readonly revision: number;
  readonly scope: AuditScope;
  readonly mode: AuditMode;
  /** Disk snapshot verified during a retry after another writer modified the file while leaving some generated lines intact. */
  readonly diskText?: string;
  /** The native retry opens the file itself and projects onto the same bounded read it checks. */
  readonly projectOnRead?: boolean;
}

/** A run that carries this session's gathered files, made when its turn came. */
interface Flight {
  readonly files: readonly Gathered[];
  /** The rules the files take, recorded with the audit. */
  readonly taken: readonly RerailRuleEntry[];
  /** Of those, the rules the child runs: those whose own files were as the catalog read them. */
  readonly rules: readonly RerailRuleEntry[];
  /** A failure for each rule taken but left out because a file of it changed (`rr-rule-files.ts`). */
  readonly changed: readonly AuditFailure[];
  readonly attempt: OwedAttempt;
  /** Set when the rules changed while it ran: its files went back to be run with the new rules. */
  requeued: boolean;
}

/** What the session's checks of one checkout give its `.rerail` runs. */
export interface RerailEditRunsHost {
  readonly sessionId: string;
  readonly workspaceRoot: string;
  /** The checkout's active `.rerail` rules now. */
  readonly rules: () => readonly RerailRuleEntry[];
  /** The digest of the checkout's rules now, recorded with each audit. */
  readonly catalogRevision: () => string;
  readonly audits: AuditRecorder;
  readonly steerTarget: SteerTarget;
  /** Folders of the checkout that are checkouts of their own: findings there are theirs, not this checkout's. */
  readonly nestedCheckouts: () => readonly string[];
  readonly queue: RrRunQueue;
}

/** The highest revision of `files`. */
function newest(files: readonly Gathered[]): number {
  return Math.max(...files.map(file => file.revision));
}

/** The scope `file`'s violations are taken in: in a repository audit's edit, as in touched-files scope, its file's. */
export function reportScope(file: Gathered): AuditScope {
  return file.scope === "repository" ? "touched-files" : file.scope;
}

/**
 * Whether the file of `file` in the checkout at `root` holds the text its edit wrote, where its findings are kept by
 * the lines it wrote: their positions are read in the file on disk. One whose findings are all kept needs no check.
 * The first look at a write reads the file as that write left it (`followed`); a retry reads it with `textAt`.
 */
export function asWritten(root: string, file: Gathered, read: (root: string, path: string) => string | undefined = followed): boolean {
  if (reportsWholeFile(reportScope(file), file.edit, file.base)) return true;
  const text = read(root, file.edit.path);
  return text !== undefined && text === (file.diskText ?? file.edit.generatedText);
}

/** The text of `path` in the checkout at `root`, following a link at its name as the agent's own write did; none where it cannot be read. */
function followed(root: string, path: string): string | undefined {
  try {
    return readFileSync(resolve(root, path), "utf8");
  } catch {
    return undefined;
  }
}

/**
 * The text of `path` in the checkout at `root`, read as every check from disk for what is owed reads it
 * (`readInCheckout`, at most the walk's `MAX_SOURCE_BYTES`); none where it cannot be.
 */
function textAt(root: string, path: string): string | undefined {
  try {
    return readInCheckout(root, path, MAX_SOURCE_BYTES).toString("utf8");
  } catch {
    return undefined;
  }
}

/**
 * Returns `file` if disk matches its written text, or a snapshot carrying `diskText` when another writer modified
 * the file while leaving at least one line this edit added unchanged on disk; undefined otherwise.
 */
function survivingDisk(root: string, file: Gathered): Gathered | undefined {
  if (reportsWholeFile(reportScope(file), file.edit, file.base)) return file;
  const diskText = textAt(root, file.edit.path);
  if (diskText === undefined) return undefined;
  if (diskText === (file.diskText ?? file.edit.generatedText)) return file;
  return hasSurvivingGeneratedLines(reportScope(file), file.edit, file.base, diskText) ? { ...file, diskText } : undefined;
}

/** `text`'s lines, each with its line break. */
function linesOf(text: string): string[] {
  return text.split(/(?<=\n)/u).filter(line => line !== "");
}

/** Whether the session wrote each line of `written` since `base` (none for a file it created). */
function sessionLines(base: string | undefined, written: string): boolean[] {
  return diffLines(base ?? "", written).filter(change => !change.removed)
    .flatMap(change => linesOf(change.value).map(() => change.added));
}

function isEdit(change: Change): boolean {
  return change.added || change.removed;
}

/** `changes` in runs: each run of unchanged lines alone, each run of removed and added lines together. */
function changeRuns(changes: readonly Change[]): Change[][] {
  const runs: Change[][] = [];
  for (const change of changes) {
    const last = runs.at(-1);
    if (last !== undefined && isEdit(change) && isEdit(last[0]!)) last.push(change);
    else runs.push([change]);
  }
  return runs;
}

/**
 * `disk` less the session's lines: each line `written` added since `base` that `disk` holds unchanged, and each line
 * written in place of one of those (a formatter's rewrite of the session's line). A line added beside them is not one.
 */
function withoutSession(base: string | undefined, written: string, disk: string): string {
  const session = sessionLines(base, written);
  let at = 0;
  let kept = "";
  for (const run of changeRuns(diffLines(written, disk))) {
    const before = run.filter(change => !change.added).flatMap(change => linesOf(change.value));
    const mine = before.map((_, i) => session[at + i] === true);
    at += before.length;
    if (!isEdit(run[0]!)) kept += before.filter((_, i) => !mine[i]).join("");
    else if (!mine.includes(true)) kept += run.filter(change => change.added).map(change => change.value).join("");
  }
  return kept;
}

/**
 * The kept preimage `base`, measured to the text `written` the session's newest write of the file left, once another
 * program left `left` in the file: that text less the session's lines (`withoutSession`), so a check measured from it
 * reports those lines as the session's and none that program added. A deleted file (`left` undefined) leaves none.
 * Where the session's lines are unknown (no text written, or a preimage that could not be read), the text left.
 */
function projectedBase(base: ReportBase, written: string | undefined, left: string | undefined): ReportBase {
  if (left === undefined) return {};
  if (written === undefined || base.previousReadError !== undefined) return { previousText: left };
  return { previousText: withoutSession(base.previousText, written, left) };
}

/** A preimage kept for a file's next write, and the text the session's last write of the file left. */
export interface KeptBase {
  readonly base: ReportBase;
  /** An unreadable stored edit (null) tells us nothing about the file, unlike a deletion (undefined). */
  readonly written: string | undefined | null;
}

/**
 * What a session write whose preimage is `edit` measures its lines from, where `kept` holds lines an earlier write left
 * unreported: `kept.base`, unless another program changed the file since that write, which the preimage tells whichever
 * way the session heard of the change, or if it heard of none; then `kept.base` projected onto the text that program
 * left (`projectedBase`). A preimage that could not be read tells nothing, so `kept.base` stays.
 */
export function measuredBase(kept: KeptBase, edit: ReportBase): ReportBase {
  if (kept.written === null || edit.previousReadError !== undefined || edit.previousText === kept.written) return kept.base;
  return projectedBase(kept.base, kept.written, edit.previousText);
}

type Retry = (files: Gathered[]) => Promise<void>;

/**
 * A file whose check did not run, and what checks it again: the agent's turn end, or, where `rulesRead` names the
 * catalog's reading of the rules when its check was held for them (`OwedEdits.awaitRules`), the catalog's next reading.
 */
interface Pending {
  readonly file: Gathered;
  readonly run: Retry;
  readonly rulesRead: string | undefined;
  /** Release a stored edit if a newer write or session close takes its turn away. */
  readonly cancel?: () => void;
}

/** A check's files, the rules it runs, and a failure for each rule it leaves out as changed (`unchangedRules`). */
interface RulesOfCheck {
  readonly files: readonly Gathered[];
  readonly rules: readonly RerailRuleEntry[];
  readonly changed: readonly AuditFailure[];
}

/** The lane name the runtime keeps a checkout's cross-file steers' drops under: the resident checks' and the runs after edits'. */
export const CHECKOUT_LANE = "rr-checkout";

/** The files of `files` that steer one of `violations` of their own: each keeps its base until its steer is queued. */
export function steeringFiles(files: readonly Gathered[], violations: readonly CodeRuleViolation[]): Gathered[] {
  return files.filter(file => file.mode === "steer" && violations.some(violation => violation.path === file.edit.path && steers(violation.mode)));
}

/** An audit belongs to the caller. The attempt decides when it ends and which files still need checking. */
interface AttemptHooks {
  readonly finish: (result: AuditResult) => void;
  /** Optional audit-only finish used when a queued check expires yet stays abortable until its turn leaves. */
  readonly finishExpired?: (result: AuditResult) => void;
  readonly retry: Retry;
  readonly owner?: AuditOwner;
  readonly cleanup?: () => void;
}

/**
 * Single settlement handle for one check attempt. Every `.rerail` check settles through one of its explicit methods;
 * any exit or thrown error that leaves it unsettled is caught by `ensureSettled`, which records a `failed` audit with
 * the reason and schedules a retry so no exit can silently drop an owed edit.
 */
export class OwedAttempt {
  readonly #owed: OwedEdits;
  readonly #files: readonly Gathered[];
  readonly #hooks: AttemptHooks;
  readonly #owner: AuditOwner;
  #settled = false;

  constructor(owed: OwedEdits, files: readonly Gathered[], hooks: AttemptHooks) {
    this.#owed = owed;
    this.#files = files;
    this.#hooks = hooks;
    this.#owner = hooks.owner ?? "session";
  }

  get settled(): boolean {
    return this.#settled;
  }

  current(): Gathered[] {
    return this.#owed.current(this.#files);
  }

  /** Completes the check, forgets clean reported files, defers disk mismatches, and records the audit. */
  complete(result: AuditResult, actions: { forget?: readonly Gathered[]; defer?: readonly Gathered[] } = {}): void {
    if (this.#settled) return;
    this.#settled = true;
    if (this.#owner === "session") {
      if (actions.forget !== undefined) this.#owed.forget(actions.forget);
      if (actions.defer !== undefined) this.#owed.deferUnwritten(actions.defer, this.#hooks.retry);
    }
    this.#hooks.finish(result);
  }

  /** Records an unrun outcome and schedules a retry unless `reason` is `"stop"` (budget stop). */
  unrun(failures: AuditFailure[], reason: "waited" | "failed" | "stop", forget = false): void {
    if (this.#settled) return;
    this.#settled = true;
    const current = this.current();
    if (reason === "stop") {
      if (forget && this.#owner === "session") this.#owed.forget(current);
      this.#hooks.finish(this.#owed.unrun(current, failures));
      return;
    }
    this.#hooks.finish(this.#owed.unrun(current, failures));
    void this.#owed.missed(current, reason, this.#hooks.retry);
  }

  /** Records a queue-expiry audit now while leaving retry ownership on the queued turn. */
  expired(failures: AuditFailure[]): { run(): void; leave(): void } {
    const current = this.current();
    this.#settled = true;
    (this.#hooks.finishExpired ?? this.#hooks.finish)(this.#owed.unrun(current, failures));
    return {
      run: () => void this.#owed.missed(this.#files, "waited", this.#hooks.retry),
      leave: () => this.#hooks.cleanup?.(),
    };
  }

  /** Records an interrupted/superseded check and retries if the session is still open and did not intentionally requeue. */
  interrupted(status: "interrupted" | "superseded", retryIfOpen: boolean): void {
    if (this.#settled) return;
    this.#settled = true;
    const current = this.current();
    this.#hooks.finish({ status });
    if (retryIfOpen && current.length > 0) void this.#owed.missed(current, "failed", this.#hooks.retry);
  }

  /** Holds the check for the catalog's next rules reading. */
  awaitRules(version: string, result: AuditResult): void {
    if (this.#settled) return;
    this.#settled = true;
    this.#hooks.finish(result);
    this.#owed.awaitRules(this.#files, version, this.#hooks.retry);
  }

  /** Records failure/interruption and hands current files over to a fallback lane. */
  handOff(result: AuditResult, deliver: (files: readonly Gathered[]) => void): void {
    if (this.#settled) return;
    deliver(this.current());
    this.terminal(result);
  }

  /** Records an explicit terminal result (checkout removed, session closed, unread source). */
  terminal(result: AuditResult, forget = false): void {
    if (this.#settled) return;
    this.#settled = true;
    if (forget && this.#owner === "session") this.#owed.forget(this.current());
    this.#hooks.finish(result);
  }

  /** The rules no longer take these files. There is no audit to finish. */
  disabled(): void {
    this.#settled = true;
    this.#owed.forget(this.current());
  }

  /** Only a claim returned to the queue can postpone settlement until the queue calls back. */
  guard(prepare: () => RrClaim | undefined): RrClaim | undefined {
    let claim: RrClaim | undefined;
    let problem: unknown;
    try {
      const ready = prepare();
      if (ready === undefined) return undefined;
      claim = { ...ready, settle: outcome => this.guard(() => {
        ready.settle(outcome);
        return undefined;
      }) };
      return claim;
    } catch (error) {
      problem = error;
      return undefined;
    } finally {
      if (claim === undefined) this.ensureSettled(problem);
    }
  }

  /** A thrown error or an early return owes the same files as a failed check; one after the outcome goes to the log. */
  ensureSettled(error?: unknown): void {
    if (this.#settled) {
      lateFailure(error);
      return;
    }
    this.#settled = true;
    const current = this.current();
    const message = error === undefined
      ? "The .rerail check exited without recording an outcome."
      : `The .rerail check failed unexpectedly: ${error instanceof Error ? error.message : String(error)}`;
    const failure: AuditFailure = { clauseId: "check", code: "adapter-error", message, stage: "evaluate" };
    this.#hooks.finish({ status: current.length === 0 ? "superseded" : "failed", violations: [], failures: [failure] });
    if (current.length > 0) void this.#owed.missed(current, "failed", this.#hooks.retry);
  }
}

/**
 * An error a `.rerail` check threw after it recorded its outcome (a steer that throws once the audit ended) changes no
 * record, so the daemon's log keeps it.
 */
function lateFailure(error: unknown): void {
  if (error !== undefined) process.stderr.write(`rerail: a .rerail check failed after it recorded its outcome: ${error instanceof Error ? error.message : String(error)}\n`);
}

/** Findings a steer carried in files its edits did not write, by file: each by its `lineKeys` key. */
type KeptElsewhere = Map<string, Set<string>>;

/** `path`'s lines in the checkout at `root`; none where it cannot be read. */
function linesAt(root: string, path: string): string[] | undefined {
  return textAt(root, path)?.split("\n");
}

/**
 * What a finding in another file is known by from one run to the next: its rule and the text of its lines, which a
 * write above it in that file moves but does not change; its id (its rule and bytes) where it has no span or the file
 * cannot be read. Each file under `root` is read once.
 */
function lineKeys(root: string): (finding: CodeRuleViolation) => string {
  const texts = new Map<string, string[] | undefined>();
  return finding => {
    const path = finding.path!;
    if (!texts.has(path)) texts.set(path, linesAt(root, path));
    const lines = texts.get(path);
    const span = finding.span;
    if (lines === undefined || span === undefined) return finding.id;
    return JSON.stringify([finding.ruleId, finding.clauseId, finding.code, lines.slice(span.startLine, span.endLine + 1)]);
  };
}

interface OwedReport {
  readonly base: ReportBase;
  /** The text the session's newest write of the file left, which `base` measures its lines to; none if unknown. */
  written: string | undefined;
  /** The sources of one steer share its findings elsewhere. The first retry takes them for the next report. */
  elsewhere?: KeptElsewhere;
}

/** A file's last steer handed to the runtime: the file as checked, the base of the lines it reported, what checks it again. */
interface SentSteer {
  readonly file: Gathered;
  readonly report: OwedReport;
  readonly run: Retry;
  readonly discarded: boolean;
}

interface CheckoutReport {
  readonly steering: Gathered[];
  readonly violations: CodeRuleViolation[];
  readonly sending: CodeRuleViolation[];
  readonly elsewhere: Set<string>;
}

/** A log audit can retry, but cannot take a write's place. A file path never contains a NUL. */
export function checkKey(path: string, mode: AuditMode): string {
  return mode === "log" ? `\0${path}` : path;
}

function fileKey(file: Gathered): string {
  return checkKey(file.edit.path, file.mode);
}

/** A session's newest write owns all its unreported lines, even across a handoff to a run after edits.
 * File-local and cross-file rules report independently, as do session and repository audits. */
export class OwedEdits {
  // not checkout-keyed: files of this record's one checkout; `close` clears them when its session's checks end.
  readonly #latest = new Map<string, number>();
  // not checkout-keyed: files of this record's one checkout, as in #latest.
  readonly #bases = new Map<string, OwedReport>();
  /** Per file, the revision its owed check was last tried again at: a second miss at that revision waits for the turn's end. */
  // not checkout-keyed: files of this record's one checkout, as in #latest.
  readonly #recovering = new Map<string, number>();
  /** Files a reading of the rules released from a hold: their next check runs the rules unchanged by then (`holds`). */
  readonly #released = new WeakSet<Gathered>();
  // not checkout-keyed: files of this record's one checkout, as in #latest.
  readonly #pending = new Map<string, Pending>();
  /**
   * Per file, its last steer handed to the runtime: the file as checked, the base of the lines it reported, and what
   * checks it again, until a write of the file or an event finds whether the runtime dropped or discarded it (`note`,
   * `#recoverDropped`).
   */
  // not checkout-keyed: files of this record's one checkout, as in #latest.
  readonly #sent = new Map<string, SentSteer>();
  readonly #root: string;
  readonly #dropped: (path: string, revision: number) => number | undefined;
  readonly #allowDiskProjection: boolean;

  /**
   * `dropped` says where this record's steer of a file at a revision or later was dropped before reaching the agent: the
   * revision the session holds the file at now (`steerDropped`); undefined where it was not.
   */
  constructor(
    root: string,
    dropped: (path: string, revision: number) => number | undefined = () => undefined,
    allowDiskProjection = false,
  ) {
    this.#root = root;
    this.#dropped = dropped;
    this.#allowDiskProjection = allowDiskProjection;
  }

  /** An async check owns its edits until it records a result, even on an early return. */
  async runAttempt(files: readonly Gathered[], hooks: AttemptHooks, body: (attempt: OwedAttempt) => Promise<void> | void): Promise<void> {
    const attempt = new OwedAttempt(this, files, hooks);
    let problem: unknown;
    try {
      await body(attempt);
    } catch (error) {
      problem = error;
    } finally {
      attempt.ensureSettled(problem);
    }
  }

  /** A program change replaces only its own check. The native evaluator replaces the stored file itself. */
  supersede(path: string, mode?: AuditMode): void {
    if (mode !== "log") this.#clear(path);
    if (mode !== "steer") this.#clear(checkKey(path, "log"));
  }

  #clear(key: string): void {
    this.#pending.get(key)?.cancel?.();
    this.#pending.delete(key);
    this.#sent.delete(key);
    this.#latest.delete(key);
    this.#bases.delete(key);
  }

  /** Wait for the next event rather than retry inside the failing evaluator's own pump. */
  defer(file: Gathered, run: Retry, cancel: () => void): void {
    this.supersede(file.edit.path, file.mode);
    this.#pending.set(fileKey(file), { file: this.note(file), run, rulesRead: undefined, cancel });
  }

  /** Keep edits whose disk text currently differs (`!asWritten`) in the single owed queue until `turnEnded()`. */
  deferUnwritten(files: readonly Gathered[], run: Retry): void {
    for (const file of this.current(files)) {
      this.#pending.set(fileKey(file), { ...this.#pending.get(fileKey(file)), file, run, rulesRead: undefined });
    }
  }

  /**
   * A write of `file` takes the file over. A session's write measures its lines from the oldest preimage whose lines no
   * steer brought the agent (`measuredBase`): the file's unreported one, else that of its last steer where the runtime
   * dropped or discarded it, else its own.
   */
  note(file: Gathered, owner: AuditOwner = "session"): Gathered {
    const path = fileKey(file);
    this.#latest.set(path, file.revision);
    this.#pending.delete(path);
    if (owner !== "session" || file.mode === "log") return file;
    const sent = this.#sent.get(path);
    this.#sent.delete(path);
    const kept = this.#bases.get(path) ?? (sent !== undefined && this.#undelivered(path, sent) ? sent.report : undefined);
    const report: OwedReport = kept === undefined ? { base: file.base, written: undefined } : { ...kept, base: measuredBase(kept, file.edit) };
    report.written = file.edit.generatedText;
    this.#bases.set(path, report);
    return { ...file, base: report.base };
  }

  /**
   * The session wrote `path`, and that write's check notes it next (`note`): where the runtime dropped or discarded the
   * file's last steer, its preimage is kept for the write, which reports its lines, so reading the rules at the write's
   * own event checks none of the file's older text, which the write then supersedes (`#recoverDropped`).
   */
  claim(path: string): void {
    const sent = this.#sent.get(path);
    if (sent === undefined || !this.#undelivered(path, sent)) return;
    this.#sent.delete(path);
    if (!this.#bases.has(path)) this.#bases.set(path, sent.report);
  }

  /** Whether the runtime dropped or discarded `sent` before it reached the agent. */
  #undelivered(path: string, sent: SentSteer): boolean {
    return sent.discarded || this.#dropped(path, sent.file.revision) !== undefined;
  }

  /**
   * The session took `file`, a tie's change another claimant's evaluator checked, as its own at `file.revision`: that
   * check's steer reaches the session at that revision (`steerTied`), so the record holds it as the steer it sent of
   * the file, and a newer revision that drops it before the agent hears it checks the tie's lines again (`note`,
   * `#recoverDropped`). A file whose earlier lines the record still owes keeps that claim, whose base comes before
   * the tie's lines.
   */
  adopt(file: Gathered, run: Retry): void {
    const path = fileKey(file);
    if (file.mode === "log" || this.#owes(path)) return;
    this.#sent.set(path, { file, report: { base: file.base, written: file.edit.generatedText }, run, discarded: false });
  }

  /** Whether the record owes lines of `path`: unreported (a check of them waits or runs), or in a steer the runtime did not deliver. */
  #owes(path: string): boolean {
    const sent = this.#sent.get(path);
    return this.#bases.has(path) || (sent !== undefined && this.#undelivered(path, sent));
  }

  /**
   * Records delivery outcomes for `files`:
   * - `queued`: base set aside in `#sent` for `note` / `#recoverDropped` if dropped later.
   * - `discarded`: base set aside in `#sent` with `discarded: true` so both `note` and `#recoverDropped` recover it
   *   without requiring another session write.
   * - `failed`: base kept in `#bases` and file parked in `#pending` so `turnEnded()` retries checking and steering it.
   */
  sent(files: readonly Gathered[], report: SteerDeliveryReport, run: Retry): void {
    for (const file of this.current(files)) {
      const path = file.edit.path;
      const owed = this.#bases.get(path);
      const delivery = report.get(path);
      if (owed === undefined || delivery === undefined) continue;
      if (delivery === "failed") {
        this.deferUnwritten([file], run);
      } else {
        this.#sent.set(path, { file, report: owed, run, discarded: delivery === "discarded" });
        this.#bases.delete(path);
      }
    }
  }

  /** The resident run identifies new findings elsewhere. Both it and its fallback can confirm an old one by its rule
   * and lines' text in the fresh result, even when the resident session already knows that finding. */
  checkoutReport(files: Gathered[], found: CodeRuleViolation[], caused: CodeRuleViolation[] = []): CheckoutReport {
    // One queued run can check the same path for a write and a log audit with different starting texts.
    const sources = files.filter(file => file.mode === "steer");
    const findings = (file: Gathered) => editViolations(reportScope(file), file.edit, found, file.base, file.diskText);
    const own = sources.flatMap(findings);
    const other = new Set([...caused, ...this.#owedElsewhere(sources, found)]);
    const elsewhere = [...other].filter(item => steers(item.mode));
    const steering = steeringFiles(sources, own);
    if (elsewhere.length > 0) this.#keepSources(sources, steering, this.#keep(elsewhere));
    const sending = [...own, ...other];
    const logged = files.filter(file => file.mode === "log").flatMap(findings);
    const violations = logged.length === 0 ? sending : [...new Set([...sending, ...logged])];
    return { steering, violations, sending, elsewhere: new Set(elsewhere.map(item => item.id)) };
  }

  /**
   * The findings of `found` in files other than `files` that a lost steer of theirs carried (`#keepSources`), matched
   * by their rule and lines' text (`lineKeys`), so one a write above it moved is still found.
   */
  #owedElsewhere(files: Gathered[], found: CodeRuleViolation[]): CodeRuleViolation[] {
    const kept = this.#takeElsewhere(files);
    if (kept.size === 0) return [];
    const paths = new Set(files.map(file => file.edit.path));
    const keyOf = lineKeys(this.#root);
    return found.filter(item => !paths.has(item.path!) && kept.get(item.path!)?.has(keyOf(item)) === true);
  }

  #keep(findings: readonly CodeRuleViolation[]): KeptElsewhere {
    const keyOf = lineKeys(this.#root);
    const kept: KeptElsewhere = new Map();
    for (const item of findings) kept.set(item.path!, (kept.get(item.path!) ?? new Set<string>()).add(keyOf(item)));
    return kept;
  }

  #keepSources(files: Gathered[], steering: Gathered[], elsewhere: KeptElsewhere): void {
    const sources = files.filter(file => file.mode === "steer");
    const revision = newest(sources);
    for (const file of sources) {
      const report = this.#bases.get(file.edit.path);
      if (!report || file.revision !== revision) continue;
      report.elsewhere = elsewhere;
      if (!steering.includes(file)) steering.push(file);
    }
  }

  #takeElsewhere(files: Gathered[]): KeptElsewhere {
    const kept: KeptElsewhere = new Map();
    for (const file of files) {
      const shared = this.#bases.get(file.edit.path)?.elsewhere;
      shared?.forEach((keys, path) => kept.set(path, new Set([...kept.get(path) ?? [], ...keys])));
      shared?.clear();
    }
    return kept;
  }

  /** Each revision owns its own delivery outcome. Findings caused elsewhere travel once, with the
   * newest sources, so a failed send cannot repeat a warning already queued at an older revision. */
  async steerCheckout(target: SteerTarget, rules: readonly RerailRuleEntry[], report: CheckoutReport, run: Retry): Promise<void> {
    const { steering, sending: violations, elsewhere } = report;
    if (steering.length === 0) return;
    const request = { sourceOf: steerSourceOf(rules.map(rule => rule.provenance)), lane: CHECKOUT_LANE };
    const revision = newest(steering);
    const earlier = steering.filter(file => file.revision !== revision);
    if (earlier.length > 0) this.sent(earlier, await steerByRevision(target, earlier, violations, request), run);
    const latest = steering.filter(file => file.revision === revision);
    const paths = new Set(latest.map(file => file.edit.path));
    const sending = violations.filter(item => paths.has(item.path!) || elsewhere.has(item.id));
    const sent = await deliverEditSteer(target, { ...request, revision, sourceScope: [...paths], violations: sending });
    if (sent !== "none") this.sent(latest, new Map([...paths].map(path => [path, sent])), run);
  }

  current(files: readonly Gathered[]): Gathered[] {
    return files.filter(file => this.#latest.get(fileKey(file)) === file.revision);
  }

  forget(files: readonly Gathered[]): void {
    for (const file of files) {
      this.#bases.delete(fileKey(file));
      this.#pending.delete(fileKey(file));
      this.#recovering.delete(fileKey(file));
    }
  }

  /**
   * How a check that gave no findings ends: `superseded` once a newer write owns every file, else `completed` when each
   * failure is a coverage gap (a wait or a budget kill, decision 0781 section 5), else `failed`.
   */
  unrun(files: readonly Gathered[], failures: AuditFailure[]): AuditResult {
    const status = this.current(files).length === 0 ? "superseded" : failures.every(isCoverageGap) ? "completed" : "failed";
    return { status, violations: [], failures };
  }

  /**
   * A check of `files` that failed or missed its turn is tried again at once: a fresh worker can recover a failed check,
   * and a queue wait used none. One already tried again at its revision that fails or misses again waits for the
   * turn's end (`turnEnded`), so no check runs in a loop while its cause stays. Neither retry extends the first
   * attempt's promise.
   */
  missed(files: readonly Gathered[], reason: "waited" | "failed", run: Retry): Promise<void> | undefined {
    return this.#tryAgain(files, reason, run, true);
  }

  /** Starts `run` for each of `files` that may run now (with `once`, one not tried again at its revision); parks the rest. */
  #tryAgain(files: readonly Gathered[], reason: "waited" | "failed", run: Retry, once: boolean): Promise<void> | undefined {
    const ready = this.current(files).flatMap(file => this.#readyNow(file, reason, run, once));
    return ready.length === 0 ? undefined : this.#retry(ready, run);
  }

  /**
   * `file` as it runs now, else none, parked for a later boundary. Only the retry at once after a wait or a failure
   * (`once`) marks its revision tried: a reading of the rules, a recovered steer and the turn's end do not spend it.
   */
  #readyNow(file: Gathered, reason: "waited" | "failed", run: Retry, once: boolean): Gathered[] {
    const key = fileKey(file);
    const candidate = once && this.#recovering.get(key) === file.revision ? undefined : this.#retryFile(file, reason);
    if (candidate === undefined) {
      this.#pending.set(key, { ...this.#pending.get(key), file, run, rulesRead: undefined });
      return [];
    }
    if (once) this.#recovering.set(key, file.revision);
    this.#pending.delete(key);
    return [candidate];
  }

  #retryFile(file: Gathered, reason: "waited" | "failed"): Gathered | undefined {
    if (file.projectOnRead) return file;
    if (reason === "waited" && this.#allowDiskProjection) return survivingDisk(this.#root, file);
    return asWritten(this.#root, file, textAt) ? file : undefined;
  }

  /**
   * Starts `run` before this call returns, so an expired file-local check takes the place it kept in the pool's queue
   * (`rr-local-pool.ts`). If the launch fails, wait for a boundary.
   */
  async #retry(files: Gathered[], run: Retry): Promise<void> {
    try {
      await run(files);
    } catch (error) {
      this.deferUnwritten(files, run);
      process.stderr.write(`rerail: a .rerail edit retry failed: ${String(error)}\n`);
    }
  }

  /**
   * Whether `check` waits for the catalog's next reading of the rules rather than run: when some rule changed since the
   * catalog read it (`changed.length > 0`) and either no unchanged rule remains or the files were not already released
   * by a reading. Turning all rules off (`changed.length === 0`) never holds.
   */
  holds({ files, rules, changed }: RulesOfCheck): boolean {
    return changed.length > 0 && (rules.length === 0 || !files.every(file => this.#released.has(file)));
  }

  /** `files`, whose check `holds` kept from running while the catalog's reading of the rules was `version`. */
  awaitRules(files: readonly Gathered[], version: string, run: Retry): void {
    for (const file of this.current(files)) this.#pending.set(fileKey(file), { file, run, rulesRead: version });
  }

  /**
   * The catalog read the rules, as `version`: each held file is checked, whether or not the version moved, since a rule
   * file changed and changed back leaves it as it was. A file held again after such a reading, none of its rules
   * unchanged, waits for another version, so a rule the catalog does not read again fails no check at each reading.
   * The session's checkout reads its rules at each event, so a dropped steer is also looked for here (`#recoverDropped`).
   */
  rulesChanged(version: string): void {
    const due = [...this.#pending.values()].filter(item => item.rulesRead !== undefined && (item.rulesRead !== version || !this.#released.has(item.file)));
    for (const item of due) this.#released.add(item.file);
    void this.#checkAgain(due, false);
    void this.#recoverDropped();
  }

  /**
   * An event of the session, where the native checks look for what they owe: each owed file not yet tried again at its
   * revision is checked now, and one that was waits for the turn's end. A dropped steer is looked for too.
   */
  event(): Promise<void> | undefined {
    return this.#owedNow(true);
  }

  /** The agent's turn ended: every owed file is checked again, and a dropped steer is looked for. */
  turnEnded(): Promise<void> | undefined {
    return this.#owedNow(false);
  }

  #owedNow(once: boolean): Promise<void> | undefined {
    const started: Promise<void>[] = [];
    const pending = this.#checkAgain([...this.#pending.values()].filter(item => item.rulesRead === undefined), once);
    if (pending !== undefined) started.push(pending);
    const recovered = this.#recoverDropped();
    if (recovered !== undefined) started.push(recovered);
    if (started.length === 0) return undefined;
    return started.length === 1 ? started[0] : Promise.all(started).then(() => undefined);
  }

  /**
   * Each file whose steer the runtime dropped or discarded before the agent had it, as a change this session did not
   * write moved the file to a newer revision, is checked again from that steer's base at the file's revision now: its
   * lines steer at the next event that can carry them, not at a write of the file that may never come. One that no
   * longer holds the text the session wrote waits for it (`missed`). A write of the file asks for itself (`note`).
   */
  #recoverDropped(): Promise<void> | undefined {
    const due: Pending[] = [];
    for (const [path, sent] of [...this.#sent]) {
      const now = this.#dropped(path, sent.file.revision);
      if (now === undefined || now <= sent.file.revision) continue;
      this.#sent.delete(path);
      this.#bases.set(path, sent.report);
      this.#latest.set(path, now);
      due.push({ file: { ...sent.file, revision: now }, run: sent.run, rulesRead: undefined });
    }
    return this.#checkAgain(due, false);
  }

  #checkAgain(due: readonly Pending[], once: boolean): Promise<void> | undefined {
    const started: Promise<void>[] = [];
    for (const [run, pending] of Map.groupBy(due, item => item.run)) {
      const ran = this.#tryAgain(pending.map(item => item.file), "waited", run, once);
      if (ran !== undefined) started.push(ran);
    }
    if (started.length === 0) return undefined;
    return started.length === 1 ? started[0] : Promise.all(started).then(() => undefined);
  }

  close(): void {
    for (const pending of this.#pending.values()) pending.cancel?.();
    this.#latest.clear();
    this.#bases.clear();
    this.#pending.clear();
    this.#sent.clear();
    this.#recovering.clear();
  }
}

/**
 * The record the checkout's resident checks and its runs after edits share, asking `target` of their lane's drops. A
 * file another program changed since its edit is checked again on the text on disk, for the session's lines it still
 * holds, as the file-local checks do.
 */
export function checkoutOwedEdits(root: string, target: SteerTarget): OwedEdits {
  return new OwedEdits(root, (path, revision) => steerDropped(target, path, revision, CHECKOUT_LANE), true);
}

export class RerailEditRuns implements RrRunOwner {
  readonly #host: RerailEditRunsHost;
  readonly #gathered = new Map<string, Gathered>();
  readonly owed: OwedEdits;
  #flight: Flight | undefined;
  #closed = false;

  constructor(host: RerailEditRunsHost) {
    this.#host = host;
    this.owed = checkoutOwedEdits(host.workspaceRoot, host.steerTarget);
  }

  readonly #retry = (files: Gathered[]): Promise<void> => {
    for (const file of files) this.#gathered.set(fileKey(file), file);
    if (!this.#closed) this.#host.queue.rejoin(this);
    return Promise.resolve();
  };

  /** Whether one of the checkout's `.rerail` rules takes a write of `path` (relative to the checkout). */
  takes(path: string): boolean {
    return this.#host.rules().some(rule => takes(rule, path));
  }

  /**
   * Gathers the files of `edits` some rule takes for the next run and asks the queue for one; returns at once. A file
   * already waiting keeps the preimage of its older edit, so the run reports every line written since its last run.
   */
  gather(edits: readonly CodeRuleEdit[], revision: number, scope: AuditScope, mode: AuditMode): void {
    if (this.#closed) return;
    const taken = edits.filter(edit => this.takes(edit.path));
    for (const edit of taken) this.#gathered.set(checkKey(edit.path, mode), this.owed.note({ edit, base: edit, revision, scope, mode }));
    if (taken.length > 0) this.#host.queue.want(this);
  }

  /**
   * Takes `files` an edit check could not report (`rr-edit-checks.ts`) for the next run, each behind any newer edit of
   * it gathered here and keeping the older preimage, and asks the queue for one; returns at once.
   */
  fallBack(files: readonly Gathered[]): void {
    if (this.#closed || files.length === 0) return;
    for (const file of files) this.#gathered.set(fileKey(file), file);
    this.#host.queue.want(this);
  }

  /** The session took `edits`, a tie's change, as its own at `revision`: its record holds that check's steer (`OwedEdits.adopt`). */
  adopt(edits: readonly CodeRuleEdit[], revision: number, scope: AuditScope, mode: AuditMode): void {
    for (const edit of edits.filter(edit => this.takes(edit.path))) this.owed.adopt({ edit, base: edit, revision, scope, mode }, this.#retry);
  }

  /**
   * After the checkout's rules were read again: where the rules that take a running run's files changed (one of them
   * changed or left, or another now takes them), that run is left (killed when no other session is in it) and its
   * files wait for the next run, with the new rules. A change to rules the run does not carry leaves it running. Files
   * no run took because a rule that takes them had changed are gathered again (`OwedEdits.rulesChanged`).
   */
  rulesChanged(): void {
    if (this.#closed) return;
    this.owed.rulesChanged(this.#host.catalogRevision());
    const flight = this.#flight;
    if (flight === undefined) return;
    if (rulesKey(this.#takenBy(flight.files)) === rulesKey(flight.taken)) return;
    flight.requeued = true;
    for (const file of this.owed.current(flight.files)) this.#gathered.set(fileKey(file), file);
    this.#host.queue.leave(this);
    this.#host.queue.want(this);
    // Its files had their quiet period: the run with the new rules starts without another.
    this.#host.queue.flush();
  }

  /** The agent's turn ended: a run waiting for quiet starts now. */
  turnEnded(): void {
    this.owed.turnEnded();
    this.#host.queue.flush();
  }

  /** The session ends: nothing more runs for it, and a run it is in is left, its audit interrupted. */
  close(): void {
    this.#closed = true;
    this.owed.close();
    this.#gathered.clear();
    this.#host.queue.leave(this);
  }

  /** A missed turn has no later callback. Record it now and ask for a new turn. */
  missed(waited: RrWaited): void {
    if (this.#closed) return;
    const files = this.owed.current([...this.#gathered.values()]);
    this.#gathered.clear();
    this.#claim(files, waited);
  }

  claim(): RrClaim | undefined {
    if (this.#closed) return undefined;
    if (checkoutRemoved(this.#host.workspaceRoot)) return this.#removed();
    return this.#claim(this.#takeAsWritten());
  }

  /** Take responsibility before looking up rules. A failed lookup has paths but no rule revisions. */
  #claim(files: readonly Gathered[], waited?: RrWaited): RrClaim | undefined {
    if (files.length === 0) return undefined;
    let audit: { auditId: string | undefined } | undefined;
    const attempt = new OwedAttempt(this.owed, files, {
      finish: result => this.#finish(audit ?? { auditId: this.#startAudit(files, []) }, result),
      retry: this.#retry,
    });
    return attempt.guard(() => {
      const taken = this.#takenBy(files);
      if (taken.length === 0) {
        attempt.disabled();
        return undefined;
      }
      audit = { auditId: this.#startAudit(files, taken) };
      if (waited !== undefined) {
        attempt.unrun(rrStoppedFailures(waited, taken), waited.status);
        return undefined;
      }
      return this.#prepare(files, taken, attempt);
    });
  }

  #prepare(files: readonly Gathered[], taken: readonly RerailRuleEntry[], attempt: OwedAttempt): RrClaim | undefined {
    const { rules, failures } = unchangedRules(taken);
    const flight: Flight = { files, taken, rules, changed: failures, attempt, requeued: false };
    if (this.owed.holds(flight)) {
      attempt.awaitRules(this.#host.catalogRevision(), { status: "failed", violations: [], failures });
      return undefined;
    }
    const policies = rrRunPolicies(rules);
    const options = rrRunOptions(rules);
    this.#flight = flight;
    return { policies, options, settle: outcome => this.#settle(flight, outcome) };
  }

  /** The checkout's rules now that take one of `files`. */
  #takenBy(files: readonly Gathered[]): RerailRuleEntry[] {
    return this.#host.rules().filter(rule => files.some(file => takes(rule, file.edit.path)));
  }

  /**
   * The gathered files whose file on disk holds the text their edit wrote ({@link asWritten}), taken for a run; one
   * another writer changed since is owed until the turn's end (`#asWritten`).
   */
  #takeAsWritten(): Gathered[] {
    const current = this.owed.current([...this.#gathered.values()]);
    this.#gathered.clear();
    return this.#asWritten(current);
  }

  /**
   * The checkout was removed before the run's turn came (a finished agent's worktree): nothing is left there to run,
   * so no child starts, the gathered files are dropped, and their audit ends `interrupted`, saying the checkout was
   * removed.
   */
  #removed(): undefined {
    const files = this.owed.current([...this.#gathered.values()]);
    this.#gathered.clear();
    const taken = this.#takenBy(files);
    if (taken.length > 0) this.#finish({ auditId: this.#startAudit(files, taken) }, removedCheckoutResult(this.#host.workspaceRoot));
    return undefined;
  }

  /**
   * Of `current`, the files whose file on disk holds the text their edit wrote. Each other one is owed until this
   * session's next write of it or the turn's end, which checks the session's lines the file still holds (`OwedEdits`).
   */
  #asWritten(current: readonly Gathered[]): Gathered[] {
    const files = current.filter(file => asWritten(this.#host.workspaceRoot, file));
    this.owed.deferUnwritten(current.filter(file => !files.includes(file)), this.#retry);
    return files;
  }

  /**
   * Records how `flight`'s run ended and steers its findings. A file another writer changed while it ran is owed until
   * the turn's end and reports nothing from this run: its findings' positions are in the other writer's text. A run
   * that gave no findings in a checkout removed meanwhile ends `interrupted`, its files dropped.
   */
  #settle(flight: Flight, outcome: RrRunEnd): void {
    if (this.#flight === flight) this.#flight = undefined;
    if (leftRun(outcome)) return this.#left(flight);
    if (outcome.status === "completed") return this.#report(flight, outcome);
    if (checkoutRemoved(this.#host.workspaceRoot)) return flight.attempt.terminal(removedCheckoutResult(this.#host.workspaceRoot), true);
    this.#unrun(flight, outcome);
  }

  #left(flight: Flight): void {
    const retry = !flight.requeued && flight.attempt.current().length > 0;
    flight.attempt.interrupted(this.#closed || retry ? "interrupted" : "superseded", retry && !this.#closed);
  }

  /** A run that gave no findings records why; one that waited or failed is checked again, a budget kill is final. */
  #unrun(flight: Flight, outcome: Exclude<RrStopped, { status: "unrun" }>): void {
    const failures = [...flight.changed, ...rrStoppedFailures(outcome, flight.rules)];
    flight.attempt.unrun(failures, outcome.status === "killed" ? "stop" : outcome.status);
  }

  #report(flight: Flight, outcome: Extract<RrRunOutcome, { status: "completed" }>): void {
    const current = flight.attempt.current();
    if (current.length === 0) return flight.attempt.terminal({ status: "superseded" });
    const files = this.#asWritten(current);
    const nested = this.#host.nestedCheckouts();
    const found = rrViolations(outcome.findings, flight.rules, path => !insideAny(nested, path));
    const report = this.owed.checkoutReport(files, found);
    const filePaths = new Set(files.map(file => file.edit.path));
    const failures = [
      ...flight.changed,
      ...rrRunFailures(outcome.failures, flight.rules),
      ...rrSourceGapFailures(outcome.sourceGaps, path => filePaths.has(path)),
    ];
    flight.attempt.complete(
      { status: failures.some(item => !isCoverageGap(item) && !isSourceGap(item)) ? "failed" : "completed", violations: report.violations, failures },
      { forget: files.filter(file => !report.steering.includes(file)) },
    );
    if (!this.#closed && report.steering.length > 0) void this.owed.steerCheckout(this.#host.steerTarget, flight.rules, report, this.#retry);
  }

  /** The audit of a flight, started as it claims its files: the rules it carries and the files it was run for. */
  #startAudit(files: readonly Gathered[], rules: readonly RerailRuleEntry[]): string | undefined {
    const last = files.at(-1)!;
    return this.#record(() => this.#host.audits.start({
      sessionId: this.#host.sessionId,
      workspaceRoot: this.#host.workspaceRoot,
      scope: last.scope,
      mode: files.some(file => file.mode === "steer") ? "steer" : "log",
      revision: newest(files),
      catalogRevision: this.#host.catalogRevision(),
      ruleRevisions: rules.map(rule => ({ ruleId: rule.id, revision: rule.provenance.revision })),
      paths: [...new Set(files.map(file => file.edit.path))],
      ruleProvenance: rules.map(rule => rule.provenance),
    }));
  }

  #finish(flight: { auditId: string | undefined }, result: AuditResult): void {
    if (flight.auditId !== undefined) this.#record(() => this.#host.audits.finish(flight.auditId!, result));
  }

  /** Records through the audit store; a store that fails (closed with the daemon) costs the record, never the session. */
  #record<T>(operation: () => T): T | undefined {
    try {
      return operation();
    } catch (error) {
      process.stderr.write(`rerail: a .rerail run was not recorded: ${error instanceof Error ? error.message : String(error)}\n`);
      return undefined;
    }
  }
}

/** What identifies a set of rules for a run: each rule's files, content, placement and option values. */
function rulesKey(rules: readonly RerailRuleEntry[]): string {
  return JSON.stringify(rules.map(rule => [rule.id, rrRunPolicies([rule]), rule.provenance.payloadHash, rule.placement, stableJsonText(rule.config) ?? ""]));
}
