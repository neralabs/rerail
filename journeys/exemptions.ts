/**
 * Inventory items no journey covers, each with the reason. The coverage check fails an item that is in neither a
 * journey's `covers` nor here, an entry whose item no longer exists, and an entry without a reason.
 */
import { COMMAND_CASES } from "./checks/commands.js";
import type { Covers } from "./manifest.js";

/** Merge Assist is an experiment, off unless the daemon runs with `RERAIL_EXPERIMENTAL_MERGE_ASSIST=1`. */
const MERGE_ASSIST = "Experiment, off by default: v0.2.2 src/api/merge-assist-operations.ts:99-152 tags each operation `experiment: \"MERGE_ASSIST\"`, which answers 404 experimental-off unless the daemon runs with RERAIL_EXPERIMENTAL_MERGE_ASSIST=1 (src/api/operation.ts:130, src/engine/experimental-features.ts mergeAssistExperimentEnabled). Its callers are the dashboard's Merge Assist page (ui/poll.js:431, which tells a person to start the daemon with the flag, ui/views/merge.js:596) and `rerail merge-assist`, which runs in the CLI's process and is exempt as internal testing (docs/internal-testing.md). A journey would run the daemon with the experiment on, which is not what ships.";
/** Full-repository scanning is an experiment, off unless the daemon runs with `RERAIL_EXPERIMENTAL_REPOSITORY_SCAN=1`. */
const REPOSITORY_SCAN = "Experiment, off by default: v0.2.2 src/api/operations.ts:612,631,644,657 tag each operation `experiment: \"REPOSITORY_SCAN\"`, which answers 404 experimental-off unless the daemon runs with RERAIL_EXPERIMENTAL_REPOSITORY_SCAN=1 (src/api/operation.ts:130). Its callers are `rerail scan --session` (src/cli/audit-cli.ts:143,193), whose usage line says it needs the flag (src/cli/cli.ts:234), and no dashboard page (nothing in ui/ names these routes). A journey would run the daemon with the experiment on, which is not what ships.";
/** Personal rules on the filesystem are an experiment, off unless the daemon runs with `RERAIL_EXPERIMENTAL_PERSONAL_RULES=1`. */
const PERSONAL_RULES = "Experiment, off by default: src/api/repository-operations.ts tags `user_config_get` and `user_config_set` with `experiment: \"PERSONAL_RULES\"`, which answers 404 experimental-off unless the daemon runs with RERAIL_EXPERIMENTAL_PERSONAL_RULES=1 (src/api/operation.ts, src/engine/experimental-features.ts personalRulesEnabled). Their callers are the dashboard's Settings and Create views when `/healthz` reports PERSONAL_RULES (ui/poll.js, ui/views/settings.js, ui/views/create.js). A journey would run the daemon with the experiment on, which is not what ships.";

export const EXEMPT: { [K in keyof Covers]-?: Record<string, string> } = {
  commands: Object.fromEntries(Object.entries(COMMAND_CASES).flatMap(([key, each]) => ("exempt" in each ? [[key, each.exempt]] : []))),
  skills: {},
  slashCommands: {},
  routes: {
    ...Object.fromEntries([
      "GET /api/merge-assist", "POST /api/merge-assist/scan", "GET /api/merge-assist/settings", "PUT /api/merge-assist/settings", "POST /api/merge-assist/conflicts/dismiss",
    ].map((route) => [route, MERGE_ASSIST])),
    ...Object.fromEntries([
      "GET /api/sessions/{sessionId}/audit-requests", "POST /api/sessions/{sessionId}/audit-requests", "GET /api/repository-audits", "GET /api/repository-audits/{auditId}/entries",
    ].map((route) => [route, REPOSITORY_SCAN])),
    ...Object.fromEntries([
      "GET /api/user-config", "PUT /api/user-config",
    ].map((route) => [route, PERSONAL_RULES])),
  },
  hosts: {},
  situations: {},
};
