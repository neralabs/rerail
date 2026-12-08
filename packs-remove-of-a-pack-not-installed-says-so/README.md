# Rule packs: report missing targets when removing packs

For [pull request #1516](https://github.com/neralabs/rerail/pull/1516), head cf0af366c080. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should removing a missing pack fail before Rerail uninstalls anything?**

**We recommend:** approve the error and exit code. A typo should stop the request and leave the other packs installed.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 162 lines in 5 files: 38 ship, 124 are tests and text | Maintainer. The CLI wording and exit code need a person's approval. | Hosted checks. The whole suite and hosted checks have not run. | 4 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Missing pack removal | Say the pack did not match _(#1303)_ | The typo looked like success _(CLI before the fix)_ | Closes the gap. |

A user installed a rule pack and tried to remove `typscript` in #1303.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Missing pack removal | The expected behavior in #1303 and the removal paragraph in `docs/rule-packs.md`. | The CLI invented a package name for an unmatched ID. npm treated uninstalling that name as a successful no-op. |

</details>

## 3. Where to look

1. **Read first**, 2 min: `packs-cli.ts`: check every target under the pack lock. Does a missing target fail before `store.remove` runs?
2. 1 min: `rule-pack-store.ts`: use the direct dependency names.

**Then skim**, 1 min: See `packs-remove-cli.test.ts` for the two missing-folder cases and the mixed requests.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Check targets, low risk: the first five checks hold. CI at this head holds with a limit for every change.">

A maintainer approves the CLI change.

<details><summary>Each half mark's limit</summary>

| Change | Check | It holds with this limit |
|---|---|---|
| Check targets | CI at this head | Hosted checks did not run. |

</details>

## 5. The changes

**Check targets before uninstalling**, low risk: Use npm's direct dependency names for removal, even when a pack's files are missing.

<details><summary><b>6. The decisions</b></summary>

**What should happen when one name in a removal request is missing?**

**We chose** Fail before removing anything. **Would change our mind:** A separate, explicit request to remove whatever matches would be a different command contract.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Resolve the batch first **(chosen)** | A clear failure and no partial removal. | Read npm's direct dependency record under the same lock as the uninstall. | A caller that relied on an absent name returning exit 0 must handle exit 1. |
| Warn but return success | A person sees the missing name. | An extra line to stderr. | A script still sees success. |
| Remove each match before checking the next | Matching packs are removed despite the typo. | May leave a request partly done. | The other packs do not stay installed as #1303 asks. |

**Evidence.** The two mixed requests check the error and confirm that the other pack still loads.

</details>

<details><summary><b>7. How it fits</b></summary>

#1322, #1435 and #1496 also edit `docs/rule-packs.md`. All three Git trial merges were clean. #1496 changes pack update selection in `src/setup/rule-pack-store.ts`; removal lookup is separate.

</details>

<details><summary><b>8. What is not covered</b>: 4 not verified</summary>

1. **macOS** Not run.
2. **Checks not run** Whole suites, fresh Linux and Windows repeats, and hosted CI.
3. **Untested removal cases** The tests do not cover lock contention or a successful removal that leaves an unrelated pack listed.
4. **Other removal errors** By-name removal can restore another holder whose files are missing. A broken manifest still looks like a missing pack.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description records what happened before and after, the controls, and what was not covered.

| Where | What ran | Result |
|---|---|---|
| Linux x64 and Windows 11 | Seven CLI cases at dc7543b7d1; one case on older source 6163dcefb7 | All seven passed at the head on each system. The sole third-party case failed on older source: the npm record remained after exit 0. |
| Linux x64 | Built CLI at 4fc9ac55b9, two runs per build with a local pack installed | The typo exited 0 twice before and 1 twice after. Both controls kept their exits and output. |
| Windows 11 | 30 rounds at 4fc9ac55b9 beside both shard neighbours | Each round passed 17 tests. This was before the sole-holder fixture switched to a third-party package. |
| Linux x64 | Earlier comparison: 87 common unit and 3 integration files on 4fc9ac55b9 and 6163dcefb7 source | Each build passed 2,711 unit tests and 6 integration tests. Each skipped 25 unit tests, with none failed. |
| Windows 11 | Earlier comparison: same 87 common unit files on both builds | Each passed 2,638 tests and skipped 97. Both failed the same daemon restart test with read ECONNRESET. |

**Sources.** Diff from merge base 6163dcefb7 to dc7543b7d1 and test results from 8 December 2026. Earlier runs are identified separately.

</details>
