# 0807. A repository names its release channel, and one installer installs what it resolves to

Status: decided (2026-12-17) by a maintainer. Amends 0800: §1 gains the `channel` key and published packs without a
`version`, §2 gains a second floor, and §8 no longer keeps the channel out of the file.

## Intro

0800 made `.rerail/rerail.json` a repository's one configuration file, with `rerail config check` as the one reader
for a tool outside Rerail. Which Rerail runs a repository's scan still depends on who installs it:

- A developer's machine runs whatever `rerail update` installed, on the update channel that machine chose.
- The review action installs the newest release npm has in `core`, then adds packs at a dist-tag set by one of its own
  inputs.
- A hosted scanner pins a Rerail version in its image and parses the pack list itself to install the packs.

So one commit gets three different Rerails. Moving a repository from `latest` to `canary` means changing each
consumer's settings, not the repository. 0800 §8 kept the dist-tag out of the file as "a deployment's choice". In
practice each deployment chose differently for the same repository, so a scan's result depended on the deployment.

## Decision

1. **`channel` in `.rerail/rerail.json`.** It is optional and takes `latest`, `next` or `canary`: the npm dist-tags
   that core and every one of Rerail's packs publish under (`docs/distribution-model.md`, "Release channels").
   ```json
   { "core": "^0.3.3-0", "channel": "canary", "packs": [{ "id": "react" }, { "id": "complexity", "version": "0.1.9" }] }
   ```
   - `core` is still the compatibility range. `channel` picks a version inside it and never widens it.
   - Without `channel`, a file follows `latest`. A deployment can name another default
     (`--default-channel <channel>` on `rerail config resolve`, `rerail config install` and `rerail scan`). The
     default applies only to a file that names no channel, or to a repository with no file. A channel the file names
     always wins.
   - A published pack with `version` is pinned and runs at that version. A published pack without `version` follows
     the channel. A `path` pack is unchanged. `.rerail/packs.json` keeps requiring `version`, because releases that
     need one read it. A folder's own file (0800 §9) may list following packs, but has no `channel` of its own: like
     `core`, it is the top level's, since one Rerail runs the whole tree.
   - `rerail config check --json` (`rerail.config/1`) gains `channel` (the file's, or `null`). A following pack's
     entry has no `version`.

2. **A second floor.** A file that names a `channel`, or lists a published pack without `version` (its own, or one in
   a folder it references), must have a `core` that admits no release before 0.3.3, the first release that reads
   them (`REPOSITORY_MANIFEST_CHANNEL_FLOOR`). 0.3.2 was cut without this change. A merge after 0.3.3 is cut without it
   raises the floor to the next release. A file that breaks the rule is refused, naming the `core` to write
   (`>=0.3.3-0`). This is 0800 §2's rule for `packs`, for the same reason: 0.3.2 refuses `channel` as a key it does
   not know, and the floor turns that into `This repository needs Rerail >=0.3.3-0 (you have 0.3.2). Run rerail
   update.` The floor also means that the installer below never installs a core that cannot read the file it was run
   for.

3. **Resolution is one function** (`resolveConfiguration`, `src/setup/configuration-resolution.ts`). Every consumer
   uses it, and the result is exact versions only:
   - **Core** is the channel's dist-tag version if `core` admits it. Otherwise it is the newest published version that
     `core` admits and the channel admits: `canary` admits prereleases, while `next` and `latest` admit plain versions
     only. Without a manifest, any core is admitted.
   - **Each following pack** is the pack's version under the channel's dist-tag if its own core range
     (`peerDependencies["@neralabs/rerail"]`) admits the resolved core. Otherwise it is the newest of its versions the
     channel admits whose range does. This is the fit `rerail packs update` already applies (`fitsCore`).
   - **A pinned pack** keeps its version. Resolution checks that npm has that version and that its range admits the
     resolved core.
   - A version nothing satisfies, a package npm does not have, and npm being unreachable are each a problem naming
     the file, never an exception. The version is then `null`.
   - A headless scan and set-up resolve a following pack with this same function, with the core that runs as the
     core. A scan run by the core that `rerail config install` installed therefore takes the versions the install
     took.

4. **`rerail config resolve [--json] [--rules-ref <ref>] [--repo <dir>] [--default-channel <channel>]`** prints
   `rerail.resolve/1`:
   ```json
   {
     "schema": "rerail.resolve/1",
     "channel": "canary",
     "core": { "range": "^0.3.3-0", "version": "0.3.3-canary.4" },
     "packs": [
       { "id": "react", "packageName": "@neralabs/rerail-pack-react", "version": "0.3.3-canary.2", "pinned": false },
       { "id": "complexity", "packageName": "@neralabs/rerail-pack-complexity", "version": "0.1.9", "pinned": true }
     ],
     "problems": []
   }
   ```
   - The file is read through `treeConfiguration` whatever Rerail runs (`anyCore`). A `core` that leaves out the
     running Rerail is not a problem here, because this command is how a machine gets the Rerail that `core` admits.
     `core.range` is `null` without a manifest.
   - `packs` lists the published packs of every configuration file read, one entry per package. Packs kept in the
     repository need no install.
   - It exits `0` when every version resolved, and `1` otherwise. The document is printed either way.

5. **`rerail config install [--prefix <dir>] [--json] [--rules-ref <ref>] [--repo <dir>] [--default-channel <channel>]`**
   installs exactly what `config resolve` gives. `rerail install` is not used: that name already belongs to the
   command that connects coding agents.
   - Core goes into `<dir>/node_modules`, through the install `rerail update` uses (`NpmPackageRegistry.installVersion`):
     this machine's engine package is installed by name and held to the integrity core pins, and the registry
     signatures are checked. The published packs go into `<dir>/packs`, through `rerail packs`'s store
     (`npmPackStore`). Nothing runs an install script.
   - Without `--prefix`, `<dir>` is the Rerail home's folder for that core version, `versions/<version>`, where
     `rerail update` installs it.
   - What is already there at the resolved version is kept, and a pack the resolution no longer lists is removed. A
     second run with nothing changed installs nothing.
   - It prints the installed `rerail` (`<dir>/node_modules/.bin/rerail`), or with `--json`:
     `{ "schema": "rerail.install/1", "prefix", "bin", "packsPrefix", "resolve": <rerail.resolve/1>, "problems" }`.
     A resolution with problems installs nothing and exits `1`.
   - **The bootstrap** needs no Rerail on the machine: `npx -y @neralabs/rerail@<tag> config install`. The tag only
     has to name a Rerail that has the installer and reads the file: `canary` until 0.3.3 or later is on `latest`,
     then `latest`. The bootstrap only reads the file and installs. The core it installed runs the scan.

6. **Every consumer uses the installer and nothing else.** A developer's machine, the review action and a hosted
   scanner each run `rerail config install`, and run the scan with the `rerail` it prints. None of them parses
   `.rerail/rerail.json` or `.rerail/packs.json`, and none keeps its own setting for the Rerail version or the pack
   tag. Switching a repository between `latest`, `next` and `canary` is a one-line change to its file.

7. **`rerail config migrate`** keeps a `channel` the manifest names when it moves `.rerail/packs.json`'s entries in.

8. **This repository's own file moves last.** Rerail's `.rerail/rerail.json` takes `"channel": "next"` in a change of
   its own, merged once 0.3.3 is on `next`, not with this one. Until then:
   - An in-tree build reports package.json's 0.3.2, and the floor would make it refuse the checkout (the reason
     `^0.3.1 || ^0.3.2-0` admits 0.3.1 builds today).
   - A review action that reads `channel` would find no release on `next` inside `>=0.3.3-0`.
   - The review action at `1059fb8127` reads only `core` and ignores every other key. It installs the newest version
     npm has inside `core`, so before the first 0.3.3 canary it would find none.
   The order is: this change merges, and canaries `0.3.3-canary.N` carry the installer. The consumers move to
   `npx @neralabs/rerail@canary config install`. 0.3.3 is released to `next`. Then this repository's file names
   `"core": "^0.3.3-0", "channel": "next"`.

