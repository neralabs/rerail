# Scrub: keep readable ledger records that resemble padding

For [pull request #1524](https://github.com/neralabs/rerail/pull/1524), head 7313ecdd51. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Which ledger lines should scrub treat as its own padding?**

**We recommend:** Match the whole line the writer emits, and keep repaired records distinct from padding.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 653 lines in 7 files: 32 ship, 621 are tests and text | Person reviews. REVIEW.md requires approval for CLI code. | Audit and test runs. Earlier audit and repeats do not cover the merge. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Keep session history | Remove temporary lines _(command reference)_ | Readable record unchanged or lost _(Linux x64 run)_ | Closes the gap. |

The review after #1447 found the problem. A Linux x64 regression run confirmed it.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Keep session history | The prior command reference describes removing temporary reserve lines on a later scrub (docs/reference.md:197 at 6163dcefb7). | The scrub reader looked only at the start of the line. A repair could also write bytes identical to padding. |

</details>

## 3. Where to look

1. **Read first**, 2 min: scrub-cli.ts: reading padding and writing repairs. Does a repaired line stay distinct from padding without changing its JSON value?

**Then skim**, 2 min: Read the two-pass regression cases and the genuine-padding control. The description lists the limits of the tests.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Keep records, high risk: rules scan: nothing new does not hold yet, Windows 11: no new failure holds with a limit. CI at this head does not hold yet for every change.">

Start with the padding match. A wrong match can drop a record.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Keep records | rules scan: nothing new | The description names nine limits from the prior independent audit. The merge needs a fresh audit. |
| Keep records | Windows 11: no new failure | Scrub cannot distinguish a record already stored in the exact padding form. The fix does not recover lost records. |
| Keep records | CI at this head | No pull request CI has run at this commit. |

</details>

## 5. The changes

**Keep readable ledger records**, high risk: Both repair cases failed without the fix and passed with it at aff7cf9f9d; the genuine-padding control also passed.

<details><summary><b>6. The decisions</b></summary>

**Keep the existing form or mark padding with a new one?**

**We chose** Match the exact existing form. **Would change our mind:** An existing padding writer that emits a different form.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Match the full existing line **(chosen)** | Keeps the existing padding readable. | The reader checks the value and the ending as well as the prefix. | No stored format change. |
| Write a new padding format | Marks newly written padding differently. | The reader would need both formats. | Older readers would not recognize new padding. |

**Evidence.** The Linux x64 and Windows 11 padding cases at aff7cf9f9d distinguish the intended reader from four wrong readers.

**How should a repaired record avoid the padding form?**

**We chose** Add JSON whitespace when the repaired record would otherwise match padding. **Would change our mind:** A reader that strips whitespace inside a record before comparing it to padding.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Space after the opening brace **(chosen)** | Distinguishes the repaired record, including an empty value. | One more byte on the affected line. | The parsed JSON value stays the same. |
| Escape the spaces in the value | Keeps the rest of the line's spacing. | Does not distinguish an empty value from padding. | The empty-value case fails. |

**Evidence.** The empty-value case rejected the escape-only variant in the Linux x64 and Windows 11 runs at aff7cf9f9d.

</details>

<details><summary><b>7. How it fits</b></summary>

Follows merged #1447. After #1438 moved its note into the changelog, this fix's wording went into a pending note. #1490 has merged. #1450 shares the checker test. #1502 shares the command reference. Both trial merges are clean.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 2 limits that stay</summary>

1. **Independent audit** The description lists nine known test limits from the prior audit. The prior audit does not cover the merge.
2. **Repeat runs** Linux x64 and Windows 11 each passed 30 of 30 at 651f66984175. Main changed shared files. Repeat runs are owed at the merge.
3. **Other checks** The Windows importer comparison is due. Five files that need pack data were left out. The whole npm test suite, full fork plan and macOS did not run.

**Limits that stay**

- A later scrub cannot recover a record an earlier scrub dropped.
- A pass still reads the whole ledger into memory. Peak memory on the largest ledger was not measured.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

See How you tested it for revision and platform details, and Known test limits for what the tests do not prove.

| Where | What ran | Result |
|---|---|---|
| Linux x64 and Windows 11 | Two-pass repair and padding cases at aff7cf9f9d | Two repairs fail without the fix and pass with it. Ten padding cases pass, including genuine padding. |
| Linux x64 | Pre-commit and release-note checks at cd68cbedb9b7 | Both passed, including TypeScript and the note check against pinned main. |
| Linux x64 | The same 68 importer files at d5f10c3310a3 and cd68cbedb9b7 | 2,057 passed on main and 2,068 passed at the merge. Each skipped 18 and failed none. |
| Windows 11 | Four changed test files and seven shard neighbours at cd68cbedb9b7 | The warmup passed 361 cases, skipped 29 and failed none. |
| Linux x64 and Windows 11 | Repeat runs at 651f66984175 | 30 of 30 rounds on each platform for the four changed files. These are not results at the merge. |

**Sources.** Diff from d5f10c3310a3 to cd68cbedb9b7. The description names the prior revisions and the tests.

</details>
