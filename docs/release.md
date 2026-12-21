# Releasing Rerail

How core and the engine packages it depends on are built, versioned and published. Rule packs release separately; see
[pack-format.md](pack-format.md#release).

## Release

Each night that what core ships changed on `main`, a `<next>-canary.<N>` build is published to `canary`, and a
maintainer can publish one at once ([Automatic canary builds](#automatic-canary-builds)). The release journeys run on
every canary, and only a canary that passes them is sent to the downstream consumers. Merging the Release pull request
tags a plain version; the tag builds, checks and publishes core and its six [engine packages](#engine-packages) to
`next`, once a canary of the same core passed the journeys and a person approved the publish
([Before publishing to next](#before-publishing-to-next)), and the packs publish to `next` beside it. That plain
version is the promotable release candidate: once it is tested, a person promotes it to `latest`
([Before promoting](#before-promoting), [Promoting](#promoting)), and `main` stays open throughout:

canary → release journeys pass → downstream consumers; a passed canary's core + a person's approval → `next`;
`next` → release journeys on the set npm holds + a person's approval → `latest`.

### Build

`.github/workflows/release.yml` builds the seven packages the updater installs from, core and one engine package per
operating system and processor, via `.github/workflows/package.yml`, and test-installs them on each platform before
publishing. An engine, tray program, engine tool or GPU kernels package that `main`'s runs already built from the
tag's inputs is reused, not built again: `release-canary.yml`'s artifacts from its runs on `main`, and the engines
`ci.yml` built on a push to `main` ([Automatic canary builds](#automatic-canary-builds), **Engines CI built**; never a
pull request's run), each verified by its zip digest and `SHA256SUMS`. Every check and smoke below runs on a reused one
as on a built one.

<details>
<summary>Build and check steps</summary>

1. Compile the native kernel for macOS, Linux glibc and Windows MSVC, on arm64 and x64
   (`scripts/build/release-engine.mjs`: the library only, not the engine's developer tool `rerail-engine`).
   - Linux builds against glibc 2.17 and its libstdc++ with napi-rs's cross toolchain, the C and C++ compiled against
     that sysroot's headers. A kernel needing glibc newer than 2.28, or leaving a symbol unresolved for the loading
     machine, is rejected (`scripts/check/check-linux-engine.mjs`). CI's build job builds the Linux x64 kernel the
     same way, so a pull request that breaks this fails there first.
   - A Windows kernel importing the Visual C++ runtime is rejected. The kernels link it statically, so a clean Windows
     install needs no redistributable.
   - Beside each kernel, the tray icon program for the same system (`scripts/build/release-tray.mjs`). On Linux it is
     built for musl and must be a static binary; on Windows it is checked for the Visual C++ runtime as the kernel is.
2. Smoke-test native loading and device storage on each host.
3. Compile the fixed GPU kernels ahead of time for every target a release ships (decision 0645), without a GPU:
   Metal's tiers on macOS, CUDA's (NVRTC 13, and 12 for the V100) and AMD's (ROCm's hiprtc) on Linux, CUDA's on
   Windows. Each job ships one GPU kernels package (decision 0651), packed at core's version beside the engine
   packages ([GPU kernels packages](#gpu-kernels-packages)).
4. Build the runtime and bundled UI. Pack the six engine packages from the six `native/*.node` files and their tray
   programs, which fails if one is absent, then pack core against them, so core pins each one's version and integrity
   ([Engine packages](#engine-packages)).
5. Install core's tarball and the runner's engine package into a scratch prefix; check `rerail --help`, the bundled UI
   and `nativeHealth()`.
6. On Windows x64, Linux x64 and macOS arm64, install it as a user would and exercise the managed runtime:
   `scripts/host/windows-install-smoke.ps1` on Windows, the environment matrix's `scripts/host/azure/guest.sh` through
   `matrix.mjs local` on Linux and macOS. Each serves the seven tarballs from a registry of its own, as npmjs will,
   and fails unless the managed install holds that machine's engine package and no other. Nothing publishes unless
   all three pass.

</details>

### Release pull request

`.github/workflows/release-pr.yml` refreshes the **Release** pull request on every push to `main`. It also carries the
rule pack bumps ([docs/pack-format.md](pack-format.md#release)).

- **Bump:** if anything core ships changed since the last `v<version>` tag, it bumps to the next patch (`0.1.0` →
  `0.1.1`) and writes its `CHANGELOG.md` section.
- **Core ranges:** a pack it releases that an older core cannot load has its core range raised to leave those cores
  out, once core is at the release that first loads it. Each released core from 0.1.5 loads the pack itself, with the
  loader `rerail packs update` runs and the `validateCodeRule` it exports (`acceptedFloor` in
  `scripts/release/core.mjs`), so any rule it refuses counts, a rule written in `.rerail` that reads a library relation
  it lacks included. So does what `core.mjs` maps to the release that first reads it, all that counts for the cores
  before 0.1.5: a rule held off, a rule in a language or with an ast rule key added since, a rule written in `.rerail`
  and a rule's `dimensions`, a pack's `languages` and a rule's `tags` (`PACK_FIELD_SINCE`, `TAG_SINCE`). The range leaves out every core before the newer of the two. The description lists each
  raised range, and the run log names what each core refuses. The release run checks the packed pack again
  ([pack-format.md](pack-format.md#release), step 2), since it can pack a later commit.
- **Merge:** tags the merge commit `v<version>`, which starts `release.yml`. Core and the packs publish to `next`.

<details>
<summary>Exact bump and tag details</summary>

- The bump changes the root entries of `package.json` and `package-lock.json`. The `CHANGELOG.md` section comes from
  the unreleased lead and pending `.changelog/` entries.
- The core range is raised in the pack's `package.json` and in `package-lock.json`, by the rule the pack validation
  judges it by (`scripts/release/core.mjs`). A pack that needs it and has no changeset is not released, so it is
  named in a warning and left alone: add a changeset for it. Only a plain `>=<version>` range is rewritten, since a
  raise replaces the whole range: a released pack with an upper bound or alternatives in its range stops the run, to be
  raised by hand, and one that is not released is named in the same warning.
- A pack released while core stays older than the release that first loads it, because core is left out of the pull
  request, is named in a warning not to merge: published so, no released Rerail could load it.
- The tag is pushed with the `neralabs-ci` app's token.
- **Anything core ships:** every path except packs, documentation, CI, changesets and pending changelog entries, tests,
  fixtures, corpora, benchmarks, development and release scripts, and repository files npm does not pack. The `.rerail`
  rule library under `docs/rule-syntax/lib/` ships with core, so it counts. `package-lock.json` counts only when more
  than its pack entries moved (`NOT_SHIPPED` and `SHIPPED_FROM_NOT_SHIPPED` in `scripts/release/core-paths.mjs`).

</details>

**Release prep.** After every rebuild, `.github/workflows/release-prep.yml` checks the release notes, the docs and the
[checklist](#before-merging) against what merged, and puts its edits in one commit on top. A rebuild is the refresh
above: it recreates the branch from `main` and adds the Release commit, the `neralabs-ci` bot's commit with the subject
`Release`. Once release prep has run, the branch holds the Release commit and, on top, the release-prep commit,
`neralabs-reviewer[bot]`'s commit with the subject `Release prep through <sha>`, and nothing else. The release-prep
commit is made even when it changes nothing.

Release prep runs on Reviewer's task workflow (`neralabs/reviewer`, `.github/workflows/task.yml` and its
`docs/task.md`), from the task file [`.github/release-prep.md`](../.github/release-prep.md). The task file holds what is
release prep's own: the paths and `package.json` keys it may edit, the plan and export commands
(`scripts/release/prep/plan.mjs` and `export.mjs`), the scripts the model may run, the status comment's state markers
and the commit subject. Reviewer runs the model under its tool guard and owns the job that pushes.

- **Hand edits.** Edits made by hand on the Release pull request are replaced at the next rebuild. Make lasting changes
  through a pull request to `main` (an entry file, a doc), which the next run checks. While a commit by someone else is
  on top, release prep pushes nothing and the merge guard fails, until the next rebuild.
- **Each rebuild starts a run.** Release prep keeps its edits between runs as an edit set: exact text replacements
  against the Release commit. With nothing relevant merged since the last run, a run puts the edit set back on the new
  Release commit without a model call. Otherwise the model checks the pull requests merged since the last run,
  redoes each stored edit whose text a merge changed, and, in the same run, checks the lead against every entry since
  the stable release (core's `latest`) and updates it when an upgrader needs to know something it leaves out or says
  wrongly. A pull request is relevant when it changes what core ships, a pack, a doc, a skill, `README.md`,
  `context7.json` or the release notes. After a Release pull request merges, the next one's first run starts from no
  stored edits, since the merged one's are on `main`, and writes the new section's lead.
- **A promotion.** While `latest` is behind, the release candidates' sections between it and the new release hold
  entries since the stable release, and release prep may edit them. Once a promotion moves `latest`, the next run drops
  every stored edit to a section of `CHANGELOG.md` for the new stable version or an older one, without a model call,
  since those notes are published; the status comment's notes list what it dropped. That includes a `promote=<version>`
  lead edit not merged before that version's promotion. Pack changelogs keep their stored edits.
- **A heading added twice.** A section holds each `### <type>` heading once. A stored edit that added a heading with its
  bullet, when the section had none, would add a second once the rebuilt Release commit has its own: the run treats
  that edit as no longer applying, and the model redoes it under the heading that is there. The notes checks refuse a
  section of `CHANGELOG.md` or of a changed pack changelog that holds a heading twice, and so does CI's
  `core-changelog-check.mjs` for `CHANGELOG.md`.
- **Entries by release tag.** A pull request that a release's tag has already shipped, a release candidate's above
  `latest` included, has its notes in that release's section as that release settled them. Release prep never adds an
  entry for it to the new release's section, even when no release has one: a fix for a bug the stable release did not
  have has none on purpose, whichever release candidate or preview brought the bug. The full pass checks that every
  pull request in no release yet has an entry; `commits.md`, in the run's context, names the first release of each.
  Only a plain `v<version>` tag is a release here. A `beta` or `next` preview tagged by hand has no section, and
  neither does a `canary` build, which has no tag, so what only a preview has is in no release yet.
- **Checks cut short.** When a run leaves a merged pull request not fully checked (its agent ran out of turns, or a
  check is missing), it still pushes and keeps its edits, but the status comment keeps the commit the last run
  checked through. The next run checks those pull requests again, less any that a stable release promoted since has
  shipped: a run never checks a pull request already in the stable release.
- **Concurrency.** One run at a time, never cancelled, and one waiting. The waiting run covers everything merged since
  the last run. A run whose branch was rebuilt under it pushes nothing, but keeps its edit set for the next run, which
  then checks only what merged after. A run whose Release pull request merged or closed under it keeps nothing: the
  next one's own run checks it. GitHub keeps only the newest waiting run, so a run started by hand can be replaced by a
  later rebuild's run; start it again.
- **Status comment.** One comment by `neralabs-reviewer[bot]` on the Release pull request, edited in place: what
  release prep checked, what it changed, and what needs a person (below).
- **Merge guard.** While the repository variable `RELEASE_PREP_GUARD` is `on`, CI's `lint` job, and with it the
  required `CI result` check, fails the Release pull request until the release-prep commit is on top of the Release
  commit (`scripts/release/prep/guard.mjs`). The Release commit must have `neralabs-ci[bot]` and the release-prep
  commit `neralabs-reviewer[bot]` as author and as committer, so a bot commit someone amended fails it too. A failed
  run holds the release until it is re-run.

To run it by hand, from `main`:

```bash
gh workflow run release-prep.yml                       # check now, on what merged since the last run
gh workflow run release-prep.yml -f entries=true       # also check every entry since the stable release again
gh workflow run release-prep.yml -f full=true          # full pass: every entry and checklist item
gh workflow run release-prep.yml -f promote=<version>  # also check the lead of a version being promoted
```

- **`entries=true`:** run it before merging, unless the status comment says every entry was checked through this
  commit. It starts from the edit set and checks what merged as any run does, but does not check the docs or the
  other checklist boxes as a whole, so it costs less than a full pass.
- **`full=true`:** needed for the first run, and whenever no stored edit set matches the status comment, such as after
  the stored one expired (it is kept 90 days), or the comment records no commit on `main` to check from. Until a full
  pass runs, every other run pushes nothing, and the status comment names this command. A full pass starts from the
  Release commit, without the stored edits, and also checks the docs and each checklist box.
- **`promote=<version>`:** the model checks that version's lead too, even with nothing merged since the last run. Its
  edit reaches `main` only when the Release pull request merges ([Before promoting](#before-promoting)).

The model run stops at a spending cap: $250 for a `full=true` or `entries=true` run, which checks every entry, and $20
for any other. A run that reaches it fails and pushes nothing; the cap is `max_budget_usd` in `release-prep.yml`.

<details>
<summary>The status comment</summary>

It opens with the hand-edit note, then the model's three sections, then what the run's scripts add:

- **Checklist status:** one line per checklist box: done, with what was checked and the evidence, or left, with what
  is left. Scrub is never done ([Before merging](#before-merging)).
- **Needs you:** what release prep could not fix or decide: a finding for a person, a stored edit it dropped, a check
  that failed or did not run.
- **Changes this run:** each file the release-prep commit changes, and why.
- **Notes:** written by the export step, not by the model. The first says how far the last check of every entry is
  behind; another, when a pull request was not fully checked, says that the next run checks it again; another, after
  a promotion, names the published sections whose stored edits the run dropped.
- **Push:** written by Reviewer's push job: the edits it refused under the task file's path rules, and, when the
  branch was rebuilt during the run, that the edits are not on it yet.

A run that pushes nothing (a commit by someone else on top, or a full pass due) shows one line in place of all of
this, and keeps the markers as they were.

The entries note reads "Every entry was checked through this commit." only after a full pass or
an entries run found every check done for every entry since the stable release, with nothing relevant merged since.
Otherwise it names the commit the last such run checked through and, when it has the count, how many relevant pull
requests merged since, or says no run has checked every entry since the stable release. A new stable release resets it.

Hidden markers at the end, HTML comments, record what the next run starts from: among them the commit on `main` the last
run checked through, the stable version it saw, the digest of the edit set and status it kept, the Release pull request
that edit set was made for, and the commit the last check of every entry ran through. The comment is public, so a scrub
hit is named by location only.

</details>

<details>
<summary>Setup, for maintainers</summary>

- **Environment `release-prep` and variable `RELEASE_PREP_AWS_ROLE_ARN`:** the IAM role the model reaches Bedrock
  through, by OIDC: trusted only for `repo:neralabs@212055697/rerail@1407757730:environment:release-prep` (this
  organization's OIDC subject names the owner and repository by id), allowed only to invoke two inference profiles in
  `us-east-1`, the Opus one `RELEASE_PREP_MODEL` names and `us.anthropic.claude-sonnet-5-5`. No Bedrock key is stored.
- **Variable `RELEASE_PREP_MODEL`:** the Bedrock inference profile of an Opus model, `us.anthropic.claude-opus-5-5`.
  The orchestrator runs on it, and so do the lead and docs agents: their `model: opus` resolves to the run's model. The
  per-item agents (`release-prep-entry`, `release-prep-pr` and `release-prep-checklist`) name the Sonnet profile
  `us.anthropic.claude-sonnet-5-5` in their files, since on Bedrock the `sonnet` alias resolves to an older Sonnet the
  role does not allow. A newer profile means changing those three files and the role together.
- **Variable `RELEASE_PREP_GUARD`:** `on` turns the merge guard on. Turn it on after the first green run, a full pass
  by hand. Turn it off when the model cannot run at all, such as when Bedrock is down: the ruleset has no bypass.
- **Variable `REVIEWER_APP_CLIENT_ID` and secret `REVIEWER_APP_PRIVATE_KEY`:** the `neralabs-reviewer` app, which
  pushes the release-prep commit and writes the status comment. Reviewer's push job mints its token with
  `contents: write` and `pull-requests: write`, so the app needs both permissions; it already has the second for its
  reviews. A ruleset only restricts the refs it targets, and an app token with `contents: write` can push to any of
  this repository's refs. So three rulesets named for the app cover every other branch, `changeset-release/main`
  (no creation or deletion) and the tags. They must be active, with no bypass for the app, before it gets
  `contents: write`. Publish pack data does not count the first one as protecting a branch, and names it by id
  (`REVIEWER_BRANCHES_RULESET` in `pack-data-publish.yml`): recreating it means updating that id.
- `release-prep.yml` pins Reviewer's task workflow to a commit, with `reviewer_ref` the same commit; move both
  together.

</details>

<details>
<summary>Safety, and what release prep may edit</summary>

- The model has no network, and a shell only through the task file's model commands. It reads the Release commit with
  the edit set applied, the stable release's tree, and what the plan step fetched for it. It runs three trusted
  scripts, from a copy of `main`: `scripts/release/prep/apply.mjs`, which applies an edit set, and two notes checks,
  `notes-check.mjs` and `scripts/release/core-changelog-check.mjs`.
- Reviewer's tool guard runs before every tool call, the subagents' included. It limits reads to those trees, writes to
  the files the task file lets the model write in the run's folder, and commands to those three scripts, each argument
  of its declared kind, and refuses every other command and tool. Before the model's role is assumed, a probe checks
  that Claude Code loads no project `.claude/` settings.
- The job the model runs in holds a read-only token and the model's role. The job that pushes holds the only write
  token and runs only Reviewer's code. It reads the task file and the Release pull request again itself, treats the
  push set and status as data, and pushes with a lease on the head it read. The model's status reaches the comment
  escaped, so it can neither add a marker nor notify anyone.
- Release prep edits only `CHANGELOG.md`, `README.md`, `context7.json`, Markdown under `docs/` (not
  `docs/rule-syntax/lib/`, which ships with core), `skills/` and `plugins/*/skills/`, each pack's `CHANGELOG.md` and
  `README.md`, and `keywords` and `repository` in an existing `package.json`; regular files only. `keywords` may
  become at most 20 strings of 1 to 50 characters each. `repository` may only point at this repository:
  `git+https://github.com/neralabs/rerail.git`, `https://github.com/neralabs/rerail` or `github:neralabs/rerail`, or
  an object with `type` `git`, one of those as `url`, and optionally a plain relative `directory`. Removing either key
  is refused. It never adds an entry file to `.changelog/` or `.changeset/`: the Release commit has already moved their
  entries into the changelogs. The task file lists these paths and keys; Reviewer's push job refuses any other edit,
  and the status comment names it.
- An edit applies wherever its old text occurs exactly once in the file, even mid-line, so review the release-prep
  commit's diff as well as the status comment.
- The scrub covers old product names only. Customer names, internal names and internal URLs are the merger's to check.
  The scrub does not look for internal ticket ids; the notes check still refuses one in a bullet the run writes.

</details>

#### Run release prep locally

A local run checks the open Release pull request as the workflow's agent job does, and pushes nothing: its edits stay
in the clone's work tree (`git diff`) and its status in `$OUT/status.md`. It needs `gh` signed in, `npm`, Node 24 (for
Reviewer's guard, which is TypeScript run by `node`), and Claude Code 2.1.295 or later (the guard hook's
`onFailure`). Give every folder as its real absolute path (no symbolic link, such as macOS's `/tmp`; the guard compares
real paths), none inside another but the stable tree, inside `$OUT`.

1. Make a throwaway full clone, `$CLONE`. The plan step checks the Release commit out there.
2. Add a second worktree, `$TRUSTED`, at the commit whose scripts you trust:
   `git -C "$CLONE" worktree add --detach "$TRUSTED" <commit>`, then `npm ci --ignore-scripts` in it. Until the pull
   request that adds release prep merges, that is its head, and the Release commit has no skill, agents or scripts:
   copy `$TRUSTED/.claude/` into `$CLONE/.claude/` and add `.claude/` to `$CLONE/.git/info/exclude`, or the notes
   check counts the copy as the run's edits. Once it has merged, use `origin/main` and skip the copy.
3. Check out `neralabs/reviewer` at the commit `release-prep.yml` pins, `$REVIEWER`, and run `npm ci --ignore-scripts`
   in `$REVIEWER/poster`. Its tool guard is the one the workflow runs.
4. Export `RELEASE_PREP_WORKSPACE="$CLONE"`, `RELEASE_PREP_OUT="$OUT"` (the run's folder, outside both),
   `RELEASE_PREP_STABLE_TREE="$OUT/stable"` and `RELEASE_PREP_TRUSTED="$TRUSTED"`: the plan step reads them. Export no
   `TASK_*` variable yet: with `TASK_OUT` set, the plan step runs as on Reviewer's task workflow. A local run has no
   previous edit set, so pick what it checks: `RELEASE_PREP_FULL=true` for a full pass, or
   `RELEASE_PREP_SINCE=<commit>` (a full sha on `main`, such as the watermark a previous pass checked through) for an
   incremental pass over the pull requests merged after it. With `RELEASE_PREP_SINCE` the plan step reads no status
   comment and starts from the Release commit alone. It is for local runs only: the task file passes Reviewer's task
   workflow no such variable, and the plan step refuses it on Actions when a Release pull request is open.
5. In `$CLONE`, run `node "$TRUSTED/scripts/release/prep/plan.mjs" "$OUT"`.
6. Set, for the model step only, `TASK_WORK="$CLONE"`, `TASK_OUT="$OUT"`, `TASK_TRUSTED="$TRUSTED"` and
   `TASK_CONFIG="$TRUSTED/.github/release-prep.md"`: the guard and the model's scripts read them. Write the agents as
   `run-task.sh` passes them to a file outside those folders, `$AGENTS`:
   `node "$REVIEWER/poster/src/cli.ts" task-agents "$TRUSTED/.claude/agents" "$AGENTS"`. In `$CLONE`, run
   `claude -p "/release-prep $OUT"` with the flags `scripts/run-task.sh` in `$REVIEWER` passes: `--model`,
   `--max-turns` set to `$OUT/task.json`'s `maxTurns` (200 for an incremental run, 800 for an entries run or a
   full pass), `--permission-mode dontAsk`, `--tools`, `--disallowedTools`, `--add-dir "$OUT"`,
   `--add-dir "$TRUSTED"`, `--agents "$AGENTS"`, and `--allowedTools` set to what
   `node "$REVIEWER/poster/src/cli.ts" task-allowed` prints with those variables set. Add `--settings <file>`, a file
   outside those folders holding `run-task.sh`'s settings: its deny rules and the PreToolUse hook
   `node "$REVIEWER/poster/src/cli.ts" task-guard || exit 2` with `onFailure: "block"`. Pass
   `--setting-sources project`, not the workflow's `user`: it loads the skill from `$CLONE/.claude/` and leaves out
   your own user settings, which the runner does not have, while `--settings` still loads. `--agents` takes precedence
   over the clone's agents of the same name.
   - On Bedrock, as `run-task.sh` runs it: `CLAUDE_CODE_USE_BEDROCK=1` and `AWS_REGION`, with credentials that may
     invoke both profiles above, and `--model` set to the Opus profile.
   - Off Bedrock, no provider serves the per-item agents' Sonnet profile: pass `--model opus`, and first set their
     `model` to `sonnet` in `$AGENTS`, with
     `jq '(.[] | select(.model == "us.anthropic.claude-sonnet-5-5") | .model) = "sonnet"'`. Change `$AGENTS`, never
     the clone's agent files: once release prep has merged they are tracked, and a change there counts as the run's
     edits.
7. In `$CLONE`, run `node "$TRUSTED/scripts/release/prep/export.mjs" "$OUT"` with the step 4 variables, to see the
   push set, `$OUT/export/push.json`, and the status the comment would show.

### Before merging

The Release pull request's description ends with a checklist of what the merged commit holds. Whoever merges it ticks
each box first:

- **Release notes.** Accurate, complete, and written for the person upgrading ([Release notes](#release-notes)).
- **Documentation.** `README.md` and `docs/` are accurate for what the release ships.
- **`context7.json`.** Its folders, exclusions and rules match the docs and commands, so AI tools pull current Rerail
  docs.
- **Skills and slash commands.** `skills/`, `plugins/*/skills/` and the `/rerail-*` commands in
  `src/harness/rerail-commands.ts` name only commands, flags and output the release's CLI has, and describe its engine
  as it is: the rule format, what a rule can match, the languages it parses. Running them comes
  [before promoting](#before-promoting).
- **[Internal testing](internal-testing.md).** The page lists exactly the features in internal testing, and marks each
  one graduated or removed.
- **Scrub.** No internal name, customer name, internal URL or old product name in the code, the docs, or the commit
  messages and pull request text since the last release. `npm run check` catches only internal ticket IDs and a few
  stale paths in tracked files, and release prep's scrub looks only for old product names.
- **npm package pages.** `README.md`, and `keywords` and `repository` in `package.json`, are current for core and
  every pack.

Each pull request's author confirms the same of their own change
([CONTRIBUTING.md](../CONTRIBUTING.md#before-you-open-a-pull-request)); this is the check of the release as a whole.

Release prep checks the boxes against what merges, and fixes what it can
([Release pull request](#release-pull-request)). Ticking them stays the merger's. Before merging, read the status
comment's Checklist status and Needs you, and the release-prep commit's diff. Unless the status comment says every
entry was checked through this commit, run `gh workflow run release-prep.yml -f entries=true` and wait for it.

A push to `main` rewrites the description and clears the boxes, because what was checked is no longer what merging
releases. Nothing in CI reads them: the checklist is the merger's word (`BEFORE_MERGING` in
`scripts/release/release-version.mjs`). Testing the release itself comes after the merge, on `next`.

### Before publishing to next

`next` holds only core and rule-pack contents the release journeys passed as canary builds, and a person then reviewed
(decision 0808).
`release.yml`'s `canary-journeys` job, before its publish job waits for the `release` environment's approval, refuses
unless a canary build npm has, from `<version>-canary.1` on (or of a later version), was built from a commit that ships
the same core as the tag's commit, and a run recorded a journeys pass on it
(`scripts/release/candidates/journeys-record.mjs canary`):

- **The same core.** Every path that differs between the canary's commit (the `gitHead` npm holds for it) and the
  release's, and changes what core ships (`shipsWithCore` in `scripts/release/core-paths.mjs`), must be one the Release
  pull request writes the version into, `package.json`, `package-lock.json` (beside the packs' entries) or the engine's
  `.rerail` version file, and differ by that write alone (`coreChangesBesideVersion` in `scripts/release/core.mjs`).
  The commit itself may differ: a Release pull request's merge never has a canary of its own, since its only core change
  is the version. How the package is built (`package.yml`, the engine release scripts) is not compared, as for a
  publish retry: the tag's run builds and checks its own tarball.
- **The journeys passed on the full set.** The artifact `journeys-pass-canary-<hash>`, whose hash includes core and
  every pack version in the current canary set, which `journeys.yml`'s record job
  uploads beside `journeys-pass-<hash>` once every job passed on the canary channel (a run with `next`'s packs records
  none), from a run that counts as for a promotion: a canary run of
  `release-canary.yml` on `main` whose journeys recorded it (the run itself can fail in a pack job or its notice), or
  `journeys.yml` run by hand.
- **Then a person.** The publish job's `release` approval is the human review: whoever approves reads the canary named
  in the gate's log, and its journeys run and review.

A refusal names each canary it read and why it does not count. To make one: while `main` still ships the release's
core, publish a canary of it (`gh workflow run release-canary.yml --ref main`; a nightly run publishes nothing after a
Release pull request's merge alone, so run it by hand), whose run runs the journeys; or run them again on a canary the
refusal names as of the same core (`gh workflow run journeys.yml --ref main -f core=<canary> -f channel=canary`). Once
it passes, re-run the release's failed jobs. Before merging a Release pull request, check that the last canary run on
`main` passed its journeys and that nothing core ships merged since; the gate then passes at once.

A `beta` release needs no canary. A publish retry from `main` (the `publish` input) passes the same gate on `main`'s
commit.

Rule packs have the same boundary in `release-packs.yml`: `canary-journeys` runs
`journeys-record.mjs packs-canary --packs <ids> --commit <sha>` before the publish job's protected `release` approval.
Each named pack must be in the canary set and have a published canary with a recorded `gitHead`. Its published source
files must match the release commit; only the package version may differ. A changed rule, peer range, file list or
other package metadata requires another canary. The full set must have `journeys-pass-canary-<hash>`: a pass for
older packs under the same core never counts. A Release merge whose stable pack version is not published can still
produce a fresh canary after its changesets were consumed, including a changed release peer floor. Once that set's
journeys pass, re-run the release's failed jobs and review the protected publish approval.

A separate, environment-free `dispatch-set` job checks that same full-set hash before notification. It runs the npm
dependencies with only read permissions; the job holding the release App key and minting the dispatch token installs
and imports none of them. A retried notice after a pack-only publish is refused even when core's version is unchanged.
The notice also requires that check to have run in the current workflow attempt. A failed-notice-only retry cannot
reuse an older successful check: it fails before minting a token and says to re-run the check job. GitHub re-runs its
dependent notice with it; re-running earlier planning jobs is not a retry of the published canary's notice.
These gates govern these workflows, not npm access: anyone can still install the public `canary` tag themselves.

### Before promoting

Merging publishes the release to `next`; nothing reaches `latest` until a person approves its promotion, and the
promotion is refused unless the release journeys passed on what it would promote.

- **Release journeys: the gate.** Once core's publish is read back from npm, the **Release** run starts the journeys
  (`.github/workflows/journeys.yml`, [journeys/README.md](../journeys/README.md)), and the **Release packs** promotion
  run starts them before its promote job. They test a candidate set: core at the released version (or at `latest`, for
  the packs: the core a pack promoted to `latest` meets) and each published pack at the version `rerail update --channel next` installs with it, all installed from
  npm, never built from the checkout. The packs are those `main` publishes when the set is resolved, read from GitHub
  whichever commit resolves it, so a release tag's run, a run on `main` and the promotion name the same set; a pack that
  merged before its first publish is left out as "not on npm yet". They cover:
  - install, and upgrade from today's `latest`, for core and the packs;
  - every CLI command's happy path, and every rule of every published pack loading and running, with the rules that
    ship examples caught and passed through a real session and shown on the dashboard;
  - creating a rule and a pack through the CLI and the skills, and what each asks a person for;
  - the skills and `/rerail-*` slash commands run by Claude Code, and a real session in Claude Code, Codex, Cursor, OMP
    and Pi steered by the candidate.

  The scripted journeys run on Linux x64, macOS arm64 and Windows x64, each OS in two jobs: the flows
  (`scripted-<os>`) and every pack's rules (`packs-<os>`); the coding agents run on Linux, with Claude
  Code's real session on macOS and Windows too. A run that passes on every job records the set it tested as the artifact
  `journeys-pass-<hash>`, kept 90 days. Once approved, each promote job resolves the set npm holds then and refuses
  unless a pass names exactly it (`scripts/release/candidates/journeys-record.mjs check`): a packs release after core's
  run, or a core release after the packs' run, moves `next` and makes the earlier pass stale.

  **Where to read a failure:** the run's summary lists only failures (job, journey, test, error) and the passed count,
  any agent journey that passed only on its retry, and the packs left out of the candidate set, so not tested, with
  why. Each job uploads `journeys-results-<job>`: vitest's report, the run's log, and the `artifacts` folder of every
  sandbox a failed journey kept (set-up's steps, the agents' transcripts, the dashboard's traces, and the daemon's, the
  hooks' and npm's logs, with the dashboard's access token blanked; never the database).

  **To run them again on the set as it stands,** after a failure is fixed and released, or after `next` moved:

  ```bash
  gh workflow run journeys.yml --ref main -f core=<version>   # core's promotion: the version it promotes
  gh workflow run journeys.yml --ref main -f core=latest      # the packs' promotion
  ```

  A refused promotion prints the set, its hash and this command. Once that run passes, re-run the refused promote job.
  A release run whose own journeys failed skipped its promotion: promote by hand ([Promoting](#promoting)).

  **Before a release candidate exists,** the same journeys run on every canary build of `main`, nightly and on demand
  ([Automatic canary builds](#automatic-canary-builds), **Release journeys**), so a journey `main` has broken is fixed
  before the release is cut, not at its promotion; a quiet night uses the newest core on `canary`, `next` or `latest`.
  Their pass on a canary is what lets a release of its core go to `next` ([Before publishing to next](#before-publishing-to-next));
  it never stands in for the gate above, whose set holds the release on `next`. A failing night opens one issue,
  "Nightly release journeys fail on main", which each later failing night comments on and brings up to date, its
  description always the latest failing night's failures and journey review, and the first passing night closes. Only
  the newest night writes on it: re-running an older night's failed jobs leaves the issue as it is. Read that issue,
  or the last nightly canary run's summary, before starting a release.
- **The core on `next` loads every pack on `next`.** [`next-loads.yml`](../.github/workflows/next-loads.yml) checks
  it after each release and pack release, from npm alone, and names each pack the core refuses. Anyone on `next` hits
  such a failure, so release the fix to `next` before promoting either side.
- **Exploratory testing of what changed.** The manual hour now goes to exploratory testing of what this release
  changed. `rerail update --channel next` installs its core, then updates your installed packs to their newest
  versions on `next`, so the packs under test are the release's too. Once it is promoted, the dashboard offers the
  update to `latest`, which a bare `rerail update` installs. Where the release changed the engine, make a skill use
  what changed: a rule in a language it added, a feature it now matches.

If testing finds a problem, fix it on `main` as any pull request. The next Release pull request releases the fix as the
next version on `next`, and that version is the one to test and promote. The version that failed stays on `next` and
never reaches `latest`.

- **Release notes for the promoted version.** Its GitHub Release, once promoted, holds everything since the last
  version on `latest`: its own entries and those of each candidate it passed over, grouped by type, with a line naming
  them. Each version keeps its own section in `CHANGELOG.md`. Before approving the promotion, rewrite the promoted
  version's lead on `main` to describe the whole change from the last stable version: the promotion reads `main`'s
  changelog, so a lead or note corrected there is what stable users read. The `CHANGELOG.md` inside each published
  package stays as it was published. Release prep can check that lead (`-f promote=<version>`,
  [Release pull request](#release-pull-request)), but its edit reaches `main` only when the next Release pull request
  merges; to promote before then, make the change on `main` through a pull request.

### Promoting

Each release run ends with its promotion, waiting for a person to approve the `release` environment once the release is
tested. Approve core's first, then the packs':

1. **Core:** the **Release** run of `v<version>`, job **Point latest at `<version>`**. It points `latest` at that
   version, for core and its six engine packages ([Promotion and put-back](#promotion-and-put-back)), and makes its
   GitHub Release the repository's latest. Once the run ends, the docs site (`docs-site.yml`) publishes the docs of the
   version `latest` points at, so a doc merged to `main` reaches the site with its version's promotion.
2. **Packs:** the **Release packs** run the release's publish started, job **Promote to latest**. Its first job lists
   the pack versions it will move: exactly those the release published, whatever `main` holds by then, less any pack
   held where it was put back, which it reads again once approved ([pack-format.md](pack-format.md#release)). It makes each one's GitHub Release a full
   release. Its journeys test the packs with core at `latest` as it is then, the core a promoted pack meets. Approve it
   once core's **Release** run has finished successfully: the check it makes once approved resolves `latest` to the
   core just promoted, and core's own release journeys passed on exactly that set, core at that version and each pack
   at its `next`. Approved before core's, a pack that needs a core still only on `next` is outside the set its own
   journeys tested, so the promotion is refused: approve core's, let its run finish, then re-run the packs' failed job.

Each promotion is checked once approved, so a wait of days is safe:

- A promotion the release journeys never passed on the candidate set npm holds then is refused, naming the set and the
  command that runs the journeys on it ([Before promoting](#before-promoting)). So is a pack promotion to a version that
  set does not hold, and that refusal is the whole promotion's: no pack moves, not even those the set holds. To promote
  those alone, run the packs' promotion by hand with `released` naming only them (below). A put-back needs no pass:
  core's, to a version older than `latest`, and a pack's, to a version at or below its `latest` once approved. Nor does
  core's promotion run again for the version `latest` already names, to finish one that stopped between two packages.

- A release a newer one has already promoted is refused, so approving an older release's promotion last never moves
  `latest` back. It stays on `next`; reject its approval instead.
- A pack whose core range leaves out the core on `latest` is refused, naming it: Rerail leaves such a pack out, so the
  people on stable would lose it. Approve core's promotion, let its run finish, then re-run the packs' failed job.
- The tested bytes are what `latest` gets: promoting moves the dist-tag and rebuilds nothing.
- Several releases can wait at once: each promotion is a run of its own, so the wait holds back no later release.
- **Approve one promotion or put-back at a time, and let it finish before the next.** Each reads `latest` and then
  moves it, and they run side by side once approved, so two approved together can undo each other: a promotion
  approved alongside a put-back can move `latest` past the version just put back.

GitHub fails a job left waiting 30 days for its approval. To promote then, run the promotion by hand, behind the same
approval. The expired run concluded as a failure, so the journeys pass it recorded no longer counts (a pass counts only
from a run that succeeded): unless a later run passed on the set npm holds now, run the journeys again first
([Before promoting](#before-promoting)). For core, name the version:

```bash
gh workflow run release.yml --ref main -f latest=<version>
```

For the packs, copy the `released` input from the expired **Release packs** run, so exactly what that release published
is promoted:

```bash
gh workflow run release-packs.yml --ref main -f released="<name>@<version>:next ..."
```

Run with no inputs, the packs' workflow instead promotes every released pack version not `latest` yet, at its version
on `main`, less any held. That includes any later release still being tested on `next`, so check the versions its plan
lists before approving. To put a pack back, run it with the pack's id and an older version; it holds the pack there.
Core's put-back is the `latest` input with an older version; it takes the engine packages of that version with it.

### Installer plugins

The same bump re-pins the installer plugins (`plugins/claude`, `plugins/codex`, `plugins/cursor`) to the version just
released. Publish a new plugin version only once the release is on npm.

<details>
<summary>Per-store publishing, pins and stamping</summary>

- **Claude:** developer portal; follows `main`, live when a reviewer publishes it.
- **Codex:** upload a new ZIP of `plugins/codex` at platform.openai.com/plugins.
- **Cursor:** Cursor's team reviews each repository update by hand.
- The bump updates each manifest's `version` and the `npx @neralabs/rerail@<version>` its `install` skill runs
  (`PLUGIN_PINS` in `scripts/release/core.mjs`).
- Checked-in manifests carry no version. `npm pack` stamps `package.json`'s version in (`prepack`) and restores the
  source form (`postpack`). After a failed pack, run `node scripts/build/stamp-plugin-versions.mjs restore`.

</details>

### Tags and channels

A `v<version>` tag, equal to `package.json`'s version, publishes `@neralabs/rerail` and the six engine packages of
that version to npmjs on the channel it names, after a reviewer approves.

| Tag | Channel |
| --- | --- |
| `v0.2.0` | `next`, then `latest` (stable) once [promoted](#promoting) |
| `v0.2.0-beta.1` | `beta` |
| `v0.2.0-next.1` | `next` |
| None: a nightly or manual run publishes `0.2.1-canary.<N>` when what core ships changed | `canary` ([Automatic canary builds](#automatic-canary-builds)) |

- Only `latest` is the stable release. A plain version on `next` is a release candidate until it is promoted, and
  release notes are written for someone upgrading from `latest` ([Release notes](#release-notes)).
- `canary`, `beta` and `next` are opt-in, each time: `rerail update --channel <tag>`. A bare `rerail update` installs
  from `latest`, and moves a computer on another channel back to `latest` once `latest` has its version or a newer one.
- The Release pull request makes only plain versions. For a `beta` or `next` preview, set the version and push the tag
  by hand. A release is refused while `next` holds a newer preview, since publishing it would move `next` back. To
  release anyway, end the preview first: `npm dist-tag add @neralabs/rerail@<latest version> next`, then re-run the
  release's failed jobs.

<details>
<summary>Publishing rules and checks</summary>

- Publishing uses npm trusted publishing from the protected `release` environment. The channel is the npm dist-tag.
- A tag with another prerelease suffix, `-canary` included, is rejected: a canary build has no tag. The run refuses a
  version older than core's `latest`, or one on `next` older than `next`, before building and again before
  publishing, so a re-run of an older release never moves a channel back (`releaseChannel` and `publishRefusal` in
  `scripts/release/dist-tags.mjs`).
- `next` never trails `latest`: a promotion or put-back raises `next` to the version (`scripts/release/raise-next.mjs`)
  unless `next` holds a newer one. Whoever follows `next` gets every release first. A publish moves only its own
  channel.
- Re-running the publish job is safe: npm refusing to publish over an existing version counts as published. It is also
  how a publish that stopped between two of the seven packages is finished
  ([Engine packages](#a-publish-that-stops-between-packages)).
- The run's summary lists the dist-tags of core and the engine packages. It fails if a package's channel tag is not
  the new version, or, for a `next` release, its `next` is unset or older than its `latest`.

</details>

### A pack publish that fails part way

`scripts/release/packs-publish.mjs` publishes a run's rule packs one by one, the same way under `next`
(`release-packs.yml`) and under `canary` (`release-canary.yml`; `releasePacks` in `scripts/release/packs.mjs`). When
npm fails one pack's publish, or `publishRefusal` refuses its version, the job names it and goes on with the others,
then fails, so the run ends red. Its `released` output names only the packs that did publish, and what comes after acts
on those alone: the read-back of their dist-tags, and their promotion request (`next`) or their proof and
[downstream notice](#downstream-notifications) (`canary`). No dist-tag of a pack that did not publish moves.

- **Under `next`**, each version is tagged and has its GitHub pre-release before the publish
  ([pack-format.md](pack-format.md#versioning-and-release)), and those stand for a pack that did not publish: a version
  is released only once it is tagged and on npm. Re-running the run's failed jobs publishes only the packs npm lacks
  (npm refusing a version it has counts as published), and so does the next push to `main`, whose plan publishes each
  tagged version npm lacks.
- **Under `canary`**, nothing is tagged. Re-running the failed jobs publishes only what npm lacks; the next nightly run
  plans again a pack whose `canary` build did not publish, since its published files changed since its `canary`'s
  `gitHead`.

### Automatic canary builds

`.github/workflows/release-canary.yml` runs nightly (03:03 UTC) and on demand, never on a push (decision 0806). The
nightly run publishes a `canary` build of core when what core ships (`coreChanges` in
`scripts/release/core-paths.mjs`) changed since the last one, and one of each rule pack whose published files changed
([below](#automatic-canary-builds), **Rule packs**); a quiet day publishes nothing and notifies nobody, and runs the
release journeys on the newest core on `canary`, `next` or `latest`, with the canary pack set. Every canary then goes
through the release journeys (**Release journeys**, below, decision 0808), and only one that passes them is sent
downstream. A fix merged to `main` so reaches `canary` within a day, or at once by a manual run, and the downstream
consumers once the journeys pass on it. Channels progress
`canary` → `next` → `latest`: `canary` carries nightly builds from `main`; `next` takes a curated `vX.Y.Z` release
candidate only once a canary of its core passed the journeys and a person approved it
([Before publishing to next](#before-publishing-to-next)), where it waits on release journeys and human approval to
promote to `latest`.

- **Version.** `<next>-canary.<N>` (`scripts/release/candidates/canary-build.mjs`), where `<next>` is core's next
  release version (`nextCoreVersion` in `scripts/release/core.mjs`) and `<N>` counts that version's builds: 1 for its
  first, then one past the highest `<next>-canary.<N>` npm has of core or any of its six engine packages, which a run
  that failed after publishing the engines leaves without core (`nextCanaryNumber`). A release starts its next
  version's count again: after 0.3.2, the first build is `0.3.3-canary.1`. Every `<next>-canary.<N>` sorts below
  `<next>`, and above every build of an earlier version.
- **Packages.** Builds via `.github/workflows/package.yml` with `reuse-engines: true`,
  `trusted-workflow: .github/workflows/release-canary.yml` and `reuse-ci-engines: true`, as `release.yml` does: it
  reuses unchanged artifacts from earlier `release-canary.yml` runs on `main` and the engines `ci.yml` built on a push to
  `main` (**Engines CI built**), never a pull request's run, verifying both the GitHub artifact zip SHA-256 digest and a
  per-file `SHA256SUMS` manifest before unpacking and publishing. Every check and smoke of `package.yml`'s native job
  still runs on a reused engine. It checks the packed shrinkwrap at the planned version and publishes all 18 packages
  under `canary` with provenance: the six engine packages (with integrity read-back), the eleven GPU kernels packages,
  and `@neralabs/rerail` last. Its `dist-tags` job verifies all 18 packages under `canary`.
- **Engines CI built.** `ci.yml`'s build jobs build the Linux x64, Windows x64 and macOS arm64 engines with the
  command `package.yml` runs (`scripts/build/release-engine.mjs`), on the same runner images, and upload each as
  `engine-<target>-<hash>`, the hash of the engine's inputs (`scripts/check/ci/engine-inputs.mjs`). When no earlier
  canary has an engine of that hash, `package.yml` takes `ci.yml`'s (`.github/actions/engine-artifact` `ci-workflow`):
  only from a push to `main`, in this repository, of a commit in `main`'s history, whose artifact has that exact name.

  The other three engines (macOS x64, Linux arm64, Windows arm64), which `ci.yml` doesn't build, the canary builds
  itself, from the compile cache ([Build cache](#build-cache)). The macOS x64 engine is cross-compiled on an Apple
  silicon runner, for the same minimum macOS (10.12, which the job checks), and its runtime smokes run on an Intel Mac
  runner (`package.yml`'s `native-smoke`), which compiles nothing; packing waits for them.
- **Guards.** `plan` skips when the current `canary` build is of a later commit that has this run's commit in its
  history: a re-run of an older run, which would otherwise move `canary` back to older code under a higher number. On
  the nightly run, it also skips when nothing core ships changed since the commit recorded in the current `canary`
  build's `gitHead`, so a cancelled or failed run is picked up by the next. When that commit is from before the current
  version (a Release pull request merged since, which `release.yml` publishes to `next`), it diffs from the release tag
  `v<version>` instead, never walking back across the bump: a night whose only change is the release publishes
  nothing. With neither commit to diff from, it publishes. When npm refuses core's publish as already done, the run
  passes only if the build npm has is from its own commit: a later run can publish the number an earlier run planned
  first.
  Both `plan` and `publish` enforce `publishRefusal` (`scripts/release/dist-tags.mjs`), refusing any version older than
  `latest` or older than `canary`. Because `canary` is independent of `next`, an in-flight `vX.Y.Z` release on `next`
  never blocks or races a `canary` publish.
- **Manual trigger.** `gh workflow run release-canary.yml --ref main` bypasses the diff check so a maintainer can
  publish `main` to `canary` at once (a fix a consumer needs before the night, or to exercise newly configured trusted
  publishers within npm's 2-day window), while still enforcing `publishRefusal`; the build takes the version's next
  number.
- **Release journeys.** Every run that gets past its plan runs the release journeys (`journeys.yml` with
  `channel: canary`, decision 0808) on the canary set: core at the canary the run published once its `dist-tags`
  read-back passed (after the pack jobs end, whatever they came to), else pack-plan's newest core on `canary`, `next`
  or `latest` (`shippedCore`), quiet nights included, so its pass matches the pack gate. Each published pack is at the
  version a consumer on `canary` installs, its `canary`, else its `next`, else its `latest` (decision 0807's ladder).
  A run whose core publish failed runs none. They install from npm, so they test exactly what npm serves. Their pass
  is recorded as for any run
  (`journeys-pass-<hash>`, and `journeys-pass-canary-<hash>`, which [`next`](#before-publishing-to-next) needs), and
  the nightly run keeps the tracking issue of a failing night ([Before promoting](#before-promoting)). A failed or
  cancelled journeys run leaves the canary on npm's `canary` tag but sends it to no one: the `withhold-downstream` job
  fails the run and its summary says the canary is published but not sent downstream, with the run's journeys and
  journey review. A canary run by hand goes through the same gate.
- **One run at a time.** The first job, `supersede` (`scripts/release/candidates/canary-supersede.mjs`), lets one run
  at a time past it, in the order runs reach it (a re-run of an older run included), and lets a later run supersede an
  earlier one that has not started publishing. It cancels each run ahead of it that has started neither publish job,
  when it may: a manual run supersedes any run, a nightly one only a nightly one, since its plan may find nothing to
  publish where a manual run publishes regardless. Then it waits until every run ahead has completed, so a run that has
  started publishing is never cancelled, two runs never plan the same number, and downstream notices arrive in the
  order of the builds. It holds `actions: write` for the cancel, and installs nothing. Re-running only a run's failed
  jobs runs neither the gate nor the plan: the publish then fails rather than publishing a number another run took
  since (npm refuses the version, or the engines' integrity read-back fails); start a new run instead. The journeys run
  after the publish, so a run that has published is never cancelled in them: a newer run's gate waits for its journeys
  and its notice (up to its 6-hour limit) before it plans, and so downstream notices stay in order. A run that
  published nothing, a quiet night's journeys on the current canary set, has started no publish job, and a run that may
  supersede it cancels it, journeys and all.
- **Approval boundary.** The `publish` job runs in the `release-canary` GitHub environment (`main`-only deployment
  branch policy, no required reviewers) with a publish-only npm Trusted Publisher (`npm publish` only, never
  `npm dist-tag`; [runbook](publishing-the-engine-packages.md#set-up-the-trusted-publisher)). It never runs
  `npm dist-tag`, never touches `next` or `latest`, and never creates a git tag or GitHub Release. Staging on `next`
  and promoting a plain version to `latest` stay behind the Release pull request, `release.yml`, and the protected
  `release` environment approval.
- **Rule packs.** The same run publishes a `canary` build of each published pack whose published files (its
  `package.json` and what `files` lists, as the [changeset check](pack-format.md#versioning-and-release) reads them)
  changed since its newest published version: the commit its `canary` build was packed from (`gitHead`) when that
  is an ancestor at the pack's current version, else its release tag `@neralabs/rerail-pack-<id>@<version>`, so a
  failed run is picked up by the next. It plans packs whether or not core publishes, so a night that changes only packs
  publishes their builds alone (`scripts/release/candidates/canary-packs.mjs`).
  - **Version.** `<next pack version>-canary.<N>`, `<next pack version>` being what the pending changesets give the
    pack (`changeset status`), and `<N>` counting the pack's own builds of that version as core's are counted: from 1,
    one past the highest npm has. A pack's number is its own, not the number of core's build in the same run. A pack
    no pending changeset bumps gets none once its current stable version is published or superseded. A Release merge
    whose stable version is still unpublished can receive canaries at that version, so any peer-floor change can pass
    the matching-content journeys gate before `release-packs.yml` publishes it under `next`.
  - **Core range.** Each pack's range on `main` is `>=X.Y.Z-0`. Rerail reads a range with prereleases included, so it
    admits every later core `canary` build; npm reads it without prereleases of a later release, so one `npm install`
    of the pack and such a core would fail (ERESOLVE). A pack's canary build therefore ships with
    `>=X.Y.Z-0 || >=<core's release>-0`, the core being the one it ships beside (**Checks**, `packs-pack.ts --core`,
    `canaryCoreRange` in `scripts/release/core.mjs`): npm admits that core too, and Rerail still refuses any core older
    than `X.Y.Z`. A range npm already admits the core under is left as it is, and so is one even Rerail refuses it
    under, which the load below then reports.
  - **Core floor.** A merge that raises the core floor a pack must target changes that pack's `package.json`: the pack
    validation's check 5 (`conformance/pack-validation.ts`) fails a pack whose core range admits a core older than
    what its rules need, once core is at that release. So that pack's published files changed, and it is planned as
    any changed pack is.
  - **Left out.** A pack never published (its first publish is by hand, and gives it the trusted publisher, as for a
    release) is named in a notice. `workflow_dispatch` skips the diff, as it does for core. A version
    `publishRefusal` refuses under `canary` fails the run in its own job, naming the pack, while the others publish.
  - **Checks.** The packs are packed without the publish gate (`packs-pack.ts --no-gate`, which keeps the tarball
    check; CI ran the pack validation on the pull request), at their canary version and with this commit as `gitHead`,
    stamped into `package.json` only while `npm pack` runs. Each tarball is then loaded by the core it ships beside
    (`packedCoreRefusals` in `scripts/release/core.mjs`): this run's `canary` build, once its publish has passed, else
    the newest of npm's `canary`, `next` and `latest` (`shippedCore` in
    `scripts/release/candidates/canary-packs.mjs`), so a release published since the last core `canary` build is not
    passed over. That core is installed once npm serves it (read every 30 seconds for up to 20 minutes,
    `NPM_SERVE_WAIT_MS` in `scripts/release/dist-tags.mjs`, as the other read-backs wait). A pack that core refuses
    fails the run before any pack is published.
  - **Publish.** `packs-publish.mjs` with `RELEASE_CHANNEL=canary` publishes each under `canary` with provenance, in
    the `release-canary` environment, after core's publish when the run has one. It never tags a pack, writes its
    GitHub Release or promotes it, and refuses any version but `<version>-canary.<N>` (`releasePacks` in
    `scripts/release/packs.mjs`). A pack whose publish fails is named and the others go on, so `pack-dist-tags` reads
    back, and the proof below proves, every pack that did publish
    ([A pack publish that fails part way](#a-pack-publish-that-fails-part-way)).
  - **Proof.** A job then installs that core and the run's pack builds from npm in one `npm install` in a throwaway
    folder, as a project depending on both would (trying again every 30 seconds for up to 20 minutes while npm does
    not serve them; npm refusing the pair, ERESOLVE, fails it at once), and runs `rerail scan` on a small repository
    whose `.rerail/packs.json` lists one of them at its exact canary version, holding the example its first rule that
    starts on catches (`scripts/release/candidates/canary-proof.mjs`). It fails unless the scan fetched that pack at
    that version from npm and reported that rule's finding; a run whose packs have no such example proves only that
    the pack ran, with a warning.
  - **Apart from core's.** The packs are planned in a job of their own (`pack-plan`), and their dist-tags read back
    apart from core's, so a pack job that fails, planning included, fails the run in that job and never holds back
    core's canary or its [downstream notice](#downstream-notifications).
  - **What a repository sees.** A repository's `.rerail/packs.json` names one exact version of each pack, so a moved
    `canary` tag changes nothing for it until someone writes a canary version there. A pack a repository keeps by
    `path` is published by nothing: a breaking change to the rule language needs it migrated by hand.
  - **One-time setup.** Each published pack needs a second trusted publisher, beside its `release-packs.yml` one:
    `release-canary.yml`, environment `release-canary`, **npm publish** only
    ([runbook](publishing-a-new-pack.md#5-set-up-the-trusted-publisher)). Until it has one, its canary publish fails
    with an authentication error.

#### Downstream notifications

Once a run's canary publish is verified, the `notify-downstream` job of `release-canary.yml` (in the `release-canary`
environment) dispatches each workflow `vars.CANARY_DISPATCH_TARGETS` lists, once per run, with a core version as its
`rerail_version` input. It replaces `CANARY_DISPATCH_REPO` and `CANARY_DISPATCH_WORKFLOWS`, which are no longer read.

- **When, and which version:** only once the release journeys passed on the canary (**Release journeys** above,
  decision 0808); then, when core published and its `dist-tags` passed, core's canary version, whatever the packs did
  (the job waits for the packs' jobs to end, not to pass); when only packs published, once their proof passed, the core
  they ship beside (the `pack-plan` job's `core`): the core the journeys tested. A run that published nothing, or only
  packs whose proof failed, notifies nobody. A canary whose journeys failed or were cancelled stays on npm's `canary`
  tag and notifies nobody; the run fails in `withhold-downstream`, whose summary says so. To send it once the failure
  is understood (a flaky journey), re-run the run's failed jobs: its journeys run again, and a pass notifies. A notice
  of a canary older than npm's `canary` by then is not sent (the job warns, `overtakenNotice` in `canary-dispatch.mjs`),
  so notices never go out of order: run `release-canary.yml` again to test and send the newest.
- **Format:** `<repo>/<workflow file>` entries, separated by commas or newlines
  (`consumer-a/deploy.yml,consumer-b/update.yml`). A repeated entry is dispatched once. Rerail sets no limit on the
  number of entries, each one dispatch; GitHub scopes an App token to at most 500 repositories.
- **Allowed targets:** `<repo>` is a repository under this repository's owner. The workflow file ends in `.yml` or
  `.yaml` and runs on `workflow_dispatch` with a `rerail_version` input; each is dispatched on `main`. The release
  GitHub App (`RELEASE_APP_CLIENT_ID`, `RELEASE_APP_PRIVATE_KEY`) must be installed on each listed repository with
  `Actions: write`; the job's token is scoped to the listed repositories and that one permission.
- **A bad entry** (no `/`, a path, another extension, `..`) fails the job before anything is dispatched, naming the
  entry. A dispatch GitHub refuses (missing workflow, no input, no access) fails the job after every other target was
  tried, naming each failed target.
- **No entries** (unset or empty) is valid: nothing is dispatched, the job stays green, and it warns in its log and
  step summary that `CANARY_DISPATCH_TARGETS` lists none.

### Manual runs and put-back

`workflow_dispatch` builds a trial tarball, retries a failed release, or moves `latest`.

- **No inputs:** uploads the seven tarballs as a run artifact, unpublished. Try them with
  `npm install <core tarball> <your platform's engine tarball>`: core's tarball alone installs no engine. Its
  shrinkwrap pins this build's engines, the registry has none for a version not yet published, and for a version that
  is, the published engine is not this build's, fails the pin, and npm leaves it out.
- **`publish` set to a version:** retries that version's release from `main`, to `next`; see below.
- **`latest` set to a released plain version:** builds nothing and points `latest` at it: a newer version promotes it,
  as a release run's own promotion does once approved, and needs the journeys' pass on its candidate set
  ([Promoting](#promoting)); an older one puts core back, with no pass needed.

<details>
<summary>Retrying a failed release</summary>

Release tags can't be moved or deleted, and re-running a failed run reuses the tag's scripts. So when a release fails
before publishing because of something that doesn't ship, such as a workflow or a release script, fix that on `main`
and run:

```bash
gh workflow run release.yml --ref main -f publish=<version>
```

The run builds `main`, runs every check and publishes behind the same approval. The tag stays where it is, and npm's
provenance names the `main` commit. It is refused unless all of these hold, so core's own code is the tag's:

- it runs from `main` with `latest` left empty, and `main`'s `package.json` names that version;
- the `v<version>` tag exists;
- nothing core ships has changed since the tag (`publishRetryRefusal` in `scripts/release/core-paths.mjs`);
- no engine package of that version is on npm yet. A retry builds the engines again, and nothing makes a rebuilt engine
  the same bytes: core would pin integrities npm does not have. Re-run the failed publish job of the release's own run
  instead ([A publish that stops between packages](#a-publish-that-stops-between-packages)), or release the next
  version.

How the package is built and its changelog can still differ from the tag, so that a fix to the build can be retried
too. The run summary lists every path changed since the tag, starting with those that can change the tarball (`PACKAGE_INPUTS`): the build
workflow and its actions, the engine packages' script and the shrinkwrap step (`scripts/release/engine/`,
`shrinkwrap.mjs`, `shrinkwrap-pack.mjs`), `.gitattributes` and `CHANGELOG.md`. Check that list before approving.

If the fix changes what ships, it takes the next version: the Release pull request offers one as soon as the fix is on
`main`. Say in that version's lead that the failed version was never published, since its notes won't reach anyone
updating past it. 0.2.0 is one: npm refused its tarball, which held all six engines, and 0.2.1 is the first release
with engine packages.

</details>

<details>
<summary>What a promotion or put-back also does</summary>

It uses trusted publishing behind the same approval as a release, so no one needs an npm login to move core's
`latest`. If `next` is older than that version, it raises `next` to it too. The six engine packages' dist-tags move
with core's ([Promotion and put-back](#promotion-and-put-back)). The run's **Promoted GitHub Release** job then makes
that version's Release the repository's latest.

</details>

### Build cache

`.github/workflows/release-cache.yml` keeps the native builds' compile cache warm: on `main` it builds each engine and
saves its compile cache store (`.github/actions/rust-compile-cache`) as an artifact, which a release's builds start
from. After changing `Cargo.lock`, the Cargo manifests, `.cargo/config.toml` or `rust-toolchain.toml`, let it finish
before merging the Release pull request. Otherwise the release compiles more of the engine cold.

<details>
<summary>How the stores are used</summary>

- A release's builds start from the newest store a push, schedule or manual dispatch on `main` in this repository, of a
  commit in `main`'s history, saved for the target (`scripts/check/ci/trusted-artifact.mjs`), and compile cold without
  one. A pull request's run is never read, even one whose head branch is named `main`, nor a push of a tag named
  `main`. Nothing but `release-cache.yml` saves a store, and no build uses the Actions cache.
- On `main` it runs nightly (a store's artifact expires after 7 days) and after changes to those files. Each target
  starts from the newest store, builds, and saves the store again, so a store carries objects compiled by earlier
  runs on `main`. sccache keys each object by its compile's inputs (sources, flags, dependencies, compiler), so a
  carried object is reused only for the same compile, and the least recently used ones leave the store first.

</details>

### Environment matrix

`.github/workflows/env-matrix.yml` builds the same package after each push to `main` that can change what ships. It
installs it as a user would; see [docs/environment-matrix.md](environment-matrix.md) for environments, checks and manual
runs.

<details>
<summary>Machines and user path</summary>

- **Throwaway Azure VMs:** Ubuntu and Debian on x64 and arm64, RHEL on x64, Windows 11 on x64 and arm64.
- **GitHub-hosted macOS runners:** macOS 26 and 15 on Apple silicon, macOS 15 on Intel.

Each follows a user's path: `npx @neralabs/rerail setup`, the managed runtime, PATH in a new shell, the coding-agent
hooks, daemon restart and removal.

</details>

### Release notes

Release notes pitch the release to people who opt into each update; the GitHub Release publishes them unchanged.

- **Entries.** Each pull request changing what core ships adds one file in `.changelog/`, its name opening with its
  change type (`added-`, `changed-`, `deprecated-`, `removed-`, `fixed-`, `security-`;
  [.changelog/README.md](../.changelog/README.md)): one or two plain sentences for the upgrader, at most 60 words.
  The upgrader comes from the stable release, npm's `latest`, not a release candidate or preview above it, so a fix
  for a bug that release did not have takes no entry.
- **Lead.** A paragraph at the top of the release's section: what the release gives and why to take it, around one
  idea, never a list of its changes. Like an entry it speaks to the upgrader from the stable release, so its idea is
  that of everything since `latest`, every release candidate above it included, never what this version adds over the
  last candidate. Release prep writes it on the Release pull request when there is none ([Release pull
  request](#release-pull-request)), checks it on every run that calls the model, and changes it only when an upgrader
  from the stable release needs to know something it leaves out or says wrongly. To write it yourself, write it under
  `## Unreleased` at the top of `CHANGELOG.md` on `main`; release prep keeps it by the same rule, in place of any lead
  it wrote before.
- **Format.** From 0.1.1 the notes follow [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/), with the two
  differences `CHANGELOG.md`'s header states: headings read `## <version> (<date>)`, and pending entries wait in
  `.changelog/` rather than under `## Unreleased`. A pack's notes take the same format and types, its lead and rule
  entries written from `pack.json` ([pack-format.md](pack-format.md#release)).
- **Versions.** Below 1.0.0 a release is a patch unless it names another, and a patch can change or remove behavior,
  which Semantic Versioning allows below 1.0.0. To release a minor or major, name it in the heading:
  `## 0.2.0 (unreleased)`. What core promises from 1.0.0 is not set yet.

<details>
<summary>Why, assembly and CI checks</summary>

Entry files mean pull requests never edit the same lines of `CHANGELOG.md`. Entries leave detail to the docs they link,
and leave out commit hashes, ticket ids, pull request numbers and repository-internal maintenance. A lead written by
hand goes before the first entry; add the `## Unreleased` heading if the last release took it. It belongs on `main`
because every push rewrites the Release pull request.

**Assembly.** The Release pull request renames the heading `## <version> (<date>)`, dated the day it last updated from
`main`. It puts pending entries under the lead, under a `### <type>` heading for each change type that has one (Added,
Changed, Deprecated, Removed, Fixed, Security, in that order, file-name order within a type), and deletes their files.
With neither lead nor entry, the section says no entries were written. Should an entry with no type reach `main`, core
is left out of the Release pull request, and its description says why, until the file is renamed; the packs still
release.

**CI** (`scripts/release/core-changelog-check.mjs`, in `ci.yml`'s lint job) fails:

- a pull request with a pending `.changelog/` entry that has no change type, or whose added or changed entry runs
  long, names a ticket, pull request or commit, or starts with its own `- `;
- a pull request writing an entry into `CHANGELOG.md`'s first section, under `## Unreleased` or the last release's
  dated heading;
- the Release pull request until the dated section has its lead, which release prep writes. One pull request releases
  core and packs, so this also holds back the packs' release;
- any pull request whose `CHANGELOG.md` has a section holding one `### <type>` heading twice.

The same job runs the merge guard on the Release pull request ([Release pull request](#release-pull-request)).

</details>

### GitHub Releases

Every released version, core's and each pack's, gets a GitHub Release on its tag, with its `CHANGELOG.md` section as
notes. Once promoted to `latest`, a version's Release is rewritten from `main`'s changelog with everything since the last
version on `latest`, so a release candidate that never reached `latest` is not lost on the people who update past it
([Before promoting](#before-promoting)).

**Backfill** creates Releases for tags without one, such as older releases or runs that failed before their Release:

1. Sync tags: `git fetch --tags --prune --prune-tags` (add `--force` for a tag rejected as changed).
2. Preview: `node scripts/release/github-release.mjs --backfill --dry-run`.
3. Run it without `--dry-run`; your gh login needs repository write access.

<details>
<summary>How Releases are made, and which tags backfill skips</summary>

- `scripts/release/github-release.mjs` builds them, so notes are written once.
- `release.yml`'s **GitHub Release** job makes core's, titled `v<version>`: a pre-release while it is on `next` or
  `beta`, the repository's latest release once promoted to `latest`. It runs once the tarball passes the shrinkwrap check and the three managed
  installs, beside the npm publish, and waits on nothing npm does: a slow publish or a failed dist-tag read-back
  cannot hold back or skip it. If the publish then fails, the Release stands, and the retry (`publish` input) runs the
  job again.
- A version without its own changelog section says no changelog entries were written.
- Re-runs rewrite an existing Release's notes, pre-release and latest flags. After a promotion or a put-back, that
  version becomes the latest release.
- `release-packs.yml` makes a pack's Release, a pre-release until its promote makes it a full release
  ([pack-format.md](pack-format.md#release)).
- Step 1 makes the checkout's tags the remote's. The dry run prints each Release it would create, with notes from the
  changelog at the tag's commit.
- Backfill reads only the remote's tags, and names each tag it skips: local-only, local commit differing from the
  remote's, or no changelog section for its version. So every Release it makes has notes.
- Only the highest core version on `latest` becomes the latest release.
- A version above its package's `latest` on npm is still on `next`, so backfill makes its Release a pre-release.
- A Release's pre-release flag records whether its version reached `latest`, and a promoted Release's notes start
  after the last version without it. If a promotion's **Promoted GitHub Release** job fails, re-run it before the
  next promotion, or that promotion lists the version as a candidate that never reached `latest`.

</details>

## Engine packages

Core's tarball holds no native engine. Each of the six engines is an npm package of its own,
`@neralabs/rerail-engine-<suffix>` ([the six names](installation.md#registry-access)), published at core's version,
and core names all six as optional dependencies at that exact version.

- **Pack.** The release packs the six from the engines it built, then packs core against them ([Packing](#packing)).
- **Publish.** The six first, each read back from npm, and core last ([Publish order](#publish-order)).
- **Promote.** Seven dist-tags move together ([Promotion and put-back](#promotion-and-put-back)).
- **A name never published** is published by hand once, before the release workflow can publish it:
  [runbook](publishing-the-engine-packages.md).

<details>
<summary>What an engine package holds, how it is named and how it is loaded</summary>

- **Contents.** `rerail_engine.<suffix>.node`, the tray icon program `rerail-tray.<suffix>` (`.exe` on Windows),
  `package.json`, `README.md`, `LICENSE`, `NOTICE` and `THIRD_PARTY_NOTICES`. The `package.json` carries `os`, `cpu`
  and, on Linux, `libc: ["glibc"]`, so npm can skip the package on another platform, and `repository`, which npm's
  provenance requires to name this repository. It has no scripts, no dependencies and no `exports`.
- **Generated, not committed.** `scripts/release/engine/packages.mjs` writes each package as it packs it, from one
  table (`ENGINE_PACKAGES`: suffix, `os`, `cpu`, `libc`, Rust target). No other script spells a package name. The
  runtime cannot import a release script, so it makes the same name from its own platform suffix
  (`nativeEnginePackageName` in `src/engine/native/native.ts`), and `test/scripts/release-engine-packages.test.mjs`
  fails when the table's names or suffixes are not the runtime's.
- **Version.** Exactly core's, every release. `package.json` on `main` names no engine package: packing core stamps
  the six pins in and takes them out again ([Shrinkwrap](#shrinkwrap)).
- **Loading.** Rerail loads the engine `RERAIL_ENGINE_PATH` names, else the one in the package root's `native/` (a
  checkout's own build, or `npm run engine:pull`), else its platform's engine package, and that only at Rerail's own
  version. A checkout and CI's jobs build into `native/`, so they never resolve an engine package. A process finds and
  loads the engine at its first call into it that finds one, and from then on looks again only where
  `RERAIL_ENGINE_PATH` has changed.
- **Size.** Packed from 0.2.0's engines, an engine package is 35 to 42 MB and core about 12 MB. npm's registry refused
  0.2.0's single tarball of 248.5 MB, which is why the engines are packages of their own.

</details>

### Packing

One script packs the engine packages; `npm pack` then pins core to what it packed.

```sh
npm run build:js                                                     # if dist/ is missing
node scripts/release/engine/packages.mjs pack --out "$OUT" --all     # the six tarballs and their manifest
RERAIL_ENGINE_PACKAGES="$OUT" npm pack --pack-destination "$OUT"     # core, pinned to what $OUT holds
RERAIL_ENGINE_PACKAGES="$OUT" node scripts/release/shrinkwrap-pack.mjs check "$OUT/neralabs-rerail-<version>.tgz"
```

`$OUT` is a folder outside the repository, or one Git ignores. A checkout usually holds its own machine's engine only:
leave out `--all` and the check, and install the two tarballs it gets in one command,
`npm install <core tarball> <engine tarball>`, for an install with an engine on that platform.

<details>
<summary>The manifest, and packing with fewer than six engines</summary>

- **Manifest.** `pack` writes `engine-packages.json` beside the tarballs: each package's name, version, file name and
  `integrity`, the sha512 of its tarball, which is the value npm's registry reports as `dist.integrity`. Core's pins and
  the publish's read-back both come from it.
- **`--all`** fails, packing nothing, unless `native/` holds all six engines; the release passes it. Without it, `pack`
  packs the engines it finds and names the absent packages. `--native <folder>` reads the engines from another folder.
- **`RERAIL_ENGINE_PACKAGES`** names the folder for `npm pack`, whose `prepack` reads the manifest. Core packed against
  a folder with some of the six installs with an engine on those platforms only; packed with the variable unset, it
  pins no engine package at all. `npm pack` says which on stderr, and [the release's check](#shrinkwrap) refuses both.
- A folder without a manifest, or whose manifest is of another version than `package.json`, fails `npm pack` before it
  writes anything.
- Core's tarball never contains `native/*.node`, whatever `native/` holds.

</details>

### Publish order

The six engine packages are published before core, and core only once npm serves all six as they were packed.

1. Publish each engine package under core's channel, with provenance.
2. Read each one back from the registry: its `dist.integrity` must equal the manifest's.
3. Publish core.

Core must never be on npm while an engine package of its version is absent or has other bytes than core pins: npm
skips an optional dependency it cannot fetch or verify, so that core installs with exit code 0 and no engine.

<details>
<summary>What stops the publish before core</summary>

`node scripts/release/engine/release.mjs publish <folder>` does steps 1 and 2, on the folder
`scripts/release/engine/packages.mjs pack` wrote. Its error ends `This run publishes no core.` when:

- **`First publish needed`:** an engine package has never been published. Every name is asked before anything is
  published; publish the missing ones by hand ([runbook](publishing-the-engine-packages.md)) and run the job again.
- **A publish fails.** A version npm already has is not a failure, so the job run again publishes what is left.
- **npm has a version with other bytes** than this run packed: an earlier run or attempt published them, and npm
  never replaces a version. If core of the version is on npm too, the earlier attempt finished: the version is
  released with those bytes and this run was not needed. If it is not, release the next version.
- **npm does not serve a version yet.** A new version can answer 404 for minutes, so the read-back reads up to 20
  times, 15 seconds apart, then fails without knowing: run the job again.

</details>

### A publish that stops between packages

npm publishes one package per request, so seven publishes cannot succeed or fail as one. If the job stops after some
of the six, re-run the failed job of the same run.

<details>
<summary>What the state means, and what not to do</summary>

- **Users see nothing.** Nothing depends on an engine package until core of that version is published, and nobody
  installs one by itself. The engine packages already published hold their channel's dist-tag at a version no core
  names yet.
- **Re-run the failed job, not all jobs.** The failed job publishes the run's own tarballs again, the bytes core pins.
  A version npm already has counts as published, and the read-back then checks it. Re-running all jobs builds the
  engines again; the job then finds the first build's packages on npm and stops before it publishes anything.
- **Do not retry from `main`** (the `publish` input): it rebuilds too, and is refused once any engine package of the
  version is on npm ([Retrying a failed release](#manual-runs-and-put-back)).
- **If the run's tarballs are gone** (its artifacts expired, say), the version cannot be completed: npm never replaces
  a published version. Release the next version, and say in its lead that this one was never published. Its engine
  packages stay on npm, named by no core.
- **One package fails with an authentication error:** its trusted publisher is missing or has lapsed. Set it up again
  ([runbook](publishing-the-engine-packages.md#set-up-the-trusted-publisher)), then re-run the failed job.

</details>

### GPU kernels packages

The fixed GPU kernels are packages of their own too, `@neralabs/rerail-kernels-<family>`: one per generation of GPUs
and system (decision 0651), from one table, `rerail_ukl::target::PACKAGES`. They are not dependencies of core, since
npm cannot select a package by GPU: `rerail setup` and `rerail update` install the one this computer's GPU needs, at
core's exact version, into `~/.rerail/kernels` ([how set-up works](how-setup-works.md#gpu-kernels)).

- **Ship.** The package job's kernels matrix has an entry per row of the table, and
  `native/crates/ukl/src/tests.rs` fails when the two differ. Each entry runs
  `rerail-engine kernels ship <folder> --package <name>`, which compiles the package's targets and writes its `gpu/`
  and a `package.json` of the table's name, `os` and `cpu`. It refuses a target that compiled nothing and a package
  over 50 MB.
- **Pack.** `node scripts/release/kernels/packages.mjs pack` completes each at core's version (license, repository,
  README, `NOTICE`), packs it beside the engine packages and writes `kernels-packages.json`.
- **Publish.** After the engine packages and before core, under core's channel
  (`node scripts/release/kernels/packages.mjs publish`). Every name is asked first, and one npm never had stops the
  run at **First publish needed** ([runbook](publishing-the-engine-packages.md)). Core pins none, so nothing is read
  back; set-up checks the registry signature of the one it installs.
- **Promotion** leaves them on the channel they were published under: set-up installs one by exact version.

### Promotion and put-back

A promotion or put-back moves `latest` for core, then for the six engine packages of that version, and raises each
one's `next` to it when `next` is older. Nothing installs an engine package by a dist-tag, since core pins exact
versions; the tags move so each package's `latest` is the engine of the core on `latest`.

- A put-back to a version from before the engine packages, any below 0.2.1, moves core alone: the engine packages
  have no such version (`ENGINE_PACKAGES_SINCE` in `scripts/release/engine/release.mjs`).
- Each move is safe to repeat, so a promotion that stopped between two packages is finished by running it again.
- Each of the seven packages needs its own trusted publisher on npmjs, allowing `npm publish` and `npm dist-tag`
  ([runbook](publishing-the-engine-packages.md)).

## Shrinkwrap

The tarball ships an `npm-shrinkwrap.json`, so installs get exactly the dependencies `package-lock.json` pinned and the
engine packages the release packed.

- **Write failures.** Run `npm install` and commit the lockfile.
- **Failed pack.** Run `node scripts/release/shrinkwrap-pack.mjs remove`. It deletes the leftover shrinkwrap, which npm
  would use instead of `package-lock.json`, and takes the engine pins out of `package.json`.

<details>
<summary>How the shrinkwrap is written and checked</summary>

- The checkout's only lockfile is `package-lock.json`; it never commits a shrinkwrap.
- npm honors a published shrinkwrap instead of resolving versions and integrity hashes fresh; the registry flags such
  versions (`_hasShrinkwrap`).
- **Writing.** `npm pack` writes it (`prepack`: `node scripts/release/shrinkwrap-pack.mjs write`) and deletes it after
  (`postpack`); `package.json`'s `files` lists it. The same two steps put the engine pins into `package.json`, as
  `optionalDependencies` at core's exact version, and take them out.
- **Contents.** The root and every package its dependencies reach in `package-lock.json`: no development dependency,
  workspace pack, or optional peer nothing else needs. Packages reached only through optional dependencies are marked
  `optional`.
- **Engine packages.** One entry per engine package core was packed against, at
  `node_modules/@neralabs/rerail-engine-<suffix>`: core's version, the tarball's `integrity`, `os`, `cpu`, `libc` on
  Linux, and `optional: true`. They come from the manifest (`RERAIL_ENGINE_PACKAGES`), never from
  `package-lock.json`: the release that packs core builds the engines, so no lockfile written before it holds their
  integrity.
  - **All six, always.** npm installs a shrinkwrapped package's dependencies from its shrinkwrap alone. An engine
    package the shrinkwrap lacks is never installed, whatever `package.json` says, and the install exits with 0.
  - **No `resolved`.** With one, npm asks that URL's registry for the tarball instead of the registry mapped to the
    `@neralabs` scope, and a mirror or a local registry installs no engine.
- **No source builds.** Every dependency's entry sets `gypfile: false`. npm reads a shrinkwrapped dependency from its
  entry, not its own `package.json`, so without it npm compiles `better-sqlite3` with `node-gyp` during
  `npx @neralabs/rerail setup`, and the install fails on an image with no compiler, such as `node:24-slim`.
- **Write failures.** Writing fails if `package-lock.json`'s root dependencies differ from `package.json`'s, or the
  lockfile lacks a package a dependency needs.
- **Release check.** `node scripts/release/shrinkwrap-pack.mjs check <tarball>`, with `RERAIL_ENGINE_PACKAGES` naming
  the folder core was packed against. `package.yml` runs it once core is packed, so the environment matrix never
  installs a core short of an engine, and `release.yml` runs it again before publishing. It fails, naming what
  differs, on:
  - a missing shrinkwrap, or one differing from what the tag's `package-lock.json` gives;
  - a folder without all six engine packages, or with a tarball that is absent or is not the bytes its manifest lists;
  - a core that does not pin exactly the six, in `package.json` and in the shrinkwrap, each as packed: version,
    integrity, `os`, `cpu`, `libc`, `optional`, and no `resolved`;
  - any other `optional` entry: the managed install leaves optional dependencies out and names its own engine package,
    so a package core needs must never be one npm would leave out with them.
- **Layout.** npm installs a shrinkwrapped package's dependencies inside it, under
  `node_modules/@neralabs/rerail/node_modules`, not beside it. That is where plain npm puts the engine packages; the
  managed install names its own, which npm puts beside core ([what gets installed](how-setup-works.md#updates)).

</details>

The managed install (`src/setup/updater.ts`) runs no install scripts (`--ignore-scripts`). A new dependency needing an
install script would break after `rerail update`; check before adding one. No engine package has a script.

<details>
<summary>Install-time verification</summary>

- No production dependency needs an install script; `better-sqlite3` ships prebuilt binaries.
- The engine package it installed must have the integrity core's shrinkwrap pins for it, or the install is discarded.
- Before running staged code, it verifies registry signatures and provenance attestations of everything installed with
  `npm audit signatures`, stopping on any failure.
- A registry without signing keys, such as some private mirrors, gets a warning and the install continues.

</details>
