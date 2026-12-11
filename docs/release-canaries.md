# Consumer canaries

Some products install Rerail and run it as part of their own work: they scan repositories with it, build it into
images, or sync what it records. A release candidate on `next` can break one of them without failing any Rerail test.
A consumer canary is a workflow in the consumer's own repository that installs the candidate set and runs that
product's own checks. Rerail starts every canary before a promotion and shows each result where the promotion is
approved.

**Glossary**

- **Candidate set:** core at the version under test and each published pack at the version `rerail update --channel
  next` installs with it ([docs/release.md](release.md#before-promoting)).
- **Canary run:** one run of a consumer's canary workflow, started by Rerail's release journeys on one candidate set.
- **Label:** the name a consumer's results appear under, such as "Reviewer". Rerail's public pages show labels only.

## Rerail's side

The release journeys (`.github/workflows/journeys.yml`, job `canaries`) start each consumer's canary, find the run they
started, wait for it, and read its result (`scripts/release/candidates/canaries.mjs`). Both release workflows ask for
the canaries; a run of `journeys.yml` by hand runs them unless given `-f canaries=false`; the nightly run on a build of
`main` never does.

- **Informational.** A canary never blocks a promotion. The job never fails the run, and neither the pass record nor
  the promote job reads it. A failure or no result is a reason to talk to the consumer's maintainers before approving.
- **Where the results are.** The run's summary lists one line per consumer: its label, its result, and why. The
  results are also kept as the artifact `journeys-canaries-<hash>` for 90 days. Before a promotion's approval is asked,
  the release workflow's `canaries-shown` job prints the newest results recorded for the set about to be promoted, so
  a promotion by hand in a later run shows them too. It reads an artifact only from a run whose pass record the
  promotion would accept.
- **Results.**
  - **passed:** the run concluded `success` and its `result.json` names the candidate set's versions.
  - **failed:** the run concluded otherwise, or it ran other versions than the candidate set's.
  - **no result:** the workflow could not be started, its run was not found within 2 minutes, it did not finish within
    45 minutes, or it left no readable `result.json` (one whose versions and pack names have the shape of a version and
    a package name).
  - **No canary ran**, with the reason, instead of a line per consumer: the consumer list is not valid, it names a
    repository of another owner, or GitHub would not make the App token.
- **Privacy.** This repository is public, and so are its run pages, logs and artifacts. None of them names a consumer
  repository, links to a canary run, or holds a check's name. Each line gives the run's request id instead: a member of
  the organization finds the canary run in the consumer's Actions by its name, `rerail canary <request id>`.
- **Configuration.** The repository secret `RERAIL_CANARY_CONSUMERS` lists the consumers, as JSON:

  ```json
  [{ "label": "Reviewer", "repository": "<owner>/<repository>", "workflow": "rerail-canary.yml", "ref": "main" }]
  ```

  It is a secret, not a variable, because the log prints a variable's value. Adding a consumer needs no release. The
  canaries start with the Release App's token, limited to the consumers' repositories (each masked in the log first)
  with Actions write, so every consumer is in this repository's organization and the App is installed on it with
  Actions read and write.

## The consumer's side

Each consumer repository adds `.github/workflows/rerail-canary.yml`:

- **Trigger:** `workflow_dispatch` with the inputs
  - `core`: the exact core version to install;
  - `packs`: the candidate set's packs, as JSON keyed by npm name (`{"@neralabs/rerail-pack-react": "0.1.13"}`);
  - `request_id`: a unique id from Rerail's run;
  - `rerail_run`: the address of Rerail's run, to print in the canary's log.
- **Run name:** `run-name: rerail canary ${{ inputs.request_id }}`, so Rerail finds the run it started.
- **What it does:** installs exactly those versions, runs the consumer's own checks, and writes only to test
  resources.
- **Result:** an artifact named `rerail-canary` holding `result.json`:

  ```json
  {
    "core": "<the Rerail version it ran>",
    "packs": { "@neralabs/rerail-pack-react": "0.1.13" },
    "checks": [{ "name": "<check>", "result": "passed", "detail": "<what it saw>" }]
  }
  ```

  The run's conclusion is the verdict: `success` passes, anything else fails. Rerail compares `core` and `packs` with
  the candidate set, so a canary that installed another version fails.
- **Time:** it finishes within 45 minutes.

What a canary checks is its maintainers' call: the paths through which their product installs Rerail, runs it and
reads its output.

A minimal workflow:

```yaml
name: Rerail canary
run-name: rerail canary ${{ inputs.request_id }}
on:
  workflow_dispatch:
    inputs:
      core: { required: true, type: string }
      packs: { required: true, type: string }
      request_id: { required: true, type: string }
      rerail_run: { required: false, type: string }
permissions:
  contents: read
jobs:
  canary:
    runs-on: ubuntu-24.04
    timeout-minutes: 40
    steps:
      - uses: actions/checkout@v6
      - name: Rerail's run
        env:
          RERAIL_RUN: ${{ inputs.rerail_run }}
        run: echo "started by $RERAIL_RUN"
      # Install the candidate, run this product's checks, and write result.json.
      - name: Checks
        env:
          CORE: ${{ inputs.core }}
          PACKS: ${{ inputs.packs }}
        run: ./scripts/rerail-canary.sh "$CORE" "$PACKS" > "$RUNNER_TEMP/result.json"
      - if: always()
        uses: actions/upload-artifact@v6
        with:
          name: rerail-canary
          path: ${{ runner.temp }}/result.json
```

Pass the inputs through `env`, as above, never straight into a `run:` line: they come from another repository's run.
