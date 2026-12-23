# Store: an I/O error names what the store did and the path

For the pull request of branch `JeanFrancoisGagne/a-store-error-names-its-operation-and-file`, not opened yet, head f84f6fc6ca26. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should every store I/O error say what the store did and to which file?**

**We recommend:** name the operation and path in every store I/O error and remove the conversion that named none, after the message's present first words.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 368 lines in 16 files: 262 ship, 106 are tests and text | User-facing text. A person approves a change to an error's words. | Windows CI. Linux ran the cases; this pull request's CI runs Windows. | 1 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A. Error text | Explain failures _(our reading)_ | No file or operation _(issue #1740)_ | Closes the gap. |
| B. No pathless I/O error | Every error names a file _(issue #1740)_ | Sixteen calls named none _(Linux test)_ | Closes the gap. |

Nine Windows unit jobs in #1740 failed with a store I/O error that named no file.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A. Error text | At main, `base.rs:234` prints `content store I/O error: {error}`. | The conversion at `base.rs:262` received only the system error. |
| B. No pathless I/O error | The issue asks to give `StoreError::Io` its operation and path. | They converted through `From<io::Error>`, which carries no path. |

</details>

## 3. Where to look

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, Name the operation and path, low risk, 203 lines; B, No I/O error without a path, low risk, 59 lines. Read first: base.rs, overlay.rs, stored.rs. To skim: 105 lines of tests and 1 line of the new message.">

1. **Read first**, 3 min: `base.rs`: `StoreError::File` and `StoreError::io`. Does the message keep its first words and add the operation and path?
2. **Read first**, 3 min: `overlay.rs`: the spill files and the NotFound match. Does a spilled layer removed under a reader still read as no layer?
3. **Read first**, 2 min: `stored.rs`: the atoms block errors. Does each block error name the block's own file?
4. 6 min: `segments.rs`, `scope_lease.rs`, `kept_facts.rs`, `collection_guard.rs`, `mod.rs`, `reclamation.rs`, `lib.rs`, `roots.rs`.
5. 2 min: `capture.rs`, `prefilter.rs`: the capture's folders and files.

**Then skim**, 1 min: Check the seven cases and the release note.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, Errors, low risk: rules scan: nothing new does not hold yet, Windows 11: no new failure holds with a limit. B, Conversion, low risk: rules scan: nothing new does not hold yet, Windows 11: no new failure holds with a limit. CI at this head does not hold yet for every change.">

Start with base.rs. Windows CI must run the cases.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| A. Errors | rules scan: nothing new | A person approves the new wording of a user-facing error. |
| A. Errors | Windows 11: no new failure | The support bundle replaces the home folder, user and computer names in these paths, as for every engine error. |
| B. Conversion | rules scan: nothing new | Windows: none of the seven cases has run there. |
| B. Conversion | Windows 11: no new failure | A path in these messages reaches daemon.log and the audit's failure records, as the store crates' paths do. |
| A and B | CI at this head | Check the Windows Rust job runs the store cases at this head. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. Name the operation and path**, low risk. A store I/O error named no file. Now it names the operation and the path.

- **Problem:** A store I/O error converted through From&lt;io::Error> and kept only the system's message.
- **Who meets it:** Anyone reading a failed check in daemon.log, an audit or a scan's report.
- **What it does:** A new StoreError::File carries the operation and path; the store and atoms crates' I/O calls build it, bar a new segment file, whose lease's error text names the file.
- **Risk:** Low: most calls copy the path only when they fail; four, none in a loop, join a short path before the call.
- **Check:** Read each map_err for the right operation and path.
- **Picture:** Before, the error named no file. After, it names the operation and the file.
- **Method:** On Linux x64 write a segment into a folder that is a file, and read a missing atoms block; compare the messages.

**B. No I/O error without a path**, low risk. The overlay, folder snapshot and capture named no file. Now they do, and no ? can drop the path.

- **Problem:** Sixteen I/O calls outside the store crates converted through From&lt;io::Error>, and the store's prefilter capture boxed five into SQLite errors: each kept only the system's message.
- **Who meets it:** Anyone whose rule run fails in the overlay's spill files or a folder snapshot.
- **What it does:** Each call names its operation and path, a copy both files; the conversion and StoreError::Io are removed, so no ? makes a store error without a path, and the capture returns the store's own error in place of a SQLite one.
- **Risk:** Low: the overlay's NotFound match reads the new variant, and a case holds it.
- **Check:** Read the overlay's load for its NotFound match, the capture's step for its store result, and each map_err for its operation and path.
- **Picture:** Before, twenty-one calls named no file. After, none does.
- **Method:** On Linux x64 block an overlay's spill folder and a capture's atoms blocks folder with a file and compare the messages; compile without the conversion.

</details>

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

Built on main 75812009b9, after #1789, and merges with main 843fafcc39 cleanly. The other part of #1740 is a separate pull request; each stands alone.

Built on main with #1789. Merges with main cleanly; has Git merge conflicts with the other part of #1740 in three files.

**Shared files.** With the other part of #1740 at 3d5c72b06f, Git stops in atoms/src/stored.rs (three blocks), segments.rs (two blocks) and reclamation.rs (one block): whichever lands second keeps that change's publish calls with this change's error mapping, and gives that change's new I/O calls a path, since this change removes the conversion from io::Error.

</details>

<details><summary><b>8. What is not covered</b>: 1 not verified, 1 limit that stays</summary>

1. **Windows** The seven cases ran on Linux only; the Windows Rust job's list holds none. All of npm test passed on Windows in our fork at f84f6fc6ca.

**Limits that stay**

- The support bundle replaces the home folder, user and computer names in these paths, as for every engine error.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

See Before and after for the messages and How you tested it for each run.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | Main | The three message cases that ran failed with the messages that name no file. |
| Linux x64 | This head | The seven cases pass and each single reversal fails only its own cases, the capture's among them. |
| Linux x64 | Every site | With From and StoreError::Io gone, the 75 packages that reach the store crate compiled with all their targets. |

**Sources.** Issue #1740 records the nine failures; the Linux store tests show the messages; Git supplies line counts and trial merges.

</details>
