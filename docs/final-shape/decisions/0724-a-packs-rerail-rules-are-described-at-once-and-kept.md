# 0724. A pack's `.rerail` rules are described at once, on the pool, and kept

Status: built. Builds on 0720 (the catalog reads a `.rerail` rule through `describeRr`), 0246 (images in the engine
build's store), 0275 (a rule file's program, rederived until a key hits) and 0100 (one pool).

## Intro

The catalog reads every rule file of a pack with one `describeRr` call, in a child process with a 30 s deadline
(`describeBudgets`); the daemon answers nothing while it waits, and a pack not read by then is left out. The shipped
packs are moving to `.rerail` translations (977 files). On a 4-core machine, with no image kept (a fresh temporary
directory), most packs took longer than that: javascript's 121 files 51 to 95 s, python's 538 files 237 to 456 s,
node's 37 files 18 to 31 s. One report had javascript's describe end in a `SIGSEGV` after 159 s on a loaded machine.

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
   the cores, `rrBudgets`), each job in the caller's run context. A job that a wait inside phase 0 runs on its thread
   would be read with phase 0's builtin reader: it is left, and described on the calling thread after the others.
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

Python's 21 s cold is its phase-0 run (6.3 s) and 12.5 s of CPU to read and type its files (read 6.5 s, combine 5.5 s,
the rest under 0.6 s) on 2 threads, which the other work left about one core for: with its graphs kept, the files alone
took 9.0 to 9.7 s on 2 threads in other runs, and 4.8 s on 4. Every description is byte-identical before and after: the
1,014 rows of the 13 packs and django, cold and warm, compared file by file.

## Consequences

- The catalog's read of a pack after a daemon restart reads images: under 0.2 s for any shipped pack.
- Python's cold read keeps the 30 s deadline, with less room on a loaded machine than the other packs; it is bound by
  what each file's read and type check is (each lowers the file with the library it reaches), not by how the files are
  read.
- The `SIGSEGV` was not reproduced: five cold javascript describes beside each other at load 5 to 7, from the bundled
  child and from source. A pool thread of one cold javascript describe was seen 5 MB deep into its 16 MB stack (most
  runs: under 100 KB), with nothing on Linux to stop a wait's nested helps, which (5) bounds. After (1), the describe
  makes one phase-0 run, not one a file.
