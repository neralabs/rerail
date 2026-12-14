# 0782. A daemon stop loses no event a session sends, and the daemon's environment holds nothing of a session's Git

Status: built. Builds on 0778 (the daemon runs Git on the person's `PATH`) and on the untaken events of a daemon that
does not read (`untaken-events.ts`).

## Intro

On the machine that showed it, the person ran `rerail daemon stop` at 14:00:52; at 14:01:00 a background agent's hook
found no daemon and started one; for four minutes 174 hook events failed and the status line showed nothing; one agent
went unchecked for twenty minutes. Its pieces, each read in the code:

- **The first hook after a stop lost its event.** A hook that finds no daemon logged the event lost and started one in
  the background (`lostEvent`, `src/harness/hook-host.ts`). A daemon that runs but does not read already gets the
  event left in the home's untaken folder, and checks it when it reads again.
- **The stop ends the session records and says nothing of them.** Dispose closes every open session
  (`RerailRuntime.dispose`), and `#markClosed` gives each record an end, though the sessions run on; `rerail daemon
  stop` said only `Rerail daemon stopped.` A session still running opens again at its next event (`openSession` sets
  `ended_at` back to null), so what it lost was that next event (above) and the person's view of what happens.
- **The session's Git variables became the daemon's.** A daemon a session launches got the session's whole
  environment but `PATH` (0778), and every Git call the daemon makes inherits it (`gitEnvironment`,
  `src/engine/git.ts`): a session's `GIT_DIR`, `GIT_CONFIG_*` or `GIT_EXEC_PATH` applied to every session's Git. And
  0778 recorded the person's `PATH` only at a start of theirs: the stop-then-autostart above, on the first version
  with 0778, would still have run the worker's `PATH`, since no start of the person's had run yet.
- **The status line read no hook failure.** Claude Code's status line is the daemon's drawn file
  (`claude-status-files.ts`) or, beside a status line of the person's, the daemon's `presentation_get` answer
  (`claude-status.ts`); neither read `hook-failures.jsonl`, whose lines named no session.
- **`daemon.log` showed bursts of `rerail: a .rerail check was not recorded: The database connection is not open`
  before restarts.** `RerailEditChecks.close()` (`rr-edit-checks.ts`) only marks the checks closed. A check still
  waiting for the process's `.rerail` turn (`CheckoutRrSession`'s run, `this.#slots.take`) settles only when its turn
  comes, after the stop or heap-ceiling restart has let the session's child go; by then `dispose` has closed the
  runtime's audit store (`this.#audits.close()`), and its `interrupted` record throws. The runs after edits do not:
  leaving their queue settles their claim at once (`RrRunQueue.leave`, `claim.settle(LEFT_RUN)`), while the store is
  open, since `closeSession` closes each session's evaluator before `dispose` closes the store.
