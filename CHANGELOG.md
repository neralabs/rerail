# Changelog

Every notable change to Rerail's core package, `@neralabs/rerail`, latest first. From 0.1.1 the notes follow [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/): each release lists its changes under Added, Changed, Deprecated, Removed, Fixed and Security. There are two differences: a heading reads `## <version> (<date>)` rather than `## [<version>] - <date>`, and changes waiting for the next release are in [.changelog](.changelog/README.md), so `## Unreleased` holds only that release's opening paragraph.

Versions are numbered as in [Semantic Versioning](https://semver.org/spec/v2.0.0.html), which promises nothing about compatibility below 1.0.0. A release is a patch unless it names a later version, and a patch can change or remove what you use, so read the notes before you update.

## 0.3.4 (2026-12-28)

0.3.4 makes rules easier to find and Rerail much faster. The dashboard groups rule packs by language, shows the risks each guards against before you add it, and Search rules finds any rule in the repository by word, risk, state or topic tag, which every pack rule now carries. Checks use this machine's GPU where Rerail ships kernels for it and reread only what changed, so hooks and pull request scans answer sooner. It comes with a breaking update to `.rerail`, the language rules are written in. Before you update: afterwards, run `rerail migrate --apply` in a repository; it ports your own rules and refreshes your packs.

### Added

- The daemon's `/healthz` response and `rerail support-bundle` now count the Git processes Rerail starts, by question and by whether they block. `rerail status`, the main-checkout lookup and the search for ignore and config files start fewer Git processes.
- `rerail migrate` shows what your computer's Rerail and the repository you run it in need after an update, and `rerail migrate --apply` applies your computer's part, with a backup first. Your repositories keep running as they are; `--repository-files` moves their files to the new formats once everyone who scans them runs this release.
- Added a shared Rust rule library (`rust/testing.rerail`) to detect test-only items (`#[test]`, `#[tokio::test]`, `#[cfg(test)]`, `#[cfg(all(..., test, ...))]`), test paths, and out-of-line test modules while preserving production code such as `#[cfg(any(test, ...))]`, `#[cfg_attr(test, ...)]`, and `#[cfg(not(test))]`, and reused it in `rust/rerail-native.rerail`.
- `rerail config migrate` finishes a move that stopped between its two files, sets a `core` that admits releases before 0.3.2 to `>=0.3.2-0`, and removes `.rerail/packs.json` only with `--every-scanner-updated`, since Rerail 0.2.x scans without the moved packs. `--dry-run` prints the diff. `--add-home-packs` lists the packs your machine runs in the repository.

### Changed

- Sped up the shared Rust pattern and literal libraries (`rust/syntax-patterns.rerail` and `rust/syntax-literals.rerail`) by demand-driving `bare_pat` and `unparen`, scoping wildcard indexing to patterns holding both `..` and `_`, and fast-pathing ungrouped numeric literals.
- The first Claude Code hook starts the Rerail daemon faster and still returns the session's dashboard link. Later hooks load less code to reach the daemon over HTTP, and Windows tool hooks no longer verify the same daemon twice in quick succession.
- New Rerail installations refresh installed packs on first use, keeping settings and channel intent. Offline refreshes stay pending without blocking commands whose required packs still load, and explicit updates and migration apply report failure. Local folder and tarball packs are checked by ordinary semver and per rule.
- `rerail scan` keeps the published packs a repository lists in a private `rerail-scan-packs` folder in the Rerail home, by registry and exact versions, so repeated scans reuse them instead of installing them again. Nothing is removed automatically: uninstalling Rerail removes the folder.
- A scan of a repository with many `.rerail` rules uses much less memory and runs faster. Rules that read only text no longer start Python parsing, rules whose scopes do not overlap no longer run together, and a group of rules run together holds at most 50. Findings do not change.

### Fixed

- When an agent adds a worktree, the daemon's first look at it holds the text only of the files a session still has to check, not of every file there at once: Git lists the worktree before the look reads its files.
- Outside a Git repository, Rerail opens a session and checks shell edits without starting Git. It still asks Git if the folder Rerail works in or one above it contains a `.git` or `HEAD` entry or cannot be read.
- Rerail stops guessing when Git cannot locate a checkout: set-up stops and names the failed Git command, pack suggestions leave it out, and `rules move --all` skips it on Enter, as it does a checkout Git cannot confirm clean and idle. Rerunning `rerail install` repairs a misplaced Claude Code status line, and failed submodule lookups are retried.
- In OMP 19, Rerail's steer lines show in the Rerail style again, with colour, `why?` links and indentation, instead of falling back to OMP's default message display.
- The daemon now reads Git's copies of changed files in groups of about 8 MiB instead of holding them all at once. This reduces peak memory when it checks which files Git wrote during a branch switch, pull or merge, and when it recovers the previous text of files an agent rewrote.
- After a commit in a new worktree or a branch switch in another worktree, the daemon reads changed text in parts of up to 64 MiB. It waits for each session to check a part, but for no more than 30 seconds, or one second queued behind other calls, then keeps that session's parts for later.
- While a session's shell command ran, the daemon read again, at each look at another worktree the session works in, every file Git had changed there, on the thread that answers hooks, until the command ended. It now stops reading them again while the command runs, and reads each once after it ends.
- When an agent adds a worktree and commits in it, the daemon no longer reads two copies of every file there from Git and holds them until its first look ends: Git's own files are judged without their contents, which only a stopped merge or a move other than a commit needs.
- When an agent's command in another worktree of the repository writes files and keeps running, and another program saves one of them just after the command ends, Rerail no longer takes that program's text for the agent's edit: the agent is not steered on it, and History and Log no longer name the agent's session for it.
- `rerail rules --help` (and `-h`) and other subcommands now print their command usage and exit 0 instead of failing with an unknown-action or unknown-option error.
- Rerail no longer drops the violations of an agent's edit when another program changes the same file while that edit is being checked, so the agent is still steered.
- `rerail feedback` now records a declined steer against the session that ran it (from `RERAIL_SESSION_ID` or `CODEX_THREAD_ID`, or the session last steered for the rule in the current checkout), instead of the session steered last anywhere in the repository.
- Rerail follows links in Git paths as Git does: walks skip nested worktrees of the same repository, removed worktrees disappear, stashes match the right entry and walks stop ignoring files Git tracks. A rule set over its budget now stops in a checkout whose `.git` links to its Git folder or whose `commondir` changed.
- Uninstalling Rerail now recognizes its `created-rules` folder as its own, so `--delete-data` removes it and the Rerail home. A file-local `.rerail` check now gets 5 minutes, not 60 seconds, for a worker's first compile of a rule set, so large packs finish compiling on busy machines.
- `rerail rules test` keeps its temporary stores and fixture folders separate for each user on Unix, so another user's private cache in a shared `/tmp` no longer prevents your rule tests from running. Existing private-directory checks remain in force.
- Syntax and parse gaps no longer fail audits in any scope (`rerail scan --scope git-diff` and `--path`, session audits, and `.rerail` edit checks); `.rerail` rules now report unparseable or partially parsed files as per-file `source-incomplete` or `source-partial` gaps, `rerail rules test` lists `source-incomplete` repository files under `unchecked.files`, and `.test` blocks fail when a fixture is dropped as binary or unparsed.
- Ending a coding-agent session no longer refreshes rules or starts queued scans first, so the daemon records the session's end sooner.
- While a session's shell command ran, Rerail read again, at every tool call and turn there, each file in that session's folder changed since the command began, on the thread that answers hooks. A check that begins while the command runs now leaves those files unread, and the first check after the command reads each once.
- Set-up no longer compiles every rule of every pack it can recommend each time it runs: it reuses the rules an earlier read already checked, so it finishes sooner.
- In a repository with many branches, the daemon no longer runs out of memory checking files that Git restored from a branch or that a new worktree brings, and checks them far faster: it reads each distinct branch tree on the files' paths once, in small parts, and stops once every file is found.
- Recording a hook event no longer clears the daemon's database cache. Its checks, dashboard and status line can reuse pages still in memory instead of reading them again from `rerail.sqlite`.
- Rerail now sees edits even when a path gains a `.` or a doubled separator, or its Windows drive letter changes case.
- On Windows, Rerail now retries for up to 2 seconds when an indexer, a virus scanner or a pending deletion briefly holds a file it is saving to its content store. Before, saving a segment file failed at once.
- A repository scan no longer checks all its `.rerail` rules in one process whose memory grew past 3 GB with many rules and packs, and ran Lambda scans out of memory. It checks them one after another in groups of at most 40 rule documents by pack and language, so a failure stops only its own group's rules.
- Rules now read Java 21 string templates whose text after an interpolation holds `//` or `/*`, as in `STR."\{a}://b"`. Rerail failed to parse such a file.

## 0.3.3 (2026-12-18)

0.3.3 makes rules easier to find and Rerail much faster. The dashboard groups rule packs by language, shows the risks each guards against before you add it, and Search rules finds any rule in the repository by word, risk, state or topic tag, which every pack rule now carries. Checks use this machine's GPU where Rerail ships kernels for it and reread only what changed, so hooks and pull request scans answer sooner. It comes with a breaking update to `.rerail`, the language rules are written in. Before you update: run `rerail packs update` right after, and port your own `.rerail` rules with docs/writing-rules.md.

### Added

- `.rerail/rerail.json` can name a release channel (`latest`, `next` or `canary`) and list packs without a version, which then follow that channel. `rerail config resolve` prints the exact core and pack versions the file resolves to, and `rerail config install --prefix <dir>` installs them, so every machine that scans the repository runs the same Rerail.

### Changed

- Rerail now waits up to 5 minutes, not 60 seconds, for its first read of a rule pack's `.rerail` rules, so a large pack such as Python's is not left out, or refused by `rerail packs add`, on a small or busy machine. `RERAIL_RR_DESCRIBE_DEADLINE_MS` still sets the limit.
- With many rule packs installed, hooks wait less: the daemon reads an installed rule file, pack or include again only when the system's file watch reports a change to it. Where the watch cannot follow a file (a network drive, for one), the daemon reads it at each hook as before.

### Fixed

- After an interrupted write, Rerail starts the next event, watermark or hook failure on its own line and keeps entries `rerail scrub` moved before the retry. Rerail also separates its Claude Code export from the previous hook's line and waits for disk before replacing held steers and other nonempty session records.
- In a Linux container with a fractional CPU limit, Rerail now counts the limit rounded up (1.5 CPUs as 2) for the threads its `.rerail` engine uses by default. Reading a rule pack's rules no longer leaves the part of a CPU left over idle, and runs and file-local checks gain at larger limits. `RERAIL_RR_THREADS` still sets the threads.
- Rerail starts watching the session folder during its initial walk, so the first shell command's result can check the changed paths without listing the whole folder again. Stop now asks Rerail to read every file again unless a whole read is still preparing to scan the folder.
- A Rerail run with npx, from a `rerail config install` folder or from a build checks a repository's `core` range against its own version, not the version of Rerail installed on the computer, so `rerail config check`, `rerail config migrate` and `rerail scan` no longer refuse a repository the running Rerail reads.
- `rerail status`, affected session starts, `rerail session`, `rerail scrub` and the final rewrite in `rerail reset` explain how to preserve a damaged database. Restarting the daemon clears the warning when SQLite's quick check passes. `rerail status` and the support bundle now name a request or audit an upgrade skipped. `rerail reset` clears the notices for deleted history.
- When you remove a linked worktree, Rerail stops watching it for sessions that worked there from another checkout. Checks in other folders keep running. If you add the worktree back at the same path, Rerail checks new edits there again.
- `rerail scrub` cleans damaged ledger lines, old hook failures and copies of ledgers, watermarks and held steers anywhere under `.rerail/sessions/`, and Rerail redacts new failures on write. Scrub continues past failed rows and replaces unreadable binary event copies from cleaned JSON when possible, but removing the only copy loses that payload.
- On Windows, Rerail's background upkeep, such as building search indexes and compacting its store, now waits for an idle machine, as on macOS and Linux. Before, it never saw Windows as idle: it ran only once overdue, even in the middle of a scan, and work meant only for an idle machine never ran.

## 0.3.2 (2026-12-17)

0.3.2 is a breaking update to `.rerail`, the language Rerail's rules are written in, and gives a repository one configuration file, `.rerail/rerail.json`, listing its rule packs and the Rerail version it needs. `rerail config check` says whether the file and the repository's own rule files are valid without a scan. `.rerail/packs.json` keeps working, and `rerail config migrate` moves it into the new file. Scans of a diff or of given paths now run each pack's single-file rules over those files alone, so pull request reviews finish sooner. Before you update: run `rerail packs update` right after, and port your own `.rerail` rules with docs/writing-rules.md.

### Added

- `.rerail/rerail.json` can now list a repository's packs (`packs`, the entries of `.rerail/packs.json`, with `core` set to `>=0.3.2-0`) and the folders whose own `.rerail/rerail.json` it reads. `.rerail/packs.json` is still read. `rerail config check [--json]` says whether a repository's configuration and its own rule files are valid without a scan. `rerail config migrate` moves `.rerail/packs.json` into `.rerail/rerail.json`.

### Changed

- When the daemon answers the start check, Claude Code, Codex and Cursor command hooks can send the event without first loading the database or in-process runtime. Hooks still load the database code for local state checks, stop notes and steer receipts.
- `rerail scan --scope git-diff`, and a scan given `--path` or `--paths-from`, now run each rule pack's rules that judge a file on its own over the selected files alone, not over the whole repository. Rules that read across files still read every file.

### Fixed

- Custom rules that fail to load after an upgrade are no longer skipped silently: rerail update and rerail status warn with each one's error, rerail rules show gives a library rule's error, coding agents are told when a session starts (Pi agents with their first prompt), and the dashboard lists skipped library rules on Overview and Custom rules.
- Join-model training no longer fails with "two buckets with the same split point" when distinct numbers round to the same value.
- A rule that offers its fix only under an option it reads, such as `typescript-eslint-no-explicit-any` with `fixToUnknown`, now runs when the option is not set. It failed with "relation(s) of the cross-file part hold or read a node id", which failed the whole scan.

## 0.3.1 (2026-12-16)

0.3.1 is a breaking update to `.rerail`, the language Rerail's rules are written in. A rule file can now name the engine version it targets, so a Rerail too old for it refuses it instead of misreading it. The dashboard now lists rule packs by language and searches every rule in the repo. Every rule pack is rewritten for 0.3.0, and packs written for earlier versions are reported as incompatible: run `rerail packs update` after you update. If you wrote your own `.rerail` rules, port them with the table of changes in docs/writing-rules.md.

### Added

- The dashboard finds a rule across rule packs. Search rules, beside Overview in the menu, lists every rule in the repo under where it lives: the custom rules, the repo's custom packs and every rule pack added. A word or a filter narrows the list, and each rule has its own switch.
- A rule pack can say which languages it is for in a new `languages` field of `pack.json`, and every pack Rerail publishes now does. Add rule packs files each pack under the first language it states, or under More when a pack is for many, and `GET /api/rule-packs` and `GET /api/rule-packs/published` return them.
- Add rule packs shows which risks a pack's rules guard against, also for a pack you have not added yet. `GET /api/rule-packs/published` counts them for each pack (`risks`).
- The dashboard lists every folder of rules your repository lists in `.rerail/packs.json` under Custom, whether or not it has its own `pack.json`. `GET /api/rule-packs` with a checkout marks each such pack with the path its entry gives (`repositoryPath`).
- The dashboard's language pages and filters take the languages a rule reads from Rerail, which works them out the way it routes files: a rule over `**/*.blade.php` reads Blade, not PHP. `GET /api/repository/rules` returns them for each rule (`languages`), as ids in the language registry.
- Every rule in Rerail's packs now carries tags from a fixed list of topics, such as `error-handling`, `logging` and `secrets`, and the dashboard's search and Tag filter find rules by them, named in words ("Error handling"). Your own rules can carry them too, in `.tags` or `tags`; Rerail refuses a tag outside the list.

### Changed

- The dashboard says a violation was seen, not logged: a violation is seen in either mode, and the mode decides whether your coding agent is told.
- The dashboard's menu lists Custom rules and the repo's custom packs under Custom, and one row per language under Rule packs. A language's page lists every rule that runs on its code, under the rule pack it lives in. Add rule packs groups packs by language and leaves custom packs out. A custom pack's page has no Remove pack.
- The dashboard's rule lists filter by risk and by state with several ticks at once, in place of the single Filter. One line says what is applied and how many rules it shows. A language's pack page counts the rules for its language that live in other packs.
- A rule's row in the dashboard leads with its risk as a label, then its id on one line. Its details show the same risk first under Source. Its last violation's date is in the hover on its name and on its count. The day-one welcome counts custom packs apart from rule packs and names no pack.

### Removed

- The dashboard's rule rows no longer carry the On this computer tag; a rule's details still say where it lives. The rule lists' Filter no longer offers On or Has violations: tick Steer and Log only under State, or sort by Most violations.

## 0.3.0 (2026-12-15)

0.3.0 is a breaking update to `.rerail`, the language Rerail's rules are written in. A rule file can now name the engine version it targets, so a Rerail too old for it refuses it instead of misreading it. Every rule pack is rewritten for 0.3.0, and packs written for earlier versions are reported as incompatible: run `rerail packs update` after you update. If you wrote your own `.rerail` rules, port them with the table of changes in docs/writing-rules.md.

### Added

- On a computer whose GPU Rerail has compiled kernels for, set-up and `rerail update` now install that GPU's kernels package into `~/.rerail/kernels`, or say why they could not and go on. `RERAIL_GPU_KERNELS_PACKAGE=0` turns the step off.
- Repositories can declare a required Rerail core semver range in an optional `.rerail/rerail.json` file (`{ "core": ">=0.4.0" }`). When the running Rerail falls outside that range (or the manifest is invalid), sessions skip `.rerail/`, `rerail scan` fails, and `rerail packs list` and the dashboard report why (including `rerail update` when older), across linked worktrees too.
- `rerail start --agents none` and `rerail setup --agents none` set a repository up and start it without connecting any coding agent, leaving each agent's config as it is, for scripts and throwaway Rerail homes. The summary says how to connect one later.

### Changed

- Hooks skip reading the daemon's record for an untaken-event check when there is no event file to check.
- When checking an edit, Rerail can now reuse file patterns across rules. It keeps the last 512 lists it compiled.
- The content store's file is now `content-v11.sqlite`. Sources, syntax trees, check results, call summaries, names, strings and facts are kept uncompressed in files beside it and read in place. Running several policies over one repository keeps each one's work. Older `content-v*.sqlite` files (with their `-wal` and `-shm`) are no longer read and can be deleted.
- Rerail 0.3.0 changes `.rerail`: a rule file declares `.engine "0.3.0"`, cross-file relations are declared `cross_file` or `staged`, document and place columns are typed, and the legacy guest and line relations are removed (replacements in docs/writing-rules.md). Pre-0.3.0 `.rerail` packs are reported as incompatible; run `rerail packs update`.
- `/rerail-create` no longer argues against a rule for a convention your code does not follow yet. When most of the repository does the opposite, it asks once whether you are adopting the convention, then offers Log or a scope that leaves existing code alone, and names what following the rule needs, such as a missing dependency.
- When you resume a session, its first event no longer waits for Rerail to find the Git folder. When Rerail scans a linked worktree that contains another worktree, it looks up the shared Git folder once instead of twice.

### Fixed

- When refreshing Claude Code status lines, Rerail now skips finished sessions whose status lines are already gone.
- When a language feature stops compilation, `rerail rules show` explains why a repository or library rule cannot run, and `rerail rules add` gives the same reason after updating a library rule or saving a pack copy, both keeping stdout unchanged. `rerail rules test` reports unfinished validation, exits 1, and gives `valid: null` and the reason in JSON.
- Repository `.rerail/rules/` now spread from a person-started primary worktree in bare clones (`git clone --bare`), preferring the worktree on the bare repository's `HEAD` branch without allowing coding agents to self-promote. Worktrees that delete or rename a committed rule on their branch are no longer steered by main's copy, while uncommitted and newly committed main rules still spread.
- In History by rule, Log only, Steered, and Declined filter the selected rule's rows, count, and Load more, with History keeping the matching count if it cannot show the rows. Dashboard counts say seen for violations detected in any mode.
- Rule checks now let go of old results after edits, even when another program keeps the files open.
- The daemon keeps fewer files open when you work in several checkouts, even after you end the sessions.

## 0.2.7 (2026-12-11)

0.2.7 makes the rules in `.rerail/rules/` apply to your whole repository, not just the checkout that holds them. After 0.2.6 moved your custom rules there, each ran only in that checkout, and `rerail rules export` skipped them. Now your main checkout's rules, committed or not, run in every checkout of the repository on your computer, and export and import carry them, so export again if you keep a copy. A rule written in a worktree stays there until you merge it.

### Added

- The `.rerail` rule engine adds the native `clone_line` relation (normalized, non-blank, non-comment lines with rolling hashes; `#` comments are skipped for languages whose adapter declares them, such as Python) and the `@window_key` function for keying duplicate-code windows. Line- and AST-based duplicate-block rules are added as documentation spikes, not shipped in a rule pack.
- The Pi footer now appends ` · indexing` while a session's code rules are opening when opening takes over half a second, matching OMP so you can see when code rules are not active yet.

### Changed

- Rerail can use less daemon memory when sessions read several linked worktrees of one repository. When Rerail recognizes the worktrees as part of the same repository, it shares matching file paths and content digests but tracks changes in each checkout separately.
- Rerail's MCP endpoint sends a smaller tool list and still describes every field of a code rule. The TypeScript MCP client can reuse its compiled reply checks when it lists tools again.
- When npm can't reach the registry, Rerail now says what that error usually means and what to try first, suggests `npm ping`, and names npm's log where npm wrote one. `rerail update` also says that nothing was changed and which version is still active, so running it again is safe.
- `rerail scan` now reports non-VCS folders skipped by Rerail's built-in ignore list (such as `build`, `target`, `dist`, `vendor` and `coverage`) in both text output and `--json` (`skippedFolders`), with each folder's path, file count and reason.
- The one-time hint to run `rerail scrub` after an update now comes after the update's other notices, set apart, and leads with the command.
- `rerail install --remove` and `/rerail-uninstall` ask whether to keep your data or remove everything, which at a terminal lists what it deletes and asks again. Kept data stays in `~/.rerail` for set-up to reopen. `/rerail-uninstall` no longer stops Rerail in one repository: use `/rerail-stop`. Without a terminal, pass `--keep-data` or `--delete-data`; with neither, your data is kept.

### Fixed

- The daemon uses less memory for watched files: it keeps only each file's relative path, not the whole path behind it.
- The daemon no longer starts Git to locate a removed worktree at its own path when a session ends without notice.
- A `.rerail` rule whose first run passed its budget was skipped in every checkout until the daemon restarted, while the dashboard showed it as on. Rerail now turns it off openly: the dashboard, status line and agent say why and how to bring it back. It stays off until you raise the budget, change the rule or choose Try again.
- Starting Rerail from the dashboard while `rerail start` or `rerail setup` waits at "Start Rerail in <repo>?" now finishes set-up with the packs it offered, so rules and the session footer turn on without going back to the terminal. At an earlier question, the prompt closes on its own once the repository is set up and started elsewhere.
- `rerail start --cursor-cloud` now writes Rerail's `/rerail-*` commands into the checkout's `.cursor/commands/` folder (kept out of Git alongside `.cursor/hooks.json`) so Cursor cloud agents load them. Set-up's summary also says to open a new session, or reload Cursor, before using newly installed commands.
- On Windows, Cursor's hooks no longer fail when PowerShell passes them the event with a byte order mark in front. Before, the hook could not read the event, so Rerail recorded nothing and steered no one in Cursor.
- The daemon no longer ends, with every open session, when it cannot read a checkout's scan settings (a damaged page): it says why in `daemon.log` and goes on, answering sessions in other checkouts; that checkout's own sessions still get errors.
- On macOS and Linux, the daemon names and refuses a TLS certificate or key pipe with no writer, at start and on a restart, instead of waiting for one while holding the Rerail home. A pipe whose writer has not finished within 10 seconds of the start of the TLS reads is refused by name.
- The dashboard no longer offers Add pack for a pack that is already added, labels an installed pack Not installed, miscounts Custom rules, or says an edit makes a copy while it is still loading; it waits for the answer and keeps links and the rule editor usable meanwhile.
- If a hook gave up waiting for a session's rules to open and the tool wrote the file straight away, that edit was sometimes missed. It is now checked and steered at the call that made it.
- When the daemon answers a Claude Code or Codex tool hook with no new or held steer to deliver, the hook no longer takes its session lock or removes a pending-steer file that does not exist. It takes the lock when another hook of the session may be writing a steer or session state needs updating.
- An invalid AST kind whose name contains `language-not-supported: ` is now refused as invalid by `rerail rules add` and quarantined as invalid with the full compiler reason by the rule catalog, instead of being stored and skipped as an unsupported language.
- Overview lists Recent sessions for a range in which no rule logged a violation, under the block that says so, so the sessions active today show even on a day none of them logged one.
- `rerail packs add <id>` for a pack that stays left out at its pinned version now says why and fails, naming `rerail packs update` and `rerail packs add <id>@<version>`, instead of only listing every installed pack.
- Pack install, update, setup, and daemon-restart refusals no longer add a second period to reasons that already end with sentence punctuation. Mismatched rule IDs, unclosed globs, closure set names, and allowed option-name characters are quoted so dots inside them stay distinct from sentence punctuation.
- Rules in a main checkout's `.rerail/rules/` now run in every checkout of that repository on this computer, committed or not (starting in a worktree registers `main` automatically); worktree-only rules stay local until merged. `rerail rules export` and `import [--replace]` carry them. The dashboard's repository menu scopes rules, violations, sessions, and activity by checkout.
- With the rewind steer strategy, an edit Rerail could not put back is steered as a message again, even when another check of the checkout runs while the rollback is undone.
- `rerail rules test`, `rerail rules add`, and `rerail rules import` now report a missing, directory, or unreadable file in Rerail's own words—naming the path and what to pass—instead of printing Node's raw filesystem errors, including in `rerail rules test --json`.
- `rerail rules test` now reports unfinished validation (`valid: null` in JSON) instead of invalid when the engine is unavailable or an experimental feature is off, still exiting 1 with the reason. `rerail rules move` and `rerail rules show` on pack rules now print the compiler's reason on stderr when a JSON code rule uses an unsupported language feature.
- Set-up and `rerail update` install again when the Rerail home's path goes through a symbolic link, such as a home folder that is a link. They used to stop with "npm installed … without @neralabs/rerail-engine-…", though npm had installed the engine.
- `rerail start` and `rerail setup` no longer hang for minutes during rule pack discovery when offline or on a network that drops responses. Pack discovery now prints progress on stderr, probes npm reachability with a short timeout, bounds each pack fetch, and either falls back to already-installed packs or reports the unreachable registry within seconds.
- A Claude Code or Codex hook that timed out left nothing in `daemon.log`. Now the log says what the hook's event waited for, and when the daemon's event loop was blocked long enough for hooks to time out. Hook sessions also write the daemon's other timing lines.
- After an update from 0.1.x, the new version names the rule packs it leaves out and says to run `rerail packs update`: 0.1.x updaters only list them, and 0.1.0 to 0.1.4 suggest `rerail packs add <id>`, which keeps the version installed.
- `rerail update --help` (and `-h`) lists the `rerail update` commands instead of failing with "Unknown update action".
- A check of another checkout of the repository no longer compiles that checkout's rules on the daemon's thread while they are still being compiled in the background, so hooks no longer wait on it.

## 0.2.6 (2026-12-09)

0.2.6 finishes moving your rules into your repository. `rerail rules move` brings the custom rules kept on your computer into `.rerail/rules/`, where your team reviews and shares them like any other change, and every new rule goes there too. `rerail packs update` folds the retired Python and Django REST framework packs into `python` and `django`, keeping each rule's settings and history. Rerail also shows its status in your menu bar or system tray now, and a new session's first edit is steered like any other.

### Added

- Move local custom rules into `.rerail/rules/` with `rerail rules move` (with a one-line notice after `rerail update`) or **Move to repo** in the dashboard. Matching local copies auto-retire once merged, or remove them with `--remove-local` or **Remove local copy**. `/rerail-create` writes new rules to `.rerail/rules/`, and `rerail rules add` now refuses new local rules.
- `rerail packs update` now replaces the retired `python-practice`, `python-security` and `drf` rule packs with the `python` and `django` packs that ship their rules under the same ids, so each rule's settings and history carry over. `rerail packs add` and set-up also take a retired pack out once the pack that replaces it is installed.
- Rerail now shows its mark as an icon in the macOS menu bar, the Windows notification area or the Linux system tray while its daemon runs, unless the daemon was started with `RERAIL_TRAY=0` or `RERAIL_TRAY=false`. Its menu shows Rerail's status, version and each repository's rules on, opens the dashboard, Settings or the documentation, and updates, restarts or stops Rerail.

### Changed

- The dashboard now confirms a switch between Steer and Log only in one line, such as `Changed from Steer to Log`, instead of repeating the rule and what the mode does. When the switch can't be saved, it says why in plain words, such as that Rerail isn't running, instead of showing the daemon's raw answer.
- In the footer of every coding agent, `steered N×` now opens the repository's dashboard, as the rule count does, instead of this session's timeline. `R E R A I L` still opens the session.
- For API and MCP callers, `sessions_list` lists sessions most recently active first (their newest event, else their end, else their start), matches `since` against that time, and refuses a cursor from an earlier version with `400 invalid-cursor`, so start again from the first page. `rules_activity` adds `sessions.active`, the sessions active in range.

### Fixed

- When both engine socket paths are too long, `rerail daemon start` leads with advice to shorten them and states the limit. `rerail status` no longer adds a second period to that advice. `rerail packs add` quotes duplicate clause IDs and drops extra periods before semicolons between validation errors.
- A power cut or system crash just after Rerail first records a clone no longer leaves the clone's id file empty, which Rerail then refused until a person wrote the id back. Rerail now syncs that file to the disk before it puts it in place, and does the same for the lock `rerail update` takes.
- In Claude Code, Codex and Cursor, a new session's first edit or shell command waits up to 20 seconds for the session's rules to open, as a reopened session's already did. That edit is now steered with its own result, reported only on the lines it changed, and checked even when a short session ends right after it.
- `rerail packs remove` names a pack it cannot find, points to `rerail packs list`, and exits with code 1 without removing the other packs in the request. Removing by pack ID also clears npm's record when the pack's files are missing.
- `.rerail` rules whose findings depend only on the edited file are now checked on that file alone, in a few single-thread worker processes of their own. They no longer wait for a whole-checkout first run or behind other worktrees' checks, and a cross-file pack that passes its time or memory budget no longer stops them.
- `rerail scrub` keeps session records that resemble its padding, including ones it repairs, and scrubs their free text.
- History by session files each session under the day it was last active, so a session started days ago and still running shows under Today with today's violations, and each row reads when it started and when it ended or that it is in progress. The Overview's sessions tile and Recent sessions include it too.

## 0.2.5 (2026-12-08)

0.2.5 makes the rules you create part of your repository. `/rerail-create` now writes them to the repo's `.rerail/rules` folder, to commit like any other change, so everyone using Rerail there gets them; the dashboard gathers them under Custom rules. A session in a Git repository where Rerail was never started now says once that it is off and how to turn it on, and `rerail status` names each connected coding agent Rerail has seen no session of yet, with the step that makes it run Rerail. Fixes make pack checks finish in bounded time, keep the dashboard connected across daemon restarts and close a crash from crafted JSON.

### Added

- A session in any coding agent, started in a Git repository where Rerail was never started, now says once `Rerail ○ off in this repo · /rerail-start turns it on · /rerail-stop hides this note` (Codex: `$`), instead of showing nothing; Cursor asks the model to relay it. Stopped repositories, folders outside Git and your home folder stay silent.
- `rerail status` names each connected coding agent (Claude Code, Codex, Cursor, OMP, Pi) Rerail has recorded no session of yet while Rerail is on in a repo, with the step that makes it run Rerail, such as trusting Rerail's hooks in Codex. It goes by Rerail's own session records, since it cannot see whether an agent trusts Rerail's hooks.

### Changed

- `/rerail-bug-report` now looks for your problem among the issues already reported before it writes a support bundle and works out what went wrong. When one matches, it says what that issue holds, such as a way around it or the version that fixed it, and offers to add what you have to it.
- The dashboard lists the rules that come from no rule pack in one place, Custom rules, which takes the place of Created by you and the This worktree page. A rule there that is not in the repo's `.rerail/rules` folder is tagged On this computer, and a rule's details say where it lives, as `/rerail-create` now does.
- `/rerail-create` writes a rule you ask for as a file in the repo's `.rerail/rules` folder, to commit like any other change, so everyone using Rerail in the repo gets it once it is merged. A rule kept on this computer only is now the choice you ask for. Create a rule in the dashboard says so.
- The rules in a repository's `.rerail/rules` folder are called this repository's own rules, in `rerail packs list`, `rerail rules show`, the note on a steer and the docs, where they were this worktree's own rules.
- For API and MCP callers, a rule broken at one place in one checkout counts as one violation, however many checks or sessions found it. `rules_activity` renames `distinctViolations` to `violations`. `sessions_list`'s `violationCount` counts violations rather than reports, shared ones included. `rules_activity`'s `sessions` and `sessions_list` add `steers`; `sessions_list` adds `sharedViolations`. `violations_list` lists each violation once, with `checkout`, `findings` and `steers`.
- `rerail stop`, `/rerail-stop` and `$rerail-stop` in a Git repository where Rerail was never started now record it as stopped and say Rerail stays off there, so coding agents stop noting that Rerail is off in it. `rerail start` still starts it. Outside Git and in your home folder there is still nothing to stop.
- Tray icon (internal testing): the icon is Rerail's new R, alone in the macOS menu bar and on its blue square in the Windows notification area and the Linux system tray.

### Fixed

- `rerail` on its own now says to run `rerail setup` inside one of your repositories, and that `rerail help` lists every command, instead of printing the whole usage. `rerail packs recommend` run in your home folder, or given `--repo ~`, now refuses and reads nothing, instead of suggesting packs for other tools' caches there.
- A `.rerail` check after an edit was undone, with a file back to the text an earlier check read, no longer fails every rule of a pack whose rules run over several dialects (such as React's over `.ts` and `.tsx` files) with `range start index … out of range`, and no longer loses the checkout's session.
- Set-up and `rerail status` now tell Codex app users where to trust Rerail's hooks: Settings > Hooks. The Codex app runs no hook you have not trusted and asks nothing about it in the chat, so its sessions went unrecorded while Rerail pointed only to the Codex CLI's `/hooks`.
- Codex hooks read past a damaged file of waiting shell patch calls, and Rerail checks those patches when the turn ends. Rerail names the file in `rerail status` without quoting it and removes it if it can; if it stays damaged, the next hook to read it under the session's lock names it again.
- Rerail names and repairs damaged Cursor tool-call and cloud-start files without quoting them in `rerail status`; if repair fails, the file stays and the next hook to read it under the session's lock names it again. Hook failures from JSON parse errors report the error kind without quoting the input.
- A daemon one coding agent's hook started ran that session's Git for every session, so a Git stand-in a tool puts first on its workers' `PATH` failed every hook in the repository. A daemon a session starts now gets the `PATH` of your own last daemon start, and finds Git again when the one it kept cannot run.
- After `rerail daemon stop`, the next hook's event is no longer lost: it waits for the daemon that hook starts, which runs on the `PATH` your stop recorded and takes none of the session's Git variables. The status line now counts a session's failed hook events.
- A browser Rerail opened the dashboard in stays connected when the Rerail daemon restarts, as before 0.2.4, so set-up's Manage link opens the rules again. Set-up opens the dashboard when it starts Rerail, also when a coding agent runs it, and no one-time link reaches the agent's output.
- In the dashboard, a violation found in a change with edits from more than one session now counts in each of those sessions, marked Shared, with buttons that open each one. Each violation shows the checkout or worktree it was found in, and cards that never reached the agent read Rerail found.
- The dashboard counts each violation once: a rule broken at one place in one checkout, however many checks found it, so one file in two worktrees counts twice. The Overview's first tile shows Steers, as status lines count them. History by rule lists each violation once, with its steers, Declined if any was.
- A `.rerail` check no longer fails a rule with "No such file or directory" when a file is deleted while the check runs, as coding agents and build tools often do. The deleted file is left out of the check, and the other rules no longer run again from the start.
- Edits checked together, as a rule that reads other files checks your agent's edit with those queued before it, no longer all fail when their texts add up to more than 40 MiB: Rerail sends them to the engine in parts of about 1 MiB, and checks them as one.
- A committed file over 1 MB, such as a generated `openapi.json`, no longer fails every rule's check in each new worktree or after a command regenerates it. Rerail leaves it out, lists it once on the session page as a place rules could not check, and checks the other files.
- After `brew upgrade` removed the Node version the daemon was running on, every `.rerail` check failed with `spawn … ENOENT` until the daemon restarted. Checks now start on the Node the upgrade left in its place; where no Node 24 or newer is left, the check says so and what to run.
- With several rule packs on a large repository, the process that checks each edit grew with every pack until its memory limit stopped it. It now stays near what one pack needs. Checks after an edit no longer take as long as the first check, and adding a file no longer makes the next check read every TypeScript file again.
- Pack rule checks no longer stay running for half an hour, or fail every rule with deadlines they never reached. A checkout's own checks go before other worktrees' first runs, every check ends in bounded time, and rules too large for a repository are skipped there, saying why, shown as `N rules over budget in this checkout`.
- The React rule libraries no longer analyse files that hold no React: the React Compiler and Hooks checks skip a file with no JSX, no Hook call, no `React` and no React import, and the class-component checks look only inside components, so the react pack checks a large TypeScript checkout much faster and finds the same.
- A `.rerail` check of a worktree removed while it waited its turn, as Claude Code removes a finished subagent's, no longer fails every rule with "not a readable directory". It starts no process, its audit ends interrupted with one line saying the worktree was removed, and that worktree's engine process is ended.
- A `.rerail` rule added with `rerail rules add` runs as soon as the command returns, instead of failing the checks of the next second with "Rerail is still reading this rule file". A rule file the daemon is still reading is now listed as being read, fails no check, and no longer makes daemon.log say its pack was left out.
- `rerail rules add`, `rules import`, `rules export`, `rerail scrub` and the other commands that write the Rerail home with no daemon running now keep the home private to you (`0700`), as `rerail daemon start` does, and a `.rerail` rule kept on this computer is written out under `created-rules/` in folders `0700` as files `0600`.
- `rerail scrub` now redacts a secret under any key of a stored audit finding, a session ledger line, its watermarks, a held steer or a file hooks keep beside one, even a renamed or added key, as sessions and hooks write them. Paths and ids read back, conversation rules and the Cursor transcript mark's last reply stay as written.
- `rerail setup` run outside a repository, such as from the home folder, no longer says nothing is on when Rerail is already on in a repo: its install line and its "Skip for now" summary name that repo, or how many repos.
- A coding agent's first edit in a new worktree, such as a Claude Code subagent's, waits less for its answer: the checkout's `.rerail` rules no longer wait for their first run while another `.rerail` run goes on, and the wait they still make runs beside the checkout's first Git read instead of after it.
- TypeScript, JavaScript and React rules check a repository faster, with the same findings: rules of a pack that read different kinds of files (`.ts` alone, or `.ts` and `.mjs`) now share the work they have in common, and rules no longer search a whole file for what only its `/* eslint */` comments hold.
- On Windows, set-up now puts `~\.rerail\bin` first on your user `Path` instead of last, so in a new PowerShell `rerail` runs Rerail's `rerail.cmd` rather than the `rerail.ps1` from `npm install -g`, which PowerShell's default execution policy refuses to load. An entry already on your `Path` stays where it is.
- Adding or removing a worktree inside a checkout, as Claude Code does for each subagent under `.claude/worktrees/`, no longer makes the checkout's next `.rerail` check evaluate every file again (about a minute on a large repository). The rules' list of a checkout's files leaves out folders that are checkouts of their own.
- A new worktree's `.rerail` checks (a Claude Code subagent's, say) no longer wait minutes for a whole-checkout first run. All checkouts of a repository now share one checking process, which reuses what it already read of the files they share: on a large TypeScript repository a new worktree's first run takes seconds, with the same findings.

### Security

- `serde_json` moves to 1.0.157 in the engine and the tray icon, which closes RUSTSEC-2026-0650: a crafted JSON file in a checked repository, such as a `package.json`, could overflow the engine's stack and crash it. It also closes RUSTSEC-2026-0649, which Rerail was not exposed to: it never reads a `RawValue` out of a parsed JSON map.

## 0.2.4 (2026-12-04)

0.2.4 makes `.rerail`, Rerail's own rule language, the way rules are written. It can express architectural, higher-level rules, more powerful than linter rules, as the new Prisma, Postgres migrations, TanStack Query and Python packs show. Every other pack now ships its rules in `.rerail` too, and `/rerail-create` writes your code rules in it, with no pack needed. Rules and packs now run as set, with no approval step. Security fixes keep each coding agent to its own repository and out of files that hold secrets. Checks after an edit answer sooner and steer only the agent that made the change, subagents included, and `rerail update` brings your packs along.

### Added

- The dashboard says what changed in the rules created by you. Overview counts the rules added and edited since you last dismissed its notice, a pack's page names a rule that was edited and turned off, and a rule's details show when it was last edited and from which rule.
- A rule's sheet in the dashboard now changes its mode: choose Steer or Log only under "On a violation". A rule from a pack keeps following the pack; only its mode is set, for the whole repository.
- `rerail status` and `rerail daemon start` now say when another program held the port the daemon tried first, since dashboard tabs open on that port then talk to that program: close them, and open the dashboard again with `rerail manage`.

### Changed

- When Rerail's record of how far it read a Cursor session's transcript is damaged, a session that sends its own text, as the Cursor IDE and cloud agents do, now always has its prompts and replies recorded again until its next prompt, not only when the damage hides that it sends them.
- The dashboard's first visit points at rule packs more plainly: a repo that is not set up has one button, to Add rule packs, which opens as cards where "Add all" adds the packs Rerail suggests in one click. The day-one welcome says where your added packs are in the menu, and its button opens one.
- The dashboard link now carries a one-time code instead of the daemon's access token: it opens the dashboard once, within 5 minutes. The daemon also makes a new token at every start, so open dashboard tabs ask for a new link after a restart; `rerail manage` opens one.
- A coding agent's MCP client that lists Rerail's tools no longer waits for the daemon to write every tool's schemas again: the daemon writes them at the first listing after it starts and answers each later listing from them, about a third of a second sooner on one core.
- OMP and Pi now wait up to 15 seconds, up from 10, at the end of your agent's run for its rule checks, as Claude Code, Codex and Cursor do at turn end, so a slower check can still steer your agent before it reports done.
- A coding agent can now add rule packs to the repository it works in, set up or not, through `rerail packs add` and MCP alike, and to no other, nor to a clone no person accepted with `rerail start`. Run in a Git repository Rerail does not know yet, `rerail packs add` records and sets it up with the pack.
- A new clone of a repository Rerail already knows, or a recorded folder that now holds another known repository's clone, runs none of that repository's rules when a coding agent's session reaches it first, until you run `rerail start` there in your own terminal. `/rerail-start` in the agent's session no longer does it, except in OMP and Pi.
- Rules written in `.rerail` no longer read files named like ones holding secrets (`.env`, `secrets.yaml`, anything under `.ssh/`), so they report nothing in them. JSON rules a coding agent last wrote, and a checkout's own rules in `.rerail/`, skip those files too.

### Fixed

- The dashboard's History by session shows a `rerail feedback` note on the last steer of its rule that reached the agent before the note. A later check of the same rule that was still running then, or finished after that steer reached the agent, no longer takes the note.
- A rule pack kept in a folder and never published loads without a `license` in its `package.json`, and a field a pack's `package.json` lacks is named as missing rather than as "expected string, received undefined".
- A steer whose check outlasts the waits for it, at its edit's answer and at the end of your agent's turn, now reaches your coding agent led `Rerail finished checking your earlier edits after you moved on:`, as the docs say, not `Rerail found 1 problem in your last edit:`, which by then could name another edit or none.
- An MCP client on a slow or busy machine no longer loses the tool call it sends right after listing the tools (`fetch failed`, `other side closed`): the daemon leaves a kept-alive connection open until its client closes it, so a request sent after a long pause gets its answer.
- Checks that start at the same moment on a project Rerail has not checked before, such as two sessions beginning together, no longer fail with `a write queued behind the run failed`, which could go on until the daemon restarted.
- A stored list, scan settings, library rule or rule setting that a damaged file or hand edit left unreadable is named with the fixed reason `it is no JSON`, not the parser's message, which copied stored characters, a secret among them, into `daemon.log` and `rerail support-bundle`. Earlier lines keep them until `daemon.log` is deleted; `rerail scrub` redacts only recognized secrets.
- A power cut or system crash just after Rerail rewrites one of its files, such as the daemon's state or its record of how far it read a Cursor transcript, no longer leaves that file empty or cut short: Rerail flushes the new file to the disk first.
- A coding agent session whose held steers file was damaged, by a hand edit or a system crash just after Rerail wrote it, no longer fails every later hook: the hook goes on, holds new steers in a new file, and names the damaged file in `rerail status` without quoting it. The steers that file held are dropped.
- The dashboard's History by session no longer takes seconds per refresh, holding every other request and hook, when a session on the page has thousands of steered violations: its declined and delivered counts now read each session's steers once, not once per violation.
- While the daemon upgrades a large database, hooks keep their events instead of losing them. `rerail status` says it is upgrading and for how long, `rerail update` no longer says no daemon runs, and `rerail stop` says to try again instead of showing a bare SQLite error.
- The status line no longer says "audit unavailable" when a session's latest audit ran outside the session's own folder: in another worktree, a submodule or another repository the session edited, or in a worktree since removed. It shows that audit's result as it does for the session's own folder.

### Security

- The daemon now refuses every API request body that repeats a JSON key, whatever `Content-Type` the request names.
- A coding agent can no longer reach another repository's history or rules through Rerail's tools by changing its checkout's Git remote or clone id file: its repository is the one Rerail recorded its checkout in. Agents also no longer see another repository's library rules, own rules in `.rerail/rules/` or presentation preferences.
- Rerail no longer opens the dashboard with a browser opener a repository's `PATH` or environment can pick: macOS runs `/usr/bin/open`, Linux an `xdg-open` from a trusted `PATH` entry, and when the output of `rerail manage` or `rerail daemon start --open` is piped, the daemon opens it. A command now also says when no browser opened, and why.
- Rerail now redacts more secrets before they reach disk: Slack webhook URLs, PGP private keys, `Authorization` headers under any scheme, long numbers under secret-like keys, `SECRET_KEY_BASE`-style keys, and JSON escaped twice. Rule runs keep private working files in `~/.rerail/rr/`, or a temporary folder when that can't be written, and `rerail scrub` and daemon starts remove any a crash left.
- A few bytes of malformed source can no longer make Rerail's parsers loop or take the computer's memory: the parsers stop at a token and time budget, rule patterns compile within a size limit, the daemon restarts past a memory ceiling (`RERAIL_DAEMON_MEMORY_MB`), and a check running over a minute is given up so other repositories' checks go on.
- Rerail now refuses a rule pack, or a folder `.rerail/packs.json` lists, holding a symbolic link, a pipe or a file over 1 MiB, or any rules folder past 5,000 entries, and reads rule files off the daemon's main thread, so one repository can't stall the others. Why a pack is refused no longer quotes its files.
- A finding in a file named like one holding secrets, such as `.env`, now reaches your coding agent as its rule and file only, without its line, clause or text, so no rule can pass on what the file holds.
- Steer text now shows each finding's file name as code, drops a message's blank lines, leaves out any line worded as Rerail's own, removes more invisible characters, and cuts the repository text a `.rerail` rule's message quotes to one line of 80 characters, so repository text is harder to pass off as Rerail's instructions.

## 0.2.3 (2026-12-02)

0.2.3 makes `.rerail`, Rerail's own rule language, the way rules are written. It can express architectural, higher-level rules, more powerful than linter rules, as the new Prisma, Postgres migrations, TanStack Query and Python packs show. Every other pack now ships its rules in `.rerail` too, and `/rerail-create` writes your code rules in it, with no pack needed. Rules and packs now run as set, with no approval step. Checks after an edit answer sooner and steer only the agent that made the change, subagents included, and `rerail update` brings your packs along.

### Added

- A change no agent made in a checkout a session works in, like a person's edit, is checked once and listed in History as unattributed, apart from the rule's figures; it steers no one. An agent that wrote the file hears of it in a note once the file stops changing, never at its turn's end.
- `rerail start --cursor-cloud` sets up a Cursor cloud agent's VM: it writes Rerail's hooks into the repository's `.cursor/hooks.json`, keeps that file out of Git, and starts the daemon. A steer still waiting when the agent finishes reaches it before it stops. Cursor never sends a new agent's opening prompt, so the dashboard shows a placeholder.
- The dashboard says "Pre-release" beside the version, in the top bar and in Settings, on a computer that updates from `next` or `beta`, or runs a version such as `0.3.0-next.1`: those are release candidates still in QA.
- History by rule shows how many of a rule's violations no agent claimed beside its figures, linking to them; their rows read "No session · unattributed". A tie lists each agent it steered. Updating moves there the other worktrees' violations older releases logged as each session's own, so a Steer rule no longer reads as mostly Log only.
- Tray icon (internal testing): Rerail shows an icon in the macOS menu bar, the Windows notification area or the Linux system tray while its daemon runs (`RERAIL_EXPERIMENTAL_TRAY_ICON`). Its menu shows Rerail's status, version and home and each repository's rules on, opens the dashboard, Settings or the documentation, and updates, restarts or stops Rerail.
- `.rerail/packs.json` can list any folder in the repository as a pack, a nested `.rerail` without `pack.json` included: its rule documents, in `rules/` or directly in it, run as a pack named for its path. Sessions now run the packs the file keeps in the repository.
- `rerail provenance claim` (`provenance_claims_add`, `PUT /api/provenance/claims`) records that an agent wrote files a program wrote for it, and `rerail provenance dispatch` (`provenance_dispatch`, `PUT /api/provenance/dispatch`) records which agent started a session. `audits_list` and `violations_list` say whose change each audit read (`attribution`, `claimants`) and why a Log audit told no one (`logReason`).
- A rule pack's rules written in `.rerail` can now take options and offer fixes, as JSON rules do, and a ported rule can name its tool's suppression comments: settings, a pack's `config` and your ESLint or other linter config give them option values, and a finding's fix shows in its steer. Such a pack needs Rerail 0.2.3.
- A rule pack's rule written in `.rerail` can now read your coding agent's tool calls, steering at a call as a JSON tool-call rule does, and one rule can be several `.rerail` files, one a language, listed as its `parts` in `pack.json`: you turn it on, off or to a mode as one rule. Such a pack needs Rerail 0.2.3.
- Rules written in `.rerail` no longer need a rule pack: `rerail rules add <rule>.rerail` stores one, or an edited copy of a pack's, as your rule, and a worktree's `.rerail/rules/<name>.rerail` runs there, with a pack rule's limits. An earlier Rerail can't run such a rule, export a library holding one, or import its dump.
- `.rerail` rules can read a workspace package's `exports` from its package.json (`package_export`): one row per target path, through condition objects and fallback arrays.
- `rerail setup --allow-sessions` agrees to Rerail reading your sessions without using up `--answer`, so a script sets Rerail up in one command, for example `--allow-sessions --answer pick-myself --packs …`. Such a run exits non-zero when it stops at a question.
- Set-up offers a repository's own Rerail configuration in `.rerail` before it asks to scan. Using it starts Rerail with the repository's own rules and the packs `.rerail/packs.json` lists, the published ones installed at their versions, and suggests no others; or scan to suggest packs as before.
- A steer for a change a subagent made now reaches that subagent, never the agent that started it: in Claude Code at the subagent's next step or as it stops, and for an OMP subagent or a `pi` started from Pi's shell in its own session. A session another agent started records which session started it.

### Changed

- A session started in a folder below its checkout's top, such as one package of a monorepo, has the daemon ask Git where that folder is half as often at its start, and later sessions there not at all while what Git read to answer is unchanged, so other sessions' hooks wait less on the daemon.
- Sessions in one checkout, whichever of its folders they start in, share one read of it, and each change is judged once for all of them: a command that `cd`s into another session's worktree is steered for what it writes there, and a change two sessions' calls could have made is audited once, recorded as a tie, and steers both.
- `rerail scan` without `--session` (the headless scan, for CI) no longer needs `RERAIL_EXPERIMENTAL_HEADLESS_SCAN`: it runs for everyone, and the variable does nothing.
- Rerail's linked words are now underlined, so they read as links in terminals that draw a link like plain text until you point at it, such as iTerm2 without GPU rendering. That covers a steer's `why?`, a Merge Assist line's `open` and the footer's linked items; in iTerm2, ⌘-click opens them.
- `rerail packs add` now adds the pack to the repository it runs in when Rerail knows it, setting it up if needed, with no dashboard step. Run outside one, a pack from a folder inside a known repository is added there; running it again adds a pack installed earlier, and elsewhere it only installs, and says so.
- Checks of your `.rerail` rules after an edit answer sooner: on a project of about 600 files, the Django pack's check takes about 4 seconds instead of 25.
- `/rerail-create` now writes code rules in `.rerail`, with their cases as the file's own tests, saves and edits them as `.rerail` files (a worktree's own rule included), and can write a rule that checks one file against another, such as every module having its test. Rules people already have, and rules over the agent's commands or two languages, stay JSON.
- In JavaScript and TypeScript files, `.rerail` rules count lines as ESLint does: a U+2028 or U+2029 character or a lone carriage return ends a line too, so `line`, `col` and every finding after one are on ESLint's line and column.
- A `.rerail` rule of `.language typescript` now sees every `.ts`, `.tsx` and `.js` file in its scope from any of them: each file is still parsed in its own grammar, and the others are read as text (their `doc` row, path and lines), so a rule of a `.tsx` component can join a `.ts` module it imports.
- Rules written in `.rerail` steer your coding agent in its edit's answer, as JSON rules do, including a finding the edit causes in another file, and Rerail keeps each checkout's `.rerail` rules running, all checkouts within half your machine. A check longer than your agent waits, or queued behind another checkout's, steers at the turn's end or next step.
- `rerail update` and `/rerail-update` always install from `latest`, even on a computer that `rerail update --channel next` moved to `next`, and move it back to `latest` once `latest` has its version or a newer one. A `next` version newer than `latest` stays, and `rerail update check` asks about `latest` too.
- Every rule pack now writes its rules in `.rerail`, as the Django pack does, and needs this release; findings match the JSON rules apart from each pack's recorded differences. A check that ends within the agent's wait steers at the edit, and a longer one, such as the Python pack's, steers at the turn's end or the next step.
- `rerail rules test <rule>.rerail` now also lists the rule's matches in your repository, as for a JSON draft, and `--json` prints the draft's report, with the file's tests under `tests`, instead of a bare list of tests. A run stopped past its deadline or memory budget is reported as not checked, never as no matches.
- `rerail scan` without `--session` reports every violation as logged (`mode: "log"`), whatever its rule is set to: the scan, not a coding agent's tool call, triggered the check, so nothing it finds is a steer. Each rule's set mode stays in the report's `rules`.
- Set-up and the dashboard describe rule packs as best practices, mostly the same ones linters use. Set-up also recommends turning off the linter rules Rerail enforces as your agent writes, to avoid duplicate checks.
- The dashboard's "Update available" names only versions released under npm's `latest` tag, never a `next` release candidate. On a computer on `next` or `beta`, it shows once `latest` has the version running or a newer one.
- With several sessions in one repository, the daemon asks Git's ignore rules about a file once for every session's walks of its checkout, until the index or a `.gitignore` on the way to the file changes, where each walk of each session asked again, so hooks wait less behind the walks.
- Rerail now watches and reads only the checkouts a live session works in: the one it started in, each one a call ran in, and each one an edit tool wrote to. A worktree no session works in is no longer read, and changes there are no longer recorded. A session's end or suspension lets its checkouts go.

