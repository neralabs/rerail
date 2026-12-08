# 0785. A file gone when a run reads it has left the corpus, and fails no rule

Status: built. Builds on 0727 (a checkout's `.rerail` rules check each edit in a resident session) and 0300 (a run's
texts held from its digests).

## Intro

A `.rerail` run lists its files first (Git's status in a work tree, or a list an earlier run kept while the file
journal names no change; a run given its files takes them as given) and reads each one later, before the first wave
(`look_up` in `corpus.rs`) or in a wave. On a large checkout the two are minutes apart, and coding agents, their
worktrees and build tools create and delete files all the time. A file deleted in between, or one under a folder
replaced by a file, failed its read with `NotFound` (or `NotADirectory`), which both read sites turned into
`Error::Plan("<file>: No such file or directory (os error 2)")`. The run ended; the policy running at the time (any
rule, not one tied to that file) was recorded as a failure, `The .rerail engine could not run this rule: <policy>:
<file>: No such file or directory (os error 2)`, and every other policy ran again from the start without it
(`rr_host/run.rs`'s `run_each`). The check was recorded `failed`, and on the repository that showed it the rerun cost
minutes and could push the check past its deadline.

The reads already spared one case: a text document that is not UTF-8 reads as no document (`Ok(None)`), and the wave
drops it (`take`'s `Ok(None)` arm, whatever the document's language).

## Decision

1. **A file gone when it is read is no document** (`corpus.rs`, in `look_up` and in the wave's `resolve`): a read
   failing with `NotFound` or `NotADirectory` gives `Ok(None)` for a file of any language, as the `InvalidData` arm
   does for a text document. `look_up` leaves it unread, so the wave reads it again and drops it; a grammar document
   (a `.ts` file) is dropped the same way, since the wave drops every `Ok(None)`. It has no rows and no findings, as a
   file deleted before the listing has none. Other read errors (no permission, an I/O error) still fail the run: the
   file is there and the run could not check it.
2. **A kept list that names a deleted file reads the same.** A list reused because the journal had not yet named a
   deletion reads that file as gone too. Such a list is still the journal's defect, which this does not change.
3. **The same race elsewhere reads the same.** An artifact's input digest (`corpus/inputs.rs`'s `inputs_digest`)
   leaves out an input gone between the walk and its read, and a directory snapshot
   (`facts/observe/roots.rs`'s `directory_tree`) leaves out a file gone between its folder's listing and its read.

Rejected: listing again before each read (a second listing per window costs what the first did, and the file can still
go after it); retrying the failed policy alone (it meets the same read, and the other policies' rerun is the cost to
avoid); recording a gone file as a place the session could not check (a file deleted is no file left to check).

## Checked

- `rr_host/tests.rs` `a_given_file_gone_when_it_is_read_has_left_the_corpus`: a run given `a.ts`, `gone.ts` (no
  such file) and `a.ts/b.ts` (under a file) has no failure and `a.ts`'s findings alone; before, the policy failed
  with `gone.ts: No such file or directory (os error 2)`.
- `rr-runner.test.ts` "runs on when a file it is given is gone when read, deleted since the listing or under a folder
  now a file, and fails no rule": the same through `runRerailPolicies`, status `completed`.
