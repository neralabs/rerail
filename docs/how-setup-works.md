# How set-up works

What `rerail setup` does and writes, and how installation, updates, the database and removal work underneath. Short
guide: [Installing Rerail](installation.md). Problems: [Troubleshooting](troubleshooting.md).

## The managed installation

Set-up copies Rerail out of npm's ephemeral `npx` cache into a durable install in `~/.rerail`.

```text
~/.rerail/
├── versions/<version>/node_modules/@neralabs/rerail/  the installed package
├── versions/<version>/node_modules/@neralabs/rerail-engine-<suffix>/
│                                                      its engine for this computer, a package of its own
├── current  →  versions/<version>/node_modules/@neralabs/rerail
├── bin/rerail                                         launcher shim → current/dist/cli/cli.js
├── update-state.json                                  active + previous version, channel
├── daemon.json / daemon.log                           the running daemon
├── claude-status-lines/<session id>                   each Claude Code session's status line, kept by the daemon
├── daemon-port.json                                   the port the daemon comes back on after a restart
├── coding-agents.json                                 the coding agents set-up and rerail install have seen
├── config.json                                        experimental (RERAIL_EXPERIMENTAL_PERSONAL_RULES=1): defaultLocation and personal rules/packs targeting
├── rules/                                             experimental (RERAIL_EXPERIMENTAL_PERSONAL_RULES=1): personal .rerail and .json rules (same loader as <repo>/.rerail/rules/)
├── personal-rules-migration.json                      experimental (RERAIL_EXPERIMENTAL_PERSONAL_RULES=1): one-time SQLite → filesystem migration marker
├── backups/                                           pre-migration backups created before writing personal rules
├── packs/node_modules/@neralabs/rerail-pack-<id>/     Rerail's rule packs you installed (rerail packs)
├── packs/node_modules/[@<scope>/]rerail-pack-<id>/    third parties' rule packs you installed
├── kernels/node_modules/@neralabs/rerail-kernels-<family>/
│                                                      the GPU kernels compiled ahead for this computer's GPU
└── versions/<older>/…                                 the versions rerail update replaced
```

### GPU kernels

Rerail compiles its fixed GPU kernels for this computer's GPU the first time it uses them. The release
compiles them ahead of time instead, as one npm package per generation of GPUs and system,
`@neralabs/rerail-kernels-<family>` (decision 0651). npm cannot tell a GPU apart, so the packages are no dependency of
`@neralabs/rerail`: set-up asks the engine which one this computer's GPU needs and installs it into
`~/.rerail/kernels`, at the installed version.

- **When.** On set-up's install, on `rerail setup` run again, and on each `rerail update`, where the GPU may have
  changed too. A computer whose GPU needs no package, or that has no GPU Rerail uses, gets none. One installed
  already stays until another package is needed: a package for another GPU only goes unused, and a GPU that failed
  to open during one run still needs its package.
- **How.** As rule packs are installed: `npm install --prefix` with no install scripts, then `npm audit signatures`,
  into a staging folder that replaces `~/.rerail/kernels` only once its signature is checked. One install at a time
  per Rerail home.
- **When it fails** (offline, a mirror without the package, a signature that does not verify), set-up says so and
  goes on, keeping the package installed before: Rerail compiles the kernels that package lacks the first time it
  uses them.
- **`RERAIL_GPU_KERNELS_PACKAGE=0`** set for set-up and `rerail update` turns the step off.

## Set-up step by step

The steps match in a terminal and a coding agent; nothing reaches a repository, Git or the database before you say yes.

