# Rule packs declared in the repository

Status: the design the Rerail owners settled in review. The headless `rerail scan` reads the file
as described here (`src/engine/catalog/repository-rules/tree-configuration.ts`, `src/engine/catalog/packs-file/`,
`src/cli/scan-packs.ts`), `config` included, and `rerail config check` says whether it is valid
([Checking the configuration](#checking-the-configuration)). Sessions
run the packs it keeps in the repository (`checkout-packs.ts`), and set-up offers the whole configuration ([Set-up](#set-up-and-a-repositorys-own-configuration));
the rest of the session design below is a later change.

## Problem

The packs a repository runs are machine state. `rerail scan --pack <id>` runs the version installed in that machine's
`$RERAIL_HOME/packs`, and a session runs the packs attached to the repository in that machine's database
(`rule_attachments`). Two machines can scan the same commit with different packs, or different versions of them: a
developer's laptop, a CI runner and a cloud runner all disagree as soon as one of them installs or updates a pack.

The decision this design follows: everything about a repository's rules is configured through `.rerail` in the
repository, which packs are enabled included, so any machine runs the same rules for the same commit. The repository's
own rules are already there (`.rerail/rules/`, [a repository's own rules](rule-packs.md#a-repositorys-own-rules)); this adds
the packs.

## The file

`.rerail/rerail.json`, beside `.rerail/rules/`: the repository's Rerail configuration, the range of Rerail versions
it needs (`core`, [Repository rules and format upgrades](how-setup-works.md#repository-rules-and-format-upgrades)) and
its packs (decision 0800):

```json
{
  "core": ">=0.3.2-0",
  "packs": [
    { "id": "complexity", "version": "0.1.9", "config": { "ceiling": 10 } },
    { "id": "typescript", "version": "0.1.8", "folders": ["web", "admin"] },
    { "id": "@acme/rerail-pack-sql", "version": "1.2.0" },
    { "path": "packs/rerail" }
  ]
}
```

- **`core`**: required. `core` is the oldest Rerail that reads this file; older ones refuse it instead of misreading
  it. A file that lists `packs` must admit no Rerail release before 0.3.2, the first that reads
  them there: `>=0.3.2-0` (the `-0` admits that release's canary builds). A file whose `core` admits an earlier one is
  refused, naming the `core` to write, so Rerail 0.3.0 and 0.3.1 answer `This repository needs Rerail >=0.3.2-0 (you
  have 0.3.1). Run rerail update.` instead of scanning without the packs. A canary of 0.3.2 built before Rerail read
  the key refuses the file for a key it does not know.
- **`packs`**: optional. `"packs": []` declares that the repository runs no packs; a file without the key says nothing
  about packs, and `.rerail/packs.json` is read instead (below). The file stays at most 16 KiB.
- **`channel`**: optional, `latest`, `next` or `canary` (decision 0807). It says which release channel the repository
  runs: core, and every pack listed without `version`, come from that channel
  ([resolving and installing](#resolving-and-installing)). A file that names none takes the caller's channel
  (`--channel`, or `RERAIL_CHANNEL`), else `latest`. A caller's channel never overrides one the file names.
  `rerail update` and `rerail packs update` in the repository update on the file's channel too. A file that names a
  channel, or lists a published pack without `version`, needs `"core": ">=0.3.3-0"`; one without it is refused with
  the line to write, and `rerail config migrate` writes it. A canary of 0.3.3 built before Rerail read the key refuses
  the file for a key it does not know. Only the top level's file has a `channel`, as only it has a `core`.

**`.rerail/packs.json`** is the earlier file, and is still read the same way: a repository whose `.rerail/rerail.json`
has no `packs` key, or which has no `.rerail/rerail.json`, lists its packs there, with the same entries under a
`schema` of `rerail.packs/1` (`{ "schema": "rerail.packs/1", "packs": [...] }`, at most 1 MiB). A tree that lists
packs in both files is refused, naming both: the pack list has one definition. `rerail config migrate` moves a
repository's packs into `.rerail/rerail.json` ([below](#checking-the-configuration)). Everything below holds of an
entry in either file; "the file" is the one that lists the packs.

- **`id` and `version`**: a published pack. `id` takes what `rerail packs add` and `--pack` take: a Rerail pack's id
  (`complexity` is `@neralabs/rerail-pack-complexity`) or any pack's package name. `version` is one exact version
  (`0.1.8`, `1.0.0-next.2`): no range, no dist-tag, since either resolves to different content as new versions
  publish. In `.rerail/rerail.json`, and in a folder's own file it references, `version` can be left out: the pack
  then follows the repository's channel. A scan, set-up and `rerail config install` run it at the version the
  channel gives for the core that runs: the channel's version when the pack's core range admits that core, otherwise
  the newest version on the channel whose range does. `.rerail/packs.json` always needs `version`.
- **`path`**: a pack kept in the repository: any folder in it, relative to the repository's root, such as a nested
  `.rerail` (`platform-clients-react/.rerail`). A folder holding `pack.json` (and optionally `package.json`) is the pack
  that file says. A folder without `pack.json` is its rule documents (`.json` and `.rerail`, as in `.rerail/rules/`): those
  in its `rules/`, or, without one, those directly in it, leaving out its own `rerail.json`, `packs.json`, `package.json` and `.rerail`,
  which are never rules. They run as one pack whose id is made from the path: lowercase,
  each run of other characters than letters and digits a dash (`platform-clients-react/.rerail` is
  `platform-clients-react-rerail`), with `pack-` before one that would start with a digit. It must stay inside the
  repository; a path with `..`, an absolute path or a symbolic link on the way, or among what the pack is read from, is
  refused. So is a pack with a pipe or device among those files, a file over 1 MiB, or more than 5,000 files and
  folders in its folder of rules; each file is read without blocking and without following a link, and why the pack
  is refused names the file without quoting it.
  The dashboard calls a folder without `pack.json` a custom pack and lists it under Custom, beside Custom rules,
  with no Remove pack, since this file lists it.
- **`folders`** (optional, on either kind): the folders the pack judges, each relative to the repository's root, as
  set-up's folder attachments are (the TypeScript pack on `web` only). Each follows the rules of `path`: inside the
  repository, no `..`, no absolute path, no symbolic link on the way, and a folder of the scanned tree. Left out, the
  pack judges the whole repository. A list keeps one entry per pack, so "names a pack twice" and one version per pack
  stand as written.
- **`config`** (optional, on either kind): option values for the pack's rules, option name to value
  (`{ "ceiling": 10 }`). Each option applies to every rule of the pack that declares it (`define.options`,
  [code rule options](code-rule-dsl-reference.html#options)), exactly as a rule setting's `config` for that rule over
  the whole repository would ([rule scoping](rule-scoping.md)); a rule that does not declare it is unchanged. Left out,
  every rule runs at its options' defaults. Its pack's README names the options a pack's rules declare.
- **No file**: nothing changes. A scan and a session choose packs as they do today (below).

**Only the top level's file counts, and the folders it references.** The repository's configuration is its top
level's `.rerail`: `.rerail/rules/`, `.rerail/rerail.json` and `.rerail/packs.json`. A `.rerail` further down the tree
is read only when that file lists it as a `path`, and then only as a pack, or when it references the folder in
`configs` ([below](#a-folders-own-configuration)); a `rerail.json` or `packs.json` no file references is never read. A
folder of rules the file lists judges the whole repository unless its entry gives `folders`, as any pack does
(`{ "path": "web/.rerail", "folders": ["web"] }`).

**The rule packs API marks them.** With a checkout, `GET /api/rule-packs` gives each pack the file lists by `path` a
`repositoryPath`, the entry's `path`, whether its folder holds `pack.json` or not; the dashboard lists those as the
repository's own. A published pack the file lists by `id` has none: it is installed on this computer as any other.

The file is refused, with the reason, when it is a symbolic link, not a regular file or larger than its limit, is not
JSON, has a key it does not define, names a pack twice, gives a published pack no exact version, lists a folder that
is empty, repeated, outside the repository or not a folder, or gives `config` that is not an object of options. Once
the packs are loaded, it is refused when an option in `config`
is one no rule of that pack declares, or a value a rule that declares it does not allow (its declaration's type, or
the rule's own checks with the value in place, such as a count's minimum of 1 for a ceiling of 0); the message names
the file, the pack and the option, and the value a rule refuses.

<details>
<summary>Why this shape</summary>

- One file, `.rerail/rerail.json`, with no `schema` key: `core` is its version. A key added to it later comes with a
  `core` that excludes the releases that do not read it, and Rerail checks `core` before it refuses a key it does not
  know, so an older Rerail says to update. `.rerail/packs.json`'s `schema` and `rerail.packs/1` stay the shape
  repositories already commit (this one's own `.rerail/packs.json` among them), still read as it is (decision 0800).
- `folders` is optional, so every file written before it keeps its meaning: each pack judges the whole repository. A
  reader that predates `folders` and ignores it runs such a pack on the whole repository, wider than the file says.
- `id` takes a package name as well as an id, as `rerail packs add` and `--pack` do: a third party's pack has no
  short id of its own, and a Rerail pack id is its package name's short form.
- `folders` is in the first version rather than later: without it the file cannot say what set-up writes today, and a
  repository moving to the file would have its packs widened to the whole repository, with new findings in folders
  never checked on the day it adopts the file. A pack's `match` and each rule's `scope` cannot say "this pack judges
  `web` and not `legacy`" when both hold the same language.
- `config` stays in `rerail.packs/1`, as `folders` did: it is optional, so every file written without it keeps its
  meaning, and a file with it is refused by a reader that predates it (an unknown key), never run at the defaults
  without saying so. A new schema id would add nothing a reader can act on, and would make every file in use move.
- `config` is per pack, not per rule: a pack's rules that share an option (the complexity pack's `ceiling`, one rule
  per language) take one value, and a repository need not list rule ids that a pack release may rename. An option
  no rule of the pack declares is an error rather than ignored, so a typo or a pack that dropped the option fails the
  scan instead of running the defaults.

</details>

### A pack's core range

A `path` pack with `pack.json` names the Rerail versions it is for in its `package.json`
(`"peerDependencies": { "@neralabs/rerail": ">=0.2.1" }`), as a published pack does. For a pack kept in the
repository, that range is read as semver reads it, prereleases included, and nothing more (decision 0809 §1):

- A release the range admits runs the pack. `>=0.2.1` runs on 0.2.7 and on 0.3.4 alike, so a team whose members
  update on different days keeps one range. Releases 0.3.0 to 0.3.3 refused such a range for a pack with `.rerail`
  rules; from 0.3.4 only a published pack is refused for admitting a release before 0.3.0, since `rerail packs update`
  gives it a newer version, and a pack kept in the repository has none.
- A release older than every version the range admits refuses the pack, saying to run `rerail update`.
- A release the range leaves out otherwise (`^0.2.1` on 0.3.4, or a range that is no range) refuses it, saying to run
  `rerail migrate`, whose `repository-packs` step writes a range that admits this release and every release the old
  one admitted (`^0.2.1` becomes `>=0.2.1`). It never writes `pack.json`: a release before 0.3.0 reads it with a strict
  schema.
- Each rule of the pack is then judged alone, as a rule in `.rerail/rules/` is: one the engine refuses is left out,
  named by its file with why, and the pack's other rules run. A rule whose `.engine` is newer than the engine says to
  run `rerail update`; a `.rerail` rule this release cannot read, in a pack whose range admits a release before 0.3.0,
  says to run `rerail migrate`, which ports it. A scan fails on a rule left out, as it does on a folder of rules'
  document; a session runs the rest and reports it.

### A folder's own configuration

In a monorepo whose folders have their own owners, each folder's owners can choose its packs in a
`<folder>/.rerail/rerail.json` of its own, which the file above it references (decision 0800 §9):

```json
{ "core": ">=0.3.2-0", "packs": [{ "id": "python", "version": "0.3.0" }], "configs": ["web", "services/billing"] }
```

- **`configs`** lists folders, each inside the folder of the file that lists it, under the rules a `path` follows. Each
  must hold a `.rerail/rerail.json`; one that does not, or holds a `.rerail/packs.json` instead, is a problem naming
  both files. A folder is referenced from one place: one that two files reference (`web` and `web/api` at the top
  level, and `api` in `web`'s file) is a problem naming both. A file without a reference in the file above is not read,
  so adding one changes nothing until the owners above list the folder.
- **A folder's file** has `packs` and may have `configs` of its own, each inside its own folder. It has no `core`: one
  Rerail runs the whole tree, at the top level's range, and a `core` there is refused. Every path in it is relative to
  its folder and stays inside it. Its packs judge its folder (at their `folders` inside it, or the whole folder), and
  its own `.rerail/rules/` run as that folder's rules, judging only that folder, when it holds a rule document
  (`.json` or `.rerail`). The top level's file may also list them, as `{ "path": "web/.rerail", "folders": ["web"] }`:
  that is the same pack, run once; an entry for them that judges other folders is refused, naming both files.
- **One version of a pack, and one set of options.** A pack listed by more than one file must be at the same version,
  with the same `config`, in each; otherwise the configuration is refused, naming both files. Each listing attaches the
  pack at its own folders.
- **The top level wins.** A rule id names one rule across the top level and every folder it references. A pack a
  folder's file brings in, its own rules among them, with a rule whose id the top level's `.rerail/rules/`, a pack the
  top level's file lists, or an earlier-referenced folder already has, is refused, naming the folder's file and the
  rule: a scan fails, `rerail config check` reports it, and a session leaves that folder's pack out (a published one
  leaves the checkout's catalog), says why, and runs the top level's rule. Two packs with one id (`a/b/.rerail` and `a-b/.rerail` are both `a-b-rerail`) are refused too.
- **At most 256 configuration files**, the top level's among them, are read for one tree; a reference past them is a
  problem. A reference, `path` or `folders` entry with a control character is refused, and a file Rerail may not read
  is a problem naming it.
- `.rerail/packs.json` at the top level works with `configs`: while the manifest has no `packs` key, the top level's
  packs come from `.rerail/packs.json`, and the folders the manifest references are read as well.
- Every message names the file it is about, so a problem in `web/.rerail/rerail.json` is reported against that file.
  `rerail config check --json` names each pack's file and lists every configuration file it read, and a scan's report
  names the file that lists each pack.

## `rerail scan` reads it

**One commit decides.** The scan reads its rules from one tree: `.rerail/rules/`, the file, every `path`
pack and every folder the file lists come from the working tree, or, with `--rules-ref <ref>`, all from that ref. A
change under review can then add, remove, edit or widen neither a pack nor a rule that judges it. Only the scan's
command line can set the file aside, with `--pack` (below).

**The file replaces the machine's choice.** When the file exists, the scan always uses a throwaway configuration: the
file's packs, each attached at its `folders` or the whole repository, and the tree's own rules, each rule starting
with its pack's `on` and `mode`, and with the options its pack's `config` sets. The home's attachments and rule
settings are not used, even where Rerail is set up in the checkout, so a developer's local scan reproduces CI exactly.
Every pack the file lists runs as it is set ([Trust](#trust)). Without the file, the scan is what it is today:
the home's configuration when Rerail is set up there, else the tree's rules plus each `--pack`. With the file and
`--pack`, the throwaway configuration holds the `--pack` packs in place of the file's (below).

**The options come from the same commit.** `config` is read with the rest of the file, so with `--rules-ref` the
ceiling or any other option is the ref's: a pull request that raises the complexity ceiling in its own
`.rerail` configuration is still judged at the base branch's. Where `--pack` sets the file aside, its `config` goes with
it: the `--pack` packs run at their rules' defaults.

**Published packs are fetched at their exact versions, separately from the home's installed packs.** npm uses
`--ignore-scripts`, the person's npm login and `--prefer-offline`, so a version npm has cached needs no network.
Completed installations are retained privately under the Rerail home's `rerail-scan-packs`, by registry and exact
versions, so repeated scans reuse the engine's descriptions of their rules instead of reading every pack cold.
Changing a version or its registry selects a different installation. Incomplete installs are never reused; packs
are still validated on every scan. Uninstall removes these retained installations.

There is no automatic eviction: each different registry or exact version set retains another installation and its
lock files until uninstall or manual clearing. To reclaim space, wait until no scans are using this Rerail home,
then remove its `rerail-scan-packs` directory. A damaged completed installation is not rewritten while another scan
might be reading it: the error names its exact folder to remove after scans finish. The next scan reinstalls the
requested versions.

The scan never installs into, or reads a pack from, the home's `packs` folder: that folder holds one version of each
pack for every repository on the machine, and a pack linked there from a folder can be edited in place. A session's
packs are untouched. Packs kept in the scanned repository are read from that scan's working tree or `--rules-ref`,
never reused from these retained installations.

**A listed pack that does not run fails the scan.** A pack npm cannot give (no such version, no read access, registry
unreachable), a `path` that holds neither a pack nor a rule document, a listed folder that is not a folder of the scanned tree, or a pack the
catalog leaves out (its core range, a clash, a rule that does not compile) is an error naming the pack and why, exit
`1`, never a scan that passes with its rules missing. For a folder of rules without `pack.json`, that includes a
folder that holds no rule document, and any one of its documents that does not load: the message names the document. That is how `--pack` treats a pack that is not installed today.
So is a `config` its rules do not declare or allow: the scan never runs a rule at other options than the file says.

**`--pack` replaces the file's packs.** `rerail scan --pack x` where the file exists runs only the `--pack` packs, each
the version installed in the Rerail home as without the file, and the tree's own `.rerail/rules/` (from the working
tree or `--rules-ref`); none of the file's packs run, and the file is not read. This is for experimental pack scans:
trying a pack, or a version of one, on a repository that lists its packs, without editing the file. Replacing rather
than adding keeps each scan's packs from one source, so the home's installed versions never mix with the file's pinned
ones and no rule is needed for a pack named in both. It does not weaken "one commit decides": the change under review
still cannot choose its packs, since `--pack` comes from the command that runs the scan, and the report says the file
was set aside (every pack `from: "home"`). Without `--pack`, the file decides. The first draft refused `--pack` here,
as the choice that could be loosened later; replacing is that loosening.

**The report names the packs.** `rerail.scan/1` gains a field, which its contract allows: `packs`, each pack the scan
ran with its `id`, `packageName`, `version`, `from` (`npm`, `repository` with its `path`, or `home` for one from the
home's configuration or `--pack`), its `folders` when the file gives them and its `config` when the file sets it. A
scan where `--pack` replaced the file's packs lists only `home` packs. Every rule keeps `source.packId`, so each
finding still names its pack.

## A session on a developer's machine reads it

A session in a started, set-up checkout whose tree lists packs, in `.rerail/rerail.json` or `.rerail/packs.json`,
runs the file's packs:

- **Attachments.** The file's packs are the repository's pack attachments for that checkout, at their `folders` or
  the whole repository, the way `.rerail/rules/` is attached without a row today. The database's pack attachments for
  that repository are not used while the file exists. Rule settings and library rules still apply by id,
  as they do across a pack upgrade.
- **Options.** The file's `config` applies to its packs' rules as in a scan, resolved by the same code
  (`declaredPackRuleConfigs`, `src/engine/catalog/packs-file/pack-config.ts`), so a session and a scan of one commit
  run every rule at the same options.
- **`path` packs** are read from the checkout's working tree, as `.rerail/rules/` is, and seen at the next event after
  an edit, to the file or to the pack. Each is attached at its `folders`, or the whole repository, without an attachment row (done:
  `listedPackCatalog`). A `path` pack's `config` is not applied in a session yet.
- **Published packs** come from a store of exact versions in the Rerail home (`$RERAIL_HOME/pack-versions/`, one
  folder per package and version), so two repositories that list different versions of one pack each run theirs.
- **Who fetches them** (settled in review). The daemon fetches a listed version of Rerail's own packs
  (`@neralabs/*`) into the store by itself, since Rerail publishes them: a branch that bumps one runs the
  same rules in a session as in CI. A third party's pack still waits for a person: `rerail packs add --repo <dir>`
  installs what the checkout's file lists, and set-up and `rerail start` offer to. So no branch, including someone
  else's pull request, makes the daemon run an npm install of a third party's package with the developer's login. A
  listed version not in the store is reported where a missing attachment is today (`rerail status`, the dashboard),
  and the other packs run.
- **Dashboard and API.** While the file exists, adding or removing a pack for the repository is refused with
  `this repository lists its packs in <file>`, naming the file that lists them; turning rules on or off and their
  modes work as today.

Without the file, a session runs what the database attaches, as today.

## Trust

Every pack the file lists runs as it is set, as an installed pack does: Rerail's own, a third party's, and a `path`
pack alike.

- A `path` pack counts as installed from a folder whatever its `package.json` says, `@neralabs/*` and a missing
  `package.json` included, and never passes as Rerail's. A folder of rules without `pack.json` is one pack, by its id
  (`platform-clients-react-rerail`).
- The file and every `path` pack are files in the repository. A pull request that changes them shows the change in its
  diff, and code review is the check on what they run. With `--rules-ref`, a change cannot choose the packs that judge
  it ([threat model, T3](threat-model.md#t3-prompt-injection-through-steer-text)).

## Set-up and a repository's own configuration

When set-up reaches a repository whose top level has a `.rerail` configuration (a rule document in `.rerail/rules/`,
or packs listed in `.rerail/rerail.json` or `.rerail/packs.json`), it says what that configuration holds and asks, before it asks to
scan the repository:

- **Yes, use this configuration** (`--answer use-config`): Rerail starts with that configuration and only it. The
  published packs the file lists are installed at their exact versions and added at their `folders`, with the option
  values their `config` sets as the repository's settings; the packs it keeps in the repository and `.rerail/rules/`
  run without being added. Set-up suggests no other pack and reads neither the code nor the lint config. A pack npm
  cannot give, or a version older than the one installed (set-up never downgrades a pack every repository uses), changes
  nothing: the question again, with why.
- **Scan instead to suggest packs** (`--answer scan`): set-up goes on as in a repository without one, asking before it
  reads the repository.

A file that cannot be read, or a listed folder that is not there, is named, and only scanning is offered. Each pack the
configuration keeps in the repository is read as a session will read it, on the Rerail the home runs ([a pack's core
range](#a-packs-core-range)): one that does not load is named with why, and only scanning is offered; a rule it leaves
out is listed with why, and the pack is offered with its other rules. A `.rerail`
further down the tree is not offered on its own: list it in the top level's file. Set-up runs at the repository's top
level; a nested folder is not a repository of its own.

## Checking the configuration

`rerail config check [--json] [--rules-ref <ref>] [--no-rules] [--repo <dir>]` says whether the repository's configuration is valid,
reading it as a scan and a session do, and exits `0` when it is and `1` when it is not. It checks both files as above
(`core` a valid range that admits the running Rerail, the entries, every `path` and `folders` entry a folder of the tree
reached through no symbolic link), then loads the repository's own rule files with the engine, as a scan loads them:
`.rerail/rules/` and every `path` pack, JSON rule documents and `.rerail` files alike. A file that does not parse, does
not compile or is refused by its `.engine` version is a problem naming the file, and so is a `path` pack's `config`
that names an option none of its rules declares, or a value one of them refuses. `--rules-ref <ref>` checks the tree
at that ref; `--no-rules` checks the two files only. It installs nothing, uses no network, and opens neither the
database nor the daemon, so it runs on a fresh checkout before Rerail is set up. The published packs are left to a
scan or a session, since only npm can give them, except that on Rerail 0.3.0 and later `config check` warns offline
about any `@neralabs/*` pack pinned to a version published before 0.3.0.

`--json` prints one `rerail.config/1` document: `valid`, `ref`, `core` (`range`, `running`, `satisfied`; `null`
without a manifest), `packs` (`file`, the top level's file that lists packs; `files`, every configuration file read,
the top level's first and each referenced folder's after it; and `list`, each entry with the fields a scan report's
`packs` has and the `file` that lists it; `null` when the tree lists none), `rules` (`{ "checked": true, "files":
<count> }`, or `{ "checked": false }` under `--no-rules` or when the two files are not valid), `problems` (each
`{ "file", "message" }`), and `warnings` (each `{ "file", "message" }`, such as pre-0.3.0 pinned Rerail packs). A `core` the running Rerail is outside is reported with `satisfied: false`, so a tool that
installs Rerail can read the range it needs. A `--rules-ref` that names no commit in the clone (unknown, or not
fetched in a shallow clone) prints a document with `valid: false`, nothing read, and one problem whose `file` is empty
and whose message names the ref, and exits 1. A tool outside Rerail calls this command rather than parsing either file.

`rerail config migrate [--dry-run] [--every-scanner-updated] [--add-home-packs] [--repo <dir>]` moves the entries of
`.rerail/packs.json`, as written and in order, into `packs` of `.rerail/rerail.json`, and removes `.rerail/packs.json`.
`rerail update` never runs it: a person runs it in one checkout and commits the change through review.

- **`core`.** Without a manifest it writes `"core": ">=0.3.2-0"`. A `core` that already admits no release before 0.3.2
  is kept; one that admits an earlier release (`>=0.3.0`, `^0.3.1`, written for the version manifest alone) is set to
  `>=0.3.2-0`, and the command says what it was: a file that lists packs is read by no release before 0.3.2, and
  `core` is the oldest Rerail that reads the file. A `channel` the manifest names is kept, and with one, a pack without
  `version`, or a folder it references that lists one, `core` is set to `>=0.3.3-0` in the same way. With no
  `.rerail/packs.json` to move, a manifest that needs the floor gets `core` alone set to it; no other value changes,
  and the file is written back as indented JSON.
- **A move that stopped.** The command writes `.rerail/rerail.json` first (a temporary file renamed over it) and
  removes `.rerail/packs.json` last. A run cut short between the two, a removal that failed, or a merge that brought
  `.rerail/packs.json` back leaves both files listing the same packs, which every Rerail from 0.3.2 refuses: the next
  run removes `.rerail/packs.json` and changes nothing else. Two files that list different packs are refused, naming
  the entries only one of them lists. A temporary file a cut-short write left beside `.rerail/rerail.json` is removed
  by the next write. A second run with nothing left to do changes no byte.
- **What it refuses.** It writes nothing unless the result is valid as `rerail config check --no-rules` judges it (it
  loads no rule file) and fits in 16 KiB, and says why: a `.rerail/packs.json` no Rerail reads (a comment, a trailing
  comma, a byte order mark, a key the format does not define, a pack listed twice, a version that is not exact), a
  `path` that is not in the tree (naming the folders holding a pack that no entry lists, for a folder renamed since),
  a `.rerail` that is a symbolic link (no Rerail reads a configuration through one), a `core` the running Rerail is
  outside, and a file or folder this user may not write. Nothing is changed by a refusal.
- **Who scans the repository.** Rerail 0.2.x and earlier read neither `.rerail/rerail.json` nor the packs it lists:
  once `.rerail/packs.json` is gone they scan the repository with `.rerail/rules/` alone and pass without its packs,
  and no file can gate a reader that predates the gate. Rerail 0.3.0 and 0.3.1 stop with `needs Rerail >=0.3.2-0`. So
  a move that removes `.rerail/packs.json` is written only with `--every-scanner-updated`, the person's word that every
  machine and CI job that scans the repository runs Rerail 0.3.2 or later (0.3.3 with a `channel`); without it the
  command says so and writes nothing. It names each workflow under `.github/workflows/` that installs an earlier
  `@neralabs/rerail@<version>`. Until then, keep `.rerail/packs.json`: every release reads it.
- **`--dry-run`** prints what the command would say and the unified diff of each file it would write or remove, and
  writes nothing.
- **This machine's packs.** The packs a person's Rerail runs in the repository by its own choice (attached by set-up,
  `rerail packs add` or the dashboard, kept in the Rerail database) are not in either file: a session runs them beside
  the file's packs, other machines and CI do not, and a scan of a repository that lists its packs in a file does not
  run them. The command names each one that no file lists, so a move drops none silently, and leaves them where they
  are. `--add-home-packs` lists them in `.rerail/rerail.json` for everyone, following the channel and at the folders
  each is attached at; installed versions appear only in the output, never as new pins. Existing explicit version
  pins and configuration are kept. Following packs require `core >=0.3.3-0`. A pack installed from a folder or tarball
  on this machine, or no longer installed, stays this machine's. Writing shared following packs with `--add-home-packs`
  (including creating a new manifest in a rules-only repository) requires `--every-scanner-updated` for the `0.3.3`
  reader floor.
- **Pins from before 0.3.0.** A Rerail pack pinned at a version published before 0.3.0 is named: Rerail 0.3.0 and
  later refuse such a pack when its rules were written for an earlier Rerail.

`rerail migrate` runs the same plan as its configuration step ([upgrading](upgrading.md)), with `--repository-files`
for `--every-scanner-updated` and `--choose configuration.home-packs=add` for `--add-home-packs`.

`rerail config check --json` also reports `channel`: the one the file names, or `null`. A pack that follows the
channel is listed without `version`.

## Resolving and installing

To install the Rerail a repository's file names, run this in the repository:

```sh
npx -y @neralabs/rerail@canary config install
```

It becomes `@latest` once Rerail 0.3.3 is on `latest`. It prints the `rerail` it installed, which runs the scan.

`rerail config resolve [--json] [--rules-ref <ref>] [--repo <dir>] [--channel <channel>]` gives the exact Rerail the
configuration runs (decision 0807). The channel is the one the file names, else `--channel`, else `RERAIL_CHANNEL`,
else `latest`. A package's version on a channel comes from the first dist-tag it has on that channel's ladder:
`canary`, else `next`, else `latest` on `canary`; `next`, else `latest` on `next`; `latest` only on `latest`. So a
pack never built on `canary` still runs on a `canary` repository, at its `next` or `latest` version, and `from` in
the output says which. Core is its version on that channel, and `core` must admit it: otherwise the command says
`The next channel is at 0.3.2, which this file's core (^0.3.3-0) doesn't admit. Change channel, or widen core.`
A pinned pack stays at its version. A pack without `version` is at its version on the channel, and that version's
core range must admit the core, or the command names the pack. A version that does not fit is never passed over
for one further down the ladder. The file is read whatever Rerail runs the command: it
is how a machine gets the Rerail `core` admits. `--json` prints `rerail.resolve/1`:

```json
{
  "schema": "rerail.resolve/1",
  "channel": "canary",
  "core": { "range": "^0.3.3-0", "version": "0.3.3-canary.4", "from": "canary" },
  "packs": [{ "id": "react", "packageName": "@neralabs/rerail-pack-react", "version": "0.3.3-canary.2", "pinned": false, "from": "canary" }],
  "problems": []
}
```

`core.range` is `null` without a manifest. `packs` lists every published pack the configuration files list, once
each. Each error above, a package npm does not have, or a file that is not valid is a problem
(`{ "file", "message" }`). Its version is then `null`, and the command exits `1`.

`rerail config install [--prefix <dir>] [--json]`, with the same options, installs what `config resolve` gives. Core
and this machine's engine package go into `<dir>/core`, through the npm install `rerail update` runs (the engine held
to the integrity core pins, the registry signatures checked), staged beside it and moved in only once that passes.
The published packs go into `<dir>/packs`. No install script runs. Without `--prefix`, `<dir>` is a folder of the
Rerail home's own for the repository, in its `rerail-config-installs` folder. What is already there at its version is
kept, so a second run installs nothing. Two runs into one folder take turns; one gives up after waiting 25 minutes. The command prints the installed `rerail`,
`<dir>/core/node_modules/.bin/rerail`, or `rerail.install/1` with `--json` (`prefix`, `bin`, `packsPrefix`, the
`resolve` document, `problems`). The installed core then scans. A scan resolves each following pack again, with the
same function for the core that runs, so it takes the versions the install took while the channel stays where it was.

## What it changes for existing installations

Nothing without the file. A repository that adds it changes what its scans run, and once sessions read it, what its
sessions run; its database attachments stay and apply again if the file is removed. Files already committed in the
`rerail.packs/1` shape keep working unchanged: `folders` and `config` are optional, and without them a pack judges the
whole repository with its rules at their defaults, as before.

Rule settings stay in the database, and a scan with the file does not use them: every listed pack runs at its own
starting `on` and `mode`, so the only way past one noisy rule in CI is dropping its pack. A pack's options are the
exception: `config` sets them in the file. Moving `on` and `mode` into `.rerail` is therefore the next step after this
one, so that a repository's tuning reaches every machine as its packs do.

## The change

On for everyone: the headless `rerail scan`, sessions and set-up read the file without a variable.

1. This note.
2. `rerail scan` reads the file as above, `folders` included, with tests: two fresh Rerail homes scanning the same
   commit run the same rules; changing the file changes the next scan's rules; a file that cannot be parsed is a clear
   error; the report names every rule's pack; a pack with `folders` judges only those folders; this repository's own
   committed file reads as it is.
3. Docs ([headless scan](headless-scan.md), [rule packs](rule-packs.md), [internal testing](internal-testing.md)) and a
   changelog entry.

Next, each its own pull request: sessions reading the file (the version store, the daemon's catalog per checkout, its
fetching of `@neralabs/*` packs, the dashboard's refusal, the file's `config` as rule settings), then `on` and `mode`
settings in `.rerail`.

## Decisions

Settled in review of the first draft:

- `--pack` when the file exists: first refused; now it replaces the file's packs, for experimental pack scans.
- Sessions: the daemon fetches Rerail's own `@neralabs/*` packs by itself; a third party's pack waits for a person.
- `folders` per entry: in the first version, optional.
- A scan with the file ignores the home's rule settings; moving rule settings into `.rerail` is the next step.
- The file keeps the `schema: "rerail.packs/1"` shape already in use.
- A pack's options are set on its entry (`config`), in `rerail.packs/1`.

Settled for nested `.rerail` folders:

- A folder holding rule documents and no `pack.json` is a `path` pack, with an id made from its path.
- Set-up uses the top level's `.rerail` configuration, and only it, when the person says so; it asks before it offers
  to scan.
- A nested `.rerail` is ignored unless the top level's file lists it, and paths in that file are relative to
  the top level. A session started in a nested folder still takes its rules from the top level's configuration.
