# Tests: the one-reader cases pass when a turn end comes late

For the pull request of branch `JeanFrancoisGagne/a-shared-read-is-set-up-by-its-case`, not opened yet, head 77ec71cfbff7. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May the two one-reader cases hold the first turn end's read while two more sessions' turns end, and expect two reads where they expected one?**

**We recommend:** approve: two tests and one scene option change, no product code; both cases fail for a reader per session and for a read per turn end.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 112 lines in 2 files: 0 ship, 111 are the tests it changes, 1 are other tests and text | Bot review. Tests only; no high-risk path. | Nothing. It stands alone and merges with main cleanly. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Turn ends together | Together asks share one read _(docs)_ | The case assumed together _(CI, issue probe)_ | Closes the gap. |

Found on GitHub's Linux runner in CI run 51477551630, on a change touching neither the case nor the reader.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Turn ends together | docs/attribution-registry.md:43, C5: "Boundaries that come together ask for one read"; :350-352 says together means while the read prepares. | The two cases assumed the second turn end reached the bridge before the first read cleared `wholePreparing`, which a busy runner does not keep. |

</details>

## 3. Where to look

1. **Read first**, 5 min: `watched-checkouts.test.ts`: `whileListing`, `turnsEndWhileOneLists`. Do the later turn ends ask while the first read is held, past the span that would share it?
2. 1 min: `attribution-scene.ts`: `SceneOptions.discoveryWaitMs`.

**Then skim**, 1 min: Nothing else changes.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Held read, low risk: independent review does not hold yet, Windows 11: no new failure holds with a limit. CI at this head holds with a limit for every change.">

Start with `whileListing`.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Held read | independent review | The automated reviewer read d0f2d0cf8ea9 and asked for one comment, added at this head. |
| Held read | Windows 11: no new failure | No Windows 11 run; our fork ran it on Windows Server 2025, 30 of 30 rounds. |
| Held read | CI at this head | Not run on the pull request's CI yet. |

</details>

## 5. The changes

**Cases set up the shared read**, low risk: Each one-reader case holds the first read while two more turns end, and expects two reads.

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

It stands alone on main. #1744 also changes `attribution-scene.ts`, which Git merges with this cleanly.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 2 limits that stay</summary>

1. **Windows 11** did not run; Windows Server 2025 passed in our fork.
2. **macOS** never ran.

**Limits that stay**

- A first read that lists nothing in the checkout leaves the case waiting until its time limit, not at an assertion.
- The first round of each case still ends its turns together; it is not counted.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "Before and after" holds the probe, "How you tested it" the runs.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | At d0f2d0cf8ea9: the changed file; each reversal alone; main's cases with every turn end given its own read | 11 of 11; each reversal fails both cases; main's two fail with CI's message. |

**Sources.** The branch and its diff on main 843fafcc3942, read on 24 December 2026.

</details>
