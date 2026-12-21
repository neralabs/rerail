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
   - `core` is the oldest Rerail that reads this file. Older ones refuse the file instead of misreading it. `channel`
     says which version runs, and that version must be inside `core`.
   - A published pack with `version` is pinned and runs at that version. A published pack without `version` follows
     the channel. A `path` pack is unchanged. `.rerail/packs.json` keeps requiring `version`, because releases that
     need one read it. A folder's own file (0800 §9) may list following packs, but has no `channel` of its own: like
     `core`, it is the top level's, since one Rerail runs the whole tree.
   - `rerail config check --json` (`rerail.config/1`) gains `channel` (the file's, or `null`). A following pack's
     entry has no `version`.

2. **One set of slots, filled in one order.** Resolution has three slots: `channel`, `core` and `packs`. Each is
   filled in this order, and no consumer decides anything else:
   1. what the file names;
   2. the caller's default: `--channel <latest|next|canary>`, else `RERAIL_CHANNEL` in the environment, for the
      channel slot;
   3. the built-in default: `latest` for the channel, any core, and no packs.

   `--channel` is a default for a file that names none, never an override: a channel the file names always wins. The
   commands that take it are `rerail config resolve`, `rerail config install` and `rerail scan`. `rerail update` and
   `rerail packs update` read the same slot. In a checkout whose file names a channel, both update on that channel.
   Otherwise `rerail update` takes `--channel` or `RERAIL_CHANNEL`, and `rerail packs update` takes `RERAIL_CHANNEL`
   or the channel `rerail update` recorded. When `rerail update --channel` differs from the file's channel, it says
   which one it used. `rerail update` runs `rerail packs update` with its channel as `RERAIL_CHANNEL`, so the packs
   follow core. Under a signed profile that restricts updates to a channel, the file's channel and `RERAIL_CHANNEL`
   are defaults, not requests: `rerail update` asks only for an explicit `--channel` and otherwise takes the
   profile's channel, saying when it set the file's aside, and `rerail packs update` keeps the recorded channel.
   `RERAIL_CHANNEL` is read only where the file names no channel; a value that is no channel is an error there, and
   set-up's configuration problem.

3. **A floor.** A file that names a `channel`, or lists a published pack without `version` (its own, or one in a
   folder it references), must have a `core` that admits no release before 0.3.3, the first release that reads
   them (`REPOSITORY_MANIFEST_CHANNEL_FLOOR`). 0.3.2 was cut without this change. A merge after 0.3.3 is cut without
   it raises the floor to the next release.
   - A file that breaks the rule is refused, with a message that names the line to write:
     `Write "core": ">=0.3.3-0" in .rerail/rerail.json.`
   - A command that writes the file (`rerail config migrate`) sets `core` to the floor itself when the file needs it,
     and says so: when it moves `.rerail/packs.json` in, and with nothing to move, for a file already on
     `.rerail/rerail.json` that names a `channel` or lists a following pack (its own, or one in a folder it references).
     Then it changes the value of `core` alone (the file is written back as indented JSON), and writes nothing unless
     the result is valid.
   - As with 0800 §2's floor for `packs`: 0.3.2 refuses `channel` as a key it does not know, and the floor turns that
     into `This repository needs Rerail >=0.3.3-0 (you have 0.3.2). Run rerail update.`
   - The installer below never installs a core that cannot read the file it was run for, except a canary of 0.3.3
     built before this change (`0.3.3-canary.1` and `.2`, from main before it merged). Those refuse the file for a
     key they do not know (`unrecognized key(s): "channel"`), never misread it, as 0800 §2 accepts for the canaries
     of 0.3.2. The channel's tag has moved past them. `0.3.3-canary.3` is the first with the installer: a consumer
     that needs it bootstraps from it or later, and a file that must keep the earlier canaries out writes
     `"core": ">=0.3.3-canary.3"`.

4. **Resolution is one function** (`resolveConfiguration`, `src/setup/configuration-resolution.ts`). Every consumer
   uses it, and the result is exact versions only:
   - **Channels are a ladder** (`CHANNEL_LADDER`). A package's version on a channel is the one under the first of
     these dist-tags it has: on `canary`, its `canary` tag, else its `next`, else its `latest`; on `next`, its `next`,
     else its `latest`; on `latest`, its `latest` only. A step is taken only where the tag above is missing, never
     because the version under it does not fit: that is an error. Some packs are never built on `canary` (they
     publish to `next` and `latest` only), and the ladder keeps a `canary` repository from having to pin them.
     `rerail.resolve/1` reports the tag each version came from (`from`).
   - **Core** is core's version on the channel. When `core` does not admit it, that is an error, never another step
     down the ladder: `The next channel is at 0.3.2, which this file's core (^0.3.3-0) doesn't admit. Change channel,
     or widen core.` (with `(its next version)` after the version when it came from a lower tag). Without a manifest,
     any core is admitted.
   - **Each following pack** is the pack's version on the channel. Its own core range
     (`peerDependencies["@neralabs/rerail"]`) must admit the resolved core, as `rerail packs update` checks it
     (`fitsCore`). Otherwise, or when the pack has no version on any step of the ladder, it is an error naming the
     pack.
   - **A pinned pack** keeps its version. Resolution checks that npm has it and that its range admits the core.
   - Each error is a problem naming the file, with the version left `null`, never an exception. A package npm does
     not have and npm being unreachable are problems too.
   - A headless scan and set-up resolve a following pack again with this same function, with the core that runs as
     the core. A scan run by the core that `rerail config install` installed takes the versions the install took for
     as long as the channel's tags do not move between the two; it installs the packs into a scratch home of its own,
     from npm's cache.

5. **`rerail config resolve [--json] [--rules-ref <ref>] [--repo <dir>] [--channel <channel>]`** prints
   `rerail.resolve/1`:
   ```json
   {
     "schema": "rerail.resolve/1",
     "channel": "canary",
     "core": { "range": "^0.3.3-0", "version": "0.3.3-canary.4", "from": "canary" },
     "packs": [
       { "id": "react", "packageName": "@neralabs/rerail-pack-react", "version": "0.3.3-canary.2", "pinned": false, "from": "canary" },
       { "id": "pytest", "packageName": "@neralabs/rerail-pack-pytest", "version": "0.3.4", "pinned": false, "from": "latest" },
       { "id": "complexity", "packageName": "@neralabs/rerail-pack-complexity", "version": "0.1.9", "pinned": true, "from": null }
     ],
     "problems": []
   }
   ```
   - The file is read through `treeConfiguration` whatever Rerail runs (`anyCore`). A `core` that leaves out the
     running Rerail is not a problem here, because this command is how a machine gets the Rerail that `core` admits.
   - `channel` is the filled slot. `from` is the dist-tag a version came from, `null` for a pin or a version not
     resolved. `core.range` is `null` without a manifest. `packs` lists the published packs of
     every configuration file read, one entry per package; packs kept in the repository need no install.
   - It exits `0` when every version resolved, and `1` otherwise. The document is printed either way.

6. **`rerail config install [--prefix <dir>] [--json] [--rules-ref <ref>] [--repo <dir>] [--channel <channel>]`**
   installs exactly what `config resolve` gives. `rerail install` is not used: that name already belongs to the
   command that connects coding agents.
   - Core goes into `<dir>/core`, through `NpmPackageRegistry.installVersion`, the npm install `rerail update` runs:
     this machine's engine package is installed by name and held to the integrity core pins, and the registry
     signatures are checked. It is installed into a staging folder beside `<dir>/core` and moved in only once the
     install and its checks pass; a failed one is removed, so it is never taken for an installed core. The published
     packs go into `<dir>/packs`, through `rerail packs`'s store (`npmPackStore`). Nothing runs an install script.
   - Without `--prefix`, `<dir>` is a folder of the Rerail home's own for the repository
     (`rerail-config-installs/<hash of its path>`), so two repositories never undo each other's packs. `rerail
     uninstall --delete-data` removes it with the rest of the home.
   - The packs lock of `<dir>` holds the whole install, so two runs into one folder take turns (one gives up after 25
     minutes); a staging folder a killed run left is removed by the next. What is already there
     at the resolved version is kept, and a pack the resolution no longer lists is removed. A second run with nothing
     changed installs nothing.
   - It prints the installed `rerail` (`<dir>/core/node_modules/.bin/rerail`), or with `--json`:
     `{ "schema": "rerail.install/1", "prefix", "bin", "packsPrefix", "resolve": <rerail.resolve/1>, "problems" }`.
     A resolution with problems installs nothing and exits `1`.
   - The documented install line is `npx -y @neralabs/rerail@canary config install`. It becomes `@latest` once 0.3.3
     is on `latest`. The bootstrap only reads the file and installs; the core it installed runs the scan.

7. **Every consumer uses the installer and nothing else.** A developer's machine, the review action and a hosted
   scanner each run `rerail config install`, and run the scan with the `rerail` it prints. None of them parses
   `.rerail/rerail.json` or `.rerail/packs.json`, and none keeps its own setting for the Rerail version or the pack
   tag beyond the channel slot's caller default. Switching a repository between `latest`, `next` and `canary` is a
   one-line change to its file.

8. **`rerail config migrate`** keeps a `channel` the manifest names when it moves `.rerail/packs.json`'s entries in,
   and sets `core` to the floor (item 3). With no `.rerail/packs.json` to move, it still sets `core` to the floor for a
   file that needs it, changing nothing else.

9. **This repository's own file moves last.** Rerail's `.rerail/rerail.json` takes `"channel": "next"` in a change of
   its own, merged once 0.3.3 is on `next`, not with this one. Until then:
   - An in-tree build reports package.json's 0.3.2, and the floor would make it refuse the checkout (the reason
     `^0.3.1 || ^0.3.2-0` admits 0.3.1 builds today).
   - `next` is at 0.3.2, which `^0.3.3-0` leaves out, so resolution would be an error (item 4).
   - The review action at `1059fb8127` reads only `core` and ignores every other key. It installs the newest version
     npm has inside `core`, so before the first 0.3.3 canary it would find none.

   The order is: this change merges, and canaries `0.3.3-canary.N` carry the installer. The consumers move to
   `npx -y @neralabs/rerail@canary config install`. 0.3.3 is released to `next`. Then this repository cuts over in
   one change:
   - Its file names `"core": "^0.3.3-0", "channel": "next"` and lists the packs `.rerail/packs.json` listed, which is
     removed (`rerail config migrate`, which keeps each pin). The complexity pack's pin is then dropped by hand, so it
     follows `next`; `packs/rerail` stays a path.
   - `reviewer.yml` and `reviewer-check.yml` move to the review action that installs through `rerail config install`,
     and lose `rerail_pack_tag`: the file's channel is the packs' channel.

## Rejected

- **Keeping the channel per deployment (0800 §8):** the same commit runs a different Rerail in each deployment, and
  moving a repository means editing every deployment. A deployment keeps one thing: the caller's default, for a file
  that names no channel.
- **A caller's channel that overrides the file:** two answers for one commit again.
- **Falling back to another version when the channel's is outside `core`:** a repository would silently run a
  version its channel never pointed at. The error says which of the two to change.
- **A dist-tag or range as a pack's `version`:** `version` stays exact, so a pinned pack runs the same bytes forever.
  Following a channel is written by leaving `version` out, and resolution turns it into an exact version.
- **An installer per consumer:** each would hold its own copy of the format and of the fit rules. That is the second
  reader 0800 removed.
- **Naming the installer `rerail install`:** that command connects coding agents (`--refresh`, `--remove`, `--agents`),
  and `rerail update` runs it. A bare `npx … install` would run it instead of the installer.

## Checked

- `test/setup/configuration-resolution.test.ts`, against a fake registry:
  - the channel slot, filled in order (the file's, then `--channel`, then `RERAIL_CHANNEL`, then `latest`);
  - exact versions for core, a following pack and a pinned pack, each with the tag it came from;
  - the ladder: a pack without a `canary` or `next` tag takes its `latest` on `canary`; core without a `canary` tag
    takes `next`'s, an error when `core` leaves it out; a pack whose `next` needs a newer core is an error, not its
    `latest`; `latest` takes `latest` only;
  - `rerail update`'s and `rerail packs update`'s slot, a signed profile's channel taking the file's and the
    environment's place;
  - the mismatch error when the channel's core is outside `core`;
  - the error naming the pack when its channel version needs another core, when it has no version on the channel,
    when its pin excludes the core, and when npm lacks it;
  - a configuration that cannot be read.
- `test/engine/catalog/repository-rules/repository-manifest.test.ts`:
  - `channel` and a pack without `version` are read under a `core` that admits no release before 0.3.3, and refused
    under one that does, naming the line to write;
  - 0.3.2 gets the upgrade message;
  - the file is read whichever Rerail runs (`null`);
  - an unknown channel is refused, as is a `channel` in a folder's own file and a pack without `version` in
    `.rerail/packs.json`.
- `test/cli/config/config-cli.test.ts`:
  - `config resolve` from another folder with `--repo`, as JSON and as lines;
  - `--channel` and `RERAIL_CHANNEL` only where the file names none, and the mismatch error's exit code and text;
  - the floor's refusal;
  - `config install` into a temporary prefix from a fake npm registry: core, its engine and the packs at the resolved
    versions; a second run installs nothing; a dropped pack is removed; a core whose signature check fails leaves
    nothing behind and is installed by the next run; a configuration that does not resolve installs nothing;
  - `config install` without `--prefix`, into a folder per repository in the Rerail home;
  - `config migrate` keeps `channel` and sets `core` to the floor, and writes nothing when a folder the manifest
    references is not valid; with nothing to move, it sets `core` alone for a file that names a `channel`, lists a
    following pack or references a folder that does, and writes nothing when the result is not valid;
  - a referenced folder's following pack under a `core` below the floor is refused.
- `test/cli/headless-scan-packs.test.ts`: a scan runs a following pack at the version for the running core, on the
  file's channel, else `--channel`, else `latest`.
