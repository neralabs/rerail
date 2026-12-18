# 0771. A pack's `.rerail` rules are described at once, on the pool, and kept

Numbered 0724 where it was written.

Status: built. Builds on 0720 (the catalog reads a `.rerail` rule through `describeRr`), 0246 (images in the engine
build's store), 0275 (a rule file's program, rederived until a key hits) and 0100 (one pool).

## Intro

The catalog reads every rule file of a pack with one `describeRr` call, in a child process with a 30 s deadline
(`describeBudgets`; 60 s since (7), 5 minutes since (8)); the daemon answers nothing while it waits, and a pack not
read by then is left out. The shipped packs are moving to `.rerail` translations (977 files). On a 4-core machine,
with no image kept (a fresh temporary directory), most packs took longer than that: javascript's 121 files 51 to 95 s,
python's 538 files 237 to 456 s, node's 37 files 18 to 31 s. One report had javascript's describe end in a `SIGSEGV`
after 159 s on a loaded machine.

Where the time went: `describe` read the files one after another, and `rr::read_file` derived each file's include graph
by a run of `bootstrap.rerail` of its own (phase 0), about 0.4 s a file, each run writing a store of its own. With the
graphs kept as images (a second process), python still took 14 s: each file read, lowered and typed one after another
on the calling thread, 12 s of CPU. Each file was also read and typed through `check_rr`, then read again.

## Decision

1. **One phase-0 run for all the files.** `describe` asks `phase0::graphs` for every file's graph first, as
   `settings::program_texts` does for a run, so each file's read finds its graph kept. Where that run fails, each
   file's graph is derived alone, as its read would have.
2. **Each file read and typed once.** `checked` reads the file (`rr::read_file`) and types the program it read
   (`tools::types_checked`, the step `check_rr` takes after its reader), and the description is made from that program.
3. **The files described as jobs on the one pool** (`threads::scope`), as many at once as the child has threads (half
   the cores, `rrBudgets`; every core since (7)), each job in the caller's run context. A job that a wait inside phase
   0 runs on its thread would be read with phase 0's builtin reader: it is left, and described on the calling thread
   after the others.
4. **A description is kept as an image** (`rr::images::Descriptions`) in the engine build's image store, which the
   describe child opens without a project's store. Its key is the engine's build, its switches (`reuse::switches`), the
   path asked for, the file's include graph (`Graph::digest`: every module's path and digest, the file's own among
   them, and the includes) and the phase programs the graph reaches with their digests. The key holds everything the
   description reads, so an image is never replaced: an edit to the file or to anything it includes is another key,
   and the image under the old one is collected when its lease ends. A file is kept only when it describes (`ok`) and
   its graph still held after it was read (the graph phase 0 keeps is the one the key was made of), so a file edited
   during the describe is not kept under the key of what it was. It is never exported to a bundle: its key names the
   absolute path.
5. **A wait on a pool thread measures its stack on Linux too** (`exec::stack_low`, by `pthread_getattr_np`). A wait
   runs another job on its frames only with 4 MB of stack left. Linux had no measure, so every wait helped, and each
   job it ran could wait and help in turn, without bound.