- **`could not drop what session <id> owed its agent: Invalid string length`** (Rerail 0.2.1, beside 611 hook
  failures `Kernel request failed (400): Invalid string length`): a session's ledger (`events.jsonl`) was read whole
  into one string, past V8's 536,870,888 characters, by every event that opened the session and by `#dropLedgerOwed`.
  Rerail 0.2.3 reads it a line at a time (`readSessionLedger`, #1103); no other read of a whole ledger remains
  (`support-bundle`'s steers read the same way).

Weighed:

- **An allow-list environment for every daemon start, and the Git path recorded at set-up** (the alternative the code
  reading of the report proposed). Keeps `HOME`, `USER`, `LANG`, proxies, `RERAIL_*` and Windows' own, drops the rest,
  and puts set-up's Git first. It closes more doors at once, but it changes the daemon of every person, every start:
  a variable a Git credential helper, an `ssh` agent (`SSH_AUTH_SOCK`), a Nix or asdf shim or a corporate proxy needs
  and the list forgot breaks Git or the update check for a start the person made themselves, and a Git path fixed at
  set-up misses the Git they install later (0778 weighed the record of a Git against the record of a `PATH`). The
  harm here came from a session's variables, so the session's launch is where they go.
- **Drop every variable a session set.** Nothing tells a variable the session set from one the person's shell gave
  it. `GIT_*` is the family Git reads to place a repository, read config and run programs, and the session's own.
- **Keep the session records open across a stop** (suspending each in `dispose`, so `#markClosed` writes no end).
  The owner rows then name a daemon that has exited; the next start's sweep (`endAbandonedSessions`) ends them anyway,
  at their last event plus the idle limit and at the latest at that start, and a session that never comes back would
  read as live until then. The record would say a session is watched while nothing watches it.
- **The status line counting every hook failure since the session's last event, whatever the session.** A quiet
  session would show another's failures. The failure log now names the session.
- **The status line reading the session's ledger's change time for its last event.** Cheap, but the ledger is the
  daemon's, and a reader of the presentation already has the database's own newest event.

## Decision

1. **A hook that finds no daemon leaves its event for the daemon it starts** (`leaveForStart`, `hook-host.ts`): the
   background start, then the event left in the home's untaken folder, scrubbed and without a tool's output as any
   left event, named for no daemon's pid (`NO_DAEMON`, pid 0), so no later hook takes it for one a running daemon left
   and skips asking it. The daemon that starts takes every event the folder holds at its start, in the order the hooks
   met them, before any event sent to it. An event that cannot be left (the folder at its 256 events or 16 MiB, one
   larger than a request, a write that fails) is logged lost: `no Rerail daemon was running, and …, so this event was
   not recorded`. Under `RERAIL_AUTOSTART=0` nothing is left, logged or started, as before. The `rerail events` stream
   is unchanged: it answers each event in its frame.
2. **The stop ends the records, and says so** (`STOP_ANSWERS.stopped`): `Rerail daemon stopped. A coding agent session
   still running is checked again from its next hook, which starts the daemon again (with RERAIL_AUTOSTART=0, once you
   run rerail daemon start).` With 1, that next hook's event is checked, not lost.
3. **A daemon a session launches takes none of the session's `GIT_*` variables** (`daemonEnvironment`,
   `sessionGitVariable`, `daemon-control.ts`), matched in any case for Windows, whether or not a `PATH` is recorded. A
   daemon the person starts keeps their environment whole, as before.
4. **`rerail daemon stop` the person runs records their `PATH`** (`recordPersonPathAtStop`, called by the CLI's stop),
   as their start does, by the same rules (0778's `personStarts`, `trustedPathEntries`), only in a home that exists.
   `stopDaemon` itself records nothing: an uninstall's stop must not write into the home it removes.
5. **A session's hook failures show in its footer.** Each failure a hook logs names its session
   (`HookFailure.session`). `presentation_get` answers `context.hookFailures`: the session's failures after its newest
   recorded event, or all of them for a session none of whose events was recorded (`sessionHookFailures`, which parses
   each part of the log once while its file is unchanged), absent when none. The footer ends with `N hook events not
   recorded` (`session-presentation.ts`). The daemon draws Claude Code's status lines again when the failure log
   changes, as when the database does (`#changes`, `claude-status-files.ts`). `hook-failures.ts` and
   `untaken-events.ts` move to `src/engine/storage/hook-records/`, so the API reads the log the hooks write.
6. **A closed session's edit checks are recorded `interrupted` as the close happens**, while the store is open, and a
   check that settles after records nothing (`RerailEditChecks.close`, made with the per-checkout queue's change); the
   runtime's order, each session's evaluator closed before the store, needs no change.

Gaps: a daemon that cannot start leaves events waiting silently up to the folder's bound, and checks them, late, when a
start finally succeeds; the status line and `rerail status` still show it not running. A failure Rerail 0.2.4 or
earlier logged names no session and counts in no footer. The person's own `GIT_*` in a terminal that starts the daemon
still reach every session's Git, as they did.

## Checked

- `test/harness/hook-failures.test.ts`: a hook that finds no daemon leaves its event for pid 0, starts one, logs
  nothing lost, and no hook takes the event for a running daemon's; one that cannot leave it says why and names the
  session; a failure in the hook names its session; `sessionHookFailures` counts one session's failures from a time,
  in both parts of the log, none without a session, and a failure appended since.
- `test/engine/storage/hook-records/untaken-events.test.ts`: events left while no daemon ran are taken by the next
  taker, in the order they came, and count for no running daemon.
- `test/harness/hook-host.test.ts`: a Cursor hook with no daemon leaves its event and logs no failure.
- `test/runtime/daemon-control/daemon-git-path.test.ts`: a session's launch gets no `GIT_*` (its other variables kept),
  the person's start keeps theirs; the person's stop records their `PATH`, which the next worker's hook launch gets and
  whose Git answers Rerail's ask; an agent's stop, a bare `stopDaemon`, and a stop with no home record nothing.
- `test/daemon/daemon.test.ts`: `presentation_get` answers a session's failures since its newest event, all of an
  unrecorded session's, and none for a session without; a Claude Code session's status file shows `3 hook events not
  recorded` once three of its hooks fail, with no database change, and drops it once an event of it is recorded.
- `test/presentation/session-presentation.test.ts`: the footer's last item, starting or not.
