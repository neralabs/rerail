# 0806. Core and pack canaries publish nightly and on demand, and a newer run supersedes an older one before it publishes

Status: decided (2026-12-17) by a maintainer. Changes when `release-canary.yml` runs (docs/release.md, "Automatic canary
builds"); what a canary build is, its version, its checks and who may publish it stay as they were.

## Intro

`release-canary.yml` ran on every push to `main` that changed what core or a published pack ships. Each such merge
built and published core, its 17 engine and GPU kernels packages and the changed packs, and each publish notified the
downstream consumers `CANARY_DISPATCH_TARGETS` lists, each of which may deploy behind an approval. A day of ten merges
was ten builds, ten publishes and ten deploys to approve, most of them overtaken by the next merge within the hour.

Its runs were one concurrency group without cancelling: one ran, and one waited. A run already building went on to
publish however many merges had landed behind it.

## Decision

1. **Nightly, and on demand.** The workflow runs on a `schedule` (once a night, at 03:03 UTC) and on
   `workflow_dispatch`, and no longer on a push.
   - The nightly run plans as a push did, but from the last canary build rather than from one push: it publishes core
     only when what core ships (`coreChanges`) changed since the commit the published `canary` build was packed from
     (its `gitHead`), and each pack only when what it publishes changed since its own. A quiet day publishes nothing
     and notifies nobody.
   - After a Release pull request merge, the `canary` build predates the version bump, and diffing from it would walk
     back across the release. Core then diffs from its release tag `v<version>`, as a pack already diffed from its
     `<name>@<version>` tag. This replaces the push's rule that skipped a Release pull request merge by its version
     change: a night whose only change is the release publishes nothing, and one with more core changes after it
     publishes them. With neither commit to diff from, the run publishes.
   - `workflow_dispatch` skips the diff, as before, so a maintainer publishes `main` at once
     (`gh workflow run release-canary.yml --ref main`).
2. **A manual run supersedes an older run before it publishes.** Concurrency is per job, not per run.
   - Each job before the publish (`plan`, `pack-plan`, `package`, `shrinkwrap`, `pack-canaries`, `pack-cores`) has a
     group of its own, `release-canary-<job>`, which a manual run's job cancels in progress
     (`cancel-in-progress: ${{ github.event_name == 'workflow_dispatch' }}`). A manual run reaching that job cancels
     the older run's, and with it everything after it. A manual run skips the diff, so it publishes whatever the
     cancelled run would have.
   - A nightly run's job never cancels: it waits for a manual run's. Its plan may find nothing changed since the last
     build and publish nothing, so cancelling a manual run, which publishes regardless (to exercise a new trusted
     publisher, say), could lose that publish. Two nightly runs are a day apart and do not overlap.
   - Each job that publishes or notifies (`publish`, `pack-publish`, `notify-downstream`) has a group of its own without
     `cancel-in-progress`. One that has started is never cancelled. A newer run's job waits behind it, and an even newer
     run's replaces a waiting one. So npm's `canary` moves only forward.
   - Those groups order jobs by when they arrive, not by run, and `notify-downstream` waits for the packs' proof, which
     can take half an hour. So the dispatch notifies nobody when npm's `canary` of core already holds a build newer
     than the one it would name (`supersededReason` in `scripts/release/candidates/canary-dispatch.mjs`): an older
     notice after the newer one would move a consumer back. The newer run notifies of its build once its own checks
     pass; the older run never does, even when the newer run's checks fail. A registry the job cannot read fails it
     before anything is dispatched.
   - No group is shared by two jobs of one run: GitHub would cancel or replace one with the other.
   - The read-backs and the proof (`dist-tags`, `pack-dist-tags`, `prove`) and `refused-packs` have no group: they
     publish nothing, and a run's own result should not depend on another's.

## Consequences

- A fix merged to `main` reaches `canary`, and the consumers it notifies, within a day, or at once when someone runs
  the workflow. That is the trade: fewer builds, publishes and downstream deploys to approve, for a day's delay unless
  asked.
- Runner time falls from one full build per merge to at most one a night plus those asked for.
- The canary's compile cache stores and its npm and LFS caches were saved only by a push run (`package.yml`, the
  `node-deps` and `lfs` actions). `env-matrix.yml` still saves the same stores on each push to `main` that changes
  what core ships, so a nightly run still restores them; it saves none of its own.
- Two runs overlap only when one is started by hand while another runs. If the older run is already publishing when
  the newer one starts, both publish, in order. When a nightly run starts while a manual one builds, it waits job by
  job behind the manual one and may publish the same code again under a newer run number. In a window of seconds,
  when two manual runs reach the same job together, the older run's job can be the one that survives; the next run
  publishes what the newer one held.
