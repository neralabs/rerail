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
import { type AuditFailure, type AuditMode, type AuditRecorder, type AuditResult, type AuditScope, isCoverageGap } from "../audit/audit.js";
import { steers } from "../catalog/rule-mode.js";
import type { CodeRuleEdit, CodeRuleViolation } from "../code-rule/code-rule.js";
import type { RerailRuleEntry } from "../code-rule/code-rule-dsl-catalog.js";
import { editViolations, reportsWholeFile, type ReportBase } from "../code-rule/edit-findings/generated-lines.js";
import { deliverSteer, steerSourceOf, type SteerTarget } from "../code-rule/edit-findings/steer-publication.js";
import { RerailOwedChecks } from "./rr-owed-checks.js";
import type { RrClaim, RrRunOwner, RrRunQueue, RrRunTiming } from "./rr-run-queue.js";
import { rrRunOptions, rrRunPolicies, type RrRunOutcome } from "./rr-runner.js";
import { leftRun, type RrRunEnd, type RrWaited } from "./rr-run-slots.js";
import { insideAny, takes } from "./rr-rule-scope.js";
import { unchangedRules } from "./rr-rule-files.js";
import { checkoutRemoved, removedCheckoutResult } from "./rr-removed-checkout.js";
import { rrRunFailures, rrStoppedFailures, rrViolations } from "./rr-violations.js";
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
  /** Shared owner of unrun/owed checks for this checkout session; defaults to a lane-local instance in standalone tests. */
  readonly owed?: RerailOwedChecks | undefined;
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

export class RerailEditRuns implements RrRunOwner {
  readonly #host: RerailEditRunsHost;
  readonly #owed: RerailOwedChecks;
  readonly #ownsOwed: boolean;
  readonly #gathered = new Map<string, Gathered>();
  readonly #newest = new Map<string, number>();
  /** Per file, the oldest unreported preimage kept across discarded or dropped steers in ai-output scope. */
  readonly #bases = new Map<string, { base: ReportBase; published: boolean }>();
  #flight: Flight | undefined;
  #closed = false;

  constructor(host: RerailEditRunsHost) {
    this.#host = host;
    this.#ownsOwed = host.owed === undefined;
    this.#owed = host.owed ?? new RerailOwedChecks(host.workspaceRoot);
    this.#owed.register("fallback", {
      isCurrent: file =>
        (this.#newest.get(file.edit.path) ?? file.revision) === file.revision
        && !this.#gathered.has(file.edit.path)
        && !(this.#flight?.files.some(active => active.edit.path === file.edit.path && active.revision >= file.revision) ?? false),
      canRecheckNow: () => !this.#closed && (this.#host.queue.turnFree ?? true),
      mayRetryLater: () => !this.#closed,
      quickAtTurnEnd: () => false,
      clearBase: path => {
        this.#bases.delete(path);
      },
      recheck: files => {
        this.fallBack(files);
        this.#host.queue.flush();
        return Promise.resolve();
      },
    });
  }

  /** Whether one of the checkout's `.rerail` rules takes a write of `path` (relative to the checkout). */
  takes(path: string): boolean {
    return this.#host.rules().some(rule => takes(rule, path));
  }

