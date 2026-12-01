# The updatePacks case sees each install the stand-in npm makes

For [pull request #1297](https://github.com/neralabs/rerail/pull/1297), head 80592e9ecb. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May the stand-in npm date each `package.json` it rewrites after the last, and the updatePacks case hold the file clock still?**

**We recommend:** approve it: with the clock held still, `main`'s stand-in fails the case every run (10 of 10 on Linux and Windows 11) and this head passes; unforced, `main` failed 8 of 30 on Linux 6.12.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 40 lines in 2 files: 0 ship, 40 are the tests it changes, 0 are other tests and text | Fast. One test helper and one test file, no product code. | CI. Its Linux and Windows unit jobs on GitHub's runners. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Each install seen | Each install reaches the catalog _(case title)_ | Old catalog came back _(repeats)_ | Closes the gap. |
| Checked in every run | The case checks the dating _(case title)_ | It did, by chance _(repeats)_ | Closes the gap. |

Found on 30 November 2026 on a 16-core Linux x64 machine with kernel 6.12: the case failed 9 of 30 runs at `main`.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Each install seen | `test/setup/rule-pack-store.test.ts:722` at this head, the case's title (702 at `main` 9b91ea0d97); `test/support/installed-packs.ts`, the file's first lines, for the stand-in. | The stand-in relinks the pack and rewrites the packs folder's `package.json`; from 1.0.0 to 1.1.0 no size changes. When the rewrite fell in the tick of the write before it, `loadRuleCatalog`'s stamp (each file's time and size) did not move and the catalog read before the install came back. |
| Checked in every run | `test/setup/rule-pack-store.test.ts:722` at this head, the case's title. | Whether two writes share a tick depends on the machine's file clock and the run's timing, which no test controlled. |

</details>

## 3. Where to look

1. **Read first**, 3 min: `installed-packs.ts`: `writeDatedAfter` and its call in `record`. Does a later time on the rewritten file give the stamp the fact npm's install gives it?
2. 2 min: `rule-pack-store.test.ts`: `holdFileClockStill`, the `node:fs` spy and the reset in `afterEach`.

**Then skim**, 1 min: `installedStamp` and `fileStamp` in `src/engine/catalog/rule-catalog.ts`, which read each file's time and size.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Dated rewrite, low risk: Windows 11: no new failure does not hold yet. CI at this head holds with a limit for every change.">

One change, low risk: one test helper and one case; the product and every other case are as they were.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Dated rewrite | Windows 11: no new failure | No review at this head yet. |
| Dated rewrite | CI at this head | No CI run on GitHub at this head yet. |

</details>

## 5. The changes

**Each install seen, every run**, low risk: Clock held still: `main`'s stand-in failed every run; here none did.

<details><summary><b>6. The decisions</b></summary>

**Which fact does the stand-in give the catalog's stamp at each install?**

**We chose** a later time on the rewritten `package.json`, the fact npm's own install gives, with the sizes npm leaves. **Would change our mind:** A stamp that reads more than each file's time and size, or a real install that changes a size.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| A later time on the rewrite **(chosen)** | What npm gives: a write seconds after the last, every size the same. The case still needs the stamp to read times. | A file time the helper sets when the clock did not move. | Nothing a run showed. |
| A size that differs | The stamp sees it on any clock. | A record npm never writes. | The case would pass a stamp that read sizes alone, which misses a person's 1.0.0 to 1.1.0 update. |
| A content hash in the stamp | The firmest fact. | A product change to `rule-catalog.ts` made for a test, and a hash per pack at each load. | Nothing, but npm's installs already move the times. |
| Wait until the clock moves | No time set by hand. | Up to a tick per install, across 30 test files. | It waits where a fact the helper owns can decide. |

**Evidence.** The stamp is each file's `mtimeMs:size` (`fileStamp`, `installedStamp` in `rule-catalog.ts`), and the real store installs with `--save-exact` (`src/setup/rule-pack-store.ts`), so npm records `1.1.0` where it recorded `1.0.0`. With the clock held still in the case, `main`'s stand-in failed it every run and this head passed every run, on Linux and on Windows 11.

**How does the case hold the file clock still?**

**We chose** a `node:fs` spy for the file, frozen only inside the updatePacks case and reset in `afterEach`, as `rm` is. **Would change our mind:** A stand-in npm that takes a clock.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Spy on node:fs, set in the case **(chosen)** | Every write the case makes, by the test file or a module it loads, dated at one time. | A spy over the whole file that calls the real function in every other case. | Nothing a run showed: no other case's result differs. |
| An option of the helper | Only the helper's own writes held. | A signature change for one case. | The product's own writes stay on the real clock. |
| Fake timers | Nothing here. | None. | They do not move file times, which the file system sets. |

**Evidence.** A check added for one run over the whole file found frozen writes in the updatePacks case alone, and in 14 cases once the reset was removed; 54 of 54 cases passed both with the clock and with the file before it, no case differing (Linux 7.0).

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing has to merge first: two commits on `main` 9b91ea0d97, and nothing needs them. No open pull request changes `test/support/installed-packs.ts` or `test/setup/rule-pack-store.test.ts`; the head merges with `main` with no Git merge conflict.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 1 limit that stays</summary>

1. **macOS** never ran.
2. **GitHub's Linux runner** whether its kernel ticks in 4 ms steps was not checked, so how often CI met the failure is not known.
3. **`npm test`** the whole suite was not run at the head; every test file that imports the helper ran at the first commit, whose helper is this head's, on Linux and Windows.

**Limits that stay**

- On a file system whose times move in 2-second steps, two installs in one step would still share a time; no test runs on one.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs on `main` and here.

| Where | What ran | Result |
|---|---|---|
| Linux x64 7.0 and Windows 11 | The file 10 times here over `main`'s stand-in | The case failed 10 of 10 on each, at line 741; the other 53 cases passed. |
| Linux x64 7.0 | The dating weakened, then removed, 5 times each; the held clock's reach checked over the whole file | Each weakened form: 5 of 5 failed. Frozen writes in the one case alone; 14 cases with the reset removed. |
| Linux x64 7.0 and Windows 11 | Here, 30 times beside the files CI's shard for this change runs before and after it | 0 of 30 failed on each. |
| Linux x64 6.12 | Before the held clock: the file 30 times with `main`'s helper and 30 times at the first commit | `main`: 8 of 30 failed at line 720. First commit: 0 of 30. |
| Linux and Windows 11 | Every test file that imports the helper, at the first commit | Linux 7.0: 1,241 passed at `main` and there. Windows: 1,244 passed, 0 failed. |

**Sources.** The branch at bf4e72f196 and its diff against `main` 9b91ea0d97, read on 1 December 2026; runs at bf4e72f196, at its first commit ae405f4536 and at `main` 9b91ea0d97 on a 16-core Linux x64 machine with kernel 6.12, a Linux x64 machine with kernel 7.0 and Windows 11; #1282 for the runs at `main` on 30 November.

</details>
