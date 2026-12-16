# 0800. A repository's Rerail configuration is one file, `.rerail/rerail.json`, and one command checks it

Status: decided (2026-12-16) by a maintainer; built in PR #1695, but for the dashboard's and the API's refusal to add or remove a pack (item 4), which is part of the session design `docs/repository-packs.md` leaves to a later change. Extends 0797 §2 (the version manifest now also lists the packs) and moves where `docs/repository-packs.md` has a repository declare its packs.

## Intro

A repository's Rerail configuration is two files with two formats and two readers:

- `.rerail/packs.json` (`rerail.packs/1`, `docs/repository-packs.md`): the packs, the folders each judges and its option values.
- `.rerail/rerail.json` (0797 §2): the range of Rerail core versions the repository's `.rerail/` needs.

Three things follow from that.

1. Nothing answers "is this repository's configuration valid" short of a scan, which also fetches packs and judges files.
2. A tool outside Rerail that needs part of the answer before a scan parses the files itself: a hosted scanner reads the pack list to install each pack, and a review action reads `core` to choose the Rerail it installs. Each such parser holds its own copy of the format and of semver's prerelease ordering, and each has to change when the format does.
3. The settings a repository carries next (a rule's `on` and `mode`, which `docs/repository-packs.md` names as the step after packs) would need a third file or a second schema id.

The rule this follows is that document's: any machine runs the same rules for the same commit. A second reader of the format is a second machine that can disagree about a commit.

## Decision

1. **One file.** `.rerail/rerail.json` is the repository's configuration: the core range, and the packs.
   ```json
   {
     "core": ">=0.3.1-0",
     "packs": [
       { "id": "complexity", "version": "0.1.9", "config": { "ceiling": 50 } },
       { "id": "typescript", "version": "0.1.8", "folders": ["web", "admin"] },
       { "path": "packs/rerail" }
     ]
   }
   ```
   - `core` is required, as 0797 §2 has it.
   - `packs` is optional. Its entries are `rerail.packs/1`'s, read by the same code (`declaredPack` in `src/engine/catalog/packs-file/packs-file.ts`): a published pack by `id` and one exact `version`, or a pack in the repository by `path`, either with `folders` and `config`. Everything `docs/repository-packs.md` says of an entry, of what a scan and a session do with it, and of trust stands unchanged.
   - `"packs": []` says the repository declares its packs and has none. A file without the key says nothing about packs (item 3).
   - The file has no `schema` key. `core` is its version: a key added to the file later comes with a `core` that excludes the releases that do not read it, and 0797 §2 already checks `core` before it refuses a key it does not know. A second version marker could only disagree with the first.
   - The file stays at most 16 KiB (0797 §2). A 0.3.0 Rerail then always reads it as far as `core` and answers with the upgrade message, not with a size refusal.

2. **A file that lists packs excludes the releases that would not run them.** When `packs` is present, `core` must admit no release before the first that reads the key (`REPOSITORY_MANIFEST_PACKS_FLOOR`, `0.3.1`); a file that does is refused, naming the `core` to write. The range is written as the shipped packs write theirs, `>=0.3.1-0`, so the canary builds of that release are admitted. Rerail 0.3.0 knows the manifest and not the key: with this rule it says `This repository needs Rerail >=0.3.1-0 (you have 0.3.0). Run rerail update.` instead of refusing a key it does not know. A canary of 0.3.1 published before Rerail read the key (`0.3.1-canary.2` and earlier) satisfies `>=0.3.1-0` and does not read `packs`: it refuses the file for a key it does not know. That refusal is safe, since nothing runs without the packs, but it does not say to update.

3. **`.rerail/packs.json` is still read, for now.** A repository whose manifest has no `packs` key (or which has no manifest) declares its packs in `.rerail/packs.json`, exactly as today: every file already committed keeps its meaning. A tree with both `packs` in the manifest and a `.rerail/packs.json` is refused, naming both files: the pack list has one definition. When Rerail stops reading `.rerail/packs.json` is its own decision, no sooner than one release after this one (0797 §3: a format change ships with a release that reads both).

4. **One reader, one validity.** One function gives a tree's configuration (the working tree's, or a ref's for `--rules-ref`): the core check, the declared packs and the file they came from (`treeConfiguration`, `src/engine/catalog/repository-rules/tree-configuration.ts`). `rerail scan`, sessions (and so the API and the dashboard, which read a session's catalog), set-up and item 5 read the pack list through it, so the command and a scan cannot disagree about a commit. The manifest's own check (`checkRepositoryManifest`, which reads `packs` too) is the one every reader of `core` uses, `rerail packs list` and the gate on `.rerail/rules/` among them.
   - A `packs` entry the format refuses (a key it does not define, a version that is not exact, a pack named twice, a `path` or folder outside the repository) makes the manifest invalid, and an invalid manifest is 0797 §2's hard gate: sessions skip `.rerail/`, `rerail scan` fails, and the message names the file and the entry.
   - What the file cannot know stays where it is: a listed folder that is not in the tree, a pack npm cannot give, a pack that does not load, an option no rule declares. Those fail the scan, or are reported for a session, as `docs/repository-packs.md` describes.
   - Every message about a declared pack names the file that declared it (`.rerail/rerail.json`, `.rerail/packs.json`, or either after `<ref>:`). The dashboard's and the API's refusal to add or remove a pack, a later change of `docs/repository-packs.md`'s session design, will name it too.

