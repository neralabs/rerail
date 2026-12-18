# Attribution: agents, provenance, and one watch per repository

Design for the large change CONTRIBUTING asks to agree in an issue first. It answers "Worktrees and who wrote it:
design decisions" (Nov 27) as Jeff's reply of Nov 28 reshapes it. Rerail steers the agent that made a change, and no
other: not the orchestrator that dispatched it, not a session whose call merely ran at the same time. What hooks cannot
show, programs register as provenance. The rule that would steer agents' source writes onto their edit tools is
dropped. The acceptance tests are in `test/engine/attribution/`, gated by slice (`support/slices.ts`).

## The problem today

Rerail learns that a file changed, and when, from a walk. It decides who wrote it from timestamps against tool calls,
per session:

| What | Where | Effect |
| --- | --- | --- |
| Each session judges alone. A bridge asks only its own `ToolCallWindows`. | `#claimOwnWrites`, `#writtenByCall`, `#ranIn`, `#callRanAsWritten` (`src/engine/code-rule/code-rule-bridge.ts:4712-4790`) | Overlapping calls give two audits and two steers (#1028, PR 497). A `cd ../wt && …` from main is no session's (#1030). |
| Claims belong to sessions, not agents. `agentId` reaches the ledger (`runtime.ts:429-449, 1888-1899`) but not the call windows. A steer goes to whichever hook of the session comes next. | runtime delivery queue (`runtime.ts:2040-2080, 2572-2620`) | A subagent's shell write found behind its call is steered to the main agent, the orchestrator. `SubagentStop` is not handled (`src/hosts/claude/claude-event-adapter.ts`). |
| The shared walk reads every worktree Git lists, whether a session works there or not. | `CheckoutCodeRuleRouter.#listedWorktreeRoots` (`checkout-code-rule-router.ts:590-673`), eager `placeWorktrees` (`runtime.ts:2829`), Git registry watches (`worktree-notices.ts`), `FolderPlaces`' own watches (`folder-places.ts:53-147`) | Every worktree is watched and read. Changes no session made are recorded in Log for the repository (#1034's 122,744 rows). |
| Each session reads its own folder. | `SourceDiscovery`, `#walkSources` (`code-rule-bridge.ts:3636`) | Two sessions in one checkout list it twice and keep two maps of it. |
| Rule figures count every owner's Log sighting, and any Log sighting beats a steered one. | `violationCopiesSql` (`src/engine/storage/audit-history.ts:44-57`), `ruleActivity` (`src/engine/audit/audit-store.ts:741-780`), `violationOutcomes` (`ui/derive.js:278-282`) | A Steer rule shows thousands of "Log only" (#1034). A steered line counts as Log only (#1031). Only `origin = 'scan'` is kept out. |

