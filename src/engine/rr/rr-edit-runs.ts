/**
 * A session's `.rerail` runs after its edits in one checkout, where the checkout's resident session cannot check them
 * at the edit (`rr-edit-checks.ts`, decision 0727): it was lost, or a file's text on disk is not its edit's. Such a
 * write is gathered; the checkout's queue (`rr-run-queue.ts`) runs the rules that take the gathered files over the
 * whole checkout, on the files on disk, one run at a time. The edit's own check never waits for it: its findings are
 * recorded as an audit of their own and steer at the session's next boundary, as a late steer does.
 *
 * A finding's position is read in the file on disk, while the lines an edit wrote are measured in the text it wrote.
 * So a file whose findings are kept by those lines runs only while the file on disk still holds that text, checked
 * when the run's turn comes and again once it has ended; a file another writer changed meanwhile waits for this
 * session's next write of it. A checkout removed by the turn, or while its run ran (`rr-removed-checkout.ts`), runs
 * nothing more: its files are dropped.
 */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { type AuditFailure, type AuditMode, type AuditOwner, type AuditRecorder, type AuditResult, type AuditScope, isCoverageGap } from "../audit/audit.js";
import type { CodeRuleEdit, CodeRuleViolation } from "../code-rule/code-rule.js";
import type { RerailRuleEntry } from "../code-rule/code-rule-dsl-catalog.js";
import { editViolations, reportsWholeFile, type ReportBase } from "../code-rule/edit-findings/generated-lines.js";
import { steerByRevision, steerDropped, steerSourceOf, type SteerTarget } from "../code-rule/edit-findings/steer-publication.js";
import { steers } from "../catalog/rule-mode.js";
import type { RrClaim, RrRunOwner, RrRunQueue, RrRunTiming } from "./rr-run-queue.js";
import { rrRunOptions, rrRunPolicies, type RrRunOutcome } from "./rr-runner.js";
import { leftRun, type RrRunEnd, type RrWaited } from "./rr-run-slots.js";
import { insideAny, takes } from "./rr-rule-scope.js";
import { unchangedRules } from "./rr-rule-files.js";
import { checkoutRemoved, removedCheckoutResult } from "./rr-removed-checkout.js";
import { rrRunFailures, type RrStopped, rrStoppedFailures, rrViolations } from "./rr-violations.js";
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
  readonly auditId: string | undefined;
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
 */