5. **`rerail config check [--json] [--rules-ref <ref>] [--no-rules]` says whether the configuration is valid.** It reads through item 4's function and loads the repository's own rule files through the code a scan loads them with, so the command and a scan cannot disagree about a commit. Nothing is installed, no network is used, and neither the database nor the daemon is opened, so it runs on a fresh checkout before anything is set up. It exits `0` when the configuration is valid and `1` when it is not.
   - Checked, the configuration files: both files as items 1-3 read them; that `core` is a valid range and admits the running Rerail; that each `path` and each entry of `folders` is a folder of that tree reached through no symbolic link; that each repository pack's folder is one a pack is read from (`repositoryPackDirectory`'s refusals).
   - Checked, the rule files in the repository: `.rerail/rules/` and every `path` pack the configuration lists, JSON rule documents and `.rerail` files alike, loaded with the engine from the same tree as the rest (the working tree, or the ref with `--rules-ref`). A file that does not parse, does not compile, or is refused by its `.engine` version (0798) is a problem that names the file. So is a `path` pack's `config` that names an option none of its rules declares, or a value one of them refuses, as a scan refuses it. The rule files are loaded only once the configuration files are valid; where the engine cannot be loaded, that is a problem too: the command never says valid for rules it did not check.
   - `--no-rules` checks the configuration files only, for a caller that wants no rule loaded.
   - Not checked, since they need npm: the published packs. That npm has one at its version, that its core range admits the running Rerail, that its rules compile and that its `config` names options they declare are a scan's or a session's to check.
   - `--json` prints one `rerail.config/1` document. A pack entry has the fields the scan report's `packs` has (`rerail.scan/1`), so a tool reads one shape from both:
     ```json
     {
       "schema": "rerail.config/1",
       "valid": true,
       "ref": null,
       "core": { "range": ">=0.3.1-0", "running": "0.3.1", "satisfied": true },
       "packs": {
         "file": ".rerail/rerail.json",
         "files": [".rerail/rerail.json"],
         "list": [
           { "from": "npm", "id": "complexity", "packageName": "@neralabs/rerail-pack-complexity", "version": "0.1.9", "config": { "ceiling": 50 }, "file": ".rerail/rerail.json" },
           { "from": "repository", "path": "packs/rerail", "file": ".rerail/rerail.json" }
         ]
       },
       "rules": { "checked": true, "files": 14 },
       "problems": []
     }
     ```
     `core` is `null` without a manifest, and `packs` is `null` when the tree declares none in either file. `rules.files` counts the rule files loaded; `rules` is `{ "checked": false }` under `--no-rules` and when the configuration files were not valid, so a tool can tell a tree whose rules loaded from one whose rules were never read. When the configuration is not valid, `valid` is `false`, `problems` lists each as `{ "file", "message" }`, and `core` and `packs` hold what could still be read: a `core` the running Rerail is outside is reported with `satisfied: false`, so a tool that installs Rerail can read the range it needs.
   - A tool outside Rerail calls this command instead of parsing either file. That is what removes the second reader.

