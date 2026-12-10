# 0778. The daemon runs Git on the person's `PATH`, not on that of the session whose launch started it

Status: built.

## Intro

The daemon is one per person and runs Git for every session (`gitCandidates`, `src/engine/git.ts`): it looks for Git
once, on the `PATH` it started with, and keeps what it finds for its life. Its environment was its starter's whole:
`launchAutostart` (`env: machine.env`) and `spawnDaemon` (`options.env ?? machine.env`) in
`src/runtime/daemon-control.ts`. Most daemons are started by a session's hook (an autostart, a hook's start beside
another package's daemon, OMP's and Pi's attach), so one session's `PATH` chose Git for all of them.

A tool that runs coding-agent workers starts its Claude Code worker sessions with a Git stand-in first on `PATH`
(`<scratch>/bin/git`, outside any repository, deleted with the job). In the person's repository it refuses any `-c`,
`--git-dir`, `--work-tree`, `--bare` or `--exec-path` before the subcommand, and every Git ask Rerail makes starts with
`-c core.fsmonitor=false`. Once a worker's hook started the daemon, every hook of every session in that repository,
the person's own main checkout among them, failed with `Git could not say where the repository of … is: exit status 1
…, stderr: runner: refused: …` until the daemon restarted (236 failures in five minutes on the machine that showed
it). The stand-in is a guard the person put on that worker; the daemon is not the worker.

Weighed:

- **Git per ask, from the asking session's `PATH`.** Each session's work would run its own Git; the worker's asks
  through the stand-in fail as a hook of its own would. Every Git call of the daemon (catalog, audits, scans, reads
  that serve several sessions) would need the session carried to it. Too wide for what it buys.
- **The install locations before `PATH` for a daemon a session starts.** No record needed, but the person's own Git
  (MacPorts, mise, a build of their own, often newer: a reftable repository needs Git 2.45) loses to `/usr/bin/git`
  for the daemon that is started most often. The documented preference would hold only for daemons the person starts.
- **Drop the starter's `PATH` entries in the temporary folder.** Catches this stand-in's folder only, by where the tool
  happens to put it; a Nix shell's or a tool's own Git elsewhere stays.
- **The person's login shell's `PATH`** (`$SHELL -l -c`), read by the daemon. Runs the person's startup files from a
  background service on each start, which can print, prompt or hang, and misses what an interactive shell adds.
- **Look again when the Git kept stops working.** Covers a stand-in deleted under the daemon (it already did for
  `ENOENT`), not one that refuses: trying another Git after a refusal would step around the person's guard.

## Decision

1. **A start the person makes records its `PATH`.** `startDaemon` and `startDaemonForPackage` record, whether or not
   they launch a daemon, the starter's `PATH` entries Rerail may run a program from (`trustedPathEntries`, judged from
   the folder the daemon serves, so a repository's `bin`, `node_modules/.bin` and relative entries stay out as Git's
   search leaves them out) in `~/.rerail/daemon-path.json`: `{ "path": [...] }`, nothing else, written `0600` in the
   private Rerail home and narrowed again if found wider (`keepPrivate`). A record that cannot be written leaves the
   last one, and the start goes on. A start with no trusted entry records nothing.
2. **A start is the person's when no coding agent's session made it** (`personStarts`): no agent's variable in its
   environment (`agentSession`: `CLAUDECODE`, `CODEX_THREAD_ID`, `CURSOR_AGENT`, `PI_CODING_AGENT`, `OMP_CODING_AGENT`,
   `AI_AGENT`, the line `cliRecordedBy` already draws between a person's command and an agent's), and no
   `RERAIL_SESSION_LAUNCH`. So `rerail daemon start`, set-up's `--relay` and `/rerail-start` that an agent runs in its
   session (one of the tool's workers running them included) leave the person's record as it is. OMP's and Pi's own
   `/rerail-start`, which the host's process runs with the agent's variables taken out (`withoutAgentMarkers`), counts
   as the person's, as it does for checkout records.
3. **A session's launch is marked, and the mark is inherited.** `launchAutostart` (hooks, the event stream, a
   session runtime), a hook's start (`daemonEngineEndpoint`) and OMP's and Pi's attach (`attachedDaemon`) pass
   `RERAIL_SESSION_LAUNCH=1` (`sessionLaunchEnvironment`). The autostart's launcher, a `rerail daemon start` of its own,
   and the daemon it starts keep it in their environment, and so does everything that daemon starts: its update (the
   tray runs `rerail update` with the daemon's environment), its restart, the coding agents it runs. None of those is
   the person's start, whatever variables it lost or gained on the way.
4. **A daemon a start that is not the person's launches gets the recorded `PATH`** in place of its starter's
   (`daemonEnvironment`, in `spawnDaemon`): the recorded entries joined by the platform's separator, under the name the
   environment already gives `PATH` (Windows' `Path`). Every other variable stays the starter's. The daemon then finds
   the person's Git, and so does the daemon its update or restart starts.
5. **With no record yet, the starter's `PATH` decides**, as before this decision. That is an install whose set-up an
   agent relayed and whose daemon only sessions have started since. Safe enough: it is the behaviour every release had,
   the trust rules still apply to that `PATH`, a stand-in deleted under the daemon is looked for again (6), and the first
   daemon start the person makes in a terminal (set-up run there starts one on a fresh install) records the `PATH`
   that wins from then on. The troubleshooting entry for the line says to run `rerail daemon stop`, then `rerail
   daemon start`, in a terminal.
6. **A Git kept whose start fails with `EACCES` is looked for again, as one failing with `ENOENT` was**
   (`programMissing`): a stand-in that loses its execute bit, or a folder on the way the daemon may no longer search.
   The second look's candidates pass only when runnable, so the same Git is not kept again.
7. **What stays.** A daemon the person starts runs with their whole `PATH`, as before, so a Git they put first on it
   is the one Rerail runs. Git's search and its trust rules are unchanged. Hooks and commands find Git on their own
   `PATH` as before. Rerail never passes Git config through `GIT_CONFIG_*` or otherwise around a stand-in a session
   runs: in that session the guard applies to Rerail's in-process Git as to the agent's.

Gaps: the marks are variables, no boundary: an agent that unsets them and runs `rerail daemon start` records its own
`PATH`, as it can run any command the person can. A Git the person moves (a version manager's versioned folder
removed) is found again by the daemon's second look on the recorded `PATH`; a `PATH` the person changes reaches a
daemon a session starts only after their next start in a terminal.

## Checked

- `test/runtime/daemon-control/daemon-git-path.test.ts` (macOS and Linux): a refusing stand-in like the tool's,
  first on a worker's `PATH`, refuses Rerail's locate ask (the bug); a hook's autostart is marked; a person's start
  then a worker hook's launch hands the daemon the person's `PATH`, whose Git answers the ask; the record holds the
  trusted entries alone (no relative, `node_modules` or in-repository entry, no other variable), `0600`; an agent's
  `rerail daemon start` (`CLAUDECODE=1`) and a marked start (the daemon's update) leave the record as it is and the
  agent's start gets the person's `PATH`; with no record a session's launch keeps its own `PATH`.
- `test/engine/git-moved.test.ts`: a kept Git that loses its execute bit fails its start with `EACCES`, the call runs
  once more with the Git the look finds, and that Git is kept.
- `test/harness/native-session-client.test.ts`: OMP's and Pi's attach starts the daemon marked as a session's launch.
