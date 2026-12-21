#!/usr/bin/env node
// The engine's Rust tests in CI: compiled once, run in legs (ci.yml's `rust-tests-build` and `rust` jobs).
//
// `build` runs `cargo test --workspace` with this script as cargo's target runner (`capture`): cargo compiles every
// test binary and runs the doc tests (rustdoc hands them to the runner, which runs them), and hands each test binary to
// the runner, which records it with the working directory and the environment cargo gave it (the package's directory,
// CARGO_MANIFEST_DIR, CARGO_PKG_*, .cargo/config.toml's [env], the library path) instead of running it. Then it lists
// every binary's tests (`--list`) whole and under each leg's filters, and fails unless each test falls in exactly one
// leg. What it writes
// (`<dir>/native-tests.tar.zst`: the binaries at their paths under target/, and the manifest) is the artifact each
// leg unpacks in its checkout, at the same path as the build's, where `run <leg>` runs each binary with the leg's
// libtest filters as `cargo test --workspace -- <filters>` would: same working directory, same environment (the leg's
// own PATH kept), libtest as the harness. Unlike cargo, a failed binary does not stop the ones after it.
//
// The legs are libtest filters over the test paths, so a test's leg follows its module: the last leg skips what the
// others select, and the build's check keeps "every test in exactly one leg" true as tests move.
//
//   node scripts/check/ci/native-test-legs.mjs build <dir>    compile, run the doc tests, check the legs, pack; the legs
//                                                          with tests to run go to $GITHUB_OUTPUT as `legs` (JSON)
//   node scripts/check/ci/native-test-legs.mjs run <leg> <dir> run one leg's tests from the unpacked artifact
//
// A known flake (docs/testing.md, "Known flakes: one retry, until the fix") runs again once: when every test a binary
// failed is one .config/nextest.toml's `retries` overrides name, `run` runs those tests alone (`--exact`), and the
// binary passes if they all pass then, as nextest's retry does.
//
// NATIVE_TESTS_REPORT_TIME=1 has `run` add libtest's unstable `--report-time` (under RUSTC_BOOTSTRAP=1), each test's
// time, to rebalance the legs from a run's log.
import { spawn, spawnSync } from "node:child_process";
import { appendFileSync, chmodSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..", "..");
const SELF = fileURLToPath(import.meta.url);
/** zstd's window for the artifact, both ways (decompression needs it named too). */
const LONG = "--long=31";

const WAVES_MATCHES_SPLIT = [
  "code_rule_dsl::waves::matches::tests::the_wave_finds_ws_matches_from_the_sql_fallback",
  "code_rule_dsl::waves::matches::tests::the_wave_runs_chunk_by_chunk",
];
const PYTHON_MAIN_PACK_SPLIT_1 = [
  "code_rule_dsl::tools::pack_split_tests::the_python_main_pack_is_split_with_its_crossings_declared_0",
  "code_rule_dsl::tools::pack_split_tests::the_python_main_pack_is_split_with_its_crossings_declared_1",
  "code_rule_dsl::tools::pack_split_tests::the_python_main_pack_is_split_with_its_crossings_declared_2",
];
const PYTHON_MAIN_PACK_SPLIT_2 = [
  "code_rule_dsl::tools::pack_split_tests::the_python_main_pack_is_split_with_its_crossings_declared_3",
  "code_rule_dsl::tools::pack_split_tests::the_python_main_pack_is_split_with_its_crossings_declared_4",
  "code_rule_dsl::tools::pack_split_tests::the_python_main_pack_is_split_with_its_crossings_declared_5",
  "code_rule_dsl::tools::pack_split_tests::the_python_main_pack_is_split_with_its_crossings_declared_6",
  "code_rule_dsl::tools::pack_split_tests::the_python_main_pack_is_split_with_its_crossings_declared_7",
];

/**
 * One leg: the tests whose path holds any of `filters` (every test when empty) and none of `skip`, in the test binaries
 * `binaries` names (by crate or test target: the binary's name without its hash), or in every binary but those
 * `exclude` names.
 */
const SELECTED = [
  // Split the two 8-minute wave oracle tests across two legs (with parallelized oracle checks inside each).
  { id: "waves-matches", name: "tests, waves SQL fallback and chunks", filters: WAVES_MATCHES_SPLIT, skip: [] },
  { id: "waves", name: "tests, waves", filters: ["code_rule_dsl::waves::"], skip: WAVES_MATCHES_SPLIT },
  {
    id: "workspace",
    name: "tests, workspace, anchors and transducer",
    filters: ["code_rule_dsl::workspace::", "code_rule_dsl::matcher::anchors::", "code_rule_dsl::transducer::"],
    skip: [],
  },
  {
    id: "logic-rr",
    name: "tests, logic rules",
    filters: ["code_rule_dsl::logic::rr::"],
    skip: ["code_rule_dsl::logic::rr::tests::rule_files_pass_their_own_tests"],
  },
  // Every .test block of every rule file, sharded across 8 parallel tests so all 4 runner cores run them at once.
  {
    id: "rule-file-tests",
    name: "tests, rule files' own tests",
    filters: ["code_rule_dsl::logic::rr::tests::rule_files_pass_their_own_tests"],
    skip: [],
  },
  // The replay sample spawns its own worker threads; running it in its own leg gives it the runner's cores uncontested.
  {
    id: "logic-convert-replay",
    name: "tests, converter replay sample",
    filters: ["code_rule_dsl::logic::convert::tests::a_sample_of_the_replay_gives_the_recorded_findings"],
    skip: [],
  },
  {
    id: "logic-convert",
    name: "tests, converters and reference graph",
    filters: ["code_rule_dsl::logic::convert::"],
    skip: ["code_rule_dsl::logic::convert::tests::a_sample_of_the_replay_gives_the_recorded_findings"],
  },
  { id: "typing", name: "tests, typing", filters: ["code_rule_dsl::typing::"], skip: [] },
  { id: "logic-plan", name: "tests, logic plan", filters: ["code_rule_dsl::logic::plan::"], skip: [] },
  {
    id: "logic",
    name: "tests, logic",
    filters: ["code_rule_dsl::logic::"],
    skip: ["code_rule_dsl::logic::rr::", "code_rule_dsl::logic::convert::", "code_rule_dsl::logic::plan::"],
  },
  { id: "sql", name: "tests, SQL executor and slice", filters: ["code_rule_dsl::sql_executor::", "code_rule_dsl::slice::"], skip: [] },
  // Each pack's split checked for declared crossings: the 16 Python pack tests split evenly across 3 legs (5, 5, 6).
  { id: "pack-splits-python-1", name: "tests, Python packs' splits (1/3)", filters: PYTHON_MAIN_PACK_SPLIT_1, skip: [] },
  { id: "pack-splits-python-2", name: "tests, Python packs' splits (2/3)", filters: PYTHON_MAIN_PACK_SPLIT_2, skip: [] },
  {
    id: "pack-splits-python-3",
    name: "tests, Python packs' splits (3/3)",
    filters: ["code_rule_dsl::tools::pack_split_tests::the_python"],
    skip: [...PYTHON_MAIN_PACK_SPLIT_1, ...PYTHON_MAIN_PACK_SPLIT_2],
  },
  {
    id: "pack-splits",
    name: "tests, other packs' splits",
    filters: ["code_rule_dsl::tools::pack_split_tests::"],
    skip: ["code_rule_dsl::tools::pack_split_tests::the_python"],
  },
  // The rr parser's corpus checks: 4.3 and 1.5 of the last leg's 10 minutes (CI run 44383070532), two tests 2.6 and 2.2.
  { id: "parsers", name: "tests, rr parser corpora", filters: [], skip: [], binaries: ["rerail_parser_tests", "rerail_rr_parser"] },
  // The delta device and executor tests: 10.7 and 2.8 of the last leg's 21 test-minutes (CI run 48252660225), which
  // pushed the last leg past the job's 35-minute timeout with artifact unpacking.
  { id: "delta", name: "tests, delta exec and device", filters: [], skip: [], binaries: ["rerail_delta_device", "rerail_delta_exec"] },
];

/** The legs, in order; the last runs every test the others do not select. */
export const LEGS = [
  ...SELECTED,
  {
    id: "rest",
    name: "tests, the rest",
    filters: [],
    skip: SELECTED.flatMap((leg) => (leg.binaries === undefined ? leg.filters : [])),
    exclude: SELECTED.flatMap((leg) => leg.binaries ?? []),
  },
];

/** A test binary's name: its file's, without cargo's hash or `.exe`. */
export function binaryName(exe) {
  return exe.split(/[/\\]/u).at(-1).replace(/\.exe$/u, "").replace(/-[0-9a-f]{16}$/u, "");
}

/** Whether `leg` runs tests of the binary `exe`. */
export function legRuns(leg, exe) {
  const name = binaryName(exe);
  return leg.binaries === undefined ? !(leg.exclude ?? []).includes(name) : leg.binaries.includes(name);
}

/** A leg's libtest arguments. */
export function legArgs(leg) {
  return [...leg.filters, ...leg.skip.flatMap((path) => ["--skip", path])];
}

/** The tests `--list --format terse` printed: `<path>: test` lines (benchmarks are not run by `cargo test`). */
export function parseList(text) {
  return text.split("\n").filter((line) => line.endsWith(": test")).map((line) => line.slice(0, -": test".length));
}

/**
 * Each problem with the legs' cover of the tests: `all` maps a binary to its tests, `byLeg` a leg's id to a map of the
 * binary to the tests the leg selects. A test no leg or two legs select is a problem, named with its binary.
 */
export function coverProblems(all, byLeg) {
  const problems = [];
  for (const [binary, tests] of all) {
    for (const test of tests) {
      const legs = [...byLeg].filter(([, selected]) => selected.get(binary)?.has(test)).map(([id]) => id);
      if (legs.length !== 1) problems.push(`${binary}: ${test} is in ${legs.length === 0 ? "no leg" : `legs ${legs.join(", ")}`}`);
    }
  }
  for (const [id, selected] of byLeg) {
    for (const [binary, tests] of selected) {
      for (const test of tests) if (!all.get(binary)?.has(test)) problems.push(`${binary}: leg ${id} selects ${test}, which the whole list lacks`);
    }
  }
  return problems;
}

/** What cargo set or changed for a test binary: `env` against the environment cargo was started with. */
export function envDelta(env, parent) {
  const delta = {};
  for (const [key, value] of Object.entries(env)) {
    if (key.startsWith("NATIVE_TESTS_") || key === "PATH") continue;
    if (parent[key] !== value) delta[key] = value;
  }
  return delta;
}

/**
 * The tests nextest's config `toml` (.config/nextest.toml's text) retries: each `test(=<path>)` in the filter of an
 * override that sets `retries` above 0, outside its comments.
 */
export function retriedTests(toml) {
  const names = new Set();
  for (const table of toml.split(/^(?=\[)/mu)) {
    if (!table.startsWith("[[profile.default.overrides]]") || !/^retries\s*=\s*[1-9]/mu.test(table)) continue;
    const code = table.replace(/^\s*#.*$/gmu, "");
    for (const match of code.matchAll(/test\(=([^)\s]+)\)/gu)) names.add(match[1]);
  }
  return names;
}

/** The test a libtest output line (`test <path> ... FAILED`, with its time under `--report-time`) says failed, or undefined. */
export function parseFailed(line) {
  return /^test (\S+) \.\.\. FAILED(?: <[^>]*>)?$/u.exec(line.trimEnd())?.[1];
}

/**
 * The tests to run again after a binary's run (`failed`: the tests it said failed, `result`: its summary), when each
 * is one `retried` names; else undefined. A run that crashed, or whose failures its summary counts otherwise, is no
 * flake's.
 */
export function flakesToRetry({ code, failed, result }, retried) {
  if (code !== 101 || result === undefined || failed.length === 0 || result.failed !== failed.length) return undefined;
  return failed.every((name) => retried.has(name)) ? failed : undefined;
}

/** The counts of libtest's summary line (`test result: ok. 3 passed; 0 failed; 1 ignored; ...`), or undefined. */
export function parseResult(line) {
  const match = /test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured/u.exec(line);
  if (match === null) return undefined;
  return { passed: Number(match[1]), failed: Number(match[2]), ignored: Number(match[3]), measured: Number(match[4]) };
}

function capture() {
  const [exe, ...args] = process.argv.slice(3);
  // rustdoc hands cargo's runner the doc tests it compiled (a crate's merged doc tests, edition 2024) from a temporary
  // directory it removes after: those run here, as cargo would run them.
  const target = resolve(process.env.CARGO_TARGET_DIR ?? join(ROOT, "target"));
  if (relative(target, resolve(exe)).startsWith("..")) {
    const doc = spawnSync(exe, args, { stdio: "inherit" });
    process.exit(doc.status ?? 1);
  }
  const parent = JSON.parse(readFileSync(process.env.NATIVE_TESTS_PARENT_ENV, "utf8"));
  const record = { exe, args, cwd: process.cwd(), env: envDelta(process.env, parent), path: process.env.PATH === parent.PATH };
  appendFileSync(process.env.NATIVE_TESTS_CAPTURE, `${JSON.stringify(record)}\n`);
}

function hostTriple() {
  const run = spawnSync("rustc", ["-vV"], { cwd: ROOT, encoding: "utf8" });
  if (run.status !== 0) throw new Error(`rustc -vV failed:\n${run.stderr}`);
  return /^host: (.+)$/mu.exec(run.stdout)[1].trim();
}

function list(binary, args) {
  const run = spawnSync(binary.exe, [...args, "--list", "--format", "terse"], {
    cwd: binary.cwd, env: { ...process.env, ...binary.env, RERAIL_TEST_TIMEOUT: "0" }, encoding: "utf8", maxBuffer: 1 << 28,
  });
  if (run.status !== 0) throw new Error(`${binary.exe} --list failed (${run.status ?? run.signal}):\n${run.stderr}`);
  return new Set(parseList(run.stdout));
}

/**
 * The cargo arguments that pick the packages: `npm run test:native`'s `--workspace`, or the packages
 * NATIVE_TESTS_CARGO_ARGS selects (`-p <package>` each: a pull request's changed crates and the crates that depend on
 * them, ci.yml's `changes` job).
 */
function cargoSelection() {
  const selected = (process.env.NATIVE_TESTS_CARGO_ARGS ?? "").split(/\s+/u).filter(Boolean);
  return selected.length === 0 ? ["--workspace"] : selected;
}

/**
 * Workspace members compiled in their own `cargo test` invocations so their extra dependency features do not unify
 * into the engine crates' build (which otherwise makes PR `-p rerail-engine` builds miss main's `--workspace` sccache
 * store across ~160 crates): `rerail-tray` adds `syn/visit-mut` and `linux-raw-sys` net/netlink features via `zbus`,
 * and `rerail-rr-aot` depends on `rerail-rr-parser` as a build-dependency, unifying host features across `serde_json`,
 * `zerocopy`, `hashbrown`, `regex-automata`, etc.
 */
export const ISOLATED_PACKAGES = ["rerail-tray", "rerail-rr-aot"];

/**
 * Splits cargo package-selection args (`["--workspace"]` or `["-p", pkg, ...]`) into separate `cargo test` batches so
 * `ISOLATED_PACKAGES` compile apart from the rest of the workspace while keeping identical test coverage.
 */
export function cargoBatches(selected) {
  if (selected.length === 1 && selected[0] === "--workspace") {
    return [
      ["--workspace", ...ISOLATED_PACKAGES.flatMap((pkg) => ["--exclude", pkg])],
      ...ISOLATED_PACKAGES.map((pkg) => ["-p", pkg]),
    ];
  }
  const packages = [];
  for (let i = 0; i < selected.length; i += 2) {
    if (selected[i] !== "-p" || selected[i + 1] === undefined) return [selected];
    packages.push(selected[i + 1]);
  }
  if (packages.length === 0) return [selected];
  const isolated = new Set(ISOLATED_PACKAGES);
  const main = packages.filter((pkg) => !isolated.has(pkg));
  const separate = packages.filter((pkg) => isolated.has(pkg));
  return [
    ...(main.length > 0 ? [main.flatMap((pkg) => ["-p", pkg])] : []),
    ...separate.map((pkg) => ["-p", pkg]),
  ];
}

/** Runs `cargo test` with this script as the target runner, which records each test binary; returns the record's path. */
function compileCaptured(dir) {
  mkdirSync(dir, { recursive: true });
  const captured = join(dir, "captured.jsonl");
  const parentEnv = join(dir, "parent-env.json");
  writeFileSync(captured, "");
  const runner = `CARGO_TARGET_${hostTriple().toUpperCase().replaceAll("-", "_")}_RUNNER`;
  const env = { ...process.env, [runner]: `node ${SELF} capture`, NATIVE_TESTS_CAPTURE: captured, NATIVE_TESTS_PARENT_ENV: parentEnv };
  writeFileSync(parentEnv, JSON.stringify(env));
  const started = Date.now();
  for (const batch of cargoBatches(cargoSelection())) {
    const cargo = spawnSync("cargo", ["test", "--manifest-path", "Cargo.toml", ...batch], { cwd: ROOT, stdio: "inherit", env });
    if (cargo.status !== 0) process.exit(cargo.status ?? 1);
  }
  console.log(`cargo test (compile, doc tests): ${((Date.now() - started) / 60000).toFixed(1)} min`);
  return captured;
}

/** The test binaries the runner recorded, each with an absolute path; throws on what `run` could not replay. */
function capturedBinaries(captured) {
  const binaries = readFileSync(captured, "utf8").split("\n").filter(Boolean).map((line) => JSON.parse(line));
  for (const binary of binaries) {
    if (binary.args.length > 0) throw new Error(`cargo passed ${binary.exe} arguments: ${binary.args.join(" ")}`);
    if (!binary.path) throw new Error(`cargo changed PATH for ${binary.exe}; run keeps the leg's own`);
    if (!isAbsolute(binary.exe)) binary.exe = resolve(binary.cwd, binary.exe);
  }
  return binaries;
}

/** The tests `leg` selects in each binary, by the binary's path. */
function legTests(leg, binaries) {
  return new Map(binaries.map((binary) => [binary.exe, legRuns(leg, binary.exe) ? list(binary, legArgs(leg)) : new Set()]));
}

/** The number of tests in a map of binary to tests. */
function testCount(tests) {
  return [...tests.values()].reduce((sum, names) => sum + names.size, 0);
}

/** Prints the tests each leg selects, and exits unless each test is in exactly one leg. */
function checkCover(binaries, all, byLeg) {
  const problems = coverProblems(all, byLeg);
  console.log(`${binaries.length} test binaries, ${testCount(all)} tests`);
  for (const leg of LEGS) console.log(`  ${leg.id}: ${testCount(byLeg.get(leg.id))} tests (${leg.name})`);
  if (problems.length > 0) {
    console.error(`Each test must be in exactly one leg (scripts/check/ci/native-test-legs.mjs LEGS):\n${problems.join("\n")}`);
    process.exit(1);
  }
}

/** Writes the manifest and packs it with the binaries it names into `<dir>/native-tests.tar.zst`; returns the manifest. */
function pack(dir, binaries, all, byLeg) {
  // A binary with no test to run (cargo's empty harnesses) stays behind.
  const manifest = {
    binaries: binaries.filter((binary) => all.get(binary.exe).size > 0).map((binary) => ({
      exe: binary.exe,
      cwd: binary.cwd,
      env: binary.env,
      tests: Object.fromEntries(LEGS.map((leg) => [leg.id, byLeg.get(leg.id).get(binary.exe).size])),
    })),
  };
  writeFileSync(join(ROOT, "target", "native-tests.json"), `${JSON.stringify(manifest, null, 2)}\n`);
  // Integration tests that invoke `env!("CARGO_BIN_EXE_rerail-engine")` need the compiled CLI beside the test binaries.
  const binFiles = new Set();
  const engineBin = join(ROOT, "target", "debug", process.platform === "win32" ? "rerail-engine.exe" : "rerail-engine");
  if (existsSync(engineBin)) binFiles.add(relative(ROOT, engineBin));
  for (const binary of manifest.binaries) {
    for (const [key, value] of Object.entries(binary.env)) {
      if (key.startsWith("CARGO_BIN_EXE_") && existsSync(value)) binFiles.add(relative(ROOT, value));
    }
  }
  const files = ["target/native-tests.json", ...manifest.binaries.map((binary) => relative(ROOT, binary.exe)), ...binFiles];
  // The binaries share most of their code (each links the dependencies): a 2 GB window finds it across files, 1.25 GB to
  // 0.79 GB for 44383070532's (level 3; level 9 saves 0.07 GB more at twice the time).
  const tar = spawnSync("tar", ["-I", `zstd -T0 -3 ${LONG}`, "-cf", join(dir, "native-tests.tar.zst"), ...files], { cwd: ROOT, stdio: "inherit" });
  if (tar.status !== 0) process.exit(tar.status ?? 1);
  return manifest;
}

/** Writes the `rust` job's matrix, the legs with a test to run, to $GITHUB_OUTPUT when there is one. */
function writeLegs(manifest) {
  const legs = LEGS.filter((leg) => manifest.binaries.some((binary) => binary.tests[leg.id] > 0)).map(({ id, name }) => ({ leg: id, name }));
  if (process.env.GITHUB_OUTPUT !== undefined) appendFileSync(process.env.GITHUB_OUTPUT, `legs=${JSON.stringify(legs)}\n`);
}

function build(dir) {
  const binaries = capturedBinaries(compileCaptured(dir));
  const all = new Map(binaries.map((binary) => [binary.exe, list(binary, [])]));
  const byLeg = new Map(LEGS.map((leg) => [leg.id, legTests(leg, binaries)]));
  checkCover(binaries, all, byLeg);
  writeLegs(pack(dir, binaries, all, byLeg));
}

function runBinary(binary, args, extraEnv) {
  const env = { ...process.env, ...binary.env, ...extraEnv };
  const extra = [];
  if (process.env.NATIVE_TESTS_REPORT_TIME === "1") {
    env.RUSTC_BOOTSTRAP = "1";
    extra.push("-Zunstable-options", "--report-time");
  }
  return new Promise((done) => {
    const child = spawn(binary.exe, [...args, ...extra], { cwd: binary.cwd, env, stdio: ["ignore", "pipe", "inherit"] });
    let last;
    let pending = "";
    const failed = [];
    const read = (line) => {
      last = parseResult(line) ?? last;
      const name = parseFailed(line);
      if (name !== undefined) failed.push(name);
    };
    child.stdout.on("data", (chunk) => {
      process.stdout.write(chunk);
      pending += chunk.toString("utf8");
      const lines = pending.split("\n");
      pending = lines.pop();
      for (const line of lines) read(line);
    });
    child.on("close", (code, signal) => {
      read(pending);
      done({ code, signal, failed, result: last });
    });
  });
}

/** The leg `id` names; throws, listing the legs, when there is none. */
function findLeg(id) {
  const leg = LEGS.find((candidate) => candidate.id === id);
  if (leg === undefined) throw new Error(`no leg ${id}: ${LEGS.map((candidate) => candidate.id).join(", ")}`);
  return leg;
}

/** Unpacks the artifact in `dir` into the checkout; returns the binaries its manifest names. */
function unpack(dir) {
  const tar = spawnSync("tar", ["-I", `zstd -d ${LONG}`, "-xf", join(dir, "native-tests.tar.zst")], { cwd: ROOT, stdio: "inherit" });
  if (tar.status !== 0) process.exit(tar.status ?? 1);
  return JSON.parse(readFileSync(join(ROOT, "target", "native-tests.json"), "utf8")).binaries;
}

/** Adds a binary's summary counts, when it printed one, to the leg's totals. */
function addTotals(totals, result) {
  if (result === undefined) return;
  for (const key of Object.keys(totals)) totals[key] += result[key];
}

/** How a binary's run failed: its exit, or a test count other than the `expected` the build listed; else undefined. */
function binaryFailure(binary, expected, { code, signal, result }) {
  const name = relative(ROOT, binary.exe);
  if (code !== 0) return `${name}: ${signal === null ? `exit status ${code}` : `signal ${signal}`}`;
  if (result !== undefined && result.passed + result.failed + result.ignored + result.measured === expected) return undefined;
  return `${name}: ran ${result === undefined ? "no" : result.passed + result.failed + result.ignored} tests, the build listed ${expected}`;
}

/** Runs each binary with a test in `leg`, in turn; returns the failures and the summed counts. */
async function runLeg(leg, binaries, dir) {
  const args = legArgs(leg);
  const extraEnv = {};
  if (process.platform !== "win32") {
    // Give every test binary (including integration targets) a private user-owned TMPDIR (decision 0574).
    const tmp = join(dir, "tmp");
    mkdirSync(tmp, { recursive: true, mode: 0o700 });
    chmodSync(tmp, 0o700);
    extraEnv.TMPDIR = tmp;
  }
  const retried = retriedTests(readFileSync(join(ROOT, ".config", "nextest.toml"), "utf8"));
  const failures = [];
  const totals = { passed: 0, failed: 0, ignored: 0 };
  for (const binary of binaries.filter((candidate) => candidate.tests[leg.id] > 0)) {
    console.log(`     Running ${relative(ROOT, binary.exe)} (${relative(ROOT, binary.cwd) || "."})`);
    const outcome = await runBinary(binary, args, extraEnv);
    addTotals(totals, outcome.result);
    const flakes = flakesToRetry(outcome, retried);
    if (flakes !== undefined) {
      console.log(`\n     Retrying the known flakes (.config/nextest.toml) once: ${flakes.join(", ")}`);
      const again = await runBinary(binary, [...flakes, "--exact"], extraEnv);
      if (again.code === 0 && again.result?.passed === flakes.length) {
        console.log(`     FLAKY, passed on the retry: ${flakes.join(", ")}`);
        totals.failed -= flakes.length;
        totals.passed += flakes.length;
        outcome.code = 0;
      }
    }
    const failure = binaryFailure(binary, binary.tests[leg.id], outcome);
    if (failure !== undefined) failures.push(failure);
  }
  return { failures, totals };
}

async function run(id, dir) {
  const leg = findLeg(id);
  const { failures, totals } = await runLeg(leg, unpack(dir), dir);
  console.log(`\n${leg.name}: ${totals.passed} passed; ${totals.failed} failed; ${totals.ignored} ignored`);
  if (failures.length > 0) {
    console.error(`\nFailed:\n${failures.join("\n")}`);
    process.exit(1);
  }
}

async function main([command, ...rest]) {
  if (command === "capture") capture();
  else if (command === "build" && rest.length === 1) build(resolve(rest[0]));
  else if (command === "run" && rest.length === 2) await run(rest[0], resolve(rest[1]));
  else {
    console.error("usage: native-test-legs.mjs build <dir> | run <leg> <dir>");
    process.exit(2);
  }
}

if (process.argv[1] !== undefined && resolve(process.argv[1]) === SELF) await main(process.argv.slice(2));
