/**
 * The `.rerail` part of a repository or touched-files audit, beside the native evaluation, whose findings and failures
 * join the audit's own record. A repository audit partitions the checkout's active `.rerail` rules by pack and language
 * into bounded chunks and runs each chunk sequentially in its own child process, so native arenas and batch state are
 * reclaimed between chunks. A touched-files audit runs its file-local rules (`fileLocal`, decision 0795) over the files
 * it was given alone (`sourcePaths`), partitioned the same way, followed by its cross-file rules over the whole
 * checkout. Each chunk has the runner's default deadline (`rr-budgets.ts`) and turn wait, so total audit wall time
 * scales with chunk count. Past a run's deadline or memory budget, only that chunk's rules fail; if a chunk does not
 * get a turn within its wait, it and every remaining chunk fail as waited.
 */
import type { AuditFailure, RepositoryAuditRuleProvenance } from "../audit/audit.js";
import { folderContains } from "../catalog/repository-model.js";
import type { CodeRuleViolation } from "../code-rule/code-rule.js";
import type { RerailRuleEntry } from "../code-rule/code-rule-dsl-catalog.js";
import { compareDeterministicStrings } from "../stable-json.js";
import { turnWaitMs } from "./rr-budgets.js";
import { rrRunOptions, rrRunPolicies, type RrRun, type RrSourceGap } from "./rr-runner.js";
import { leftRun, PROCESS_SLOTS, type RrRunEnd, type RrRunSlots } from "./rr-run-slots.js";
import { unchangedRules } from "./rr-rule-files.js";
import { insideAny } from "./rr-rule-scope.js";
import { rrRunFailures, rrSourceGapFailures, rrStoppedFailures, rrViolations } from "./rr-violations.js";

/** Maximum `.rerail` policy documents carried by one audit child process (a single multi-document rule is never split). */
export const MAX_AUDIT_PART_DOCUMENTS = 40;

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

/** One run of the audit: a bounded chunk of rules over the files it reads (`sourcePaths`; undefined: the whole checkout). */
class AuditPart {
  readonly placed: readonly RerailRuleEntry[];
  readonly sourcePaths: readonly string[] | undefined;
  /** Of `placed`, the rules the child runs: those whose files were as the catalog read them when its turn came. */
  rules: readonly RerailRuleEntry[] = [];
  /** A failure for each rule left out because a file of it changed (`rr-rule-files.ts`). */
  changed: readonly AuditFailure[] = [];

  constructor(placed: readonly RerailRuleEntry[], sourcePaths: readonly string[] | undefined) {
    this.placed = placed;
    this.sourcePaths = sourcePaths;
  }
}

/** Rules sharing one pack and language set before chunking. */
interface RuleBucket {
  readonly pack: string;
  readonly languages: string;
  readonly rules: RerailRuleEntry[];
}

/** Distinct languages a rule's documents read, sorted deterministically (`null` as empty). */
function ruleLanguagesKey(rule: RerailRuleEntry): string {
  return [...new Set(rule.documents.map(document => document.language ?? ""))].sort(compareDeterministicStrings).join("\0");
}

/**
 * Partitions `rules` by pack and language set, sorted deterministically, and splits each bucket into bounded chunks of
 * at most `maxDocuments` policy documents while keeping each rule atomic and preserving input order within each bucket.
 */
function partitionParts(
  rules: readonly RerailRuleEntry[],
  sourcePaths: readonly string[] | undefined,
  maxDocuments: number = MAX_AUDIT_PART_DOCUMENTS,
): AuditPart[] {
  const buckets = new Map<string, RuleBucket>();
  for (const rule of rules) {
    const pack = rule.provenance.source.packId ?? "";
    const languages = ruleLanguagesKey(rule);
    const key = `${pack}\x1f${languages}`;
    const bucket = buckets.get(key);
    if (bucket === undefined) buckets.set(key, { pack, languages, rules: [rule] });
    else bucket.rules.push(rule);
  }
  const ordered = [...buckets.values()].sort(
    (left, right) => compareDeterministicStrings(left.pack, right.pack) || compareDeterministicStrings(left.languages, right.languages),
  );
  const parts: AuditPart[] = [];
  for (const bucket of ordered) {
    let chunk: RerailRuleEntry[] = [];
    let documents = 0;
    for (const rule of bucket.rules) {
      const count = Math.max(1, rule.documents.length);
      if (chunk.length > 0 && documents + count > maxDocuments) {
        parts.push(new AuditPart(chunk, sourcePaths));
        chunk = [];
        documents = 0;
      }
      chunk.push(rule);
      documents += count;
    }
    if (chunk.length > 0) parts.push(new AuditPart(chunk, sourcePaths));
  }
  return parts;
}

export class RrAuditRun {
  readonly #request: RrAuditRequest;
  /** The rules on somewhere in the checkout: what the audit carries. */
  readonly #placed: readonly RerailRuleEntry[];
  /** Its runs, partitioned by pack and language into bounded chunks: the file-local ones of a touched-files audit first. */
  readonly #parts: readonly AuditPart[];
  readonly #slots: RrRunSlots;
  readonly #controller = new AbortController();
  #running: Promise<readonly RrRunEnd[]> | undefined;

  constructor(request: RrAuditRequest, slots: RrRunSlots = PROCESS_SLOTS) {
    this.#request = request;
    this.#placed = request.rules.filter(isOn);
    this.#slots = slots;
    const { paths } = request;
    this.#parts = paths === undefined
      ? partitionParts(this.#placed, undefined)
      : [
          ...partitionParts(this.#placed.filter(rule => rule.fileLocal === true), paths),
          ...partitionParts(this.#placed.filter(rule => rule.fileLocal !== true), undefined),
        ];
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
   * Starts the audit's parts sequentially through the slot queue, once only; each part's child starts with its rules
   * left to run when its turn comes, and waits no longer than its deadline (`turnWaitMs`, decision 0781) once the
   * preceding part ends. If a part's turn does not come within its wait, it and every remaining part settle `waited`.
   */
  start(): void {
    this.#running ??= this.#runParts();
  }

  /** Runs each part in order so one child exits and releases its memory before the next starts. */
  async #runParts(): Promise<readonly RrRunEnd[]> {
    const outcomes: RrRunEnd[] = [];
    for (const part of this.#parts) {
      const outcome = await this.#slots.run({ signal: this.#controller.signal, waitMs: turnWaitMs(), start: () => this.#run(part) })
        .catch((error: unknown): RrRunEnd => ({ status: "failed", message: String(error) }));
      outcomes.push(outcome);
      if (leftRun(outcome)) break;
      if (outcome.status === "waited") {
        // The pool was busy for a full turn wait: reuse that waited outcome for remaining parts without waiting again.
        while (outcomes.length < this.#parts.length) outcomes.push(outcome);
        break;
      }
    }
    return outcomes;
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
    const outcomes = await this.#running!;
    const violations: CodeRuleViolation[] = [];
    const failures: AuditFailure[] = [];
    const sourceGaps = new Map<string, RrSourceGap>();
    let loggedWaited = false;
    for (const [index, part] of this.#parts.entries()) {
      const outcome = outcomes[index]!;
      if (leftRun(outcome)) throw new Error("The .rerail run was stopped: its session closed");
      if (outcome.status === "waited") {
        if (!loggedWaited) {
          loggedWaited = true;
          process.stderr.write(`rerail: .rerail: ${this.#request.root}: an audit's run waited ${Math.round(outcome.waitedMs / 1000)} s behind ${outcome.behind} .rerail runs, its whole wait of ${outcome.waitMs} ms (its deadline): it was not run\n`);
        }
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