6. **`rerail config migrate` moves a repository to the one file.** It is run by a person in one checkout and committed through review; `rerail update` never runs it and never writes a repository's files (0797 §3).
   - It copies `.rerail/packs.json`'s entries, as written and in order, into `packs` of `.rerail/rerail.json`, and removes `.rerail/packs.json`.
   - Without a manifest it writes one with `"core": ">=0.3.1-0"`. With one, `core` is kept when it already admits no release before the floor; otherwise the command stops and names the `core` to write, since it does not rewrite a range someone chose.
   - It writes nothing unless the result is valid as item 5 checks the configuration files and fits in 16 KiB (the rule files are the same before and after, so item 5 says of them what it said before). With no `.rerail/packs.json` there is nothing to move and it says so.
   - It prints item 7's limit before it writes.

7. **The limit: a release before 0.3.0 reads neither the manifest nor its packs.** Scanning a migrated repository with one runs only `.rerail/rules/` and can pass with the packs missing: no file can gate a reader that predates the gate. So a repository migrates once every machine that scans it runs 0.3.1 or later, and this repository's own `.rerail/packs.json` stays as it is until the hosted check that scans it does.

8. **What does not go in the file.** A rule's `on` and `mode` are the next step and will be keys of this file, each with its own decision. What a deployment chooses for itself (which npm dist-tag of Rerail a service installs) is not a property of the repository and stays out.