6. **A describe's images are one run's waves** (`describe` holds `write_back::run_waves` for the call). Outside a run
   each kept image (a file's graph, a module, a description) was a wave of its own, one transaction each: a cold
   Python describe committed 1,077 of them, which grew the image store's WAL to 25 MB, and the store's last handle
   checkpointed it twice, once as phase 0's graphs closed it and once at the end: 2.9 s and 3.4 s of a 13.9 s
   describe on 2 cores, on the calling thread, with the pool idle. Its writes to the image store were 24,778 calls,
   52 MB. In one run's waves the same images take a few transactions, 1,871 write calls and 4.9 MB, each checkpoint a
   few milliseconds, and the describe takes 7.6 s (one core: 14.6 s, from 20.8 s). With each write to the store made
   0.5 ms slower (an `LD_PRELOAD` delay, standing for a slower file system), the cold describe took 20.0 s before and
   8.6 s after. The same 1,077 images are kept under the same keys: a second process reads every description (0.13 s).
7. **A describe takes every core, and 60 s** (`describeBudgets`, amended after (6)). Its child took half the cores and
   30 s, as a run's budgets are made. A describe is a burst the daemon waits for, once per pack version and engine
   build on a machine (warm, any shipped pack reads in under 0.2 s), not a run beside the person's work: every core
   (`engineCores`: `availableParallelism`, a CPU quota counted rounded up) by default, `RERAIL_RR_THREADS` still
   replacing it. On a 4-core Linux machine with nothing beside it, Python's cold describe took 7.7 s on 2 threads and
   5.0 s on 4 (its files' descriptions 17.0 thread-seconds on 4, against 13.9 on 2). Three cold describes beside each
   other took about 13 s each on 2 threads
   or 4 alike: on a busy machine the threads help little, and the deadline is what keeps the pack. CI's Windows runners
   read it two to three times slower than Linux, and runners vary: one whole run's unrelated test files took about 1.5
   times as long as the run before it (an audit CLI file 21 to 33 s, a feedback CLI file 5.7 to 8.2 s, the Python pack's
   first check 102 to 147 s), and on that run a test file reading the Python pack's catalog left the pack out (no
   commit between the two runs changed what a describe does: with the deadline at 5 s on Linux, the same two tests
   fail and the file's 111 others pass). A pack left out loses every rule in it until the next load, which is worse
   than one slow first load, so the deadline is 60 s (`RERAIL_RR_DESCRIBE_DEADLINE_MS` replaces it), not a test-only
   override that would hide the same loss from a person on a slow machine.

   While a cold describe runs, the daemon's event loop waits for it: at the daemon's start (`reportStart` loads the
   catalog) and at the first load after a pack is added, removed or updated, or the active core changes. Its
   sessions' hooks, the CLI commands that ask the daemon and the dashboard's requests wait with it. A hook stops waiting
   for a daemon too busy to answer after 30 s, and a daemon that stops reading costs only the hooks that start in its
   first 12 s their wait (`in-session-surfaces.md`): a 60 s hold costs those hooks their wait, not the session. A
   `rerail scan` or other CLI command that loads the catalog in its own process waits for its own read the same way.
8. **The deadline is 5 minutes** (`DESCRIBE_DEADLINE_MS`, amended after 0.3.0). The 0.3.0 engine reads and types each
   file about 4.3 times as slowly as 0.2.7's, whichever pack version it reads (Measured, 0.3.0), so Python's cold read
   went past 60 s on small machines: 57 s on the one thread a 1.5-CPU container gets (an EPYC 9R45), 71.5 s on one
   thread of an EPYC 9R14, and `rerail packs add python` failed at the deadline. A read stopped at its deadline keeps
   nothing (the waves of (6) are sealed only at the end): the same home read again starts cold, so a machine slower
   than the deadline never reads the pack. 0.3.0's CI had already raised it to 180 s on Linux and 300 s on Windows, the
   test-only override (7) argues against; both are gone, and the product's deadline is the Windows one. The daemon no
   longer waits on its thread for a describe (`readRuleFilesInBackground`, `rr-rule-reads.ts`). A longer deadline
   holds what waits for that read: a command, a session building its own rules (the native session client's operation
   budget is the deadline and two minutes more), an install holding the packs lock (another process waits for its npm
   calls and two such reads), and one of the daemon's `READS_AT_ONCE` slots, a stop there tried again twice
   (`DEADLINE_RETRY_PAUSES_MS`) before it is kept.

   The way to a faster cold read is still the one under Consequences: each file's read lowers the library it reaches
   again (`lower_files_dropping`, one module of all its statements), which decision 0639 would link from module
   images instead.

## Measured

A 4-core, 11 GB Linux machine, the child on 2 threads as the product gives it, other work beside it (load 2.3 to 3.9
on 4 cores). Cold: a fresh temporary directory. Warm: the same directory again, a second process. Times are a whole
`describeRerailPolicies` call, child start included.

| pack | files | cold before | cold after | warm after |
|---|---:|---:|---:|---:|
| blade | 10 | 8.1 s | 0.7 s | 0.06 s |
| complexity | 8 | 7.9 s | 1.2 s | 0.06 s |
| next | 21 | 15.2 s | 1.6 s | 0.06 s |
| node | 37 | 31.2 s | 2.1 s | 0.07 s |
| php | 15 | 11.3 s | 1.8 s | 0.07 s |
| javascript | 121 | 94.7 s | 4.3 s | 0.08 s |
| react | 51 | 53.8 s | 3.3 s | 0.06 s |
| rerail | 44 | 39.0 s | 2.3 s | 0.06 s |
| rust | 33 | 29.2 s | 1.8 s | 0.06 s |
| sql | 21 | 22.0 s | 1.3 s | 0.06 s |
| typescript | 65 | 51.2 s | 2.7 s | 0.07 s |
| vue | 23 | 18.9 s | 2.2 s | 0.06 s |
| django | 27 | 24.9 s | 2.4 s | 0.07 s |
| python | 538 | 455.9 s | 21.1 s | 0.20 s |

**0.3.0.** Cold reads of the Python pack's 541 rules with a fresh `RERAIL_HOME`, each the describe child's wall time
(in `rerail packs add python@<pack>`, or the child run alone for a core and pack the command does not pair), two runs
each (they agreed within 2%). A 1.5-CPU container (AMD EPYC 9R45, 1 thread, `availableParallelism`) and a 3.5-CPU one
(EPYC 9R14, 3 threads), nothing beside either (load under 1.5):

| core | python pack | 1.5 CPUs | 3.5 CPUs |
|---|---|---:|---:|
| 0.2.7 | 0.2.3 | 13.0 to 13.4 s | 5.9 s |
| 0.2.7 | 0.3.0 | 12.1 to 12.3 s | |
| 0.3.0 | 0.2.3 | 54.9 s | |
| 0.3.0 | 0.3.0 | 56.3 to 57.0 s | 25.6 to 26.0 s |
| 0.3.1 | 0.3.0 | 56.5 to 56.8 s | |
| 0.3.2-canary.10 | 0.3.0 | 56.3 to 57.0 s | |
| 0.3.2-canary.18 | 0.3.0 | 57.2 to 57.3 s | |
| 0.3.2-canary.18 | 0.3.2 | 56.9 to 57.0 s | 25.9 to 26.0 s |

The core sets the time, not the pack: every 0.3 core takes 54 to 55 s of CPU on either pack on the 9R45, 0.2.7 12 s.
The 9R14 is slower a thread: canary.18 took 71.3 to 71.7 s there on 1 thread (`RERAIL_RR_THREADS=1`), and 22.1 s on
4. On 2 threads in the 1.5-CPU container the read took 37.7 to 37.9 s. A profile of the 0.3 read (macOS, 1 thread)
spends 65% of it in `rr::read_file`, lowering each file with the library it reaches (`lower_module_seeded_written`
35%, `link_library_versions` and the tail 23%), and 30% in `tools::types_checked`; each step is 3 to 8 times its
0.2.7 counterpart, with no one step to take back.

Python's 21 s cold is its phase-0 run (6.3 s) and 12.5 s of CPU to read and type its files (read 6.5 s, combine 5.5 s,
the rest under 0.6 s) on 2 threads, which the other work left about one core for: with its graphs kept, the files alone
took 9.0 to 9.7 s on 2 threads in other runs, and 4.8 s on 4. Every description is byte-identical before and after: the
1,014 rows of the 13 packs and django, cold and warm, compared file by file.

## Consequences

- The catalog's read of a pack after a daemon restart reads images: under 0.2 s for any shipped pack.
- Python's cold read had the 30 s deadline, with less room on a loaded machine than the other packs; it is bound by
  what each file's read and type check is (each lowers the file with the library it reaches), not by how the files are
  read. Before (6), CI's Windows runners (4 cores, other test files' children beside it) went past the deadline in two
  of three runs: a test file that reads the Python pack's catalog first (bandit-config.test.ts) took 34 to 39 s, against
  10.5 s on Linux, and a pack read that way loaded 317 of its 538 rules. Each of the 1,077 commits and both 25 MB
  checkpoints went through the Windows file system; with (6) they are 2 commits and two small checkpoints. After (6)
  the same file took 31 s on Windows, and a slower runner still went past 30 s, hence (7).
