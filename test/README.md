# test

Unit tests, run by `npm test` (vitest over this directory). See [`docs/testing.md`](../docs/testing.md) for how to
choose the right test layer and keep tests deterministic and concise. They mirror the layers of [`src/`](../src/README.md):
`test/engine/` tests `src/engine/`, `test/hosts/<harness>/` tests `src/hosts/<harness>/`, and so on. A test under
`test/<layer>/` may import its own layer's modules; anything else in `src/` it reaches through that layer's `index.ts`
(`npm run check:boundaries`).

- `support/`: shared test helpers (oracle paths, hook events, a native test daemon, the per-file Rerail home, and
  Merge Assist's stand-ins in `merge-assist/`: `git.ts`, repositories with a fixed identity and none of the machine's
  Git configuration, `workspace.ts`, real repositories and a database with a fake `gh`, and `status.ts`, sample
  statuses and a recording service), in `support/processes/` processes racing for one lock, and in
  `support/environment/experiments.ts` `withExperiments`, which turns experimental features on for a test file (every one
  starts off), and in `support/engine/power-cut.ts` the database as a power cut leaves it, its log cut at an earlier
  commit, and in `support/processes/run-program.ts` `runProgram`, which starts a program for a case's set-up (the Git
  that makes its repository) and, when the program fails, throws an error with its command, exit status in decimal
  and hex, signal, time and first lines of output, where `execFileSync` with `stdio: "ignore"` says only `Command
  failed`. A layer's own helpers live in
  `test/<layer>/support/` (`runtime/merge-assist/support/` holds the files and session runtime the conflict tests
  share); a helper a second layer needs moves here.
- `scripts/`: tests of the repository scripts under `scripts/`; `ensure-sqlite.test.mjs` runs under `node --test`
  (`npm run test:scripts`), as does `docs/transducer-design.test.mjs`, which checks `docs/transducer-design.md`.
- `ui/`: the dashboard page's modules that need no DOM (`ui/`): view models, routes, polling and scoped writes;
  `ui/support/merge-conflicts.ts` builds the conflicts the Merge Assist ones read. The pages themselves are driven in a
  browser by the specs in [`e2e/`](../e2e/README.md).
- `fixtures/`: test data.

Tests that need a built package and real hosts are in [`integration/`](../integration/README.md).

Each vitest run, here and in `integration/`, points the temp folder (`TMPDIR`, `TEMP`, `TMP`) at a folder of its own,
`rv-<pid>-*`, and removes it when the run ends
([`support/temporary/run-folder.ts`](support/temporary/run-folder.ts)). So a folder a test leaves goes when the run
ends; a test still removes what a later test in the same run could see, and what it makes outside `tmpdir()`. A run
killed before its end leaves the folder, and a later run removes it once that run has ended. The folder's `.owner`
file says where its pid means something (the host and, on Linux, the pid namespace), and the run touches it every
minute. So a run from the same place goes once its pid has ended, one from another container or host that shares the
temp folder once it has stopped touching the file for ten minutes, and any run a day after it stopped. The owner file
also names the folder vitest copies the run's modules into when its module cache is off or cannot be made: vitest
makes that folder in the temp folder before the run folder exists, and it goes with the run folder, unless the run
was killed after its teardown removed the run folder, while vitest closed.

On Linux and macOS setup measures the resolved temp path, or the given path if it cannot resolve it. The run folder
goes in `/tmp`, or in the folder `RERAIL_TEST_SHORT_TEMP` names, when that path leaves no room for the deepest socket
a test binds. That socket ends 54 bytes below the run folder, the run folder adds up to 18 bytes with its separator, and a socket
path holds at most 107 bytes on Linux and 103 on macOS. macOS's per-user temp folder never leaves the room. On Linux a
resolved temp path of 35 bytes or fewer always does, since a pid has at most 7 digits. A longer one fits while its
bytes and the pid's digits come to 42 or fewer. `/tmp` can be
another filesystem than the temp folder (tmpfs on many Linux hosts), and a test that depends on the order a folder
lists its files in can pass in one and fail in the other. Such a run still removes, by the same rules, the folders of
ended runs it finds in the temp folder. When that folder refuses the run folder (a read-only `/tmp`
in a sandbox), the run says so on stderr and goes on without one: its tests make their folders in the temp folder, as
before there was a run folder.