### Removed

- Rule approval is removed. Rules you or a coding agent add, `/rerail-create`'s suggestions included, worktree rules, and packs from third parties or folders run as set at once; `rules approve` and `rules import --approve` are gone. After the upgrade, rules and packs that waited run as set, and a copy that waited turns its original off.

### Fixed

- `rerail feedback` stores a reason with the secrets it holds redacted, as session events and work-link URLs are, so `rerail feedback list` no longer prints a key the coding agent quoted. `rerail scrub` redacts the reasons earlier versions stored and counts them in its summary.
- After the daemon restarts, a session whose ledger (`.rerail/sessions/<session>/events.jsonl`) holds a whole line that is no JSON, as a write cut short or a hand edit leaves, opens again and is checked: Rerail reads the other lines, and `daemon.log` names the ledger and the line's number. Before, every later hook of that session failed and nothing of it was recorded.
- A work link's URL is stored with its secrets redacted, so a password in it becomes `[redacted:url-password:<6 hex>]`, as in a prompt. `rerail scrub` now redacts the work-link URLs earlier versions stored and counts them in its summary.
- Add rule packs in the dashboard now lists every rule pack published for this Rerail, not only those installed on this computer, as `rerail packs recommend` does: one that is not installed shows its version and rule count, why it is suggested when it fits, and the command that installs it, with Copy.
- `rerail status` and the dashboard name a clone's id file (`.git/rerail-repository-id`) that Rerail cannot read, why, and the id the checkout was recorded with, and the clone's rules stay checked; `rerail start` says why before asking, and the package's `lookupCheckout` and `createCheckoutResolver` give that recorded checkout where they gave none.
- Claude Code no longer reports "SessionEnd hook … failed: Hook cancelled" when the Rerail daemon is slow to end a session. The hook hands the session's end to the daemon and stops waiting after half a second; the daemon still records and closes the session.
- When Codex's model has no `apply_patch` tool and writes a patch as a shell heredoc (`apply_patch <<'EOF'`), Rerail records it as an edit of the files the patch names. Codex sends no result for it, so Rerail checks it at the session's next tool call, and its steer arrives there rather than after the turn.
- On Codex 0.124 and later, whose hooks show `apply_patch`, a Codex session that has run it no longer takes a change your editor or another session makes during a turn for its own, and is not steered for it. `$rerail-show-me` has Codex write with `apply_patch`. Until then, and on older Codex, its whole turn still counts as its own.
- A change in one worktree is no longer taken by an agent whose long command was running in another: it goes to the agent whose command wrote the file by name, or that ran in that worktree, preferring the agent that works there. A command Claude Code left running in the background keeps its writes its agent's until it ends.
- While conversation rules are off, a conversation rule switched on shows as Not running in the dashboard. Overview, Settings, pack pages, the status line and set-up's summary no longer count it as on, and adding a pack that starts one on says it doesn't run; the API marks it `inactive` with code `experimental-off`.
- A Cursor tool call that runs in another worktree of the repository no longer moves the session there: the session stays in its workspace, and a file the call's shell command writes in that worktree is the session's own and steers it, as it does for Claude Code.
- A failed tool call in Cursor is recorded even when Cursor leaves its call id out, as its cloud agents do. Before, the hook failed on it, `rerail status` listed a hook failure, and the call stayed open until the turn ended.
- A Cursor CLI session whose transcript holds a damaged line is no longer left unrecorded from that line on: Rerail passes over the line, records and checks the lines after it, and names it in `rerail status` by its number, or by its byte offset when the transcript is gone, never by the characters around the damage.
- A damaged record of how far Rerail read a Cursor session's transcript no longer fails every later hook: Rerail names the file in `rerail status` without quoting it and reads the transcript again, recording only what it lacked. Where the damage hides that a session sends its own text, its prompts and replies are recorded again until its next prompt.
- `rerail daemon start` no longer fails with `Failed to run the query 'BEGIN IMMEDIATE'` while another Rerail process holds the database's write lock for more than 5 s, as `rerail scrub` or `rerail reset` can: opening a database already at this version's shape now only reads it.
- On Windows the daemon starts non-blocking Git reads, and `icacls` runs it does not wait for, in up to four threads, so hooks, `rerail status` and health checks do not wait for those starts while the threads run. A session's first hooks no longer wait for the daemon's two questions to Git about config files.
- `rerail scrub` no longer stops at an audit whose stored findings are damaged: it scrubs the other audits, scrubs a failures list or result page's list it cannot read, and erases the replaced text. An audit's own violations list it cannot read is left: the command names the audit and its delete, and exits 1 until then.
- One damaged library rule or rule setting no longer stops every rule of its repository: a rule whose stored document is damaged is quarantined, a rule whose setting holds damaged options runs nowhere until they are set again, `daemon.log` names each, and the other rules run.
- Saved scan settings, damaged or holding a setting or value this version does not know, no longer stop Rerail in their checkout: what does not read runs as its default, `rerail settings` saves over damaged text and keeps what it does not know, and `daemon.log` names the row. A damaged scan request is left out of its session's scans.
- In the dashboard, a Copy button now reads Copied for a moment after it copies, so you can see the copy worked without looking for the message at the bottom of the window. Copy in the Update available popover leaves the popover open.
- The dashboard no longer logs a 404 error in the browser console on every page when Merge Assist (internal testing) is off.
- The dashboard says Steered for a violation on Steer only when a steer of its rule reached the coding agent after its check finished, or the agent declined its steer. Otherwise, as for a steer dropped when the session ended, it reads Not sent on the session timeline and in History, and no steered count counts it.
- With `RERAIL_HOME` set to another folder, `rerail install --remove --delete-data` now deletes the coding agents' recovery records, `harness.sqlite`, from `~/.rerail`, where set-up keeps them, and `~/.rerail` once they were all it held. Before, they stayed behind. They still stay when `~/.rerail` is another Rerail home, which needs them.
- A file one coding agent writes with its edit tool no longer also steers another agent working in the same folder whose command was running at that moment.
- A Rerail run from a package outside `~/.rerail/versions` and outside any Git checkout, with no `RERAIL_CONTENT_STORE_PATH`, has no content store, so it runs no code rule. `rerail status` now says so and why, and exits 5, where it said `Engine: ok`; the session footer says `engine unavailable`, and `daemon.log` and the support bundle give the reason.
- `rerail events` (internal testing) in an installed Rerail answers an event of a session the daemon has not started, or has ended, with the error code `inactive-session` and the runtime's own message, as a build from a checkout does, not with `invalid-event`.
- `rerail events` (internal testing) in an installed Rerail waits for a daemon start only at a session's start, as hooks do; another event that finds no daemon is answered at once, a start is launched in the background, and `rerail status` counts the lost event. Any event that reached no daemon, a session's start included, gets `internal-error`, not `invalid-event`.
- A tracked file that another process rewrites or removes while Rerail reads the checkout's Git status, such as a log, a lock file or a file being formatted, no longer turns off reuse of earlier results for the whole checkout (`repository reuse is disabled: cannot read Git status item: failed to fill whole buffer`). That file counts as changed.
- A folder inside a checkout that becomes a repository of its own while the daemon runs (`git init`, a clone or a submodule made there) is read as the new repository at its next read: the dashboard, the status line, a session and an MCP bridge started there no longer name the outer repository until the daemon restarts.
- A coding agent that runs `git stash pop` or `git stash apply` is no longer steered for the lines the stash restores: they were stashed before, not written by the agent. Its next edit of such a file is measured from what the stash left.
- When the Git Rerail asks about a checkout gave no answer (Windows could not start it, it timed out, was killed or failed), a starting session could record the checkout as a folder outside Git, or give a clone whose Git config holds its id a new one. That record now fails with the reason, which the daemon logs.
- One audit whose stored violations are damaged no longer makes the violation history fail (the dashboard's history by rule and by session, `violations_list`), nor one repository whose stored aliases are damaged every repository page: the history leaves out what it cannot read, the repository lists with the aliases it can read, and `daemon.log` names the audit or the repository.
- With many worktrees and several sessions, hooks no longer wait seconds as sessions start together or as the daemon's first pass over the worktrees ends, and the daemon uses less CPU and memory after it: each start reads Git's worktree list once, each worktree's changes are checked in a turn of their own, and checkouts share their rules.
- An OMP or Pi session left open no longer asks the daemon for its steers ten times a second for as long as it stays open: it waits for the daemon to say it has one, so an idle session costs the daemon far less processor time. A steer still reaches the session as soon as it is found.
- A list of installed rule packs that no longer parses is now named with a fixed reason, `it is no JSON`, in `daemon.log`, `rerail packs list`, `GET /api/rule-packs` and `rerail support-bundle`'s file, instead of the parser's message, which copied the characters around the damage there, such as the folder a pack came from.
- Set-up and `rerail packs calibrate` no longer say "it" when one reason from your lint config covers many rules, and `rerail install --remove` now says what `update-state.json` is: the record of the installed versions.
- A coding session open for weeks is checked again after the daemon restarts: once its record passed 512 MB, every hook event of it failed with "Invalid string length", and `rerail support-bundle` found no steers for it. On Windows, a session whose record a crash left mid-line records again; each of its events failed with EPERM.
- On Node.js 26, `rerail daemon stop` no longer cuts off a hook that has connected but whose request has not arrived yet: the daemon gives it a second to send it, records its event and answers it before it stops, as on Node.js 24.
- On Node.js 26, a steer whose answer a hook stopped reading and then gave up on is no longer lost: the session's next hook tells it, as on Node.js 24.
- When an older Node replaced the one set-up recorded at the same path (a package downgraded, Homebrew's `node` linked to an older formula), the hooks named `rerail install --refresh`, which ran that older Node and refused. The hooks' line now names `node <Rerail home>/current/dist/cli/cli.js install --refresh`, which runs the Node first on `PATH`.
- With `RERAIL_AUTOSTART=0`, OMP and Pi sessions no longer start the daemon or replace another Rerail version's: a session's start says the daemon is not running, as hooks do, and the session attaches once it runs. `rerail start` says so too, in place of a dashboard link no daemon serves.
- `rerail packs recommend` now ends with the one `rerail packs add` command that installs and adds the packs left to turn on in a checkout Rerail knows; elsewhere, the install command and then `rerail start`. It names a pack installed from a folder by its path, prints nothing once all are on, and no longer repeats packs already added.
- In Pi, Rerail attaches again after the daemon failed to start at the session's start, trying after 1 second and doubling up to 30 seconds, instead of staying off for the rest of the session with each prompt failing with `received input before session_start`. Meanwhile the footer counts the session events dropped, and the session's history records them.
- The dashboard and the status line name a checkout Rerail has not recorded by its remote as it is now: after `git remote set-url` there, the next read names the new remote's repository and its state, not the old one until the daemon restarted.
- When Git gives no answer once to the daemon's read of a checkout's remote (it could not start or ran past its time limit), the next read asks Git again, so a clone of a set-up repository no longer reads as no repository on the dashboard and the status line until its Git config changes or the daemon restarts.
- A running session checks its next edit in a checkout replaced at its path by another clone's worktree or a new clone with that clone's rules, or none until it is recorded, not the removed clone's rules until a session starts there, also when the session's own checkout was stopped or not set up.
- The dashboard and the status line read a checkout replaced at its path, by another clone's worktree or a new clone, as the new one at once, not as the removed checkout's repository until a session started there or the daemon restarted. `rerail status` in a new clone at a removed clone's path no longer reads that clone's start state.
- A daemon started in place of another, when a coding agent's hook replaces another Rerail version's daemon or the daemon restarts itself, now tries the old daemon's port first.
- On Windows, a file removed and made again while it refused a session's walk is no longer recorded as a place the walk could not check: Rerail now tells the new file from the one the walk found by their file ids read whole, where two NTFS file ids could give one number.
- A finding of a `.rerail` rule in a Vue component's `<script>` or template expression, or in a Blade view's PHP, now points at the code it is about instead of the start of its line, and a fix it offers there can be applied.
- Session records and the database kept inside a checkout (`RERAIL_STORAGE_ROOT` or the database path set there) are no longer read as changes to that checkout.
- A rule pack whose rules are written in `.rerail` is no longer left out because reading it took more than 30 seconds. Rerail now reads a pack's rule files together on all your cores and keeps what it read, so a pack loads in seconds; a slow first read has 60 seconds (`RERAIL_RR_DESCRIBE_DEADLINE_MS`).
- A `.rerail` rule that reads a Blade template's compiled PHP through `parsed(r, "compiled-view", p)` now finds it; such rules reported nothing.
- A `.rerail` rule's finding in an empty Python file, such as D104 on an empty `__init__.py`, is on line 1, column 1, as Ruff reports it.
- A `.rerail` rule that lists folders or reads files outside its scope (`dir_entry`, `file_line`) now finds the same when its pack runs it beside other rules as when it runs alone: run with others, it found nothing.
- `rerail rules show <id>` shows a rule from the worktree's own `.rerail/rules`, which `rerail packs list` already listed, instead of saying there is no such rule.
- A `.rerail` rule's `suppress` lines now drop the findings a linter's comment silences (`# noqa`, `# nosec`, `eslint-disable`, `#[allow]`, phpcs, PHPStan, Psalm and sqlfluff comments), as a JSON rule's `suppress` does; they were read and not applied. A `suppress` line naming no known linter, or an `over` column its violation lacks, is now an error.
- Parsed annotations and compiled templates now expose literal values, handle trailing comments and repeated annotations, and preserve findings when unrelated files are added. Python predicates match Ruff's parser, tokenizer and Unicode case properties, and collection rules normalize parenthesized callees before lookup, including cast type strings.
- `rerail rules test <rule>.rerail` no longer gives the result of an earlier version of the rule after an edit to the kinds a `nearest` or `inside` set lists (`fdef("lambda").`) that keeps its id and revision.
- An agent running inside a macOS sandbox that denies signals no longer takes the running Rerail daemon for another user's process and deletes its `daemon.json`: Rerail asks the daemon's engine to prove it holds the daemon's capability, and keeps a daemon that does.
- Saving scan settings with `rerail settings` while another program holds Rerail's database, as `rerail scrub` or `rerail reset` does for seconds, no longer fails at once with an internal error: the save is made once the database is free, and one that waited 5 s is not made and says why.
- Ending a session or saving a rule setting in the dashboard while another program holds Rerail's database, as `rerail scrub` or `rerail reset` does for seconds, no longer holds every other session's hooks for 5 s. The end is recorded once the database is free; a save that waited 5 s is not made, and the dashboard says why.
- On macOS, a session opened at its repository's folder typed in another letter case (`~/code/app` for `~/Code/App`) now runs that checkout's rules; before, no checkout owned its files and nothing was checked.
- After `rerail update`, a session whose hook had waited for a busy daemon no longer has every later event refused with `already owned by a live runtime`. A session whose hooks name another model folder or storage root (`RERAIL_MODEL_PATH`, `RERAIL_STORAGE_ROOT`) keeps the one it opened with, so each of its events is recorded and checked.
- One damaged session event no longer fails its session's page in the dashboard (`sessions_get`), nor a damaged steer record the rules activity behind Overview, `rerail stop`, `rerail feedback`, `rerail scrub` or a support bundle. Pages leave it out and `daemon.log` names it; `rerail stop` and the bundle name it in their error output; feedback and scrub write no line.
- A coding session that starts in a folder Rerail already knows while another program holds its database, as `rerail scrub` or `rerail reset` does for seconds, opens at once with its session-start note. Before, its start waited 5 s and then went on without the note, and the hooks of every other session waited with it.
- In a repository set up before, `rerail start` ends on the dashboard link, starting the daemon where none runs or saying why none could start, and `rerail start --json` no longer restarts another Rerail version's daemon; a coding agent's next hook does. In OMP and Pi, that attach tries the old daemon's port first.
- When the version folders of Rerail's install are gone, `rerail status` now says so first for every coding agent connected to it and names `npx @neralabs/rerail setup`, which installs a version, where it named nothing missing for Codex, Cursor or Pi and `rerail install --refresh` for Claude Code. It also names Claude Code's missing status line script.
- `rerail status` outside a Git repository now says Rerail works in a Git repository, and that `rerail start --repo <folder>` starts it in one from where you are; set-up's question in such a folder says Git repository too, instead of "No repo found here".
- While Git runs past its 10-second limit reading which submodules a repository declares, Rerail waits on that read once instead of at every tool call: later checks take the repository as declaring none and ask Git again in the background, so no session's hooks wait behind those reads again.
- `rerail scrub` no longer stops when a damaged file or an SQL edit stores a checkout's path, an event's text or an audit's error message as binary data, or an event's binary copy as text: it reads each as its column's type. A checkout whose session files cannot be read is named as left, and the rest runs.
- A password or token in escaped quotes after a secret-like key (`PGPASSWORD=\"...\"` in JSON text) is now redacted, as is a secret in quoted text kept for a placeholder such as `changeme`; before, the session ledger, stored events and `daemon.log` kept them, also after `rerail scrub`. An escaped quote after a redacted value or cut-off private key stays whole.
- A token held as an object key, as in a tool call's input, is now redacted where Rerail stores it and by `rerail scrub`. `rerail scrub` also removes a token kept under the first of two equal keys in a stored event or an audit's findings, which only a hand edit makes.
- After `rerail update`, the dashboard and the daemon run the new version at once, from this update on: the update restarts a daemon still running the old version, on the same port. They used to stay on the old version until a coding agent's next tool call.
- A database last opened by Rerail 0.1.4 or earlier that holds a damaged scan request or audit now opens on upgrade instead of stopping the daemon, `rerail status` and every hook. The upgrade leaves out what it cannot read of that row and names a row it left out once, in `daemon.log` when the daemon opened the file.
- A rule's figures count a violation an agent was steered for as steered, though another audit logged the same line. Changes no agent made are listed apart as unattributed, outside the rule's Steer and Log-only figures; those recorded before this release become unattributed, but a session's Log-only audit of another writer's change still counts.
- On Linux, a suspend that came while Rerail walked a repository's other worktrees no longer holds back the next walk, and so the checks of shell writes there, for as long as the suspend lasted. On every system, setting the system's clock no longer stretches or cuts the pause between a session's walks of those worktrees.
- Walks of other worktrees ask the daemon's thread nothing about files sessions saw that no walk reads (`build/`, ignored folders, links) or that went during their shell command. Of the first a walk asks one `lstat` each off that thread, sixteen at a time, until abandoned, and records deletions: that count grows as sessions age, the daemon's calls do not.
- A walk of the session's folder names each file it finds by cutting the session folder off its path, where it worked the path out again for each file, so walks of large checkouts take less of the daemon's time.
- In a checkout of many folders, a walk reads from each folder's listing whether it holds a `.git`. A folder whose listing names none costs the daemon's thread one `lstat`, of its `.gitignore`, where it cost two; only one that holds a `.git`, or that Git ignores, is looked up, so hooks wait less behind the walks.
- A file written into another worktree before Rerail first read it, as when one command adds a worktree and writes there, left no trace. Each session whose first read finds one now lists that worktree on the dashboard among the places rules could not fully check, with the code `UNCHECKED_FIRST_READ` and the command that checks it. The file stays unrecorded.

### Security

- `cross-spawn`, which the MCP SDK installs with Rerail, moves from 7.0.6 to 7.1.2, closing GHSA-ghv9-86vm-4v8m and GHSA-w3gc-668g-rf8f: on Windows, arguments passed to a batch file could run other commands. Only the SDK's stdio client uses it, and Rerail never loads that client, so earlier versions were not exposed.
- The engine's Ed25519 check, `.rerail`'s `@ed25519_ok`, moves to `curve25519-dalek` 5.1.0, which closes RUSTSEC-2026-0620: a scalar multiplication bug in its AVX-512 backend. Rerail's builds never compiled that backend, so earlier versions checked signatures correctly too.

## 0.2.2 (2026-11-25)

0.2.2 keeps your coding agent moving while Rerail is busy. Whether Rerail is opening a large checkout, catching up with Git worktrees you just added, waiting for its database or not answering at all, it now holds up your sessions' hooks far less, and a steer its checks find later reaches the agent at its next step instead of being lost. On Linux, as a session opens in a checkout of about 100,000 files, Rerail's longest pause fell from 38 seconds to under one. The dashboard keeps pace too, showing a change as soon as it is written instead of at its next 5-second refresh, and a rule pack's page can now filter its rules by the risk each one guards against. To keep them quick, hooks no longer wait for the disk at each write, so a power cut or an operating system crash can take about the last 5 seconds of history, more on a stalled disk; rule and setting changes are still saved before Rerail says they are made. Updating from 0.2.1, `rerail update` brings your rule packs along, each to the newest version that fits; a third party's pack runs in Log until you approve its new version.

### Added

- Rule packs can give each rule `dimensions` in `pack.json`: what it guards against (security, data safety, availability, correctness, performance, maintainability or test quality), where its code lives and how badly a violation can go. A pack's page in the dashboard filters by risk and shows each rule's risk and severity; `GET /api/rule-packs` returns them. Such a pack needs Rerail 0.2.2.
- `rerail status` says how many hook events wait for a daemon that has stopped reading, and, once it reads again, how many it checked late and how many it could not check and lost.

### Changed

- The dashboard shows a change as soon as it is written instead of at its next 5 s refresh; while changes keep coming, each shows within 5 s, as before. It says it is reconnecting as soon as the daemon stops, and an open tab with nothing new no longer reads every 5 s.
- A `rerail daemon start`, a hook's daemon start or a rule pack change that finds another one holding its lock now goes on the moment that one ends, instead of up to 50 ms later, and no longer tries the lock 20 times a second while it waits.
- Merge Assist (internal testing): its dashboard page and the `merge_assist_get` tool no longer wait for the GitHub CLI, up to 20 s when it stalls, once its sign-in reading is five minutes old. They show the kept reading while it is read again, and a `gh` login, logout or switch shows at the next status.
- Hooks no longer wait for the disk at each write, up to a second when busy. Rule and setting changes reach the disk before Rerail says they are made. A power cut or operating system crash can take about the last 5 s of history, more on a stalled disk; the session's next open records the loss, not its content.
- The session-start note in Claude Code, Codex and Cursor, and a steer's why? link, now come in the daemon's answer to the event, so a busy daemon no longer delays a session's start by up to 4 seconds or a steer by up to 2, and the note keeps its rule count and each link opens the repository's own page.
- Shell results read only files Rerail's watch reported changed: at 100,000 files on Linux, 0.19 s instead of 1.33 s. Unreported writes (an outside hard link, on Linux a held memory map, or on Windows a same-size write to an open file) are found at the first shell result 10 minutes after the last full read, or at turn end.
- A repository's compiled rules and file walk now stay in memory after its last session ends while the daemon has memory to spare, so a later session there does not wait for them again. Otherwise, and always on macOS, each is freed 15 minutes after its last session as before, and all before the daemon restarts at its heap limit.

### Fixed

- With `RERAIL_AUTOSTART=0`, a session that starts beside a daemon hooks may not use, one of another Rerail install or, on Windows, of 0.1.4 or earlier, now says that nothing is recorded and to run `rerail daemon stop`, then `rerail daemon start`. Before, it said nothing, or that no daemon ran.
- When several sessions start together in a repository with worktrees, the daemon answers sooner: in checkouts you own, it learns each clone's remote, the worktree list and each checkout's submodules without waiting on Git, and keeps them until the files Git read for them change. A daemon started with `GIT_DIR`, `GIT_WORK_TREE` or another such variable asks Git as before.
- A daemon restarting at its heap limit no longer leaves none running when the old daemon is slow to exit, and a daemon started beside a running one stops as soon as that one answers instead of a second later.
- Rerail no longer looks for its engine file on disk at every call into the engine; each process keeps the engine it found. On Windows, a daemon busy with file walks across about 180 linked worktrees spent about a quarter of its CPU time on those looks.
- A daemon that runs but stops answering, for example while it opens a large checkout, now costs only the hooks that start in its first 12 s their wait. Later hooks answer at once, and the daemon checks their events, in order, once it reads again; what it finds reaches the agent with its next answer. They were lost before.
- Hook answers no longer wait for the daemon's records while another Rerail process, such as `rerail reset` or `rerail scrub`, holds the database: the daemon writes them once the database is free. Before, each record held every hook up to 5 seconds and was lost when that wait ran out. A session started meanwhile waits as before.
- A session that opens in a checkout of about 100,000 tracked files no longer holds every hook of every session for 30 seconds or more at its first walk, which grouped the files by checkout with a copy of the group for each file. On Linux the daemon's longest pause there fell from 38 seconds to under 1.
- In a linked worktree of a repository you own, Rerail now follows Git's ignore rules when a config file that only the main checkout's `includeIf "gitdir:..."` names cannot be read (it includes itself, is unreadable, or does not parse), as Git does there. It used to follow none of them in that worktree.
- An MCP tool call while the daemon is busy, as in an audit, now waits: 30 s for the bridge's checks, then 30 s to answer. Before, the bridge's first call, and on Windows every call, failed after 2 s with "Rerail daemon is not running". A daemon still silent is reported as running but not answering.
- Git worktrees added while a coding-agent session runs no longer hold its hooks up when Git lists their files as matching `HEAD`. Each session compared every such file against Git, one process at a time: on Windows a hook could wait 3 to 16 seconds after 51 appeared. A worktree whose `HEAD` last moved by a commit is still compared.
- `rerail update` and the rule pack commands read npm's answers to their end. On Linux, under load, an answer could come back empty, so a pack's newer versions went unchecked with "could not check every rule pack for a newer version: Unexpected end of JSON input".
- A session that opens again after 30 quiet minutes, a daemon restart or a resume no longer holds a read, a search or another tool call that writes nothing until its rules have opened again. Its first edit or shell command still waits up to 20 seconds for them, so what it writes is steered at its own result.
- `/rerail` in Claude Code and Cursor, `$rerail` in Codex and `rerail session` in a terminal now say a busy daemon is not answering after 2 seconds instead of about 4, and ask a daemon that answers once instead of three times. `rerail session --open` still asks a busy daemon once more for the page.
- A tool call whose hook delivered a steer no longer waits for the database after its answer while another Rerail process holds it: the Rerail daemon takes the steer's receipt, keeps it and records it once the database is free, even past 5 seconds. Before, the hook waited for the database and lost the receipt after 5 seconds.
- In Claude Code, Codex and Cursor, when a turn end's hook gives up waiting for Rerail's checks, as after a command rewrote many files, the next prompt and tool calls no longer each wait 30 seconds and fail. The checks' steers still reach the agent with the first prompt, tool call or turn end after they finish.
- On Windows, a folder that a build or a test run removes while a turn ends is no longer recorded as a place the session could not check, so the dashboard and the session's record no longer say part of the repository went unchecked when nothing did.
- On Windows, `rerail install --remove` stops a daemon too busy to answer on a machine slow to start Windows PowerShell, or one whose policy blocks it: the uninstall reads when the daemon started through Rerail's engine in a short-lived child process, and says so when that read does not answer within 30 s.
- On Windows, each Claude Code hook event starts one Node through `cmd.exe`, whatever `PATH` Claude Code has. Before, where its `PATH` found another Node than set-up's, every hook started two; where both find the same, `cmd.exe` adds 9 to 17 ms. Where `cmd.exe` runs no command, hooks start `node` from `PATH`. `rerail update` replaces the old entry.
- On Windows, Rerail no longer loses a daemon of 0.1.4 or earlier still running after an upgrade: its first lookup, such as `rerail status`, deleted its record, and the next start ran a second daemon beside it. Now `rerail status` names it, `rerail daemon stop` ends it, and `rerail daemon start`, set-up or a session's start replaces it.
- On Windows, whole-repository audits on NTFS and ReFS drives, such as `rerail scan` (internal testing), and code rules that read `file.package.serverGraph` now read a file edited with its size and modification time kept. Untouched files, offline files and cloud placeholders stay unread; a file whose times were set after its last write is read every time.
- On Windows, beside the record of a gone daemon whose process id another process has taken, while something that does not answer holds its engine pipe, `rerail status` says the record named no daemon of this home, removes it and exits 3, as on Linux. Before, it called that daemon alive but not answering, kept the record and exited 4.

### Security

- On Windows, with `RERAIL_ENGINE_SOCKET` set, a hook no longer writes to that pipe when Windows names another process as its server. Such a process holding `SeImpersonatePrivilege`, as service accounts do, could act as your Windows account once it read the write. A hook's start check still writes to the pipe `daemon.json` names while its process id is in use.

## 0.2.1 (2026-11-24)

0.2.1 moves Rerail onto its new rule engine, the biggest change since its first release. Code rules now read your code through the engine's own parsers, so they can check C, C++, C#, Go, HTML, CSS, Markdown and JSON too, and rule packs can ship rules written in Rerail's new rule language, `.rerail`, starting with the new Django pack. From the next update on, `rerail update` brings your rule packs along, each to the newest version that fits. Sessions no longer slow down as Git worktrees are removed, and an agent's first edit no longer holds up other sessions while its rules compile. Before you update: the engine now ships as its own package for each system and processor, and this update can download all six, about 240 MB; if your npm settings leave out optional dependencies, set `npm_config_include=optional` for it. Then run `rerail packs update`, since pack versions published before 17 November 2026 no longer run. Your own code rules that test a token the new syntax trees leave out, such as `,` or `=>`, are skipped with the reason, a new or edited rule needs a title, and the first run rebuilds the content store.

### Added

- The top bar's version now opens About Rerail in Settings, with its release notes and how to update. Once a day the daemon asks npm whether a newer Rerail is out, and the dashboard says so; `RERAIL_UPDATE_CHECK=0` turns that off. Settings shows in yellow only a coding agent whose access to Rerail's data needs a step from you.
- Set-up and `rerail packs recommend` know the Django pack (`@neralabs/rerail-pack-django`) and offer it for a repository that depends on Django or has a `manage.py`: Rerail's own rules for Django models, querysets, transactions, views and settings. 25 of its 27 rules start on; get-handler-writes and host-header-without-get-host start off, as fewer than 90% of their matches on 31 open-source apps were real.
- Rerail waits at most 30 seconds to read a pack's `.rerail` rules when it loads the pack, and leaves out a pack that takes longer, with a message that says so. `RERAIL_RR_DESCRIBE_DEADLINE_MS` changes that limit; the runs' deadline, `RERAIL_RR_DEADLINE_MS`, does not.
- A pack's rules written in `.rerail` now run: after a session's writes in their scope, once the checkout is quiet or the turn ends, steering at the next boundary; and in every `rerail scan` (internal testing), in the same audit as the JSON rules. A run past its time or memory budget fails only its own rules.
- Rule packs can ship rules written in `.rerail` (`rules/<id>.rerail` in `pack.json`): Rerail reads each one's mode, description, scope and codes from the file, shows its text in `rerail rules show` and the API, and leaves out a pack whose `.rerail` rule the engine refuses. Such a rule takes no options, and cannot be on Block (internal testing) yet.

### Changed

- Add rule packs lists the packs suggested for this repo first, each saying why, and shows each pack's version; a pack's sheet lists which of its rules start on and which start off. "Update available" and Overview's banner copy `/rerail-update` for your coding agent. Rule tables put Enforcement before Violations.
- Rerail's engine now comes in a package of its own for each system and processor, six in all, named `@neralabs/rerail-engine-*`: optional dependencies of `@neralabs/rerail`. From the update after this one, `rerail update` downloads only your computer's engine: about 50 MB instead of 240 MB. A registry mirror or allowlist must carry the six engine packages too.
- An audit or violation that a change in another worktree, made by no session, produced has `sessionId: null` in `GET /api/audits`, `GET /api/violations`, `audits_list`, `violations_list` and the remote sink (internal testing); audits name the repository in `repositoryId`. Going back to an older Rerail, its dashboard can fail to show History by rule while no repository is chosen.
- `rerail rules test` on a `.rerail` rule file works from any install, not only from a clone of Rerail's source or with `RERAIL_SOURCE_ROOT` set: the package now ships the library its tests read.
- From the update after this one, `rerail update` moves each installed rule pack to the newest version that fits the new core instead of listing it; `rerail packs update` does the same alone. New and changed rules in Rerail's own packs then run without a prompt; a third party's pack runs in Log until you approve its new version.
- On Windows, a Claude Code hook call starts sooner after the first one: the hook launcher turns on Node's compile cache, so a hook reuses the code Node compiled for an earlier call instead of compiling its 2 MB script again. The first call after an install or an upgrade writes the cache. `NODE_DISABLE_COMPILE_CACHE=1` keeps it off.
- A change in another worktree is no longer recorded when Rerail had not read that worktree before it, or when it is in the folder a session is open in and that session did not make it. Every open session used to record such a change in its own history.

### Removed

- A pack's sheet in the dashboard no longer switches whether the pack's rules obey suppression comments such as `eslint-disable` or `noqa`; it still says how they treat them. The setting stays: `PUT /api/repository/settings` changes it (`suppressions`), and a coding agent can change it for its own worktree.

### Fixed

- One audit whose stored rule provenance, paths, violations, failures or rule revisions are damaged no longer makes `GET /api/audits`, `audits_list` and the support bundle fail for every audit beside it, nor its session's page: that audit lists with that list empty and a failure that says so, and `daemon.log`, or the support bundle's own error output, names it.
- Rules that read facts from other files, such as the Django rules, report the same findings on every run: a run could miss findings, or report extra ones, when the engine evaluated part of a rule before those facts were loaded.
- `rerail daemon start` run right after `rerail setup`, or beside another start, no longer exits 1 while the daemon just launched is still starting: it waits for it as long as for a daemon it launches, and reports a failed start once, with its log. `rerail status` says such a daemon is still starting.
- A rule run on a machine with few cores no longer fails now and then with "launch … has not run: its wave was not flushed": work a waiting thread did for others ran launches it had queued for itself, and their results were lost.
- In a linked worktree, Rerail now leaves out the same files Git does, in its checks and in the untracked files its rules read, when your Git configuration names an excludes file under `includeIf "gitdir:..."`. It used to test that condition against the main checkout's Git folder, so it skipped files Git shows there and checked files Git ignores.
- An installed rule pack's rule that this Rerail does not run, because it tests punctuation or a keyword the grammar implies, is marked not running in the dashboard, `rerail packs list` and `rerail rules show`, and no longer makes the session's audit fail. Set-up and `rerail update` name the installed packs that have such rules.
- `rerail packs add <pack>@<version>` now installs a version published since npm last fetched that pack's details on your computer. It used to stop with "No matching version found" until npm fetched them again.
- Removing Git worktrees while a coding-agent session runs no longer slows that session down. It kept asking Git about every worktree it had seen, removed ones too, so each shell command's result and each turn's end waited longer with every worktree removed, up to the full 10 seconds.
- A session's first edit in a repository whose rules no other repository uses no longer holds every other session's hooks while those rules compile. A session that opens has the rules of the repositories it edited, and of started repositories inside its folder, compiled ahead, off the daemon's thread, so its first edit there rarely waits.
- On Windows, Rerail no longer waits while PowerShell reads every installed module it has yet to read. On a computer with many modules, `rerail daemon stop` ends a busy daemon again, `rerail daemon start --tls-cert --tls-key` starts in about a second where it gave up after 15 s, and the device secret's Credential Manager read no longer takes a minute.
- A shell write in another worktree of the repository now steers the coding agent whose command ran in that worktree, as one in its own folder does, and no other session records it. A change there that no session made is recorded once, in Log, as the repository's own: History by rule lists it under "Repository", in no session.
- A session in a Git worktree whose main checkout was deleted or moved away is now recorded and checked under the worktree's repository, start state and settings; before, nothing after its start was recorded. Git cannot read such a worktree, so its branch and commits are unknown there, and a worktree an earlier version already recorded elsewhere stays there.

### Security

- With Git 2.31 or later, the audit's and `rerail scan`'s diff and the session walk no longer start a filter or signature program a repository's config names, unless the config changes while the call runs. Your own drivers, Git LFS with its extensions, still run; a file under the repository's may show as changed when only its timestamp changed.
- On Windows, with `RERAIL_ENGINE_SOCKET` set, a hook sends events only to the daemon `daemon.json` records, or to an engine that proves it holds that daemon's capability. Before, once that daemon had ended, as after a logoff or a restart, any local user who made a pipe of that name got the hooks' events, prompts included, and the capability.

## 0.2.0 (2026-11-20)

0.2.0 brings Rerail's new rule engine and the first of its new rule language. Code rules are still JSON, but the code they check is now read through the new engine's parsers and content store, and they can read C, C++, C#, Go, HTML, CSS, Markdown and JSON. Rule files in the new language, `.rerail`, can be tested with `rerail rules test` from a clone of Rerail's source; sessions, scans and rule packs do not run them yet. Rules also get a title in your own words, which a new or edited rule now needs. Before you update: rule pack versions published before 17 November 2026 accept only a Rerail below 0.2.0, so `rerail update` names the installed packs it leaves out, then lists the newer versions that fit with the `rerail packs add` command that installs them. The 17 November versions of the JavaScript, TypeScript, Python and PHP packs skip about 40 rules until their next version, which `rerail update` lists the same way. Your own code rules that test punctuation or a keyword the grammar implies are skipped too, until you rewrite them. The first run rebuilds the content store, and the package is about three times larger, about 240 MB to download.

### Added

- Code rules can read C, C++, C#, Go, HTML, CSS, Markdown and JSON by syntax: `language: "c"`, `"cpp"`, `"csharp"`, `"go"`, `"html"`, `"css"`, `"markdown"` or `"json"`. `.h` files are C++. As with Java, names, values, arguments, calls and format arguments are not read for them yet; for JSON a rule that uses one is refused.
- History by session marks a steer the coding agent declined with `rerail feedback`: its card reads Declined beside Steered and shows the agent's reason, the session's row and header count declined steers, and a Declined steers chip lists only those sessions. A steer with no reason recorded is not marked either way.
- In internal testing, `rerail engine dump`, `rerail engine asm` and `rerail engine sql` are the rule engine's text tools (`RERAIL_EXPERIMENTAL_ENGINE_TOOLS`), and a code rule can carry a `relational` clause, SQL over the engine's relations (`RERAIL_EXPERIMENTAL_RELATIONAL_RULES`). Without its variable, `rerail engine` refuses, and such a rule never runs and `rerail rules add` refuses it; `rerail rules test` still tests it.
- From a clone of Rerail's source, `rerail rules test` runs a `.rerail` rule over tool calls: a policy with `.scope tool_calls` reads each call's tool and string arguments and reports its finding at the call, and a test gives it calls with ``.tool_call "Bash" `{"command": "…"}` ``. Sessions still check tool calls with JSON tool-call rules, in internal testing.
- A rule now has a `title`, the rule in your own words, which the dashboard lists it by instead of the message the coding agent reads. `rerail rules add` and the library API refuse a new or edited rule without one, and `/rerail-create` fills it from your wording. Rules added before keep showing their first message until edited.
- `rerail rules test` takes a `.rerail` rule file and runs the tests it carries (`.test ... .end` blocks), reporting each as passed or failed; `--json` lists every test with its failures and findings. A file that is missing, does not parse or holds no tests is an error. It runs from a Rerail source clone, or with `RERAIL_SOURCE_ROOT` naming one.
- In internal testing, `rerail scan` runs the rule packs a repository lists in `.rerail/packs.json`, by exact version or by a folder in the repository, optionally only in the `folders` each names and with the rule options its `config` sets, read from the commit its rules come from. `--pack` replaces the listed packs and their options, to try others.

### Changed

- In a coding agent's session, `rerail rules approve <id>` and `rerail rules import` are refused, and `rerail rules add` saves a change to one of your approved rules as a copy that runs in Log, so your approved rule keeps running as it was until you approve the copy on its page in the dashboard.
- The content store's file is now `content-v5.sqlite` in `~/.cache/rerail/` (Windows: `%USERPROFILE%\AppData\Local\rerail`), with the facts it keeps in files in the folders beside it (`.frames`, `.memo`, `.objects`). The old `content-v1.sqlite` (with its `-wal` and `-shm`) is no longer read and stays: delete it yourself, or `rerail install --remove` deletes it with the rest of the content cache.
- The dashboard's banners read in plain text colours, and those about approval show a dashed check; day one's banner names your rule packs and how many rules steer; pack cards are all one size; and the top bar and Settings show the version of Rerail on this computer.
- In History by session, each tool call names its tool beside its badge (Bash beside Run, an MCP call's server and tool beside MCP); a file change still names its file. Rows drop the green ok and the sequence numbers, which move to the time's tooltip, so more of each description shows.
- History by rule counts each violation once, as Log only, Steered or Declined, with a chip for each (Logged is now Log only). Rules show their declined count in red, and a declined violation the coding agent's reason. The rule sheet shows declined in place of last logged, and Overview's Violations steered leaves declined out.
- The dashboard describes rule packs the way set-up does: ready-made rules, mostly the same ones linters use, suggested for what a repo is built with. No page, and no set-up line, says a pack "fits" or is "recommended" any more, and Settings says switching a repo off stops Rerail there.
- History by session's list filters are now All, With violations and Declined steers, on one line; In progress is gone. A filter opens every day of the list, so its matches show. Each row shows its steered and declined counts beside its state, without the event count or session id.
- History by session's header is three quiet lines: the session's title with its Resume or Find button; when it started and ended, or that it is still open; and its counts of events, violations, steered and declined. The session id moves to the resume box: in its command, or its Copy id button.
- The dashboard shows each rule's enforcement, Steer or Log only, beside its switch and on its sheet; your coding agent still changes it. The counts line says how many rules steer, log only and are off, Filter offers Steer and Log only, and the whole-pack switch sits halfway while some rules are on.
- On History by session's violation cards, the rule's title opens the rule, underlined on hover, in place of the Open rule button, with the rule id and the badges on lines of their own under it. Tool calls are labelled Agent and violations Rerail, as your prompts are labelled You.
- Your own code rule that tests a token the syntax trees may leave out, such as `,`, `=>` or an implied keyword, stops running: Rerail skips it and says why, and `rerail rules add` and `rules test` refuse it. Test the named structure or the token as a neighbour (`has`, `follows`, `precedes`), or say why it is stored (`stored`).
- A session quiet for 30 minutes, or 24 hours while it is still owed a check, steer or finding, now stays open while its daemon runs: the dashboard shows it live, `rerail settings` no longer calls it inactive, and `rerail reset` no longer removes it as ended. Its next tool call still waits up to 20 seconds for its rules.
- `/rerail-create` now adds the rules it suggests once they pass their tests, in Log. The dashboard's Overview says how many your coding agent added and what they caught; each is approved on its page, where an edited copy says approving it turns the original off.
- A rule pack with rules that test punctuation or keywords the grammar implies, which this Rerail's syntax trees no longer keep, still loads: each such rule is skipped and reported with the reason. The 17 November 2026 versions of the JavaScript, TypeScript, Python and PHP packs have such rules; their next versions run them again.
- Set-up now says, before it connects your coding agents, that the `/rerail` commands load Rerail's skills (instructions your agent follows to write rules and to work out what went wrong), and the installation guide describes the same.
- The line you see when Rerail steers your coding agent (`◆ Rerail · <rule>  steered  ·  why?`) names the rule by its title, the one you gave a rule of yours or its rule pack lists, rather than by its id. The coding agent's own message still names the id.

### Fixed

- A coding agent reading findings through Rerail's MCP tools (`violations_list`, `audits_list`, `repository_audit_entries_list`) now gets a finding in a file reached through a folder link into a folder holding secrets (`conf` to `.aws`), or by a Windows short name, by rule and place only, as for a file under `.aws/` itself.
- Rerail now checks a Claude Code edit whose call a busy Rerail took up only after the tool wrote the file, once the session's code rules are open, wherever Claude Code's result tells what the file held before; it used to check nothing. A new file a formatter changed before Rerail took up its call is still not checked.
- Claude Code's status line no longer runs every five seconds in every open session, idle ones included: Rerail sets no refresh interval, and removes the 5 it set. On macOS and Linux, without a status line of your own, a refresh starts no Node: the shell prints a file the daemon keeps for the session.
- When Rerail cannot read a file at a check, as when another program holds it open, the next check that can read it now takes what changed: a shell command's write steers the agent, and another program's write to a file the agent edited is recorded. Before, Rerail missed both.
- Files an agent's command wrote and committed while Rerail was asking Git about them, which can happen on a busy machine, could be taken for files Git wrote, and were then not checked. They are now checked as the agent's edits, unless the command commits again each time Rerail asks.
- The daemon's first session in a repository with many worktrees takes about half the memory it took: its walk of the other worktrees no longer opens rule checking in each of them, and sessions share each checkout's Git ignore rules while those stay unchanged. Each later session still adds about as much memory as before.
- `rerail daemon start` no longer says the daemon did not become ready while it goes on to serve. A daemon that has not answered within 15 seconds is named by its pid as one that may still be starting, and left running; `rerail status` shows it running once it answers.
- `rerail daemon start` with an empty `--tls-key`, or one that is not a PEM private key, serves this computer alone whoever can read it, naming the file. Such a key others could read stopped the start; an empty one only its owner read started a daemon that refused every https connection. An empty `--tls-cert` stops the start, naming the file.
- The daemon no longer starts Git on every hook event of a session that works in a folder outside any Git checkout, such as your home folder. Where starting a process is slow, as on a busy Windows machine, each of those starts kept the daemon from answering every session's hooks for up to seconds at a time.
- `rerail daemon stop` no longer fails with `kill ESRCH` when the daemon finishes shutting down just as the stop signals it. That can happen when the daemon spends about as long as the stop waits finishing a busy session's requests. The stop now counts that daemon as stopped and removes its records.
- `rerail daemon stop` ends a daemon that does not answer only when it holds this home's lock as its recorded holder or started no later than the time `daemon.json` records. A killed daemon's record whose process id a later program took is removed, that program left running. Otherwise the stop ends nothing, keeps the record and says how to check.
- On Linux, `rerail daemon stop` says the daemon stopped only once every thread of it has exited, so the daemon no longer holds its files, sockets and locks after the stop answers.
- The daemon no longer exits when another program removes a running session's record from `rerail.sqlite`, as restoring a copy taken before that session began through SQLite's backup API does. It exited within a second, and edits in every open session went unchecked until a daemon started again. That session now keeps recording and writes its record again.
- A dashboard link opened in a browser with no access yet, such as one copied from a coding agent's session, now shows one page asking to connect the browser with `rerail manage`, then continues where the link pointed. It used to look like a repository with no rules or sessions. `/rerail-manage` no longer hands on that link.
- In History by session, a tool call's time and a violation's file path no longer get cut off or run past the card's edge in a narrow window or beside an open rule. Turning off Show all events in a scrolled transcript no longer leaves it empty with stray violation dots.
- Rerail now checks an edit a coding agent made while a session's code rules were still opening, the first time Rerail read a large repository, when the agent edits the same file again before Rerail's first pass over the files. The first edit's lines used to go unchecked: no steer and no record of what they broke.
- In a submodule or nested repository inside one of the repository's other worktrees, Rerail records an agent's shell edit of a file a merge left conflicted and a file written and committed in one command, and no longer records the files that merged cleanly beside a conflict, or that a branch switch removed, as the agent's edits.
- On Windows the engine's in-process Git reads (ignore rules, the code-rule store) now take the config of the Git Rerail runs, such as Git for Windows' `core.autocrlf=true`, and start no Git from `PATH`. On every system they give no answer in a repository Git refuses, and run no filter program a repository configures.
- Rerail now checks an agent's edit to a file `git add -f` has just made tracked when Git wrote the index twice within one step of the file system's clock. Before, Rerail kept the earlier index and treated the file as still ignored, leaving its edits unchecked until Git wrote the index again.
- On Linux, hooks no longer wait while the daemon starts Git. Each Git start copied the whole daemon and paused it for tens to hundreds of milliseconds as it grew, so under load every session's hooks stalled together; the daemon now starts Git without copying itself.
- When several hooks find the daemon down at the same moment, one `rerail daemon start` runs. Before, a hook that looked just as the first one handed the start to its launcher and exited could launch a second start beside it; only one of them ever started a daemon.
- On Linux, a process that ends and is cleaned up at the very moment Rerail checks on it, such as a daemon `rerail daemon stop` has just stopped, now reads as gone. Before, that one check could find it still running, so a stop, a lock or a start waiting on it looked once more.
- Rerail now forgets a worktree once Git no longer lists it, as after `git worktree remove`, with its own settings: the daemon looks at start and hourly. A renamed clone, or one on an unplugged drive or a share that does not answer, stays with all its checkouts. Before, every checkout seen stayed, slowing each read of them.
- Starting Rerail in a repository with many worktrees no longer makes the daemon run Git once per worktree for every session working there. On a busy Windows machine those Git processes kept the daemon from answering hooks for a minute or more, so events went unrecorded.
- `rerail scan` (internal testing) in a copy of a checkout where Rerail is started, made with its `.git`, runs the Rerail home's rules there, as a session started in it would. Before, it ran no rules and failed.
- `rerail scan` (internal testing) that audits nothing, so runs no rules, now says why for each checkout it meant to audit in a `checkout-not-audited` failure, and its report's `rulesSource` is `null` instead of naming a configuration that never ran.
- The session's record now keeps only the file's digest, as for a direct edit, when an edit reaches a file in a folder named like one holding secrets through a folder link (`conf` to `.aws`), a Windows junction or a short folder name, or reaches a file named like one holding secrets by its Windows short name (`WP-CON~1.PHP`).
- A session a daemon left open by ending without its stop (a machine restart, a kill) is ended by the next daemon to start on its Rerail home, 30 minutes after its last event or sooner. For this version's Claude Code, Codex and Cursor sessions, that holds even when another process now has the dead daemon's process id.
- On Windows, a set-up question in the terminal waits for an answer given once it is on screen, as on macOS and Linux. Enter pressed while set-up was busy, such as during the download or the scan, no longer answers the next question with its first answer.
- A file a shell command was still writing, found by a check that ran meanwhile (another command's result, or a quiet session opened again), was checked half-written as the agent's edit, or its change logged as another program's. Code rules now check such a file once its command ends, against the text from before the command.
- `rerail status` keeps counting hook events that could not be recorded after its log of them passes 256 KB and moves aside, and says from when it counts once older ones are gone. Before, the count started over at each move, and hooks failing at the same moment could lose earlier failures.
- A steer a busy Rerail put in its answer to a hook that had already stopped waiting now reaches the coding agent at the session's next hook; before, the agent never got it.
- When an agent made several edits in a row, a rule broken by one was recorded at once but told to the agent only after every edit queued behind it was checked, up to six hooks later. Each tool call's steer now goes out at the next hook after its own check ends.
- A steer Rerail had not yet delivered when the daemon stopped or restarted, or freed the memory of a session quiet for a day, is no longer lost: the session's next event carries it, unless the file it names changed meanwhile. A finding held for the experimental missed-steer digest waits for the next digest the same way.
- Tool calls with many worktrees cost Rerail far less: at 120 worktrees, under 0.2 s of its CPU each instead of about 2 s. One rare case is slower: a file written into a worktree just after many of its files changed, beside another session, can be steered one or two tool calls late. Its finding is recorded when checked.
- On Windows, a URL with `//` and any scheme but `file:` or `smb:` in a tool call (`curl https://example.com/api`) no longer holds the daemon about 21 seconds when its host does not answer. On Linux and macOS, a web URL under `/net` is no longer looked up through the automounter. Doubled backslashes (`"C:\\Users\\me"` in JSON) are checked as single ones.
- TypeScript and JavaScript rules now read a file that uses `using` as a variable name, as in `const using = f(); using.length`. It was a syntax error, so every rule that reads code skipped the file. TypeScript `using` and `await using` declarations now declare their names, so `typescript-eslint-no-unused-vars` reports an unused one.
- On Windows, a file, folder, worktree or submodule of the repository that your account may not read, such as one behind a deny rule, no longer keeps Rerail from checking shell edits to the other files of the session's folder. In 0.1.4 only such a worktree did.
- A turn end's check for shell-written files now records each place it skipped, once, with its reason: a folder or file Rerail cannot read; a file over 1,000,000 bytes that a rule would read; a source or text file holding binary data, such as UTF-16 text; a walk that fails. The dashboard and session API count and list them.
- On Windows, Rerail no longer forgets a busy daemon: once four lookups had found it busy, the next waited 30 s, said it was not running and deleted its record, so later commands found none and a start could launch a second daemon. Lookups now read it as not answering within their usual wait and keep its record.
- On Windows, the daemon now starts when another program holds its engine pipe's name with a pipe that allows one instance: it listens on a pipe of its own with a random suffix, as it already did beside other holders, where every start failed with `listen EBUSY` and no daemon ran.
- On Windows, each of Rerail's own Git calls starts one `git.exe`: Rerail runs Git for Windows' own `git.exe` (in `ucrt64\bin` from 2.56) with the environment its launcher gives it, so with `MSYSTEM` set, Git reads that run a filter such as Git LFS's no longer fail. The Rerail daemon finds Git again after an upgrade removes it.
- On Windows, Rerail no longer starts a program by a drive-root path such as `\tools\git.exe`. In a PATH entry or `CLAUDE_CODE_GIT_BASH_PATH`, it gets the current folder's drive and is passed over inside the current repository; a bash passed over or missing leaves the status line as with the variable unset. In a conflict hook, it gets the checkout's drive.
- On Windows, a checkout's session records outside your profile folder are now private to you even when `.rerail\sessions` was made before Rerail wrote there: by Git from a repository that commits a file in it, by hand, or by Rerail 0.1.4. The daemon fixes the folder when it next opens a session there, your records already in it included.
- On Windows, Log mode and stops saved by Rerail 0.1.4 or earlier apply again in folders opened under another spelling. Set again by hand: a status line hidden through the daemon's API in a folder opened in other letter case, and a rule turned off in a folder outside Git opened through a mapped or subst drive or 8.3 name.
- Rerail now records a file another program writes in a worktree that was removed and added again at the same path as soon as Git lists that worktree again, while the repository has another linked worktree. It used to wait for some unrelated change in the repository when a walk of the worktrees ran while the folder was gone.
- With agent sessions in several worktrees of one repository, Rerail no longer runs Git again to list a worktree's changed files for a session that is still reading an earlier check of the worktrees, one that already listed them; each such repeat was one extra Git process per worktree, and its result went unused.

## 0.1.5 (2026-11-17)

0.1.5 makes Rerail lighter and steadier where it was strained: on Windows, in large repositories, and with many worktrees and sessions open at once. The daemon, the hooks and the `rerail` command use far less memory and start faster, sessions keep their events while the daemon is briefly busy, and Windows gets a long run of fixes. Set-up now matches rule packs to the linters a repository already runs, code rules read Java, and `rerail update` shows what it is doing. Before you update: features in internal testing, `rerail scan` and conversation rules included, are off until their variable is set ([Internal testing](docs/internal-testing.md)). On Windows, see Changed for a TLS key other accounts can read and for going back to an older Rerail.

### Added

- Code rules can read Java: a rule with `language: "java"` matches `.java` files by syntax. Name resolution, values, arguments, calls and format arguments are not read for Java yet; a rule or `transform` that uses one is kept and stays inactive until they are. `suppress`, `parse` and `languageOptions` are refused for Java.
- `rerail packs calibrate` reads a set-up repository's lint config again and updates the rule settings set-up gave, keeping any setting you made yourself; `--dry-run` shows the changes first. Settings set-up wrote before this release count as yours, so calibrate keeps them.
- Set-up runs Claude Code's Rerail hook once after connecting it, and reports the connection as failed when the hook does not run.
- `rerail status` says when hooks run but nothing is recorded, with the failing event and the cause, and names Claude Code hook scripts that are missing.
- `rerail update` ends by listing your installed rule packs that have a newer version for your Rerail, with the `rerail packs add` command that installs them, even when Rerail itself is current. It installs none. A pack is pinned to its version, so `rerail packs add <id>` without a version leaves it.
- `rerail update` and set-up's install name each step as it starts and show that a long one is still running. A step that runs long warns that npm may be stuck and what to check, and a hung npm is stopped.

### Changed

- The `rerail` command starts about three times faster in about half the memory: on a Windows laptop, `rerail version` takes about 0.4 s instead of 1.5 s, and `rerail status` and `rerail session` about 0.6 s instead of 1.7 s.
- Code rules take far less memory once compiled: the on-by-default rules of the JavaScript, TypeScript, Node.js, React and complexity packs together go from about 760 MiB to 150 MiB. The largest, the Node.js pack's `n-no-unsupported-features-node-builtins`, compiles in half the time.
- Each coding agent hook starts about twice as fast and uses about half the memory, peaking near 100 MB instead of 200 MB. Claude Code's status line, which runs every five seconds in each session, takes less CPU time and 16 MB less memory per run.
- An idle daemon no longer rereads each session's settings and audit queue four times a second, which took up to 1.5% of a CPU core per three open sessions on a Windows laptop; it rereads them only after the database changes.
- `rerail packs list`, the daemon's start and `rerail start` in a set-up checkout no longer compile every rule of every pack each time they run, only those of a pack that changed. With the Node, TypeScript, JavaScript, Python and complexity packs, `rerail packs list` takes 2 s instead of 16 s.
- Each line Rerail's daemon writes to `daemon.log` now starts with the UTC time it was written. A crash report from Node or the engine is left untimed, between timed lines.
- Every internal-testing feature is now off until its variable is set: `rerail scan` refuses, and conversation rules, command rules included, are not checked and show as Not running. `RERAIL_EXPERIMENTAL=1` turns them all on, `RERAIL_EXPERIMENTAL_<FEATURE>=1` one, set for the process that runs it; a running daemon must be restarted with it. [Internal testing](docs/internal-testing.md) lists them; a CI `rerail scan` needs `RERAIL_EXPERIMENTAL_HEADLESS_SCAN=1`.
- A coding agent's hook that finds no daemon running now starts one for the next event, so after `rerail daemon stop` the next tool call in a started checkout starts it again. Before, only a session's start did. With `RERAIL_AUTOSTART=0` it starts none, and a session that starts while no daemon runs is told so.
- The daemon closes a session that sends nothing for 30 minutes, or 24 hours while it is still owed a check, steer or finding. Its next event opens it again, and its first tool call waits up to 20 seconds for its rules to open, so that edit is still steered at its own result.
- What a scan or the first repository audit found no longer shows as session violations in the dashboard: no violation card, no logged or steered count. On update this applies to scans already recorded, the whole-repository scan 0.1.0 ran in every checkout included, except a first repository audit that a later scan or retry replaced. Their findings stay at `/api/audits?origin=scan`.
- Set-up now makes rule packs run the same rules as the repository's own linters, turning rules on as well as off. Beside ESLint, oxlint and Ruff it reads Biome, Bandit, Clippy, PHPStan, Psalm, PHP_CodeSniffer and SQLFluff configs, as data, never run. Where it cannot tell what a linter runs, the pack's values stand.
- Set-up's advice for upgrading a Node installed with fnm is now `fnm use --install-if-missing 24`, one command every shell runs, and with nvm-windows it adds `nvm use 24` after `nvm install 24`.
- Set-up explains rule packs in plain words: ready-made rules, mostly the ones linters use, suggested from what a repo is built with rather than from how its code is written. The sessions question says Rerail checks the coding agent's work, not you, and how to stop it.
- On Windows, Rerail supports Claude Code only with Git Bash, from Git for Windows. Without it Claude Code uses PowerShell, where Rerail's status line, `/rerail` commands and set-up's answers fail, as they did in 0.1.4; hooks still record and steer.
- On Windows, where `node` on PATH is not the Node that ran set-up, Claude Code's hooks start that Node through cmd.exe: one Node per event instead of two. Run `rerail install --remove` before going back to an older Rerail: older versions run each hook twice beside these entries, and their removal leaves them, which then fail on every event.
- On Windows, the content cache moves from `~/.cache/rerail` to `%USERPROFILE%\AppData\Local\rerail`, out of a roaming profile's reach. The copy an earlier release left in `~/.cache/rerail` stays until `rerail install --remove` deletes it.
- A daemon whose `--tls-key` other accounts can read (on Windows any account besides you, SYSTEM and Administrators, as under `C:\certs`) now serves this computer alone, over http on loopback. Before, Windows served https with it as asked, and macOS and Linux refused to start. `rerail daemon start` exits 1 if it asked for `--allow-remote` or `--public-host`.

### Fixed

- Rerail's database no longer grows by a copy of which rules ran with each audited edit, about 220 KB with 767 rules on: audits now share one copy per rule set. Audits already recorded move to it a week after the last audit an older Rerail recorded, and `rerail scrub` gives the freed space back.
- `RERAIL_AUTOSTART=false` now keeps coding agent hooks and `rerail setup` from starting the daemon, as `RERAIL_AUTOSTART=0` does. Before, only the background start when a session starts read `false`.
- With `BROWSER=none` set, `rerail manage`, `rerail session --open`, `rerail daemon start --open` and OMP's and Pi's `/rerail-manage` no longer open a browser or an Orca tab: each says no browser opened and gives the link to open yourself, as set-up already did. Outside a terminal, `rerail daemon start --open` says to run `rerail manage` instead.
- Claude Code's assistant text is recorded in a session's events as it streams. Each of those hooks failed with "Claude hook omitted index", because Claude Code sends a reply's `index` as a number and Rerail took only text, so only a turn's final message was kept.
- A hook no longer drops its event when the daemon is busy for a few seconds: it waits up to 12 seconds for the daemon to answer.
- When a running daemon takes more than 2 seconds to answer, the Claude Code status line, the OMP and Pi footer and `/rerail` now say it is not answering. Before, they said Rerail was not running and to start the daemon, which cannot help while it runs.
- With many worktrees, the daemon rereads another worktree when the system reports that something there may have changed, or every 10 minutes, not on each walk. Writes through hard links, memory maps, or a file another Windows program holds open can be recorded up to 10 minutes late.
- A running daemon whose `daemon.json` was removed writes it back within a second, and `rerail daemon start` and `rerail daemon stop` wait for it. Before, they started a second daemon that refused to run, or found none to stop.
- In a repository with many worktrees, the daemon walks the other worktrees once for all the repository's sessions, not once per session, and keeps one copy of what it read, with no text of files unchanged since the session started. Each session in another worktree now adds about half the memory it did.
- The daemon no longer runs out of memory on a large repository. It gives back a checkout's file records and compiled rules 15 minutes after its last session ends or is freed as quiet, shares one record per unchanged file among sessions, and restarts before its heap runs out.
- `rerail daemon stop` no longer waits 10 seconds and then kills the daemon with no clean-up when a coding agent hook's request stopped arriving partway. The daemon cuts such a request off after a second or two, and still answers each event it had taken in that ends within those 10 seconds.
- A worktree made while a session is open, in a folder that session had already written or walked, is now checked by the worktree's own rules. Before, Rerail skipped edits there or judged them by the checkout around it.
- When `git worktree remove` removes a worktree while Rerail is walking it, Rerail no longer records each of its files as deleted.
- With hundreds of worktrees, hooks no longer keep the daemon busy asking for the dashboard link on every event, each answer working out every worktree's state. Only a steer or a session start asks now.
- `rerail install --remove --delete-data` now deletes everything Rerail wrote in its home, then the home, instead of keeping your settings, logs and records. What it leaves, such as agent config backups, is named with the command that deletes it. `/rerail-uninstall` offers this full deletion beside removing with a backup.
- A file Git checks out with CRLF line breaks, under a `text` or `eol=crlf` attribute or `core.autocrlf`, now counts as Git's, so no rule steers a session on a file it never touched.
- When Git takes too long to list the files changed before a session, Rerail now asks again in the background, and a shell edit made after Git answers is steered only on the lines the agent changed. On a busy computer, Rerail no longer ends a Git command that already finished as if it hung.
- A session whose subagents or parallel tool calls run at once no longer loses their events to hooks waiting on each other: a hook lets go of the session's lock while the daemon checks its event, and on Windows waits through a lock file another hook is deleting instead of failing.
- A rule pack made for a newer Rerail is left out saying so (`it needs a newer Rerail … than this one`), not with the schema's refusal of what this Rerail could not read. Set-up keeps offering the version you have installed when the newest does not load.
- A coding agent's tool call that never got its result, such as an edit you refused in Claude Code or one whose result was lost while the daemon restarted, no longer leaves its file unchecked: what the call wrote is checked when the agent stops, and so is any later command that writes the file.
- `/rerail-create`'s guidance names all nine languages a syntax rule can target. It left out Rust, SQL and Vue, which code rules have read since before this release.
- `rerail rules evidence` now counts a session that started before its window but was still active in it, with the prompts, corrections, commands and steers from the window. Before, `--days 1` left out a session that had run since the day before, however much it did that day.
- Set-up run by a coding agent (`/rerail-start`, `rerail setup --relay` or `--json`) no longer opens a browser window; its summary shows the dashboard link instead. Set-up in a terminal still opens the dashboard.
- Installing Rerail again from the terminal or coding agent session that removed it now puts `~/.rerail/bin` back on `PATH`. Before, set-up skipped it because that shell's `PATH` still had the folder, so new terminals could not find `rerail`.
- Set-up, `rerail update` and `rerail packs add` work when your npm configuration sets `allow-scripts`, which npm 11 refuses for the installs Rerail makes for itself.
- `rerail support-bundle` no longer slows down as Rerail records more checkouts: with nearly 900 recorded, it takes under a second instead of over half a minute. It also gives a busy daemon 10 more seconds to answer, and says Rerail runs from its managed install only when it does.
- JavaScript and TypeScript files whose template holds a `\x` or `\u` with no hex digits after it, as ``String.raw`C:\x\users` `` does for a Windows path, now parse. Rules that read names reported "file has syntax errors" for such a file and skipped it whole.
- Just after a process holding one of Rerail's locks was killed, two set-ups, or a set-up and `rerail packs add`, no longer change the rule packs together, and sessions starting together no longer launch a second daemon that fails. On Windows, a process taking a lock as another lets go no longer fails with "EPERM: operation not permitted".
- `rerail install --remove` no longer keeps the shared content cache because some other program runs under the process number of a daemon that ended without its clean-up. On Windows that can still happen while another Rerail home's daemon runs.
- `rerail update` no longer says another update is already running after one was stopped or crashed: for up to 15 minutes after Ctrl-C, or until `update.lock` was deleted by hand when one stopped as it started. Two updates at once no longer fail with "Unexpected end of JSON input" or "EEXIST"; the second says another update is already running.
- When `rerail update` or set-up fails to install a version and then cannot remove the folder it installed into, it now says why the install failed first, then names the folder it left.
- A session's first command in a large checkout waits less while Rerail walks its files: a stopped or not-set-up checkout skips what Git ignores, as a set-up one does, and a walk looks up each folder's checkout once. On Windows, a walk in an 84,000-file checkout takes half a second, not 2 to 28 seconds.
- On Windows, a session's end and `rerail daemon stop` wait for every Git process Rerail started in your checkout to exit, so removing or renaming the folder right after, as `git worktree remove` does, no longer fails because the folder is in use.
- On Windows, Rerail no longer opens a terminal window every few seconds that takes focus: Git, Node and npm, which Rerail starts in the background, now run without a window.
- On Windows, Rerail records Cursor sessions: set-up registers Cursor's hooks in a form PowerShell runs, a workspace Cursor sends in any path form is found, and the Cursor CLI's file tools are kept out of Rerail's data.
- On Windows, set-up, `rerail update` and `rerail install --remove` no longer fail at once, or wait minutes, when a virus scan or another program holds open a file in a folder they remove. They retry for about 6 s, then leave a temporary folder for the system to clear, or name the file held open.
- On Windows, when another program holds open a file Rerail is replacing for longer than Rerail waits, Rerail no longer leaves a `.tmp` file beside it, and the error says another program held the file.
- On Windows, a hook keeps its event and its answer when a virus scan briefly holds its session's lock file, and a lock left by a hook that ended no longer holds up the session's next hooks for 30 seconds when Windows gives its process number to another program.
- On Windows, and in a checkout at `/workspace`, rules that resolve imports, such as the node pack's `n-no-missing-import`, now read the files and installed packages on disk; on Windows they also take an import or a tsconfig `extends` or `paths` entry written as an absolute path (`C:\repo\lib\a.js`). Before, they reported these imports, and installed packages, as missing.
- On Windows, rules run in sessions VS Code opens with a `c:\` path, Codex and Cursor get commands PowerShell runs, set-up's answers included (through the new `rerail setup --powershell`), and `rerail daemon stop` lets the daemon finish its work. On any system, Claude Code's plugin hooks work under a folder with a space in its path.
- On Windows, Rerail's MCP tools find the folder an agent works in when its path is spelt with 8.3 short names (`C:\Users\JOHNSM~1\...`), as a temp folder often is, instead of acting on the checkout's top folder.

### Security

- The daemon's HTTP server, `@hono/node-server`, moves from 2.1.5 to 2.1.8, which closes GHSA-jpvv-r467-5p4w: a backslash in a request's path was read as a path separator, which could get a request past path rules at a reverse proxy in front of the daemon.
- On Windows, Rerail starts every program by its full path, so a program of the same name committed to a repository never runs in its place; the folders it makes outside your profile, where Windows ignores file modes, are private to you; and it no longer follows a link planted where it reads or writes its files (`rerail scrub` included).

## 0.1.4 (2026-11-12)

0.1.4 stops steering an agent for changes it did not make: a file changed by another session, your editor or a background process no longer counts as its edit. A steer found as a turn ends now reaches Claude Code then, not at your next prompt. The dashboard shows each violation under the tool call it followed, and set-up works on Linux images with no compiler. Before you update: Claude Code 2.1.196 or newer is required.

### Added

- `rerail rules show <id>` prints a rule as a draft, and `rerail rules add` stores an edited pack rule as your copy, which turns the original off once approved. Changing where a rule applies, a Rerail pack's rule included, takes a few steps from any coding agent: `/rerail-create` changes only its scope, checks a few paths and shows the change.

### Changed

- Claude Code 2.1.196 or newer is required. Older versions do not tell hooks which prompt they belong to, so Rerail recorded none of their prompts or turn ends and steered nothing as a turn ended.
- Code rules: a file-level gate written once as a shared utility (for example `inside module` holding an import check) now skips a file that fails it as quickly as the same gate written in every clause.
- When no rule pack fits a repository, set-up and `rerail packs recommend` now say why: the files scanned, counted by ending, the folders not scanned, the packs whose excludes left out every file they look for, and what each pack looks for.

### Fixed

- Rerail steers a session only on files changed while one of its tool calls ran, or during its turn in Codex, whose `apply_patch` runs no hook. A file another session, your editor or a background process changed counted as an edit in every session there, so an agent that only read code was told about code it never wrote.
- In the dashboard's Claude Code sessions, a subagent's report and the reminders Claude Code adds to a prompt (`<task-notification>`, `<agent-message>`, `<system-reminder>`) no longer show as what you said, and no longer become the session's title.
- In History by session, a violation's card now sits under the tool call its audit followed, and the findings of one audit sit together under that call, instead of under the first call that mentioned the file or in a block at the end of the timeline.
- The dashboard now shows a violation that an audit in Log mode recorded as "Logged", and steered counts leave it out, even when its rule is on Steer: that audit never told the coding agent. Violations already recorded are corrected when you update.
- Rerail steers an agent for its shell edit of a file a merge or rebase left conflicted, even when the file still holds its side of the conflict, and no longer counts the files that merged cleanly beside a modify/delete conflict as the agent's edits.
- Python rules no longer read a line that opens with `[` after an unpacking assignment, such as `a, b = c, d()`, as part of that assignment. `ruff-f823-undefined-local` reported a variable read on that line as read before the assignment bound it.
- When Stop hooks keep a Claude Code or Codex turn going, Rerail now records the turn ends that follow and checks them against conversation rules, counting those that end on the same final message once. Before, it recorded none of these turn ends after the first one in Claude Code, and none after the second in Codex.
- `rerail rules test` counts a draft's matches only where `rules add` would run the rule: for a rule of yours, the draft's `folder` and where it is added; for your copy of a pack's rule, where the original is. It counted the whole repository before. `--json` lists the folders (`repository.folders`), and why `rules add` would refuse the draft (`refusal`).
- On macOS and Linux, a set-up question in the terminal waits for an answer given once it is on screen. Enter pressed while set-up was busy, such as during the download or the scan, no longer answers the next question with its first answer, which allowed session access, scanned the repository or started Rerail without asking.
- `npx @neralabs/rerail setup` no longer compiles `better-sqlite3` from source, so it works on a Linux image with no compiler, such as `node:24-slim`, where it failed with `not found: make`. It uses the prebuilt binary `better-sqlite3` ships, as `rerail update` already did.
- A shell edit to a file that already had unstaged changes when the session started, or was new and not ignored by Git, is now measured from the text the session first saw, so the agent is steered only on the lines it changed, not on every finding in the file.
- A steer found as a turn ends reaches the agent when you see its line, and counts then. Claude Code gets it as the turn ends and carries on to act on it, not at your next prompt's first tool call; in Codex the line waits for the steer.

## 0.1.3 (2026-11-06)

0.1.3 audits your agent's edits in every worktree of a started repository, not only the one its session started in, and stops counting files it restored from another branch as its own work. While a repository follows `.gitignore`, edits of files Git ignores, and changes that make Git ignore more, are recorded on the session as unchecked. The daemon starts again after a crash left its socket behind, the Claude Code, OMP and Pi footer is gone where Rerail is stopped, and code rules whose `define` shares utilities compile faster and in less memory. Before you update: if your own code imports `createPiConversationRulesExtension`, import it from `@neralabs/rerail/pi`; Pi itself needs no change.

### Added

- While a repository follows `.gitignore`, a tool edit of a file Git ignores is recorded on the session as unchecked, with the ignore file, line and pattern. So is a change that makes Git's ignore rules ignore more, in a `.gitignore` or in `.git/info/exclude`, which no diff shows. The dashboard timeline counts both.

### Changed

- Code rules whose `define` shares utilities with many queries compile faster and in less memory, and report the same. A utility's `all` item that reads a capture an earlier item binds through another utility is no longer refused as reading it before it is bound.
- `createPiConversationRulesExtension` is now imported from `@neralabs/rerail/pi`, not `@neralabs/rerail`, so the main entry no longer needs `typebox`, which Pi supplies. `typebox` is an optional peer dependency. Pi itself loads Rerail's extension as before.

### Fixed

- `rerail daemon start` no longer fails with `EADDRINUSE` after a daemon was killed (`kill -9`, a crash): the engine socket it left behind is removed when no process answers on it, and the start goes on. When a running daemon does answer there, the error says so instead.
- In the dashboard's History by session, a window 901 to 1180px wide no longer squeezes the transcript into a sliver that splits every word: the session list folds into the Session picker, as in a narrower window, and messages wrap between words, breaking only a token too long for its line, such as a file path.
- The Claude Code, OMP and Pi footer is gone where Rerail is stopped, or was never started: a new session there no longer shows `R E R A I L ○ not on here`. `/rerail` and `rerail status` still say Rerail is not on here, and how to start it.
- At session start, including after `/clear`, the footer says `R E R A I L ● starting` until Rerail has recorded the new session, rather than `session unavailable`, which now means only that the session could not be read.
- An agent's edits in a worktree of a started repository are audited and show on the repository's dashboard, whichever folder its session started in. The agent is steered on its file-tool edits and on shell writes in its own folder; a shell write in another worktree is recorded but steers no session. A worktree stopped on its own stays stopped.
- In Pi, a steer sent as its own message opens with a line saying it is an automated note from Rerail, not from you, and advice rather than a new task, so the agent fixes it and goes back to your request instead of treating it as new instructions.
- Pi no longer warns at start-up that Rerail's extension package declares `typebox` in `dependencies`. Rerail now uses the copy Pi provides.
- Rerail no longer steers an agent for files it restored from another branch. `git show origin/main:path > path`, `git checkout main -- path` or `git restore --source main path` counted as the agent writing every line that differed from the checked-out commit, so restoring files to `main` drew findings on code `main` already had.

## 0.1.2 (2026-11-04)

0.1.2 stops counting what Git writes as your agent's work: after a pull, rebase or branch switch, an agent no longer gets findings for code it never touched. It also keeps Rerail's Git calls from fetching from the remote in a partial clone, and corrects what set-up and `rerail install --remove` tell you. Before you update: if you set `RERAIL_STORAGE_ROOT` or `RERAIL_MODEL_PATH`, check the values, since Rerail now reads them everywhere and resolves a relative one against the session's workspace.

### Changed

- `RERAIL_STORAGE_ROOT` and `RERAIL_MODEL_PATH` mean the same everywhere: a relative value resolves against the session's workspace, an empty one counts as unset, and the daemon and Pi through it now read them too. Only the default storage root, `<workspace>/.rerail/sessions`, gets its `.gitignore`; a custom root inside another `.rerail` folder is left alone.

### Fixed

- In a partial clone (`git clone --filter=blob:none`), Rerail's Git calls no longer fetch missing objects from the remote, with Git 2.45 or a 2024-04-19 security release (2.39.4 to 2.44.1): every Git process sets `GIT_NO_LAZY_FETCH=1`, and a git-diff audit lists a renamed file under its new path. The Claude Code set-up check runs Git the same way.
- Rerail no longer steers or records a session for files Git rewrote. A checkout, pull, merge, rebase, reset or new worktree counted as an edit of every file it changed, in every session open in that checkout, so an agent that wrote nothing got findings for code it never touched.
- `rerail` usage now names the version you are running as the release that leaves out features in internal testing, rather than always 0.1.0, and `/rerail-create` says the latest release.
- Set-up's "Not now" screen writes the start command as each coding agent types it: `$rerail-start` where Codex is the only one, and an "In Codex, type $rerail-start." line beside `/rerail-start` where Codex is one of several. The confirm question's "Adds /rerail commands" line follows the same rule.
- `rerail install --remove` counts the daemon's `access-token` as Rerail's own: a Rerail home holding it and nothing of yours is again offered for deletion as a whole, and a shared home lists `access-token` among Rerail's files instead of calling it a file that is not Rerail's.

## 0.1.1 (2026-11-04)

0.1.1 locks the daemon to you, keeps each coding agent's Rerail tools inside its own repository, and loads rules from a checkout's own folder and from third parties' packs, in Log until you approve them. Before you update: open the dashboard with `rerail manage`, since old bookmarks stop working; have scripts that call the daemon send `x-rerail-access`; and give a daemon reachable from other machines a TLS certificate or `--insecure-http`.

### Added

- `/rerail-create` also writes architecture rules: where code belongs and which way dependencies run.
- Code rules gain a `file` query, for files that should not exist, and `importTarget`, for what a JavaScript or TypeScript import points at ([DSL reference](docs/code-rule-dsl-reference.html#importTarget)).
- `rerail install --remove --delete-data` also deletes Rerail's data; add `--dry-run` to list it first.
- The docs are a website, [neralabs.github.io/rerail](https://neralabs.github.io/rerail/), with architecture rule examples from real reviews and a readable DSL reference. Every page is also served as Markdown, with `llms.txt`, for coding agents.
- `rerail support-bundle` writes one diagnostics file to attach to an issue, with no prompts, code or rule text, and `/rerail-bug-report` walks you through it ([support bundles](docs/privacy.md#support-bundles)).
- Third parties' rule packs load with `rerail packs add`, from npm (`rerail-pack-<id>`) or a folder, marked as not reviewed by Rerail ([third parties' packs](docs/rule-packs.md#third-parties-packs)).
- Rule documents in a checkout's `.rerail/rules/` run in that checkout without being installed ([a worktree's own rules](docs/rule-packs.md#a-worktrees-own-rules)).

### Changed

- Rules Rerail did not publish run in Log until you approve them with `rerail rules approve` or the dashboard, and again after each change. Library rules you already have stay approved ([approval](docs/rule-scoping.md#approval)).
- The dashboard's copy is shorter, its top bar and toasts say what to do next, and its tiles open History filtered to them.
- Rerail no longer scans the whole repository when it first sees a checkout, so violations the code already held no longer fill a fresh dashboard.
- Rerail runs the Git on your `PATH`, skipping entries inside the repository or `node_modules`.
- Rerail and its rule packs are public on npm, so installing them needs no npm account.
- Rules with a `regex` read every text file in their scope, `Justfile`, `LICENSE` and lock files included.

### Removed

- `rerail update rollback` is removed. `rerail update` still saves `rerail.sqlite.pre-update`; to go back, stop Rerail and copy it over `rerail.sqlite` ([database compatibility](docs/how-setup-works.md#database-compatibility)).

### Fixed

- JavaScript, TypeScript and Python rules match ESLint, typescript-eslint and Ruff in more cases, and a `rerail-ignore` before a SQL or Rust block covers the whole block.
- `rerail status` and the dashboard report a broken bundled model instead of a healthy daemon.
- A panic in the native engine fails the check that hit it instead of stopping the daemon.
- Installing Rerail from Pi's package gallery no longer loads it twice.
- `rerail rules test` no longer stops on large repositories, and `--json` lists every match.

### Security

- Every request to the daemon needs its access capability, so other users and sandboxed processes on your machine get nothing. Open the dashboard with `rerail manage`, and have scripts send `x-rerail-access` from `daemon.json` ([troubleshooting](docs/troubleshooting.md#the-dashboard-asks-to-connect-this-browser)).
- A coding agent's Rerail tools reach only its own repository, and the transcripts they read leave out tool output and secret-like paths.
- A daemon reachable from other machines needs `--tls-cert` and `--tls-key`, or `--insecure-http` to stay on plain HTTP.
- The daemon limits request size and time, Rerail's files and sockets are private to you, more file names count as secret-like and stay out of `rerail rules test` and stored transcripts, and steers drop control and invisible characters.
- Rerail redacts the secrets it recognizes before writing anything to disk, and `rerail scrub` cleans what earlier versions stored.
- Set-up keeps Claude Code and the Cursor CLI out of Rerail's data, and `rerail status` says what each coding agent can reach ([details](docs/installation.md#what-a-coding-agent-can-reach)).
- `rerail update` checks npm signatures and provenance, ignores a repository's `.npmrc`, runs no install scripts, and installs the dependency versions Rerail was tested with.

## 0.1.0 (2026-10-27)

First release of Rerail, licensed under Apache-2.0. Rerail keeps coding agents on your rules, with checks that live outside the agent: it audits what Claude Code, Codex, Cursor, OMP or Pi writes, steers the agent in the same session, and shows every session, rule and violation in a dashboard.

To start, run this in a repository:

```bash
npx @neralabs/rerail setup
```

### Rules

- Code rules check what an agent writes in Python, JavaScript, TypeScript, PHP, Blade, SQL, Rust and Vue. A native engine runs them on your computer.
- Each rule either logs a violation or steers the agent to fix it. Turn a rule or pack on or off, or change its mode, for a repository, a checkout or a folder.
- An edit hears only about the lines it changed, not problems already in the file.
- A file or rule Rerail could not fully check is reported as not checked, never as passing.
- Comments that silence a linter also silence the rules ported from it, and `rerail-ignore` silences any rule by its id.

### Rule packs

- Rules come in packs, each its own npm package. Set-up recommends the ones that fit your repository, says why, and installs nothing until you answer.
- Packs with rules in this release: complexity, JavaScript, TypeScript, Next.js, Python, PHP, Blade, SQL, Rust and Vue.
- Set-up reads your ESLint, Oxlint and Ruff configs without running them, and offers to start the rules they turn off as off.
- Manage packs with `rerail packs list`, `add`, `remove` and `recommend`.

### Your own rules

- `/rerail-create` writes a rule from your own words: the agent drafts it, tests it on your repository, reads it back, and adds it once you confirm. With no words, it suggests rules from your sessions.
- `/rerail-show-me` shows Rerail catching a problem in your own repository in under a minute, then cleans up.
- Rules belong to the repository, so every clone and worktree shares them. Add one for the whole repository or a single folder.
- Move rules between computers with `rerail rules export` and `rerail rules import`.

### Coding agents

- Every agent gets the same commands: `/rerail`, `/rerail-manage`, `/rerail-create`, `/rerail-show-me`, `/rerail-start`, `/rerail-stop`, `/rerail-update`, `/rerail-uninstall` and `/rerail-help`. Codex writes them as `$rerail`.
- Rerail is off in every repository until you start it there.
- A steer is one line and a link for you, and a block for the agent, which may decline it by telling you why.
- Claude Code, OMP and Pi show a status line with how many rules are on and how often Rerail steered.
- A stopped daemon never stalls a tool call, and a busy one holds it for 25 seconds at most.

### Dashboard

- See rule packs, sessions and violations, with history by rule and by session. Open it with `rerail manage`.
- Files Git ignores are not checked, unless you turn off Follow .gitignore for the repository.
- The daemon listens on this computer only unless you pass `--allow-remote`.
- The daemon also serves an HTTP API and MCP tools.

### Install and update

- Needs Node 24 or newer and Git. Runs on macOS, Linux (glibc 2.28 or newer) and Windows, on arm64 and x64.
- Set-up asks before it reads your coding agent sessions, and again before it reads a repository.
- Updates happen only when you ask: `rerail update` backs up the database first, and `rerail update rollback` goes back.
- `rerail install --remove`, or `/rerail-uninstall`, takes Rerail off the computer and keeps your database in a dated backup.

### For tool builders

- `@neralabs/rerail/rules` validates a code rule as Rerail's own writes do, and `@neralabs/rerail/schemas` exports the rule schemas.

### Upgrading from a preview

- Core no longer ships the complexity pack. If a repository uses it, run `rerail packs add complexity`.
- `/rerail-ui` is now `/rerail-manage`, `rerail ui` is `rerail manage`, and `/rerail-rage-quit` is now `/rerail-uninstall`.
- Rules come only from the repository's configuration: Rerail no longer reads conversation rule files, and `rerail install` no longer takes `--project`.
- On Windows, Codex asks you to trust its hook once more with `/hooks`.

[Every detail of this release](https://github.com/neralabs/rerail/blob/v0.1.0/CHANGELOG.md#010-2026-10-27) is in the changelog at its tag.
