import { invokeOperation } from "../../src/api/index.js";
import { operations } from "../../src/api/index.js";
import type { RulesDashboardScope } from "../../src/api/index.js";
import { DatabaseApiStores } from "../../src/api/index.js";
import type { Harness } from "../../src/setup/index.js";
import type { ApiCaller } from "../../src/engine/index.js";
import type { DashboardDaemon, DashboardOpen, DashboardPage, SetupEnvironment } from "../../src/cli/index.js";
import type { DashboardLink } from "../../src/harness/index.js";
import type { Progress } from "../../src/runtime/index.js";
import type { PackStore } from "../../src/setup/index.js";
import { directoryPackStore } from "./directory-pack-store.js";

export interface FakeSetupEnvironment extends SetupEnvironment {
  /** Every `connect` call that connects a coding agent or is to change none but those named (`--agents none`), in order. */
  readonly connections: Array<{ agents: readonly Harness[]; repoRoot: string | undefined; onlyNamed?: true }>;
  /** Every dashboard page set-up asked for, in order, with the checkout it is scoped to and the daemon it keeps. */
  readonly pages: Array<{ repoRoot: string | null; repositoryKey: string; page: DashboardPage; open: DashboardOpen; daemon: DashboardDaemon }>;
}

/**
 * The link the fake gives where no daemon could be had for it, as `setupEnvironment` gives it: with the line
 * `RERAIL_AUTOSTART` leaves (`notRunning`) beside its reason, or with the reason alone (`noDaemon`); else undefined.
 */
function linkWithoutDaemon(url: string, options: { noDaemon?: string; notRunning?: string }): DashboardLink | undefined {
  if (options.notRunning !== undefined) return { url, browserOpened: false, noBrowserReason: "The dashboard did not start", notRunning: options.notRunning };
  return options.noDaemon === undefined ? undefined : { url, browserOpened: false, noBrowserReason: options.noDaemon };
}

/** Records what set-up asks of the machine instead of registering coding agents or starting a daemon. */
export function fakeSetupEnvironment(options: {
  found?: readonly Harness[];
  /** The coding agents an earlier set-up recorded as seen; no record by default, as on a computer Rerail was never set up on. */
  seen?: readonly Harness[] | undefined;
  /** Coding agents whose config is not plain JSON: `connect` names each and connects the others. */
  unreadable?: readonly Harness[];
  /** Coding agents whose registration is written but whose hook fails when set-up runs it, as Claude Code's can. */
  hookFails?: readonly Harness[];
  /** cmd.exe ran no command when set-up started it, so Claude Code's hooks start with `node`: every connection says so. */
  nodeHookFallback?: boolean;
  browser?: boolean;
  /** Whether the person has let Rerail read their sessions already; true unless a test asks the question. */
  sessionsApproved?: boolean;
  /** Runs when a page is asked for, as the person's clicks in the dashboard would. */
  onPage?: (scope: RulesDashboardScope, page: DashboardPage) => void | Promise<void>;
  /** Where rule packs come from: this repository's TypeScript pack alone by default, as if no other were published. */
  packs?: PackStore;
  /** Progress sink for set-up steps that wait on npm (pack discovery); silent by default. */
  progress?: Progress;
  /** Why no daemon could be had for a link, as `setupEnvironment` says it in `noBrowserReason`; none by default. */
  noDaemon?: string;
  /** The line a link carries where `RERAIL_AUTOSTART` left it no daemon ({@link DashboardLink.notRunning}); none by default. */
  notRunning?: string;
} = {}): FakeSetupEnvironment {
  let approved = options.sessionsApproved ?? true;
  const nodeHookFallback = options.nodeHookFallback === true;
  const connections: FakeSetupEnvironment["connections"] = [];
  const pages: FakeSetupEnvironment["pages"] = [];
  const found = options.found ?? ["claude-code", "cursor"];
  let seen = options.seen === undefined ? undefined : new Set(options.seen);
  const connected = new Set<Harness>();
  return {
    connections,
    pages,
    packs: options.packs ?? directoryPackStore(undefined, ["typescript"]),
    ...(options.progress === undefined ? {} : { progress: options.progress }),
    agentsFound: () => found,
    agentsSeen: () => (seen === undefined ? undefined : [...seen]),
    async connect(agents, repoRoot, { onlyNamed = false } = {}) {
      if (agents.length > 0 || onlyNamed) connections.push({ agents, repoRoot, ...(onlyNamed ? { onlyNamed } : {}) });
      const unreadable = new Set(options.unreadable ?? []);
      const hookFails = new Set(options.hookFails ?? []);
      const changed = agents.filter(id => !unreadable.has(id) && !connected.has(id));
      for (const id of changed) connected.add(id);
      seen ??= new Set();
      for (const id of [...found, ...agents]) seen[unreadable.has(id) || hookFails.has(id) ? "delete" : "add"](id);
      return {
        changed,
        all: [...connected],
        failures: [
          ...agents.filter(id => unreadable.has(id)).map(agent => ({ agent, message: "Unexpected token '/'", file: `/home/me/.${agent}/settings.json` })),
          ...changed.filter(id => hookFails.has(id)).map(agent => ({ agent, message: "Claude Code's Rerail hook exited 3: boom", registered: true as const })),
        ],
        codexTrust: changed.includes("codex"),
        ompPlugin: false,
        nodeHookFallback,
        restartRequired: changed.length > 0,
      };
    },
    sessionsApproved: () => approved,
    async setSessionsApproved(answer) {
      approved = answer;
    },
    async dashboard(scope, page, open, daemon): Promise<DashboardLink> {
      pages.push({ repoRoot: scope.checkoutPath, repositoryKey: scope.repositoryKey, page, open, daemon });
      await options.onPage?.(scope, page);
      const url = `http://127.0.0.1:4737/#${page === "rules" ? "rules" : "rule-packs?review=1"}`;
      const withoutDaemon = linkWithoutDaemon(url, options);
      if (withoutDaemon !== undefined) return withoutDaemon;
      if (open === "link") return { url, browserOpened: false, linkOnly: true };
      return options.browser === false
        ? { url, browserOpened: false, noBrowserReason: "this looks like a remote session" }
        : { url, browserOpened: true };
    },
  };
}

/**
 * Add `packIds` to the repository with `repository_attachments_set` and `configure: true`: by default as the
 * dashboard's review sends the packs kept on (a person through `/api`), or as `caller` (a coding agent over MCP).
 */
export async function attachPacks(
  databasePath: string,
  scope: RulesDashboardScope,
  packIds: readonly string[],
  caller: ApiCaller = { kind: "person" },
): Promise<void> {
  const stores = new DatabaseApiStores(databasePath, {
    health: () => ({ pid: process.pid, database: { path: databasePath, exists: true }, native: { ok: true } }),
    origin: () => "http://127.0.0.1:4737",
  });
  try {
    const operation = operations.find(candidate => candidate.id === "repository_attachments_set")!;
    const add = packIds.map(sourceId => ({ sourceKind: "pack", sourceId, folder: "" }));
    await invokeOperation(operation, stores, { repository: scope.repositoryKey, add, configure: true }, caller);
  } finally {
    stores.close();
  }
}
