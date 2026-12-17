/**
 * The `.rerail` part of a repository or touched-files audit, beside the native evaluation, whose findings and failures
 * join the audit's own record. A repository audit runs the checkout's active `.rerail` rules once, over the whole
 * checkout. A touched-files audit runs its file-local rules (`fileLocal`, decision 0795) over the files it was given
 * alone (`sourcePaths`): their findings in a file depend on that file only, so reading the rest of the checkout would
 * add nothing it reports. Its cross-file rules still run over the whole checkout, since a finding in a given file may
 * rest on any other. Each run has the runner's default deadline (`rr-budgets.ts`), not the edit runs' shorter one: no
 * agent waits for a scan, and a large repository's run takes minutes (the Django rules: 251 s over edx-platform on 16
 * threads). Past a budget, only that run's rules fail.
 */
import type { AuditFailure, RepositoryAuditRuleProvenance } from "../audit/audit.js";
import { folderContains } from "../catalog/repository-model.js";
import type { CodeRuleViolation } from "../code-rule/code-rule.js";
import type { RerailRuleEntry } from "../code-rule/code-rule-dsl-catalog.js";
import { turnWaitMs } from "./rr-budgets.js";
import { rrRunOptions, rrRunPolicies, type RrRun, type RrSourceGap } from "./rr-runner.js";
import { leftRun, PROCESS_SLOTS, type RrRunEnd, type RrRunSlots } from "./rr-run-slots.js";
import { unchangedRules } from "./rr-rule-files.js";
import { insideAny } from "./rr-rule-scope.js";
import { rrRunFailures, rrSourceGapFailures, rrStoppedFailures, rrViolations } from "./rr-violations.js";

/** What an audit's `.rerail` run adds to the audit. */
export interface RrAuditResults {
  readonly violations: CodeRuleViolation[];
  readonly failures: AuditFailure[];
}

/** What an audit's `.rerail` run is of. */
export interface RrAuditRequest {
  readonly root: string;
  /** The checkout's active `.rerail` rules. */
  readonly rules: readonly RerailRuleEntry[];
  /** The files and folders a touched-files audit was given (relative to the checkout); undefined for the whole checkout. */
  readonly paths: readonly string[] | undefined;
  /** Folders of the checkout that are checkouts of their own, audited in their own lanes. */
  readonly nestedCheckouts: readonly string[];
}

/** Whether `rule` is on in some folder of the checkout. */
function isOn(rule: RerailRuleEntry): boolean {
  return rule.placement.some(entry => entry.mode !== null);
}

/** One run of the audit: some of its rules, over the files it reads (`sourcePaths`; undefined: the whole checkout). */
class AuditPart {
  readonly placed: readonly RerailRuleEntry[];
  readonly sourcePaths: readonly string[] | undefined;
  /** Of `placed`, the rules the child runs: those whose files were as the catalog read them when its turn came. */
  rules: readonly RerailRuleEntry[] = [];
  /** A failure for each rule left out because a file of it changed (`rr-rule-files.ts`). */
  changed: readonly AuditFailure[] = [];
  outcome: Promise<RrRunEnd> | undefined;

  constructor(placed: readonly RerailRuleEntry[], sourcePaths: readonly string[] | undefined) {
    this.placed = placed;
    this.sourcePaths = sourcePaths;
  }
}

export class RrAuditRun {
  readonly #request: RrAuditRequest;
  /** The rules on somewhere in the checkout: what the audit carries. */
  readonly #placed: readonly RerailRuleEntry[];
  /** Its runs, each of some of those rules: the file-local ones of a touched-files audit first. */
  readonly #parts: readonly AuditPart[];
  readonly #slots: RrRunSlots;
  readonly #controller = new AbortController();