- The figures above, and those of (6) and (7), were taken with `RERAIL_TAPE_CACHE=off`, which is how the product reads
  rule files: the runner's child runs with the tape cache off unless `RERAIL_RR_STORE=checkout` asks for the
  checkout's store (`rr-child-process.ts`, `childEnvironment`; decision 0727), and a describe's child is made as a
  run's is. They are the product's numbers, and CI's tests read packs the same way. The engine's own default, which
  only a process calling the engine in-process without that variable gets, is the cache on, and there a cold read
  waits more than it works. On a 4-core Linux machine at load 3, 4 threads, Python cold in-process: 9.2 to 11.0 s with
  the cache on against 5.2 to 5.9 s with it off, for 16.3 s user and 1.4 to 1.5 s system CPU against 14.2 to 14.5 s
  and 0.9 s; on the engine's default threads `rr::read_file` took 31.5 thread-seconds on, against 9.3 off. Holding one
  `corpus::ObservedBatch` for the whole describe, as `tools::run_policies` holds one, changed nothing there: the same
  descriptions byte for byte (all 17 packs, cold and warm) and the same time (three alternating pairs with the cache
  on: 15.8, 10.5 and 12.7 s before, 16.1, 12.9 and 29.5 s after, user CPU 16.0 to 16.3 s throughout), so it was not
  kept. A run with the checkout's store (`RERAIL_RR_STORE=checkout`) would meet that wait in its reads of rule files:
  the program kept by its file and digest (decision 0275: `kept_program`, then `combined::record` behind the store's
  writer) is the place to look, since with the cache off it has no store to read or write.
- The way to a faster cold read on the product's path is the type check, not the reads around it. Measured on 2
  threads, cold, tape cache off, per call over Python's 538 files: `rr::read_file` 8.1 thread-seconds,
  `tools::types_checked` 7.4, of which `combine_read_program` on the one program is 7.0 (`front::prune` 0.13,
  `lower::domains` 0.28); the rest of a
  description is under 0.3. For one program, combining clones it and runs the whole-program steps a run takes after
  combining (`requests_file_local`, `same_relations`, `answers_where_documents_are` with its `demanded` replay,
  `extensible_stated`), each over the file's program with every library rule it reaches. Typing the files of one pack
  against that work once, or showing that the type check's verdict does not depend on those steps, would take about
  half of a cold read's CPU; either changes what `check-rr` and a describe refuse, so it needs its own proof.
- The `SIGSEGV` was not reproduced: five cold javascript describes beside each other at load 5 to 7, from the bundled
  child and from source. A pool thread of one cold javascript describe was seen 5 MB deep into its 16 MB stack (most
  runs: under 100 KB), with nothing on Linux to stop a wait's nested helps, which (5) bounds. After (1), the describe
  makes one phase-0 run, not one a file.
