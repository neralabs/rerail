# Rule packs

A rule pack is a named set of rules, published as its own npm package. Core ships no packs and no rules.

| Label | Whose | Package |
|---|---|---|
| **By Rerail** | Rerail's | `@neralabs/rerail-pack-<id>` |
| **By** publisher (`By @acme`) | a third party's, not reviewed by Rerail ([Third parties' packs](#third-parties-packs)) | `rerail-pack-<id>` or `@<scope>/rerail-pack-<id>` |
| **Custom rules** | yours, in no pack: in the repo's `.rerail/rules`, or on this computer | none |

Rerail installs the packs you choose into `$RERAIL_HOME/packs`. A pack runs only where a repository adds it ([Rule scoping](rule-scoping.md)).

<details>
<summary>What a pack holds, who adds it, how packs are recommended</summary>

A pack directory holds rule documents in `rules/` and a `pack.json`. The `pack.json` lists them with the metadata the dashboard shows (a title and group per rule, and its risk and severity where the pack gives them: [rule dimensions](rule-dimensions.md)), a match definition, and whether its rules start on.

Set-up installs and adds the packs the person confirms. Afterwards the dashboard adds and removes packs and turns their rules on or off, for the repository. The API and its MCP tools add and remove packs, turn rules off or change their mode, per repository, folder and checkout.

Recommendations match the repository's files and dependency manifests against each match definition. Matching is data only: no pack code, no model, no reading code for violations, no network but npm to fetch the packs. When no pack fits, set-up and `rerail packs recommend` say what the scan found and skipped, and what each pack looks for.

</details>

## The packs

Every pack lives under `packs/` in this repository and is published from there ([pack format](pack-format.md)), except
a private pack (`"private": true` in its `package.json`): it is never published and is not in
`src/engine/catalog/pack-list.generated.ts`; install it from a checkout with `rerail packs add packs/<id>`, and set-up
then offers it from that copy.

Packs that port a linter are [linter-equivalent](#linter-equivalent) to it.

| Pack | Category | Equivalent to | Rules (on) | Recommended for |
|---|---|---|--:|---|
| Function complexity | language | counts like lizard 1.24.0 | 8 (8) | Python, TypeScript, JavaScript, PHP, Blade, Rust, Vue or Java source outside tests. See [Function complexity](#function-complexity). |
| JavaScript | language | ESLint 10.11.0, eslint-plugin-unicorn 76.0.0 | 121 (36) | JavaScript or TypeScript source. ESLint core rules apply to both; eslint-plugin-unicorn rules to JavaScript files only. |
| TypeScript | language | typescript-eslint 8.70.1, @vitest/eslint-plugin 1.6.27 | 65 (23) | a `typescript` dependency, or `*.ts`/`*.tsx` files |
| Python | language | Ruff 0.16.9, Bandit 1.9.4, and Rerail's own practice and security rules | 541 (320) | Python source outside tests, scripts and docs |
| PHP | language | PHP_CodeSniffer 4.0.4, PHPStan 2.2.16, Psalm 6.19.1 | 15 (5) | PHP source: `*.php` files, not Blade views |
| Blade | language | Bladestan 0.11.7, tlint 9.7.0, blade-parser 2.1.0 | 10 (8) | Blade templates: `*.blade.php` files |
| Rust | language | Clippy 0.1.99 (Rust 1.99.0) | 33 (17) | `*.rs` files |
| SQL | language | SQLFluff 4.4.0 | 21 (19) | `*.sql` files |
| Next.js | framework | @next/eslint-plugin-next 16.3.8, and Rerail's own App Router rules | 23 (23) | a `next` dependency |
| Node.js | framework | eslint-plugin-n 18.4.1 | 37 (11) | a Node.js server framework (`express`, `koa`, `fastify`, `@nestjs/core` and others) or `electron` dependency, or `*.cjs`/`*.mjs`/`*.cts`/`*.mts` files outside tests, scripts, fixtures and configuration |
| Vue | framework | eslint-plugin-vue 10.11.1 | 23 (21) | `*.vue` files |
| React | framework | eslint-plugin-react 7.37.5, eslint-plugin-react-hooks 7.1.1 | 51 (32) | a `react` dependency, or `*.jsx` files |
| Django | framework | none: Rerail's own rules, Django REST framework's included | 28 (28) | a `django` or `djangorestframework` dependency in `requirements*.txt` or `pyproject.toml`, or a `manage.py` |
| FastAPI | framework | none: Rerail's own rules | 8 (8) | a `fastapi` dependency |
| Pydantic | framework | none: Rerail's own rules | 7 (7) | a `pydantic` dependency |
| SQLAlchemy | framework | none: Rerail's own rules | 3 (3) | a `sqlalchemy`, `sqlmodel` or `flask-sqlalchemy` dependency |
| Alembic | framework | none: Rerail's own rules | 4 (4) | an `alembic` dependency, or an `alembic.ini` |
| Celery | framework | none: Rerail's own rules | 6 (6) | a `celery` dependency |
| Pytest | framework | none: Rerail's own rules | 2 (2) | a `pytest` dependency, or a `conftest.py` |
| TanStack Query | framework | none: Rerail's own rules | 3 (3) | a `@tanstack/react-query`, `@tanstack/query-core` or other `@tanstack/*-query` dependency |
| Prisma | framework | none: Rerail's own rules | 3 (3) | an `@prisma/client` or `prisma` dependency, or a `schema.prisma` |
| Postgres migrations | framework | none: Rerail's own rules | 4 (4) | SQL migration files: `**/migrations/**/*.sql`, `**/drizzle/**/*.sql` |
| Rerail | repository | none: Rerail's own rules | 80 (80) | repositories with `.rerail` rule files or `packs/*/pack.json` |

- **A project's own pack** is a `repository` pack you install from its folder with `rerail packs add <folder>`. It counts as a third party's pack.
- **Starting values** are a pack's `mode` and `on`: what its rules start with in a repository that adds it. Repository or checkout settings override them.

<details>
<summary>Pack list, own packs and starting values in detail</summary>

Core lists pack names in `src/engine/catalog/pack-list.generated.ts` (`npm run generate:packs`); each `pack.json` says what the pack fits. Rerail recommends a pack only if at least one of its rules starts on; otherwise it would run nothing.

A project's own pack holds rule documents in `rules/` and a `pack.json` whose match definition names the files or dependencies that identify the project. Its `package.json` needs `name` (`rerail-pack-<id>` or `@<scope>/rerail-pack-<id>`, `<id>` from `pack.json`), a semver `version`, `files` and core's range under `peerDependencies`:

```json
{ "name": "@acme/rerail-pack-acme", "version": "0.1.0", "files": ["pack.json", "rules"], "peerDependencies": { "@neralabs/rerail": ">=0.2.0-0" } }
```

`license` is for a published pack; one kept in a folder and never published may leave it out. A field the catalog needs and does not find is named (`package.json peerDependencies is missing`).

Starting values also apply to rules a later upgrade adds.

- **Mode:** the rule document's (`steer`), unless `pack.json` sets one. A port of a rule upstream only warns about is listed with `"mode": "log"` ([pack format](pack-format.md#packjson)).
- **On:** a ported rule starts on, unless no approved upstream configuration turns it on or upstream deprecates it. Such a rule is experimental, listed with `"on": false`. A reviewer also holds a rule off when its steer would do harm where no matcher change can tell the cases apart: `"on": false` with `heldOff`, one line saying why (Python's B009 and B010; the pack's README says more). Set-up then turns rules on or off to match the repository's own lint config ([rule scoping](rule-scoping.md#the-repositorys-own-lint-config)), except that it never turns a held-off rule on ([pack format](pack-format.md#packjson)). A rule of Rerail's own, with no upstream, ships, on, only when more than 90% of its judged matches on apps it was not tuned or fixed on are real, with at least 5 such matches in at least 2 apps, or, under that floor, when no false match of it is known; below the bar it stays a candidate in the pack's `candidates/`, and none ships off.
- **Suppressions:** a rule honours its linter's suppression comments only if its document says so (`suppress`) and the repository's `suppressions` setting for it is `honour` ([rule scoping](rule-scoping.md#rules-attachments-and-settings)). The pack's `honourSuppressionComments` is the starting value.

</details>

### Linter-equivalent

Each ported rule flags what the original flags, at the version the pack names. Any difference is declared.

The claim is per rule: a pack doesn't ship every rule of its linter.

<details>
<summary>How it is checked</summary>

- **Conformance.** A rule ships only when it matches its linter on the linter's own test cases, renamed copies of them
  and labelled real code ([the gate](../conformance/README.md#the-gate)).
- **Declared differences.** Any disagreement is listed in the pack's `divergences.json`, with evidence: the linter is
  wrong (`upstream-wrong`), the case can't be compared (`not-comparable`), or Rerail lacks what the linter has, such as
  types (`rerail-unknown`).
- **Own rules.** Rules a pack writes itself, such as React's practice rules, are not ports and claim nothing.
- **Cyclomatic complexity** counts like lizard, with the deviations its README lists.

</details>

## Installing packs

All packs install into one npm prefix, `$RERAIL_HOME/packs`, with the person's npm login. npm runs no install script.

The first command that uses installed rules after a new Rerail version refreshes the installed packs with
`rerail packs update`, including when Rerail arrived through npm, npx or a `rerail config install` prefix.
Repository attachments, rule settings and the chosen update channel stay as they were. An offline or failed automatic
refresh warns, stays pending and is tried again next time; commands can still use compatible installed packs. Scans
refuse required packs they cannot load rather than silently running without them. Explicit `packs update` and
migration apply report refresh failure. Configuration checks and migration planning never trigger a refresh.
`rerail update` already refreshes packs, so first use does not repeat its successful work.
`rerail migrate` plans the same refresh without network access and runs it only with `--apply` or after you confirm.
`--only` limits migration to the named steps and leaves this global pack refresh out.

Packs added from a folder or tarball keep that provenance. They are not fetched from npm by `packs update`; their
declared core range is checked normally and each rule is checked on its own. An open range that also admits Rerail
before 0.3.0 does not by itself refuse a local pack. A refusal names the retained source folder or tarball and the
`rerail packs add <source>` command to reinstall a corrected copy, not a migration in the invoking repository.
Published npm packs still require the post-0.3.0 range for `.rerail` rules.


<details>
<summary>Why one prefix</summary>

Packs never install into a project's `node_modules`: one Rerail serves every repository on the machine, and Python or PHP repositories have none. Nor into core's install, which `rerail update` replaces. Installing uses the npm login that installs Rerail, so whoever can read `@neralabs/rerail` can read every pack.

</details>

### Set-up

`npx @neralabs/rerail setup` in a repository, or `/rerail-start` in one not set up, offers packs in five steps.

1. **Fetch** every listed pack into a staging folder. Nothing in the repository is read until the person allows it.
2. **Keep newer versions** the computer already has installed.
3. **Ask** which suggested packs to install.
4. **Install only what the answer carries:** "Yes", "Change rule packs…" (`--answer choose`), "Not now" (`--answer not-now`) or "Skip, I'll pick packs".
5. **Verify** the catalog still loads every pack; otherwise put the change back and ask again.

<details>
<summary>Each step in detail</summary>

1. **Fetch.** Set-up fetches every listed pack under the update channel's npm dist-tag: `latest` by default, where each pack version goes once it is promoted ([pack format](pack-format.md#release)), or `next`, where it is published first, for a pack with no `latest`. They land in a staging folder under `$RERAIL_HOME/packs/staging`, which installs nothing and is removed once read. Each is checked as the [catalog](#catalog-checks) does.
2. **Keep newer versions.** A pack installed at a newer version than the tag's (`rerail packs add typescript@next`) is offered at that version. If it does not load (its core range, after setting up an older core again, say), set-up names it as unusable, with why, and does not offer it. The same goes for the tag's own version: when it does not load, because it is for a newer Rerail say, set-up names it with why and offers the version installed in its place, when that is another version and it loads. With none installed, the pack is not offered. An answer naming an older version than the installed one is refused; `rerail packs add` downgrades.
3. **Ask.** Set-up lists each fitting pack with its rule count and why it fits, and the rules the repository's lint config turns on, turns off or configures. It warns when a yes replaces an installed version, which every repository on the computer runs. A fitting pack with no rule that starts on is named as having no rules yet, as is every such pack under "Skip, I'll pick packs". When no pack fits, it counts the files it scanned by ending, names the folders it did not scan, names up to two packs whose excludes left out every file they look for, with those excludes, and says what each pack looks for.
4. **Install only what the answer carries.**
   - **"Yes"** installs the versions shown, from npm's cache where discovery left them; a coding agent passes `--packs typescript@0.1.1,…`.
   - **"Change rule packs…"** (`--answer choose`) installs only the packs picked from those fetched, replacing any an earlier dashboard review added. Not offered if no pack was fetched.
   - **"Not now"** (`--answer not-now`), or asking again after a bad answer, installs nothing.
   - **"Skip, I'll pick packs"** reads nothing in the repository. It installs the fetched packs picked and adds each for the whole repository without its lint config, or none ("None for now", `--packs none`).
5. **Verify.** The catalog must load every pack named and every pack it loaded before. If npm fails or a pack is left out (core range, a rule another pack holds), every changed pack is put back as npm recorded it (a folder pack from its folder) or removed. Set-up asks again, saying why: no read access, npm not logged in, registry unreachable, or why the pack was left out. An installed version stands in for one npm cannot give.

</details>

### `rerail packs`

- **`list`**: installed packs with versions, and any left out, with why.
- **`add <id[@version]> …`**: installs a Rerail pack by id, or any pack by package name, and adds it to the repository of the checkout it is run in.
- **`remove <id | package> …`**: uninstalls a package by name, or every package npm records for a pack id, even if its files are missing. If a name matches nothing to remove, the command names it, points to `rerail packs list`, exits with code 1 and leaves the other packs installed.
- **`update`**: moves each installed pack to the newest version the active core accepts; `rerail update` ends with it.
- **`recommend [--repo <dir>]`**: runs set-up's discovery and prints what fits, or why nothing does; installs nothing. In a checkout Rerail knows, it ends with the one `packs add` command that installs and adds the packs that fit and are not installed or not added there; an installed pack keeps its version, and one installed from a folder or tarball is named by its path. Anywhere else it ends with the command that installs those not installed, then `rerail start`, whose set-up adds them. Once every pack that fits is installed and added, it ends with neither. Like set-up, it refuses your home folder, whether it runs there, in a folder of a home folder kept in Git, or is given `--repo ~`, and reads nothing: read whole, the home folder holds every project and other tools' caches. A folder outside Git that is not your home folder is read as a repository.
- **`calibrate [--repo <dir>] [--dry-run] [--json]`**: reads the repository's lint config again and updates the settings it gave the repository's packs, keeping yours ([calibrate later](rule-scoping.md#calibrate-later)).

<details>
<summary>Arguments and refusals</summary>

- **`list`** names Rerail's packs by id and a third party's by package name.
- **`add`** takes ids or package names (`@neralabs/rerail-pack-typescript`, `@acme/rerail-pack-sql`, `rerail-pack-lint`). It takes a version, range, dist-tag, or an existing tarball or folder; it refuses npm options, `npm:` aliases, git and URL specs. If a pack it installed is left out, or another stops loading, it puts the change back and fails with why.
- **Where `add` adds it.** In a checkout Rerail knows, one it is set up or started in or a worktree of one, `add` adds each pack it names, for the whole repository, whether or not the install changed it: running it again adds a pack installed earlier. Run in a Git repository Rerail does not know yet, it records the checkout first, as `rerail rules add` does. A repository not set up is set up with it, and Rerail is not started there. A pack added there already, in any folder, stays where it is. Run in a folder outside Git that Rerail does not know, a pack named by a folder or tarball inside a checkout Rerail knows is added to that checkout's repository the same way: `rerail packs add ./web-client/.rerail`, run in the folder holding the `web-client` repository, adds it to `web-client`. Run so, the repository holding a folder is the Git repository the folder is in, never one around it: a pack kept in a clone or submodule Rerail does not know is added nowhere, and `add` names that repository to run it in. Any other pack, from npm or from a folder outside such a checkout, it only installs, and says which; so it does on a machine where Rerail keeps no database (a CI machine installing packs for `rerail scan --pack`, say). From a coding agent's session it adds to the repository the command runs in, set up or not, as `rerail rules add` and `repository_attachments_set` do; run outside every checkout, it adds to no repository, since the agent works in none of them.
- **Updating a pack.** A pack is pinned to the version installed, so `add <id>` with no version leaves an installed pack where it is. `update` moves every pack; to move one, name the version (`add typescript@0.1.6`) or the tag (`add typescript@latest`).
- **`update`** takes each pack npm installed up to the version under the update channel's tag, or `next`'s for a pack the channel has no version of, and installs the newest version in between whose core range takes the active core: a newest version made for a later core gives way to an older one that fits. A prerelease counts only when the tag's version is one. It never moves a pack to an older version (one installed from `next`, say), and leaves one from a folder or tarball alone. Each pack installs and is checked on its own: one that fails or does not load is put back alone, the others still move, and the command exits 1, naming why. A pack npm cannot be asked about gets a `warning:` line.
- **`remove`** refuses to remove, by name, the package holding an id (the one loading under it, or Rerail's own) while another holder stays. Repositories adding the id would then run the other.

</details>

### Locking, reloads and core ranges

Pack changes run one at a time, a running daemon picks them up without a restart, and each pack names the core versions it fits.

<details>
<summary>Lock, reload and core-range details</summary>

- **Lock.** Set-up's install, `rerail packs add`, `remove` and `update` hold `$RERAIL_HOME/locks/packs.lock`. Others wait up to five minutes; the lock is free the moment the process holding it ends.
- **Reload.** A running daemon re-reads the catalog at once after an install, removal or active-core change (`rerail update`), and rebuilds every checkout's rules and the dashboard's activity. Edits inside a folder-linked pack are seen only when its `pack.json` or `package.json` changes.
- **Core range.** `peerDependencies["@neralabs/rerail"]` names the core versions a pack fits. Below 1.0.0, a Rerail pack's minor version follows the Rerail line it needs: version 0.2.x of a pack needs Rerail 0.2 or newer, and 0.1.x runs on Rerail 0.1, except JavaScript 0.1.10, Python 0.1.11 and TypeScript 0.1.9, published before this rule, which need Rerail 0.2. Rerail's own packs published since 17 November 2026 name the oldest and no newest (`>=0.1.0-0`, or `>=<release>-0` when a pack ships something only that core release and newer can read), so a newer core never leaves one out by its range. Versions published before then name `<0.2.0` as their newest, so Rerail 0.2.0 and later leave them out until a newer version is installed (`rerail packs add <id>@latest`). A third party's pack may name a newest too. When `rerail update` activates a core outside an installed pack's range, it names the pack and range. Repositories adding it run none of its rules until a fitting version is installed, which `rerail update` does next when npm has one (`rerail packs update`).

</details>

### Catalog checks

The catalog checks each installed pack on its own. A failing pack is left out and reported (`rerail packs list`, `GET /api/rule-packs` `skipped`); the others load.

Before anything else, every file the catalog reads from a pack must be a regular file of at most 1 MiB: a pack whose `pack.json`, `package.json` or anything under `rules/` (its `lib/` too) is a symbolic link, or a pipe or device, is left out unread, with `<path> is a symbolic link: a pack is read only from the regular files in its folder`, `is not a regular file` or `is larger than 1 MiB`; so is one whose folder of rules holds more than 5,000 files and folders. Why a pack is left out names its files but never quotes them: a `pack.json` or rule document that is not JSON is `<path> is not valid JSON at line L column C`, and the engine's refusal of a `.rerail` document leaves out the source text it read.

A pack must pass:

1. **Package:** `package.json` is a pack's, named for its `pack.json` `id` and installed under that name.
2. **`pack.json`:** valid, and every listed document exists. A rule written in `.rerail` is one the engine reads and checks.
3. **Core range:** includes the active Rerail's version.
4. **Compilation:** every code rule compiles, or is refused only for reading a token a tape may leave out.
5. **No clash:** no other loading pack has its pack id or one of its rules.

<details>
<summary>Which packs are read, exact checks and left-out reasons</summary>

The catalog reads only packs the packs folder's `package.json` lists as its own dependencies. A pack npm installed only as another package's dependency is never read. It is reported as left out, saying it is not in that `package.json`, with `rerail packs add <package>` as the fix. If that `package.json` is missing or unreadable, every pack on disk is reported that way, with why (a list that does not parse as `<file> cannot be read: it is no JSON`, never with its text), not as no packs.

1. **Package.** `package.json` matches `rulePackPackageSchema`, named `rerail-pack-<id>` or `@<scope>/rerail-pack-<id>`. So `@neralabs/rerail-pack-foo` in a `rerail-pack-foo` folder is left out (`it is installed as rerail-pack-foo, but its package.json names @neralabs/rerail-pack-foo`): no package borrows Rerail's publisher.
2. **`pack.json`.** Valid (`rulePackFileSchema`, `match` included); every listed document carries the listed id. A rule document the schema refuses is named with its first issue (`Rule pack complexity: rules/<rule>.json clauses.0.forbid.ast.language Invalid option: …`). Core asks the engine to read each `.rerail` document, with every file it includes, in a short-lived process that runs nothing; one it refuses leaves the pack out with the engine's words (`Rule pack django lists <rule>, whose document rules/<rule>.rerail the engine refuses: …`), as does one on Block, which a pack's `.rerail` rule may not be on yet. The engine's reading of each file is kept beside the compile verdicts, by the bytes of the file and of every file it includes, so an unchanged pack starts no process.
3. **Core range.** Prereleases included. It is the reason given whenever it leaves this Rerail out, also for a pack whose `pack.json` or rule documents this Rerail cannot read: a pack made for a newer Rerail holds what an older one does not know, and `it needs a newer Rerail (>=0.1.5-0) than this one (0.1.4)` says what to do where the refusal of an unknown field or language would not.
4. **Compilation.** One refused only as `language-not-supported` loads, inactive until the engine reads its language. One refused for reading a token a tape may leave out (`a token test reads a token the tape may leave out`) is a form older packs were written in, which this engine no longer answers: the pack loads, and that rule alone never runs. It keeps its settings and is shown as not running wherever rules are shown (`inactive` with code `reads-left-out-token` in the API, the dashboard's Not running, `rerail packs list` and `rerail rules show`), it is left out of every rule count, and set-up and the refresh that ends `rerail update` name the packs that have such rules. It is not a failed audit. A newer version of the pack runs it again. Any other refusal leaves the pack out.
5. **No clash.** Rerail's own wins (`pack id sql is taken by @neralabs/rerail-pack-sql`); between third parties, the first by package name. Install location never decides. While Rerail's own pack for an id is installed but left out (by its core range, say), the other is left out too (`pack id sql is kept for @neralabs/rerail-pack-sql, which is installed but left out`). Repositories adding the id run nothing until Rerail's loads.

Reasons are written for the person reading set-up, `rerail packs list` or `rerail update`:

- **Core too old:** the pack needs a newer Rerail, which `rerail update` installs.
- **Rule refused:** this Rerail cannot run it, followed by the engine's own words. Published packs passed their release core's engine, so this almost always means the local Rerail is older than the pack.

</details>

## Third parties' packs

Anyone can publish a pack to npm; Rerail loads it like its own but has not reviewed it.

Install it with `rerail packs add <package>`, or from its tarball or folder. It is added and on at once, and its rules run as they are set: their steer text reaches the coding agent with no one reading it first ([threat model, T3](threat-model.md#t3-prompt-injection-through-steer-text)).

<details>
<summary>Naming, publisher and how each surface marks it</summary>

It must be named `rerail-pack-<id>` or `@<scope>/rerail-pack-<id>` (`<id>` from `pack.json`) and pass the [checks above](#catalog-checks). Its rules run in every repository that adds it, and their steer text reaches the coding agent.

**Publisher** is `rerail` for `@neralabs/*`, else the npm scope (`@acme`), else the package name (`rerail-pack-lint`). A pack installed from a folder or tarball (`rerail packs add <folder>`, recorded by npm as `file:<path>`) counts as unpublished and not reviewed, whatever its `package.json` says, `@neralabs/*` included. It still loads, and clashes, by its folder's package name.

| Surface | Third party's pack | From a folder or tarball |
|---|---|---|
| `rerail packs list` | package name | adds `(from the folder <path>)` |
| `rerail packs add` | warns once per pack (below) | `… was installed from the folder <path>, not from npm, and Rerail has not reviewed it.` |
| `GET /api/rule-packs` | `publisher` | `installedFrom: "folder"` (or `"tarball"`) |
| Dashboard | `By @acme · not reviewed` | `From a folder · not reviewed` (third party: `By @acme · From a folder · not reviewed`), never `By Rerail` |
| Set-up table | `Acme SQL (by @acme)` | `SQL (from a folder)` |
| Steer note | `From the Acme SQL rule pack by @acme, which Rerail has not reviewed.` | `From the SQL rule pack, installed from a folder, which Rerail has not reviewed.` |

</details>

<details>
<summary>Dashboard, warnings, clashes and updates</summary>

- **Dashboard.** It names the publisher wherever it names such a pack (a rule's origin, History, the rules of a pack not added). A Rerail-like scope (`@rerail`) is still a third party's. A rule whose pack is gone is `From a rule pack`, with no publisher.
- **Warning.** `rerail packs add`, and set-up before its question, say Rerail has not reviewed the pack, and that its steer text reaches the coding agent.
- **Clashes.** Pack and rule ids are not namespaced; repositories add packs by id. A third party's pack sharing a pack id or rule id with Rerail's is left out with why, and `rerail packs add` puts it back and fails.
- **Set-up and updates.** Set-up fetches only Rerail's packs, but offers an installed third party's pack wherever it fits; `--packs` names it by package name (`@acme/rerail-pack-sql@1.0.0`). `rerail update` ends by updating each installed pack, a third party's included, to the newest version on its channel (or on `next`, for a pack the channel has no version of) that fits the active core (`rerail packs update`). A third party's new version runs as it is set once installed, as the version before it did. A pack from a folder or tarball is left alone, and one installed newer than the channel's (from `next`) is never moved to an older version.

</details>

## A repository's own rules

<a id="a-worktrees-own-rules"></a>

A repository can carry its own rules in `.rerail/rules/` at its top level, with no pack, install or attachment. New rules from `/rerail-create` go here; run `rerail rules move` to move existing rules kept on this computer into `.rerail/rules/`.

Each `.json` rule document or `.rerail` rule directly in that folder is one rule. Rerail reads each checkout's folder as pack `worktree`: a file in a clone's own checkout (not a linked worktree) runs in every checkout of the repository on this computer, committed or not; a file in a linked worktree runs in that worktree alone until it reaches a main checkout; and once committed, a file runs in every checkout of the branch on any computer. Only the top level's `.rerail/rules/` is read this way: a `.rerail` further down, such as `web/.rerail`, runs only when the top level's `.rerail/rerail.json` (or `.rerail/packs.json`) lists it, as a pack named for its path ([rule packs declared in the repository](repository-packs.md#the-file)). Each rule runs as it is set. A `.rerail` rule is read by the engine as a pack's is, in one short-lived process when a file in the folder or a file a rule includes changes, and is left out, with why, where the engine refuses it or it does what a pack's `.rerail` rule cannot do yet ([pack format](pack-format.md#rules-written-in-rerail)).

<details>
<summary>What it reads, settings, edits and file checks</summary>

A rule document is a `rerail.policy/v1` code rule or a conversation rule; no `pack.json` or `package.json` is needed. The pack is present for the whole checkout without being added. Rerail records each rule file it reads in the accepted main checkouts of the repository (a clone's own checkout, persisted from Git when recorded and automatically registered alongside any accepted linked worktree; in a bare clone, the primary worktree selected when a person starts Rerail — preferring the worktree on the bare repository's `HEAD` branch, never promoted automatically by a coding agent), and every other checkout on this computer (its worktrees and other clones) runs the recorded copy, committed or not, unless its own folder names that id, holds a broken file with the same name, or deleted or renamed that committed rule on its branch (or locally from its `HEAD`). Uncommitted rules in a main checkout and rules newly committed on main after a worktree branched off still spread to every worktree. A linked worktree's own files, a coding agent's included, run in it alone, as its branch's do, until merged and pulled into a main checkout. Where two clones hold the id, the copy of the one Rerail recorded first runs; that clone is also where `rerail rules import` writes a repository's rules. A recorded copy goes when no main checkout holds a file with its id any more, or when the clone that held it is gone from disk, and stays while its file does not load. It runs only while the checkout is started and its repository set up ([rule scoping](rule-scoping.md#start-and-stop)).

- **Rules.** Each starts on, in its document's mode. Title: its `title`, else its `description`, else its id. Group: "This repository's own rules". Settings name pack `worktree` and its rules by id: a checkout setting on the pack turns the folder off in that checkout; a repository setting applies to every checkout's own rules.
- **Edits.** Adding, removing or changing a file applies at the running session's next event; nothing else needs touching.
- **Checks.** Each file is checked on its own; a failing one is left out, with why. A file must:
  - be a regular file of at most 1 MiB (symbolic links are never followed, nor a symlinked `.rerail` or `rules` folder; a pipe is never opened), in a folder of at most 5,000 files and folders (past that the whole folder is left out, with why);
  - hold valid JSON without duplicate keys and a valid rule document, or, written in `.rerail`, a rule the engine reads and checks;
  - have an id unique in the folder (the first by file name keeps it) and absent from installed packs (the pack's rule wins);
  - compile, for a JSON code rule, unless refused only as `language-not-supported`.

  While the repository's `.rerail/rules/` pack is on, a team rule in `.rerail/rules/` wins over a computer-local library rule with the same id. An installed pack with id `worktree` loads instead of the folder.

</details>

<details>
<summary>Where it shows, and trust</summary>

- **Where it shows.**
  - Session footer: `R E R A I L ● 27 rules · worktree` while in force ([in-session surfaces](in-session-surfaces.md#what-the-footer-means)).
  - `rerail packs list`, in the checkout: its rules and left-out files, plus a `Not running:` line while Rerail is off there or the repository is not set up.
  - `rerail rules test <file>`: validates the file and runs the repository pass with no cases.
  - `GET /api/rule-packs?checkout=<path>` (`rule_packs_list`; MCP calls use the calling agent's checkout): the pack with publisher `worktree`, left-out files in `skipped`. `GET /api/repository/rules` for the checkout lists its rules as the pack's.
  - Dashboard, scoped to the checkout: in **Custom rules**, beside the rules on this computer. Never among packs to add, with no Remove pack. Overview names each left-out file with why. In a multi-checkout repository, rows show whether a rule came from the main checkout (`From main`) or this checkout (`This checkout`), and switches write this checkout's settings, not the repository's. The repository menu in the top bar opens each repository's checkouts (main checkouts and worktrees, with their branch and the rules only they hold); picking one scopes the dashboard (rules, settings, violations, sessions and rule activity) to it.
  - Steer note: `From this repository's own rules.`
- **Trust.** The folder comes from the working tree, so whatever a branch commits there runs in every started checkout of that branch and reaches the coding agent, and whatever a main checkout holds, committed or not, runs in every checkout of the repository on this computer. Rerail has not reviewed it, and an edit applies at once; code review of the branch is the check on what it says ([threat model, T3](threat-model.md#t3-prompt-injection-through-steer-text)). To keep a rule out of the repository's history while you try it, exclude the folder from Git (`.git/info/exclude`): in a main checkout it still runs in the repository's other checkouts here; in a linked worktree it stays there.

</details>

<details>
<summary>Upgrades and version compatibility</summary>

- **`rerail update` touches no repository files.** Updating Rerail never edits `.rerail/rules/`, `.rerail/packs.json`, or `.rerail/rerail.json` in any checkout or worktree. Existing rules keep running, and recorded copies in `checkout_rule_files` are recompiled with the active engine on load and never deleted on a version change.
- **Repository version manifest (`.rerail/rerail.json`).** A repository may declare the semver range of Rerail core versions its `.rerail/` configuration needs in an optional top-level `.rerail/rerail.json` (`{ "core": ">=0.4.0" }`), which from 0.3.2 may also list the packs it runs ([below](#packs-a-repository-lists)); [Repository rules and format upgrades](how-setup-works.md#repository-rules-and-format-upgrades)).
- **Downgrades and older Rerails.** Adding `checkout_rule_files` and `checkout_manifests` leaves the database schema floor (`PRAGMA user_version`) unchanged, so an older Rerail can still open the database safely. If a checkout or recorded row holds a rule document written for a newer Rerail without a manifest gate, an older Rerail skips that rule under its main checkout's path while the remaining rules keep running and the recorded row stays intact.
- **Future format changes (`rerail rules migrate`, planned).** Breaking rule-format changes are planned to ship with a dual-read release and an explicit per-repository `rerail rules migrate` committed through Git, updating `.rerail/rules/` and raising `.rerail/rerail.json`'s `"core"` minimum together ([Repository rules and format upgrades](how-setup-works.md#repository-rules-and-format-upgrades)).

</details>

## Packs a repository lists

A repository can list the packs it runs in `.rerail/rerail.json` (or the earlier `.rerail/packs.json`), by
published pack and exact version or by a folder in the repository, each for the whole repository or only the
`folders` it names, so every machine scanning a commit runs the same rules. The headless `rerail scan` reads it
([headless scan](headless-scan.md#packs-the-repository-lists)); sessions run the folders of rules it lists, and set-up
offers it ([design](repository-packs.md)). `rerail config check` says whether the configuration is valid without a
scan, and `rerail config migrate` moves a `.rerail/packs.json` into `.rerail/rerail.json`
([checking the configuration](repository-packs.md#checking-the-configuration)).

## Where a pack's rules live

Rule documents live only in the installed pack; the database holds people's decisions about them, by id.

Because those decisions name packs and rules by id, they apply to whatever version is installed now.

<details>
<summary>What the database holds, and what happens when packs change</summary>

Core reads each installed pack's `pack.json` and listed documents into memory, re-reading them when installed packs change; nothing copies them into the database. The database holds **attachments** (which packs and rules each repository adds), **settings** (`on`, `mode`, `suppressions`, option values in `config`) and **the library** (rules people write, or copy and edit).

| Case | What happens |
|---|---|
| A pack is upgraded | New documents apply once installed; settings and attachments keep applying by id. Added rules start with the pack's `on` and `mode`. Removed rules disappear; settings naming them do nothing. A `config` naming an option the document no longer declares stops that rule, with the reason, as any such `config` does. |
| A pack is downgraded | The same as an upgrade. |
| A pack is uninstalled | It leaves the catalog; repositories adding it report it as unavailable (`missing`). Settings and library copies stay, so reinstalling restores the configuration. |
| Two versions of a pack are installed | Only one can be. Rerail installs into `$RERAIL_HOME/packs` and reads only the `node_modules/rerail-pack-<id>` and `node_modules/@<scope>/rerail-pack-<id>` the packs folder's `package.json` lists, one version each. |
| Two packages hold one pack id | Rerail's own loads, else the first by package name; the other is reported as left out. Repositories add packs by id, so they run the one that loads. While Rerail's own is installed but left out, neither loads. |
| A pack's core range excludes the running core | Skipped and reported; repositories adding it report it as `missing`. |
| A person edits a pack's rule | The rule is copied into the library and added where the original is. The copy keeps the edit through upgrades; the original follows them. The original is switched off where the copy is added, whether the copy is saved in the dashboard or by a coding agent (`library_rules_upsert`, or `rerail rules show` then `rerail rules add`) ([copy on edit](rule-scoping.md#coding-agents)). Option values change through `config` settings instead. |
| `rerail rules export` / `import` | `rules.json` carries attachments and settings by id, never pack rules. Without the pack, its attachments are `missing` until it is installed. |

</details>

## Format

A pack is `packs/<id>/pack.json`, in the `rerail.rule-pack/v1` format, beside the rule documents it lists in `packs/<id>/rules/`. A rule document is a JSON document or a `.rerail` file ([Rules written in .rerail](pack-format.md#rules-written-in-rerail)), which runs through the `.rerail` runner: it takes the options its rules read, which settings give values as they do a JSON rule's, offers fixes with `fix` lines, and, as a port, names its tool's suppression comments with `suppress` lines.

A `.rerail` rule steers at the coding agent's edit, in the edit's own answer, where its check ends within the agent's wait for an edit's checks: 1 second in Claude Code, Codex and Cursor, 10 in OMP and Pi. Each checkout where a session works keeps its `.rerail` rules running in an engine session of its own, which made its first run over the whole checkout as the rules opened; a check after an edit reads again only the files that changed and reruns only the cross-file work their changes reach. So a rule that reads other files (a Django model's fields, a function another module marks deprecated) steers at the edit too, and so does a finding the edit causes in a file it did not write. A check that takes longer than the agent's wait steers at the end of the turn, which waits for it, or else at the next step; where the checkout's session is lost, edits wait for a run over the whole checkout ([Rules written in .rerail](reference.md#rules-written-in-rerail) in the reference has the timings and budgets).

Where each pack steers on a medium repository (about 600 files), by what its check after a one-file edit takes, measured with the engine's command line on Linux (4 cores, the engine on 2 threads; decisions 0728 and 0729). An agent's hook waits for a check whose last one ended at least 150 ms inside its wait. After the checkout's first run, or the first after its rules change, the session runs one check with nothing changed to measure what a check costs; an edit made before it ends steers at the turn's end, and the edits after it as the table says:

| Pack | Check after a one-file edit | Claude Code, Codex, Cursor | OMP, Pi |
|---|---:|---|---|
| `complexity` | 0.2 s | At the edit | At the edit |
| `typescript` | 0.5–0.6 s | At the edit | At the edit |
| `javascript` | 0.7–0.8 s | At the edit, or the turn's end when a check runs long | At the edit |
| `complexity`, `typescript` and `javascript` together | 0.8–1.06 s | At the turn's end, or the next step | At the edit |
| `django` | 3.4–4.0 s | At the turn's end, or the next step | At the edit |
| `python` | 13–17 s | At the turn's end, or the next step | At the turn's end, or the next step |

The other packs' checks are not measured on a repository of that size yet, and none of these on macOS or Windows. A checkout's first run reads every file (about 40 seconds for the `typescript` pack on that repository, about 2 minutes for `python`): edits made before it ends steer at the turn's end or the next step. Each checkout's session holds its rules' state in memory, about 1–1.6 GB for the JavaScript and TypeScript packs and 2.5 GB for `python` on that repository.

All of the daemon's `.rerail` work shares half the machine: every checkout's session and every run over a checkout. They take turns in one queue, so one engine computes at a time, on half the cores: a check waits for the run ahead of it, and Rerail waits for a check at an edit only when nothing else is queued. Their memory together stays within half the machine's, or `RERAIL_RR_MEMORY_MB` where it is set. Past it, the session no check used for longest, and none is using now, is ended: that checkout's edits steer at the turn's end, from a run over the whole checkout, until a later tool call finds room for its session again. On a 16 GB laptop three `python` checkouts of that size fit while no other run is going.

Every `pack.json` field, with an example, is in [pack-format.md, "pack.json"](pack-format.md#packjson); what every pack must prove is its [validation contract](pack-format.md#the-validation-contract).

## Matching

Rerail lists the checkout's files once, reads its dependency manifests, and matches every pack against them. No source text is read.

Each fitting pack comes back with its rule count (rules that start on), reason and the folder where set-up adds it.

<details>
<summary>Which files and manifests count, and how the folder is chosen</summary>

- **Files.** Under Git: `git ls-files --cached --others --exclude-standard`, less files deleted from the worktree and skip-worktree entries a sparse checkout leaves off disk. Outside Git: a walk of at most 200,000 files.
- **Left out.** Built-in ignored folders (`node_modules`, `dist`, `build`, `target`, `vendor`, `coverage`, `.venv` and the rest in the [reference](code-rule-dsl-reference.html#files-read)) at any depth (including source packages with those names, even when Git does not ignore them), and test-data folders (`fixtures`, `__fixtures__`, `testdata`, `test-fixtures`).
- **Manifests.** Remaining `package.json`, `requirements*.txt`, `pyproject.toml` and `composer.json` files, if regular files inside the repository of at most 1 MiB. Symlinked (Git lists them like any tracked file) or larger ones are skipped unread.

A language or framework pack goes in the folder holding all its matches (`web` when only `web/` has TypeScript; the whole repository when matches are spread). A repository pack goes in the whole repository.

</details>

## Function complexity

The `complexity` pack keeps functions small enough to read, test and change. Each `if`, loop, `catch`, `&&` or `||` adds a path through a function, and the pack flags functions with more than 6: cyclomatic complexity above 6, as in the Metrics-in-the-Loop study's feedback. The limit of 6 is the study's: a strict standard a repository chooses to adopt, not a verdict on its code. Only functions an agent's edit touches are checked; a repository that works to another limit can set the pack to Log or leave it off.

A finding names the function and number: `` CYCLOMATIC_COMPLEXITY src/grade.py:1: `grade` has cyclomatic complexity 8, over the ceiling of 6. Decompose it into smaller functions. ``

<details>
<summary>How complexity is counted</summary>

Complexity is one plus a function's decision points, as lizard 1.24.0 counts them minus its tokenizer defects, in Python, TypeScript, JavaScript, PHP, Blade, Rust, Vue and Java. Blade directives and Vue templates run in no function and are never scored; nor are test files.

- **`switch`/`match`** counts once however many cases, as slapkit scores a function. One difference (a default-only switch beside a cased one) is in the pack README.
- **Python** matches lizard for every function lizard reads correctly, checked function by function on jinja, click and marshmallow.
- **SQL** has no rule: no reference scores the SQL Rerail's grammar reads (pack README, "SQL").

</details>

`packs/complexity/README.md` has per-language counting, deliberate differences from lizard, the real-code comparison and the proving corpus.

### Using it like the study

The pack matches the study's C arm: same tool semantics, same limit, only the functions the agent changed.

1. **Add the `complexity` pack.** Set-up offers it for Python, TypeScript, JavaScript, PHP, Blade, Rust, Vue or Java source. Or run `rerail packs add complexity` in a checkout of the repository; elsewhere, install it with `rerail packs add complexity`, then `repository_attachments_set` (`PUT /api/repository/attachments`, body `{ "checkout": "<absolute path of a checkout>", "add": [{ "sourceKind": "pack", "sourceId": "complexity" }] }`, or `"repository": "<repository key>"` in place of `checkout`).
2. **Keep the default `ai-output` audit scope**, which reports only functions the agent changed.

<details>
<summary>Attachment rules, audit scopes and differences from the study</summary>

The attachment covers the whole repository unless the entry names a `folder`. A coding agent may add packs to its own repository at any time, in a call with no settings or removals; anything else here only before set-up, and afterwards a person does. Its rules start on.

A finding covers its whole function, so any touched line reports it. Under `touched-files` (`rerail settings --session <session-id> --scope touched-files`), every over-limit function in an edited file is reported, touched or not; `--scope ai-output` restores the default.

Differences from the study:

- **Timing.** Rerail checks after each edit and speaks only when a function is over the limit. The study measured after each turn that changed a file, and messaged even when nothing was over.
- **Content.** Study messages also urged simple, tested code; Rerail sends only the finding.
- **Coverage.** The T and CT arms' coverage feedback is not reproduced: it needs the agent's tests run under coverage each turn, and Rerail runs no tests.

</details>

## API

The daemon serves packs over HTTP; each call is also an MCP tool.

- **`GET /api/rule-packs`** (`rule_packs_list`): installed packs, plus `skipped` ones left out.
- **`GET /api/rule-packs/recommendations`** (`rule_packs_recommend`): installed packs fitting a target checkout.
- **`GET /api/rule-packs/published`** (`rule_packs_published`): the packs `rerail packs recommend` offers, installed or not: each published pack that fits this Rerail, with the installed version standing in where npm cannot give one or the one installed is newer; the dashboard's Add rule packs lists those not installed with the command that installs them.
- **`GET /api/rerail-rules`** (`rerail_rules_list`): each By Rerail rule's `packId`, the pack listing it, or `null`.
- **`PUT /api/repository/attachments`** (`repository_attachments_set`): adds packs to a repository, in a folder or whole. The first addition sets the repository up.

<details>
<summary>Response fields and scan limits</summary>

- **`GET /api/rule-packs`** gives each installed pack's version, `packageName`, `publisher` (`rerail` for Rerail's own, else the npm scope or unscoped package name) and rules. Each `skipped` entry has path, package name, version and why.
- **`GET /api/rule-packs/recommendations`** takes `repository` or `checkout`; MCP defaults to the calling agent's checkout. Each pack comes with rule count (rules that start on), reason and folder. If the checkout is not on disk, the repository's main checkout is scanned, else its most recently seen one. Scans block the daemon, so a checkout is rescanned at most once a minute; installs and removals show at once.
- **`GET /api/rule-packs/published`** takes `repository` or `checkout` too. Each pack comes with its version on npm, rule count (rules that start on), the version installed (`installedVersion`, null when it is not), and the reason and folder when it fits the checkout, matched locally from the same scan. The daemon of an installed Rerail reads npm, on a thread of its own, when a person asks and it holds no list or the one it holds is a day old: the first read waits for it, a later one gets the old list while the next is read. A coding agent's read gets only what is held. Each npm call stops after a minute; when npm gives no pack, `readAt` is null and `unread` says why, and a person's read asks npm again only five minutes later. Failed reads and the packs a read leaves out go to the daemon log. A checkout's daemon reads no npm and answers 503.

</details>
