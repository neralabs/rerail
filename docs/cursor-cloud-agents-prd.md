# Cursor cloud agents: PRD

**Document type:** Product requirements, in progress. The issue log at the end stays open while more problems come in
from the field.

**Status:** In progress on branch `jeffreysnell/cursor-cloud-agents`: R1, R2, R3 and R6 built; stage 2 of the test plan
not run yet.

## Problem

A customer ran Rerail with a Cursor cloud agent. The agent wrote a file (`/rerail-show-me` wrote `rerail-show-me.js`).
No hook ran, the daemon received nothing, the database stayed empty (0 sessions, 0 events), no steer went out, and the
dashboard showed the repository's rules but no session. The same demo works with a local Cursor IDE agent.

We have no access to the customer's account and no transcript from the run. The cause below comes from Cursor's
documentation and Rerail's code, not from the customer's logs.

### Cause

Rerail registers its Cursor hooks only in `~/.cursor/hooks.json` (`planCursor` in
`src/setup/harness-registration.ts`). Cursor cloud agents never load user hooks. They load only project hooks
(`.cursor/hooks.json` in the repository) and, on Enterprise plans, team and enterprise hooks
([Cursor hooks: cloud agent support](https://cursor.com/docs/hooks#cloud-agent-support)).

### What Cursor cloud agents do and don't run

From [Cursor's hooks docs](https://cursor.com/docs/hooks#cloud-agent-support), against the eight events Rerail
registers (`hooks/cursor.json`):

| Rerail hook | Runs in cloud agents |
|---|---|
| `preToolUse`, `postToolUse`, `postToolUseFailure` | Yes |
| `beforeSubmitPrompt`, `afterAgentResponse`, `stop` | Yes |
| `sessionStart` | No: deferred, since a cloud agent can start in a read-only environment |
| `sessionEnd` | No: cloud agents have no editor-session boundary |

Also from the same page:

- Hooks don't run during a cloud agent's early exploratory turns in a read-only environment. They start once the agent
  has a writable environment.
- Project hooks run from the project root.
- Hooks from every source run, and Cursor merges their answers.
- Self-hosted pool workers are different: they run user hooks from the worker's home, and fire `sessionStart` and
  `sessionEnd` when a session claims and releases the worker.

Seen on real cloud agents (2026-11-27 to 2026-11-30, stage 2), against the docs. Cloud agents come in two kinds, and
they run different hooks:

| | A continuing chat | A new agent's opening prompt |
|---|---|---|
| VM | Lives across turns: `/tmp`, the home folder, the daemon and its database stay | Gone once the turn ends; a follow-up, accepted only then, boots a new VM with an empty home |
| `beforeSubmitPrompt` | Fires at each turn's start, with the prompt's text | Doesn't fire: that prompt's text never reaches the VM (CC-6) |
| Tool hooks | `preToolUse`, `postToolUse` for every tool; `postToolUseFailure` | `preToolUse`; `beforeShellExecution`, `beforeReadFile`, `afterFileEdit`, `afterAgentThought` |
| Turn hooks | `afterAgentResponse` (the final text), `stop` (`status`, `loop_count`, token counts) | Not seen yet |

Rerail registers `preToolUse`, `postToolUse`, `postToolUseFailure`, `beforeSubmitPrompt`, `afterAgentResponse` and
`stop`, so it gets every hook a continuing chat fires. Also seen:

- `subagentStart` and `subagentStop` didn't fire. A subagent's hooks come under its own `conversation_id`, so one VM's
  hooks can belong to several sessions.
- MCP tools arrive as `preToolUse` and `postToolUse` with `tool_name` `MCP:<name>`, and `tool_output` is
  `{"redacted":true,…}`.
- `/proc/sys/kernel/random/boot_id` is the host's, not the VM's: two agents printed the same one. A wiped `/tmp` says a
  VM is new.
- Hooks start once the VM is writable: a continuing chat's first hook came about 40 s after the kernel started.
- **`.cursor/hooks.json` is read once, as the VM boots.** A file written after that was never read, in that turn or
  the next (2026-11-30). So the hooks have to be in the Build, written by `install`.
- **Cursor builds `install` from the default branch only.** Another branch can only be built as a draft, which no
  agent starts from. A repository whose `.cursor/environment.json` isn't on its default branch gets no Build.
- **Booted from a Build, the VM didn't run `start` in the agent's branch:** a script only that branch had never ran,
  where it ran at every boot without a Build. `rerail start --cursor-cloud` lives in the home folder, so it doesn't
  depend on the branch.
- **An agent's `Write` fires `preToolUse`, `afterFileEdit` and `postToolUse`**, in a new agent's turn and in a
  follow-up turn alike; `postToolUse`'s `tool_output` is `{"file_path":…,"success":true}`, without the file's text.
- **A file the agent's VM writes again to its artifacts folder comes back more than once:** the latest under its own
  name, each earlier upload as `<name>.<time>.<id>.conflict.<ext>` (2026-11-30). A reader of the artifacts takes the
  file under its own name. What the turn's last hook (`stop`) copies may not come back at all: once, the payload log
  copied with its `stop` line arrived and a file the same hook copied next did not.

### What Rerail does today without `sessionStart` and `sessionEnd`

| Job | Today | Code |
|---|---|---|
| Record the agent's session | Already works: the agent's first event opens its session in Rerail, under the agent's own session id | `runtime.ts:1622` |
| Close a session | The idle sweep closes quiet sessions, checked every 60 s | `engine-service.ts`, `closeIdleSession` |
| Wait for the daemon | **Only `sessionStart` waits.** Any other hook that finds no daemon answers `{}` at once, logs the event as lost, and starts a daemon in the background. | `hook-host.ts:182`, `:399` |
| Tell the model the rules (session note) | Sent with the `sessionStart` answer | `cursorHookOutput` |

## Goal

A Cursor cloud agent working in a repository where Rerail is set up is recorded, checked and steered from its first
event on the VM, just like a local Cursor IDE agent.

## Non-goals

- A mode that runs without hooks. Steers reach the model only through a hook's answer.
- Starting or opening a session. The Cursor cloud agent starts its own session; Rerail only monitors it.
- Changing local Cursor. Nothing in this work writes to a developer's machine or changes their `~/.cursor/hooks.json`.
- Committing Rerail hooks to the customer's repository. The hooks file is written on the VM only.
- Self-hosted pool workers. They already fire user hooks, `sessionStart` and `sessionEnd`.
- Windows cloud VMs.

## Design

The environment script that Cursor runs when the container starts calls one Rerail command. That command prepares the
VM so the agent's hooks reach a running daemon. The agent starts its own session, and Rerail records it from the
agent's first event, under the agent's own session id, as it already does.

```mermaid
sequenceDiagram
  participant Env as Cursor environment script
  participant CLI as rerail start --cursor-cloud
  participant D as Rerail daemon
  participant C as Cursor cloud agent
  participant H as cursor-hook.js
  Env->>CLI: container start
  CLI->>CLI: write .cursor/hooks.json, exclude it from git
  CLI->>D: start daemon, wait until it answers
  CLI->>CLI: record cloud-mode marker
  C->>C: starts its own session
  C->>H: preToolUse / postToolUse / ... (no sessionStart)
  H->>D: event (first one opens the agent's session in Rerail)
  D-->>H: deliveries (session note on first postToolUse, steers)
  H-->>C: answer
```

## Requirements

### R1. `rerail start --cursor-cloud`

Run from the checkout by Cursor's environment script when the container starts. In order:

1. Starts Rerail in the checkout, as `rerail start` does.
2. Writes Rerail's Cursor hook entries into `<checkout>/.cursor/hooks.json` (with this VM's absolute paths: the same
   entries `planCursor` writes to `~/.cursor/hooks.json`, merged into any entries already there) and Rerail's
   `/rerail-*` command files into `<checkout>/.cursor/commands/` (the same files local Cursor writes to
   `~/.cursor/commands/`, leaving any non-Rerail command file with the same name untouched and removing retired Rerail
   command files).
3. Keeps those files out of git (never excluding `.cursor/commands/` wholesale, so the repository's own commands stay
   tracked):
   - untracked: adds `.cursor/hooks.json` and each managed `.cursor/commands/<name>.md` to `.git/info/exclude`;
   - tracked (the repository commits its own file): `git update-index --skip-worktree <path>`.
4. Starts the daemon and waits until it answers, as the `sessionStart` hook waits today.
5. Records the cloud-mode marker where every hook of this checkout reads it. It is a file, not an environment
   variable: we don't know that variables exported by the environment script reach hook processes.

It opens no session. It must be idempotent: running it again on a container restart rewrites nothing that is already
right.

### R2. Hooks in cloud mode

When the marker is there:

- Every hook waits for the daemon the way `sessionStart` does now (`startsSession` behavior in `hookDaemon`), so no
  event is dropped while the daemon boots or restarts. That start is not cut at the hook's deadline, so once one fails,
  the hooks of the next minute answer at once, as on a person's machine, and start the daemon in the background.
- Events keep the agent's own session id (`session_id`, else `conversation_id`), as today.
- The prompt that starts a new agent, or that boots a new VM, fires no `beforeSubmitPrompt` (CC-6). When a session's
  start is recorded by any other hook, a placeholder prompt follows it, saying Rerail could not record that prompt.
  The placeholder is marked `captured: false`: conversation rules don't check it, it never becomes the session's
  title, and rule evidence never reads it as a correction. The session is set up as a `beforeSubmitPrompt` would set
  it up: its text comes from its hooks, never from a transcript.

### R3. Session note

The note that `sessionStart` normally returns goes out with the first `postToolUse` answer in each of the agent's
sessions. `cursorHookOutput` already combines a note with steers for `postToolUse`. It goes out once per session.

### R4. Session end

There is no `sessionEnd` in the cloud. The idle sweep closes the agent's session once it goes quiet. Any later event
reopens it, as today.

### R5. Local machines are unchanged

Without the marker, every hook behaves as it does today. Developers' local Cursor never sees the VM's hooks file,
since it is never committed (R1.3). The marker is for every Cursor hook of the Rerail home, so `--cursor-cloud` on a
person's machine puts its Cursor hooks in cloud mode too; the uninstall removes the marker.

### R6. Set-up in one command

Today the platform engineer had to paste three `rerail setup` runs:

```sh
npx -y @neralabs/rerail@latest setup --relay --agents claude-code --repo "$PWD" --answer allow && \
npx -y @neralabs/rerail@latest setup --relay --agents claude-code --repo "$PWD" --answer pick-myself && \
npx -y @neralabs/rerail@latest setup --relay --agents claude-code --repo "$PWD" --answer choose \
  --packs react@0.1.12,rerail-pack-team@0.1.0
```

Why it takes several runs (`src/cli/repository-setup.ts`):

- Set-up without a terminal is built for a coding agent to relay: each run answers one question and stops at the next
  (`--relay`, or no TTY). `--answer` takes one value.
- Agreeing that Rerail may read sessions is itself an `--answer` (`allow`). It uses up the run's one answer
  (`approveSessions`), and the same run deliberately doesn't count `--repo` as the go-ahead to read the repository
  (`runSetup`, `request.answer !== "allow"`). So the first run always stops at the next question.
- The second run, `pick-myself` without `--packs`, only prints the pack list and stops. With `--packs`, the same answer
  installs those packs and starts in one run (`pickPacksMyself`; test `repository-setup.test.ts:444`). So two runs
  are enough today, but no script can do it in one.

Requirement:

1. A flag that agrees to session reading without using up `--answer`, e.g. `--allow-sessions`. It records the
   agreement as `--answer allow` does, and the run goes on with its own `--answer`, `--repo` and `--packs`.
2. With that flag, a folder named with `--repo` in the same command is the go-ahead to read it, as it is in any other
   run that names one.
3. A run started for a script fails with a non-zero exit when it would stop at a question, and the message names the
   flag that answers it. An environment script must not pass with Rerail half set up.

The environment script's set-up then becomes one command:

```sh
npx -y @neralabs/rerail@latest setup --agents cursor --repo "$PWD" --allow-sessions \
  --answer pick-myself --packs react@0.1.12,rerail-pack-team@0.1.0
```

`--relay` isn't needed there: without a terminal, set-up already uses the agent lane. On a cloud VM, `--agents cursor`
only writes `~/.cursor/hooks.json`, which cloud agents ignore. The hooks that run there come from R1.

## Acceptance criteria

1. **Cold start:** on a VM with no daemon running, `rerail start --cursor-cloud` leaves a running daemon, a hooks file
   with all eight events, no session, and a clean `git status`.
2. **No `sessionStart`:** a simulated cloud run that sends only `preToolUse`, `postToolUse` and `stop` gets every event
   recorded under the agent's session id, and a rule violation in an edit is steered.
3. **Boot race:** a `postToolUse` that arrives while the daemon is still starting is recorded and checked, not
   logged as lost.
4. **Session note:** the first `postToolUse` answer in the session carries the note; later answers don't.
5. **Idempotent:** running the command twice changes nothing on the second run.
6. **Existing hooks:** a repository that commits its own `.cursor/hooks.json` keeps its entries; Rerail's are added, and
   `git status` stays clean.
7. **Local unchanged:** without the marker, the existing Cursor hook tests pass unchanged.
8. **On a real cloud VM:** one end-to-end run on our own Cursor cloud account, with the environment script calling the
   command, shows the agent's session on the dashboard and a steer for a planted violation.
9. **One-command set-up:** on a machine where session reading was never agreed, the R6 command installs the packs,
   starts Rerail in the repository and exits 0, in one run.
10. **Set-up fails loudly:** the same command with a missing or bad value (no `--packs`, an unknown pack, a version
    that doesn't exist) exits non-zero and names what to fix.

## Pre-merge test plan

Three stages, in order. A stage that fails stops the PR.

### Stage 1. Automated

Acceptance criteria 2–7, 9 and 10 as tests in the existing suites (`test/hosts/cursor/`, `test/cli/repository-setup.test.ts`,
`test/harness/`). The simulated cloud run feeds hook payloads to `runCursorHook` with no `sessionStart`, starting with a
`postToolUse` while no daemon runs.

```sh
nice -n 19 npx vitest run test/hosts/cursor test/cli/repository-setup.test.ts test/harness
```

### Stage 2. The PR's build on a real Cursor cloud VM

**Automated: the Cursor cloud workflow.** `.github/workflows/cursor-cloud.yml` makes runs A and B below on this
repository, against the branch's own commit: an agent starts through Cursor's Cloud Agents API (`run-agent.mjs`), sets
Rerail up from the checkout (`ci-vm.sh`) and approves a planted rule, `cloud-ci-marker`; its opening prompt writes
`cloud-ci/greet.ts` with the rule's marker, and a follow-up turn adds the marker again. The VM's hook payloads, build
times, `git status`, Rerail's database and session ledgers come back as the `cursor-cloud` artifact (`log-hook.sh`), and
`check-run.mjs` fails the job on what they show. It runs on demand on any branch (`gh workflow run cursor-cloud.yml
--ref <branch>`), and on pushes that change the cloud path to main or to a branch named `<owner>/cursor-cloud-…`, a
pull request's included. Each run spends agent tokens, so it runs on no other pull request, one run at a time across
the repository, and it is no required check.

| Check | Passes when | From |
|---|---|---|
| hooks | Cursor ran the Build's hooks: `preToolUse` and `postToolUse` for a `Write` of `cloud-ci/greet.ts` | `cursor-hook-payloads.jsonl` |
| session | The agent's id is a `cursor` session with exactly one `session-start`, then a `user-prompt` placeholder (`captured: false`, CC-6) before any `call` | `rerail.sqlite`, `events` |
| writes | Each logged `Write` has its `call` and `result`, by `tool_use_id` | both |
| turn 2 | A `user-prompt` holds the text `beforeSubmitPrompt` sent; still one `session-start` and one placeholder | both |
| set-up | The last boot in `times.txt` ran every `step` of `ci-vm.sh` and reached `ready` | `times.txt` |
| commands | All 10 `/rerail-*` command files exist in `.cursor/commands/` and each is listed in `.git/info/exclude` | `cloud-commands.txt` |
| git status | Nothing after set-up; at the last turn's end, nothing but `cloud-ci/` | `git-status.txt`, `git-status-turn-end.txt` |
| slash command | Turn 3 sends `/rerail` and Cursor Cloud natively expands it into a `session cursor` call without reading `.cursor/commands/rerail*` | `cursor-hook-payloads.jsonl` |
| steer | A `steering-delivered` receipt names `cloud-ci-marker`: the steer was in a hook's answer | `rerail.sqlite`, the ledgers |

The steer check is reported, not enforced, until CC-8 is fixed: set `RERAIL_CLOUD_ENFORCE_STEER` to `"1"` in the
workflow's "Check what the agent's VM recorded" step, and it fails the job too. Whether the agent quotes the steer in
its reply, and the reply's set-up line, are the model's words, so they are only reported (`INFO`). The session note
(R3) is not checked: the hook log holds what Cursor sent, not Rerail's answers.

**Reading a failure.** The job's summary and the artifact's `check.txt` hold one `PASS` or `FAIL` line per check, with
its evidence. To look closer, download the artifact and run the checker on it:

```sh
gh run download <run-id> -n cursor-cloud -D cursor-cloud
node --disable-warning=ExperimentalWarning scripts/dev/cursor-cloud/check-run.mjs cursor-cloud
```

- `FAIL run: no agent ran`: the driver failed before it created the agent (Cursor's API refused or dropped the
  request, or no Build got ready); the "Run the agent" step's log says which, and `api/` holds what Cursor answered.
  Nothing about Rerail was tested: run it again.
- Every check fails, `VM artifacts: none`: set-up never wrote `ready`, so no hook copied anything. The `INFO run-N
  reply` lines give the step that failed, and `run-N-reply.md` the end of `start.log`.
- `hooks` fails alone: the VM did not boot from a Build with the hooks file (`api/active-build.json`), or the agent did
  not write the file (`run-1-reply.md`).
- `session`, `writes` or `turn 2` fail: Rerail's hook dropped or misread events. `hook-failures.jsonl` and `daemon.log`
  are in the artifact; the payload log has what Cursor sent.
- `git status` fails: set-up or Rerail left a change in the checkout; the evidence names the file.
- `steer` fails: compare the violations' mode (`log` means the rule ran in Log) with CC-8.

Runs C–F below and stage 3 are still run by hand.

**Build the package from the PR branch.** `env-matrix.yml` builds the same package a release ships (`package.yml`) and
uploads it as the `rerail-package` artifact: core and the six engine tarballs.

```sh
gh workflow run env-matrix.yml --ref <pr-branch> -f environments=ubuntu-24.04-x64
gh run download <run-id> -n rerail-package -D bundle
```

On a branch, the run ends red: Azure accepts its sign-in only from the branches it trusts, so "Stage the package" and
"Sweep leftovers" fail. The package is built before that, and `rerail-package` is uploaded all the same. Run
46060382580 built this PR's 0.2.2. The core tarball's `npm-shrinkwrap.json` pins each engine's checksum, so the core
and engine tarballs have to come from the same run.

**A test repository of our own**, never the customer's, with:

- the packs the customer uses, and a rule with a violation we can plant on request;
- the core tarball and the engine tarball for the VM's processor (check `uname -m` on a cloud agent first) committed
  under `.rerail-pr-bundle/`;
- `scripts/dev/cursor-cloud/install.sh` copied in, and a `.cursor/environment.json` of

  ```json
  {
    "install": "RERAIL_PR_BUNDLE=.rerail-pr-bundle RERAIL_PACKS=<id@version,…> ./install.sh",
    "start": "~/.rerail/bin/rerail start --cursor-cloud"
  }
  ```

  The script serves the bundle from a Verdaccio on the VM for set-up only (as `start_registry` in
  `scripts/host/azure/guest.sh` does), runs the R6 command and `rerail start --cursor-cloud`, then stops Verdaccio and
  takes it out of `~/.npmrc`: a Build keeps disk state only. Without `RERAIL_PR_BUNDLE` it installs from npmjs, which
  is run F.
- a temporary payload logger in the repository's own `.cursor/hooks.json`, e.g.
  `{"command": "sh -c 'cat >> /tmp/cursor-hook-payloads.jsonl; echo {}'"}` on every event. It answers open
  questions 1 and 4, and covers acceptance criterion 6, since the file is then tracked.

**Runs**, each started as a new cloud agent from the active Build:

| Run | Do | Check |
|---|---|---|
| A. First prompt | First prompt asks for an edit with the planted violation | Session recorded under the agent's id; events > 0 (the customer had 0); the steer is relayed in the chat; the session note is in the first `postToolUse` answer. Whether a `user-prompt` event exists for this prompt answers open question 2. |
| B. Follow-up | Second prompt in the same chat | Same session; new events in the same database; a `user-prompt` event with the prompt's text; no second note. After a new agent's opening prompt the follow-up boots a new VM instead: there, check that the new daemon records the prompt's events |
| C. Daemon down | In one turn: the agent runs `rerail daemon stop`, then makes an edit | The edit's event is recorded once the daemon is back, not logged as lost (R2) |
| D. PR | The agent opens a PR | The diff has no Rerail hook entries and no `.cursor/hooks.json` change; `git status` was clean before the PR |
| E. Second agent | A new agent from the same Build | Works without the install step running again (`start` runs on every boot) |
| F. Customer's script | `install` with exactly the command we'll send the customer | Same as run A |

Check the database from the agent's terminal (`rerail status`, and session and event counts in
`~/.rerail/rerail.sqlite`), and the dashboard through the agent's remote desktop.

### Stage 3. Local Cursor still works

On a Mac, install the same bundle through a local registry (`scripts/dev/rerail-smoke.sh` packs and publishes this
way), run set-up without `--cursor-cloud`, and run a local Cursor IDE agent in the test repository. Check that:

- sessions, steers and the session note at `sessionStart` work as before;
- no `.cursor/hooks.json` is written to the repository;
- every event is recorded once.

Not used for PR testing: publishing a preview to npm's `next`. A release needs approval and moves `next` for everyone
who follows it (docs/release.md).

## Risks

- **Hooks-file load timing.** If Cursor reads `.cursor/hooks.json` before the file is written, the hooks only apply
  after Cursor reads it again. Writing the file in `install` rather than `start` would avoid this, since the Build
  captures it before any agent boots (open question 1). Run A checks it.
- **Every hook waiting on the daemon.** A daemon that is down then delays a tool call by a start, which waits up to
  `START_TIMEOUT_MS` per stage and is not cut at the hook deadline, where today only `sessionStart` waits. A start that
  fails stops these waits for a minute (`WAITED_START_RETRY_MS`), so a daemon that keeps failing doesn't stall every call.

## Open questions

1. ~~When does Cursor read the project `.cursor/hooks.json` relative to the environment script?~~ A file written in
   `install` is in the Build and loaded: on 2026-11-27 both the payload logger and Rerail's entries ran on every agent.
   Whether a file written only in `start` would be loaded was not tested; the test kit writes it in `install` too.
2. ~~Does `beforeSubmitPrompt` fire on the VM?~~ In a continuing chat, yes: at each turn's start, with `prompt` (the
   full text), `attachments` and `composer_mode`. For a new agent's opening prompt, no (CC-6).
3. ~~Which environment step runs on every container start?~~ Answered by
   [Cursor's environment docs](https://cursor.com/docs/cloud-agent/setup): `install` runs when Cursor creates a Build,
   which keeps disk state only, with no running processes or exported variables. `start` runs after every agent boots
   from a Build. Set-up goes in `install`; the daemon has to start in `start`.
4. ~~Which fields do cloud hook payloads carry?~~ A `preToolUse` (2026-11-27, Cursor `1.0.0`): `conversation_id` and
   `session_id` (the same `bc-…` id), `generation_id`, `model`, `tool_name`, `tool_input`, `tool_use_id`,
   `hook_event_name`, `cursor_version`, `workspace_roots` (`["/agent/repos/<repo>"]`). `cwd` is `""`, and
   `user_email` and `transcript_path` are `null`. The adapter already falls back from an empty `cwd` to
   `workspace_roots` (`cursorWorkspace`).
5. Ship behind an internal-testing gate (`RERAIL_EXPERIMENTAL_…`, as [headless scan](headless-scan.md) does) until
   acceptance criterion 8 passes?
6. ~~Can set-up and `rerail start --cursor-cloud` be one command?~~ No: they run in different steps (open question 3).
   ~~Should the hooks file be written in `install` rather than in `start`?~~ In `install`: a VM reads it only as it
   boots (see "What Cursor cloud agents do and don't run").
7. ~~Should a cloud session's `stop` carry the steers still held at a turn's end?~~ Yes. On a cloud VM (the
   `cursor-cloud.json` marker), `stop` answers with the held steers as Cursor's `followup_message`, whether or not the
   missed-steer digest experiment is on, up to the same follow-up bound (`CURSOR_FOLLOWUP_LOOP_LIMIT`). Each steer
   goes out once: one given at `stop` doesn't come again at the next `postToolUse`, and one given at a `postToolUse`
   doesn't come again at `stop`. A run the person aborted, or one that failed (`status` other than `completed`), gets
   no follow-up, since Cursor submits it as the person's next message and would start the agent again: its steers wait
   for the next `postToolUse`. A person's machine is unchanged: there `stop` carries steers only with the digest on.
   What stays open is the cold start itself (CC-8): `stop` carries only what the checker has found by then.

## Issue log

Add new issues here as they come in. Each one is either covered by a requirement above or stays open.

| ID | Issue | Covered by | Status |
|---|---|---|---|
| CC-1 | Cloud agents don't load `~/.cursor/hooks.json`, so no Rerail hook ran on the VM (the customer incident) | R1.2 | Open |
| CC-2 | `sessionStart` and `sessionEnd` don't fire in cloud agents | Sessions already open on the first event; R4 | Open |
| CC-3 | Without `sessionStart`, the first hooks find no daemon and their events are dropped while it boots | R1.4, R2 | Open |
| CC-4 | The session note is only sent at `sessionStart`, so a cloud agent never gets it | R3 | Open |
| CC-5 | Hook entries hold machine-specific absolute paths, so they can't be committed for both cloud and local use | R1.2, R1.3 (VM-only file) | Open |
| CC-6 | A new cloud agent's opening prompt never reaches the VM: `beforeSubmitPrompt` doesn't fire for it. Prompts in a continuing chat do | Open question 2; R2: a placeholder prompt stands in for it on the dashboard | Confirmed; the prompt's text can't be recovered (`transcript_path` is `null`), so Rerail records a placeholder in its place |
| CC-7 | Set-up in a script needs several `npx` runs: session agreement uses up the one `--answer`, and every run stops at the next question | R6 | Open |
| CC-8 | No steer reached the agent for a planted violation (runs A and E on 2026-11-27, and the CI runs of 2026-11-30) | Two causes. (1) The test's rule: a rule in `.rerail/rules` runs in Log until a person approves it (`rerail rules approve`), so every planted rule was recorded and never steered; the test now approves its rule, with Cursor's `CURSOR_AGENT` and `AI_AGENT` cleared for that command: `rules approve` refuses a coding agent's shell and the agent runs the set-up, so its first try failed and that run's set-up never got ready (CI run of 2026-11-30 at 2703224196). (2) A cold start in a large repository: a new VM's code-rule checker is still opening at the agent's first edits, Rerail doesn't wait for it, so those edits are checked later and their steers held for a later `postToolUse`, which a turn may not have. In a small repository the same cloud hooks steer in the edit's own `postToolUse` (container run, 2026-11-30). With the rule approved, CI run 46518983374 (2026-11-30) steered in this repository too: each turn's `Write` got the steer in its own `postToolUse` answer, and the agent quoted it. There the checker was still opening at the first hook (`code-rules-pending`) and open by the first `Write` 7 s later, after the set-up the agent runs as its first step; an agent that edits sooner would still meet (2). A cloud session's `stop` now carries the steers held by then (open question 7), so a steer found before the turn ends reaches that turn. Still open: the checker opening late. Until it opens, Rerail holds no steer for those edits, so a short first turn on a new VM can still end with none. Opening the checker in `install`, so a VM boots with it open, is the fix left to decide | Open: (1) fixed in the test; (2) `stop` carries held steers on a cloud VM; since the fix for #623, a session's first edit also waits up to 20 s for the checker to open and is steered in its own `postToolUse`; a cold start that takes longer is still open, and the CI's steer check is reported, not enforced, until it is fixed |
| CC-9 | Cursor sends `postToolUseFailure` with an empty `tool_use_id` (a Read of a missing file, continuing chat). The hook threw on it: the failure was not recorded, the hook failure log got an entry, and the call stayed open until the turn's end | The hook keeps each open call's id by its tool and input, and forgets it once the call's result or failure arrives; such a failure takes the latest open match's id (`cursor-tool-calls.ts`); one with no match is recorded under an id of its own | Fixed |
| CC-10 | Cursor sent a `preToolUse` Read, a `postToolUseFailure` with the same `tool_use_id`, then a `preToolUse` Write with that id again | A test against a running daemon (`cursor-cloud-hooks.test.ts`) shows the Write is still checked and steered in its own `postToolUse`: the code-rule bridge ends the Read's call at its failure, before the Write's begins. The test stays as the guard | Checked: no loss |
| CC-11 | `rerail rules show <id>` said "there is no rule" for a rule in the worktree's `.rerail/rules`, which `rerail packs list` lists (pack `worktree`) | `rules show` reads the worktree's own rules too, and says the rule changes in its file and runs in Log until approved | Fixed |
| CC-12 | `/rerail-*` commands didn't appear in Cursor on a cloud agent: set-up wrote commands only to `~/.cursor/commands/` (ignored by cloud agents) and installing mid-session didn't reload commands in the running session | R1.2, R1.3: `rerail start --cursor-cloud` writes Rerail's `/rerail-*` commands into `<checkout>/.cursor/commands/` (leaving non-Rerail files untouched) and excludes each managed file in `.git/info/exclude`; written in `install` (Build time) so new sessions boot with them, and set-up's summary/tips explicitly tell users to open a new session (or reload/restart Cursor) | Fixed |