**0. Checks.** Set-up stops, says what to do and changes nothing on Node below 24, without Git, or on a computer
Rerail has no engine for. Those are musl Linux such as Alpine, glibc older than 2.28, and other systems or processors.
See [Which Git and Node Rerail runs](#which-git-and-node-rerail-runs).

**1. Install.** Set-up runs `npm install` of `@neralabs/rerail@<this version>`, and of this computer's engine package
at the same version, into `versions/<version>`, points `current` at it and writes `bin/rerail`. Nothing is turned on,
no agent connected, no daemon started.

<details>
<summary>How the install works</summary>

- **Two packages.** Core holds no engine. Each of the six engines is a package of its own
  ([the six](installation.md#registry-access)), and set-up installs the one for this computer's system and processor.
  It names that package in the install and tells npm to leave optional dependencies out, so exactly one engine is
  installed whichever npm runs and whatever its `omit` and `optional` settings, and the install fails, saying which
  package, if the registry does not have it
  ([Troubleshooting](troubleshooting.md#npm-could-not-install--the-engine--runs-on-here)). Only `include=optional` in
  your npm settings changes that: npm then installs all six engines inside core as well.
- **The npx copy** is different: plain npm installed it, with the engine packages as optional dependencies of core.
  npm 11.6.2 and the later npm 11 releases install all six there, on every computer, because they do not apply a
  package's `os` and `cpu` to the entries of a dependency's shrinkwrap. That is about 240 MB to download, once.
- `versions/<version>` is a staging folder until it passes validation: package identity, the engine package's integrity
  against the one core's shrinkwrap pins, native kernel loading, a real event-stream round-trip.
- Then `current` is re-pointed atomically and `bin/rerail` (re)written; the npx copy is never used again.
- An install that fails later removes the empty folders it made.
- Skipped when set-up runs from the version `current` points at. Once any version is installed, answer runs
  (`--answer`, `--repo`) and `/rerail-start` skip it too: OMP and Pi run those from the session's own package, which
  may be older than `current`.

</details>

**May Rerail read your sessions.** Asked once per computer: may Rerail read connected agents' sessions (your prompts,
their actions, the files they edit) to check them against your rules?

- **Yes** (`--answer allow`): kept in `~/.rerail/consent.json`, never asked again.
- **No** (`--answer decline`): stops set-up. Rerail stays installed and off.
- **Yes, from a script** (`--allow-sessions`): kept as the yes is, without using up the run's `--answer`, so the run
  goes on to the next question in the same command ([Set-up in one command](#set-up-in-one-command)).

<details>
<summary>Consent details</summary>

- The question comes before set-up reads a repository or connects an agent. A yes also lets Rerail show the
  sessions' events in the dashboard.
- A yes is kept with the run's folder (`--repo`). Reading that folder is still asked. With `--allow-sessions` the
  run's `--repo` is the go-ahead to read it, as in any other run that names one.
- `--allow-sessions` with `--answer allow` or `--answer decline` is an error, and nothing changes.
- A no connects and starts nothing new, and clears an earlier yes so the next set-up asks again. Agents connected
  before stay until `rerail install --remove`. `rerail` stays on `PATH`; the screen says `rerail install --remove`
  takes it off the computer.
- `rerail start` in a repository not set up asks too; an update's health check does not.

</details>

**2. Ask before reading.** Set-up names its Git repository and asks to read it. Outside a repository, or in your home
folder, it asks which folder to start with (type one, or skip for now). `--repo <folder>` names one and is the
go-ahead.

**3. Recommend.** The repository's files and `package.json` dependencies are matched against the rule packs, and each
pack that fits is shown.

<details>
<summary>What the recommendation shows</summary>

- Each fit shows its rule count, why it matched and the folder it would be added in.
- The agents to connect ("Will connect to: …"; `--agents` names others; `--agents none` connects none).
- Pack rules that start on, start off or take options from the repository's own lint config, so the packs run the
  rules its linters run ([The repository's own lint config](rule-scoping.md#the-repositorys-own-lint-config)).
- With no match, no pack is offered; the repository can still start and add packs in the dashboard later.

</details>

**4. Confirm.** [Rule scoping](rule-scoping.md#set-up) explains how each answer attaches packs.

- **Yes, start Rerail** (`--answer start`): installs the packs shown and starts.
- **Change rule packs…** (`--answer choose`): pick from every pack set-up fetched instead.
- **Not now** (`--answer not-now`): installs, connects and turns on nothing.
- To pick packs without a scan, answer the question before with **Skip, I'll pick packs** (`--answer pick-myself`);
  no code is read.

**5. Start, in this repository.** Set-up connects the chosen coding agents, attaches the packs and starts this
repository. Other repositories stay off.

<details>
<summary>What each coding agent gets</summary>

Set-up connects all agents found, unless `--agents` names others. `--agents none` connects none and leaves every
agent's config as it is, for a script or a throwaway Rerail home; `rerail install --agents <ids>` connects one later.
It starts every checkout of the repository not stopped on its own, this one included.

Registrations point at `~/.rerail/current`, so hooks follow an update unchanged. `rerail update` re-registers only
agents already connected, to bring the new version's commands and skills.

- **OMP:** link `~/.omp/agent/extensions/rerail` → `current`; `rerail` MCP server in `~/.omp/agent/mcp.json`. An
  OMP plugin install of Rerail is left alone; the summary says to remove it.
- **Pi:** `packages` entry in `~/.pi/agent/settings.json`, replacing any gallery `npm:@neralabs/rerail` entry but
  keeping its filters.
- **Claude Code:** hooks, status line (wrapping any you had) and
  [sandbox and permission denies](#sandbox-and-permission-entries) in `~/.claude/settings.json`; commands in
  `~/.claude/commands/`. Windows hooks run without Git Bash. Set-up then runs the SessionStart hook once, as Claude
  Code will, from an empty temporary folder: a hook that does not exit 0 with a JSON answer within 30 seconds makes the
  connection a failed one, named in the summary ([troubleshooting](troubleshooting.md#couldnt-connect-claude-code-claude-codes-rerail-hook-)).
- **Codex:** hooks in `~/.codex/hooks.json` (trusted once in the Codex app's Settings > Hooks, or with `/hooks` in the Codex CLI); one skill per command in
  `~/.codex/skills/<name>/SKILL.md`, invoked as `$rerail`, `$rerail-manage` and so on.
- **Cursor:** hooks in `~/.cursor/hooks.json`, commands in `~/.cursor/commands/`, permission denies in
  `~/.cursor/cli-config.json` if the Cursor CLI has written that file.

</details>

<details>
<summary>How config files are written</summary>

- Other tools' entries are kept, though the file is rewritten as JSON indented by two spaces.
- Rerail's own entries, from any install of this package (even one that is gone), are replaced, not duplicated.
- A config that is not plain JSON (a comment, a trailing comma) is left alone. Set-up still connects the other agents
  and starts the repository; the summary names the file, the reason and what to do.
- A `<file>.<timestamp>.bak` is written only on change. Re-running is a no-op.

</details>

**6. Summary.** Set-up lists the packs and rules added, the dashboard link, and agents it could not connect. The run
that starts the repository then has Rerail's daemon open the dashboard, in a terminal and when a coding agent runs it
(`--relay`, `--json`); the link set-up shows is the plain one.

<details>
<summary>What the summary shows</summary>

- The packs added by name ("TSLint in web" when added in one folder), rules on, other repositories Rerail is on in,
  the dashboard link (`#rules`, its Overview, scoped to repository and checkout), and agents that could not be
  connected.
- Commands show as `$rerail-show-me` when Codex is the only agent, and in Codex's form beside the others' when it is
  one of several. Once Codex's hooks are written, a line says to trust them in the Codex app's Settings > Hooks, or with `/hooks` in the Codex CLI: the app asks nothing in the chat.
- With no agent found, it says so, names the supported ones, and says to rerun `rerail setup` once one is installed.
- The daemon is the active install's and serves every repository; one from another version or port is replaced
  (`--port` picks the port).
- The daemon mints the link's one-time code and hands the link to its own opener, so it reaches neither set-up's
  output nor a program set-up's environment chose, and the browser it connects is remembered across daemon restarts;
  in Orca it opens as a tab in the Orca window, as `/rerail-manage` does. Set-up asks it to open nothing over SSH or
  under `BROWSER=none`; whether a display or an opener is there is the daemon's to say. Where no browser opened, the
  summary says to run `rerail manage` in a terminal.

</details>

### Sandbox and permission entries

Set-up denies coding agents access to Rerail's data wherever the agent's user settings document a place for it.

- **Rerail home** (`~/.rerail`, or `RERAIL_HOME`): access token, every repository's history database, installed
  package.
- **Content cache** (`~/.cache/rerail`, on Windows `%USERPROFILE%\AppData\Local\rerail`): parsed files and results.

Agents run commands as you, so only their own sandbox can keep them out.

| Coding agent | What set-up writes |
| --- | --- |
| Claude Code | Sandbox and permission entries in `~/.claude/settings.json` |
| Codex | Nothing |
| Cursor editor | Nothing |
| Cursor CLI | File-tool denies in `~/.cursor/cli-config.json` |
| OMP and Pi | Nothing: no sandbox |

<details>
<summary>General rules</summary>

- Set-up never turns a sandbox on or off, or changes other sandbox or permission settings.
- A Rerail home that is your home folder, or above it, is skipped, since denying it would deny every project. The
  cache is still denied.
- `rerail install --remove` takes out exactly what it added; entries you already had stay.
- Re-running set-up with another `RERAIL_HOME` moves the denies to it.

</details>

<details>
<summary>Claude Code entries</summary>

- Sandbox `filesystem.denyRead` and `filesystem.denyWrite` name both folders. `filesystem.allowRead` reopens
  `current` and `versions` in the Rerail home, so commands can read the installed package but no data.
- `permissions.deny` covers the file tools, which the sandbox does not: `Edit(...)` for both folders; `Read(...)` for
  the whole cache and the Rerail home's data files (`*.json*`, `*.sqlite*`, `*.log*`, `*.lock`, `access-token*`,
  `active-profile*`, `device-secrets/`, `profiles/`, `claude-status-lines/`). The installed package, `bin/` and `packs/` stay readable:
  `/rerail-create` reads its skill there, and a deny cannot be reopened for one folder.
- `sandbox.excludedCommands` holds Rerail's CLI as Rerail commands run it (`<node> <root>/dist/cli/cli.js *`), the
  launcher (`~/.rerail/bin/rerail *`) and `rerail *`. These run unsandboxed under your normal permission rules: what a
  Rerail command pre-approves runs, anything else asks. A Rerail command with a redirect, a `cd` or a `$(...)` stays
  sandboxed and cannot read Rerail's files.
- Hooks, the status line and MCP servers run outside the sandbox, so Rerail's hooks are unaffected.
- The sandbox is off until you turn it on (`/sandbox`). While off, only the file-tool denies apply, and shell commands
  can read and change Rerail's data. On native Windows Claude Code has no sandbox; only the file-tool denies are
  written.

</details>

<details>
<summary>Codex, Cursor, OMP and Pi</summary>

- **Codex:** no stable user setting denies a path; permission profiles can, but are in beta and replace the
  `sandbox_mode` settings. The default `workspace-write` sandbox lets commands write only to the workspace and
  temporary folders, network off: they cannot change Rerail's data but can read it, access token included.
- **Cursor editor:** `sandbox.json` can only add paths, and the editor's agent has no path deny. Sandboxed commands by
  default write only to the workspace and temporary folders, loopback blocked, but can read Rerail's data. "Read
  Access: Workspace" in Cursor's settings makes the agent ask before reading outside the workspace; it covers every
  path, so set-up leaves it alone.
- **Cursor CLI** (`cursor-agent`): `Write(...)` denies for both folders and Claude Code's `Read(...)` denies, for its
  file tools only. Written only when the CLI has written that file; on Windows as native paths
  (`C:\Users\me\.rerail\**`), the only form the CLI matches.
- **OMP and Pi** have no sandbox: their agents can read and change all of Rerail's data.

</details>

## Running set-up again

Re-running set-up connects newly found coding agents, and never asks again in a repository already set up.

Other repositories stay off until you start Rerail there (see [Start and stop](installation.md#start-and-stop)).
Starting one that is not set up runs steps 2 to 6 for it.

<details>
<summary>Details</summary>

- **"Skip for now"** (no repository) connects the agents found and starts Rerail nowhere. Its summary, and the
  install line of a run that installed a new version, name the repository Rerail is already on in (or how many),
  rather than saying nothing is on.
- **In a set-up repository**, it connects the agents found since ("Now also connected" in the summary), then shows the
  summary, or says Rerail is stopped there.
- **`~/.rerail/coding-agents.json`** lists every agent set-up or `rerail install` has seen, except one that could not
  be connected, so the next set-up retries it. Without the file, every agent found counts as new.

</details>

## `rerail` on your PATH

Every set-up run puts `~/.rerail/bin` on `PATH`, so `rerail` runs from a new terminal.

Shells that are not interactive (`zsh -c`, scripts) miss it: call `~/.rerail/bin/rerail` by its full path there.
`RERAIL_MODIFY_PATH=0` stops set-up changing `PATH`.

<details>
<summary>Per-platform files</summary>

On macOS and Linux, a block between `# >>> rerail >>>` and `# <<< rerail <<<` goes into the startup file `$SHELL`
(else the account's login shell) reads:

| Shell | Startup file |
| --- | --- |
| zsh | `$ZDOTDIR/.zshrc` (else `~/.zshrc`) |
| bash | `~/.bashrc`, and the first of `~/.bash_profile`, `~/.bash_login`, `~/.profile` that exists (else `~/.profile`) |
| fish | its own `~/.config/fish/conf.d/rerail.fish` |
| other | `~/.profile` |

The block adds the directory only when `PATH` lacks it, so a file sourced twice adds it once. On Windows the
directory goes first in the user `Path` (`HKCU\Environment`), keeping that value's registry kind and its `%VAR%`
entries unexpanded. First, so PowerShell runs Rerail's `rerail.cmd` before the `rerail.ps1` an
`npm install -g @neralabs/rerail` puts in `%APPDATA%\npm`, which PowerShell's default execution policy refuses to load
([Troubleshooting](troubleshooting.md#windows-powershell-npxps1-or-rerailps1-cannot-be-loaded)). An entry already
there, in any spelling, stays where it is. The Windows
launcher is `rerail.cmd`, with an sh launcher `rerail` beside it for Git Bash, which runs neither `.cmd` nor `.bat`
files by bare name. In Git Bash's own window (mintty), which gives Windows programs pipes instead of a console, that
launcher starts node through winpty, so set-up shows a person its menu.

</details>

<details>
<summary>Ownership, backups and skipped changes</summary>

- **Ownership.** Set-up records that it handled `PATH` in `~/.rerail/launcher-path.json`; from then on `PATH` is
  yours. A block you take out stays out until `rerail setup` runs again. `rerail update` adds the entry only when that
  record is missing.
- **When nothing changes.** Set-up says what it changed. It changes nothing when the entry is in place, with
  `RERAIL_MODIFY_PATH=0`, or, once that record exists, when the running `PATH` already has the directory. Before the
  record exists the running `PATH` does not count: the shell that removed Rerail keeps the directory on its `PATH`
  after the block is gone, so installing again from it writes the block. A block written for another Rerail home is
  replaced.
- **Backup.** A changed startup file keeps one `<file>.rerail.bak` beside it: the file before Rerail last changed it.
  Each change replaces it; `rerail install --remove` deletes it once the block is out.

</details>

<details>
<summary>Non-interactive shells</summary>

The block is in the file an interactive shell reads, so `zsh -c`, `ssh host rerail …` to a zsh account, and scripts
miss it. There, call `~/.rerail/bin/rerail` by its full path, or add the directory to `PATH` yourself in a file every
such shell reads (`~/.zshenv` for zsh).

Rerail does not write `~/.zshenv`: every zsh reads it, scripts included, and on macOS `/etc/zprofile` reorders `PATH`
after it. Coding agents run Rerail by its full path, so they need neither.

</details>

## How set-up asks

Set-up asks as a terminal menu, as text a coding agent relays, or as JSON for a coding agent's own UI.

- **Terminal menu:** when stdin and stdout are TTYs and there is no `--relay`. Move with the arrow keys or a digit;
  Enter answers.
- **Relay:** otherwise, or with `--relay`, each run prints the next question and exits 0. The agent reruns set-up
  with the person's answer as flags.
- **Script:** with `--allow-sessions`, a run that stops at a question exits 1 instead and says which flags answer it.
- **JSON:** `--json` on `rerail setup` and `rerail start` prints one `{ step, screen, question }` object per run.

<details>
<summary>Menu keys and relay flags</summary>

In the menu, ↑/↓ (or k/j) move the `❯`, wrapping around; a digit moves it to that answer; Enter takes it, so `2` then
Enter still works. Ctrl-C restores the terminal and stops set-up; Ctrl-D cancels it. The folder and rule-pack prompts
read a typed line.

Without a terminal (stdin or stdout is not a TTY, as under a coding agent), the agent relays each question as written,
with one command per answer. Answer flags:

- `--answer <allow|decline|yes|other-folder|pick-myself|start|choose|not-now|folder|skip>`
- `--repo <folder>`
- `--agents <ids>` (`omp,pi,claude-code,codex,cursor`), or `none`: works on its own or with any answer; no question
  asks for it.
- `--packs <id@version,…>`: the exact versions an answer installs; a third party's pack by its package name
  (`@acme/rerail-pack-sql@1.0.0`); `none` for none.
- `--allow-sessions`: the yes to reading sessions, without using up `--answer`. Never in an answer command: the run
  that has it records the yes for good.

Each answer run starts from what it is told, so running one twice repeats no earlier step's side effect. Claude
Code's, Cursor's and Codex's `/rerail-start` runs `rerail start --relay`, and every answer command carries `--relay`,
so an agent running commands in a terminal gets these questions, not a prompt waiting on input. On Windows Codex's and
Cursor's `/rerail-start` runs `rerail start --relay --powershell`, since they run PowerShell there: each answer
command is then written for PowerShell (`& '<node>' '<rerail home>\current\dist\cli\cli.js' setup ...`, or the CLI
running set-up until set-up has installed one) and carries `--powershell` too. Every value PowerShell would read goes in single quotes, as
`--packs 'typescript@0.1.1,complexity@0.1.1'`, since PowerShell passes a bare `a,b` to a program as two arguments; so
does the value the agent writes in (`--packs '<packs>'`). PowerShell ends a single-quoted value at any of `'`, `‘`, `’`,
`‚` and `‛`, so the answer for a folder the person names tells the agent to write each of them twice in it (a folder
named `O'Neil` goes in as `'O''Neil'`). Claude Code runs Git Bash on Windows, so its answer commands
are written for a POSIX shell there too, and start with the sh launcher `rerail`. No answer runs `rerail.cmd`: cmd.exe
reads a batch file's arguments again, so a folder named `C:\code\R&D` would end the command at its `&` and run the
rest, and a `%NAME%` in one would expand.

</details>

<details>
<summary>JSON fields</summary>

The JSON object is the only thing on stdout.

- **`step`**: `sessions`, `read-repo`, `confirm-packs`, `pick-packs` or `no-repo` at a question, else `done`,
  `stopped`, or `error` (exit 1). With `--allow-sessions` a question exits 1 too, its `screen` ending with the line
  that says set-up stopped there.
- **`screen`**: plain text for the person.
- **`question`**: each option carries its answer key, label, `detail`, and the arguments that give it (`next.args`,
  starting with `setup` and carrying `--json`). An answer that needs a folder or agent ids also carries `input`, the
  value to ask for first (append `[flag, value]`).

`rerail start --json` in the home folder asks which project to start with. The side effects are the agent lane's.
`--database <file>` names the database an extension was configured with.

</details>

<details>
<summary>The picker in OMP and Pi</summary>

In OMP and Pi, `/rerail-start` always runs this picker through the launcher's `rerail start --json`. Each question's
text shows as a notice, then the question as a select (a text box for a folder or agent ids); the summary shows when
set-up ends. In a set-up repository the first step starts Rerail and says so, with the dashboard link, as
`rerail start` does. Closing a picker stops set-up and turns nothing on. Without a UI (print mode) it shows
`rerail start`'s text. Claude Code, Codex and Cursor relay the questions as text.

</details>

`rerail install` (see [Commands after set-up](#commands-after-set-up)) still connects coding agents on its own, with
`--agents <list>`, `--root` and `--dry-run`.

### Set-up in one command

A script, such as the `install` of a Cursor cloud agent's `.cursor/environment.json`, sets a repository up in one run
by giving every answer at once:

```sh
npx -y @neralabs/rerail@latest setup --agents cursor --repo "$PWD" --allow-sessions \
  --answer pick-myself --packs react@0.1.12,rerail-pack-team@0.1.0
```

- `--allow-sessions` agrees to session reading; `--repo` names the repository and is the go-ahead to start there.
- `--answer pick-myself --packs …` installs exactly those packs, reading no code; `--packs none` starts with none.
- A run that starts Rerail exits 0. A run that still stops at a question (no `--packs`, or a pack or version npm
  doesn't have, which asks for the packs again) exits 1, and its last line says set-up stopped at the question above
  and which flags answer it.

## Which Git and Node Rerail runs

Rerail runs the first safe `git` it finds, and the Node that ran set-up.

After moving to another Node, run `rerail install --refresh` with it first on `PATH` to record it for the launcher,
hooks and status line. Where an older Node took the place of the recorded one at the same path (a package downgraded,
Homebrew's `node` linked to an older formula), `rerail` still runs that path, so run
`node ~/.rerail/current/dist/cli/cli.js install --refresh` instead, with Node 24 or newer first on `PATH`; the hooks'
line gives it with your own path. On Windows run the line's command, since `cmd.exe` passes `~` to `node` as it is.

<details>
<summary>How Git is found</summary>

Rerail reads every repository through the first `git` on `PATH` (`git.exe` on Windows). It skips relative entries,
and entries inside the repository it runs in (the nearest folder above with a `.git`) or a `node_modules` folder, so a
repository's own `bin/` cannot put its `git` first. As a shell does, it passes over a folder named `git` or a `git`
without its execute bit.

With none on `PATH`, it falls back to the usual install locations: Homebrew, Linuxbrew and Nix on macOS and Linux;
Git for Windows and scoop on Windows. On macOS the `/usr/bin/git` stub counts only with the Command Line Tools or
Xcode installed.

The daemon serves every session, so its `PATH` is yours, not that of the coding agent's session whose hook started it:
a session can put a Git of its own first on `PATH`. A daemon start or stop you make yourself, in a terminal and not
through a coding agent (`rerail daemon start`, `rerail daemon stop`, or set-up or `rerail update` where they start the
daemon), records its `PATH` entries that pass the checks above in `~/.rerail/daemon-path.json`, owner-only and holding
nothing else. A daemon a session starts runs with that `PATH`, or with the session's while no such start or stop has
recorded one, and with none of the session's Git variables (`GIT_*`): every Git call the daemon makes, for any
session, inherits its environment.

</details>

<details>
<summary>How Node is recorded</summary>

Set-up records the Node that ran it for the launcher, the hooks and the Claude Code status line. Homebrew's is
recorded by the link `brew upgrade` keeps (`/opt/homebrew/bin/node`), not its versioned `Cellar` folder. Once the
recorded Node is gone (after `nvm uninstall`, say), each falls back to `node` on `PATH`. The status line starts Node
only on Windows and where you had a status line of your own, which Node runs first
([how Claude Code draws it](in-session-surfaces.md#how-claude-code-draws-it)). On Windows Claude Code runs it through
Git Bash, so its `sh -c` fallback works there.
Claude Code's hooks on Windows start through `cmd.exe`, which runs the recorded Node itself while it exists and
`node.exe` from `PATH` once it is gone: each hook event runs two processes, `cmd.exe` and one Node, whatever `PATH`
Claude Code has. Set-up writes the `node` entry instead where it finds no `cmd.exe` by its full System32 path, where
that `cmd.exe` runs no command (`cmd.exe /d /c exit 0` does not end with exit 0, as under the `DisableCMD` policy at
1: [what such a policy does to hooks](windows.md#each-coding-agents-shell)), or where `cmd.exe` would split a path of
the entry: one that holds `%`, `!` or `"`, or one with no space that holds any of `& ( ) ^ | < > , ; =`. Where the
start of `cmd.exe` failed, set-up says so in one line, with what it costs and that `rerail install --refresh` tries
again. Claude Code
finds that `node` on its own `PATH`, and where that is another Node than the recorded one, the launcher starts the
recorded one as a second process on each event. Set-up reads no `PATH` to choose the entry. Where the recorded Node is
there but cannot start, or the launcher ends in a native crash, the `cmd.exe` entry exits 0 with no answer, as the
launcher answers for a hook that fails, so Claude Code shows no hook error.
Rerail 0.2.1 and earlier wrote the `node` entry wherever set-up's `PATH` found the recorded Node, though Claude Code's
`PATH` may find another; `rerail update` writes the `cmd.exe` entry over it, and `rerail status` and the dashboard
count Claude Code as connected with either, reading the settings alone: they start no `cmd.exe` to check.

Rerail 0.1.4 and earlier know only the `node` entry. Run `rerail install --remove` before installing one of them:
its set-up adds its own entry beside each `cmd.exe` one, so every hook runs twice, and its removal leaves the
`cmd.exe` entries, which then fail on every event once its install is gone (Claude Code shows a hook error and goes
on). If that has happened, delete from `~/.claude/settings.json` each hook entry whose `command` ends in `cmd.exe`
and whose `args` name `hook-launcher.js`.

On a Node older than 24, the CLI and the daemon stop with set-up's message, the hooks do nothing, and a status line
that starts Node says `needs Node 24 or newer`. The launcher, the hooks and the status line run the recorded path while
it is there, whatever its version: replacing the Node at that path with an older one leaves them on it.

</details>

## Commands after set-up

Run these from any terminal opened after set-up put `~/.rerail/bin` on `PATH`.

```sh
rerail start             # start Rerail in this checkout (first time: runs set-up's questions for the repository)
rerail stop              # stop Rerail in this checkout; the daemon keeps serving others
rerail daemon start      # start the background daemon (--port, --host, --open, --dev, ...)
rerail daemon stop       # stop the background daemon
rerail status            # whether Rerail is started here, otherwise daemon/database/kernel
rerail version           # the installed version
rerail manage            # opens the dashboard's Overview (--print only prints the URL)
rerail session claude-code ID --open  # this session's status line and page URL; --open opens it
rerail scan --session ID --scope repository --wait  # internal testing, experimental (RERAIL_EXPERIMENTAL_REPOSITORY_SCAN=1 for the daemon): findings at /api/audits?auditId=<run>, not in the dashboard
rerail settings --session ID --mode log             # save this workspace's default
rerail update check      # is a newer version on the channel?
rerail update            # install it
rerail reset             # delete this repository's session history, across all worktrees; rules stay
rerail scrub             # redact secrets from history earlier versions stored (database, ledgers, held steers, daemon.log), and remove rule child folders a stopped process left
rerail rules export      # dump your rules and every repository's configuration to ~/.rerail/rules.json
rerail support-bundle    # write a file of diagnostics to attach to an issue, to ~/rerail-support-bundle.json
rerail install --remove  # ask whether to keep your data, then take Rerail out of every coding agent, stop the daemon, delete the install
rerail install --remove --keep-data    # the same without asking, keeping your data in the Rerail home
rerail install --remove --delete-data  # the same without asking, deleting your data, cache, checkouts' session ledgers and the rest of the Rerail home too
```

In a repository set up before, `rerail start` ends on the dashboard link, with or without `--json`. The link is the
running daemon's, even one of another installed version, which a coding agent's next hook replaces. In OMP and Pi
that comes as soon as `/rerail-start` ends, when the extension attaches its session again. The new daemon tries the
port the old one had first, so the link still points at it unless another program took that port. Each start has a
new access capability; a browser the daemon opened the dashboard in on that port before gets it by itself, and any
other is asked to run `rerail manage` first. Where no daemon runs, `rerail start` starts the active version's, unless
`RERAIL_AUTOSTART` is `0` or `false`; then it says, in place of the link, that the daemon is not running and how to
start it, as a session's start does. Where no daemon could be had for another reason, it shows the link with the
reason after it.

Every coding agent also gets slash commands, from `/rerail` to `/rerail-bug-report`. Restart the coding agent after
installing or rebuilding to load them.

<details>
<summary>Coding agent commands</summary>

The commands are `/rerail`, `/rerail-manage`, `/rerail-create`, `/rerail-start`, `/rerail-stop`, `/rerail-update`,
`/rerail-uninstall`, `/rerail-help`, `/rerail-show-me` and `/rerail-bug-report` (`$rerail`, `$rerail-manage`, and so
on in Codex). In every coding agent `/rerail-manage` has the daemon open the dashboard (in OMP and Pi, Rerail's
extension asks it): as a tab in the Orca window when running under Orca, else in the system browser.

After activating a version, `rerail update` runs that version's `rerail install --refresh`: each connected agent gets
its commands, skills and hooks and loses retired ones; an agent never connected is left alone. Generated command
files and skills are replaced without a `.bak` copy.

</details>

A scan or settings invocation must supply the exact session identity. See the
[scan and settings contract](reference.md#scan-and-settings-controls) for scope, mode, persistence, diagnostics, and
background versus next-event delivery.

## Updates

Rerail updates only when you ask; nothing installs a version in the background. Once a day the daemon asks npm
whether a newer version is out, so the dashboard can say so. Unless you add a remote or turn Merge Assist on (internal
testing), that is the only request Rerail makes on its own, apart from an npm rebuild of the SQLite binding when it
fails to load. `RERAIL_UPDATE_CHECK=0` set for the daemon turns it off ([reference](reference.md#update)).

The only paths are `rerail update` and re-running `npx @neralabs/rerail setup`. `rerail update --channel <tag>` picks
the npm dist-tag (`latest`, `beta`, or `next`).

`rerail update` names each step on stderr as it starts (checking npm, downloading, checking signatures, checking the
new version starts, switching to it) and says when one runs long enough that npm may be stuck
([reference](reference.md#update)). Rule packs update with it: it ends by updating each installed pack to the newest
version that fits the new core (`rerail packs update`; [rule packs](rule-packs.md#rerail-packs)).

### Repository rules and format upgrades

`rerail update` never writes or rewrites files inside your repositories or worktrees. It updates Rerail core, installed
packs, connected coding-agent registrations, and the machine's SQLite database (`$RERAIL_HOME/rerail.sqlite`, backed up
first to `rerail.sqlite.pre-update`). Rules in `.rerail/rules/` and custom rules kept on this computer continue running
as before with no working-tree changes.

- **Main checkouts and recorded copies:** Rerail stores copies of each main checkout's `.rerail/rules/` in the database
  (`checkout_rule_files`) so worktrees and sibling clones run them, committed or not
  ([a repository's own rules](rule-packs.md#a-repositorys-own-rules)). Those stored copies are compiled again with the
  active Rerail on every catalog load and are never deleted when you change Rerail versions. If an older Rerail cannot
  load a rule file written for a newer version, that rule is skipped under its main checkout's path while the rest keep
  running and its recorded row stays intact.
- **Database backward compatibility:** Additive tables such as `checkout_rule_files` and `checkout_manifests` leave `PRAGMA user_version`
  unchanged, so an older Rerail can still open the database, read and write its own tables, and delete checkouts cleanly
  ([Database compatibility](#database-compatibility)).
- **Repository version manifest (`.rerail/rerail.json`):** An optional top-level `.rerail/rerail.json` manifest (`{ "core": ">=0.4.0" }`,
  beside `.rerail/packs.json`) lets a repository declare the semver range of Rerail core versions its `.rerail/` folder needs
  (a regular file of at most 16 KiB, never following symlinks). When absent, no version constraint applies, and `rerail update`
  never creates or edits it. When present and the running Rerail is outside `core`, sessions skip `.rerail/` (`.rerail/rules/`
  and `.rerail/packs.json` repository packs), `rerail scan` fails, and `rerail packs list` and the dashboard Overview report
  `"This repository needs Rerail <range> (you have <current>)."` — plus `Run rerail update.` when the running version is older
  than `<range>`; an invalid or unreadable manifest reports why. Main checkouts' requirements propagate to linked worktrees
  on older branches (recorded in `checkout_manifests`) while leaving `checkout_rule_files` rows intact.
- **Breaking rule-format changes (`rerail.policy/v1` → `v2`):** When a future release introduces a breaking rule format,
  Rerail keeps reading both formats for at least one release and provides `rerail rules migrate`. One
  person runs `rerail rules migrate` in a single checkout of the repository — updating `.rerail/rules/` (preserving rule
  IDs) and raising `.rerail/rerail.json`'s `"core"` minimum in the same commit — and merges it through normal Git
  review; teammates and other checkouts pick up the change via `git pull`, never through an automatic rewrite across
  checkouts.
- **Personal rules on this computer (`$RERAIL_HOME`, experimental behind `RERAIL_EXPERIMENTAL_PERSONAL_RULES=1`):** Unlike team repositories (which `rerail update` never
  writes), machine-local personal rules live in `$RERAIL_HOME/rules/` with optional targeting and `defaultLocation` in
  `$RERAIL_HOME/config.json` using the same `.rerail` folder loader (#1608) when `RERAIL_EXPERIMENTAL_PERSONAL_RULES=1`
  is set. One-time migration from legacy SQLite `library_rules` runs during `rerail update` refresh (and idempotently on
  first daemon/CLI run or `rerail rules migrate`), backing up `rerail.sqlite` before writing and keeping legacy SQLite
  rows archived in place. While the flag is off (the default), `~/.rerail/rules/` and `~/.rerail/config.json` are
  untouched and legacy SQLite `library_rules` continue working unchanged; turning the flag back off after using it
  reverts to the pre-migration SQLite state and drops changes made while the flag was on (new personal rules, edits,
  targeting changes, and copy-on-edit copies whose original By Rerail rule was switched off in SQLite).
- **Verification across releases:** Release journeys (`journeys/flows/update-and-leave.journey.ts`) verify `rerail update`
  across a rolling window of recent published stable releases plus the oldest supported updater release (`0.2.1`),
  checking that updates never touch repository files and keep rules, history, and worktree steering working.

<details>
<summary>Registry and credentials</summary>

`@neralabs/rerail` and its engine packages are published only to npmjs (`https://registry.npmjs.org/`). Rerail adds
no registry configuration: `setup` and `rerail update` run the `npm` on your PATH (on Windows, the npm beside their
Node), with your normal npm configuration. A mirror or proxy named there must serve the engine packages as well as
core ([Registry access](installation.md#registry-access)).

If your npm token for npmjs is invalid or expired, npm-backed commands such as `rerail update` report that the npm
registry credentials are missing or expired; sign in again with `npm login`, or remove the token. Rerail redacts
`_authToken` and `_password` values from any npm output it prints.

</details>

<details>
<summary>How updates are verified</summary>

`rerail update` asks for the latest version from an empty temporary folder, so a repository's own `.npmrc` cannot
choose the registry; your `~/.npmrc` still applies. It installs without running any install scripts, then checks
registry signatures and provenance attestations of everything installed with `npm audit signatures`, before running
any of it.

A signature that does not verify stops the update with nothing installed. A registry that publishes no signing keys,
as some private mirrors do, gets a warning naming it, and the update goes on.

The engine package is checked once more: the integrity npm recorded for the one it installed must equal the integrity
core's own `npm-shrinkwrap.json` pins for it, or the update stops with nothing installed. An engine named in the
install is resolved by npm on its own, without core's shrinkwrap, so this comparison is what ties the engine to the
core it came with. Core pins a SHA-512. Where the registry gave npm only a SHA-1 to record, npm hashes the tarball it
installed (`npm pack --dry-run`), and that SHA-512 is compared.

</details>

<details>
<summary>What an update downloads</summary>

- **Core and one engine package**, about 50 MB together, besides core's dependencies: an engine package is 35 to
  42 MB and core about 12 MB. They land side by side in `versions/<version>/node_modules`.
- **The first update from 0.1.5** downloads all six engine packages, about 240 MB. The version you update from runs
  the update, and 0.1.5 installs core alone and leaves its dependencies to npm, which installs all six inside core's
  own `node_modules` on npm 11.6.2 and the later npm 11 releases. That install works; the update after it downloads
  one engine.
- **Keep an install on the system that made it.** It holds the engine for the system and processor of the Node that
  installed it, so a `~/.rerail` copied or mounted into another system, a container included, has no engine there:
  run set-up inside it instead.

</details>

## The database

One database, `~/.rerail/rerail.sqlite` (`$RERAIL_HOME/rerail.sqlite`), holds every repository on the computer; `rerail status` names it.

[Rerail database](reference.md#rerail-database) covers what it holds and what `rerail reset` and `rerail scrub` do to
it; [Deleting your data](privacy.md#deleting-your-data) covers removing it.

`rerail update` first copies it to `rerail.sqlite.pre-update` beside it, kept only when the version changes: the
database before the now-active version, to put back by hand (see [Database compatibility](#database-compatibility)).

## The content store

Policy evaluation caches parsed files and results in a content store; where the package lives, not a flag, picks which one.

The managed installation uses `~/.cache/rerail/content-v11.sqlite`, and on Windows `%USERPROFILE%\AppData\Local\rerail\content-v11.sqlite`, out of
a roaming profile's reach (earlier releases kept it in `~/.cache/rerail` there too; the uninstall removes that copy); a
build from a Git checkout uses `<checkout>/.rerail/content-v11.sqlite`. `RERAIL_CONTENT_STORE_PATH` overrides either location.

Rerail 0.2.0, first published as 0.2.1, moved the store from `content-v1.sqlite` to `content-v5.sqlite`, so the first run after updating from an
earlier version rebuilds it. The old file (with its `-wal` and `-shm`) is no longer read and stays beside the new one
until you delete it; the managed installation's goes when `rerail install --remove` deletes the content cache folder.

<details>
<summary>Which store a build uses</summary>

- **Managed installation** (a package under `~/.rerail/versions/<version>/` or `$RERAIL_HOME/versions/`, normally
  loaded through `current`): owns the machine-wide `~/.cache/rerail/content-v11.sqlite`.
- **Any build from a Git checkout** (source, `dist/`, tests, benchmarks, every worktree):
  `<checkout>/.rerail/content-v11.sqlite` (`.rerail/` is gitignored), so a checkout on a newer store schema never
  changes the store the installed version reads.
- **Neither** (say, an `npx` copy, or a package `npm install` put in a folder of its own): no store, so no code rule
  runs. The daemon reports its engine unavailable with the reason: `rerail status` prints it and exits 5, the session
  footer says `engine unavailable`, and `daemon.log` and the support bundle name it
  ([troubleshooting](troubleshooting.md#engine-unavailable-no-code-rule-can-run-)).

The file name follows the store's compatibility floor (`v5` today) and changes when the floor rises.

</details>

## One main instance

At most one main Rerail instance runs per machine: the managed installation's daemon, the only process that opens the machine-wide content store.

If a second main daemon exits at startup with `Another main Rerail instance is running: pid …, version …`, stop that
process (`rerail daemon stop`, or end it by pid) and start again.

<details>
<summary>The lock</summary>

The daemon holds an exclusive OS lock (`flock` / `LockFileEx`) on `~/.cache/rerail/main-instance.lock` (on Windows
`%USERPROFILE%\AppData\Local\rerail\main-instance.lock`) for its whole life, and records its pid, version, package root and start time
beside it in `main-instance.json`. The OS drops the
lock however the daemon ends, `kill -9` included, so there is never a stale lock to clear.

A second main daemon can come from another `$RERAIL_HOME`, or be an orphan its `daemon.json` no longer names.
`rerail daemon start` prints its exit message from `daemon.log`.

Within one Rerail home every build, a checkout's included, runs one daemon. The daemon holds `locks/daemon.lock` in the
home the same way, before it opens the database or binds a port, and a second daemon started there exits with
`Another Rerail daemon (pid …) runs in …`. The daemon checks every second that `daemon.json` holds what it wrote and
writes the file again when it is gone or differs, so a start or a stop that finds the lock held and no `daemon.json`
waits for it and then uses or stops that daemon, instead of starting another. It stops that check for good once its
home was moved or removed, so a home made again at the same path never gets a `daemon.json` naming a daemon that does
not hold it. Asking the lock loads the native engine, so a start or a stop asks it only when `locks/daemon.json`, the
record the holder keeps beside the lock, names a process that runs, and on Windows only while the home's engine pipe
is there too: Windows keeps a loaded engine from being deleted, and `rerail install --remove` stops the daemon before
it removes `versions/`. Where the lock cannot be asked or taken (the engine does not load, or the lock file does not
open), no start or stop waits on it, and the daemon runs without it, kept to one by its engine socket or pipe, as
before the lock.

</details>

<details>
<summary>What goes through the daemon</summary>

Everything else goes through the daemon, not in-process evaluation. The Claude Code, Codex and Cursor hooks, OMP and
Pi sessions, and `rerail events` streams (in internal testing) send events to it, starting it when it is not running,
after a reboot too (unless `RERAIL_AUTOSTART=0`). When several of them find it down at once, one starts it: a start
in the background first creates `autostart.claim` in the Rerail home, naming the process it launches, and the others
leave the start to that one. The claim ends when that start ends, whether the daemon came up or not. Its launcher
renews it every second while it runs, for 45 s at most, and a claim nothing renewed for 5 s no longer holds, so a
launcher that was killed holds a start back for 5 s at most, whatever process gets its pid. CLI commands such as
`rerail settings` and `rerail scan` (in internal testing) use its API.

Any other process opening the machine-wide store gets an error and a failed policy run, not a second writer.
Development builds never take the main-instance lock and never open that store.

</details>

<details>
<summary>How updates hand over</summary>

Updates hand over without overlap. `rerail update` activates the new version and ends with a step the new version
runs (`rerail install --refresh`), which stops a daemon still running the old one, waits until that process has exited
and the OS has released its lock, then starts the new daemon on the same address and port, which takes the lock. It leaves the old
daemon running, and says how to restart it, under `RERAIL_AUTOSTART=0`, when it does not answer or refuses its
capability, when it was started with `--dev`, TLS, `--allow-remote` or `--public-host`, which it cannot start the
new one with, or when it runs Rerail 0.1.4 or earlier on Windows, whose record does not say which of those it was
started with. A coding agent's next hook or session from the new version replaces a daemon still running the old one,
and `rerail setup` replaces a stale daemon, the same way. A `rerail events` stream (in internal testing) that outlives an update sends to
whichever daemon is running and never brings its own version back.

</details>

## Database compatibility

`rerail.sqlite` records its compatibility floor in `PRAGMA user_version`: the oldest schema version a Rerail must read to open it.

Once a newer Rerail raises the floor, older versions refuse the file. To run an older version against it anyway, put
back the copy `rerail update` took before that version change:

1. Stop Rerail (`rerail daemon stop`) and close the coding agent sessions that have it open.
2. Keep `rerail.sqlite` elsewhere if you need what changed since the update.
3. Copy `rerail.sqlite.pre-update` over `rerail.sqlite`.

A file stamped by a newer Rerail, or written by other software, is refused with an error and left untouched. Move it
aside (or point `RERAIL_HOME` elsewhere), start again, then re-import your rules with `rerail rules import`.

<details>
<summary>How migrations run, and which copy is kept</summary>

A newer Rerail that first opens the file (the daemon, `rerail start`, set-up, or a command, hook or status line that
only reads) runs the pending migration steps in one transaction. A failing step leaves the file as it was. A process
that cannot write the file gets an error naming those steps, and the file is left as it was. Once the file has this
version's shape, an open only reads it, so it does not wait while another process writes, as `rerail scrub` does.

On a large history the steps can hold the write lock for minutes, and the daemon runs them in its start, before it
answers anything. It logs `rerail: upgrading …` to `daemon.log` and records the upgrade in `rerail.sqlite.upgrading`
until the steps commit or fail. Meanwhile hooks leave their events in `untaken-events` (up to 256 events and 16 MiB),
and the daemon checks them once it answers. `rerail status` says the daemon is upgrading, for how long, and how many
events wait; `rerail update` says it is replacing the daemon; a command that needs the steps, such as `rerail stop`,
says to try again later ([troubleshooting](troubleshooting.md#the-database-is-being-upgraded-by-another-process)).

Moving each audit's rule provenance to one shared copy is not part of a step: the step adds two tables and a column,
and records the last audit the database holds; the daemon moves the provenance of the audits up to that one once it
starts, on a thread of its own, so it keeps answering hooks during the move. Each transaction moves as many audits as
fit in about 100 ms, at most 100, with a pause between two, so the open that upgrades the file returns at once and
other processes keep writing during the move. While another process holds the database, as `rerail scrub` does for
seconds on a large file, or keeps it from being read, as while it recovers the database after a crash, the move waits
and tries again every 150 ms, then goes on; stopping the daemon ends that wait at once. A daemon stopped partway goes
on at its next start. Each check the daemon makes on the thread that answers hooks, whether audits are left to move
and whether an older Rerail recorded one in the last 7 days, reads at most one audit through an index, however long
the history, and one more for each audit whose damaged rule provenance the move left as it is (below): a later start
finds nothing left to move that way and takes no write lock.

The pages that held each audit's own copy are zeroed, as every delete's are, and stay in the file: new history fills
them before the file grows again. The daemon runs no `VACUUM`, since one holds the write lock until it commits, seconds
on a large file, and another process's write fails once it has waited 5 s. `rerail scrub` gives the space back to the
disk when you run it. To copy the database while the daemon runs, copy `rerail.sqlite-wal` with it, or stop the daemon
first: during the move it writes every few hundred milliseconds, and a copy of `rerail.sqlite` alone can come out
damaged.

A Rerail older than this one reads an audit's rule provenance only from the audit's own row, so the move waits while
one may still be using the database: it starts only once the last audit an older Rerail recorded, with rules on or
none, began 7 days ago. The new version marks every audit it records with its shared copy, an empty one included, and
the move marks each audit it moves, so an audit without that mark is an older Rerail's. The audits recorded before the
update count too, so with only the new version running the move starts 7 days after the last audit recorded before
the update, and an older Rerail reads the audits recorded before the update in full that week, as before. While it
waits, the daemon writes why and until when to `daemon.log` when the wait begins, and again when it finds another
audit to wait for, as when an older Rerail has recorded one since. It looks again an hour later, or when the wait ends
if that comes first, so an older Rerail that keeps recording adds at most one line an hour, and after the computer
sleeps the move starts at most an hour late. A move that finds such an audit before its next batch stops there and
waits the same way; the audits it has not reached keep their provenance in their row. The move takes the audits in
the order they were recorded, up to the last one the update recorded, whatever the computer's clock read when each
began, so it reads none of the rows an older Rerail recorded after the update. Where that audit is gone, as after
`rerail reset` deleted its repository's history, the move takes them up to the first one that began after the update,
and reads that one row. An audit whose rule provenance in its row is not a JSON array, which only a damaged file or a
hand edit leaves, stays as it is and reads as before, while the others move. The move names such an audit in
`daemon.log` when it reaches it: once when the move runs to its end, again when a move stopped partway goes on,
which is at the next start after the daemon stopped or when the wait for an older Rerail's audit ends, and not at all
when every audit left to move is such an audit, since no move starts then. Each daemon start reads every such audit in
full on the thread that answers hooks: about 0.1 ms for one of 189 KB, and 0.4 ms when the file is not in the page
cache (Linux x64).

Most steps add a column or a table, which older versions read correctly: the floor stays, an older Rerail still opens
the file, and a hook or the status line runs such steps itself. A step an older version would misread raises the
floor. It waits for the new version's daemon or a command that writes; until then a hook or the status line says to
run `rerail daemon start`.

A scan request or an audit whose stored JSON is not a JSON array, which only a damaged file or a hand edit leaves,
fails no step. A step that reads that JSON (a scan request's audit ids, an audit's violations and rule revisions)
leaves the row out of what it derives, and the process that ran the step names the row once on its error output, which
is `daemon.log` for the daemon and the terminal for a `rerail` command; a hook's error output reaches no one. The
audits such a scan request names stay in its session's history, even once the row is mended, since each step runs
once.

Storing each new audit's rule provenance once sets no floor, so coding agents on different Rerail versions keep
sharing the file. An older Rerail reads an empty rule provenance for each audit a newer one wrote or moved, in its
`audits_list`, its support bundle and what its remote sink sends. Its dashboard and steering never read the
provenance, and work as before. The audits it writes keep their provenance in their own row, where both versions read
it, and the move leaves them there. Since the move waits while an older Rerail records audits (above), one that keeps
running beside the new version, and records an audit at least once every 7 days, reads the audits recorded before the
update, and its own, in full, as before. One started again after the move reads those recorded before the update
empty, while `rerail.sqlite.pre-update`, the copy `rerail update` took before the update, holds each in full until a
later update replaces it.

An update that finds nothing newer, or fails, keeps the copy from the last version change. One that changes the
version but cannot take a copy removes the old one, which no longer holds the database before the now-active version.

</details>

## Removing Rerail in detail

`rerail install --remove` asks one question, and `/rerail-uninstall` in a coding agent asks the same one through the
agent. Your data is the rules kept on this computer, the history and the settings.

- **Uninstall and keep my data** takes Rerail off the machine and leaves your data where it is, in the Rerail home.
- **Remove everything** takes Rerail off and deletes your data too. This cannot be undone.

```sh
rerail rules export --output ~/rerail-rules.json   # optional: a portable copy of your rules
rerail install --remove                            # ask which, then remove
rerail install --remove --keep-data --dry-run      # print what keeping your data would change
rerail install --remove --keep-data                # uninstall and keep your data
rerail install --remove --delete-data --dry-run    # print what removing everything would delete
rerail install --remove --delete-data              # remove everything
```

At a terminal it asks before it changes anything, with keeping your data under the cursor. "Remove everything" lists
what it deletes and asks once more, with changing nothing under the cursor. Ctrl-C or Ctrl-D at either question, or
"No, change nothing", leaves Rerail as it was. Where nobody can be asked (stdin or stdout is not a terminal, as in a coding agent's shell, CI or a
script) and neither flag is given, it keeps your data, which can be taken back, and says so on its first line. A dry
run asks nothing and shows the uninstall that keeps your data unless `--delete-data` is given.

Restart open harness sessions afterwards: their loaded hooks point at files that are about to go.

### Getting your data back

Set Rerail up again with `npx @neralabs/rerail setup`. Set-up opens the data where the uninstall left it, in the Rerail
home, so your rules and history are back with no restore step. The uninstall's last lines name the folder, this command
and the one that deletes the data instead (`npx @neralabs/rerail install --remove --delete-data`, since the `rerail`
command is gone by then).

An uninstall by Rerail 0.2.6 or earlier moved the database into `~/.rerail-clean-YYYYMMDD/rerail-home/` instead: its
`rerail.sqlite`, with the `rerail.sqlite-wal` and `rerail.sqlite-shm` files beside it when there were any. To get it
back:

1. If you have set Rerail up again since, close your coding agents' sessions and run `rerail daemon stop`, so nothing
   has the database open. Then move every `rerail.sqlite*` file in the Rerail home aside: they hold what Rerail
   recorded since, and the backup replaces them.
2. Move every `rerail.sqlite*` file in the backup's `rerail-home` folder into the Rerail home, together.
3. Set Rerail up again with `npx @neralabs/rerail setup`.

A release refuses a database a newer release wrote. To go back to an older release, remove everything, or move
`rerail.sqlite` out of the Rerail home before you install it.

### What each removal leaves behind

Uninstalling and keeping your data leaves:

- **Rerail home** (`~/.rerail`): your data. `rerail.sqlite` holds the rules kept on this computer and every
  repository's history; the rest is Rerail's settings, logs and records, such as `consent.json`, `coding-agents.json`,
  `daemon.log`, `access-token`, `locks`, `profiles` and `device-secrets`. The output names each.
- **Session ledgers:** `<checkout>/.rerail/sessions` in every checkout, and ledgers under a custom `RERAIL_STORAGE_ROOT`.
- **Backups** an uninstall by Rerail 0.2.6 or earlier made: `~/.rerail-clean-*`. The output names each.
- **Agent config copies:** a `<file>.<timestamp>.bak` beside each agent config file Rerail changed.
- **Device secrets** of `rerail activate` profiles, in the system credential store.
- **The content cache**, only while another Rerail home's daemon holds it.

Removing everything leaves nothing Rerail wrote in its home, and deletes the home once it is empty. It leaves only what
it cannot reach, and names each in its output with the command that deletes it:

- **Agent config copies:** each `<file>.<timestamp>.bak`. They hold your own settings from before Rerail changed them.
- **Unrecorded checkouts:** `.rerail/sessions` in a checkout the database never recorded.
- **A custom `RERAIL_STORAGE_ROOT`:** the folder it names, which may hold your own files.
- **A held cache:** the content cache, or the `RERAIL_CONTENT_STORE_PATH` store, while another Rerail home's daemon
  holds it.
- **A shared home:** in a Rerail home shared with other files (`RERAIL_HOME=$HOME`), those files, with any `bin`,
  `versions` or `packs` folder that holds some of them.

<details>
<summary>What it removes</summary>

- **Unregisters** everything naming this installation, leaving other tools' entries alone. Each changed file gets a
  `<file>.<timestamp>.bak` beside it. Removed:
  - harness hooks, and the Claude Code status line and commands;
  - the sandbox and permission denies set-up added to `~/.claude/settings.json` and `~/.cursor/cli-config.json`;
  - the Cursor commands, the Codex skill, and the OMP extension symlink and MCP entry;
  - the Pi package entry (an `npm:@neralabs/rerail` one too, when it removes the managed install);
  - a folder that held only what it removed: each `~/.codex/skills/rerail*` (and `~/.codex/skills` when those were
    all it held), and `~/.omp/agent/extensions` when the link was all it held.
- **Stops the daemon**, which closes the database and checkpoints its write-ahead log. Keeping your data, it moves
  nothing: `rerail.sqlite` stays in the Rerail home.
- **Removes the `PATH` entry** set-up added from every shell startup file (or the Windows user `Path`).
- **Deletes the installation**, last: `~/.rerail/current`, the launcher's `~/.rerail/bin`, every version under
  `~/.rerail/versions` with `update-state.json`, the rule packs in `~/.rerail/packs`, and the cache `~/.cache/rerail`
  (on Windows `%USERPROFILE%\AppData\Local\rerail`, and the `~/.cache/rerail` an earlier release used there; left alone, and said so, while
  another Rerail home's daemon holds it).

</details>

<details>
<summary>What it keeps</summary>

In `bin`, `versions` and `packs` it deletes only what Rerail put there. A folder that also holds other files (a Rerail
home shared with them, as with `RERAIL_HOME=$HOME`) is kept with those files, and named.

It prints each path it removed and, keeping your data, ends on where it is: the Rerail home, `rerail.sqlite` and
Rerail's settings, logs and records in it, then the command that brings them back and the one that deletes them. In a
home that also holds other files, only Rerail's files in it are named.

</details>

<details>
<summary>Locked files</summary>

A file it cannot remove, such as one Windows holds while a session still runs Rerail, is named with the command that
finishes the job once that session is closed. The rest of the uninstall has happened, so it still exits 0.

- PowerShell: `Remove-Item -LiteralPath '<path>' -Recurse -Force`; for the `current` link,
  `[System.IO.Directory]::Delete('<path>')`, which removes the link, not what it points at.
- Elsewhere: `rm -rf <path>`.

</details>

### Removing everything, data included

`rerail install --remove --delete-data`, or the answer **Remove everything**, does all of the above but deletes your
data instead of keeping it, then deletes the rest of the Rerail home, printing each path it deletes.

Nothing it deletes can be restored, so export your rules first if you may want them back.
`rerail install --remove --delete-data --dry-run` lists what it would delete.

<details>
<summary>What it deletes</summary>

- **Databases:** `rerail.sqlite` and `harness.sqlite` in the Rerail home, with every file named after them (`-wal`,
  `-shm`, journals). Set-up keeps `harness.sqlite`, the coding agents' recovery records, in `~/.rerail` whatever the
  Rerail home, so with `RERAIL_HOME` elsewhere it is deleted from `~/.rerail`, and `~/.rerail` too once it held nothing
  else. When `~/.rerail` is another Rerail home (it holds `rerail.sqlite` or `current`), the records stay for that
  home's own uninstall, and the output says so.
- **Backups:** every `~/.rerail-clean-*` an uninstall by Rerail 0.2.6 or earlier made.
- **Session ledgers:** `<checkout>/.rerail/sessions` of every checkout the database recorded (read before the
  database goes), and the checkout's `.rerail` when the ledgers were all it held. A checkout that no longer exists is
  skipped. Links are never followed: a `.rerail` that is a link is left alone, and a `sessions` link is removed as a
  link, never its target. Ledgers written elsewhere with `RERAIL_STORAGE_ROOT` are not found.
- **Content cache:** `~/.cache/rerail`, on Windows `%USERPROFILE%\AppData\Local\rerail` (kept while another Rerail home's daemon holds it, as above), and the file
  `RERAIL_CONTENT_STORE_PATH` names, with its sidecars, when it is set.
- **The Rerail home:** everything else Rerail wrote there (settings, logs, records, locks, profiles, device secrets),
  then the folder itself once it is empty. A home shared with other files keeps them.
- **Device secrets in the system credential store:** the one each `rerail activate` profile keeps in the macOS
  Keychain, Secret Service or Windows Credential Manager.

`--delete-data` only goes with the whole uninstall: with `--agents`, or with `--root` naming a checkout other than the
active install, it refuses before changing anything.

</details>

## Developing from a checkout

A source checkout can stand in for the published package as your managed installation.

It builds and tests with Node.js 24+, npm, Rust, and [`just`](https://github.com/casey/just); see
[Development setup](../CONTRIBUTING.md#development-setup) in the contributing guide.

```sh
just rerail-dev --install-bridge
```

This builds the checkout, activates it as `~/.rerail/current` the way `setup` activates a published version, writes
the launcher, registers every harness, and starts the checkout's dev daemon on the default home. Its hooks name
`~/.rerail/current`, never the checkout path.

- `just nuke-rerail` removes it again (with a backup).
- `npx @neralabs/rerail setup` returns to the published package.
- Restart harness sessions after every rebuild.
