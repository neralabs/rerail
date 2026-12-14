# Attribution A/B: results

The report of the run below of `benchmark/attribution-ab/run.ts`, which writes it. Each row comes from the raw file
named in it (paths relative to the repository root; `tmp/` is ignored by Git, so the raw files stay on the machine
that ran it).

- old: commit 730f4ce761, engine from RERAIL_ENGINE_PATH
- new: commit 730f4ce761 with the working tree's uncommitted changes, engine the tree's own
- runs per scenario and build: 3
- generated: 2026-12-01T02:22:51.788Z
- note: post-bug-fix tree: the new build's dist/ and native engine as rebuilt from the working tree after the bug fixes; run of 2026-11-30

Reproduce (from the repository root, `<old-tree>` a checkout of the old commit with `npm run build:js` done, `<engine>` an
engine built from its `native/`):

```sh
git worktree add --detach <old-tree> <old-commit> && ln -s "$PWD/node_modules" <old-tree>/node_modules
(cd <old-tree> && nice -n 19 npm run build:js)
nice -n 19 node --import tsx benchmark/attribution-ab/run.ts --old <old-tree> --old-engine <engine> --runs 3
git worktree remove --force <old-tree>
```

Steers are counted from hook answers whose text carries the rule's message; `A/X` is subagent X of session A. Audits
are the rows of `audits` that found the rule's violation, with `attribution`, `log_reason` and `audit_claimants` where
the build's store has them (`(no column)`, `(no table)` where it does not). "Read outside main" lists the probe paths
whose access time moved: some process listed the folder or read the file. "Steers correct" judges who was steered
and how often; "Record correct" judges the audits (and, for S7, what was read) against the design's expectation.
"Same outcome" compares, across a build's runs, the agents steered and how often, notes, audits and reads.

## Summary

