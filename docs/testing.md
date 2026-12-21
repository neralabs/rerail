# Writing and reviewing tests

How to design, place, and evaluate tests in Rerail. Authors and coding agents follow this guide when writing tests;
human reviewers use it as the full reference alongside the self-contained summary the automated reviewer enforces in
[REVIEW.md](../REVIEW.md#scope-helper-reuse-and-test-restraint).

The goal is simple: **prove the behaviour once, at the lowest layer that exercises it, fast and deterministically.**

## 1. Choose the lowest layer that proves the behaviour

| Suite | What belongs here | Keep out |
| --- | --- | --- |
| `test/` (Vitest unit/component) | Pure logic, branching, parsing, validation, state transitions, error paths, timer/retry logic with fakes, loopback/in-process layer tests (`test/daemon/`, `test/api/`), fixture-setup subprocesses (`git` via `runProgram`), and process-boundary tests such as lock races ([test/README.md](../test/README.md)). | Booting a full daemon, spawning `dist/` CLI binaries, or making external network calls when a direct module call proves the same logic. |
| `native/` (Rust unit tests) | Everything the native engine parses, resolves, plans, or reports ([REVIEW.md](../REVIEW.md#what-blocks-a-merge-here)). | Duplicating Rust-level parser/engine edge cases in slow TypeScript process tests. |
| `integration/` (built `dist/` & real hosts) | Focused smoke and end-to-end checks where real process startup, IPC, OS pipes, or a real host binary actually needs verification ([integration/README.md](../integration/README.md)). | Permutations and error branches already covered (or coverable) by fast unit tests in `test/`. |
| `e2e/` (Playwright) | Dashboard browser behaviour against seeded scenarios ([e2e/README.md](../e2e/README.md)). Pick the smallest existing scenario before adding a new one. | Pure view-model, routing, or formatting logic that belongs in `test/ui/`. |
| `journeys/` (release candidates) | Installed-package release flows ([journeys/README.md](../journeys/README.md)). | Ordinary PR unit or regression checks. |

Also note: rule and pack checks live in `conformance/`, `.rerail` inline `.test` blocks, and `fixtures/`; repository
scripts and structure gates are tested in `test/scripts/` (`node --test` / `python3`) and `test/structure/`.

Start in `test/` (or `native/`). Move up to `integration/` or `e2e/` only for the thin seam that the lower layer cannot
exercise, keeping that layer to a small number of focused cases (typically 1–2 per bug fix, or one per distinct
real-process, host, or UI seam).

## 2. Prefer deterministic fakes over real-clock polling

- For periodic timers, debounces, retries, backoff, or log-once guards, use deterministic fake timers
  (`vi.useFakeTimers` / `vi.advanceTimersByTimeAsync`) with an injected callback or spy.
- Fake timers do not drive child processes, native Rust threads, `better-sqlite3` lock waits, real sockets, or
  `fs.watch`. When a test crosses those seams, scope `toFake` (for example `{ toFake: ["Date"] }` or
  `{ toFake: ["setInterval", "clearInterval"] }`) or unit-test the timer logic separately from the I/O seam.
- Reserve `vi.waitFor` for event- or I/O-driven async boundaries (process exit, IPC/socket readiness, file-watcher or
  background-worker completion). Do not use `vi.waitFor` to wait through multiple real timer intervals or arbitrary
  fixed delays (`delay(ms)` / `setTimeout`) to prove "nothing else happened" (`Promise.race` failure-timeout bounds are
  fine).

### Known flakes: one retry, until the fix

A test that fails now and then on a busy runner is a bug to fix, not to retry. Until it is fixed, CI may run it again
once, and nothing else may:

- Only a test an open issue names gets a retry, one at most, scoped to that test: `{ retry: 1 }` on the vitest case
  (never in a config), or its `test(=<path>)` in the `retries = 1` override of
  [`.config/nextest.toml`](../.config/nextest.toml) for Rust. CI's Rust legs run libtest, not nextest, and retry the
  same names (`scripts/check/ci/native-test-legs.mjs`).
- Each retry's comment names the issue, and the fix's pull request once there is one.
- The pull request that fixes the flake removes its retry.

## 3. Keep tests minimal, readable, and grounded in contracts

- **Collapse uniform permutations into a table.** When testing several input/output variants that share the same setup
  and assertion shape, use one table-driven test (`it.each` / `test.each`), or a single `for` loop inside one test when
  sharing expensive DB/git setup. Keep distinct setup or failure paths as separate cases rather than forcing
  conditional-heavy `it.each` callbacks.
- **Reuse existing helpers.** Check `test/support/` and `test/<layer>/support/` before writing a new fake, fixture
  builder, or harness. Keep test scaffolding proportional to the failure mode and risk: complex crash, lock-race, or
  OS-seam reproductions (such as `test/support/engine/power-cut.ts`) are justified when simpler tests cannot trigger the
  bug — document their assumptions and limits in a file header ([REVIEW.md](../REVIEW.md#docs-comments-and-prose)).
- **Assert the contract and deterministic resource costs, not arbitrary internals.** Test what callers and users
  observe. Deterministic resource-cost guards (SQL statement counts, filesystem `opendir`/`lstat` counts, Git/subprocess
  spawn counts) are preferred over load-sensitive wall-clock timing ratios. Avoid arbitrary structural ceilings (such as
  schema-node counts), reimplementations of third-party validator internals inside tests, or internal call-count
  assertions where an observable outcome already proves the behaviour.
- **Do not test ad-hoc test fakes.** If a fake written for a single feature or fix grows large enough to need its own
  test suite or complex simulation unrelated to the issue, simplify the fake or test the real seam directly. Shared
  repository test infrastructure under `test/support/` and `journeys/support/` is exempt and should be tested.
- **Performance guards.** Keep regression guards bounded and deterministic (measuring work counts rather than
  load-sensitive wall-clock ratios), accounting for Windows CI I/O being 2–6× slower than Linux.

### Exemplars on `main`

- **Table-driven unit test:** `test/engine/command-line.test.ts` (compact `it.each` tables covering POSIX and PowerShell
  escaping).
- **Scoped fake timers + injected seam:** `test/engine/native/engine-call-deadline.test.ts` and
  `test/api/change-feed.test.ts` (scoped `toFake` + injected callback, zero real-clock waits).
- **Thin OS-seam integration test:** `integration/daemon/held-ask-probed.test.ts` (one focused case booting the built
  daemon strictly for Linux TCP keepalive behaviour no lower layer can exercise).

## 4. Repository invariants and hard gates

Mandatory repository gates take precedence over minimalism:

- **Hard gates ([CONTRIBUTING.md](../CONTRIBUTING.md#before-you-open-a-pull-request)):** 100% statement/branch/function/line
  coverage in `src/engine/catalog/lint-config/` and `src/cli/packs-calibrate.ts`, Rust tests for engine behaviour, and
  end-to-end runs for changed skills/slash commands.
- **Unit-test invariants ([test/README.md](../test/README.md)):** remove folders through `removeFolder`
  (`test/support/platform/remove-folder.ts`), respect layer imports (`npm run check:boundaries`), and respect temp-dir
  socket path length limits.
- **Windows testing ([docs/windows.md](windows.md#where-windows-is-tested)):** inject platform parameters for Windows
  branch-revert tests and use `stubUserHome` rather than `vi.stubEnv("HOME")`.

## 5. Answering review findings without test bloat

- Close real coverage gaps in the same pull request — never defer missing tests to a follow-up pull request.
- Answer a coverage finding with the smallest test at the right layer (often adding a row to an existing `it.each` table
  or a short unit assertion).
- Do not build large test harnesses or 50+ line cases solely to silence a minor nit or redundant request: decline a nit
  or an already-covered test `follow-up` in one line citing the existing test that already proves the behaviour (and
  ask for a re-review when needed so the automated reviewer marks it `moot`).

## 6. Checklist for reviewers

When evaluating a pull request's tests:

1. **Fails without the fix:** Does at least one test fail on `base` and pass at `head` for the behaviour changed?
2. **Right layer:** Could an unnecessary daemon boot, `dist/` CLI spawn, or external network test be a fast unit test
   instead, or does an integration file duplicate unit-level permutations?
3. **Deterministic:** Does any unit test poll multiple real timer ticks or use blind `delay(ms)` sleeps where scoped
   fake timers or callbacks would work?
4. **Minimal and contract-focused:** Are uniform permutations collapsed into `it.each` (or a shared-setup loop), and are
   there any synthetic structural ceilings, tests of ad-hoc fakes, or disproportionate nit-driven harnesses (leaving
   deterministic resource-cost guards and shared `test/support/` tests alone)?
5. **Remedy in place:** Grade style/layering/restraint feedback as `follow-up` or `nit` (never `blocker` unless a test
   is broken/flaky, fails to prove the fix, or breaches `What blocks a merge here`), and ask to simplify, collapse, or
   move tests down a layer in this pull request — never ask to split tests into a follow-up pull request.
