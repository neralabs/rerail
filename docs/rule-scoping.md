# Rule scoping

Rerail keeps rule configuration and execution history in one per-user SQLite database: `$RERAIL_HOME/rerail.sqlite`, or `~/.rerail/rerail.sqlite` when `RERAIL_HOME` is unset.

- A **repository** owns its rule configuration.
- Each **checkout** of it decides whether Rerail is on there, and may change rules for itself.
- Sessions, events, work links and audits belong to the repository of the checkout that recorded them.

## Repositories and checkouts

A repository is keyed by its remote address; each working copy of it is a checkout.

- **Repository**: keyed by its `origin` remote, or its only remote, as `remote:<host>/<path>`. A clone without a remote is keyed `clone:<clone id>`.
- **Alias**: another key that resolves to a repository, such as a rename, an ssh host alias or a mirror.
- **Checkout**: one working copy, either a clone's main checkout or a linked worktree.

Two clones of one remote are one repository and share its configuration. A fork has its own remote, so it is its own repository.

<details>
<summary>How keys and checkouts are assigned</summary>

The remote address is normalised: lower-case, without scheme, user, port, trailing `/` or `.git`. The https, ssh and scp forms of one address give one key.

The clone id lives in `rerail-repository-id` in Git's common directory, or `.rerail/repository-id` for a folder outside Git.
Rerail refuses that file when it is empty, holds anything but one id, holds an id Rerail made cut short, is no regular
file (a folder, a link) or cannot be read. `rerail status` and the dashboard then name the file and why; the checkout
recorded at its path stays the clone's, so its rules go on being checked in the sessions open there, while a session
started there and `rerail start` fail with the same words and record nothing, until the file holds the clone's
id again. Status and the dashboard also give the id the checkout was recorded with; that id, put back in the file, heals
it. A clone with no id file yet gets one when it is first recorded.

A person links an alias with `repository_link`. An address that already belongs to another set-up repository is refused.

A checkout is recorded once, under its physical (symlink-resolved) Git top level, and joins the first of:

1. the repository of another recorded checkout of the same clone;
2. the repository its remote names, by key or alias;
3. a new repository.

When a checkout of a clone-keyed repository later has a remote, the remote's repository adopts it once you record it
(below):

- **Not set up:** the two merge, and the old key becomes an alias.
- **Set up:** only the checkouts move.

Who records a checkout matters, because a folder's remote and clone id file are anyone's in it to change:

- **You** (`rerail start`, set-up, in a terminal of your own) record it as above, and accept it. Only your recording
  makes a repository keyed by a remote, or joins one by its remote. A path recorded for another clone (a re-clone at
  the same path, or a clone id file removed or replaced) is recorded again as the new clone, and a clone-keyed
  checkout moves to the repository its new remote names. When your recording joins a repository by its remote, the
  checkouts of other clones there that only a coding agent's session recorded lose their acceptance, until you accept
  them too.
- **A coding agent's session start**, and any Rerail command run inside a coding agent's session (`/rerail-start`
  included; the CLI tells by the variable the agent's host sets, below), records it as above too, but makes a new
  repository keyed by the clone id (`clone:<id>`), never by the remote; never records a path again for another clone
  (it fails, naming `rerail start`); and adopts no remote for a clone-keyed checkout. A checkout it files under a
  repository Rerail already knew, by its remote alone or by a clone id no accepted checkout's Git lists it under, is
  not accepted. A new repository, or a worktree an accepted checkout lists, is accepted at once.

A database a Rerail older than this one shares gets the checkouts that older Rerail records not accepted; run
`rerail start` there with this one, or update every Rerail that uses the database.

A checkout not accepted counts as unrecorded: none of that repository's rules run there (a checkout around it judges
its files with its own), its sessions are filed under no repository, a coding agent's MCP tools there reach no
repository, and a Rerail command from a coding agent's session that would start, stop, set up or add rules there is
refused. The session-start note and `rerail status` say so, naming no repository. You accept it by running
`rerail start` there in a terminal of your own, or with `checkouts_accept`.

A checkout Git no longer lists as a checkout of its clone is forgotten with its own settings, as after
`git worktree remove`, `git worktree prune` or `git worktree move`: the daemon looks when it starts and every hour
after, and asks Git in a checkout of the same clone that is on disk. A checkout Git can't answer for stays, with its
start state and settings, so it has them when it comes back: a clone's own checkout (a submodule's too) while its `.git`
entry is there, a folder outside Git, a folder renamed away, one on a drive that is not mounted or a share that does not
answer, and a clone with no checkout on disk. A gone folder counts as on a drive that is not mounted when nothing above
it is there, or when the nearest folder above it still there is one drives mount in (`/Volumes` on macOS, `/mnt` and
`/media` on Linux) or is empty and inside neither a checkout Rerail recorded nor a checkout of the same clone. A
checkout's folder that is there without its `.git` counts the same way, as a drive mounted at the folder itself leaves
it empty. While one checkout of a clone may be off disk that way, or its `.git` can't be read, every checkout of the
clone stays: it may be a copy of the clone, whose worktrees Git lists there and not in the clone. Git keeps a worktree
whose folder is gone listed until it prunes it, and so does Rerail. The checkout Git is asked in stays, so sessions
recorded under the clone's id stay in its history. While a share has not answered a look, the daemon looks at nothing
until it does.

</details>

## Start and stop

Rerail is off until it is started, per checkout or for a whole repository.

A checkout uses its own start value, else that of the nearest recorded checkout of the same repository that contains it and has one, else the repository's.

| State | What happens |
|---|---|
| **started** | Rules run. |
| **stopped** | Nothing is recorded, evaluated or delivered. Hooks start no daemon, but ask a running one whether Rerail is on, waiting up to 2 s while it is busy (4 s on Windows). |
| **not-set-up** | Started, but the repository has no configuration yet: sessions are recorded, no rule runs. |

