import { defineConfig } from "vitest/config";
import { TimeBalancedSequencer } from "./test/support/shards/time-balanced-sequencer.js";

// PIAT's tests of its `relational` clause, merged in at cbee7a03c. This engine
// compiles that clause only under `cargo test` (open item O18: it carries SQL, which rules do not),
// so the addon refuses it ("unknown field `relational`"). RERAIL_RELATIONAL_TESTS=1 runs them
// against an addon that has it, such as P's own (open item O84).
const testsForPsAddon = [
  "test/engine/native/relational-completed.test.ts",
  "test/engine/native/relational-deferred.test.ts",
  "test/engine/native/relational-evidence.test.ts",
  "test/engine/native/relational-reachability.test.ts",
  "test/engine/native/relational-syntax.test.ts",
  "test/engine/native/compiler-schema.test.ts",
  "test/engine/native/recovery/eponymous-sources.test.ts",
  "test/engine/native/recovery/execution-owner.test.ts",
  "test/engine/native/recovery/input-admission.test.ts",
  "test/engine/native/recovery/state-syntax-domain.test.ts",
  "test/scripts/sql-stats.test.ts",
  "test/conformance/data-layer/batch-five.test.ts",
  // Fails the same way on P's own addon (batch 01: 1 false positive, 2 false negatives; batch 02: 1
  // and 1; batch 04: 6 and 2), so it is P's open parity, not this engine's (O84).
  "test/conformance/data-layer/ports.test.ts",
];
// `npm test` runs `vitest run --dir test`, which matches exclusions against paths relative to test/: each is excluded
// as `**/<path under test/>`, so it holds with and without `--dir`.
const psAddonExclusions = testsForPsAddon.map((file) => `**/${file.replace(/^test\//, "")}`);

export default defineConfig({
  test: {
    // Adapters autostart the daemon on session start; tests exercise sessions constantly and
    // must never spawn a real daemon into ~/.rerail. Subprocess tests inherit this through process.env.
    // RERAIL_DEVICE_SECRET_STORE keeps activation tests, and every CLI they spawn, out of the system keychain.
    // RERAIL_MODIFY_PATH keeps set-up out of the shell startup files and the Windows user Path.
    // RERAIL_TRAY keeps every daemon a test starts from putting an icon up, whatever the developer's shell exported.
    // RERAIL_GPU_KERNELS_PACKAGE keeps set-up from installing a GPU kernels package from npm on a machine with a GPU.
    env: { RERAIL_AUTOSTART: "0", RERAIL_DEVICE_SECRET_STORE: "file", RERAIL_GPU_KERNELS_PACKAGE: "0", RERAIL_MODIFY_PATH: "0", RERAIL_TRAY: "0" },
    // Points the temp folder at one folder per run, which the run removes when it ends and the next run removes if a
    // kill ended this one first, so no test's temporary folder outlives the run. On Windows, the stores' cleanup too.
    // Then, in CI, reads every shipped pack's `.rerail` rules once into that folder's image store, so no test pays a
    // pack's cold read in its own time limit on a slow runner (test/engine/support/warm-pack-descriptions.ts); in that
    // order, since the second needs the first's folder. A local run, often of one file, reads a pack only when a test
    // asks for it.
    globalSetup: [
      "./test/support/temporary/run-folder.ts",
      ...(process.platform === "win32" ? ["./test/support/temporary/windows-store-cleanup.ts"] : []),
      ...(process.env.CI ? ["./test/engine/support/warm-pack-descriptions.ts"] : []),
    ],
    // The setup file mutates process.env to give every test file its own catalog home. Forked
    // workers prevent that environment from racing with concurrently executing test files.
    pool: "forks",
    // A limit says how long a stuck asynchronous case or hook may hold its worker before vitest names it and goes on,
    // not how fast one should be. A case that starts git, the built CLI, a native child or npm can take about 1 s alone
    // on Linux and past 5 s beside its shard's other files, and 2 to 9 s on Windows in a whole run, so every system gets
    // the same limits, well above those times. A case or a file that states its own limit keeps it.
    testTimeout: 30_000,
    hookTimeout: 60_000,
    setupFiles: ["./test/support/setup-rerail-home.ts"],
    // CI's shards split the files by how long each takes on CI (test/support/shards/time-balanced-sequencer.ts), and
    // every run starts the longest files first.
    sequence: { sequencer: TimeBalancedSequencer },
    // Not vitest suites: upstream tools' copied tests are fixture data for the expected findings, real-code samples
    // extracted under .rerail/ include upstream projects' test files, ensure-sqlite's, candidate fetch's, the journeys'
    // pass record's, the transducer design's and the SQL profiling tests run under `node --test` (`npm run test:scripts`,
    // `npm run test:profiling`), and nested worktrees under .worktrees/ are other checkouts with their own builds.
    // `npm test` scans with `--dir test`, against which a pattern that starts with `test/` matches nothing: each pattern
    // here starts with `**/` or a folder outside test/.
    exclude: [
      "**/node_modules/**",
      "**/dist/**",
      "fixtures/**",
      ".rerail/**",
      "packs/*/upstream/**",
      "packs/*/candidates/**",
      "**/scripts/candidate-fetch.test.mjs",
      "**/scripts/ensure-sqlite.test.mjs",
      "**/scripts/journeys-record.test.mjs",
      "**/scripts/sql-profile.test.mjs",
      "**/scripts/sql-profile/**",
      "**/scripts/sql-execution-budget.test.mjs",
      ...(process.env.RERAIL_RELATIONAL_TESTS === "1" ? [] : psAddonExclusions),
      ".worktrees/**",
      // The release journeys run through vitest.journeys.config.ts; their unit tests (`*.test.ts`) stay collected.
      "journeys/**/*.journey.ts",
      "**/docs/transducer-design.test.mjs",
    ],
  },
});