9. **A folder keeps its own configuration, and the file above it references it.** In a monorepo whose folders have their own owners, each folder's owners choose its packs in a file inside it, and the owners of the file above decide which folders may do so.
   ```json
   { "core": ">=0.3.1-0", "packs": [ { "id": "python", "version": "0.3.0" } ], "configs": ["web", "services/billing"] }
   ```
   - `configs` lists folders, each a folder inside the folder of the file that lists it, under the rules a `path` follows (no `..`, no absolute path, no symbolic link on the way, distinct). Each must hold `.rerail/rerail.json`; a listed folder without one is a problem naming both. A top-level file with `configs` needs the same `core` as one with `packs` (item 2).
   - A referenced file has `packs` and may have `configs` of its own, each inside its own folder, so a team decides what it hands on below it. It has no `core`: one Rerail runs the scan, and its range is the root's. A `core` in a referenced file is refused.
   - Every path in a referenced file is relative to its folder and stays inside it: its `path` packs and its packs' `folders` name folders inside that folder. Its packs judge that folder (at their `folders`, or the whole folder), and its own `.rerail/rules/` run as that folder's rules, judging only that folder: a folder of rules the file lists, `<folder>/.rerail` at `<folder>`, read as any `path` pack is. It runs only when it holds a rule document (`.json` or `.rerail`): an empty `.rerail/rules/`, or one holding only other files, adds no pack. An entry that lists `<folder>/.rerail` as a `path` pack judging that folder alone (`{ "path": "web/.rerail", "folders": ["web"] }`, the pattern a repository listing it from the top level already has) is the same pack, kept once as that entry's; an entry that judges other folders is refused, naming both files.
   - A `.rerail/rerail.json` that no file references is not read, as before: adding one in a folder changes nothing until the owners of the file above list the folder.
   - One version of a pack, and one set of its options: a pack listed by more than one file must be at the same version and have the same `config` in each, else the configuration is refused naming both files. Each listing is its own attachment at its own folders. (A different `config` per listing needs a pack's options to be set per folder, which a scan's settings and set-up's do not do today; that is a later change.) A folder listed as a `path` pack by two files is refused too.
   - The top level wins. One rule id is one rule across the top level and every folder it references: a pack a referenced folder's file brings in (one it lists, or its own `.rerail/rules/`) with a rule whose id the top level's `.rerail/rules/`, a pack the top level's file lists, or a pack an earlier-referenced folder brings in already holds is refused, naming the folder's file, the rule and what holds it. A scan fails on it, `rerail config check` reports it, and a session leaves that pack out, saying why, and runs the top level's rule: a folder cannot turn off a rule of the top level's by reusing its id. Two packs whose ids are one (`a/b/.rerail` and `a-b/.rerail` are both `a-b-rerail`) are refused naming both, wherever they are listed. Both are read from the packs' files before any loads.
   - At most 256 configuration files are read for one tree, the top level's among them; a reference past them is a problem naming the file that lists it. At a ref, trees can reuse one subtree under many names, so a few kilobytes of objects would otherwise make the walk through `configs` exponential.
   - A referenced file the system will not read (no permission, removed between its check and its read) is a problem naming it, never an error out of the reader, so a session keeps running and `rerail config check --json` still prints its document. A `configs` entry, a `path` or a `folders` entry with a control character is refused, as one with `..` is.
   - `.rerail/packs.json` stays a root file: a folder's configuration is a `.rerail/rerail.json`, and a referenced folder holding a `packs.json` instead is a problem. At the top level, `.rerail/packs.json` with `configs` in a manifest that has no `packs` key is accepted: the top level's packs come from `.rerail/packs.json` (item 3), and the folders the manifest references are read as with `packs`.
   - Read from the same tree as the rest (the working tree, or the ref with `--rules-ref`), through item 4's function, so a scan, a session, set-up and `rerail config check` see the same configuration. Every message names the file it is about, so a problem in `web/.rerail/rerail.json` is reported against that file and its owners. In `rerail.config/1`, each pack entry names the file that declared it (`file`), and `packs.files` lists every configuration file read; a pack's `path` and `folders` there, and in a scan's report, are relative to the top level. A scan's report names the file that lists each `npm` and `repository` pack (`file`) too, so a pack two files list, which it reports once per listing, is told apart.

## Rejected

- **A new `.rerail/config.json`:** a release that knows `.rerail/rerail.json` would find neither a gate nor a pack list in the tree and pass a scan with the packs missing, unless a `rerail.json` were kept beside it, which is two files again. The name also collides with a pack entry's `config` and with the home's own configuration.
- **Keeping two files and adding only the command:** it removes the second reader and leaves two formats, two size limits and two validity rules, with rule settings then needing a third place.
- **A `schema` id in the manifest:** `core` already tells an older Rerail to update, and it is checked first. Two markers of one version can disagree.
- **Reading both files and merging them:** two definitions of one list, and a rule for which wins that every reader must share.
- **Leaving a stub `.rerail/packs.json` that older releases refuse:** it would make a release before 0.3.0 fail a migrated repository instead of passing it without its packs, which is the safer failure. It also keeps a second file every reader must recognise and someone must remove later, and the error an old release gives does not say to update. Item 7's order (update the scanners, then migrate) gives the same safety without it.
- **Raising the manifest's size limit to `.rerail/packs.json`'s 1 MiB:** Rerail 0.3.0 would refuse a large file by its size and never reach `core`.
- **Migrating during `rerail update`:** it writes into repositories without their owners asking (0797 §3).
- **Reading every nested `.rerail/rerail.json` without a reference:** a folder's owners could then add packs that judge their folder, or a vendored subtree's configuration would load, without the owners of the file above agreeing; the reference is that agreement, reviewed where the file above is.

## Checked

- `test/engine/catalog/repository-rules/repository-manifest.test.ts`: a manifest with `packs` reads to the same declared packs `.rerail/packs.json` gives for the same entries, in their order; `"packs": []` declares none, and a file without the key says nothing of packs; a `packs` entry the format refuses (a version that is not exact, a key it does not define, a pack named twice, a path outside the repository, a list that is not one) makes the manifest invalid and names the entry; a `core` that admits a release before the floor is refused naming the `core` to write, and one that admits none is accepted; a `core` the running Rerail is outside, 0.3.0 against `>=0.3.1-0` among them, answers with the upgrade message before `packs` or an unknown key is read; a file that lists packs past 16 KiB is refused unread.
- `test/engine/catalog/packs-file/packs-file.test.ts`: a listed folder that is not one, or is reached through a symbolic link, is refused naming the file that lists it.
- `test/engine/catalog/packs-file/checkout-packs.test.ts`: a checkout's sessions run the packs the manifest lists, naming that file, and see an edit to the manifest's `packs` at the next read; a checkout with only `.rerail/packs.json` runs as before (the file's existing cases); a checkout with both is refused and both files are named; a referenced folder's own rules run at that folder, and an edit to its file is seen at the next read; a referenced file added and one removed are seen at the next read; a folder's rule that reuses a rule id of the top level's leaves that folder's pack out, naming the folder's file, the top level's rule runs, and the folder's runs once the top level's is gone; a `.rerail/rules/` holding no rule document adds no pack and leaves nothing out; a reference with a NUL and a referenced file that cannot be read leave the packs out, with why, and nothing throws.
- `test/cli/headless-scan-packs.test.ts`: `rerail scan` runs the manifest's packs from the working tree and from `--rules-ref`, the same rules as from `.rerail/packs.json`, reports them in `packs`, and fails on a tree with both files, in the working tree and at a ref; in a monorepo whose top level references `web`, which references `web/api`, each folder's packs and own rules find only inside that folder, an unreferenced file in `admin` changes nothing, and one pack at two versions in two files fails naming both; each pack in the report names the file that lists it; a folder's rule that reuses a rule id of the top level's fails the scan naming the folder's file, in the working tree and at a ref; a folder whose `.rerail/rules/` holds no rule document scans, in the working tree and at a ref.
- `test/cli/config/config-cli.test.ts`: `rerail config check` exits `0` and `1` as item 5 says, with and without `--json` and `--rules-ref`, and installs nothing and opens no database (the Rerail home holds only what the test put there); its `rerail.config/1` document for a valid tree from either file, for a tree with no configuration, for a tree outside `core`, and for invalid ones (both files, a `core` admitting 0.3.0, a folder not in the tree, a `.rerail/packs.json` that does not parse); the rule files, table-driven from the working tree and from `--rules-ref`: a `.rerail` file with a syntax error, a JSON rule document that does not parse, one that is not a rule, a `.rerail` file whose `.engine` is newer than the running engine, and a broken file inside a `path` pack each exit `1` with the problem naming the file, `--no-rules` skips each (exit `0`, `rules.checked` false), and a `path` pack's `config` its rules do not declare is refused; a folder's own configuration, from the working tree and from `--rules-ref`: two levels of references read, each pack naming its file and `packs.files` listing every file, an unreferenced file not read, and a referenced folder without the file, one with only a `.rerail/packs.json`, a referenced file with `core`, a `path`, a `folders` entry or a reference leaving its folder, and one pack at two versions or with two `config`s in two files each refused naming the file; table-driven too: a folder's rule reusing a rule id of the top level's (and the command's words for it), two referenced folders whose rules share an id, two folder packs whose paths give one pack id, an entry for a folder's own rules judging other folders, a reference and a referenced file's `path` with a control character, and a referenced file over 16 KiB, each refused naming the file; a symbolic link at a folder's `.rerail` and at its file, refused alike in the working tree and at a ref; a referenced file the command may not read, a problem and not a crash; valid: a `.rerail/rules/` holding no rule document, the entry `{ "path": "web/.rerail", "folders": ["web"] }` beside `configs: ["web"]` as one pack, and `.rerail/packs.json` with `configs` in the manifest; and a ref whose trees reuse one subtree under many names, which stops past 256 files; `rerail config migrate` moves the entries as written and in order, writes `core` or keeps one, removes `.rerail/packs.json`, prints item 7's limit first, stops on a `core` it would have to rewrite, writes nothing for a result or a configuration that is not valid, and says when there is nothing to move.