export function asWritten(root: string, file: Gathered): boolean {
  if (reportsWholeFile(reportScope(file), file.edit, file.base)) return true;
  try {
    return readFileSync(resolve(root, file.edit.path), "utf8") === file.edit.generatedText;
  } catch {
    return false;
  }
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

/** A session's newest write owns all its unreported lines, even across a handoff to a run after edits.
 * File-local and cross-file rules report independently, as do session and repository audits. */
export class OwedEdits {
  readonly #latest = new Map<string, number>();
  readonly #bases = new Map<string, ReportBase>();
  readonly #recovering = new WeakSet<Gathered>();
  /** Files a reading of the rules released from a hold: their next check runs the rules unchanged by then (`holds`). */
  readonly #released = new WeakSet<Gathered>();
  readonly #pending = new Map<string, Pending>();
  /**
   * Per file, its last steer the runtime queued: the file as checked, the base of the lines it reported, and what checks
   * it again, until a write of the file or an event finds whether the runtime dropped it (`note`, `#recoverDropped`).
   */
  readonly #sent = new Map<string, { file: Gathered; base: ReportBase; run: Retry }>();
  readonly #root: string;
  readonly #dropped: (path: string, revision: number) => number | undefined;

  /**
   * `dropped` says where this record's steer of a file at a revision or later was dropped before reaching the agent: the
   * revision the session holds the file at now (`steerDropped`); undefined where it was not.
   */
  constructor(root: string, dropped: (path: string, revision: number) => number | undefined = () => undefined) {
    this.#root = root;
    this.#dropped = dropped;
  }

  /** A new write takes over the file. The native evaluator keeps the preimage across supersessions and ties. */
  supersede(path: string): void {
    this.#pending.get(path)?.cancel?.();
    this.#pending.delete(path);
    this.#sent.delete(path);
    this.#latest.delete(path);
    this.#bases.delete(path);
  }

  /** Wait for the next event rather than retry inside the failing evaluator's own pump. */
  defer(file: Gathered, run: Retry, cancel: () => void): void {
    this.supersede(file.edit.path);
    this.#pending.set(file.edit.path, { file: this.note(file), run, rulesRead: undefined, cancel });
  }

  note(file: Gathered, owner: AuditOwner = "session"): Gathered {
    const path = file.edit.path;
    this.#latest.set(path, file.revision);
    this.#pending.delete(path);
    if (owner !== "session") return file;
    const sent = this.#sent.get(path);
    this.#sent.delete(path);
    const base = this.#bases.get(path) ?? (sent !== undefined && this.#dropped(path, sent.file.revision) !== undefined ? sent.base : file.base);
    this.#bases.set(path, base);
    return { ...file, base };
  }

  /**
   * `files` steered and their steer was queued: each still current keeps its base aside, with `run` that checks it
   * again, for `note`'s and `#recoverDropped`'s question.
   */
  sent(files: readonly Gathered[], queued: ReadonlySet<string>, run: Retry): void {
    for (const file of this.current(files)) {
      const base = this.#bases.get(file.edit.path);
      if (!queued.has(file.edit.path) || base === undefined) continue;
      this.#sent.set(file.edit.path, { file, base, run });
      this.#bases.delete(file.edit.path);
    }
  }

  current(files: readonly Gathered[]): Gathered[] {
    return files.filter(file => this.#latest.get(file.edit.path) === file.revision);
  }

  forget(files: readonly Gathered[]): void {
    for (const file of files) this.#bases.delete(file.edit.path);
  }

  /**
   * How a check that gave no findings ends: `superseded` once a newer write owns every file, else `completed` when each
   * failure is a coverage gap (a wait or a budget kill, decision 0781 section 5), else `failed`.
   */
  unrun(files: readonly Gathered[], failures: AuditFailure[]): AuditResult {
    const status = this.current(files).length === 0 ? "superseded" : failures.every(isCoverageGap) ? "completed" : "failed";
    return { status, violations: [], failures };
  }

  /** A fresh worker can recover a failed check. If it fails too, wait for turn end rather than starting
   * workers in a loop. A queue wait consumed no worker. Neither retry extends the first attempt's promise.
   * A budget kill never comes here: the same run at the same budget ends the same way (decisions 0781, 0796). */
  missed(files: readonly Gathered[], reason: "waited" | "failed", run: Retry): void {
    const ready: Gathered[] = [];
    for (const file of this.current(files)) {
      if ((reason !== "waited" && this.#recovering.has(file)) || !asWritten(this.#root, file)) {
        this.#pending.set(file.edit.path, { ...this.#pending.get(file.edit.path), file, run, rulesRead: undefined });
      } else {
        this.#recovering.add(file);
        this.#pending.delete(file.edit.path);
        ready.push(file);
      }
    }
    if (ready.length > 0) void run(ready).catch((error: unknown) => {
      process.stderr.write(`rerail: a .rerail edit retry failed: ${String(error)}\n`);
    });
  }

  /**
   * Whether `check` waits for the catalog's next reading of the rules rather than run: when no rule runs, or when some
   * rule changed since the catalog read it, so that the changed rule checks the edit too once read again. Files a
   * reading released already run the rules unchanged by then: that reading did not take the change (a rule file edited
   * by hand under created-rules is read again only at the daemon's start or a change to the rule), so a longer wait
   * gains nothing.
   */
  holds({ files, rules, changed }: RulesOfCheck): boolean {
    return rules.length === 0 || (changed.length > 0 && !files.every(file => this.#released.has(file)));
  }

  /** `files`, whose check `holds` kept from running while the catalog's reading of the rules was `version`. */
  awaitRules(files: readonly Gathered[], version: string, run: Retry): void {
    for (const file of this.current(files)) this.#pending.set(file.edit.path, { file, run, rulesRead: version });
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
    this.#checkAgain(due);
    this.#recoverDropped();
  }

  turnEnded(): void {
    this.#checkAgain([...this.#pending.values()].filter(item => item.rulesRead === undefined));
    this.#recoverDropped();
  }

  /**
   * Each file whose queued steer the runtime dropped before the agent had it, as a change this session did not write
   * moved the file to a newer revision, is checked again from that steer's base at the file's revision now: its lines
   * steer at the next event that can carry them, not at a write of the file that may never come. One that no longer
   * holds the text the session wrote waits for it (`missed`). A write of the file asks for itself (`note`).
   */
  #recoverDropped(): void {
    const due: Pending[] = [];
    for (const [path, sent] of [...this.#sent]) {
      const now = this.#dropped(path, sent.file.revision);
      if (now === undefined || now <= sent.file.revision) continue;
      this.#sent.delete(path);
      this.#bases.set(path, sent.base);
      this.#latest.set(path, now);
      due.push({ file: { ...sent.file, base: sent.base, revision: now }, run: sent.run, rulesRead: undefined });
    }
    this.#checkAgain(due);
  }

  #checkAgain(due: readonly Pending[]): void {
    for (const [run, pending] of Map.groupBy(due, item => item.run))
      this.missed(pending.map(item => item.file), "waited", run);
  }

  close(): void {
    for (const pending of this.#pending.values()) pending.cancel?.();
    this.#latest.clear();
    this.#bases.clear();
    this.#pending.clear();
    this.#sent.clear();
  }
}

/** The record the checkout's resident checks and its runs after edits share, asking `target` of their lane's drops. */
export function checkoutOwedEdits(root: string, target: SteerTarget): OwedEdits {
  return new OwedEdits(root, (path, revision) => steerDropped(target, path, revision, CHECKOUT_LANE));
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

  readonly #retry = async (files: Gathered[]): Promise<void> => {
    for (const file of files) this.#gathered.set(file.edit.path, file);
    // The queue clears its waiting owners after notifying them of a missed turn.
    await Promise.resolve();
    if (!this.#closed) this.#host.queue.want(this);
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
    for (const edit of taken) this.#gathered.set(edit.path, this.owed.note({ edit, base: edit, revision, scope, mode }));
    if (taken.length > 0) this.#host.queue.want(this);
  }

  /**
   * Takes `files` an edit check could not report (`rr-edit-checks.ts`) for the next run, each behind any newer edit of
   * it gathered here and keeping the older preimage, and asks the queue for one; returns at once.
   */
  fallBack(files: readonly Gathered[]): void {
    if (this.#closed || files.length === 0) return;
    for (const file of files) this.#gathered.set(file.edit.path, file);
    this.#host.queue.want(this);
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
    for (const file of this.owed.current(flight.files)) this.#gathered.set(file.edit.path, file);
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

  /** Record the missed turn now. The next claim checks the gathered files and rules again. */
  missed(waited: RrWaited): void {
    const files = this.owed.current([...this.#gathered.values()]);
    this.#gathered.clear();
    const taken = this.#takenBy(files);
    if (this.#closed || taken.length === 0) return;
    this.#finish({ auditId: this.#startAudit(files, taken) }, this.owed.unrun(files, rrStoppedFailures(waited, taken)));
    this.owed.missed(files, waited.status, this.#retry);
  }

  /**
   * The files gathered by now, handed to a run as its turn comes, with the rules that take them: a rule whose file
   * changed since the catalog read it is left out, with a failure, so the child never reads text the catalog did not read.
   * Where a rule was left out, no run starts and the files wait for the catalog's next reading of the rules, so that
   * rule runs on them too (`OwedEdits.holds`). None where the checkout was removed by then (`#removed`).
   */
  claim(): RrClaim | undefined {
    if (this.#closed) return undefined;
    if (checkoutRemoved(this.#host.workspaceRoot)) return this.#removed();
    const files = this.#takeAsWritten();
    const taken = this.#takenBy(files);
    if (taken.length === 0) return undefined;
    const { rules, failures } = unchangedRules(taken);
    const flight: Flight = { files, taken, rules, changed: failures, auditId: this.#startAudit(files, taken), requeued: false };
    if (this.owed.holds(flight)) {
      this.#finish(flight, { status: "failed", violations: [], failures });
      this.owed.awaitRules(files, this.#host.catalogRevision(), this.#retry);
      return undefined;
    }
    this.#flight = flight;
    return { policies: rrRunPolicies(rules), options: rrRunOptions(rules), settle: outcome => this.#settle(flight, outcome) };
  }

  /** The checkout's rules now that take one of `files`. */
  #takenBy(files: readonly Gathered[]): RerailRuleEntry[] {
    return this.#host.rules().filter(rule => files.some(file => takes(rule, file.edit.path)));
  }

  /**
   * The gathered files whose file on disk holds the text their edit wrote ({@link asWritten}), taken for a run; one
   * another writer changed since stays gathered until this session writes it again.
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

  #asWritten(current: readonly Gathered[]): Gathered[] {
    const files = current.filter(file => asWritten(this.#host.workspaceRoot, file));
    for (const file of current) if (!files.includes(file)) this.#gathered.set(file.edit.path, file);
    return files;
  }

  /**
   * Records how `flight`'s run ended and steers its findings. A file another writer changed while it ran goes back to
   * wait and reports nothing from this run: its findings' positions are in the other writer's text. A run that gave no
   * findings in a checkout removed meanwhile ends `interrupted`, its files dropped.
   */
  #settle(flight: Flight, outcome: RrRunEnd): void {
    if (this.#flight === flight) this.#flight = undefined;
    if (leftRun(outcome)) {
      this.#finish(flight, { status: flight.requeued ? "superseded" : "interrupted" });
      return;
    }
    if (outcome.status === "completed") return this.#report(flight, outcome);
    if (checkoutRemoved(this.#host.workspaceRoot)) return this.#finish(flight, removedCheckoutResult(this.#host.workspaceRoot));
    this.#unrun(flight, outcome);
  }

  /** A run that gave no findings records why; one that waited or failed is checked again, a budget kill is final. */
  #unrun(flight: Flight, outcome: Exclude<RrStopped, { status: "unrun" }>): void {
    this.#finish(flight, this.owed.unrun(flight.files, [...flight.changed, ...rrStoppedFailures(outcome, flight.rules)]));
    if (outcome.status !== "killed") this.owed.missed(flight.files, outcome.status, this.#retry);
  }

  #report(flight: Flight, outcome: Extract<RrRunOutcome, { status: "completed" }>): void {
    const current = this.owed.current(flight.files);
    if (current.length === 0) return this.#finish(flight, { status: "superseded" });
    const files = this.#asWritten(current);
    const nested = this.#host.nestedCheckouts();
    const found = rrViolations(outcome.findings, flight.rules, path => !insideAny(nested, path));
    const violations = files.flatMap(file => editViolations(reportScope(file), file.edit, found, file.base));
    const steering = steeringFiles(files, violations);
    this.owed.forget(files.filter(file => !steering.includes(file)));
    const failures = [...flight.changed, ...rrRunFailures(outcome.failures, flight.rules)];
    this.#finish(flight, { status: failures.length > 0 ? "failed" : "completed", violations, failures });
    if (!this.#closed && steering.length > 0) void this.#steer(flight, steering, violations);
  }

  /** The steering findings of `steering`, one background steer per revision; a queued one's base is set aside. */
  async #steer(flight: Flight, steering: readonly Gathered[], violations: readonly CodeRuleViolation[]): Promise<void> {
    const sourceOf = steerSourceOf(flight.rules.map(rule => rule.provenance));
    this.owed.sent(steering, await steerByRevision(this.#host.steerTarget, steering, violations, { sourceOf, lane: CHECKOUT_LANE }), this.#retry);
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
      paths: files.map(file => file.edit.path),
      ruleProvenance: rules.map(rule => rule.provenance),
    }));
  }

  #finish(flight: Pick<Flight, "auditId">, result: AuditResult): void {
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
