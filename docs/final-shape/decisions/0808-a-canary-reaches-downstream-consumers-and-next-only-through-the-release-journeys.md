# 0808. A canary reaches downstream consumers, and its core reaches `next`, only through the release journeys

Status: decided (2026-12-18) by a maintainer. Amends 0806: a canary run now runs the release journeys after it
publishes, sends its downstream notice only once they pass, and a newer run waits for an older run's journeys. Replaces
the nightly journeys on a build of `main` (`journeys-nightly.yml`). Adds a gate before `next` to `release.yml`; the
promotion from `next` to `latest` is unchanged.

## Intro

`release-canary.yml` notified the downstream consumers `CANARY_DISPATCH_TARGETS` lists as soon as a canary's publish
was read back from npm. Those consumers deploy what they are sent, so a canary that broke what a person or a coding
agent does with Rerail reached them as fast as one that did not. The release journeys (`journeys.yml`), the suite that
tests exactly that, ran on a canary only by hand.

The journeys ran every night on a separate build of `main` (`journeys-nightly.yml`, `<next>-main.g<commit>`), packed
by its own run and never published. So each night built Rerail twice, and the build the journeys passed was not the one
anyone installs.

A Release pull request's merge published a fresh `X.Y.Z` build to `next` behind the `release` environment's approval,
with no record that any build of that core had passed the journeys first: they ran only after it was on `next`, as
the gate before `latest`.

## Decision

