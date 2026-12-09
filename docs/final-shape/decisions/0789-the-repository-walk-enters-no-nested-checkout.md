# 0789. The repository walk enters no nested checkout

Status: built. Builds on 0710 (a language's project files read over the same walk) and 0728 (a session's check
after an edit repeats no work its unchanged inputs gave).

## Intro

A `.rerail` run's repository inputs (`facts/repository.rs`) list the checkout's files from a directory walk of their
own: `file(path)` rows, which import resolution tests candidate paths against, `package`, `package_field`,
`package_for` and `package_export` from each `package.json`, and a language's project files (ECMAScript's
`tsconfig.json`). The walk skipped only the host's ignored directories (`git_workspace::ignored_directories`), so it
entered every folder holding a repository of its own. Claude Code puts each subagent's worktree inside the main
checkout (`.claude/worktrees/agent-<id>`), so the main checkout's rows held every worktree's files too.

These relations are settings: a per-file memo entry that reads one is keyed by every row of it (0728, item 7). A
worktree added or removed changed the rows, so the main checkout's next check evaluated every file again. On a
person's TypeScript repository (1,572 documents, the typescript pack's 23 default rules) that was 57.7 s against
0.95 s unchanged, after every subagent's start and end; a session shared by the checkout and its worktrees paid it on
every switch between them, since the memo keeps one entry per file and program.

## Decision

1. **A folder below the root that holds a `.git` entry is not entered** (`repository::tree`): a linked worktree's
   `.git` file, a clone's or submodule checkout's `.git` folder. The root's own `.git` does not stop the walk. The
   folder's listing, which the walk reads anyway, says so: no extra file system call.
2. **Everything else the walk listed stays**, files Git ignores among them: an import may name a generated file
   Git ignores (a Prisma client, a build's types), and taking the list from Git would make it unresolved.

The corpus a run evaluates already left nested repositories out in a Git work tree (Git's listing gives a gitlink
or an untracked repository as one entry, `GitWorkspace::worktree_files`), as the server graphs do
(`module_graph::skips`). The facts now agree with them. No pack fixture or conformance tree holds a nested `.git`
entry (Git cannot track one), so their findings cannot change.

Rejected: taking the walk's file list from Git as the corpus listing does (`corpus_paths`, `git_files`): it would
also drop files Git ignores, so imports of generated files would stop resolving and findings would change, and it
needs a Git status where the walk needs none; skipping only `.claude/worktrees` (one agent's layout; other agents,
people's clones and submodules nest the same way).

An import from the checkout into a nested checkout's files (a submodule's sources by relative path) no longer
resolves through `file` rows; those files were already no documents of the run, as Git's listing leaves them out.

## Checked

- `facts::repository::tests::the_tree_skips_nested_checkouts`: a worktree's `.git` file and a clone's `.git` folder
  below the root leave the rows as they were; the root's `.git` does not stop the walk.
- `logic::plan::corpus::tests::a_worktree_added_inside_the_checkout_leaves_a_sessions_memo_whole`: a session over a
  committed checkout with a rule reading `file`; after `git worktree add .claude/worktrees/agent-1` the next run reads
  all three files from the memo, with the same findings (before: none from the memo).
- The TypeScript repository (a clone, 1,593 files), the typescript pack's 23 default rules, one native session, 2
  threads, tape cache off, on a Mac under a load average of 35 to 55 (so absolute times are high and noisy): cold,
  unchanged, then `git worktree add .claude/worktrees/agent-…` before the next run, then unchanged again.

  | Engine | Cold | Unchanged | After the worktree is added | Unchanged again |
  |---|---|---|---|---|
  | 0.2.4 | 263.8 s | 53.7 s | 102.5 s | 10.5 s |
  | this branch, with this change | 130.0 s | 14.8 s | 12.8 s | 14.7 s |

  With the change the run after the worktree is added costs what an unchanged run does. Every run's 127 findings
  are byte for byte the same, across both engines and all four steps.
