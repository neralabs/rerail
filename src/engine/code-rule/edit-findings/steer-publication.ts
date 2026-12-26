/**
 * How a checkout's findings go to the session as a steer: the steerable ones, with their paths as the session sees
 * them, in a background steer the runtime delivers at the session's next boundary. The native evaluation's findings and
 * the `.rerail` runs' go out the same way.
 */
import type { AuditRuleProvenance } from "../../audit/audit.js";
import { steers } from "../../catalog/rule-mode.js";
import { checkoutPathBoundary, sensitiveByName } from "../../path-boundary.js";
import { compareDeterministicStrings } from "../../stable-json.js";
import { buildSteer, type CodeRuleViolation, type RuleSteerDelivery, type SteerSourceOf } from "../code-rule.js";
import type { SteerShell, SteerTrigger } from "../rerail-steer.js";

/** Where a checkout's steers go: the session, how its paths are shown there, and the shell its commands are written for. */
export interface SteerTarget {
  readonly sessionId: string;
  readonly delivery: RuleSteerDelivery;
  /** The checkout the findings' paths are relative to. */
  readonly workspaceRoot: string;
  readonly presentPath: (path: string) => string;
  readonly steerShell: SteerShell | undefined;
}

/** One steer's findings and what they speak for. */
export interface SteerRequest {
  readonly revision: number;
  /** The sources (relative to the checkout) whose newer revisions make the steer stale; none for a repository audit's. */
  readonly sourceScope: readonly string[];
  readonly violations: readonly CodeRuleViolation[];
  readonly trigger: SteerTrigger;
  readonly sourceOf: SteerSourceOf;
  /** Whether the findings are of the session's generated edits (`SteerMetadata.generatedEdit`). */
  readonly generatedEdit: boolean;
  /** Check lane that produced this steer, used to isolate per-lane dropped-steer queries. */
  readonly lane?: string;
}

/**
 * Where each rule of `provenance` was added from, for a steer to name, with the title `titleOf` gives it (its document's
 * own; none, and `steerTitle` takes its pack's).
 */
export function steerSourceOf(
  provenance: readonly AuditRuleProvenance[],
  titleOf: (ruleId: string) => string | undefined = () => undefined,
): SteerSourceOf {
  return ruleId => {
    const recorded = provenance.find(entry => entry.ruleId === ruleId);
    if (recorded === undefined || !("source" in recorded)) return undefined;
    return { ...recorded.source, title: titleOf(ruleId) };
  };
}

/** The paths, as the session sees them, of the steering findings in files that hold secrets or link to one. */
function secretPaths(target: SteerTarget, violations: readonly CodeRuleViolation[]): Set<string> {
  // Paths are judged in the workspace they are relative to, so a file that links to a secret is judged as one.
  const boundary = checkoutPathBoundary(target.workspaceRoot);
  return new Set(violations.flatMap(({ path, mode }) =>
    path !== undefined && steers(mode) && boundary.sensitive(path) ? [target.presentPath(path)] : []));
}

/** Whether `lane`'s steer of `presented` (a path as the session names it) at `revision` or later was dropped before it reached the agent. */
function wasDropped(target: SteerTarget, presented: string, revision: number, lane: string): boolean {
  return target.delivery.wasUndelivered?.(target.sessionId, presented, revision, lane) ?? target.delivery.undelivered?.(target.sessionId, presented) ?? false;
}

/**
 * Where `lane`'s steer of `path` (relative to the checkout) at `revision` or later was dropped before it reached the
 * agent: the revision the session holds the file at now (`revision` where the runtime does not say); undefined where
 * none was dropped.
 */
export function steerDropped(target: SteerTarget, path: string, revision: number, lane: string): number | undefined {
  const presented = target.presentPath(path);
  if (!wasDropped(target, presented, revision, lane)) return undefined;
  return Math.max(revision, target.delivery.sourceRevision?.(target.sessionId, presented) ?? revision);
}

/** One outcome per path. A discarded steer has a newer revision to check; a failed send does not. */
type Delivery = "queued" | "discarded" | "failed";
export type SteerDeliveryReport = ReadonlyMap<string, Delivery>;

/**
 * Steers `violations` of the steering `files` as one steer per revision, oldest first, so a file is never tagged with
 * another file's newer revision; reports which files were queued, discarded by a newer revision, or failed to send.
 */
export async function steerByRevision(
  target: SteerTarget, files: readonly { edit: { path: string }; revision: number }[], violations: readonly CodeRuleViolation[],
  request: Pick<SteerRequest, "sourceOf" | "lane">,
): Promise<SteerDeliveryReport> {
  const report = new Map<string, Delivery>();
  const groups = Map.groupBy(files, file => file.revision);
  for (const [revision, group] of [...groups].sort(([a], [b]) => a - b)) {
    const paths = new Set(group.map(file => file.edit.path));
    const own = violations.filter(violation => violation.path !== undefined && paths.has(violation.path));
    const sent = await deliverEditSteer(target, { ...request, revision, sourceScope: [...paths], violations: own });
    if (sent !== "none") for (const path of paths) report.set(path, sent);
  }
  return report;
}

/** A failed delivery leaves the edit owed even though its audit has already ended. */
export async function deliverEditSteer(target: SteerTarget, request: Omit<SteerRequest, "trigger" | "generatedEdit">): Promise<Delivery | "none"> {
  try {
    return await deliverSteer(target, { ...request, trigger: { kind: "edit" }, generatedEdit: true });
  } catch (error) {
    process.stderr.write(`rerail: a .rerail steer was not delivered: ${error instanceof Error ? error.message : String(error)}\n`);
    return "failed";
  }
}

/** Sends `request`'s steering findings to the session as one background steer; returns whether it queued, was discarded, or had no steering findings. */
export async function deliverSteer(target: SteerTarget, request: SteerRequest): Promise<"queued" | "discarded" | "none"> {
  const steerable = request.violations
    .filter(violation => steers(violation.mode))
    .map(violation => (violation.path === undefined ? violation : { ...violation, path: target.presentPath(violation.path) }));
  if (steerable.length === 0) return "none";
  const scope = request.sourceScope.map(path => target.presentPath(path)).sort(compareDeterministicStrings);
  const secret = secretPaths(target, request.violations);
  const steer = buildSteer(steerable, request.trigger, request.sourceOf, path => secret.has(path) || sensitiveByName(path), target.steerShell);
  const outcome = await target.delivery.requestSteer(target.sessionId, "steer", steer.content, {
    revision: request.revision,
    scope,
    ruleIds: steer.ruleIds,
    rules: steer.rules,
    background: true,
    ...(request.lane === undefined ? {} : { lane: request.lane }),
    ...(request.generatedEdit ? { generatedEdit: { violations: steerable, sourceOf: request.sourceOf, trigger: request.trigger } } : {}),
  });
  return outcome === "discarded" ? "discarded" : "queued";
}