- `/rerail-start` and `/rerail-stop` (or `rerail start` and `rerail stop`) act on this checkout and its nested checkouts, which follow it again.
- `rerail start --repository` and `rerail stop --repository` act on every checkout of the repository, clearing their own values.

Stopping keeps rules and history.

## Set-up

Set-up gives a repository its first configuration, normally the rule packs recommended for its code.

A repository is **Not set up** until its first configuration. Starting Rerail there runs set-up. It asks before reading the repository, recommends rule packs with a reason for each, and asks you to confirm:

- **Start** installs the recommended packs ([Installing packs](rule-packs.md#installing-packs)), attaches each at the folder the recommendation names, and starts the repository.
- **Not now** (`--answer not-now`) installs, connects and turns on nothing.
- **Skip, I'll pick packs** (`--answer pick-myself`) reads no code and lets you pick packs yourself.
- **None for now** (`--packs none`) sets the repository up with no packs.

<details>
<summary>Where packs go, and other cases</summary>

- **Start** puts a language or framework pack at the folder holding everything that matched it (`web` when only `web/` has TypeScript). A repository pack covers the whole repository.
- **Skip, I'll pick packs** is offered at the question before the confirm. It lists every rule pack set-up fetched, installs the ones you pick and attaches each for the whole repository.
- An earlier version of set-up may have offered the dashboard's review. If nothing was changed there, set-up goes straight to the confirm question.
- A repository set up any way (the dashboard, `rerail rules add`, `/rerail-create`, a coding agent adding rules or packs, `rerail rules import`) is set up. Starting it starts what is attached, asking nothing.
- Set-up run again in a set-up repository never asks again: it shows the summary, or says Rerail is stopped there.
- Set-up never adds the custom rules kept on this computer; you add them yourself.

</details>

A set-up repository runs only what is attached to it, plus each checkout's own rule documents in `.rerail/rules/` ([a repository's own rules](rule-packs.md#a-repositorys-own-rules)). Installed packs' rules run only in repositories that add them; no other rule file in the working tree is read.

### The repository's own lint config

So Rerail runs the rules a repository's own linters run, and no others, set-up reads the lint config at the repository root. The added packs' rules get matching settings, owned by the repository: the same rules on, the same rules off.

It reads ESLint, oxlint, Biome, Ruff, Bandit, Clippy, PHPStan, Psalm, PHP_CodeSniffer and SQLFluff configs as data and never runs them. A linter the repository has no config for changes nothing: its ports keep the pack's values.

<details>
<summary>What is read, per linter</summary>

| Linter | Read | Not read |
|---|---|---|
| ESLint | The config ESLint would use: the first flat config (`eslint.config.{js,mjs,cjs,ts,mts,cts}`) when it is data throughout, parsed and never run; else `.eslintrc.json`, or `.eslintrc` when JSON; else `package.json`'s `eslintConfig`. JSON may have comments and trailing commas. Its own `rules`, its `overrides`' `rules`, and the shared configs of @eslint/js, typescript-eslint, eslint-plugin-react, react-hooks, unicorn, n, Next.js, vue and @vitest/eslint-plugin at the packs' versions, by import and member path (`js.configs.recommended`), by `extends` name (`plugin:react/recommended`), or by a string `extends` through the flat config's `plugins` (`"js/recommended"`). A rule under any namespace `plugins` binds its plugin to (`ts/no-explicit-any`). `globalIgnores([...])`, read as ignores alone. A `files` glob matched as ESLint matches it (a leading `./` dropped) when it uses only names, `*`, `?`, `**` and `{a,b}`. | A flat config that runs code (a function, a statement that changes something, a namespace, a loop). A flat-config value that needs code run (a call's result, an imported variable). Any other shared config (`airbnb`). `.eslintrc.{js,cjs,yaml,yml}`. An override's `extends` and nested `overrides`. A shared config's rule options. A `files` glob with a character class, an extglob, an escape or a negation (the entry is for some files, so the pack's value stands). A folder holding its own ESLint config: the pack's values stand there. |
| oxlint | The config oxlint takes in each folder, `.oxlintrc.json` or `.oxlintrc.jsonc` (JSONC in either); the nearest one decides each file alone, as oxlint 1.88.0's nested configs do. From it: `rules` (each key resolved as oxlint resolves it; a rule's last key applies), `plugins`, `categories`, `options.typeAware`, and oxlint's default, the `correctness` category of the plugins it runs. | `oxlint.config.ts` (its folder keeps the pack's values); `extends`, `overrides`, `ignorePatterns`; type-aware rules without `options.typeAware`; `--disable-nested-config`; rule options. |
| Biome | The first of `biome.json`, `biome.jsonc`, `.biome.json`, `.biome.jsonc` at the root (a `.json` file as plain JSON): `linter.enabled`, `linter.rules` (`recommended`, `preset`, group severities, rule entries), `linter.domains`; the configs its `extends` names inside the repository; `overrides`, `files.includes` and `linter.includes`, matched against the repository's files with Biome's own globs. Below the root, each `biome.json` or `biome.jsonc` with `"root": false` decides its folder, alone or, with `"extends": "//"`, over the root's. Which rules a preset or domain holds, from Biome 2.5.15's rule metadata. | Packages and files outside the repository in `extends`, and a nested config's bare `extends`; a glob Biome rejects (the config is read as nothing); the dependencies that turn a domain on, where there is a `package.json`; rule options. |
| Ruff | The file Ruff uses (`.ruff.toml`, then `ruff.toml`, then `pyproject.toml`'s `[tool.ruff]`/`[tool.ruff.lint]`) and the configs its `extend` names inside the repository: `select`, `extend-select`, `ignore`, `extend-ignore`, `per-file-ignores`, `extend-per-file-ignores` (each config's patterns from its own folder), `preview`, `explicit-preview-rules` and `pydocstyle.convention` (from `[lint]` where set there, else the top level). Selectors as Ruff 0.16.9 reads them: legacy codes remapped (`TCH` is `TC`, `TRY200` is `B904`), then its default selection, docstring convention and incompatible pairs (D203/D211, D212/D213). | An `extend` outside the repository, through an environment variable, or more than 9 configs deep: the rules it may set keep the pack's values. A config below the root, which Ruff uses for its own folder: the pack's values stand there. Option values' types. |
| Bandit | Its config as `bandit -r .` at the root reads it: the one `.bandit` in the repository (`[bandit]` `tests`, `skips`, `exclude`, `configfile`), the TOML file `configfile` names, else `pyproject.toml`'s `[tool.bandit]` `tests`, `skips`, `exclude_dirs`. An exclude skips a file when it matches its whole path (`./scripts/run.py`) or appears in it; a `.bandit` entry naming a root folder becomes `<entry>/*`, so `exclude = scripts` skips nothing and `exclude = ./scripts` skips `scripts/`. Tests match by id (`B101`); `B001` stands for every blacklist test. | YAML configs; `profile`; `targets`; an `include` that limits the files Bandit scans (the pack's values stand). |
| Clippy | Each package Cargo lints, as Cargo 1.99 finds them: the root package and the root `[workspace]`'s members (`members` paths and `*`/`?`/`[...]` globs, less `exclude`, plus `path` dependencies). Each package's `[lints.clippy]` and `[lints.rust]`, or the root's `[workspace.lints]` only where it sets `[lints] workspace = true`; levels and `priority`, in Cargo's order. Then the rustflags in the root's `.cargo/config` or `.cargo/config.toml` `[build]`, and the crate-wide lint attributes of every crate root `cargo clippy` checks by default: the library (`[lib] path` or `src/lib.rs`), the binaries (`src/main.rs`, `src/bin/`, `[[bin]] path`) and the build script, `cfg_attr(clippy, …)` included. Clippy 0.1.99's default groups. The root package decides for every file; each member for its folder. | Members Rerail cannot read or Cargo refuses; `**` and `..` member globs; packages below the root that are no member; examples, tests, benches and module attributes; lints named by `[target.*]` rustflags or a `.cargo/config.toml` below the root, or set by a binary that may not be built (beside a `[[bin]]`, under `autobins = false`, or with `required-features`): those keep the pack's value; a Cargo config with an `include` or a flag Rerail does not read; `RUSTFLAGS` and CI command lines; `clippy.toml` options. |
| PHPStan | The first of `.phpstan.neon`, `phpstan.neon`, `.phpstan.neon.dist`, `phpstan.neon.dist`, `.phpstan.dist.neon`, `phpstan.dist.neon`: `level` (or a level config included as `phar://phpstan.phar/conf/config.level<N>.neon`), `ignoreErrors` entries naming an identifier, for every file or a folder (a `path` that is the root, `.` or `%currentWorkingDirectory%`, is every file), and the files it includes in the repository. `rules:` and services tagged `phpstan.rules.rule` turn on the port whose rule class they register, at any level. The level each ported rule needs, from PHPStan 2.2.16. | `--level` and the rest of the command line; ignores by message or count; `paths`, `excludePaths`; extension configs and anything under `vendor/`; a rule class Rerail does not port (rules the level keeps off keep the pack's value). |
| Psalm | The first of `psalm.xml`, `psalm.xml.dist`, `psalm.dist.xml`: `errorLevel` (2 when absent), `<issueHandlers>`, and their `<errorLevel>` directories (`.` is every file). Info counts as off. | `--show-info`; `projectFiles`, `ignoreFiles`; what plugins change. |
| PHP_CodeSniffer | The first of `.phpcs.xml`, `phpcs.xml`, `.phpcs.xml.dist`, `phpcs.xml.dist`, with `<rule ref>`s resolved as PHP_CodeSniffer 4.0.4 resolves them run from the root: a file there is another ruleset whatever its name (`phpcs.xml.dist` too), else a standard it ships, a folder's `ruleset.xml`, a category, sniff or message code. Also `<exclude>`, `<severity>`, folder `<exclude-pattern>`s (a rule's, a ruleset's own and the `ignore` argument's), and the `exclude` and `sniffs` arguments. As in PHP_CodeSniffer, a `<rule ref>`'s settings reach the sniffs it includes only when the ref is a standard, a category, or a path with an empty part (`./phpcs.xml.dist`); on `phpcs.xml.dist` they reach none. | `--standard` and the rest of the command line; external and installed standards; properties. |
| SQLFluff | `rules` and `exclude_rules` from `setup.cfg`, `tox.ini`, `pep8.ini`, `.sqlfluff` and `pyproject.toml`'s `[tool.sqlfluff.core]`, at the root and in each folder holding one, a folder's configs layered from the root down, a later value replacing an earlier one; `force_enable` for PG01 and PG02. Folders `.sqlfluffignore` or `ignore_paths` name by literal path are off. A reference matches a rule's code, name, alias or group, globs included. | The home-folder config; rule options; an ignore glob or negation (that folder keeps the pack's values). |

