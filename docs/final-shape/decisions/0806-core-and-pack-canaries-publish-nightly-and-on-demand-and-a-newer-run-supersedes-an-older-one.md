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
2. **One run at a time, and a newer run supersedes an older one before it publishes.** The workflow has no
   concurrency group. Its first job, `supersede` (`scripts/release/candidates/canary-supersede.mjs`), reads the
   workflow's older runs that have not completed through the GitHub API.
   - It cancels each one that has started neither publish job (`publish`, `pack-publish`), when this run may supersede
     it: a manual run supersedes any older run, a nightly one only an older nightly one. A nightly plan may find
     nothing to publish, where a manual run publishes regardless (to exercise a new trusted publisher, say), so a
     nightly run never cancels a manual one.
   - It then waits until every older run has completed. A run that has started publishing is never cancelled, and the
     newer run's plan reads npm only after every older run has published or stopped.
   - So no two runs plan the same canary number: a build's number is counted on npm (`nextCanaryNumber`), so two runs
     planning at once would take the same one. And an older run's downstream notice never follows a newer one's.
   - A run-wide group cannot do this. `cancel-in-progress` would cancel a run mid-publish; without it a newer run waits
     behind the older one's whole build. Groups per job order jobs by when they arrive, not by run, and let two runs
     plan the same number.
   - The job holds `actions: write` for the cancel, checks out without credentials and installs nothing.

## Consequences

- A fix merged to `main` reaches `canary`, and the consumers it notifies, within a day, or at once when someone runs
  the workflow. That is the trade: fewer builds, publishes and downstream deploys to approve, for a day's delay unless
  asked.
- Runner time falls from one full build per merge to at most one a night plus those asked for.
- The canary's compile cache stores and its npm and LFS caches were saved only by a push run (`package.yml`, the
  `node-deps` and `lfs` actions). `env-matrix.yml` still saves the same stores on each push to `main` that changes
  what core ships, so a nightly run still restores them; it saves none of its own.
- A run cancelled by a newer one shows as cancelled. A newer run that waits for an older one that is publishing can
  wait up to its 4-hour limit; a nightly run behind a manual one usually finds nothing left to publish.
- GitHub cancels a run as a whole. An older run that starts its publish job in the second between the gate's reading
  and its cancel is cancelled in that job's set-up, a minute before its first `npm publish`.
- A re-run of an older run keeps its run number, so the gate does not hold it behind a newer run; its plan skips once a
  later commit's build is the `canary` build (`canaryAheadReason`).