## Rejected

- **Keeping the channel per deployment (0800 §8):** the same commit runs a different Rerail in each deployment, and
  moving a repository means editing every deployment.
- **A dist-tag or range as a pack's `version`:** `version` stays exact, so a pinned pack runs the same bytes forever.
  Following a channel is written by leaving `version` out, and resolution turns it into an exact version.
- **Resolving to the channel's tag alone:** a channel's newest core can be outside `core` (`latest` behind a range
  that needs a later release), and a pack's newest version can need a newer core than the channel's. Falling back to
  the newest version that fits keeps a configuration that has an answer from failing.
- **An installer per consumer:** each would hold its own copy of the format and of the fit rules. That is the second
  reader 0800 removed.
- **Naming the installer `rerail install`:** that command connects coding agents (`--refresh`, `--remove`, `--agents`),
  and `rerail update` runs it. A bare `npx … install` would run it instead of the installer.

## Checked

- `test/setup/configuration-resolution.test.ts`, against a fake registry: each channel's core and following pack; a
  following pack whose channel version needs a newer core, which falls back to the newest that fits; a pinned pack
  kept; a version nothing satisfies, a pin whose range excludes the core, a core outside every tag, and a package npm
  lacks, each a problem and not an exception; the default channel applied only to a file that names none; a
  configuration that cannot be read.
- `test/engine/catalog/repository-rules/repository-manifest.test.ts`: `channel` and a pack without `version` read
  under a `core` that admits no release before 0.3.3, and refused under one that does, naming the `core` to write;
  0.3.2 answered with the upgrade message; the file read whichever Rerail runs (`null`); an unknown channel refused;
  a `channel` in a folder's own file refused; a pack without `version` refused in `.rerail/packs.json`.
- `test/cli/config/config-cli.test.ts`: `config resolve` from another folder with `--repo`, as JSON and as lines;
  `--default-channel` only where the file names none; the floor's refusal. `config install` into a temporary prefix
  from a fake npm registry: core, its engine and the packs at the resolved versions; a second run installs nothing; a
  dropped pack removed; a configuration that does not resolve installs nothing. `config migrate` keeps `channel`. A
  referenced folder's following pack under a `core` below the floor is refused.
- `test/cli/headless-scan-packs.test.ts`: a scan runs a following pack at the version for the running core, on the
  file's channel, else `--default-channel`, else `latest`.
