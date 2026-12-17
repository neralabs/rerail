# Installing Rerail

One command in your repository installs Rerail under your home folder, connects your coding agents and, once you say
yes, starts Rerail there.

Details: [How set-up works](how-setup-works.md). Problems: [Troubleshooting](troubleshooting.md). From source:
[Developing from a checkout](how-setup-works.md#developing-from-a-checkout).

## Requirements

Set-up checks these first and changes nothing if one is missing. With no Node at all there is no `npx` to start
set-up, so check Node yourself: [Install](#install) says how.

- **Node.js 24** or newer.
- **Git** on your `PATH`; Rerail reads every repository through it.
- **macOS, Linux with glibc 2.28 or newer, or Windows**, on arm64 or x64 (no Alpine or other musl Linux).
- **npmjs** access, with no npm account.

<details>
<summary>Platform and registry notes</summary>

When a requirement is missing, set-up stops and says what to do. Native engines ship prebuilt, one npm package per
system and processor, so nothing is compiled on your machine: set-up installs Rerail and the engine for yours.
[Supported and not supported](#supported-and-not-supported) has the full platform list.
[Registry access](#registry-access) covers npmjs, the only registry Rerail is published to, the engine packages and
mirrors.

</details>

## Install

Run set-up in your repository; it turns nothing on until you say yes.

```sh
npx @neralabs/rerail setup
```

That needs Node.js 24 or newer; `npx` comes with Node. Check with `node --version`: `command not found` means Node is not
installed, so set-up cannot start to say so. Install it from [nodejs.org](https://nodejs.org) or with Homebrew
(`brew install node`), nvm, fnm or Volta, then run the command in a new terminal.

It installs Rerail under `~/.rerail`, without admin rights or, on Windows, Developer Mode, and asks:

1. **Read sessions?** "No" stops set-up with Rerail installed and off.
2. **Read this repository?** Or skip the scan and pick rule packs yourself.
3. **Start?** Accept the suggested rule packs, change them, or answer "Not now".

<details>
<summary>What each question covers</summary>

1. Asked once per computer: may Rerail read your coding agents' sessions (what you ask, what they do, the files they
   edit) to check them against your rules?
2. Outside a repository it asks which folder to start with, or lets you skip; `--repo <folder>` names one. If you skip
   the scan and pick rule packs yourself, no code is read.
3. It shows the suggested rule packs, each with why it was suggested, or why none matches, and the coding agents it will
   connect. "Not now" installs, connects and turns on nothing.

Connecting a coding agent adds Rerail's commands to it, and the commands load Rerail's skills: instructions, in
Markdown, that the agent follows for `/rerail-create` (write a rule) and `/rerail-bug-report` (work out what went
wrong). Codex receives every command as a skill, in `~/.codex/skills/`. `rerail install --remove` takes them out again
([what each coding agent gets](how-setup-works.md)).

</details>

On yes, it connects your coding agents and starts Rerail in this repository only. Start a new coding agent session
there; `rerail manage` opens the dashboard.

<details>
<summary>Agents, answering and relay mode</summary>

Set-up connects the coding agents it finds (Claude Code, Codex, Cursor, OMP and Pi), or only those named with
`--agents`. It ends with a summary and a dashboard link. Open `rerail manage` in a new terminal.

In a terminal, answer with ↑/↓ and Enter, or type the answer's number. To have a coding agent install Rerail, ask it:
it runs `setup --relay` and asks you each question in the session.

</details>

### Running set-up again

Set-up is idempotent, so rerunning it doubles as an upgrade.

<details>
<summary>What a rerun connects</summary>

In a repository already set up, it changes nothing there. It connects only coding agents installed since set-up or
`rerail install` last looked.

It skips agents you left out with `--agents` or removed with `rerail install --remove --agents <id>`. Name one to connect
it anyway, for example `npx @neralabs/rerail setup --agents codex`.

</details>

## What it changes on your machine

Set-up writes to three places outside the repository, and to nothing before you say yes.

- **`~/.rerail`**: the package, the `rerail` launcher and your rules and history.
- **Your shell's startup file**, so `rerail` runs in new terminals.
- **Your coding agents' user settings**: hooks or an extension, commands and denies.

<details>
<summary>Exact files and entries</summary>

- **`~/.rerail`** (or `RERAIL_HOME`): the package and its engine for this computer, the `rerail` launcher in
  `~/.rerail/bin`, the database of your rules and session history (`rerail.sqlite`), and the daemon's files. The cache
  is `~/.cache/rerail`, on Windows `%USERPROFILE%\AppData\Local\rerail`. On Windows, a `RERAIL_HOME` set-up creates
  outside your profile folder gets an access list that lets only you, SYSTEM and Administrators in, since a new folder
  under `C:\` lets every local user read it.
- **Shell startup file**: a block between `# >>> rerail >>>` and `# <<< rerail <<<` on macOS and Linux, or the user
  `Path` on Windows. `RERAIL_MODIFY_PATH=0` leaves `PATH` to you.
- **Coding agent settings** in `~/.claude`, `~/.codex`, `~/.cursor`, `~/.omp/agent` and `~/.pi/agent`. The denies keep
  the agent out of Rerail's data. Other tools' entries stay; each changed file gets a `<file>.<timestamp>.bak` backup
  beside it.

Nothing in the repository, its Git metadata or the database changes before you say yes.

</details>

[How set-up works](how-setup-works.md) lists every step, file and entry.

## Other ways to install

Pi and OMP can install Rerail through their own package managers; set-up then takes over.

### From Pi's package gallery

`pi install npm:@neralabs/rerail` works; Rerail is in Pi's [package gallery](https://pi.dev/packages). The next Pi
session loads Rerail and says to run `/rerail-start`, which finishes set-up.

<details>
<summary>How the managed install takes over</summary>

`/rerail-start` also replaces the `npm:@neralabs/rerail` entry in `~/.pi/agent/settings.json`, in place, with the managed
install, `~/.rerail/current`. Pi then loads one copy, and `rerail update`, not `pi update`, governs the version. A gallery
install made after set-up is swapped the same way, by `/rerail-start` again or the next `rerail update`.

</details>

### From OMP's plugins

After set-up, run `omp plugin uninstall @neralabs/rerail` if you used `omp plugin install @neralabs/rerail`, then
restart OMP. Set-up cannot replace OMP's copy, so both would load; set-up and `rerail update` remind you while it stays.

### On Cursor cloud agents

A Cursor cloud agent runs on a VM that Cursor prepares from the repository's `.cursor/environment.json`. It loads only
the repository's own `.cursor/` files (`.cursor/hooks.json` and `.cursor/commands/`), never `~/.cursor/hooks.json` or
`~/.cursor/commands/` from the VM's home folder, and fires no session start or end, so set-up alone records nothing and
surfaces no `/rerail-*` commands there. Set Rerail up in `install`, and run `rerail start --cursor-cloud` there and in
`start`:

```json
{
  "install": "npx -y @neralabs/rerail@latest setup --agents cursor --repo \"$PWD\" --allow-sessions --answer pick-myself --packs <id@version,…> && ~/.rerail/bin/rerail start --cursor-cloud",
  "start": "~/.rerail/bin/rerail start --cursor-cloud"
}
```

Commit this file on the repository's **default branch**: Cursor runs `install` only from there, into a Build that
every agent's VM boots from. Both hooks and commands have to be written in `install`, as above: a cloud agent reads
`.cursor/hooks.json` once as its VM boots, and an already-running Cursor session does not pick up newly written
`/rerail-*` commands without starting a new session.

`rerail start --cursor-cloud` writes Rerail's hooks into `<checkout>/.cursor/hooks.json` and Rerail's `/rerail-*`
command files into `<checkout>/.cursor/commands/` on that VM only (leaving any non-Rerail command file with the same
name untouched), and keeps every file it manages out of Git there, so an agent's pull request never carries them. It
then starts the daemon, before the agent's first hook. The agent's session is recorded from its first hook, and the note
a session's start gives comes with its first tool result. A new agent's opening prompt, and a prompt that boots a new
VM, never reach the VM: the session shows a placeholder saying Rerail could not record that prompt, and rules on what
the person writes don't see it; the agent's work on it is recorded. Prompts later in the chat are recorded.

## Update

Rerail updates only when you ask; nothing installs a version in the background. Once a day the daemon asks npm
whether a newer version is out, and the dashboard says so in the top bar and in Settings, under About Rerail. Unless
you add a remote or turn Merge Assist on (internal testing), that check is the only request Rerail makes on its own,
apart from an npm rebuild of the SQLite binding when it fails to load ([privacy](privacy.md)); `RERAIL_UPDATE_CHECK=0`
set for the daemon turns it off.

```sh
rerail update check   # is a newer version on the channel?
rerail update         # install it; /rerail-update in a coding agent ($rerail-update in Codex)
```

Rerunning `npx @neralabs/rerail setup` also updates.

<details>
<summary>Channels and what an update does</summary>

- `rerail update --channel <tag>` selects the npm dist-tag: `latest`, `beta` or `next`.
- An update first copies the database to `~/.rerail/rerail.sqlite.pre-update`.
- An update downloads Rerail and the engine for your computer, about 50 MB. The first update from 0.1.5 downloads all
  six engines, about 240 MB, because the version you update from runs it
  ([what an update downloads](how-setup-works.md#updates)).
- The new version applies to coding agent sessions started afterwards; connected coding agents get its commands.
  The daemon restarts on it, on the same port, so reload an open dashboard to see it
  ([how updates hand over](how-setup-works.md#one-main-instance)).
- Once core is updated, `rerail update` updates each installed rule pack to the newest version that fits it
  (`rerail packs update` does the same on its own). An update from 0.1.x runs that version's updater, which only names
  the packs the new version leaves out (0.1.0 to 0.1.4 suggest `rerail packs add <id>`, which keeps the version
  installed): run `rerail packs update` once after it, as the new version then says.

</details>

Details: [Updates](how-setup-works.md#updates).

## Start and stop

Rerail is off in every repository until started there; stopping keeps your rules and history.

- **`/rerail-start` or `rerail start`** (`$rerail-start` in Codex) starts it in this checkout.
- **`/rerail-stop` or `rerail stop`** stops it here: nothing is recorded or checked.

<details>
<summary>Unset repositories, all checkouts and the daemon</summary>

- In a repository not set up, starting asks set-up's questions first.
- **`--repository`** on either command acts on every checkout of the repository.
- **`rerail daemon start` / `rerail daemon stop`** control the one background daemon serving every repository.

</details>

How checkouts and worktrees inherit this: [Rule scoping](rule-scoping.md#start-and-stop).

## Remove

`rerail install --remove` asks one question: uninstall and keep your data, or remove everything. Your data is the rules
kept on this computer, the history and the settings. `/rerail-uninstall` in a coding agent asks the same question.

```sh
rerail rules export --output ~/rerail-rules.json   # optional: a portable copy of your rules
rerail install --remove --dry-run                  # print what would change
rerail install --remove                            # asks: keep your data, or remove everything
rerail install --remove --keep-data                # uninstall and keep your data, without asking
rerail install --remove --delete-data              # remove everything, without asking; cannot be undone
```

Where nobody can be asked, as in a coding agent's shell, CI or a script, and neither flag is given, it keeps your data.
Restart open coding agent sessions afterwards.

<details>
<summary>What removal keeps and deletes</summary>

`rerail install --remove` takes Rerail out of every coding agent and off `PATH`, backing up each file it changes and
leaving other tools' entries alone. It stops the daemon, then deletes, naming each path, `~/.rerail/current`, the
launcher, every version, the rule packs, the GPU kernels and the cache `~/.cache/rerail` (on Windows
`%USERPROFILE%\AppData\Local\rerail`, and the `~/.cache/rerail` an earlier release used there).

Keeping your data leaves it where it is, in `~/.rerail`: `rerail.sqlite` holds the rules kept on this computer and
every repository's history, and the other files there are Rerail's settings, logs and records. Set Rerail up again with
`npx @neralabs/rerail setup` and they are back, with nothing to restore. To delete them later, run
`npx @neralabs/rerail install --remove --delete-data`.

Removing everything deletes the database, the backups an earlier release's uninstall made, the checkouts' session
ledgers, the cache and everything else Rerail wrote in `~/.rerail`, then `~/.rerail` itself. Nothing it deletes can be
restored. Its output names what it cannot reach, with the command that deletes each.

</details>

See [What each removal leaves behind](how-setup-works.md#what-each-removal-leaves-behind).

## Supported and not supported

In short: macOS, glibc Linux and Windows 11 on arm64 or x64, with Node.js 24+, for Claude Code, Codex, Cursor, OMP and Pi.

<details>
<summary>Supported</summary>

- **macOS** on arm64 and x64, including x64 Node under Rosetta.
- **Linux** on arm64 and x64 with glibc 2.28 or newer: every distribution Node 24 runs on (Debian 10+, Ubuntu 20.04+,
  RHEL 8+ and rebuilds, Amazon Linux 2023, Fedora).
- **Windows 11** on x64 and arm64, including profile folder names with a space or non-ASCII letter.
- **Node.js 24** or newer, however installed (nodejs.org, Homebrew, nvm, fnm, Volta, NodeSource).
- **Git** on `PATH`, or in the usual install locations when `PATH` has none.
- **Shells** set-up puts `rerail` on `PATH` for: zsh, bash and fish (interactive; `zsh -c` and ssh need the full path
  or `~/.zshenv`); any other shell via `~/.profile`; on Windows, PowerShell, Command Prompt and Git Bash via the user
  `Path`.
- **Coding agents**, each found by its config folder in your home folder (`~/.claude`, `~/.codex`, `~/.cursor`,
  `~/.omp/agent`, `~/.pi/agent`; on Windows, the profile folder, `USERPROFILE`). Run `rerail setup` again to connect
  one installed later.
  - Claude Code 2.1.196 or newer: the CLI, the VS Code extension (its panel shows no status line) and the JetBrains
    plugin. Older versions do not tell hooks which prompt they belong to, so Rerail records none of their prompts or
    turn ends and steers nothing as a turn ends.
  - Codex CLI or the Codex app; trust the hooks once, with `/hooks` in the CLI or in the app's Settings > Hooks.
  - Cursor's IDE agent, its CLI (`cursor-agent`), and its cloud agents (via `rerail start --cursor-cloud`, [above](#on-cursor-cloud-agents)).
  - OMP and Pi.
  - On Windows, Claude Code runs Rerail's commands in Git Bash, and Codex and Cursor in PowerShell; set-up writes each
    agent's commands for its shell. Claude Code there needs Git Bash, from Git for Windows, even though Claude Code
    itself does not require it.
- **GPUs**, optional: Rerail runs on the CPU without one.
  - Apple's GPUs (M1 and later), through Metal: nothing to install.
  - NVIDIA's GPUs from the Tesla V100 on, with the [CUDA Toolkit](https://developer.nvidia.com/cuda-toolkit-archive)
    installed: 12.x or later, and 12.x for a V100 (CUDA 13 no longer compiles for it). Set `CUDA_HOME` (Windows:
    `CUDA_PATH`) to a toolkit outside the usual place.
  - AMD's GPUs with HIP: [ROCm](https://rocm.docs.amd.com) on Linux, the
    [HIP SDK](https://www.amd.com/en/developer/resources/rocm-hub/hip-sdk.html) on Windows.

  Rerail compiles some of its GPU code on your machine, with the toolkit you install; it ships none. Where it finds a
  GPU but not the toolkit, or a toolkit too old or too new for the GPU, it runs on the CPU and says what to install.
- **Containers and devcontainers** with a glibc image, including the default `node:24` and `node:24-slim`, with or
  without an init process. Run set-up inside the container or image: an install holds the engine for the system and
  processor that installed it, so a `~/.rerail` copied or mounted in from the host has none for the container.
- **WSL 2**, as Linux, with the coding agent running in WSL too: install Rerail on the same side as the coding agent. A
  repository on the Windows drive (`/mnt/c/…`) works but is slow from WSL; set-up says so.
- **A registry mirror or proxy** set in `~/.npmrc`, when it serves Rerail's engine packages as well as
  `@neralabs/rerail` ([Registry access](#registry-access)).

</details>

<details>
<summary>Not supported</summary>

- Linux with glibc older than 2.28 (Amazon Linux 2, Ubuntu 18.04, CentOS 7), where Node 24 does not run either. Alpine
  and other musl distributions (`node:24-alpine`). Other operating systems and processors.
- Node.js 23 or older.
- No Git, or Git only inside the repository or a `node_modules` folder.
- Other coding agents and editors: GitHub Copilot, Windsurf, Gemini CLI, Cline, Roo Code, Zed's agent, Aider, Continue,
  OpenCode, Amp and the rest.
- Agent config folders moved with `CLAUDE_CONFIG_DIR` or `CODEX_HOME`. A config file that is not strict JSON (comments,
  trailing commas) is left alone; that coding agent stays unconnected until the file is fixed.
- A coding agent on Windows with Rerail in WSL, or the other way round.
- Claude Code on Windows without Git Bash, where Claude Code runs commands in PowerShell instead. Rerail's hooks still
  record and steer, but its status line, `/rerail` commands and set-up's answers are written for Git Bash
  ([#558](https://github.com/neralabs/rerail/issues/558)).
- Installing offline: set-up, `rerail update` and rule packs need the npm registry.

</details>

## What a coding agent can reach

A coding agent runs commands as you, so only its own sandbox can keep it out of Rerail's data.

Set-up adds denies where it can and never turns a sandbox on or off. `rerail status` shows whether each connected
agent's tools can read Rerail's data.

<details>
<summary>Per-agent coverage</summary>

Rerail's data is `~/.rerail` (the dashboard's access token, your rules and history) and `~/.cache/rerail`, on Windows
`%USERPROFILE%\AppData\Local\rerail`. Set-up adds denies for both where the agent's settings have a place for them.

- **Claude Code**: file tools always kept out; commands only with its sandbox on (`/sandbox`).
- **Cursor CLI**: file tools kept out.
- **Codex and Cursor**: default sandboxes stop writes, not reads.
- **OMP and Pi**: no sandbox.

Settings → Coding agents in the dashboard shows the same as `rerail status`, for this computer, from each agent's
current settings. For Claude Code, that is whether `sandbox.enabled` is on in your user or managed settings.

</details>

[Sandbox and permission entries](how-setup-works.md#sandbox-and-permission-entries) lists every entry.

## Registry access

Rerail is published only to npmjs, as public packages, so no account or sign-in is needed.

Set-up and `rerail update` use your npm configuration, so a mirror or proxy in `~/.npmrc` works; a repository's own
`.npmrc` does not apply to updates. [Updates](how-setup-works.md#updates) covers expired tokens and signature checks.

A private registry, mirror or allowlist must serve seven packages, each at the version you install: `@neralabs/rerail`
and its six engine packages. Rule packs are packages too, `@neralabs/rerail-pack-<id>`, and so are the GPU kernels,
`@neralabs/rerail-kernels-<family>`: set-up installs the one a GPU Rerail ships kernels for needs, and goes on without
it where the registry lacks it ([GPU kernels](how-setup-works.md#gpu-kernels)).

<details>
<summary>The engine packages, and what happens when one is missing</summary>

Rerail's native engine is not inside `@neralabs/rerail`. Each system and processor has an engine package, published
with every version of Rerail at that same version:

| Package | Engine for |
|---|---|
| `@neralabs/rerail-engine-darwin-arm64` | macOS on arm64 |
| `@neralabs/rerail-engine-darwin-x64` | macOS on x64 |
| `@neralabs/rerail-engine-linux-arm64-gnu` | Linux with glibc on arm64 |
| `@neralabs/rerail-engine-linux-x64-gnu` | Linux with glibc on x64 |
| `@neralabs/rerail-engine-win32-arm64-msvc` | Windows on arm64 |
| `@neralabs/rerail-engine-win32-x64-msvc` | Windows on x64 |

- **Set-up and `rerail update`** install `@neralabs/rerail` and the one engine package for your computer. Where the
  registry lacks that package, they stop, name it, and install nothing
  ([Troubleshooting](troubleshooting.md#npm-could-not-install--the-engine--runs-on-here)).
- **Plain npm** (`npx`, `npm install -g`, Pi's gallery install, a dependency in a `package.json`) installs the engine
  packages as optional dependencies of `@neralabs/rerail`. npm 11.6.2 and the later npm 11 releases install all six
  on every computer. npm skips an optional dependency it cannot fetch and still exits with 0, so where a registry lacks
  your computer's engine package, or npm is set to leave optional dependencies out (`omit=optional` or
  `optional=false` in an `.npmrc`), the install finishes without an engine and Rerail says so when it starts
  ([Troubleshooting](troubleshooting.md#rerails-engine-is-not-installed)).
- Rerail runs no install script, and no engine package has one.

</details>
