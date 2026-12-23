import { ADAPTER_CAPABILITIES, type RuleSteerDelivery, steerBlock, type RerailHost, type SteerRule } from "../../src/engine/index.js";

/** What a steer says of itself to the runtime: its revision, its files and the lane that sent it. */
type SteerMetadata = Parameters<RuleSteerDelivery["requestSteer"]>[3];

/**
 * The steers a test has the runtime drop before they reach the agent, kept by the steer's lane and file, the highest
 * revision dropped, as `droppedSince` in src/runtime/runtime.ts keeps them. `wasUndelivered` is true where that lane's
 * steer of a file at a revision or later was dropped; `sourceRevision` answers with the revision that dropped it.
 *
 * It models less than the runtime: it keeps the revision given at the drop, where the runtime raises a file's revision
 * with each later batch; it matches a lane exactly, with none of the runtime's drops of a steer that names no lane; it
 * keeps one record for every session, whatever `sessionId` asks; `sourceRevision` answers undefined for a file no drop
 * named, where the runtime answers 0; and a drop with no `now` takes the revision after the steer's.
 */
export function droppedSteers() {
  const drops = new Map<string, number>();
  const revisions = new Map<string, number>();
  const key = (lane: string | undefined, path: string): string => `${lane ?? ""}\0${path}`;
  return {
    /** The runtime dropped the steer `metadata` describes, for each of its files, as their revision `now` came. */
    drop(metadata: SteerMetadata | undefined, now?: number): void {
      if (metadata === undefined) throw new Error("no steer to drop");
      for (const path of metadata.scope) {
        drops.set(key(metadata.lane, path), Math.max(drops.get(key(metadata.lane, path)) ?? 0, metadata.revision));
        revisions.set(path, Math.max(revisions.get(path) ?? 0, now ?? metadata.revision + 1));
      }
    },
    wasUndelivered: (_sessionId: string, path: string, revision: number, lane?: string): boolean => (drops.get(key(lane, path)) ?? -1) >= revision,
    sourceRevision: (_sessionId: string, path: string): number | undefined => revisions.get(path),
  };
}

/** An edit's steer for one finding of `ruleId`, as the code-rule enforcer renders it. */
export function editSteer(ruleId: string, message: string, location?: string): string {
  return steerBlock({ kind: "edit" }, [{ ruleId, mode: "steer", message, location }]);
}

/** The rules a delivery names for `ruleIds`, each steered, and linked to its page on `dashboard` when one is given. */
export function steeredRules(ruleIds: readonly string[], dashboard?: string): SteerRule[] {
  return ruleIds.map(id => ({
    id,
    state: "steered",
    ...(dashboard === undefined ? {} : { url: `${dashboard}#rule/${encodeURIComponent(id)}` }),
  }));
}

type SteerShell = NonNullable<Parameters<typeof steerBlock>[2]>;

/**
 * The shell `host`'s agent runs the commands a steer names in, on the machine the test runs on: sh off Windows; on
 * Windows the shell its capability profile names (`windowsCommandShell`), PowerShell or else Git Bash.
 */
export function hostShell(host: RerailHost): SteerShell {
  if (process.platform !== "win32") return "posix";
  return ADAPTER_CAPABILITIES[host].windowsCommandShell === "powershell" ? "powershell" : "git-bash";
}

/**
 * How a steer tells the agent to record its line for `ruleId` in each shell: as an argument in sh, through a pipe in Git
 * Bash, and in PowerShell as three lines, the line in a here-string piped in as UTF-8.
 */
const FEEDBACK_ACTIONS: Readonly<Record<SteerShell, (ruleId: string) => string>> = {
  "posix": ruleId => `run \`rerail feedback ${ruleId} '<that line>'\``,
  "git-bash": ruleId => `run \`echo '<that line>' | rerail feedback ${ruleId} -\``,
  "powershell": ruleId =>
    `record that line with three PowerShell lines: \`$OutputEncoding = [Text.UTF8Encoding]::new(); @'\`, a space and the line, then \`'@ | rerail feedback ${ruleId} -\``,
};

/**
 * The line that ends a steer about `ruleId` in `shell`, as the agent reads it: `Fix it` after an edit, `Follow it` for
 * a tool call's guidance, then how to record the agent's line in that shell. It is written out here, not rendered by
 * the steer code under test; test/engine/code-rule/rerail-steer.test.ts holds the two equal.
 */
export function shellLatitude(shell: SteerShell, ruleId: string, verb: "Fix" | "Follow" = "Fix"): string {
  return `${verb} it, or tell the user in one line why you won't and ${FEEDBACK_ACTIONS[shell](ruleId)}.`;
}

/** {@link shellLatitude} for the steer the runtime sends `host`'s agent on this machine, in that agent's shell (`hostShell`). */
export function steerLatitude(host: RerailHost, ruleId: string, verb: "Fix" | "Follow" = "Fix"): string {
  return shellLatitude(hostShell(host), ruleId, verb);
}