</details>

<details>
<summary>What set-up does with it</summary>

- **Nothing runs.** Each config is parsed as data, never run or imported.
- **On and off.** A rule the config turns on for every file starts on, even where the pack starts it off; one it turns off starts off (`"off"`, `0`, oxlint's `"allow"`, a Ruff ignore that wins over its selects, a Bandit skip, Clippy's `allow`). Naming a rule's group or prefix counts (`pedantic = "warn"`, `select = ["E"]`). If one config turns a rule off and another keeps it on, it starts off and set-up says so.
- **Rules the config does not name.** They follow what the linter itself would do with that config: on where its defaults or a shared config Rerail recognises turn them on (Ruff's default selection, Clippy's default groups, Biome's recommended rules, `js.configs.recommended`), off otherwise. Where the config takes something Rerail cannot read (an unrecognised shared config, a file outside the repository, a PHPStan extension), they keep the pack's value.
- **Several linters.** A rule is matched in every linter it ports or mirrors. An explicit off wins, then an explicit on, then a default that turns it on; a rule one linter's default leaves off and another's config may set keeps the pack's value. Each folder settles the same way over what each linter does there, so a nested config's default off does not beat another linter's explicit on.
- **Held off.** A rule its pack holds off (`pack.json` `heldOff`, with its reason) is never turned on from a lint config: not by a default, a preset, a prefix, a group or its own name. Where a config names it (its own name, a prefix or a group), set-up notes that, and why the pack holds it off.
- **Only differences are written.** A rule whose outcome is the pack's own starting value gets no setting.
- **Options.** ESLint options become the port's options (`config`) when every value maps onto an option the port declares. Otherwise the port keeps its defaults, with a note.
- **Some files only.** An ESLint entry limited to some files is compared with the files the rule runs on: none of them changes nothing, all of them counts as every file, whole folders set the rule there, and only some files leave the pack's value, with a note. A Ruff per-file ignore, a PHPStan ignore with a folder `path`, a PHP_CodeSniffer `<exclude-pattern>` or a Bandit exclude turns a rule off only in a folder it covers whole; narrower files (`**/test_*.py`) never turn a rule off, and are noted. Ruff's `*` crosses folders (`tests/*` is all of `tests`), and `!docs/**` turns a rule off everywhere but `docs/`. A PHP_CodeSniffer pattern matches anywhere in a path, so `src/Legacy/*` also matches `lib/src/Legacy/…`, where the rule stays on, with a note; an `<include-pattern>` keeps the pack's value. A Biome override or `includes` for some files is matched against the repository's files: a folder whose files all reach the same state takes it, one whose files differ keeps the pack's value, and so does a folder with no such files wherever such an override could change the rule.
- **Plugins.** A rule is matched under every namespace the flat config binds its plugin to (`plugins: { ts: tseslint.plugin }` makes `ts/no-explicit-any` typescript-eslint's rule). Where Rerail cannot tell a namespace's plugin, a rule it may name keeps the pack's value wherever that key turns it on.
- **Nested configs.** A config below the root decides its folder where Rerail reads it as the linter does: oxlint's nearest config, Biome's `"root": false` configs, Clippy's workspace members, SQLFluff's layered configs. Folders holding an ESLint or Ruff config of their own keep the pack's values.
- **Configs a linter refuses.** A config the linter will not run with (an unknown oxlint key; an unknown Ruff option or selector, or a Ruff `extend` that fails to load; two `.bandit` files; a Biome root config below the root; a SQLFluff `force_enable` it rejects) changes nothing, and set-up says why.
- **A flat config Rerail cannot read.** If the flat config is more than data (defines a function, runs a loop, changes something), is a symlink, or exceeds 1 MiB, every rule Rerail ports from ESLint keeps the pack's value, and set-up says why. A single entry whose value needs the config run (a call's result, an imported variable) leaves only that port to the pack.
- **Configs not read.** An `.eslintrc.js`, `.eslintrc.cjs` or YAML config is named as not read and changes nothing.
- **Your choices win.** A rule you already set, in that folder, keeps your setting. "Skip, I'll pick packs" takes nothing from the lint config, even for the packs you then pick.
- **The confirm screen** lists each rule a config names, and counts the rest by reason (`87 rules start off  not turned on in eslint.config.js`).

A port matches an upstream rule by the names its document honours suppression comments for. So `custom/no-console`, another plugin's rule, leaves the port of ESLint's `no-console` alone. A rule with no such names (Blade's, the complexity pack's) keeps the pack's value.

</details>

### Calibrate later

`rerail packs calibrate` reads the lint config again for a repository already set up, after the config changes or a pack is added. `--dry-run` shows what would change without writing; `--json` prints it as data.

<details>
<summary>Whose settings it changes</summary>

- **The lint config's.** A setting set-up or calibrating took from the lint config is marked as the lint config's. Calibrating updates it, and removes it once the config no longer gives it, so the pack's value returns.
- **Yours.** A setting you or a coding agent made, in the dashboard, the API or MCP, is yours: calibrating keeps it, and lists it as kept wherever the lint config gives that rule otherwise in that folder, including where the config agrees with the pack's starting value. Where Rerail cannot tell what the config gives, your setting is not listed. Changing a calibrated setting in the dashboard makes it yours. Settings set-up wrote before Rerail recorded where a setting came from count as yours.

</details>

The exact reading rules (what counts as data in a flat config, the order each linter applies its entries in) are in the header comments of `src/engine/catalog/lint-config/`. Each table set-up decides rules by (`src/engine/catalog/lint-config/generated/`) records the upstream release it was generated at in `UPSTREAM_VERSIONS`; a test holds every entry to the version the pack pins, and an upstream bump lists the tables and their generators for regeneration. Fixtures recorded from each pinned linter (`fixtures/host/lint-config/`) check the readers against the real tools.

## Rules: attachments and settings

Rules come from three sources; attachments make them present in a folder, and settings decide how they run.

- **By Rerail**: rules of the rule packs installed from npm (`$RERAIL_HOME/packs`). The dashboard labels a third party's pack's rules **By** its publisher instead (`By @acme`; [third parties' packs](rule-packs.md#third-parties-packs)).
- **Custom rules, in the repo**: rule documents in the repository's own `.rerail/rules/`, where `/rerail-create` writes a rule you ask for; a file in a main checkout runs in every checkout of the repository on this computer (its worktrees and other clones), committed or not, a file in a linked worktree in that worktree alone, and once committed, on every computer whose checkout has the commit ([a repository's own rules](rule-packs.md#a-repositorys-own-rules)).
- **Custom rules, on this computer**: the library, rules people wrote, stored once per machine. Rules made before new rules went to `.rerail/rules/` stay here until `rerail rules move` moves them into a repository. With `RERAIL_EXPERIMENTAL_PERSONAL_RULES=1` ([internal testing](internal-testing.md)), personal rules live as `.rerail` and `.json` files in `$RERAIL_HOME/rules/` (`~/.rerail/rules/`), read by the same filesystem loader as `<repo>/.rerail/rules/`, with repository/folder targeting and `defaultLocation` (`"team"` or `"personal"`, default `"team"`) in `$RERAIL_HOME/config.json`; any file dropped directly into `~/.rerail/rules/` without a `config.json` entry applies to all repositories (`"*"`) by default, and team rules in `.rerail/rules/` take precedence over a personal rule with the same id while active (surfacing the shadowed rule in the dashboard, API, and `rerail status`).

<details>
<summary>Source details</summary>

- **By Rerail** rules are read from the installed packs and never copied into the database. A third party's pack is installed and read the same way, and everything below applies to it.
- **Custom rules, on this computer:** a library rule can't take a By Rerail rule's id, and an id keeps one kind (`code` or `conversation`). With `RERAIL_EXPERIMENTAL_PERSONAL_RULES=1`, a personal rule in `$RERAIL_HOME/rules/` cannot take an existing team rule's id (`409 team-rule-id-taken` / CLI refusal) or replace a By Rerail rule directly; if a team later commits a `.rerail/rules/` rule with the same id, `.rerail/rules/` wins while the worktree pack is on and the personal rule is marked shadowed; local personal `packs` declared in `$RERAIL_HOME/config.json` load through the same pack loader as `.rerail/packs.json`; and existing SQLite `library_rules` rows migrate once to `$RERAIL_HOME/rules/` + `config.json` (with a backup first, keeping legacy SQLite rows archived in place; turning the flag back off restores the pre-migration SQLite state and drops changes made while the flag was on, including new personal rules, edits, targeting changes, and copy-on-edit copies whose original By Rerail rule was switched off in SQLite).
- **Custom rules, in the repo:** the documents are read from the checkout's working tree as the pack `worktree`. They are present in that whole checkout without an attachment. Rerail records each one a main checkout holds (including the primary worktree a person starts in a bare clone — preferring the worktree on the bare repository's `HEAD` branch, and never promoted automatically by a coding agent), and every other checkout of the repository on this computer runs the recorded copy, committed or not, unless its own `.rerail/rules/` names that id, holds a broken file with that filename, or deleted/renamed a committed rule on its branch (or locally from its `HEAD`). Rules left uncommitted in a main checkout, or newly committed on main after a worktree branched off, still spread to that worktree; a linked worktree's own additions stay in it. Settings apply to them as to any pack's rules. An optional top-level `.rerail/rerail.json` (`{ "core": "<semver-range>" }`) declares the semver range of Rerail core versions the repository's `.rerail/` folder needs: when the running Rerail is outside `core` (or the manifest is invalid), sessions skip `.rerail/rules/` and `.rerail/packs.json` repository packs and report why (including `Run rerail update.` when older, and across linked worktrees on older branches; [a repository's own rules](rule-packs.md#a-repositorys-own-rules)).

</details>

- A **rule attachment** adds a rule pack, a By Rerail rule or a library rule to a repository, in a folder (`""` is the whole repository).
- A **rule setting** changes `on`, `mode`, `suppressions` or `config` for one rule or one whole pack in a folder. It belongs to the repository (the default for every checkout) or to one checkout (that checkout only).

<details>
<summary>Attachment and setting fields</summary>

Folders are relative to the repository root, POSIX, without `.` or `..`.

- A rule in an attached pack belongs to that pack, even if also attached on its own.
- An attachment whose target no longer exists is reported as unavailable, never thrown.

A setting's fields:

- **`on`**.
- **`mode`**: Log, Steer or Block. Block is in [internal testing](../README.md#internal-testing) and is delivered like Steer.
- **`suppressions`**: `honour` or `ignore` linters' suppression comments (`// eslint-disable-next-line`, `# noqa`, `# nosec`, ...). A ported rule reads the comments of the linter it ports, where its document's `suppress` names them. Under `ignore`, no linter's comment silences it.
- **`config`**: option values of one code rule by Rerail, by option name. They replace the defaults its document's `define.options` declare, and the document is resolved again with them. It is set on a rule, not a pack, for the whole repository (folder `""`), because one compiled rule runs in every folder of a checkout. Library rules take no `config`: edit the rule instead. An option the document doesn't declare, or a value its declaration doesn't allow, is refused with `400 invalid-setting`.
  A repository that lists its packs in `.rerail/packs.json` can set options on a pack's entry, for every rule of the pack that declares them; in internal testing, a headless scan applies them as this setting ([repository packs](repository-packs.md)).

A null field leaves it to the next owner.

</details>

`suppressions` governs only linters' comments. Rerail's own comment, `rerail-ignore`, is always honoured: `// rerail-ignore complexity-cyclomatic-typescript -- generated`.

<details>
<summary>Where <code>rerail-ignore</code> applies</summary>

It is written with `//`, `#`, `/* */` or `{{-- --}}` per language. It silences the code rules it names by id at the node it covers:

- the whole file, when it comes before the file's first code;
- the next node, when it stands on its own line;
- otherwise, the code it trails on its line.

Every code rule answers to it, with nothing in its document. `docs/code-rule-dsl-reference.html#rerail-ignore` has the exact rules.

</details>

**Rule Path Criteria** (`scope.include`, `scope.exclude` on a code rule, excludes winning) still narrow the paths a present rule evaluates. Execution `scope` and run mode still decide when it evaluates.

## Precedence

Which rules apply to a file, and which setting decides each of their fields.

For a file at path `p`, the rules present are those attached in a folder that contains `p` (`web` contains `web/x`, not `web2/x`). Each field (`on`, `mode`, `suppressions`, and each option in `config`) of each rule is decided separately; the first value wins:

1. by owner: this checkout, then the checkouts that contain it (nearest first), then the repository;
2. within one owner, the deepest folder that contains `p`;
3. within one folder, the rule's own setting before its pack's;
4. without a setting, the value the pack starts the rule with, then the rule's own default (on, in its document's mode).

<details>
<summary>Defaults, sources and errors</summary>

For `suppressions` the pack's start is its `honourSuppressionComments` (`honour` unless the pack sets it to false); a rule outside a pack honours them. Without a `config` value, an option keeps its document's value.

So `config` merges per option: a checkout that sets `{ "option": "type" }` keeps the other options the repository sets.

`repository_rules_get` reports what decided each field of every effective rule as `onSource`, `modeSource`, `suppressionsSource` and `configSource`. `configSource` names, per option, this checkout's or a containing checkout's setting, the repository's setting, the pack's starting value, or the rule's default.

If a stored `config` no longer applies to the rule's document (a later release removed the option), `configError` says why. The rule runs nowhere: it is quarantined with that reason. So is a rule by Rerail whose setting's stored options are no JSON object (a damaged file or a hand edit), until a change names its options again (`config`, `null` included): a change of only its other fields keeps the damaged ones. Its other fields still apply, and `daemon.log` names the setting once.

Conversation rules, in [internal testing](../README.md#internal-testing), resolve the same way for the folder the session started in.

</details>

## Which checkout judges a file

Each file is judged by the checkout that owns it, with that checkout's configuration.

The owner is the nearest folder above the file holding a `.git` entry that Git confirms as a checkout's top level. Only checkouts that are recorded, started and set up evaluate files. A linked
worktree whose main checkout was deleted or moved away, which Git no longer reads, keeps the repository, start state and
settings recorded at its path; its branch and commits are unknown there.

A worktree of a repository where Rerail runs is recorded the first time a session looks at it, wherever it sits and whichever folder the session started in, and judges its files itself. A session looks at it when one of its calls runs there or names a path in it (below), so a worktree no session works in is not recorded. Its record stays until Git no longer lists it, as every recorded checkout's does. Git decides what counts: `git worktree list`, run in a recorded checkout of the same clone, must name it. Another clone of the same remote doesn't count.

Shell writes are found by walking files, so each session also watches the other checkouts it works in that may run rules: each one a call of the session ran in, by the folder the coding agent's hook names or a leading `cd`, `pushd` or `git -C`, each one an edit tool named a file in, and the one a subagent works in. A checkout stays watched while the session lives; the session's end or suspension lets go of it, and a session opened again watches its start folder's checkout until its calls reach others. A checkout no open session works in is neither watched nor read, and a linked worktree inside a session's folder is left out of that folder's walk. One walk of them, shared by the repository's open sessions (hook sessions and the OMP and Pi sessions the daemon runs alike), runs behind their own folders' walks. A command doesn't wait for this. The walk reads a worktree again only when Rerail's engine watch reports a change in it or says it lost changes, when something no change report covers moved (the worktree folder itself, its `HEAD`, the conflicts or force-added files its index or a nested checkout's records, not a `git status` that only refreshes the index, the repository's `info/exclude`, the `core.excludesFile` file or the configuration that names it, and on Linux a filesystem mounted in it), or when its last read is 10 minutes old; that reread runs even while every session watching it is idle. A change report starts a walk of its own, so a write in another worktree reaches the Log within about a second of its report, even while every session watching that worktree is idle; a session walks at most once every 5 seconds, or after as long as its last walk took, counted on the clock the system's timers run on: on Linux a suspend inside a walk adds nothing to that time, and on every system neither does a change of the system's clock; on Windows and macOS a sleep inside a walk counts as part of it. While any worktree is watched, the walks take the engine's change reports 4 times a second. A worktree folder made again at its path is watched as the next walk reads it. The same folder moved away and back by something other than Git (`mv`, a restore, a sync tool) is not watched again before a walk 5 seconds or more after its watch ended (on a file system that records no birth time, such as ext3, before the next walk), and nothing asks for that walk: a write there reaches the Log at the 10-minute reread or with the next change that starts a walk. macOS and Windows watch each worktree whole (on Windows without blocking a rename or `git worktree remove`); Linux takes one inotify watch per folder the last read walked, at most a quarter of `fs.inotify.max_user_watches`. A worktree the engine cannot watch (past that budget, on a network drive, a WSL path, or with an engine older than Rerail) is read on every walk. A write no change report tells of reaches the Log at the 10-minute reread, or at the next change in that worktree: a write through a hard link whose other name is outside the worktree, an in-place write through a memory map, and on Windows writes to a file another program holds open until it closes it. A session's close lets go of the watch of each worktree no open session watches. The walk finds that a file changed, not who changed it, so it asks each session watching that worktree whether one of its tool calls ran as the file was written, either in that worktree, by the folder the coding agent's hook names (Claude Code's, Codex's and Cursor's `cwd`, which follows the agent's `cd`), or naming the file, as an edit tool does. That session is steered on the change, as on a shell write in its own folder, and no other session records it. A command doesn't wait for the walk, so the steer comes with the session's next answer after it; a write just before a turn ends is told at the next turn's first tool call. A change in the folder a session is open in, whichever worktree it is in, is that session's own walk's to judge, so the shared walk records none there; nor, once the session closes, any it finds that was made there before. Elsewhere in that worktree it records as above. A change no session made (your editor, another program, or an agent's write aimed there from a call running in another folder) steers no one and is recorded once, in Log, as unattributed: History by rule and the rule panel list it as "No session · unattributed", with no session to open, and show how many such violations the rule has as "N unattributed" beside its figures, which leave them out, as every session's history and count does. A session whose long command runs in another folder takes no write made there meanwhile; two sessions whose calls ran in that worktree at once both take it. The walk's first read of a worktree is its baseline, so a change made before it is no one's and no rule checks it. When a session's first read of a worktree finds a file changed since the session opened that Git did not write and none of the session's calls ran there to write, as when one command adds a worktree and writes into it, the session's record lists the worktree among the places its walks could not check, under the code `UNCHECKED_FIRST_READ`, with the command that checks it; the read cannot tell whose the change was, so an editor's or another session's marks it too ([Edits made by shell commands](in-session-surfaces.md#edits-made-by-shell-commands-and-before-rules-are-ready)). What Git wrote is left out, as in the session's own folder. Every file of a worktree Git adds while a session runs is new to that session. The walk lists such a worktree once, off every hook's path, with up to four Git processes, and a file Git names there as holding `HEAD`'s text costs the session no Git read. The session reads Git for every other file, and its next hooks wait on that reading: a file Git ignores (read with Follow `.gitignore` off), a file under a name other than the index's (another case, another Unicode normal form), a file changed between the walk's read of it and Git's listing, and every file of a worktree whose newest `HEAD` move is a commit or cannot be read, or whose listing fails, runs past its time limit or passes 64 MiB. In its own folder, a change made while none of the session's tool calls ran is another writer's and doesn't steer it ([the session's own write](reference.md#how-ai-output-scope-finds-changed-lines)).

<details>
<summary>Nested checkouts and symlinks</summary>

The owner is found from both the file's lexical and real paths; a symlink into another checkout or out of its owner is not evaluated.

A nested checkout owns its files when it is a submodule the checkout around it declares, or a checkout Rerail has recorded (such as a worktree kept inside the main checkout). While it is stopped or not set up it runs nothing, and the checkout around it does not judge its files either. Only a nested repository Rerail never recorded and Git does not list as a worktree (an untracked `git init`, a stray `.git`, even one naming this repository's Git folder) is judged with the checkout around it.

During a watch, the next file lookup uses the current checkout. Moving a nested checkout's `.git` away returns its files to the enclosing checkout.
Restoring `.git` restores the nested boundary. An unregistered submodule owns its files while its path appears in both `.gitmodules` and the enclosing checkout's index as a gitlink.

Outside Git, the nearest registered directory owns its files while its `.rerail/repository-id` matches the catalog row at that path.
Pruning the registration releases those files. A replacement directory must establish its own registration.

A session that starts in a stopped or unrecorded checkout judges nothing.

</details>

## Coding agents

What a coding agent may change, and what only a person may do.

The HTTP API (`/api`) is for people; MCP callers (`/mcp`) are coding agents. The distinction is advisory, not a security boundary. A coding agent may:

- start, stop and change settings in its own checkout and the checkouts inside it, at any time;
- add rule packs to the repository, set up or not, in a call that changes nothing else;
- change the repository's attachments and settings otherwise only while it is not set up;
- add a rule it creates in the same call, or the copy of a By Rerail rule it edits, to a set-up repository;
- change nothing in another repository.

Anything else is refused with `403 agent-not-permitted` and the dashboard URL where a person can make the change. Only a person links repository addresses, accepts a checkout, or starts and stops a whole repository. A rule a coding agent adds runs as it is set at once: its message reaches every coding agent at work where it runs, with no person reading it first ([threat model, T1](threat-model.md#t1-agent-escalates-from-agent-to-person)). A JSON code rule a coding agent last wrote in your library runs on no file named like one holding secrets (`.env`, `secrets.yaml`, anything under `.ssh/`) until a person edits it, and a checkout's own rules (`.rerail/rules/` and the packs `.rerail/packs.json` lists) run on none either.

A coding agent's repository is the one Rerail recorded its checkout in, as an accepted checkout, never the one its Git remote or clone id file alone names ([Repositories and checkouts](#repositories-and-checkouts)). In a checkout not accepted, its tools reach no repository and read no history, and none of that repository's rules run, until you run `rerail start` there in a terminal of your own.

**The CLI in a coding agent's session.** The CLI reads a coding agent's session from the variable the agent sets for the commands its shell runs: `CLAUDECODE` (Claude Code), `CODEX_THREAD_ID` (Codex), `CURSOR_AGENT` (Cursor), `PI_CODING_AGENT` (Pi), or `AI_AGENT`, which several set. OMP sets none of them, so its sessions are not seen. There, as for an MCP caller:

- `rerail start`, `rerail stop`, set-up and `rerail rules add` record the checkout as a session's start does: they accept nothing, and are refused in a checkout not accepted into the repository its remote names. `/rerail-start` runs in the agent's session, so it accepts nothing either, except in OMP, whose sessions are not seen.
- A rule `rerail rules add` (and so `/rerail-create`) stores is marked as the coding agent's, as one written through MCP is: a JSON code rule then runs on no file named like one holding secrets until you edit it. `rerail rules export` and `import` keep the mark.
- `rerail rules import` is refused: it replaces your rule library.
- `rerail packs add` adds to the repository the command runs in, set up or not, as `rerail rules add` does and as through the API. Run outside every checkout, it adds to no repository holding a pack's folder: that is not the repository the agent works in.
- `rerail rules add` adds only to the repository the agent works in, or a checkout inside its own: `--repo` naming another repository is refused, as the API refuses it.
- `rerail rules add` of a draft that changes one of your rules changes it in place, in every repository it is added to, as it does in a terminal of your own.

Like the API's, this holds a coding agent to the path it is given. It is not a security boundary: the agent runs as you, and can unset the variable before it runs a command.

**Copy on edit.** Writing a By Rerail rule's id through `library_rules_upsert` stores an edited copy in the library instead (`<id>-copy`, `-copy-2`, …). The CLI does the same, for a person and a coding agent alike: `rerail rules show <id>` prints the rule as a draft, and `rerail rules add` of a draft that keeps its id stores the copy. `rules add` refuses a second copy where one is already added, and naming the copy is how to change it again.

<details>
<summary>How the copy replaces the original</summary>

- The copy is attached wherever the original is present in the target repository, at the same folders.
- Adding the copy switches the original off there with a repository setting, at once, whether a person or a coding agent writes it. A copy that checks less than the original, or nothing, therefore weakens the rule where it is added.
- A By Rerail original stays a reference to its installed pack.
- `repository_rules_get` names the original in the copy's `copiedFromRuleId` (`null` for every other rule), so the dashboard can say the copy turned the original off.

</details>

## Management surfaces

One set of operation definitions drives both HTTP/OpenAPI and MCP.

Every operation names its target in the query or body, never the path: `repository` (key or alias), `checkout` (an absolute path in a checkout) and `folder`.

<details>
<summary>How the target resolves</summary>

A checkout wins, then the repository, then the calling agent's checkout. A repository that does not match the checkout is `target-mismatch`. Reads never record a checkout; writes default to the whole repository.

`rules_activity`, `sessions_list`, `violations_list`, `audits_list` and `repository_audits_list` take an optional `repository`. Without it they cover the whole machine for a person, and the caller's own repository for a coding agent.

</details>

<details>
<summary>Operations and HTTP routes</summary>

| Operation | Route | Purpose |
|---|---|---|
| `repositories_list` | `GET /api/repositories` | Every repository: key, name, aliases, set up, started, checkout count. |
| `repository_context_get` | `GET /api/repository` | One repository with its clones and checkouts (own and effective state), and the caller's checkout and folder. |
| `repository_rules_get` | `GET /api/repository/rules` | Effective rules with on, mode, suppressions and config, what decided each, and unavailable references. |
| `repository_settings_set` | `PUT /api/repository/settings` | Owner `repository` or `checkout`, folder, targets (rule or pack), `on`, `mode`, `suppressions` and `config` (null clears; omitted keeps). |
| `repository_attachments_set` | `PUT /api/repository/attachments` | Add or remove packs and rules per folder, with optional repository settings. The first addition, or `configure: true`, sets the repository up. |
| `repository_start`, `repository_stop` | `POST /api/repository/start`, `/stop` | Scope `checkout` (with the checkouts inside it) or `repository`. |
| `repository_link` | `POST /api/repository/aliases` | Make another remote address resolve to this repository. People only. |
| `checkouts_accept` | `POST /api/checkouts/accept` | Accept a recorded checkout into its repository for coding agents, as `rerail start` there does. People only. |
| `rule_packs_recommend` | `GET /api/rule-packs/recommendations` | The packs that fit a checkout, each with the folder to add it in. |
| `rule_packs_published` | `GET /api/rule-packs/published` | The packs `rerail packs recommend` offers, installed or not, each with the folder to add it in where it fits. |
| `coding_agents_list` | `GET /api/coding-agents` | Each coding agent Rerail works with: found on this computer, connected, and any problem. Changes nothing. |
| `rerail_rules_list` | `GET /api/rerail-rules` | By Rerail rules, each with its pack. |
| `library_rules_list`, `library_rules_get`, `library_rules_upsert`, `library_rules_remove` | `/api/library-rules[/{id}]` | The custom rules kept on this computer (the library). Upsert can attach a new rule (`attach: true`) and copies a By Rerail rule on edit. |

</details>

**MCP caller.** The MCP bridge sends `x-rerail-caller-cwd` on every request: the URI-encoded real path of the folder its session started in.

<details>
<summary>How MCP callers are scoped</summary>

- The daemon resolves it to the caller's checkout and folder. A malformed header is a JSON-RPC `-32602` error.
- A direct MCP client without the header must name a target, and reads no history.
- A coding agent reads the history (sessions, transcript events, work links, audits, violations, rule activity) of its own checkout's repository only. Naming another repository is `403 agent-not-permitted`; another repository's session or audit answers `404`, as if it did not exist.
- `library_rules_list` and `library_rules_get` show a coding agent only the rules its own repository adds and those no repository adds; `presentation_preferences_list` only the defaults and its own repository's folders.
- A coding agent may turn Follow `.gitignore` on, before set-up, but never off.

</details>

**Dashboard.** A repository's dashboard link is `<origin>/?repository=<key>&checkout=<path>#rules`, which opens its Overview. `rerail manage`, `/rerail-manage` and the status line build it. Without a scope, the dashboard lists repositories to pick from. (`#rules` is the pre-v8 name the dashboard still resolves; its own is `#overview`.)

## Export and import

How rule configuration moves between machines, and what each audit records about it.

`rerail rules export` writes a version 2 dump when any repository carries own `.rerail/rules/` files (version 1 otherwise): the library, and each repository's key, name, aliases, set-up time, attachments, repository settings and own rules (the `.rerail/rules/` files of its accepted main checkouts on this computer, committed or not). It names on its output every file left out (broken files, losing copies from later clones, and linked-worktree-only rules). `rerail rules import <file> [--replace]` accepts both version 1 and version 2 dumps, writing a repository's own rules into `.rerail/rules/` of its main checkout on this computer (the one recorded first, where there are several; [a repository's own rules](rule-packs.md#a-repositorys-own-rules)) while preserving existing files with different content unless `--replace` is passed, or keeping them on this computer for the repository where it has no main checkout here; a rule whose id a rule kept on this computer or a By Rerail rule already has is refused there, never replaced. Checkout settings and start state belong to this machine and are not exported. It refuses a library rule that is quarantined and a repository setting whose stored options are no JSON (a damaged file or a hand edit), naming the setting on its error output, since a dump without them would import without them.

Each audit records, per rule, its revision, payload hash, source (pack, By Rerail rule or library rule), repository key, checkout, and a `placement` array. Later edits don't rewrite past audits.

<details>
<summary>Import, reset and audit details</summary>

A setting's `suppressions` and `config` are written only when set, so a dump without them still imports into a Rerail that predates them.

An imported library rule runs as it is set at once.

- `rerail rules import` is refused in a coding agent's session.
- `rerail rules import` accepts version 1 and version 2 dumps; database changes apply all-or-nothing after every code rule compiles, existing `.rerail/rules/` files with different content are kept untouched unless `--replace` is passed, and hard file, symlink, or ID refusals exit non-zero.
- `rerail reset`, and Clear history in the dashboard's Settings (`repository_reset`), delete only that repository's execution history.

Each folder's entry in an audit's `placement` has `on`, `mode`, `suppressions`, `onFrom`, `modeFrom` and `suppressionsFrom`. Audits recorded before `suppressions` existed lack those two.

</details>
