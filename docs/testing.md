# Writing and reviewing tests

How to design, place, and evaluate tests in Rerail. Authors and coding agents follow this guide when writing tests;
reviewers (including the automated reviewer, which reads this file from `base/` via [REVIEW.md](../REVIEW.md)) use it
to judge whether a pull request's tests are at the right layer, deterministic, and concise.

The goal is simple: **prove the behaviour once, at the lowest layer that exercises it, fast and deterministically.**

## 1. Choose the lowest layer that proves the behaviour

| Suite | What belongs here | Keep out |
| --- | --- | --- |
| `test/` (Vitest unit/component) | Pure logic, branching, parsing, validation, state transitions, error paths, timer/retry logic with fakes, and layer-level behaviour (`test/README.md`). | Booting a full daemon, spawning `dist/` binaries, or making live HTTP/MCP calls when a direct function/module call tests the same logic. |
| `native/` (Rust unit tests) | Everything the native engine parses, resolves, plans, or reports (`REVIEW.md`). | Duplicating Rust-level parser/engine edge cases in slow TypeScript process tests. |
| `integration/` (built `dist/` & real hosts) | A small number of focused smoke and end-to-end checks where real process startup, IPC, OS pipes, or a real host binary actually needs verification (`integration/README.md`). | Permutations and error branches already covered (or coverable) by fast unit tests in `test/`. |
| `e2e/` (Playwright) | Dashboard browser behaviour against seeded scenarios (`e2e/README.md`). Pick the smallest existing scenario before adding a new one. | Pure view-model, routing, or formatting logic that belongs in `test/ui/`. |
| `journeys/` (release candidates) | Installed-package release flows (`journeys/README.md`). | Ordinary PR unit or regression checks. |

Start in `test/` (or `native/`). Move up to `integration/` or `e2e/` only for the thin seam that the lower layer cannot
exercise, and keep that layer to 1–2 focused smoke cases per feature or fix.

## 2. Prefer deterministic fakes over real-clock polling

- For periodic timers, debounces, retries, backoff, or log-once guards, use deterministic fake timers
  (`vi.useFakeTimers` / `vi.advanceTimersByTimeAsync`) with an injected callback or spy.
- Reserve `vi.waitFor` for genuine single-transition async boundaries (process exit, IPC/socket readiness, file-watcher
  events). Do not use `vi.waitFor` to wait through multiple real timer intervals or arbitrary fixed delays (`delay(ms)` /
  `setTimeout`) to prove "nothing else happened".

## 3. Keep tests minimal, readable, and grounded in contracts

- **Prove permutations once with a table.** When testing several input variants or failure modes of the same behaviour,
  use one table-driven test (`it.each` / `test.each`) instead of repeating separate verbose test blocks.
- **Reuse existing helpers.** Check `test/support/` and `test/<layer>/support/` before writing a new fake, fixture
  builder, or harness. Keep test scaffolding proportional to the product change.
- **Assert the contract, not internals or synthetic budgets.** Test what callers and users observe. Avoid arbitrary
  structural ceilings (node/line counts), reimplementations of third-party validator internals inside tests, noisy
  wall-clock CPU ratios, or assertions on internal call counts when an observable outcome proves the behaviour.
- **Do not test your own test fake.** If a test helper grows large enough to need its own test suite or complex crash
  simulation unrelated to the issue, simplify the fake or test the real seam directly.
- **Performance guards.** Small, fast regression guards (under ~1 s) for real hot paths are welcome; avoid slow,
  load-sensitive timing ratios.

## 4. Answering review findings without test bloat

- Close real coverage gaps in the same pull request — never defer missing tests to a follow-up pull request.
- Answer a coverage finding with the smallest test at the right layer (often adding a row to an existing `it.each` table
  or a short unit assertion).
- Do not build large test harnesses or 50+ line cases solely to silence a minor nit; decline a nit in one line when
  existing coverage already proves the behaviour.

## 5. Checklist for reviewers

When evaluating a pull request's tests:

1. **Fails without the fix:** Does at least one test fail on `base` and pass at `head` for the behaviour changed?
2. **Right layer:** Could any daemon-boot, subprocess-spawn, or live network test be a fast unit test instead, or does
   an integration file duplicate unit-level permutations?
3. **Deterministic:** Does any unit test poll real clocks or multiple real timer ticks where fake timers would work?
4. **Minimal and contract-focused:** Are repeated cases collapsed into `it.each`, and are there any synthetic internal
   budgets, tests of custom test fakes, or disproportionate nit-driven harnesses?
5. **Remedy in place:** When tests are over-built or at the wrong layer, ask to simplify, collapse, or move them down a
   layer in this pull request — never ask to split tests into a follow-up pull request.
