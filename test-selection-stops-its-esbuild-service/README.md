# Test selection stops esbuild's service and builds 50 test files at once

For [pull request #1451](https://github.com/neralabs/rerail/pull/1451), head 10fbed961c. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May test selection stop esbuild's service once its builds end, and bundle at most 50 test files a build?**

**We recommend:** approve it: `test-selection.test.mjs` alone peaks at 2.9 GB on Windows 11 here against 15.1 GB at `main`, and the selection is the same, file for file and shard for shard, for 43 change lists.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 110 lines in 2 files: 0 ship, 24 run in every test run, 86 are tests and text | Fast. CI tooling and its test; no product code. | Nothing. Merges with `main`; no open pull request changes its files. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| The idle esbuild service | Memory while the builds run _(code comment)_ | An idle service of 7.5 GB _(lab run)_ | Closes the gap. |
| One build's size | Each test file's closure _(issue)_ | 480 MB back, a 6 GB service _(lab run)_ | Closes the gap. |

Found on 5 December 2026: the test file alone took a 16 GB Windows 11 machine to 0.7 GB of free commit.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| The idle esbuild service | `importClosures()` in `scripts/check/ci/test-selection.mjs:300` at `main` 328864acf9. | esbuild's long-lived service was imported and never stopped. |
| One build's size | #1280, and `bundle()` in `scripts/check/ci/test-selection.mjs:261` at `main` 328864acf9. | Every entry was bundled in one build, which returns every whole bundle at once. |

</details>

## 3. Where to look

1. **Read first**, 3 min: `test-selection.mjs`: `importClosures()` and `bundleInParts()`. Does any caller run two selections at once in one process?

**Then skim**, 2 min: Two of the three new cases stand in for esbuild and put the real one back after; the third runs it over four files. Nothing else changes.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. esbuild builds, low risk: independent review does not hold yet. CI at this head holds with a limit for every change.">

One change, low risk: one CI script and its test; what is selected is the same.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| esbuild builds | independent review | No review by a second reader has run on this head yet. |
| esbuild builds | CI at this head | CI on GitHub runs at this head; the case failed a Windows shard of #1449 on 5 December. |

</details>

## 5. The changes

**Smaller builds, and the service stops**, low risk: On Windows 11 the test file held 15.1 GB in two esbuild services; now 2.9 GB, one service.

<details><summary><b>6. The decisions</b></summary>

**Where does the esbuild service stop?**

**We chose** in `importClosures()`, in a `finally` after its builds. **Would change our mind:** A caller that runs several selections at once in one process, which would share one service.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| In `importClosures()` **(chosen)** | No idle service in any caller. | Six lines. | Nothing found. |
| In the test file only | The test file's peak falls. | A hook in the test file. | Other callers in a process that lives on keep the service. |

**Evidence.** esbuild 0.28.2 starts a new service on the next build after `stop()`; at most one service is alive at a time here on Windows 11.

**How does a selection keep each build small?**

**We chose** 50 entries a build, each closure read as today. **Would change our mind:** A maintainer who wants the metafile walk's wider selection, which runs every test that loads a changed module.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| 50 entries a build **(chosen)** | The same selection; the service near 1.3 GB, in as long. | One loop and a constant. | The code of each bundle still comes back, a build at a time. |
| Split build, closure from its outputs and chunks | About 1.0 GB and 18 MB of code back. | A short walk over the outputs. | 508 of 925 closures wider and one narrower: a test can be missed. |
| Split build, closure a walk of `metafile.inputs` | About 1.1 GB, 18 MB of code back, never narrower. | A short walk over the inputs. | 515 of 925 closures wider: 6 of 43 changes select more tests. |

**Evidence.** Tree shaking drops modules a test imports but never calls; the metafile keeps them. One change of 10 files selects 61 test files at `main` and 144 by the walk.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing has to merge first: the branch stands on `main` 328864acf9, and Git merges it with `main` with no conflict. No open pull request changes `scripts/check/ci/test-selection.mjs` or its test file; this closes #1280; the walk of decision 2 would be its own change.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 2 limits that stay</summary>

1. **macOS** never ran.
2. **GitHub's runner** its failure was not run again; the lab machines show the cause and its removal.
3. **The build size** measured once a size on Linux x64: 25 to 200 entries took 7.0 to 7.5 s, from 900 to 2,344 MB.

**Limits that stay**

- No case holds a memory bound: the cases hold the facts that decide it.
- Reading closures from the metafile alone is left to a change of its own.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs at `main` and at the head.

| Where | What ran | Result |
|---|---|---|
| Windows 11 | The file alone, each process sampled once a second | `main`: 15,139 MB, two services. Head: 2,902 MB, one at a time. |
| Linux x64 | The same, in one run | `main`: 7,473 MB. Head: 2,686 MB. |
| Linux x64 | `main`'s script and the head's over 648 entries and 43 change lists | Every closure and every selection the same. |
| Linux x64, Windows 11 | The stop and size cases at `main`'s script, and each mutant | Each fails; here all three new cases pass. |
| Linux x64, Windows 11 | The 14 test files that reach the change, and the file with its CI shard neighbours | All pass. |

**Sources.** The branch at 10fbed961c and its diff against `main` 328864acf9, read on 5 December 2026; runs on Linux x64 and Windows 11 machines.

</details>