  /**
   * Gathers the files of `edits` some rule takes for the next run and asks the queue for one; returns at once. A file
   * already waiting keeps the preimage of its older edit, so the run reports every line written since its last run.
   */
  gather(edits: readonly CodeRuleEdit[], revision: number, scope: AuditScope, mode: AuditMode, droppedPaths?: ReadonlySet<string>): void {
    if (this.#closed) return;
    const taken = edits.filter(edit => this.takes(edit.path));
    for (const edit of taken) {
      const waiting = this.#gathered.get(edit.path);
      const dropped = droppedPaths !== undefined
        ? droppedPaths.has(edit.path)
        : (this.#host.steerTarget.delivery.undelivered?.(this.#host.sessionId, this.#host.steerTarget.presentPath(edit.path)) ?? false);
      const outstanding = this.#bases.get(edit.path);
      const base = waiting?.base ?? (outstanding !== undefined && (!outstanding.published || dropped) ? outstanding.base : edit);
      this.#bases.set(edit.path, { base, published: false });
      this.#newest.set(edit.path, Math.max(this.#newest.get(edit.path) ?? -1, revision));
      this.#owed.settled("fallback", edit.path, "session", revision - 1);
      this.#gathered.set(edit.path, { edit, base, revision, scope, mode });
    }
    if (taken.length > 0) this.#host.queue.want(this);
  }

  /**
   * Takes `files` an edit check could not report (`rr-edit-checks.ts`) for the next run, each behind any newer edit of
   * it gathered here and keeping the older preimage, and asks the queue for one; returns at once.
   */
  fallBack(files: readonly Gathered[], droppedPaths?: ReadonlySet<string>): void {
    if (this.#closed || files.length === 0) return;
    for (const file of files) {
      const dropped = droppedPaths?.has(file.edit.path) ?? false;
      const outstanding = this.#bases.get(file.edit.path);
      const base = outstanding !== undefined && (!outstanding.published || dropped) ? outstanding.base : file.base;
      this.#bases.set(file.edit.path, { base, published: false });
      this.#newest.set(file.edit.path, Math.max(this.#newest.get(file.edit.path) ?? -1, file.revision));
      this.#owed.settled("fallback", file.edit.path, "session", file.revision - 1);
      this.#regather({ ...file, base });
    }
    this.#host.queue.want(this);
  }

  /**
   * After the checkout's rules were read again: where the rules that take a running run's files changed (one of them
   * changed or left, or another now takes them), that run is left (killed when no other session is in it) and its
   * files wait for the next run, with the new rules. A change to rules the run does not carry leaves it running.
   */
  rulesChanged(): void {
    const flight = this.#flight;
    if (flight === undefined || this.#closed) return;
    if (rulesKey(this.#takenBy(flight.files)) === rulesKey(flight.taken)) return;
    flight.requeued = true;
    for (const file of flight.files) this.#regather(file);
    this.#host.queue.leave(this);
    this.#host.queue.want(this);
    // Its files had their quiet period: the run with the new rules starts without another.
    this.#host.queue.flush();
  }

  /** The agent's turn ended: a run waiting for quiet starts now. */
  turnEnded(): void {
    this.#host.queue.flush();
  }

  /** The session ends: nothing more runs for it, and a run it is in is left, its audit interrupted. */
  close(): void {
    this.#closed = true;
    if (this.#ownsOwed) this.#owed.close();
    this.#gathered.clear();
    this.#bases.clear();
    this.#host.queue.leave(this);
  }

  /**
   * The run this session waited for did not start within its wait: record the failed wait audit (never completed) and
   * report the gathered files to the owed-checks owner so they retry once the slot opens without another write.
   */
  missed(waited: RrWaited): void {
    const files = [...this.#gathered.values()];
    this.#gathered.clear();
    const taken = this.#takenBy(files);
    if (this.#closed || taken.length === 0) return;
    this.#finish({ auditId: this.#startAudit(files, taken) }, { status: "failed", violations: [], failures: rrStoppedFailures(waited, taken) });
    this.#owed.owe("fallback", files, "session", "waited");
  }

  /**
   * The files gathered by now, handed to a run as its turn comes, with the rules that take them: a rule whose file
   * changed since the catalog read it is left out, with a failure, so the child never reads text the catalog did not read.
   * None where the checkout was removed by then (`#removed`).
   */
  claim(): RrClaim | undefined {
    if (this.#closed) return undefined;
    if (checkoutRemoved(this.#host.workspaceRoot)) return this.#removed();
    const files = this.#takeAsWritten();
    const taken = this.#takenBy(files);
    if (taken.length === 0) return undefined;
    const { rules, failures } = unchangedRules(taken);
    const flight: Flight = { files, taken, rules, changed: failures, auditId: this.#startAudit(files, taken), requeued: false };
    if (rules.length === 0) {
      this.#finish(flight, { status: "failed", violations: [], failures });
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
    const ready = [...this.#gathered.values()].filter(file => asWritten(this.#host.workspaceRoot, file));
    for (const file of ready) this.#gathered.delete(file.edit.path);
    return ready;
  }

  /**
   * The checkout was removed before the run's turn came (a finished agent's worktree): nothing is left there to run,
   * so no child starts, the gathered files are dropped, and their audit ends `interrupted`, saying the checkout was
   * removed.
   */
  #removed(): undefined {
    const files = [...this.#gathered.values()];
    this.#gathered.clear();
    for (const file of files) {
      this.#bases.delete(file.edit.path);
      this.#owed.settled("fallback", file.edit.path, "session", Number.POSITIVE_INFINITY);
    }
    const taken = this.#takenBy(files);
    if (taken.length > 0) this.#finish({ auditId: this.#startAudit(files, taken) }, removedCheckoutResult(this.#host.workspaceRoot));
    return undefined;
  }

  /** A file of a flight that was left goes back to wait, behind any newer edit of it, keeping the older preimage. */
  #regather(file: Gathered): void {
    const newer = this.#gathered.get(file.edit.path);
    this.#gathered.set(file.edit.path, newer === undefined ? file : { ...newer, base: file.base });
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
      if (!flight.requeued && !this.#closed) this.#owed.owe("fallback", flight.files, "session", "aborted");
      return;
    }
    if (outcome.status !== "completed" && checkoutRemoved(this.#host.workspaceRoot)) {
      for (const file of flight.files) {
        this.#bases.delete(file.edit.path);
        this.#owed.settled("fallback", file.edit.path, "session", Number.POSITIVE_INFINITY);
      }
      this.#finish(flight, removedCheckoutResult(this.#host.workspaceRoot));
      return;
    }
    const reported = flight.files.filter(file => asWritten(this.#host.workspaceRoot, file));
    for (const file of flight.files) if (!reported.includes(file)) this.#regather(file);
    const result = this.#results(flight, reported, outcome);
    this.#finish(flight, result);
    if (outcome.status === "completed") {
      for (const file of reported) this.#owed.settled("fallback", file.edit.path, "session", file.revision);
      const steeredPaths = new Set(
        result.violations.filter(violation => violation.path !== undefined && steers(violation.mode)).map(violation => violation.path!),
      );
      for (const file of reported) {
        const hasSteerable = file.mode === "steer" && !file.edit.deleted && steeredPaths.has(file.edit.path);
        if (!hasSteerable && this.#newest.get(file.edit.path) === file.revision && !this.#gathered.has(file.edit.path)) {
          this.#bases.delete(file.edit.path);
        }
      }
      if (!this.#closed) {
        void this.#steer(flight, reported, result.violations).then(steerOutcome => {
          if (this.#closed) return;
          for (const file of reported) {
            const hasSteerable = file.mode === "steer" && !file.edit.deleted && steeredPaths.has(file.edit.path);
            if (hasSteerable && this.#newest.get(file.edit.path) === file.revision && !this.#gathered.has(file.edit.path)) {
              this.#bases.set(file.edit.path, { base: file.base, published: steerOutcome === "queued" });
            }
          }
        });
      }
      return;
    }
    if (!this.#closed) {
      if (outcome.status === "waited") this.#owed.owe("fallback", reported, "session", "waited");
      else if (outcome.status === "failed") this.#owed.owe("fallback", reported, "session", "failed");
    }
  }

  /**
   * The violations each of `files`' edits reports (`editViolations`), and the rules' failures. A run that passed a
   * budget leaves each rule a coverage gap, which fails no audit by itself; a run that did not start within its wait
   * (`waited`) never closes as completed.
   */
  #results(flight: Flight, files: readonly Gathered[], outcome: RrRunOutcome | RrWaited): AuditResult & Pick<Required<AuditResult>, "violations" | "failures"> {
    if (outcome.status !== "completed") {
      const failures = [...flight.changed, ...rrStoppedFailures(outcome, flight.rules)];
      const status = outcome.status === "waited" ? "failed" : failures.every(isCoverageGap) ? "completed" : "failed";
      return { status, violations: [], failures };
    }
    const nested = this.#host.nestedCheckouts();
    const found = rrViolations(outcome.findings, flight.rules, path => !insideAny(nested, path));
    const violations = files.flatMap(file => editViolations(reportScope(file), file.edit, found, file.base));
    const failures = [...flight.changed, ...rrRunFailures(outcome.failures, flight.rules)];
    return { status: failures.length > 0 ? "failed" : "completed", violations, failures };
  }

  /** The steering findings of `files` whose audit steers, as one background steer at their newest revision. */
  async #steer(flight: Flight, files: readonly Gathered[], violations: readonly CodeRuleViolation[]): Promise<"queued" | "discarded" | "none"> {
    const steering = files.filter(file => file.mode === "steer");
    const paths = new Set(steering.map(file => file.edit.path));
    const own = violations.filter(violation => violation.path !== undefined && paths.has(violation.path));
    if (own.length === 0) return "none";
    const sourceOf = steerSourceOf(flight.rules.map(rule => rule.provenance));
    const request = { revision: newest(steering), sourceScope: [...paths], violations: own, trigger: { kind: "edit" } as const, sourceOf, generatedEdit: true };
    return await deliverSteer(this.#host.steerTarget, request).catch((error: unknown): "discarded" => {
      process.stderr.write(`rerail: a .rerail steer was not delivered: ${error instanceof Error ? error.message : String(error)}\n`);
      return "discarded";
    });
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