  constructor(request: RrAuditRequest, slots: RrRunSlots = PROCESS_SLOTS) {
    this.#request = request;
    this.#placed = request.rules.filter(isOn);
    this.#slots = slots;
    const { paths } = request;
    this.#parts = paths === undefined
      ? [new AuditPart(this.#placed, undefined)]
      : [
          new AuditPart(this.#placed.filter(rule => rule.fileLocal === true), paths),
          new AuditPart(this.#placed.filter(rule => rule.fileLocal !== true), undefined),
        ].filter(part => part.placed.length > 0);
  }

  /** Whether the audit carries no `.rerail` rule. */
  get empty(): boolean {
    return this.#placed.length === 0;
  }

  /** The provenance of the rules the audit carries, recorded with it. */
  get provenance(): RepositoryAuditRuleProvenance[] {
    return this.#placed.map(rule => rule.provenance);
  }

  /**
   * Asks for each run's turn, once only; a run's child starts with its rules left to run then, and none starts
   * without. Each waits for its turn no longer than its deadline (`turnWaitMs`, decision 0781).
   */
  start(): void {
    for (const part of this.#parts) {
      part.outcome ??= this.#slots.run({ signal: this.#controller.signal, waitMs: turnWaitMs(), start: () => this.#run(part) })
        .catch((error: unknown): RrRunEnd => ({ status: "failed", message: String(error) }));
    }
  }

  /**
   * `part`'s run, made as its child is about to start: a rule whose file changed since the catalog read it is left
   * out, with a failure, so the child never reads text the catalog did not read. Undefined with no rule left.
   */
  #run(part: AuditPart): RrRun | undefined {
    const { rules, failures } = unchangedRules(part.placed);
    part.rules = rules;
    part.changed = failures;
    if (rules.length === 0) return undefined;
    return {
      root: this.#request.root, policies: rrRunPolicies(rules), options: rrRunOptions(rules), signal: this.#controller.signal,
      ...(part.sourcePaths === undefined ? {} : { sourcePaths: [...part.sourcePaths] }),
    };
  }

  /** Kills the runs: the audit they belong to ended without them. */
  abort(): void {
    this.#controller.abort();
  }

  /**
   * The runs' violations in the audited files and their rules' failures (those left out for a changed file first),
   * once all have ended; a run that did not start within its wait records each rule it would have carried as a
   * coverage gap. Throws for a run stopped because its session closed: it has no results, and its audit ends
   * interrupted, not completed.
   */
  async results(): Promise<RrAuditResults> {
    this.start();
    const outcomes = await Promise.all(this.#parts.map(part => part.outcome!));
    const violations: CodeRuleViolation[] = [];
    const failures: AuditFailure[] = [];
    const sourceGaps = new Map<string, RrSourceGap>();
    for (const [index, part] of this.#parts.entries()) {
      const outcome = outcomes[index]!;
      if (leftRun(outcome)) throw new Error("The .rerail run was stopped: its session closed");
      if (outcome.status === "waited") {
        process.stderr.write(`rerail: .rerail: ${this.#request.root}: an audit's run waited ${Math.round(outcome.waitedMs / 1000)} s behind ${outcome.behind} .rerail runs, its whole wait of ${outcome.waitMs} ms (its deadline): it was not run\n`);
        failures.push(...rrStoppedFailures(outcome, part.placed));
      } else if (outcome.status !== "completed") {
        failures.push(...part.changed, ...rrStoppedFailures(outcome, part.rules));
      } else {
        violations.push(...rrViolations(outcome.findings, part.rules, path => this.#audits(path)));
        failures.push(...part.changed, ...rrRunFailures(outcome.failures, part.rules));
        for (const gap of outcome.sourceGaps ?? []) {
          if (sourceGaps.get(gap.path)?.code !== "source-incomplete") sourceGaps.set(gap.path, gap);
        }
      }
    }
    failures.push(...rrSourceGapFailures([...sourceGaps.values()], path => this.#audits(path)));
    return { violations, failures };
  }

  /** Whether the audit covers `path`: in a folder it was given, and in no checkout nested in this one. */
  #audits(path: string): boolean {
    const { paths, nestedCheckouts } = this.#request;
    return !insideAny(nestedCheckouts, path) && (paths === undefined || paths.some(folder => folderContains(folder, path)));
  }
}