1. **The journeys run on every canary.** `release-canary.yml` calls `journeys.yml` (job `journeys`) once what it
   published is read back: core at its canary version once `dist-tags` passed (after the pack jobs end, whatever they
   came to); else the newest core on `canary`, `next` or `latest` (pack-plan's `shippedCore`), including quiet nights,
   so the nightly pass matches the pack release gate's set. A run whose core publish failed runs none. They install from
   npm, so they test exactly what npm serves. Nightly and manual runs alike.

2. **The canary set.** A canary is tested with each pack at the version a consumer on `canary` installs: its `canary`
   tag, else its `next`, else its `latest`, the ladder of decision 0807 (`CHANNEL_LADDER`). `journeys.yml` takes a
   `channel` input (`next`, the default and the release's set, or `canary`); the candidate set resolves on it
   (`resolveCandidateSet` in `scripts/release/candidates/candidate-set.mjs`, `journeys-record.mjs resolve --channel`),
   and the journeys read it as `RERAIL_JOURNEY_CHANNEL`. The updates from older releases update on that channel
   (`rerail update --channel canary`), with each sandbox's registry pointing that channel's tag at the set under test
   (`setTag`), so a run on an older canary tests that canary, not npm's newest. Core takes `canary` as a dist-tag as it
   takes `next` and `latest`.

3. **Downstream only after a pass.** `notify-downstream` dispatches only when the journeys job succeeded, and sends the
   core the journeys tested, unless npm's `canary` has moved past it: a re-run of an older run whose journeys failed at
   first must not send its canary after a newer one, so it warns and sends nothing (`overtakenNotice`). A failed,
   cancelled or skipped journeys run on a canary the run published sends nothing:
   the canary stays on npm's `canary` tag, and `withhold-downstream` fails the run, its summary saying the canary is
   published but not sent downstream because the journeys failed, with the run's link and its journey review
   (`canary-dispatch.mjs withhold`). A manual run goes through the same gate.

4. **Supersede.** A run that has published is never cancelled (0806 §2), so its journeys run to the end; a newer run's
   gate waits for them and for the notice before it plans, which keeps notices in order. The gate's time limit rises
   from 4 to 6 hours (GitHub's limit for a job) to cover a run ahead's publish, read-backs, pack proof, journeys (about
   2.5 hours at their jobs' limits) and notice. A run that published nothing has started no publish job, so a run
   that may supersede it (0806 §2) cancels it, journeys and all: its journeys only re-tested the current canary set, which the
   newer run's own journeys test again.

5. **The nightly run is the canary run.** `journeys-nightly.yml` and its build of `main` are removed. The tracking
   issue (`nightly-issue.mjs`) is kept by `release-canary.yml`'s `track` job, on nightly runs only; a canary that fails
   to publish counts as that night's failed build. The journey review's history and the docs site read
   `release-canary.yml`'s runs. A local run can still test a build of `main` (`npm run journeys -- --build`).

6. **Their pass is recorded.** A canary's journeys record a pass like any run's: `journeys-pass-<hash>`, and, new for a
   run on the canary channel, `journeys-pass-canary-<hash>`; a run with `next`'s packs records none, so it never
   stands for a canary's pass. `release-canary.yml` joins the workflows whose runs count
   (`RECORDING_WORKFLOWS`), on `schedule` as well as `workflow_dispatch`. Its run counts by its journeys' record job
   (`<caller> / Record the pass`) having succeeded, not by the run's conclusion: a pack job or the notice can fail the
   run after the journeys passed.

7. **`next` takes only a core a canary carried through the journeys, then a person.** `release.yml`'s
   `canary-journeys` job runs, for a release to `next`, before the publish job waits for its `release` approval
   (`journeys-record.mjs canary --version <version> --commit <sha>`). It reads each canary build npm has of core from
   `<X.Y.Z>-canary.1` on, later versions' included, newest first, and passes on the first that:
   - ships the same core as the release's commit: every path that differs between the canary's commit (its `gitHead`)
     and the release's, and changes what core ships (`shipsWithCore`), is one the Release pull request writes the
     version into (`package.json`, `package-lock.json` beside the packs' entries, the engine's `.rerail` version file)
     and differs by that write alone (`coreChangesBesideVersion` in `scripts/release/core.mjs`); and
   - has a recorded pass, `journeys-pass-canary-<hash>`, on that core and every pack version the current canary set
     installs, from a run that counts as for a promotion. A pack-only canary changes the hash even when core is unchanged.

   Same contents, not the same commit: a Release pull request's merge changes only the version among what core ships,
   so it never gets a canary of its own (a nightly run after it publishes nothing), and the canary of the commit before
   it carried the same core. How the package is built is not compared, as for a publish retry (`publishRetryRefusal`):
   the tag's run builds and checks its own tarball. The approval of the publish is the human review. A refusal names
   each canary and why, and the two ways to get a pass: a manual canary run on `main` while it ships the release's
   core, or `journeys.yml` run by hand on a matching canary with `channel=canary`; then the release's failed jobs are
   re-run. A `beta` release needs no canary.

8. **Packs reach `next` through the same boundary.** `release-packs.yml`'s `canary-journeys` job requires each released
   pack's published canary to record the source commit (`gitHead`). The published source files at that commit must
   match the release's; only the package version may differ. A changed rule, peer range, file list or other package
   metadata needs a fresh canary. The exact full canary set must have a recorded pass, then the publish job still
   needs the protected `release` approval. An unpublished stable pack version can receive canary builds after its
   changesets were consumed, so a Release merge that raises its peer floor can get that fresh pass.

9. **A retried downstream notice checks the full set again.** A separate `dispatch-set` job resolves the canary set
   and requires both its recorded canary-channel pass and the hash the journeys tested. It has no environment and only
   read permissions; dependency code runs in neither the job holding the release App key nor the job minting the
   dispatch token. A pack-only publish invalidates the older notice even if core's version stayed unchanged.
   The check records its workflow attempt, which the notice verifies before minting any token. A failed-notice-only
   retry cannot reuse an older successful check; it fails visibly and asks for the check to be re-run, which also
   re-runs its dependent notice. Re-running planning jobs instead can skip the already-published canary or publish a
   new one. These checks govern the workflows, not direct npm installs or other deployment paths.

## Consequences

- canary → journeys pass → downstream consumers; a passed canary's core + a person's approval → `next`; `next` →
  journeys on the set npm holds + a person's approval → `latest`.
- A canary reaches the consumers about 2.5 hours later than before, and one that breaks a journey never does. It stays
  on npm's `canary` tag all the same: anyone who installs `canary` themselves gets it.
- Each night builds Rerail once, not twice: the canary, or nothing on a quiet night, when the journeys run on the newest
  core npm holds on `canary`, `next` or `latest` with the canary pack set.
- The journeys on a canary record no pass for a release's own set: the promotion to `latest` still needs its own run
  on the set npm holds then (decision unchanged).
- A Release pull request should merge when the last canary run on `main` passed its journeys and nothing core ships
  merged since, so the release's gate passes at once. Otherwise the release waits for a manual canary run and its
  journeys, a few hours, and then its failed jobs are re-run.
- A newer canary run can wait up to 6 hours at its gate behind an older one that published.
- The canary gate reads a canary's commit from its `gitHead`, which `main-build.mjs stamp --commit` writes; a canary
  without one never counts.