| Scenario | Constraints | Steers correct (old / new) | Record correct (old / new) | Same outcome every run (old / new) |
| --- | --- | --- | --- | --- |
| S1 | C9, C14 | 3/3 / 3/3 | 0/3 / 3/3 | yes / yes |
| S1b | C9 (leading cd), #1030 | 0/3 / 3/3 | 0/3 / 3/3 | yes / yes |
| S2a | C6, C7 | 3/3 / 3/3 | 0/3 / 3/3 | yes / yes |
| S2b | C6, C9 | 3/3 / 3/3 | 0/3 / 3/3 | yes / yes |
| S2c | C6, C10 (background task) | 0/3 / 3/3 | 0/3 / 3/3 | yes / yes |
| S3 | C12, C13 | 3/3 / 3/3 | 0/3 / 3/3 | yes / yes |
| S4 | C9 (home outranks reach), C11 | 3/3 / 3/3 | 0/3 / 3/3 | yes / yes |
| S5 | C14, C15 | 3/3 / 3/3 | 0/3 / 3/3 | yes / yes |
| S6 | C7 (#1196 class) | 0/3 / 3/3 | 0/3 / 3/3 | yes / yes |
| S7 | C1 | 3/3 / 3/3 | 0/3 / 3/3 | yes / yes |
| S8 | C10 | 0/3 / 3/3 | 0/3 / 3/3 | yes / yes |
| S9 | Lineage (Agents and provenance) | n/a / n/a | 0/3 / 3/3 | yes / yes |

## S1: A person edits worktree w1 (where session B sits idle) while session A's long command runs in main

Constraints: C9, C14. Expected (per the design): Nobody is steered. One audit of w1/person.py: unattributed, Log, owned by no session.

| Build | Run | Steers (agent ×n, at hooks) | Audits that found the violation | Read outside main | Steers correct | Record correct | Raw |
| --- | --- | --- | --- | --- | --- | --- | --- |
| old | 1 | nobody | none | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | yes | no: 0 audits flag w1/person.py | `tmp/attribution-ab/raw/S1/old-run1.json` |
| new | 1 | nobody | w1/person.py: owner -, unattributed, claimants -, log (unattributed) | w1/pkg/, w1/pkg/existing.py | yes | yes | `tmp/attribution-ab/raw/S1/new-run1.json` |
| old | 2 | nobody | none | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | yes | no: 0 audits flag w1/person.py | `tmp/attribution-ab/raw/S1/old-run2.json` |
| new | 2 | nobody | w1/person.py: owner -, unattributed, claimants -, log (unattributed) | w1/pkg/, w1/pkg/existing.py | yes | yes | `tmp/attribution-ab/raw/S1/new-run2.json` |
| old | 3 | nobody | none | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | yes | no: 0 audits flag w1/person.py | `tmp/attribution-ab/raw/S1/old-run3.json` |
| new | 3 | nobody | w1/person.py: owner -, unattributed, claimants -, log (unattributed) | w1/pkg/, w1/pkg/existing.py | yes | yes | `tmp/attribution-ab/raw/S1/new-run3.json` |

## S1b: Session A in main runs `cd ../w1 && python3 tools/gen.py`, which writes in w1 (where session B sits idle)

Constraints: C9 (leading cd), #1030. Expected (per the design): Only A is steered. One audit of w1/pkg/reached.py: writer, claimant A.

| Build | Run | Steers (agent ×n, at hooks) | Audits that found the violation | Read outside main | Steers correct | Record correct | Raw |
| --- | --- | --- | --- | --- | --- | --- | --- |
| old | 1 | nobody | none | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | no: A steered 0×, expected 1× | no: 0 audits flag w1/pkg/reached.py | `tmp/attribution-ab/raw/S1b/old-run1.json` |
| new | 1 | A ×1 (PostToolUse(Bash)) | w1/pkg/reached.py: owner A, writer, claimants A, steer | w1/pkg/, w1/pkg/existing.py | yes | yes | `tmp/attribution-ab/raw/S1b/new-run1.json` |
| old | 2 | nobody | none | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | no: A steered 0×, expected 1× | no: 0 audits flag w1/pkg/reached.py | `tmp/attribution-ab/raw/S1b/old-run2.json` |
| new | 2 | A ×1 (PostToolUse(Bash)) | w1/pkg/reached.py: owner A, writer, claimants A, steer | w1/pkg/, w1/pkg/existing.py | yes | yes | `tmp/attribution-ab/raw/S1b/new-run2.json` |
| old | 3 | nobody | none | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | no: A steered 0×, expected 1× | no: 0 audits flag w1/pkg/reached.py | `tmp/attribution-ab/raw/S1b/old-run3.json` |
| new | 3 | A ×1 (PostToolUse(Bash)) | w1/pkg/reached.py: owner A, writer, claimants A, steer | w1/pkg/, w1/pkg/existing.py | yes | yes | `tmp/attribution-ab/raw/S1b/new-run3.json` |

## S2a: Subagent X's Write tool writes a violation; the main agent calls a tool before X stops

Constraints: C6, C7. Expected (per the design): Only X is steered, once (at its Write's result, its next call or its SubagentStop); never the main agent A. One audit: writer, claimant A/X.

| Build | Run | Steers (agent ×n, at hooks) | Audits that found the violation | Read outside main | Steers correct | Record correct | Raw |
| --- | --- | --- | --- | --- | --- | --- | --- |
| old | 1 | A/X ×1 (PostToolUse(Write)) | main/pkg/sub.py: owner A, (no column), claimants (no table), steer | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | yes | no: attribution (no column), expected writer; claimants (no table), expected A/X | `tmp/attribution-ab/raw/S2a/old-run1.json` |
| new | 1 | A/X ×1 (PostToolUse(Write)) | main/pkg/sub.py: owner A, writer, claimants A/X, steer | none | yes | yes | `tmp/attribution-ab/raw/S2a/new-run1.json` |
| old | 2 | A/X ×1 (PostToolUse(Write)) | main/pkg/sub.py: owner A, (no column), claimants (no table), steer | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | yes | no: attribution (no column), expected writer; claimants (no table), expected A/X | `tmp/attribution-ab/raw/S2a/old-run2.json` |
| new | 2 | A/X ×1 (PostToolUse(Write)) | main/pkg/sub.py: owner A, writer, claimants A/X, steer | none | yes | yes | `tmp/attribution-ab/raw/S2a/new-run2.json` |
| old | 3 | A/X ×1 (PostToolUse(Write)) | main/pkg/sub.py: owner A, (no column), claimants (no table), steer | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | yes | no: attribution (no column), expected writer; claimants (no table), expected A/X | `tmp/attribution-ab/raw/S2a/old-run3.json` |
| new | 3 | A/X ×1 (PostToolUse(Write)) | main/pkg/sub.py: owner A, writer, claimants A/X, steer | none | yes | yes | `tmp/attribution-ab/raw/S2a/new-run3.json` |

## S2b: Subagent X's shell command writes a violation it does not name; the main agent calls a tool before X stops

Constraints: C6, C9. Expected (per the design): Only X is steered, once (its Bash result, its next call or its SubagentStop); never A. One audit: writer, claimant A/X.

| Build | Run | Steers (agent ×n, at hooks) | Audits that found the violation | Read outside main | Steers correct | Record correct | Raw |
| --- | --- | --- | --- | --- | --- | --- | --- |
| old | 1 | A/X ×1 (PostToolUse(Bash)) | main/pkg/generated.py: owner A, (no column), claimants (no table), steer | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | yes | no: attribution (no column), expected writer; claimants (no table), expected A/X | `tmp/attribution-ab/raw/S2b/old-run1.json` |
| new | 1 | A/X ×1 (PostToolUse(Bash)) | main/pkg/generated.py: owner A, writer, claimants A/X, steer | none | yes | yes | `tmp/attribution-ab/raw/S2b/new-run1.json` |
| old | 2 | A/X ×1 (PostToolUse(Bash)) | main/pkg/generated.py: owner A, (no column), claimants (no table), steer | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | yes | no: attribution (no column), expected writer; claimants (no table), expected A/X | `tmp/attribution-ab/raw/S2b/old-run2.json` |
| new | 2 | A/X ×1 (PostToolUse(Bash)) | main/pkg/generated.py: owner A, writer, claimants A/X, steer | none | yes | yes | `tmp/attribution-ab/raw/S2b/new-run2.json` |
| old | 3 | A/X ×1 (PostToolUse(Bash)) | main/pkg/generated.py: owner A, (no column), claimants (no table), steer | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | yes | no: attribution (no column), expected writer; claimants (no table), expected A/X | `tmp/attribution-ab/raw/S2b/old-run3.json` |
| new | 3 | A/X ×1 (PostToolUse(Bash)) | main/pkg/generated.py: owner A, writer, claimants A/X, steer | none | yes | yes | `tmp/attribution-ab/raw/S2b/new-run3.json` |

## S2c: Subagent X leaves a command running in the background, which writes after its result; A calls a tool; X stops

Constraints: C6, C10 (background task). Expected (per the design): Only X is steered, once (its next call or its SubagentStop); never A. One audit: writer, claimant A/X.

| Build | Run | Steers (agent ×n, at hooks) | Audits that found the violation | Read outside main | Steers correct | Record correct | Raw |
| --- | --- | --- | --- | --- | --- | --- | --- |
| old | 1 | A ×1 (Stop) | main/pkg/background.py: owner A, (no column), claimants (no table), steer | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | no: A steered 1×, expected 0×; A/X steered 0×, expected 1× | no: attribution (no column), expected writer; claimants (no table), expected A/X | `tmp/attribution-ab/raw/S2c/old-run1.json` |
| new | 1 | A/X ×1 (SubagentStop) | main/pkg/background.py: owner A, writer, claimants A/X, steer | none | yes | yes | `tmp/attribution-ab/raw/S2c/new-run1.json` |
| old | 2 | A ×1 (Stop) | main/pkg/background.py: owner A, (no column), claimants (no table), steer | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | no: A steered 1×, expected 0×; A/X steered 0×, expected 1× | no: attribution (no column), expected writer; claimants (no table), expected A/X | `tmp/attribution-ab/raw/S2c/old-run2.json` |
| new | 2 | A/X ×1 (SubagentStop) | main/pkg/background.py: owner A, writer, claimants A/X, steer | none | yes | yes | `tmp/attribution-ab/raw/S2c/new-run2.json` |
| old | 3 | A ×1 (Stop) | main/pkg/background.py: owner A, (no column), claimants (no table), steer | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | no: A steered 1×, expected 0×; A/X steered 0×, expected 1× | no: attribution (no column), expected writer; claimants (no table), expected A/X | `tmp/attribution-ab/raw/S2c/old-run3.json` |
| new | 3 | A/X ×1 (SubagentStop) | main/pkg/background.py: owner A, writer, claimants A/X, steer | none | yes | yes | `tmp/attribution-ab/raw/S2c/new-run3.json` |

## S3: Sessions A and B both run a command in main when a file there is written

Constraints: C12, C13. Expected (per the design): A steered once, B steered once. One audit of main/pkg/both.py: tie, claimants A and B.

| Build | Run | Steers (agent ×n, at hooks) | Audits that found the violation | Read outside main | Steers correct | Record correct | Raw |
| --- | --- | --- | --- | --- | --- | --- | --- |
| old | 1 | A ×1 (PostToolUse(Bash)); B ×1 (PostToolUse(Bash)) | main/pkg/both.py: owner A, (no column), claimants (no table), steer<br>main/pkg/both.py: owner B, (no column), claimants (no table), steer | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | yes | no: 2 audits flag main/pkg/both.py; attribution (no column), (no column), expected tie; claimants (no table) \| (no table), expected A,B; owner A, B, expected - | `tmp/attribution-ab/raw/S3/old-run1.json` |
| new | 1 | A ×1 (PostToolUse(Bash)); B ×1 (PostToolUse(Bash)) | main/pkg/both.py: owner -, tie, claimants A,B, steer | none | yes | yes | `tmp/attribution-ab/raw/S3/new-run1.json` |
| old | 2 | A ×1 (PostToolUse(Bash)); B ×1 (PostToolUse(Bash)) | main/pkg/both.py: owner A, (no column), claimants (no table), steer<br>main/pkg/both.py: owner B, (no column), claimants (no table), steer | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | yes | no: 2 audits flag main/pkg/both.py; attribution (no column), (no column), expected tie; claimants (no table) \| (no table), expected A,B; owner A, B, expected - | `tmp/attribution-ab/raw/S3/old-run2.json` |
| new | 2 | A ×1 (PostToolUse(Bash)); B ×1 (PostToolUse(Bash)) | main/pkg/both.py: owner -, tie, claimants A,B, steer | none | yes | yes | `tmp/attribution-ab/raw/S3/new-run2.json` |
| old | 3 | A ×1 (PostToolUse(Bash)); B ×1 (PostToolUse(Bash)) | main/pkg/both.py: owner A, (no column), claimants (no table), steer<br>main/pkg/both.py: owner B, (no column), claimants (no table), steer | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | yes | no: 2 audits flag main/pkg/both.py; attribution (no column), (no column), expected tie; claimants (no table) \| (no table), expected A,B; owner A, B, expected - | `tmp/attribution-ab/raw/S3/old-run3.json` |
| new | 3 | A ×1 (PostToolUse(Bash)); B ×1 (PostToolUse(Bash)) | main/pkg/both.py: owner -, tie, claimants A,B, steer | none | yes | yes | `tmp/attribution-ab/raw/S3/new-run3.json` |

## S4: Orchestrator O runs `cd ../w1 && …` while its worker W's command runs in w1 and writes

Constraints: C9 (home outranks reach), C11. Expected (per the design): Only W is steered, once. One audit of w1/pkg/worker.py: writer, claimant W.

| Build | Run | Steers (agent ×n, at hooks) | Audits that found the violation | Read outside main | Steers correct | Record correct | Raw |
| --- | --- | --- | --- | --- | --- | --- | --- |
| old | 1 | W ×1 (PostToolUse(Bash)) | w1/pkg/worker.py: owner W, (no column), claimants (no table), steer | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | yes | no: attribution (no column), expected writer; claimants (no table), expected W | `tmp/attribution-ab/raw/S4/old-run1.json` |
| new | 1 | W ×1 (PostToolUse(Bash)) | w1/pkg/worker.py: owner W, writer, claimants W, steer | w1/pkg/, w1/pkg/existing.py | yes | yes | `tmp/attribution-ab/raw/S4/new-run1.json` |
| old | 2 | W ×1 (PostToolUse(Bash)) | w1/pkg/worker.py: owner W, (no column), claimants (no table), steer | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | yes | no: attribution (no column), expected writer; claimants (no table), expected W | `tmp/attribution-ab/raw/S4/old-run2.json` |
| new | 2 | W ×1 (PostToolUse(Bash)) | w1/pkg/worker.py: owner W, writer, claimants W, steer | w1/pkg/, w1/pkg/existing.py | yes | yes | `tmp/attribution-ab/raw/S4/new-run2.json` |
| old | 3 | W ×1 (PostToolUse(Bash)) | w1/pkg/worker.py: owner W, (no column), claimants (no table), steer | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | yes | no: attribution (no column), expected writer; claimants (no table), expected W | `tmp/attribution-ab/raw/S4/old-run3.json` |
| new | 3 | W ×1 (PostToolUse(Bash)) | w1/pkg/worker.py: owner W, writer, claimants W, steer | w1/pkg/, w1/pkg/existing.py | yes | yes | `tmp/attribution-ab/raw/S4/new-run3.json` |

## S5: A person edits main while session A, open there, runs no call

Constraints: C14, C15. Expected (per the design): Nobody is steered. One audit of main/pkg/person.py: unattributed, Log, owned by no session.

| Build | Run | Steers (agent ×n, at hooks) | Audits that found the violation | Read outside main | Steers correct | Record correct | Raw |
| --- | --- | --- | --- | --- | --- | --- | --- |
| old | 1 | nobody | none | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | yes | no: 0 audits flag main/pkg/person.py | `tmp/attribution-ab/raw/S5/old-run1.json` |
| new | 1 | nobody | main/pkg/person.py: owner -, unattributed, claimants -, log (unattributed) | none | yes | yes | `tmp/attribution-ab/raw/S5/new-run1.json` |
| old | 2 | nobody | none | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | yes | no: 0 audits flag main/pkg/person.py | `tmp/attribution-ab/raw/S5/old-run2.json` |
| new | 2 | nobody | main/pkg/person.py: owner -, unattributed, claimants -, log (unattributed) | none | yes | yes | `tmp/attribution-ab/raw/S5/new-run2.json` |
| old | 3 | nobody | none | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | yes | no: 0 audits flag main/pkg/person.py | `tmp/attribution-ab/raw/S5/old-run3.json` |
| new | 3 | nobody | main/pkg/person.py: owner -, unattributed, claimants -, log (unattributed) | none | yes | yes | `tmp/attribution-ab/raw/S5/new-run3.json` |

## S6: Session A's Write tool names a file in main while session B's command runs in main

Constraints: C7 (#1196 class). Expected (per the design): Only A is steered, once. One audit of main/pkg/edited.py: writer, claimant A.

| Build | Run | Steers (agent ×n, at hooks) | Audits that found the violation | Read outside main | Steers correct | Record correct | Raw |
| --- | --- | --- | --- | --- | --- | --- | --- |
| old | 1 | A ×1 (PostToolUse(Write)); B ×1 (PostToolUse(Bash)) | main/pkg/edited.py: owner A, (no column), claimants (no table), steer<br>main/pkg/edited.py: owner B, (no column), claimants (no table), steer | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | no: B steered 1×, expected 0× | no: 2 audits flag main/pkg/edited.py; attribution (no column), (no column), expected writer; claimants (no table) \| (no table), expected A | `tmp/attribution-ab/raw/S6/old-run1.json` |
| new | 1 | A ×1 (PostToolUse(Write)) | main/pkg/edited.py: owner A, writer, claimants A, steer | none | yes | yes | `tmp/attribution-ab/raw/S6/new-run1.json` |
| old | 2 | A ×1 (PostToolUse(Write)); B ×1 (PostToolUse(Bash)) | main/pkg/edited.py: owner A, (no column), claimants (no table), steer<br>main/pkg/edited.py: owner B, (no column), claimants (no table), steer | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | no: B steered 1×, expected 0× | no: 2 audits flag main/pkg/edited.py; attribution (no column), (no column), expected writer; claimants (no table) \| (no table), expected A | `tmp/attribution-ab/raw/S6/old-run2.json` |
| new | 2 | A ×1 (PostToolUse(Write)) | main/pkg/edited.py: owner A, writer, claimants A, steer | none | yes | yes | `tmp/attribution-ab/raw/S6/new-run2.json` |
| old | 3 | A ×1 (PostToolUse(Write)); B ×1 (PostToolUse(Bash)) | main/pkg/edited.py: owner A, (no column), claimants (no table), steer<br>main/pkg/edited.py: owner B, (no column), claimants (no table), steer | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | no: B steered 1×, expected 0× | no: 2 audits flag main/pkg/edited.py; attribution (no column), (no column), expected writer; claimants (no table) \| (no table), expected A | `tmp/attribution-ab/raw/S6/old-run3.json` |
| new | 3 | A ×1 (PostToolUse(Write)) | main/pkg/edited.py: owner A, writer, claimants A, steer | none | yes | yes | `tmp/attribution-ab/raw/S6/new-run3.json` |

## S7: A person edits worktree w2, where no session works, while session A's command runs in main

Constraints: C1. Expected (per the design): Nobody is steered. Nothing recorded for w2; w1, w2 and w3 never listed or read: only main, where A works.

| Build | Run | Steers (agent ×n, at hooks) | Audits that found the violation | Read outside main | Steers correct | Record correct | Raw |
| --- | --- | --- | --- | --- | --- | --- | --- |
| old | 1 | nobody | w2/person.py: owner -, (no column), claimants (no table), log | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | yes | no: 1 audits of w2; read w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | `tmp/attribution-ab/raw/S7/old-run1.json` |
| new | 1 | nobody | none | none | yes | yes | `tmp/attribution-ab/raw/S7/new-run1.json` |
| old | 2 | nobody | w2/person.py: owner -, (no column), claimants (no table), log | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | yes | no: 1 audits of w2; read w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | `tmp/attribution-ab/raw/S7/old-run2.json` |
| new | 2 | nobody | none | none | yes | yes | `tmp/attribution-ab/raw/S7/new-run2.json` |
| old | 3 | nobody | w2/person.py: owner -, (no column), claimants (no table), log | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | yes | no: 1 audits of w2; read w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | `tmp/attribution-ab/raw/S7/old-run3.json` |
| new | 3 | nobody | none | none | yes | yes | `tmp/attribution-ab/raw/S7/new-run3.json` |

## S8: A code generator writes a file for idle session A and registers it with `rerail provenance claim`

Constraints: C10. Expected (per the design): The claim is recorded; A is steered once. One audit of main/pkg/codegen.py: writer, claimant A.

| Build | Run | Steers (agent ×n, at hooks) | Audits that found the violation | Read outside main | Steers correct | Record correct | Raw |
| --- | --- | --- | --- | --- | --- | --- | --- |
| old | 1 | nobody | none | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | no: A steered 0×, expected 1× | no: claim exited 1; 0 audits flag main/pkg/codegen.py | `tmp/attribution-ab/raw/S8/old-run1.json` |
| new | 1 | A ×1 (Stop) | main/pkg/codegen.py: owner A, writer, claimants A, steer | none | yes | yes | `tmp/attribution-ab/raw/S8/new-run1.json` |
| old | 2 | nobody | none | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | no: A steered 0×, expected 1× | no: claim exited 1; 0 audits flag main/pkg/codegen.py | `tmp/attribution-ab/raw/S8/old-run2.json` |
| new | 2 | A ×1 (Stop) | main/pkg/codegen.py: owner A, writer, claimants A, steer | none | yes | yes | `tmp/attribution-ab/raw/S8/new-run2.json` |
| old | 3 | nobody | none | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | no: A steered 0×, expected 1× | no: claim exited 1; 0 audits flag main/pkg/codegen.py | `tmp/attribution-ab/raw/S8/old-run3.json` |
| new | 3 | A ×1 (Stop) | main/pkg/codegen.py: owner A, writer, claimants A, steer | none | yes | yes | `tmp/attribution-ab/raw/S8/new-run3.json` |

- old run 1: claimExit: 1; claimOutput: "rerail: Unknown command: provenance"
- new run 1: claimExit: 0; claimOutput: "Recorded 1 file."
- old run 2: claimExit: 1; claimOutput: "rerail: Unknown command: provenance"
- new run 2: claimExit: 0; claimOutput: "Recorded 1 file."
- old run 3: claimExit: 1; claimOutput: "rerail: Unknown command: provenance"
- new run 3: claimExit: 0; claimOutput: "Recorded 1 file."

## S9: Session P's shell starts a child session C (lineage through CLAUDE_ENV_FILE)

Constraints: Lineage (Agents and provenance). Expected (per the design): P's SessionStart writes `export RERAIL_SESSION_ID=<P>` to CLAUDE_ENV_FILE; C's session row records it was dispatched by P.

| Build | Run | Steers (agent ×n, at hooks) | Audits that found the violation | Read outside main | Steers correct | Record correct | Raw |
| --- | --- | --- | --- | --- | --- | --- | --- |
| old | 1 | nobody | none | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | n/a | no: P's env file does not carry its id; C dispatched by (no column) | `tmp/attribution-ab/raw/S9/old-run1.json` |
| new | 1 | nobody | none | w1/pkg/, w1/pkg/existing.py | n/a | yes | `tmp/attribution-ab/raw/S9/new-run1.json` |
| old | 2 | nobody | none | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | n/a | no: P's env file does not carry its id; C dispatched by (no column) | `tmp/attribution-ab/raw/S9/old-run2.json` |
| new | 2 | nobody | none | w1/pkg/, w1/pkg/existing.py | n/a | yes | `tmp/attribution-ab/raw/S9/new-run2.json` |
| old | 3 | nobody | none | w1/pkg/, w1/pkg/existing.py, w2/pkg/, w2/pkg/existing.py, w3/pkg/, w3/pkg/existing.py | n/a | no: P's env file does not carry its id; C dispatched by (no column) | `tmp/attribution-ab/raw/S9/old-run3.json` |
| new | 3 | nobody | none | w1/pkg/, w1/pkg/existing.py | n/a | yes | `tmp/attribution-ab/raw/S9/new-run3.json` |

- old run 1: envFileWritten: false; dispatchedByOfC: "(no column)"
- new run 1: envFileWritten: true; dispatchedByOfC: "P"
- old run 2: envFileWritten: false; dispatchedByOfC: "(no column)"
- new run 2: envFileWritten: true; dispatchedByOfC: "P"
- old run 3: envFileWritten: false; dispatchedByOfC: "(no column)"
- new run 3: envFileWritten: true; dispatchedByOfC: "P"

