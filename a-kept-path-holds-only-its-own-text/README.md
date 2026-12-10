# Keep relative file paths without their checkout prefixes

For [pull request #1572](https://github.com/neralabs/rerail/pull/1572), head 26453857e59a. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**What should a watched checkout keep for each file path?**

1. Keep the same relative path as a string of its own.

**We recommend:** Copy the relative path so the checkout prefix can be collected.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 127 lines in 3 files: 6 ship, 121 are tests and text | Performance. The paths Rerail uses and shows stay the same. | Nothing. The copy does not depend on another change. | 1 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Watch path memory | Keep the relative path _(issue expectation)_ | Can keep the absolute path too _(report #1195)_ | Closes the gap, changes answer 1. Copy the relative path after normalizing separators. |

Reported in #1195 when watching files under long checkout paths.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Watch path memory | `src/engine/code-rule/code-rule-bridge.ts:2242` at `6bdc64043be1` strips the checkout prefix and normalizes separators. | V8 can keep a slice as a view of the full path. On Windows, separator replacement can return its input when a relative filename has no separator. |

</details>

## 3. Where to look

1. **Read first**, 1 min: `code-rule-bridge.ts`: `walkPath` and `ownString`. Do path spelling and the fallback stay the same?

**Then skim**, 1 min: `test/engine/code-rule/bridge/kept-paths.test.ts` walks a linked checkout before taking a V8 heap snapshot.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Path copy, low risk: the first five checks hold. CI at this head does not hold yet for every change.">

Check whether the relative path keeps the full path alive.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Path copy | CI at this head | No CI result at this commit. |

</details>

## 5. The changes

**Copy the relative path**, low risk: A relative path has its own copy of the text it needs.

<details><summary><b>6. The decisions</b></summary>

**How should the bridge make the relative path independent?** (ask 1)

**We chose** Join two pieces of the relative path after normalizing separators. **Would change our mind:** A simpler copy with the same retained-path result.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Keep returning the slice | No copy after the prefix check. | A slice can keep the full absolute path alive. | The heap expectation in #1195. |
| Join two pieces of the relative path **(chosen)** | The same path text with its own storage. | Copies the relative text. | No path spelling or rule changes. |
| Use the fallback for every path | The existing fallback's path calculation for every file. | Repeats work the prefix check already does. | On POSIX, a root entry can still keep an absolute-length backing string. |

**Evidence.** Removing the copy leaves 20 slices on Debian 13 x64 and 10 on Windows 11. Keeping the copy leaves zero on both.

</details>

<details><summary><b>7. How it fits</b></summary>

The change stands alone on main. Its copy does not change how main handles large unread files or claims early edits.

**Shared bridge file.** Git reports a conflict with the held draft that also changes the bridge. If this lands first, that draft can use the copy from main. If that draft lands first with the same copy, this fix is redundant.

</details>

<details><summary><b>8. What is not covered</b>: 1 not verified, 3 limits that stay</summary>

1. **Full suite and importer comparison** did not run at this commit.

**Limits that stay**

- At the checkout root the basename is the relative name. A slice kept by both the walk and another owner still counts. A separate slice with the same text does not count.
- The case tests one linked checkout. It does not measure total daemon memory or copy cost at scale.
- The case reads the snapshot from WorktreeView.take. It counts only direct slices whose backing text shows the checkout path within V8's 1,024-character display limit.

</details>

## 9. What we ask of you

Ask 1 rules on answer 1.

1. **Should the bridge copy the relative path after normalizing it?** We recommend keep the same relative text without the checkout prefix.

<details><summary><b>10. Evidence</b></summary>

The regression follows slices to their backing strings in the V8 heap snapshot after a linked checkout walk.

| Where | What ran | Result |
|---|---|---|
| Debian 13 x64 | Remove the copy, then run the unpatched case | 20 slices, one failure at 650 ms; then zero, one pass at 622 ms. |
| Debian 13 x64 | Cut the names from one long listing, or copy only the keys | 20 slices in each run, one failure at 598 ms and one at 557 ms. |
| Windows 11 | Remove the copy, then run the unpatched case | 10 slices, one failure at 3,114 ms; then zero, one pass at 2,134 ms. |
| Windows 11 | Normalize the absolute path before slicing | 20 slices, one failure at 2,164 ms. |
| Debian 13 x64 and Windows 11 | Hold a separate absolute name in the heap | Zero slices, one pass on each system. 634 ms and 2,529 ms. |
| Debian 13 x64 and Windows 11 | Oversized-file reports and early edit claims at the earlier merge | Seven existing cases passed on each system. |

**Sources.** The case checks the 20 expected names in the keys and the values' path fields. In the heap it counts distinct slices among those strings whose backing text shows the checkout prefix in either separator spelling.

</details>