These stay: one native watch shared by every user (`SharedTreeWatch`); notice-driven partial reads with a whole read on
loss and every 10 minutes; Git verdicts ahead of any attribution (`#separateOwnWrites`, `code-rule-bridge.ts:4643`);
first sight as baseline (#533); edit-tool steers at the call's own result, which already reach the subagent that made
the call.

The open pull requests:

- **#1196** adds `NamedWrites`, a shared veto on another session's edit-tool file. It lives in
  `RepositoryWorktreeWalks`, which this design deletes. Calls made while the evaluator opens are not registered.
  `finishUnanswered` ends interrupted calls with `failed = false`, so an interrupted edit registers as a named write.
  Slice 1 fixes both.
- **#1197** gives Codex per-call windows once an `apply_patch` hook is seen. Kept as is.

## Constraints

| # | Constraint | Cases |
| --- | --- | --- |
| C1 | The engine watches and reads every checkout a live session works in, and no other. | watched-checkouts: "are the one a session starts in…" |
| C2 | A session works in its start folder's checkout, in each checkout a call ran in (by the folder the hook names, or a leading `cd`), and in each checkout an edit tool named a file in. | "take in a checkout at the first call…", "…first file an edit tool names…" |
| C3 | A session releases a reached checkout when Git pruning removes its record or a walk finds its folder missing or replaced by a file. A session that started there keeps its starting checkout. An access refusal does not prove the folder is gone. Suspension and session end release every checkout the session holds. The last release stops the watch. Until Git prunes the record, a walk registers a returned checkout again for the sessions that held it. After pruning, walks stop checking that path. A call there can reach it again. | "stops probing released paths…", "walks again a worktree added again…", "let go at suspension…" |
| C4 | After a restart, a session's next event registers its checkouts again, and its writes stay its own. | "after a restart…" (two cases) |
| C5 | One reader per checkout. Sessions that join take it as last read. Boundaries that come together ask for one read. | "are read by one reader…" |
| C6 | Claims belong to agents: a session's own agent, or a subagent (`agent_id`). A steer goes to the agent the change is attributed to, at that agent's next call or its `SubagentStop`. It never goes to the agent that dispatched it. | provenance: "a subagent's change…" (4 cases) |
| C7 | A file an edit tool named, in a call that ended well, belongs to that call's agent. A failed or interrupted call names nothing. | who-wrote-it: #1028 cases, "an edit tool's call that failed…" |
| C8 | Otherwise, a file a running command writes to by name (a redirect, `sed -i`, `tee`, a copy's or move's destination) belongs to that command's agent. | "that writes a file by name…", "is told only to the subagent whose command wrote it…" |
| C9 | Otherwise, the change goes to the agents with a call running in its checkout: by the hook's folder, or a leading `cd`/`pushd`/`git -C`. Agents that work in the checkout (started there, or a subagent isolated there) outrank agents that reached in. A call running in another checkout never claims it. | "#1030", "is never taken by a long command…", "outranks…", "an orchestrator whose command `cd`s…" |
| C10 | Provenance a program registers adds claims: a command left running in the background claims its checkout until it ends; `rerail provenance claim` names the agent that wrote given files. A registered claim adds a claimant at C9's rank and never removes one. | "is never steered for what its worker's background process writes…", "provenance a program registers" (2 cases) |
| C11 | An orchestrator, a session another agent's command started (its lineage), or the main agent of a subagent, is steered only for changes its own calls claim. | "an orchestrator…" (2 cases) |
| C12 | Two or more claimants left is a tie. One audit steers each of them and records the tie with its claimants, each with the evidence it had: its basis and its tool call (#1617). | "…is a tie…" (2 cases) |
| C13 | Each change is read, attributed, audited and recorded once, with where it came from (`origin`): the agent and tool call that wrote it, Git (and its operation where the reflog names one), Rerail's own rollback, or `unknown`. Never a silent null (#1617). | "is audited once…", the tie cases, "…three sessions read is audited once…" |
| C14 | A change with no claim, in a registered checkout, is audited once and recorded as unattributed, owned by the repository. It steers no one. | unattributed: first two cases |
| C15 | Unattributed findings count in the rule's figures once each, by decision 0793's identity (rule, place, checkout), as Log only, and are labelled with where the change came from (#1617). | "counts once in the rule's figures…" |
| C16 | A violation steered anywhere counts as steered, though another audit logged the same line (#1031). | "count a violation the agent was steered for…" |
| C17 | Git's writes (checkout, merge, rebase, reset, a restore from a branch), whether a session or a person ran Git, are no agent's: each is audited once, owned by the repository, unattributed, with origin `git` and the operation where the reflog names one (#1617). A checkout's first sight is a baseline, and so is a Git write over a file whose earlier text nothing tells (#533). | the Git cases, "is never what a checkout held…" |
| C18 | An agent that wrote a file hears of another writer's change to it as a note, never a steer. The note waits until the file is quiet, and never comes at a turn's end, where it would start another turn. | "…reaches it as a note…" |
| C19 | Rerail never stops, rewrites or steers a call for the tool it uses. Shell writes are attributed like any other. | "lets a command that writes source with…" (4 cases) |

Harness reports such as Claude Code's `bashEditDiff` (read by nothing today) only locate a change (see "Provenance
sources" below). Their case lands with that slice, once spike A has settled the report's shape.

## Shape

```mermaid
flowchart LR
  subgraph Agents
    O[Orchestrator] & S[Subagent] & W[Worker session]
  end
  P[Programs:<br/>background tasks,<br/>rerail provenance claim] --> R
  O & S & W -- "calls (time, folder, reach,<br/>write targets), named files,<br/>lineage" --> R[RepositoryClaims<br/>per clone]
  R -- "registered checkouts" --> C[CheckoutReaders<br/>one per checkout]
  N[TreeWatch notices] --> C
  C -- "change (checkout, path, stamp, digest)" --> G{Git verdict /<br/>first sight}
  G -- "baseline" --> X[record nothing]
  G -- "Git's" --> Y[one audit, unattributed,<br/>origin git]
  G -- "a change" --> T{attribute once}
  T -- "one agent" --> S1[audit, steer that agent]
  T -- "tie" --> S2[one audit, steer each, record tie]
  T -- "no claim" --> S3[unattributed;<br/>note to holders once quiet]
```

### Attribution order

`attribute(change, claims)` is a pure function. Git verdicts and first sight run before it, in the reader. Each rank
is tried in turn, and the first that leaves any claimant decides:

1. **Named by an edit tool** in a call that ended well (C7).
2. **Named by a command as its write target** (C8). A small parser over the command text finds output redirects
   (`>`, `>>`), `tee`, `sed -i`/`perl -i`, and the destination of `cp`/`mv`/`install`/`touch`, resolved from the call's
   effective folder. A command it cannot read names nothing; it never guesses.
3. **Running in the checkout** (C9, C10): calls whose effective folder is in the change's checkout, background tasks
   still running there, and registered claims. Within this rank, agents homed in the checkout outrank agents that
   reached in.
4. **Nothing** is unattributed (C14).

Two or more claimants left at the deciding rank is a tie (C12). A dispatch call (Claude Code's `Agent` tool, OMP's
`task`) is never a claimant: the dispatched agent's own calls are.

This drops the rule in the first draft that let a running call claim a change in any checkout. That rule existed only
for `cd ../wt && …`, which the effective folder now covers, and it let a long `npm test` in one checkout take a
person's edit in another. With it gone, a change in a checkout where no claimant ran is unattributed and steers no
one, which is the outcome C11 asks for.

## Agents and provenance

### Agent identity

An agent is `(session, agentId)`. `agentId` is absent for the session's own agent. Claude Code puts `agent_id` and
`agent_type` on every tool hook that fires inside a subagent, and sends `SubagentStart` and `SubagentStop` with
`agent_id` ([hooks reference](https://code.claude.com/docs/en/hooks)). An agent's **home** is the folder of its first
call: the session's start folder for the main agent, the worktree a subagent is isolated in
(`isolation: "worktree"`) for that subagent.

Delivery becomes per agent. `AdapterDelivery` gains `agentId`. The hook adapter hands a delivery only to a hook event
of that agent: its `PreToolUse`, `PostToolUse` or `SubagentStop`. `SubagentStop` accepts `additionalContext` and
`decision: "block"`, which keep the subagent working, as `Stop` does for the main agent. A steer for a subagent that
has stopped waits for its resumption (`SubagentStart` fires again on resume) or for the session's end. It is then
recorded as undelivered, never handed to the main agent. On OMP and Pi, each subagent is checked in the slice: if their
subagents run as sessions of their own, C6 already holds for them.

### Lineage

A session knows the agent that started it. Rerail's `SessionStart` hook writes `export RERAIL_SESSION_ID=<id>` into
`CLAUDE_ENV_FILE`, so every command the agent runs carries it. An agent started from that shell (`claude -p`,
`codex exec`, or Orca passing it on) inherits it. Its own `SessionStart` hook reads it, records `dispatchedBy`, and
then writes its own id for its children. `rerail provenance dispatch --session <id> --by <id>` records the same link
for launchers that do not pass the environment on. Pi's extension sets the same variable in its process, which a `pi`
started from its shell inherits (`rerail_fix` starts its child with no extensions, so that child is no session); OMP
links a subagent session in process (`before_subagent_spawn`). An OMP or Pi session's lineage reaches the daemon with
its native session's `initialize`. Codex has no environment file, so a Codex orchestrator's children are linked
through the CLI or Orca.

Lineage adds no claims, and it takes one kind away. It labels the dashboard ("dispatched by") and settles C11's rank:
an orchestrator that `cd`s into its worker's checkout reached in, and its worker works there. At rank 3 an agent that
started another claimant, directly or through others (a subagent's main agent, a session that started a session), is
no claimant beside it: its call ran while the agent it started did the work (OMP's `wait`, the command that started a
child `pi`). Ranks 1 and 2 keep it: a file its own edit tool or command named is its own.

### Provenance sources

| Source | Gives | Rank |
| --- | --- | --- |
| Edit tool input (`file_path`, patch headers) | Files the call writes | 1 |
| Command text | Write targets; effective folder (leading `cd`/`pushd`/`git -C`) | 2; 3 |
| Hook `cwd`, Claude Code `CwdChanged` | The call's folder | 3 |
| `run_in_background` and Stop's `background_tasks` | A command that keeps running after its result. Its claim lasts until a Stop lists no background task (`background-ended`), or the session ends. Claude Code's hook sends `background-ended` only for a session that started a background command: a marker beside its held steers, set by a Bash call with `run_in_background`, cleared at the Stop that ends them and at `SessionEnd`. | 3 |
| `rerail provenance claim [--session] [--agent] [--until] <path>…` | Files a program wrote for an agent (code generators, formatter daemons, dev servers). The session defaults to `RERAIL_SESSION_ID`. A claim covers changes from a minute before it until `--until`. | 3 |
| `SubagentStart`, `agent_id` | Agent identity, dispatch | none (identity) |
| `RERAIL_SESSION_ID` inherited, `rerail provenance dispatch` | Lineage | none (labels, home) |
| Harness change reports (`bashEditDiff`) | Where to look, which checkout | none: registers the checkout, asks for a read |

A registered claim is stored in `provenance_claims (session_id, agent_id, path, from_at, until_at, source)`, so it
survives a restart. It can only add a claimant at rank 3. A program that names the wrong session can make a tie, but it
cannot take a change away from the agent whose command wrote it by name, or whose edit tool named it.

### Decisions

| Question | Decision | Why |
| --- | --- | --- |
| How long does a registration last? | As long as the session. Suspension (30 minutes quiet) and the session's end release it. | Suspension already closes the bridge and its watches (`runtime.ts:3023-3074`). |
| Restart | Lazy. A session's next event registers its checkouts again. `provenance_claims` and lineage are read from the store. | Nothing rebuilds today either (`engine-service.ts:1548-1580`). |
| A subagent's steer once it has stopped | Waits for its resumption or the session's end; then recorded undelivered. Never handed to the main agent. | C6: the agent that made the change. |
| Who gets the unattributed note? | Agents of the sessions reading the checkout or holding the file's text, whose own change of the file their evaluator audited last. One note per (file, digest) per agent. | Narrow; everyone else reads the dashboard. |
| What is "quiet"? | The file's digest is unchanged on the reader's next pass after the one that found the change. | Clock-free; a person mid-edit keeps changing it. |
| Where does the note go? | Merge Assist's transport: no rule ids, no receipt, no count (`runtime.ts:1308-1313, 3508-3540`). On hook hosts at the next `PreToolUse`, `PostToolUse` or `UserPromptSubmit`, never at `Stop`. On OMP and Pi with the next tool result or prompt, never as a background `sendMessage`. | Jeff: no extra turns. |
| Does a tie count in the rule's figures? | Yes, as steered (or declined). | The agents were steered. |
| Where do unattributed findings live before #418? | In the rule's figures, once each, as Log only; History by rule says how many of them there are, linking to rows labelled "No session · unattributed", or "No session · git merge" (and so on) for a change Git made. | Counted (#1617): a change no agent made still broke the rule. Steering does not change: no agent is told. |
| Attribution values | `writer`, `tie`, `unattributed`. NULL for rows from before. | An "other writer" change is a change with no claim. |

## Harness boundary

Five coding agents connect today (`RERAIL_HOSTS`): Claude Code, Codex and Cursor through hooks run per event, OMP and
Pi through extensions in their own process. Each gives different facts, and the core reads some of them by name
today:

| Where the core knows a coding agent | What it reads |
| --- | --- |
| `generatedEditPaths`, `PATH_LIKE_KEY`, `patchPaths` (`code-rule-bridge.ts:1560-1576, 2246-2256`) | Tool names (`write`, `edit`, `multiedit`, `ast_edit`, `apply_patch`), input keys, OMP's `[path#TAG]` headers and Codex's patch headers |
| `isCommandTool` (`code-rule-bridge.ts:2337`) | Tool names matching `bash`, `shell`, `exec`… |
| `#finishCall` (`runtime.ts:1930`) | `host === "claude-code"` picks the Write and Edit result parser |
| `#noteTurnWindow` (`runtime.ts:1913-1916`) | `observedFileWrite === "shell"`: Codex's whole-turn window |

Each new fact in this design (agents, dispatch, background tasks, lineage) would add more of these. Instead, the
boundary moves every one of them into the adapters, and the core reads facts and capabilities only.

### The facts

`AdapterEvent` (and its wire schema `AdapterEventSchema`, `src/runtime/event-protocol.ts`, which OMP's and Pi's
extensions already send over the daemon's socket) is the one vocabulary. It gains:

```ts
// On `call`: what the call does, where, and which agent. `cwd` and `agentId` exist already.
effect?: CallEffect;
type CallEffect =
  | { kind: "edit"; files: readonly string[] }        // absolute, resolved from the call's folder
  | { kind: "command"; command: string; shell: "posix" | "powershell"; background: boolean }
  | { kind: "dispatch"; agentId?: string }            // starts another agent; never claims a write
  | { kind: "read" }
  | { kind: "other" };                                // may write anything: a window, no names

// On `result`: what the tool says it wrote (the neutral `ReportedPreimage`, already host-free).
reported?: readonly ReportedPreimage[];

// New kinds.
| { kind: "agent-start"; agentId: string; cwd?: string; parentAgentId?: string }
| { kind: "agent-stop"; agentId: string }             // a delivery point for that agent
| { kind: "background-ended"; toolCallId?: string }   // none: every background command of the session ended

// On `AdapterSession`: who started this session.
dispatchedBy?: { sessionId: string; agentId?: string };
```

The core parses `command` itself (effective folder, write targets): that depends on the shell's language, which the
adapter names, not on the coding agent. Conversation rules keep reading `toolName` and `input` for their samples; that
is a separate feature.

An event without `effect` reads as `{ kind: "other" }`: a window that names nothing. That covers an adapter older than
the daemon it talks to, and it errs toward a tie or an unattributed change, never toward a wrong single writer.

### The capabilities

Each `AdapterCapabilityProfile` declares what its coding agent can give, and the core falls back by capability:

```ts
provenance: {
  callFolder: "per-call" | "none";        // else: registration by start folder and named files only
  agents: "per-call" | "none";            // else: claims belong to the session
  agentStop: boolean;                     // a subagent can be steered after its last call
  backgroundTasks: boolean;               // background commands are reported, and claim until they end
  // How a session learns, and passes on, the session that started it: an environment file the agent's shell reads, the
  // extension's own process environment, reading an inherited variable without passing its own on, or not at all.
  lineage: "env-file" | "process-env" | "inherited" | "none";
  editReport: "preimage" | "none";
  sessionEnd: boolean;                    // else: registrations end at idle suspension
  editsHooked: "always" | "detect";       // "detect": a whole-turn window until the first edit call (#1197)
}
```

What each gives today (from the adapters' code and Claude Code's hooks reference):

| | Claude Code | Codex | Cursor | OMP | Pi |
| --- | --- | --- | --- | --- | --- |
| Call folder | per call (hook `cwd`) | per call, but the session's folder moves with it (`codex-event-adapter.ts:7-13`) | per call when the hook has `cwd` | none (`callEvent`) | none (`callEvent`) |
| Agents | `agent_id` on every tool hook | none | none | to check | to check |
| Agent stop | `SubagentStop` (keeps the subagent working) | no | no | no | no |
| Background tasks | `run_in_background`, `background_tasks` on Stop | no | no | no | no |
| Lineage channel | `CLAUDE_ENV_FILE` | inherited environment only | none | the extension sets `process.env` | the extension sets `process.env` |
| Edit report | Write and Edit results | none | none | none | none |
| Session end | `SessionEnd` | none | `sessionEnd` | `session_shutdown` | `session_shutdown` |
| Edits hooked | always | from rust-v0.124.0 (`detect`) | always | always | always |

### Deliveries

`AdapterDelivery` gains `agentId` (the agent it is for) and `kind: "steer" | "note"`. Each adapter routes a delivery
to one of its delivery points, from a table it owns:

| Delivery point | Reaches | Continues or starts a turn |
| --- | --- | --- |
| a tool call's start or result (`PreToolUse`, `PostToolUse`, `preToolUse`, `postToolUse`, the extensions' `tool_result`) | the agent of that call | no |
| Claude Code's `SubagentStop` | that subagent | yes |
| `Stop` (Claude Code), Cursor's `stop` follow-up, OMP's and Pi's settle points | the main agent | yes |
| a prompt (`UserPromptSubmit` on Codex, the extensions' next prompt) | the main agent | no |

A delivery goes only to a point that reaches its agent. A note goes only to a point that starts no turn. The shared
routing in `src/harness/hook-adapter.ts` (`routeDeliveries`, `persistPending`) applies the table; the core never names
a hook.

### Registration from outside a coding agent

The same facts reach the daemon from programs that are not coding agents, through one API (HTTP, MCP and the
`rerail` CLI share `src/api/operations.ts`):

| Operation | CLI | Facts |
| --- | --- | --- |
| `provenance_claims_add` | `rerail provenance claim --paths … [--session] [--agent] [--until]` | These files were written for this agent (rank 3) |
| `provenance_dispatch` | `rerail provenance dispatch --session <child> [--by <session>]` | Lineage, for launchers that do not pass the environment on (Orca, a Codex orchestrator) |

`--session` defaults to `RERAIL_SESSION_ID`, so a wrapper run from an agent's shell names its agent without being told.
A coding agent Rerail does not support yet can then connect by configuration alone: its hooks call
`rerail hook --events json`, which reads `AdapterEventSchema` events on stdin. That entry point is not in this plan's
slices; the schema being public is what makes it possible.

### Conformance

`test/support/host-adapter-contract.ts` gains provenance cases. Each adapter's driver turns its own raw payloads
(fixtures in each coding agent's format) into events. Each declared capability must show in what it emits, and each
capability it lacks must not: a profile that declares `agents: "per-call"` emits `agentId` for a subagent's call, and
one that declares `"none"` emits none. `test/hosts/harness-provenance.test.ts` holds these for all five adapters,
through each host's layer index (the pure translators OMP's and Pi's handlers use).

The attribution suite itself then drives the runtime with facts, not with Claude Code's tool names. It runs once,
whatever the coding agent. Each adapter's conformance shows that adapter gives the facts its profile declares.

## Components

**`RepositoryClaims`** (`src/engine/code-rule/attribution/claims.ts`, with the command parser beside it in
`command-reach.ts`; the adapters' shared input readers are `src/harness/tool-inputs.ts`) replaces `RepositoryWorktreeWalks` as the object the
daemon makes once and hands to both servers' runtimes (`daemon.ts:725-747`). There is one per clone, keyed by clone
id, as the shared walk is today (`runtime.ts:2711`).

```ts
type AgentKey = { readonly session: string; readonly agent?: string };

interface RepositoryClaims {
  register(agent: AgentKey, checkout: CheckoutRoot, why: "start" | "call" | "named" | "isolated"): void;
  /** Releases every checkout the session's agents hold (suspension, end, replaced native session). */
  release(session: string): void;
  dispatched(child: AgentKey, by: AgentKey): void;
  callBegan(agent: AgentKey, call: CallId, at: number, place: CallPlace): void;
  callEnded(agent: AgentKey, call: CallId, at: number, outcome: "ok" | "failed" | "interrupted" | "backgrounded"): void;
  backgroundEnded(agent: AgentKey, call: CallId, at: number): void;
  /** Claims from `provenance_claims`. */
  declared(claim: DeclaredClaim): void;
  claimsOn(change: ObservedChange): Claims;
  registered(): ReadonlySet<CheckoutRoot>;
}

interface CallPlace {
  readonly checkout?: CheckoutRoot;       // the effective folder's checkout
  readonly named: readonly string[];      // edit-tool files
  readonly targets: readonly string[];    // command write targets
  readonly dispatch: boolean;             // Agent / task tool
}
```

It holds what `NamedWrites` and each session's `ToolCallWindows` hold today: running calls, and finished calls: a
released session's for `RELEASED_CALLS_MS` after its release, past every read still due. Caps are `MAX_FINISHED_CALLS`
per agent, `MAX_KEPT_CALLS` and `MAX_NAMED_FILES` per clone. A call that reaches a checkout of another clone is recorded
in that clone's claims too (`claimsOfCheckout`).

Registrations landed apart from the claims, as **`CheckoutRegistrations`**
(`src/engine/code-rule/attribution/registrations.ts`): one for the daemon, on `RepositoryWorktreeWalks.registrations`,
keyed by session to physical checkout roots, so a checkout of another clone a session reaches is registered as it is.
The runtime registers the start folder's checkout as a session opens and releases all of a session's checkouts as it
closes or is suspended; the bridge registers each call's checkouts through the auditor's `workingCheckout`, which
applies `recordStartedWorktree`. `FolderPlaces` holds the watch of each registered checkout from its first
registration to its last release.

**`CheckoutReader`** (`src/engine/code-rule/attribution/checkout-reader.ts`, kept by `CheckoutReaders` on
`RepositoryWorktreeWalks.readers`): one per checkout sessions start in, at the checkout's top folder, made as the first
opens there and dropped as the last ends or is suspended. A session opened in a folder inside the checkout joins the
checkout's reader: its runtime names the checkout (`readerRoot`), the bridge keeps the reader's paths, relative to the
checkout's top, and turns them into the session's at its auditor and its runtime (`FolderPaths`, `folderAuditor` in
`attribution/folder-auditor.ts`). Such a session takes from the reader only the changes in its folder, those attributed
to it, and those of files whose text it holds. Its state is the bridge's `SourceDiscovery`: the tree last read
(`observed`, and `view` of the other worktrees it watches), the notice cursor, the Git view, first sight, the read
watermark and the tool calls of every session sharing it (each named by its session's prefix). A session that joins
takes the folder as last read and lists nothing. One that joins back from a suspension takes, for each file it held,
the text the change the reader handed meanwhile left (`#replayHanded`): as its agents' own where their claim decided
that change, else as another writer's, with no audit. Passes run through the first session still open
(`#readingOf`), so one leaving hands the reading on. Asks that arrive while a pass runs are the next pass's, together;
a turn or final boundary asks for a new whole read unless one is planned and has not begun scanning (`wholePreparing`).
Boundaries that arrive while it prepares share that read. A boundary also asks for a pass of each other checkout
the session works in that another session's reader reads. The checkouts no session starts in are read by the shared
walk of the other worktrees (`WorktreeWalks`), once for each reader watching them, and never one a reader reads. No walk
reads Rerail's own state (the session records' folder, the database and its journal files: the runtime's
`rerailState`), wherever it is kept. Each change is handed once, after Git's verdicts and first sight:
`CheckoutReaders.hand` keeps, by file, the `(stamp, digest after)` last handed and who it went to, which an edit tool's
own result and a rewind mark too (a result that read the file with no stamp matches by its digest), so a change two
readers find or a tool result already checked goes to no one again. `attribute()` is `RepositoryClaims.claimsOn`,
called once per handed change.

**Evaluators stay per session** (step 8 is optional). A writer's change goes to the writer session's evaluator, its
audit recorded `writer` with the agent as claimant. A tie goes to the first claimant's evaluator and is recorded once,
`tie`, with every claimant; every other claimant takes the text as its own at a revision of its own (`#adoptHanded`),
its evaluator too (`CodeRuleAuditor.adoptEdits`, routed by the checkout router to the native enforcer of each file's
checkout): the tied text goes into its native workspace, in turn with the edits it queued and with no audit, so a rule
that reads other files reads it; the file's next edit measures what it generated from the tied text, and brings the
tie's lines again where a newer revision dropped the tie's steer before the agent heard it, as for the session's own
edit. The tie's steer reaches it through its own runtime at that revision (`steerTied`). Sessions reading the folder
that did not make a claimed change keep its text as another writer's, with no audit. Attribution and claimants travel
with the edit to the audit's start (`CodeRuleEditBatch.attributed`). A change no agent claims goes to the evaluator of
the first session
reading the folder (the reader's earliest still open), in Log with `log_reason` `unattributed`, recorded `unattributed`
and owned by the repository, its running session in `recorded_by`; so does a change found in another checkout the
reader's sessions work in. A change claimed only by agents whose sessions no reader holds (suspended, ended, or still
opening) is audited once by that same evaluator, in its session's mode, and recorded for its claimants (`writer`, owned
by the claimant's session though it is closed, or `tie`). It steers none of the sessions reading the folder: its steer
goes to whoever holds each claimant's session in the daemon (`CheckoutReaders.own`, as the readers are the daemon's,
whichever runtime or engine service holds the session): queued by its runtime while its evaluator is still opening,
kept in the ledger's `owed` entry while it is suspended (taken back at its next event while the file still holds what
it held), and to none once it ended. One no open session's agent claims at a worktree's first read (its baseline,
which marks the record) stays another writer's to each session reading the folder, audited in Log only where its
evaluator held the session's text. A call's preimages in the session's ledger are keyed from the checkout's top, as
the reader names files (`preimagesFrom`); a ledger written before, of a session opened inside the checkout, keyed them
from its folder, and is read so.

**The quiet-file note** (C18). A session's agents wrote a file when its evaluator last audited their change of it;
another agent's change takes the file from them, a change no agent made does not. A change no agent claims to such a
file leaves a note on its reader for each of those agents, with the digest it left. The reader's first pass of its
folder begun after the note was made tells each agent once where the file still holds that digest, and drops the note
where it does not; a change no agent claims among that pass's keeps a new one. A file in another checkout, which that
pass does not read, is judged by the walk of the other checkouts that last read it, which runs behind each pass, so the
note comes as soon as for a file of the folder, not with that checkout's next walk. A note waiting asks its reader for
that pass once an answer to a result or a prompt of the agent's session has gone, so the note rides a later answer. It
is queued as Merge Assist's notes are (no rule ids, revision unbounded) and goes only with the answer to a call, a
result or a prompt, never a turn's end, a subagent's stop, a poll or a background send.

## Storage

One additive migration, columns added in place (no rebuild of a 1.5 GB `audits`), following `migrations.ts`'
damaged-row conventions:

- `audits.attribution TEXT NULL CHECK (attribution IN ('writer','tie','unattributed'))`.
- `audits.log_reason TEXT NULL CHECK (log_reason IN ('rule','approval','unattributed','rewind'))`.
- `audit_claimants(audit_id, session_id, agent_id, PRIMARY KEY (audit_id, session_id, agent_id))`. A writer audit keeps
  `session_id` and has one claimant row. A tie has `session_id` NULL and a row per claimant. Session views read
  through claimants. Since #1617 each row keeps its evidence: `basis` (`tool-call`, `edit-tool`, `command-target`,
  `in-checkout`, `reached-in`, `declared`) and `tool_call_id`, NULL for rows from before.
- `audits.origin` (#1617, `audit-origin-sources`): besides `scan`, where the change came from: `agent`, `git`,
  `rerail`, `unknown`, or `none` for a failure that checked no change. The CHECK is widened in place, so no row is
  rewritten: audits from before keep `ongoing`, which nothing writes now. `audits.git_operation TEXT NULL` holds Git's
  operation. The step raises the schema floor, since older builds count and list only `ongoing` audits as a session's
  work.
- `provenance_claims(session_id, agent_id, path, from_at, until_at, source)` and `sessions.dispatched_by`.
- `audit_violations.attribution`, copied by the insert, append and replace triggers (the step drops and recreates
  them).
- `rule_violation_rollup.last_steered_at`. Rollup rows come from every attribution, and every audit but a scan uses its
  rule set (`audit-unattributed-counted`, #1617, which fills both in for the unattributed audits a file holds).
- `ruleActivity` decides each key across all owners: declined, then steered, then Log only, and adds
  `unattributedViolations`, the violations only unattributed audits found, which `violations` counts too.
  `ui/derive.js` stops deriving "steered" as the remainder.
- Backfill: ongoing audits with `session_id IS NULL` become `unattributed`. Session-owned Log audits of another
  writer's change cannot be told apart and stay NULL; the changelog says so.
- API and MCP: `audits_list` and `/api/violations` return `attribution`, `logReason`, `claimants`; `rules_activity`
  returns `unattributedViolations`; new `provenance_claims_add` and `provenance_dispatch`. Remote outbox and support
  bundle projections too.

## Order of work

Each slice is one pull request that builds and passes on its own and flips its key in
`test/engine/attribution/support/slices.ts`. Refactors and behaviour changes go in separate commits.

0. **`boundary`** (a refactor, no behaviour change). Move tool-name and result knowledge into the adapters:
   `effect` on calls, `reported` on results, `provenance` in each profile, pure translators for OMP and Pi,
   `editsHooked: "detect"` in place of `observedFileWrite`. Delete `generatedEditPaths`, `isCommandTool`,
   `PATH_LIKE_KEY`, `patchPaths` and the host switch in `#finishCall` from the core. Switch the scene to facts.
1. **`claims`**. Land #1196 and #1197. Move `NamedWrites` into `RepositoryClaims`, runtime-owned, keyed by clone id.
   Register calls made while the evaluator opens; interrupted calls name nothing. Add the command parser (effective
   folder, write targets) and ranks 1–3 with the home preference. Ties are still two audits here.
2. **`agents`**. `AgentKey` throughout the registry, `agentId` on deliveries, the hook adapter's per-agent hand-off,
   `SubagentStart`/`SubagentStop` events, dispatch calls as non-claimants. OMP and Pi subagents checked.
3. **`provenance`**. The `CLAUDE_ENV_FILE` write and inherited-session read, `sessions.dispatched_by`, background-task
   claims from `run_in_background` and `background_tasks`, `provenance_claims` with its API, CLI and MCP.
4. **`figures`**. The storage change above, the API, MCP and dashboard, `log_reason` at every Log run.
5. **`registered`**. Registrations and the watch set from `registered()`. Delete the repository-wide discovery
   (`#listedWorktreeRoots`, eager `placeWorktrees`, the Git registry watches and notices, the `WatcherWalk.registry`
   contract). Bound `FolderPlaces` watches by registration. Keep `recordStartedWorktree`'s checks, called on
   registration, and `WorktreeLooks.ignoresOf`.
6. **`oneReader`**. One `CheckoutReader` per folder sessions start in, sharing `SourceDiscovery`'s walk; the shared
   walk reads only checkouts no reader reads; `attribute()` runs once per change; a tie is one audit with claimants.
   `#claimOwnWrites`, `#recorders`, `#unclaimed`, `#judgedElsewhere`, `records` and `unrecorded` go, and with them the
   per-session call windows' attribution (`ToolCallWindows.ranDuring`, `answered`).
7. **`unattributed`**. Audit unattributed changes in registered checkouts, label them, send the quiet-file note.
8. **Harness reports** (spike A as reframed, spike D for Codex), with their case. Then a shared evaluator per checkout,
   only if memory still calls for it.

## Risks

- **A command the parser cannot read.** A script that writes without naming its output, run while another agent's
  command runs in the same checkout, is a tie. Fewer ties need registered provenance (`rerail provenance claim`, a
  wrapper that calls it) or the agents' edit tools; Rerail does not push agents toward either (C19).
- **A background process outliving its task record.** A process started with `&` inside an ordinary command, not
  `run_in_background`, is invisible once the command returns. Its writes are unattributed unless a program registers
  them.
- **Subagents on hosts without `agent_id`.** Codex reports none, so a Codex subagent's claims are its session's. OMP
  and Pi are checked in slice 2.
- **Delivery for ties.** Steer staleness is per session revision (`runtime.ts:2040-2080`). Each claimant's evaluator
  takes the tied text as its own (`adoptEdits`), its native workspace included.
- **A wrong registered claim.** Additive only and capped at rank 3: it can cause a tie, not a dodge.
- **Watch budget on Linux.** One inotify set per registered checkout instead of per listed worktree: fewer folders,
  shared by agents.

## Running the suite

```sh
npm run engine:pull    # or build:native; or RERAIL_ENGINE_PATH=<engine>
nice -n 19 npx vitest run test/engine/attribution
```

`support/attribution-scene.ts` is the only file that names the engine's insides: runtimes, `RepositoryWorktreeWalks`,
`CodeRuleBridge.settleWorktreeWalk`, the `subagent-stop` event and the `provenance_claims_add` operation the slices add.
A slice that moves those changes `scene()`, not the cases. A case that waits on a slice runs as `it.fails` until the
slice is marked landed; if the behaviour arrives first, the case fails, so a slice cannot land unmarked.
