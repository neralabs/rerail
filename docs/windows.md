# Rerail on Windows

Windows broke Rerail in ways macOS and Linux never show: a console window for every Git run, renames refused while
another program reads a file, one folder spelled two ways, and shells that read a command differently. This page
states each rule Rerail keeps on Windows, the defect behind it, and the module or check that holds it.
[installation.md](installation.md) and [troubleshooting.md](troubleshooting.md) cover what a user sees;
[CONTRIBUTING.md, "Developing on Windows"](../CONTRIBUTING.md#developing-on-windows) covers working on Rerail there.

## Where Windows is tested

CI runs the JavaScript unit suite and selected Rust tests on Windows.
So each Windows rule is also held by a check, or by a test that fails on Linux when its Windows code is reverted.

- **Checks.** `npm run check` runs the ones below on every platform: Windows-safe paths, and the built-ins only one
  module may use (child processes, renames, checkout keys and no-follow opens).
- **The platform as a parameter.** Code that branches on Windows takes the platform, or an object standing for the
  machine, with `process.platform` as its default, and its tests pass `"win32"`: `physicalPath(path, platform)`,
  `endProcessTree(child, { platform, killTree })`, `exitWhenParentGone({ platform })`, `DaemonMachine` in
  `src/runtime/daemon-control.ts`, `RerailDaemonOptions.enginePlatform`. `openNoFollow` takes the no-follow flag, and
  its test passes `0` to run the Windows path against a real symlink on Linux.
- **On Windows itself.** `build-windows` builds the native engine on Windows once per run and hands it to the
  `unit-windows` shards, which take the JavaScript package (dist/) from the Linux build job. When a change selects the
  engine's tests, `rust-windows` runs the modules and individual tests named in its `cargo test` filter in
  [ci.yml](../.github/workflows/ci.yml), including the observer and inventory cases. `#[cfg(windows)]` alone does not
  select a test. `package.yml`, which
  `release.yml` and the environment matrix call, builds the engine for Windows x64 and arm64 and refuses one that
  imports the Visual C++ runtime (`scripts/check/check-windows-runtime.mjs`); `release.yml` then installs the package
  on a Windows x64 runner with `scripts/host/windows-install-smoke.ps1`. The [environment matrix](environment-matrix.md)
  installs it on Windows 11 VMs. None of these but the three CI jobs runs on a pull request.

<details>
<summary>Windows-safe paths</summary>

`npm run check:windows-paths` (`scripts/check/check-windows-paths.mjs`) fails on any tracked path Windows cannot check
out: longer than 200 characters, holding a character Windows forbids in a name, a reserved device name (`aux.js`), a
segment ending in a dot or a space, or two paths that differ only by case.

</details>

Rerail's own test suite runs on Windows too, in CI's `unit-windows` job and on a developer's machine. A test that
needs what Windows lacks, such as a symlink without Developer Mode, skips and says why, or uses what Windows offers in
its place, such as a junction or a named pipe. The helpers sit in `test/support/platform/`: `symlinkOrSkip` and
`linkFolder` (`links.ts`) skip a symlink test where Windows refuses one or make a junction for a folder,
`testEngineEndpoint` (`engine-endpoint.ts`) names a pipe where a Unix socket would go, and `removeFolder`
(`remove-folder.ts`) removes a temp folder once Windows lets go of it.

## Child processes

Every child process in `src/` starts through `src/engine/child-process.ts`, which sets `windowsHide: true`.
`npm run check:owned-builtins` fails on any other way to load `node:child_process` there.

Node starts a child with `windowsHide: false` unless told otherwise. A console program (Git, node, npm, PowerShell)
started by a process that has no console of its own gets a new console with a window, and Windows 11 opens that
console in Windows Terminal, which takes focus. Rerail 0.1.3's daemon had no console and ran Git for every edit it
checked, so a window opened every few seconds while an agent worked. With `windowsHide: true`, libuv starts the child
with `SW_HIDE`, and with `CREATE_NO_WINDOW` when it inherits no stdio. The option does nothing on macOS and Linux.

<details>
<summary>What the helper and the check cover</summary>

- The helper wraps `spawn`, `spawnSync`, `execFile` (its `promisify` form included) and `execFileSync`. It sets
  `windowsHide: true` where Node reads the options, after an argument list passed as `undefined` too
  (`withHiddenWindow`).
- `spawnShown` starts the one program whose window a person is meant to see: the browser opener. A Windows GUI program
  passes the show state it was started with to the window it opens, so `windowsHide` would hide the browser. It takes
  no console program.
- The check (`scripts/check/check-owned-builtins.mjs`) parses every tracked script under `src/` once. Each row of its
  `RULES` table names a built-in only one module may use; this section's is `child-process`.
  - Only the helper loads `node:child_process` as a value, by any import or export, `require`, `import()`, a
    `createRequire` result under any name, `module.require` or `process.getBuiltinModule`. A type-only use passes.
  - `test/engine/child-process.test.ts` checks that every starter the helper exports hides the window, and on Windows
    refuses a program named without its folder.
  - `program-path`: see [Programs by absolute path](#programs-by-absolute-path).
- Scripts outside `src/` (build, check and test scripts) are not in the package and may load `node:child_process`
  themselves.

</details>

## The daemon's console

On Windows the daemon owns a console that has no window, so no console program it starts opens one. It never starts
without a console.

`DETACHED_PROCESS` leaves a process with no console at all, and Windows ignores `CREATE_NO_WINDOW` beside it. Node's
`detached: true` adds `DETACHED_PROCESS` on Windows, so Rerail starts the daemon through the native `spawn_detached`
(`native/src/process.rs`) with `CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP`. A child started without `windowsHide`,
by a library Rerail does not control for example, then shares the hidden console and opens no window either.

<details>
<summary>The launch, its handles, and its folder</summary>

- `launchDetached` (`src/runtime/daemon-control.ts`) is the one way a detached process starts on Windows: the daemon
  for `rerail daemon start`, the `rerail daemon start` a session's autostart runs (so the SQLite probe, npm and the
  managed-version dispatch it runs open no window either), and the replacement a daemon starts near its heap limit
  (`relaunchDaemon`).
- `spawn_detached` hands the child NUL stdin and the log file and no other handle (`PROC_THREAD_ATTRIBUTE_HANDLE_LIST`).
  Node's spawn hands a child every inheritable handle in the parent, and a daemon started under `just` held the
  caller's output pipe open, so a captured `rerail setup` never finished.
- It keeps the child's process handle. `detachedExitCode(pid)` reads the exit code from it, so a daemon that exits
  during its 15 s start is reported with its code, even once Windows has given its pid to another process. The module
  closes the handle once it has given the code, and `launchDetached` keeps that first answer for every later ask.
- The daemon runs in the Rerail home, never in the folder of the session that started it. Windows holds a process's
  current folder open, so a daemon started from a repository kept that checkout, and every folder above it, from
  being deleted or renamed. The repository reaches it as `--workspace-root`, and `searchGitFrom`
  (`src/engine/git.ts`) looks for Git from there, so a `PATH` entry inside the repository is still skipped. The
  `rerail daemon start` a hook's autostart runs (`autostartDaemon`) starts in the Rerail home too, and hands it the
  session's folder as `--workspace-root`. This holds on every platform.
- The Rust test `starts_the_daemon_with_a_hidden_console_not_without_one` checks the flags on every OS, and the Windows
  build checks them against `windows-sys` when it compiles. PR CI compiles that `cfg(windows)` code in `rust-windows`
  whenever the change selects the engine's tests, and runs `reports_a_detached_childs_exit_code_from_the_handle_it_kept`
  there.
- On Windows `test/runtime/daemon-control.test.ts` starts a probe (`test/support/platform/console-probe.ts`) through
  `launchDetached`, as the daemon is started. The probe opens `CONOUT$` to say whether it has a console, and starts
  two Git processes: one without `windowsHide`, as a library could, and one with it, as the helper does. The test
  counts the console hosts (`conhost.exe`) under each in Windows' process table: none under the first, which shares
  the probe's console, and one under the second, which shows the count is read. A probe started with no console, as
  Rerail 0.1.3 started its daemon, fails both ways: it has no console, and the first Git gets one of its own, with a
  window. `unit-windows` runs it.
- On every OS the same file starts the daemon each way Rerail does on a stand-in Windows machine: `rerail daemon start`
  and set-up's start (`startDaemon`), a hook's start before it sends its settings (`startDaemonForPackage`), a hook's
  autostart (`autostartDaemon`), and the replacement near the heap limit (`relaunchDaemon`). Each must reach the
  native spawn; a start through Node's spawn fails it.

</details>

## Programs by absolute path

On Windows Rerail starts every program by its absolute path. `assertProgramPath` in `src/engine/child-process.ts`
refuses any other, unless the call runs a shell command line (`shell: true`).

Windows looks for a program named without a folder in the current folder before `PATH`, and Rerail runs inside
repositories it does not trust. A `powershell.exe` committed to a repository would have received the device secret
that Rerail hands Windows Credential Manager on stdin, and a `rundll32.exe` would have run each time Rerail opened the
dashboard.

<details>
<summary>Where each absolute path comes from</summary>

- **Programs Windows ships**: `windowsSystemProgram(name)` and `windowsPowerShell()` (`src/engine/system-programs.ts`),
  under `%SystemRoot%\System32`: PowerShell, `rundll32.exe` (run from the home folder), `taskkill.exe` (run from that
  folder), `icacls.exe`, `whoami.exe`.
- **Node, npm and Pi**: `programOnPath` (also in `src/engine/system-programs.ts`), the one lookup of a program on
  `PATH`. On Windows it takes only a `.exe` or `.com`, in `PATHEXT`'s order, from an absolute `PATH` entry: Node
  cannot spawn a version manager's `node.cmd` without a shell (`EINVAL`). Under Node, Rerail's children run under
  `process.execPath`. Under Bun (OMP), `nodeExecutable` looks node up this way and fails with a message when no
  `node.exe` is on `PATH`, instead of falling back to a bare `node`. Pi's fix tool finds `pi.exe` the same way.
- **Git**: `gitExecutable`, below.
- **npm**: on Windows it runs as `npm-cli.js` under the chosen node, with that node's folder first on `PATH`, so an
  install script builds better-sqlite3 for that node.
- **Hook commands Rerail registers**: Codex's and Cursor's PowerShell forms fall back to a bare `node`, which
  PowerShell looks up on `PATH` alone, never in the current folder. The cmd.exe form earlier set-ups wrote for Cursor
  found `node.exe` with `%~$PATH:I` for the same reason; registration recognizes it and replaces it.
- **The check**: rule `program-path` of `npm run check:owned-builtins` fails on a call to one of the helper's starters
  in `src/` that names its program by a literal that is not an absolute path.

</details>

## Git for Windows

Rerail runs Git for Windows' own `git.exe`, not its launcher, and reads Git's global files from the home Git uses.

<details>
<summary>The launcher, install locations and Git's home</summary>

- `<Git>\cmd\git.exe` and `<Git>\bin\git.exe` are launchers: they set up the environment and run
  `<Git>\mingw64\bin\git.exe` (`ucrt64` in the x64 build from Git for Windows 2.56 on, `clangarm64` on ARM64,
  `mingw32` on 32-bit) as their child. Killing a process on Windows leaves its children running, so when a Git call
  timed out the real Git ran on in the repository and kept its locks. `gitBehindLauncher` (`src/engine/git.ts`)
  resolves a launcher to that `git.exe`, which finds its own DLLs, helpers and system configuration from its folder.
  On an install that holds `ucrt64` and one of the other folders, Rerail runs that folder's `git.exe`.
- Rerail starts that `git.exe` with the environment the launcher gives it (`gitStartEnvironment`): `MSYSTEM` named for
  the build, `PATH` led by the build's `bin`, `<Git>\usr\bin` and the home's `bin`, and `PLINK_PROTOCOL` when unset.
  An unset `HOME` stays unset: `git.exe` sets it in its own process by the launcher's rule, `HOMEDRIVE` and `HOMEPATH`
  when that folder exists, else `USERPROFILE`. A Git start never waits for a look at the home folder in Rerail's
  thread, since on a home share that does not answer (a domain account's laptop off the network) Windows waits about
  21 s, which then holds that Git call, within its time limit, and not the daemon. For the home's `bin` on `PATH`, the
  daemon asks at each start whether the share is a folder, off Rerail's thread, one ask at a time, and its next start
  takes that answer: the share's `bin` or the profile's, as the launcher puts one. A hook or a command asks nothing,
  since a pending ask would keep it alive after its work until Windows gives up on the server. Where `HOMEDRIVE` and
  `HOMEPATH` name another folder than `USERPROFILE`, its starts put both homes' `bin` on `PATH`, the share's first, as
  the daemon's do before its first answer. So in a hook's or a command's Git a program in the profile's `bin` is found
  before the rest of `PATH`, where the launcher, whose home is then the share, looks for it on the rest of `PATH`
  alone. Where the launcher would put a folder that Windows finds from the repository Git runs in, Rerail puts none:
  the home's `bin` only for a fully qualified home, never an empty, relative or drive-relative one, and no empty entry
  when `PATH` is empty. Git finds `sh.exe` on that `PATH` for every command it runs through its shell (a filter such
  as Git LFS's, a textconv, an alias with arguments), and the programs those commands name. Started bare with
  `MSYSTEM` set, as an MSYS2 set-up leaves it, and no `sh.exe` on `PATH`, the `git.exe` of 2.55 and of 2.56 crashes
  there; with `MSYSTEM` unset it puts the home's `bin` before its own folders.
- A Rerail process keeps the `git.exe` it finds (`ProcessGit` in `src/engine/git.ts`). The daemon alone looks for Git
  again, and only when a start of the Git it kept finds no program there (`ENOENT`). An upgrade from Git for Windows
  2.55 to 2.56 removes the `mingw64\bin\git.exe` a daemon started on 2.55 runs; without the second look, every Git
  call of that daemon failed until it restarted. The look reads the `PATH`, folder and repository the first look read
  (`gitLook`) and checks each candidate as the first did, and the call runs once more with the Git it finds. The call
  stays within its own time limit: the look and the second start get what is left of it. The look reads the disk off
  Rerail's thread, so a `PATH` entry on a share that does not answer delays the calls waiting for it, not the daemon,
  and each waits only within its time limit and until it is stopped: then it fails as its start did, and the look goes
  on for the calls after it. A blocking call, such as the one that finds the repository a session works in, asks the
  disk in another thread (`askedInThread`), sleeping until each answer comes, and waits for that look only within its
  time limit, as it waits for any Git it starts. That wait holds the daemon's thread: 60 to 330 ms on Windows 11 and 20
  to 30 ms on Linux, once per blocking call while no Git is found, and up to the call's limit when a `PATH` entry the
  look reaches first does not answer; a look that call left going writes a failure to the daemon's log. When it finds
  none, as while an installer is still at work, that call fails and the next one looks again. A `git.exe` it finds that
  Windows cannot run yet, as one the installer is still writing, fails each call as a Git that cannot start does until
  it runs. A hook or a command never looks again: a start that finds no program fails that call, as before this look
  existed, and the next hook or command looks for Git afresh at its first call. A process cannot end while a question
  to the disk is pending, so a look on a share that does not answer would keep a hook alive after its answer until
  Windows gives up on the server, about 21 s, where a hook or a command lives a second or less.
- Node makes a child process on the thread that asks for it, and on Windows it returns only once Windows has made the
  process: a second or more each on a busy machine where every process start stalls. The daemon starts each Git that
  does not block, and each `icacls` it does not wait for, in a starter thread (`src/engine/git-starter/git-thread.ts`), up to four
  at once, so its own thread goes on answering hooks, `rerail status` and health probes while those starts wait. A Git
  that blocks, such as the worktree list or a clone's remote where the daemon keeps no answer for it, and the `icacls`
  that makes a new session records folder outside the profile folder private before its first record, still start on
  the daemon's thread. Git's two asks that name the config files the engine's own Git reads take start as the daemon
  starts, as Git that does not block, so a session's first hooks wait for neither, however slowly Git starts or
  answers; until Git answers, the reads through the engine's opener (below) take no system file Git named. A read's
  time limit counts from its Git's start, not from its wait for a thread, and a read stopped while its start waits
  never starts its Git. A starter thread that fails before it runs is replaced; after two such failures in a row the
  daemon makes no more, and starts Git on its own thread while no starter thread runs. `daemon.log` gets a line for
  each starter thread lost and one when the daemon makes no more.
- Anyone can put a `cmd\git.exe` or `bin\git.exe` on `PATH`, so Rerail goes behind one only into a Git for Windows
  install: `<Git>\cmd\git.exe` runs, and `<Git>\etc\gitconfig` or the build's `share\git` is there. The `git.exe` it
  then runs must pass the checks every `PATH` entry gets (`trustedFolder`): outside every `node_modules`, and outside
  the repository Rerail runs in by its path and by its real path, which a junction into the repository would reach.
- `findGit` tries the candidates one at a time and stops at the first Git that runs, so the `PATH` entries after it
  are never resolved; the status line, a process of its own at every refresh, pays for the entries up to its Git
  only. On Windows a candidate spelled twice in different case is probed once.
- A Git laid out otherwise, such as a scoop shim, runs as found. When a batch reader (`readGitBlobs`, `readGitBlobIds`,
  `gitCrlfPaths`) times out, it ends the shim and the Git it started (`endProcessTree`), and answers 500 ms later
  (`settleWhenDone`) should the pipe still be open.
- After `PATH`, Git is looked for in Program Files on `C:` and on the drive of the account's home (Windows installed on
  another drive), then in the per-user installs under the account's home: `AppData\Local\Programs\Git` and scoop.
  These paths are built from the account's home, never from `LOCALAPPDATA`, which a repository's environment can set
  as easily as `PATH`.
- `gitHome` takes `HOME`, else `HOMEDRIVE` and `HOMEPATH` when that folder exists (a home share), else the profile
  folder, as Git for Windows does. So Rerail reads and watches the `~/.gitconfig` and `core.excludesFile` that Git
  reads.
- The engine reads repositories in process for the ignore rules and the code-rule store's view of a checkout, through
  one opener (`native/src/git_access/`). At its first such read a process asks the Git Rerail runs which system config
  file it reads (the daemon asks as it starts, above; `src/engine/native/git-access.ts`: `git var GIT_CONFIG_SYSTEM`
  and its config listing outside any repository), so the engine takes Git for Windows' `core.autocrlf=true` from that Git's `etc\gitconfig` and
  starts no `git.exe` of its own. Before, the Git library the engine links found the system file by running the first
  `git.exe` on `PATH`, once per process, past the checks above. Three reads of the code rules still open the
  repository that way (`@git_tracked`, `@git_commit`, `@git_has` and `git_rev`, a base revision's files, a `HEAD`
  tree's committed sources), so the first of them in a process can start that `git.exe`. The engine takes its home from `HOME`, else the
  profile folder: with no `HOME` and a home share, its global files are the profile folder's, not the share's.

</details>

## Renames and removals

Every rename in `src/` goes through `src/engine/file-replace.ts`, and so does every link but the remote sink's machine
id: the `file-replace` and `file-link` rows of `npm run check:owned-builtins` fail on any other. `replaceFile`,
`replaceFileSync` and `linkNewFileSync` sync the file before the rename or link. A crash can lose the new name, but on
a file system that honors the sync, a surviving name points at the whole file. `placeFileSync` also tries to sync a
file another writer made. If that sync fails, it still puts the file in place.

Session records skip the sync while a coding agent waits for its hook. `writeLedgerFile` uses a separate entry in
`file-replace/async.ts`. Only `ledger-paths.ts` and `file-replace.ts` may load that module (`unsynced-replace`). The
async replacement exported by `file-replace.ts` always syncs, whatever options a caller passes.

`renameWithRetry` and `renameWithRetrySync` move a file or
folder the caller did not just write, and the `file-place` row fails on them outside the files its `LEFT_OUT` table
names, each with its reason. A removal that waits out a held file calls `removeWithRetry`, and the `folder-removal` row
fails on an `rm` given `maxRetries` anywhere else.

On Windows, renaming a file onto or from one another process holds open fails with `EPERM`, `EACCES` or `EBUSY`. The
holder is often there for a moment only: a status line reading `daemon.json`, an editor with a source file open,
antivirus or the indexer scanning a file just written. One unretried rename made a daemon start fail, and a rewind
fail while an editor had the file open.

<details>
<summary>What the helpers do</summary>

- On Windows a rename is retried for 2 s while either file is held, then fails with an error that says another program
  held the file. A read-only target is made writable first, since Windows refuses to replace one. A folder at the
  target fails at once, as Windows never renames over one. Elsewhere the first failure stands.
- `replaceFile` writes the text to a new file beside the target, `<file>.<pid>.<uuid>.tmp`, created exclusively with
  the mode given, and renames it over the target. A reader sees the old file or the new one, and when any step fails
  the new file is removed and the old one stays.
- `removeWithRetry` removes a file or folder, trying again 10 times while a file in it is held, 5.5 s of waits in
  all, then fails with an error that names the file and says another program held it open. It counts the tries
  itself, each one `rm` with no retries of its own: `fs.promises.rm` repeats `maxRetries` at every level of the
  folder, so one held file kept it trying for 67 s rather than 5.5 s, and each folder further down multiplies that
  by 11. The updater's staging cleanup, `rerail install --remove`, `rerail profile remove` and the folder lock, for
  the folder it staged, use it.
- `removeScratch` removes a temporary folder Rerail made through `removeWithRetry` and never throws: a folder Windows
  still holds must not replace the result, or the error, of the work that used it. Rule pack discovery's staging
  folder, the code rule spool and the clock probe use it. The system's temp cleanup takes what is left, or, for a
  pack staging folder, the next fetch.
- Rule pack discovery's sweep of staging folders an hour old tries each once: one Windows still holds waits for the
  next fetch, rather than holding up this one.
- Set-up no longer deletes a coding agent's settings file before renaming the new one in, so a failed rename leaves
  the old file, not none.

</details>

## Checkout keys

Every path Rerail keys a checkout's records by is resolved through `checkoutRealpath(path)`
(`src/engine/catalog/checkout-control.ts`). On Windows that is `realpathSync.native`, which spells each name as stored
and the drive letter in upper case, as Git prints a top level. The `checkout-paths` row of
`npm run check:owned-builtins` fails on any other `realpath` in the modules that key catalog rows, audit settings,
presentation preferences or session checkouts (`KEYED` in the check).

Node's JavaScript `realpath` keeps the caller's spelling. VS Code passes its folder as `c:\…`, so the checkout of a
session opened from it never matched the one Git names `C:\…`: the session read as unrecorded and no rule ran in it.
The same mismatch let `c:\users\me` past set-up's refusal of the home folder, and lost audit settings and presentation
preferences saved under the other spelling.

Rerail 0.1.4 and earlier saved a folder's audit settings under the JavaScript realpath of the folder as the session
spelt it. Where the stored spelling has no audit settings, Rerail reads the row under that key (`earlierRealpath`) and
leaves it in place, so an earlier version sharing the database keeps reading and writing its own. A change saved here
goes under the stored spelling, starting from the settings it read.

A mapped or `subst` drive letter, or an 8.3 name, can lead to another folder than when 0.1.4 saved through it: a
mapped letter pointed at another share, a `subst` letter moved, an 8.3 name reused. Outside Git, 0.1.4 recorded the
folder under the same key as its audit settings, so the row counts only where the checkout recorded under that key
belongs to this folder's repository: the session's, else the one recorded for the folder under its stored spelling.
Where it belongs to another repository, or nothing is recorded there, the folder starts from the defaults. A Git
checkout was recorded under Git's top level, so nothing recorded under the spelling says whose row it is, and it is
read as 0.1.4 read it: through a letter that now leads to another Git checkout, that checkout takes the audit mode
saved through the letter until one is saved there. Reading the row only outside Git would close that case, and lose the
Log mode of every Git checkout opened under another spelling.

They also recorded a folder outside Git under the JavaScript realpath of the folder as spelt, so `rerail stop` run
through a mapped or `subst` drive letter, or by an 8.3 name, saved the stop under that spelling. Each start check made
with the folder's own spelling (a hook's, with a daemon or without, the daemon's check on each event, `rerail status`,
`rerail start` and `stop`, and the status line's) reads the checkout's row under the stored spelling and under that key
in one statement (`earlierCheckoutPath`), the stored one first, and the earlier one only where it names the folder's
repository. A hook and the status line ask a daemon about the folder's real path, as before, and hand it the folder as
spelt apart (`spelling`) where the two differ, only to a daemon whose state file says it reads it: an older daemon
refuses a query value it does not know. Each process resolves the key once per spelling it can resolve, so the daemon's
check makes no more file calls per event than before. A spelling the daemon cannot resolve, such as a mapped or `subst`
letter of another logon session (a daemon started from an elevated terminal does not see the letters mapped in a
terminal that is not elevated), is looked up again on each event, 4 to 7 file calls more in folders two to five levels
deep, and its check reads only the row under the stored spelling. A start or stop saved here through a mapped or
`subst` letter decides from then on. In a folder reached in another letter case, 0.1.4's next start or stop there
decides, as it did before: 0.1.4 compares Windows paths without letter case, so it counts the row under the stored
spelling as a checkout inside its own and clears that row's on/off. For a session the daemon has recorded, the status
line reads the start state under the session's stored spelling, so where 0.1.4 stops such a folder while a session is
open there, that session's status line still shows Rerail on.

Two settings an earlier version saved under the folder's spelling stay unread after the update, and a person who set
one sets it again:

- **A status line hidden for one folder opened in another letter case.** A presentation preference is keyed through
  `physicalPath` of the folder its caller named, and nothing reads it under the earlier key. Through a mapped or `subst`
  letter or by an 8.3 name, 0.1.4 drew the status line too: it asked with the folder's real path, which matches no
  preference saved under the spelling. Earlier versions saved one only through the daemon's API,
  and it is set again the same way: `PUT /api/presentation-preferences` with the folder ([Hiding the
  footer](in-session-surfaces.md#hiding-the-footer)). The dashboard's Settings switch hides the status line in every
  folder; it is saved under no folder and is kept.
- **A rule turned off for one folder outside Git reached through a mapped or `subst` drive letter, or by an 8.3 name.**
  That rule setting belongs to the checkout row 0.1.4 recorded under the spelling, and the rule loader reads the
  settings of the checkout and of the recorded checkouts containing it. In a Git checkout, the rule loader finds the
  setting 0.1.4 saved (read through this build's checkout lookup, not through a daemon), and a stop is read: 0.1.4
  saved both under Git's top level, which Git for Windows gives as the disk spells it, and as the share for a mapped
  letter.

Measured on Windows 11 with 0.1.4 from npm saving Log mode, stops and a hidden status line in folders reached in
another letter case, through a mapped and a `subst` drive letter and by an 8.3 name, inside and outside Git, and Log
mode through a `subst` letter later pointed at another folder, then read by this build's daemon, hooks and status line.
This fix leaves how rule settings are read as it was.

<details>
<summary>Other places that compare Windows paths</summary>

- `physicalPath` and `storedPath` resolve through the same realpath; macOS and Linux keep the JavaScript one.
- The file observer (`native/src/content_store/observe.rs`) gives `c:/out/./1` and `C:\out\1` one store key. It
  merges duplicate keys in older stores and uses the same key to register and retire an output folder. Otherwise a
  later run could still ignore files there. It keeps `..` because crossing a link can change which folder it names.
- The support bundle replaces recorded Windows paths in any case.
- Set-up's folder prompt reads `~\` and the double quotes Explorer's "Copy as path" adds.

</details>

## Links

Rerail never makes a symlink on Windows, and opens its own files without following a link at their name.

- **Making links.** Windows refuses `symlinkSync` without Developer Mode or admin rights. The managed installation's
  `current` is a junction, which needs neither. `rerail scan --rules-ref` writes the ref's `.rerail/rules` symlink
  entry as an empty folder, which the rule loader skips on every platform, as it skips anything that is not a regular
  file.
- **Opening files.** `O_NOFOLLOW` is undefined on Windows, so `flags | O_NOFOLLOW` added nothing there and a planted
  link opened as Rerail's own file. `openNoFollow` and `openNoFollowSync` (`src/engine/no-follow.ts`) use the flag
  where the OS has it. Where it has none they read the name with `lstat` before the open, refuse a link with `ELOOP`,
  and check that the opened file is the one `lstat` saw (device and file id), so a link swapped in between is refused
  too. Session record files, source reads, the repository identity file and the `daemon.log` that `rerail scrub`
  rewrites open this way. The rewind's temporary file needs neither: it is a new random name opened with
  `O_CREAT | O_EXCL`, which refuses any name that exists, a link included. The `no-follow` row of
  `npm run check:owned-builtins` fails on a read of `O_NOFOLLOW` anywhere in `src/` but `no-follow.ts`.

## Line endings

Git for Windows' installer sets `core.autocrlf=true` for the whole machine, so a checkout writes each LF of a text
blob as CRLF. Rerail allows for that in the repositories it watches, and its own checkout keeps LF.

<details>
<summary>Files Git writes with CRLF are Git's, not the agent's</summary>

Rerail decides that Git, not the agent, wrote a file by comparing the working-tree bytes with Git's blob, and finds a
file restored from a branch by its blob id. Under `core.autocrlf=true` neither ever matched, so every file an agent's
`git checkout`, `restore`, `stash`, `pull` or `merge` rewrote was audited as the agent's own edit, and a shell edit of
a tracked file lost its earlier text.

`gitCrlfPaths` (`src/engine/git.ts`) asks Git, in one `git check-attr --stdin`, for each file's `text` and `eol`
attributes, and reads `core.autocrlf` and `core.eol`. It names the files a checkout writes with CRLF as Git decides:
an `eol` attribute as it says, never a `-text` file, a file with no `text` attribute only under `core.autocrlf=true`,
and a text file under `core.autocrlf=true`, else by `core.eol`, whose native default is CRLF on Windows alone. For
those files only, the comparisons also try the CRLF form: in the walk's Git verdicts, the recovery of a preimage the
session did not capture, and the search of the branches a file was restored from. `src/engine/code-rule/line-endings.ts`
holds every such comparison: `heldAs` says whether a file holds a blob and in which form, `textAs` gives a blob's text
in that form, and `blobIds` gives the blob ids a file's text can stand for. A text names an LF blob only when a
checkout writes that blob as the text, so a text with an LF and no CR before it, a lone CR, or a NUL names none. A
preimage recovered from Git keeps the CRLF line breaks the file held, so the diff lines up line by line. A shell
command that rewrites an LF file with CRLF where Git would not is still the agent's edit.

</details>

<details>
<summary>Rerail's own checkout</summary>

`.gitattributes` sets `* text=auto eol=lf`, so every checkout writes text files with LF whatever `core.autocrlf` says.
`model/config.json` and `model/tokenizer.json` are `-text`: `model/manifest.json` pins their SHA-256 and the engine
refuses a model whose bytes differ. In a CRLF checkout every hook of a checkout build failed with `model artifact
checksum mismatch for config.json` and nothing was recorded, and the pack READMEs failed the structure checks. A test
checks that every file the manifest pins is `-text`.

</details>

## Edits that keep a file's time

On Windows a scan reads a clean file whose change time moved after its last write, since the stat Git records cannot
show such an edit there.

<details>
<summary>The change-time check, and where the stat still decides</summary>

A warm repository index restores a clean file's stored results while the file's stat equals the stat Git recorded in
its index entry. On Unix that stat holds the change time, which every write moves. On Windows it holds the creation
time in that field, so a tool that rewrote a file at the same size and put its modification time back (`touch -r`, a
copy or an extraction that keeps times) left the stat equal, and every later scan reported the findings of the
committed text. `holds_blob_bytes` and `clean_blob_unread` (`native/src/git_workspace.rs`) also need NTFS's change
time, read through the handle the stat opens (`native/src/git_workspace/worktree_stat.rs`), to equal the modification
time. A file whose change time moved is read and hashed at every scan: nothing keeps what an earlier hash showed.
Untouched files are restored unread, as their change time equals their modification time.

The file observer, before it reuses a file's hash, and the corpus stat index, before a run takes a file's stored
source unread, decide that a file is unchanged by one rule (`native/src/content_store/file_stat.rs`): its stat,
NTFS's change time included, equals the one recorded, and the file last changed over two seconds before the
recording. They read the change time through the Git workspace's rules below, so where those leave the stat to decide
(no change time to trust, data not on this disk), the size and modification time decide for them too.

For the Git workspace, the stat decides, as it does for Git, in three cases:

- **No change time to trust.** FAT and exFAT answer a change time of 0. A network share's change time is kept by the
  server's file system: a volume counts as local only where it refuses the protocol query (`FileRemoteProtocolInfo`)
  with error 87, as NTFS and ReFS do. A workspace asks each volume once, or once by each call that misses it while
  another asks.
- **Data not on this disk.** A cloud provider's placeholder (`FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS`,
  `FILE_ATTRIBUTE_RECALL_ON_OPEN`) and an offline file (`FILE_ATTRIBUTE_OFFLINE`) keep their stat's answer: freeing a
  placeholder's space moves its change time, and a read would download it.
- **A file this process cannot read**, its read denied or another process holding or locking it: no hash can check
  it.

The server graph's disk walk (`native/src/code_rule_dsl/module_graph.rs`) keeps each source's summary while the
source's stamp stands. On Windows the stamp held only the modification time and length; it also holds the change time
and file id, read with each folder's listing (`FileIdBothDirectoryInfo`, `module_graph/listing.rs`), so a source
rewritten from `'use server'` to `'use client'` at the same size and time is read again. The listing gives the folder
entry's copy of the times, which NTFS refreshes only when the last handle to the file closes, and only for the name
that handle opened: a rewrite through another hard link keeps this name's old stamp, and one whose writer still holds
its handle keeps it until the handle closes.

CI's `rust-windows` job runs these cases: rerail-store's `git_workspace::`, the walk's `code_rule_dsl::module_graph::`
and the warm index's four.

</details>

## Each coding agent's shell

Rerail writes every command it hands an agent or a person in the syntax of the shell that runs it. On Windows,
Claude Code runs commands in Git Bash, and Codex and Cursor in PowerShell; each agent runs hooks under a parent of its
own. Which shell an agent runs on Windows is a field of its capability profile, `windowsCommandShell` in
`src/engine/adapter-contract.ts`: `posix` for Claude Code, OMP and Pi, `powershell` for Codex and Cursor. One module,
`src/engine/command-line.ts`, writes a command line for a shell the caller names (`commandLine`, `shellWord`,
`placeholderWord`), never for a platform. Hook commands are the exception: registration recognizes a hook it wrote by
its exact text, so `src/setup/harness-registration.ts` writes and reads those itself.

| Agent | Hook command | Commands it runs |
| --- | --- | --- |
| Claude Code | Exec form, no shell: `cmd.exe` runs `<recorded node> <hook launcher> <recorded node> <hook>`, with exit 0 where that node cannot start or crashes while the launcher is there, or `node.exe` from PATH once that node is gone, one Node a hook event, in two processes with `cmd.exe`, whatever PATH Claude Code has; `node <hook launcher> <recorded node> <hook>` where set-up finds no `cmd.exe` by its full System32 path, where that `cmd.exe` runs no command (`cmd.exe /d /c exit 0` started at set-up does not end with exit 0), or where `cmd.exe` would split a path of the entry (one that holds `%`, `!` or `"`, or one with no space that holds `& ( ) ^ \| < > , ; =`) | Git Bash: `'<node>' '<cli.js>'`, and the status line with POSIX quoting |
| Codex | PowerShell: `$LASTEXITCODE = 1; if (Test-Path -LiteralPath '<node>') { & '<node>' '<hook>' } else { node '<hook>' }; exit $LASTEXITCODE` | PowerShell: `& '<node>' '<cli.js>'` |
| Cursor | PowerShell, the event piped in: `Invoke-Command -ScriptBlock { if (Test-Path -LiteralPath '<node>') { $input \| & '<node>' '<hook>' } else { $input \| node '<hook>' } }` | PowerShell: `& '<node>' '<cli.js>'` |

OMP and Pi load Rerail as an extension and run no hook command; a steer writes their commands for Git Bash.

Claude Code's hook launcher turns on Node's compile cache before it loads the hook (`module.enableCompileCache`, in
the folder `NODE_COMPILE_CACHE` names, else Node's own `node-compile-cache` in the user's temporary folder). Where the
node that starts it is not the recorded node, it starts itself under the recorded node, which does the same, so the
cache is on whatever node PATH has and the hook gets no environment variable it did not have. Every hook event starts
a Node that loads the hook's script of over 2 MB; with the cache, V8 reads the code it compiled at an earlier event
instead of parsing and compiling the script again. `NODE_DISABLE_COMPILE_CACHE=1` keeps it off. Codex's and Cursor's
entries start the hook without the launcher, so they compile it at each event.

A company policy can leave `cmd.exe` in System32 and keep it from running commands, so set-up starts
`cmd.exe /d /c exit 0` once before it writes Claude Code's `cmd.exe` entry, and writes the `node` entry where that
start fails or ends with another exit code. Under the `DisableCMD` policy at 1 ("Prevent access to the command prompt",
with script processing disabled too), `cmd.exe` answers every command within about 30 ms with exit 255 and "The
command prompt has been disabled by your administrator." On a Windows 11 test machine, a `cmd.exe` entry written before
the policy then failed every hook event of a Claude Code 2.1.322 session that way: Claude Code recorded each as a hook
error that does not block, showed "Stop hook error occurred" in print mode, and ran every tool call; no hook reached
Rerail. Set-up run under the policy wrote the `node` entry, and the same session ran every hook with no error. At 2,
which leaves scripts on, `cmd.exe /c` runs commands as it does without the policy, and set-up keeps the `cmd.exe`
entry. Where set-up writes the `node` entry because that start failed or timed out (10 s), it says so in one line:
hooks then start the `node` Claude Code's `PATH` finds, a second Node each event where that is not the recorded one,
and `rerail install --refresh` starts `cmd.exe` again. The check behind `rerail status` and the dashboard's Settings
starts no program: it counts Claude Code as connected while its settings hold either entry, so a start of `cmd.exe`
that fails once never shows working hooks as not connected, and no dashboard request waits on `cmd.exe`. So a policy
set after set-up shows only as Claude Code's own hook error on every event, not in `rerail status`, until set-up,
`rerail install --refresh` or `rerail update` runs again and writes the `node` entry. An AppLocker or WDAC rule that
refuses `cmd.exe` was not tried; set-up reads a start that fails as it reads one that ends with another exit code.

Claude Code on Windows needs Git Bash. Claude Code itself runs without it, running commands in PowerShell instead.
But `windowsCommandShell` is fixed per agent, not per machine, so Rerail's status line, command files and set-up's
answers for Claude Code stay POSIX words that PowerShell cannot run. Its exec-form hooks run without any shell.
Supporting Claude Code without Git Bash is [#558](https://github.com/neralabs/rerail/issues/558).

<details>
<summary>Why each form</summary>

- **Claude Code's exec form.** Claude Code runs a shell-form hook through Git Bash on Windows, which rewrites
  `cmd /d /c` into a drive path; cmd then reads the hook's JSON from stdin as commands.
- **Cursor's pipeline element.** Cursor runs a hook's command in PowerShell as `<event> | & { $input | <command> }`. The
  command is a pipeline element there, so Codex's form, which starts with an assignment, cannot parse, and a `cmd`
  form breaks at its nested quotes and `$PATH`. `Invoke-Command` hands the event to its script block as `$input`, which
  goes on to node's stdin. Registration recognizes the `cmd` form earlier set-ups wrote and replaces it.
- **PowerShell's call operator.** PowerShell takes a line that starts with a quoted path for a string and refuses the
  words after it, so `"<node>" "<cli.js>" start` failed. `& '<path>'` runs it.
- **PowerShell literals.** A single-quoted string keeps spaces, `$`, backticks and `%` as they are. PowerShell ends it
  at `'` and also at `‘`, `’`, `‚` and `‛` (U+2018, U+2019, U+201A, U+201B), so `powershellLiteral`
  (`src/engine/command-line.ts`) writes each of the five twice.
- **Git Bash's single quotes.** Claude Code's command files put each path in single quotes, which Git Bash reads as
  written. Inside double quotes it would expand a `$` or backtick in the path and read a UNC path's `\\` as one `\`.
- **`%`.** Paths keep each `%` single. Only a batch file turns `%%` back into `%`, and no shell these commands reach
  is one.
- **Plugin manifests.** The Claude Code plugin quotes `${CLAUDE_PLUGIN_ROOT}`, which Git Bash would split at a space in
  the profile folder. The Codex plugin uses the brace form `${PLUGIN_ROOT}`, the only form Codex replaces: neither
  PowerShell nor cmd.exe expands `$PLUGIN_ROOT`.
- **Set-up's answers.** On Windows, Codex's and Cursor's `/rerail-start` passes `--powershell`, so every answer command
  set-up prints is `& '<node>' '<cli.js>' setup ...` and carries the flag on: the installed CLI
  (`<rerail home>\current\dist\cli\cli.js`), or the one running set-up until it has installed one. Without the flag,
  Claude Code's case, set-up writes each answer as POSIX words starting with the sh launcher `rerail`, so a Windows path
  goes in single quotes for Git Bash. No answer runs `rerail.cmd`: cmd.exe reads a batch file's arguments again, so a
  `&` in a folder name would end the command there. `CARRIED_FLAGS` in `src/cli/setup-cli.ts` names the on-off flags
  every answer carries.

</details>

<details>
<summary>The feedback command a steer names</summary>

On Windows the agent's line goes on stdin in both shells, each for its own reason. The steer takes the agent's shell
from the session's coding agent's `windowsCommandShell` (`steerShell` in `src/engine/code-rule/rerail-steer.ts`):

- Git Bash: `echo '<that line>' | rerail feedback <rule-id> -`. Git Bash runs `rerail` as the sh launcher, never
  `rerail.cmd`, and as the launcher starts node it rewrites an argument that starts with `/` into a Windows path: the
  line `/v1 is exempt` would arrive as `C:/Program Files/Git/v1 is exempt`. It passes a pipe on as it is.
- PowerShell: three lines, `$OutputEncoding = [Text.UTF8Encoding]::new(); @'`, then a space and the line, then
  `'@ | rerail feedback <rule-id> -`. In PowerShell `rerail` is `rerail.cmd`, whose arguments cmd.exe reads again and
  splits at a `&` or `|`. PowerShell reads nothing inside the here-string, so no quote in the line has to
  be written twice, though PowerShell reads all five quote characters as single quotes, and none can end the string
  early and run the rest as a command. The space keeps a line that starts with a quote and `@` from closing it, and
  `rerail feedback` trims it. The first line has Windows PowerShell 5.1, which every Windows 10 and 11 install ships,
  pipe UTF-8: by default it pipes ASCII and turns every other character into `?`.

</details>

<details>
<summary>The `rerail` launchers and rule evidence</summary>

- Set-up writes `rerail.cmd` for cmd.exe and PowerShell, and an sh launcher `rerail` beside it for Git Bash. In Git
  Bash's own window (mintty) with pseudo consoles off, Windows programs get pipes, not a console, so set-up saw no
  terminal and gave a person the text meant for an agent. The sh launcher starts node through Git for Windows' winpty
  there, as Git for Windows' own `node` alias does.
- `rerail rules evidence` counts PowerShell's and cmd's recursive deletes as it counts `rm -rf`: `Remove-Item` or an
  alias (`rm`, `ri`, `rmdir`, `rd`, `del`, `erase`) with `-Recurse` and `-Force` in any prefix PowerShell accepts, and
  cmd's `rd /s` or `rmdir /s`, in any case.

</details>

## Hooks an agent gave up on

On Windows every hook process exits once the process that started it is gone (`exitWhenParentGone` in
`src/harness/parent-watch.ts`). The Claude Code, Codex and Cursor hook entries each make one call,
`serveHookEntry` (`src/harness/hook-adapter.ts`), which starts that watch and then serves the hook when the module is
the one node started.

A coding agent that times out a hook kills the process it started. On macOS and Linux that is node, since the sh
launcher `exec`s it. On Windows it is the parent node runs under: PowerShell for Codex and Cursor, `cmd.exe` for
Claude Code, whose entry set-up writes through `cmd.exe` wherever `cmd.exe` can start its paths, and the hook launcher
where a `node` entry finds another node on PATH. Where a `node` entry finds the recorded one, the launcher runs the
hook in the process Claude Code ends, as on macOS and Linux.
Windows never kills a child with its parent, so the hook ran on holding its session's lock, and the
session's next hook waited up to 30 s for it. A hook that exits holding its session's lock now removes it as it exits,
and a lock whose holder has stopped touching it for 10 s is taken by the next hook, even when Windows has given the
holder's pid to another process. The watch checks the parent once a second, so a Claude Code hook whose `cmd.exe`
parent was killed runs on until its next check. On a Windows 11 machine, 10 runs each with the kill falling across
that second, such a hook ended 16 to 933 ms after the kill (median 480 ms), where the hook of a `node` entry that
finds the recorded node, which the kill ends itself, ended within 4 to 20 ms. A Claude Code hook lets go of its
session's lock while the daemon checks its event, the wait a timeout usually cuts short: the session's next hook,
started at the kill, then took the lock within 16 ms with either entry. A hook killed while it held the lock holds it
until it ends: the next hook then waited 2 to 878 ms for it (median 427 ms), where after such an entry's kill it took
the lock from the ended holder in 3 to 10 ms. Since the watch does nothing
off Windows, `test/harness/hook-entries.test.ts` checks that `serveHookEntry` ends a hook whose parent is gone while
the hook still runs, and that each entry module serves its hook through `serveHookEntry`.

## The engine pipe

On Windows the daemon's engine listens on a named pipe, `\\.\pipe\rerail-<24 hex digits>`, from the SHA-256 of the
database path (`enginePipeName`, which `defaultEngineSocketPath` in `src/daemon/daemon.ts` calls). Any local user can
work out that name and create it first, so the daemon start never trusts whoever holds it. One module,
`src/runtime/daemon/engine-pipe.ts`, writes and reads every engine pipe name: the prefix (`PIPE_PREFIX`), the name, the
fallback (`fallbackPipe`), and whether a listed pipe is an engine's (`isEnginePipe`, `pipeListed`,
`enginePipeListed`). The daemon writes the names and the daemon's control reads them.

<details>
<summary>The proof, and the fallback pipe</summary>

- When the name is held (libuv reports `EACCES` or `EADDRINUSE`), the start sends the holder a random challenge on
  `POST /proof` (`engineHoldsCapability` in `src/runtime/daemon/engine-proof.ts`). Every start mints its own access
  capability, so the answer is checked against this start's and each one an earlier start of this home recorded (the
  access-token file's and `daemon.json`'s): a daemon of this home still running, such as an older build's, which takes
  no lock, proves itself with its own. Only an engine holding one of them can answer: the answer is an HMAC-SHA256 of
  the challenge keyed by the capability it holds, which tells the holder
  nothing about it. The capability never leaves the daemon. An answer that is not a proof as the engine writes one
  (another type, another length, a character outside lowercase hex, such as a multibyte one) is refused before the
  comparison, and a comparison that throws counts as a refusal, so such a holder does not hold the capability.
- A holder that proves it is this home's engine stops the start: a second daemon must not run beside it. Any other
  holder is a squatter, and the engine listens on the same name with a random hex suffix, recorded in `daemon.json` as
  `kernelSocketPath`, where hooks read it. While every instance of the held pipe is taken, as when this home's engine
  is busy, the start waits up to 30 s for a free one, as long as Node's own connect waits, so a busy engine of this
  home that frees one in that time stops the start; the holder then has 2 s to answer.
- When the holder made the name with a cap on its instances and has made them all, as a pipe that allows one instance
  has, libuv reports `EBUSY`. A Node pipe server never caps its instances, so no Rerail engine holds a name that way:
  the engine listens on the suffixed name at once, without the challenge, which would take the holder's one free
  instance or wait for one it never frees.
- Rerail 0.1.3 listened on the name with no check and no fallback, so a pipe another user created first made every
  daemon start fail. A probe that sent the capability to learn who holds the pipe would hand it to that user.

</details>

## Daemon liveness and stop

On Windows a recorded daemon counts as alive only while its engine pipe exists, and `rerail daemon stop` asks the
daemon to close itself before it kills anything.

Windows ends the daemon without running its `SIGTERM` handler at every sign-out and restart, and `process.kill` ends a
process at once there, so `daemon.json` and the main-instance record outlive the daemon, and Windows soon gives its pid
to another process. Rerail then took that process for the daemon: it probed the recorded URL with the access
capability, refused every start as "alive but not answering", and `rerail daemon stop` ended the unrelated process.

<details>
<summary>The lookup, elevated daemons, and the stop</summary>

- `lookupDaemon` (`src/runtime/daemon-control.ts`) lists `\\.\pipe\` without connecting to any pipe and treats a live
  pid whose recorded pipe is gone as a stale state file: it removes the file, probes nothing and kills nothing. A
  machine whose pipes cannot be listed counts as holding the pipe.
- `kill(pid, 0)` answers `EPERM` alike for another user's process, a SYSTEM service and this user's own elevated one.
  A recorded pid, whether this user may signal it or not, counts as the recorded daemon only when its engine pipe
  exists and the engine there proves it holds the capability `daemon.json` records, the challenge the engine start
  uses: Windows soon reuses a pid, often for another of this user's processes, and anyone can create the pipe's name.
  Nothing goes to the recorded URL before that. An engine of Rerail 0.1.4 or earlier has no proof and answers the
  challenge 404, as any listener without the proof's path does, and a process can outlive its pipe and port: a daemon
  that shuts down lets go of both before it exits. So a 404 counts only where `daemon.json` was written by a release
  before the proof (its `version` before 0.1.5); from a later release the record is removed unprobed. For an earlier
  one, a lookup (`rerail status`, `rerail daemon stop`, a hook's start of the daemon, set-up) lets the process's
  creation time decide, read as below: a pid this user may signal that started no later than the `startedAt` that
  `daemon.json` records is the daemon that wrote it. It proved nothing, so it is sent nothing that carries the
  capability or the native token, its health probe included, and `rerail status` exits 4, saying which release it runs
  and to run `rerail daemon start`. `rerail daemon stop`, `rerail daemon start`, a hook's start, set-up and `rerail
  install --remove` end it through its process: one call opens the process, reads its creation time, ends it through
  that handle and waits on it for the exit, so a pid Windows gives to another process meanwhile is never ended. The
  wait is bounded at the stop's 5 s kill wait, and for `rerail install --remove` at 35 s with the start of the child
  process it ends through (below), only so that an end that hangs cannot hold the command for good.
  `rerail daemon start` then starts this release's daemon and says, in one line, which daemon it ended. A hook's
  start and set-up replace it whatever package it ran from, since it predates the fields hooks send; a hook that may
  not replace it (`RERAIL_AUTOSTART=0`, or a daemon found only after the start looked) sends it nothing and logs each
  event it lost, which `rerail status` reports with the stop to run before the start. Under `RERAIL_AUTOSTART=0` a
  session's start also tells the person that nothing is recorded until a daemon from the active package runs, and to
  run `rerail daemon stop`, then `rerail daemon start`. A pid behind such an engine that started more than 10 s later,
  or that this user may not signal, is not that daemon, and the record is removed; one whose start is not read, or is
  later by 10 s or less, is kept as a busy daemon is, and sent nothing, as is one whose recorded start lies more than
  10 s past the reader's clock, before which any process started: nothing is ended on it. Every other reader
  (each hook's check whether Rerail runs in its repository, the status line, the MCP bridge) sends such an engine
  nothing and reads no start, as for an engine that does not prove itself, and removes nothing: a hook makes that check
  before every tool call. An engine that does not answer the proof in time is taken for a busy daemon: its
  state file is kept and the lookup reports it unresponsive, unless a fact proves the pid is another
  process (`recordedProcess`): it started more than 10 s after the `startedAt` that `daemon.json` records, or another
  process holds `locks/daemon.lock` as its recorded holder and started no later than that record was written. A start
  no later than `startedAt` makes the pid this home's daemon whatever the holder record says. Where the lock does not
  decide, as for a daemon of Rerail 0.1.4 or earlier, which holds none, the process's creation time is read through the
  engine (`GetProcessTimes`), which starts no process, however little of the lookup's limit is left: a process this
  user may not query, or an engine that does not load (the first such failure goes to stderr), leaves it unread, and
  the record is kept. `rerail install --remove` deletes the folder the engine loads from next, and Windows keeps a
  loaded DLL from being deleted, so it reads the start, and ends a daemon of 0.1.4 or earlier, through the engine in a
  child Node process that has exited before the read returns (`src/engine/process-reader.ts`): how fast the machine
  starts Windows PowerShell plays no part. The child is ended only when it has not answered within 30 s, 35 s for an
  end with its 5 s wait for the exit; the stop then ends nothing, keeps the record and says that the read of the
  daemon's start did not answer. Where the child gives no answer, as when the running package's engine is missing or
  does not load, the read and the end go through Windows PowerShell: the read's PowerShell is ended at what is left of
  the lookup's limit, and one ended there, or one that cannot run, reads nothing; the end's PowerShell is ended at the
  stop's 10 s wait and its 5 s kill wait, 15 s with its own start, and one ended after it ended the process reads as
  still running. The lookup's limit counts from its start and bounds the read through PowerShell for a busy daemon and
  for one whose engine has no proof alike: 2 s, which the proof shares, for `rerail status`, set-up's look for a daemon
  to keep and a hook's start of the daemon; the stop's 10 s wait for `rerail daemon stop`, set-up's stop of a daemon it
  replaces and both stops of `rerail install --remove`. So on a machine whose policy blocks `powershell.exe` itself and
  where the running package's engine does not load, a busy daemon of 0.1.4 or earlier is not shown to be this home's
  in `rerail install --remove`, which stops with that error, having already taken Rerail out of the coding
  agents. The command that message gives runs PowerShell too, so there open Task Manager's Details tab, show its
  Command line column, end the process with the pid the message names if its command line runs Rerail's
  `daemon-entry.js` for this home, and run the command again. The proof's limit counts
  from the ask and covers the connect (`engineCapabilityProof`, `src/runtime/daemon/engine-proof.ts`). It connects to the pipe
  spelled
  `\\?\pipe\<name>`: Node's wait for a free instance (`WaitNamedPipe`, up to 30 s, in a thread that keeps the asking
  process alive) takes only `\\.\pipe\` names, so while a busy engine's pipe instances are all taken that connect fails
  at once with `ENOENT`, as it does for a pipe that is gone. A plain open of the pipe, closed at once, tells the two
  apart (`EBUSY` while every instance is taken), and the proof tries again on each tick of Windows' timer, about every
  16 ms, until its limit: an instance the engine frees, or a pipe that goes, is found within a tick. A hook's start
  check, which runs before each event, waits longer (`waitForInstance`): while every instance is taken it tries again
  for up to 30 s, as long as Node's own connect waits, and the limit then counts from the connect, so the event still
  reaches a busy daemon that frees an instance in that time; `rerail status`, `rerail daemon start` and
  `rerail daemon stop` keep the limit from the ask. A daemon that stays hung with every instance taken holds each
  hook about 32 s before it gives up and logs its event as lost, and `daemon.json` is kept; `rerail status` says
  `alive but not answering` within the limit, and `rerail daemon stop` ends that daemon. The request never
  goes over the pipe opened as a file: a write its holder never reads would then hold the process until the holder
  ends. On macOS and Linux a pid this user may signal is the daemon; an `EPERM` must pass the same proof, with no pipe
  to list.
- `recordedDaemonAlive` (`src/runtime/daemon-control.ts`) makes both checks above, and every reader of `daemon.json`
  asks it before it sends the capability the file records to the URL it records: `lookupDaemon`, the MCP bridge
  (`src/api/mcp-bridge.ts`), and the status line, the rules link and the start check
  (`src/presentation/session-presentation.ts`). So each of them finds a daemon started elevated, and none sends the
  capability to a process on a reused pid. `processState` (`src/engine/process-liveness.ts`) reads `kill(pid, 0)` once
  for it and for every other pid check.
- On macOS and Linux, the uninstall counts the pid in `main-instance.json` as a daemon that holds the content cache
  only while a process holds `main-instance.lock` beside it (`mainInstanceHolderRuns`): the OS drops that lock however
  the daemon ends, so a reused pid does not keep the cache. On Windows it never asks the lock: asking loads the engine
  from the version folder the uninstall is about to delete, and Windows keeps a loaded DLL from being deleted. There
  `daemonMayHold` counts the pid while it is live and some Rerail engine pipe exists, which at worst keeps a cache no
  daemon uses any more.
- `stopDaemon` sends `POST /native/shutdown` on Windows, with the capability and the native token only `daemon.json`
  holds, and waits up to 10 s for the daemon to close: requests other sessions have in flight finish, and the daemon
  removes its state file and main-instance record. It kills only a daemon still running after that. macOS and Linux
  keep `SIGTERM`. Before each signal the stop proves the process again from what the system shows, never from what
  `daemon.json` says by then: it holds the home's lock as its recorded holder, or started no later than the recorded
  `startedAt`; one that answered as itself while it held no lock stays proven while it runs. The stop asks that after
  the shutdown request and just before the signal, so after its lookup it reads a busy daemon's start once more, and
  asks again before a kill. A daemon that held the home's lock when the stop began, whether it answered or was too busy
  to, stays proven while it runs, as when its exit runs on after it let go of the lock, unless its start reads more
  than 10 s later than `startedAt`, or, where its start does not prove it, the lock belongs by then to another live
  process and `daemon.json` no longer names it. A process the stop does not prove gets nothing: once it has exited the
  stop says it stopped; when the lock belongs to another live process and `daemon.json` no longer names it, the stop
  leaves that record as it is and says it changed, or says stopped once it has sent its `SIGTERM`; one a fact shows is
  another program is left alone and the record naming it removed, as at the lookup; otherwise the stop keeps every
  record and says how to check the process, but leaves a daemon recorded beside a lock file that is there and held by
  no one to exit at the kill, and says it stopped. After a stop that says stopped, `daemon.json` is removed unless it
  cannot be read or names the live process that holds the home's lock as its recorded holder.
  [threat-model.md](threat-model.md) covers the route's access rules.

</details>

## The Claude Code status line

On Windows every refresh of Rerail's status line starts Node (`sh -c '…' <node> <claude-status.js>`, through Git Bash),
which asks the daemon for the session's line. On macOS and Linux a session with no status line of the person's own
prints the line the daemon keeps in a file, with shell built-ins and no Node (`src/hosts/claude/claude-status.sh`);
Windows does not use that yet, since the script has not been run under Git Bash, where `.` takes a Windows path and
the home is not always `$HOME`, and the daemon keeps no such files there (`src/cli/daemon-entry.ts`). Registration sets
no refresh interval on any platform, so Claude Code runs the status line on its own events only
([how Claude Code draws it](in-session-surfaces.md#how-claude-code-draws-it)).

Rerail's status line runs the person's previous status line through Git Bash, as Claude Code ran it, and
ends its whole process tree when it overruns its 2 s budget.

Node's `shell: true` is cmd.exe on Windows, which reads `~`, single quotes and `$(...)` as plain text, so a bash
status line broke once Rerail wrapped it. `previousStatusSpawn` (`src/hosts/claude/claude-status.ts`) runs it with
Git Bash's `bash.exe`: `CLAUDE_CODE_GIT_BASH_PATH` when it is an absolute path, as Claude Code reads it, else the one beside the Git Rerail runs
(`gitBash` in `src/engine/git.ts`), else cmd.exe when there is no Git Bash. Finding that Git stops at the first Git
that runs (`findGit`), which the status line pays for on every refresh.

On a timeout, the status line ends the shell's tree with `endProcessTree` (`src/engine/child-process.ts`), the one
helper that ends a child and what it started. On Windows it runs `taskkill /T /F` on the shell first, while it still
runs, since taskkill finds the tree from a live root, and kills the shell alone only when taskkill fails. Killing the
shell first left Git Bash's real `bash.exe`, and everything the status command started, running with its folder open
after every slow refresh. A shell that has already exited, while a process it started still holds its output, is left
alone: no tree is reachable from it, and Windows may have given its pid to an unrelated process, whose tree taskkill
would end. The line settles at the budget, without waiting for the pipe to close. A Git batch read that times out and
the updater's health check end their children the same way.

## Private folders

Windows ignores the `0700` and `0600` modes Rerail gives its folders and files, so a new folder takes its parent's
access control list (ACL). Rerail gives the folders that hold its secrets an owner-only ACL when they are made outside
the profile folder.

Under the profile folder, the inherited ACL already grants the person, SYSTEM and Administrators alone. A folder made
under `C:\` lets Users read, and Authenticated Users change, what is in it. A Rerail home there (`RERAIL_HOME`) holds
the access capability and every prompt in `rerail.sqlite`, and a checkout's `.rerail\sessions` there holds prompts,
preimages and held steers.

<details>
<summary>How the ACL is set and read</summary>

- `src/engine/storage/private-files.ts` is the one interface on every system: `keepFolderPrivate` keeps a folder its
  owner's, and `openToOthers` says who else may read a secret. On macOS and Linux they set and read mode bits; on
  Windows the folder's ACL. Callers make one call and never branch on the platform.
- `src/engine/storage/windows-acl.ts` sets an ACL with `icacls`: protected, granting the person's SID, SYSTEM and
  Administrators full control, inherited by everything in the folder. It reads one with Windows PowerShell's
  `Get-Acl` in SDDL, which names accounts by SID in any language. Both run by their System32 paths.
- The person's SID comes from `whoami /user`, whatever the account: `S-1-5-21-...` for a local or domain account,
  `S-1-12-1-...` for a Microsoft Entra ID (Azure AD) account, as on most company laptops.
- A Rerail home or `.rerail\sessions` folder Rerail makes outside the profile gets the ACL when it is made, and a home
  an earlier release made gets it at the next daemon launch. A `.rerail\sessions` Rerail did not make (Git makes one
  for a repository that commits a file in it; a person, or Rerail 0.1.4, may have made it) gets it when the daemon
  first opens a session there: the daemon reads the folder's ACL with `icacls` once per folder in its life and, when
  the folder still inherits its parent's, gives it one under which what each account makes there is that account's
  alone. The person may list the folder; each account an entry the folder inherits from its parent let add a folder
  there, unless a deny entry set on the folder itself names it, may still add one, pass through it and read its
  attributes and ACL, never list it: it gets that right on the folder itself, added to any entry already set there
  for it, before the folder stops inheriting. Each file and folder in it,
  the records already there included, grants its maker (CREATOR OWNER), SYSTEM and Administrators alone. Before that,
  each agent host's lock and held-steer folder there (`<host>-locks`, `<host>-pending`) lets those accounts add files,
  and one made later gets the same entry from whoever makes it, so an account sharing the checkout keeps recording. If
  a lock or held-steer folder cannot be shared because `icacls` hit its time limit or did not start, the repair stops
  before the records folder's ACL changes, and the next session tries again. Each `icacls` that reads or sets a
  records folder's ACL, or that of a folder in it, runs with `/l`: a junction or symbolic link another account puts in
  place of one has its own ACL read or changed, never that of what it points to. Windows takes about 0.1 to 0.2 ms per
  file or folder already there to pass the ACL on, twice when other accounts keep the right to add a folder there (one
  `icacls` adds their entry, the next stops the inheritance), neither with a time limit, and no session waits for
  that: a session waits only for the read,
  and one whose own folder is made before the ACL has been passed on (while it is, or just before it is done) first
  gives its own folder the same ACL, one more `icacls`, so what it writes in its own folder is private from its first
  byte. A session, lock or held-steer folder another account made before the first
  repair keeps the ACL it had, as on 0.1.5, since only its maker may change it: the daemon log names a lock or
  held-steer folder, and every account's hooks still lock there through the entries it inherited. Rerail's Git status reads nothing in a records folder (its
  walk never enters one, and its built-in ignores name it, in any letter case where `core.ignoreCase` is on, as Git
  for Windows sets it), so an account that may not list the folder, or read a file Git put there, keeps its
  repository reuse there.
  `rerail remote add` gives the `remote-tokens` folder the ACL before it writes a token there, so a remote's token is
  private before any daemon launch. A failure is reported on stderr, a daemon's log, with `icacls`'s reason, and never
  fails the caller.
- `loadDaemonTls` refuses a TLS private key that `openToOthers` finds other accounts can read, naming those accounts
  and the `icacls` command that fixes it. When this account reads that key, the daemon then serves this computer alone,
  on loopback, and says why (`serveRerailDaemon`), so hooks keep recording while the key is fixed. A key whose ACL it
  cannot read (`Get-Acl` fails), a folder, a file whose ACL keeps this account from reading it, or a file that holds no
  private key stops the start, and so does a `--tls-cert` that names no certificate for the key.

</details>

## The content cache, updates and removal

On Windows the content cache lives outside the roaming part of the profile, and updates and removals work around
files Windows will not replace while they are in use.

<details>
<summary>Where Windows changes what an update or a removal does</summary>

- **Content cache.** The managed installation keeps the machine-wide content store in `AppData\Local\rerail` under the
  profile folder (`mainContentStoreDirectory` in `src/engine/native/rerail-build.ts`), not `~/.cache/rerail`. The path
  is built from the profile folder, never from `LOCALAPPDATA`, which a repository's environment can set. A roaming profile
  copies everything in the profile folder but `AppData\Local` at each sign-in and sign-out, so the store slowed every
  sign-in, and of two machines signed in at once the last to sign out overwrote the other's SQLite files.
- **Loaded native files.** Windows refuses to overwrite or delete a DLL a process has loaded, and Node never unloads an
  addon. `rerail update` stops a daemon running from the package it is about to rebuild better-sqlite3 in. The
  uninstall reads the recorded checkouts through `node:sqlite`, which loads no file from the installation, so it can
  delete the versions folder it ran from.
- **The `current` junction.** Windows cannot rename a junction over another, so the swap takes two renames, and a kill
  between them left no `current`. The updater puts back the newest `current.*.old` it finds.

</details>
