// scripts/check/ci/native-test-legs.mjs: the Rust test legs, the check that each test is in exactly one, and what the
// legs take from the build (cargo's environment for a binary, libtest's lists and summaries).

import { describe, expect, it } from "vitest";
import {
  LEGS,
  binaryName,
  cargoBatches,
  coverProblems,
  envDelta,
  flakesToRetry,
  legArgs,
  legRuns,
  parseFailed,
  parseList,
  parseResult,
  retriedTests,
} from "../../../scripts/check/ci/native-test-legs.mjs";

/** A map of binary to tests, from an object of binary to an array of tests. */
const tests = (object) => new Map(Object.entries(object).map(([binary, names]) => [binary, new Set(names)]));

describe("the legs", () => {
  it("end with a leg that skips every path and leaves out every binary the others select", () => {
    const rest = LEGS.at(-1);
    const others = LEGS.slice(0, -1);
    expect(rest.filters).toEqual([]);
    expect(rest.skip).toEqual(others.filter((leg) => leg.binaries === undefined).flatMap((leg) => leg.filters));
    expect(rest.exclude).toEqual(others.flatMap((leg) => leg.binaries ?? []));
  });

  it("run a binary by its name without cargo's hash, in the legs that name it or do not leave it out", () => {
    expect(binaryName("/r/target/debug/deps/rerail_parser_tests-039514ad76afc7fc")).toBe("rerail_parser_tests");
    expect(binaryName("D:\\r\\target\\debug\\deps\\token_rule-27f3fcb6239494c1.exe")).toBe("token_rule");
    const exe = "/r/target/debug/deps/rerail_parser_tests-039514ad76afc7fc";
    expect(legRuns({ binaries: ["rerail_parser_tests"] }, exe)).toBe(true);
    expect(legRuns({ binaries: ["rerail_rr_parser"] }, exe)).toBe(false);
    expect(legRuns({ exclude: ["rerail_parser_tests"] }, exe)).toBe(false);
    expect(legRuns({}, exe)).toBe(true);
  });

  it("have distinct ids", () => {
    expect(new Set(LEGS.map((leg) => leg.id)).size).toBe(LEGS.length);
  });

  it("pass libtest the filters, then each skip", () => {
    expect(legArgs({ filters: ["a::", "b::"], skip: ["a::c::"] })).toEqual(["a::", "b::", "--skip", "a::c::"]);
  });

  it("partition representative tests across every split leg with zero overlap and zero gaps", () => {
    const matchesLeg = (leg, testName) =>
      (leg.filters.length === 0 || leg.filters.some((f) => testName.includes(f))) &&
      !leg.skip.some((s) => testName.includes(s));
    const sample = {
      rerail_engine: [
        "code_rule_dsl::waves::matches::tests::the_wave_finds_ws_matches_from_the_prefilters_candidates",
        "code_rule_dsl::waves::matches::tests::the_wave_finds_ws_matches_from_the_sql_fallback",
        "code_rule_dsl::waves::matches::tests::the_wave_runs_chunk_by_chunk",
        "code_rule_dsl::waves::policies::tests::the_python_pack_runs_as_its_logic_program",
        "code_rule_dsl::logic::rr::tests::rule_syntax_files_parse",
        "code_rule_dsl::logic::rr::tests::rule_files_pass_their_own_tests_0",
        "code_rule_dsl::logic::rr::tests::rule_files_pass_their_own_tests_7",
        "code_rule_dsl::logic::convert::tests::a_sample_of_the_replay_gives_the_recorded_findings",
        "code_rule_dsl::logic::convert::tests::reference_tests::reference_edge_is_ws_reference_graph_on_the_fixtures_0",
        "code_rule_dsl::logic::plan::tests::a_plan",
        "code_rule_dsl::logic::program_image::tests::an_image",
        "code_rule_dsl::typing::oracle_tests::an_oracle",
        ...Array.from({ length: 12 }, (_, k) => `code_rule_dsl::tools::pack_split_tests::the_python_main_pack_is_split_with_its_crossings_declared_${k}`),
        "code_rule_dsl::tools::pack_split_tests::the_python_pack_is_split_with_its_crossings_declared_0",
        "code_rule_dsl::tools::pack_split_tests::the_python_pack_is_split_with_its_crossings_declared_1",
        "code_rule_dsl::tools::pack_split_tests::the_python_practice_pack_is_split_with_its_crossings_declared",
        "code_rule_dsl::tools::pack_split_tests::the_python_security_pack_is_split_with_its_crossings_declared",
        "code_rule_dsl::tools::pack_split_tests::the_rust_pack_is_split_with_its_crossings_declared",
        "other::misc_test",
      ],
      rerail_parser_tests: ["parser::corpus"],
    };
    const all = tests(sample);
    const byLeg = new Map(
      LEGS.map((leg) => [
        leg.id,
        new Map(
          Object.entries(sample).map(([bin, names]) => [
            bin,
            new Set(legRuns(leg, `/target/debug/deps/${bin}-0123456789abcdef`) ? names.filter((n) => matchesLeg(leg, n)) : []),
          ]),
        ),
      ]),
    );
    expect(coverProblems(all, byLeg)).toEqual([]);
    expect(byLeg.get("pack-splits-python-1").get("rerail_engine").size).toBe(5);
    expect(byLeg.get("pack-splits-python-2").get("rerail_engine").size).toBe(5);
    expect(byLeg.get("pack-splits-python-3").get("rerail_engine").size).toBe(6);
  });
});

describe("cargoBatches", () => {
  it("isolates rerail-tray and rerail-rr-aot from --workspace and from mixed -p selections", () => {
    expect(cargoBatches(["--workspace"])).toEqual([
      ["--workspace", "--exclude", "rerail-tray", "--exclude", "rerail-rr-aot"],
      ["-p", "rerail-tray"],
      ["-p", "rerail-rr-aot"],
    ]);
    expect(cargoBatches(["-p", "rerail-engine"])).toEqual([["-p", "rerail-engine"]]);
    expect(cargoBatches(["-p", "rerail-logic", "-p", "rerail-rr-aot", "-p", "rerail-engine"])).toEqual([
      ["-p", "rerail-logic", "-p", "rerail-engine"],
      ["-p", "rerail-rr-aot"],
    ]);
    expect(cargoBatches(["-p", "rerail-tray"])).toEqual([["-p", "rerail-tray"]]);
  });
});

describe("coverProblems", () => {
  const all = tests({ engine: ["a::one", "b::two"], crate: ["three"] });

  it("passes a cover where each test is in one leg", () => {
    const byLeg = new Map([
      ["a", tests({ engine: ["a::one"], crate: [] })],
      ["rest", tests({ engine: ["b::two"], crate: ["three"] })],
    ]);
    expect(coverProblems(all, byLeg)).toEqual([]);
  });

  it("names a test in no leg, one in two, and one the whole list lacks", () => {
    const byLeg = new Map([
      ["a", tests({ engine: ["a::one", "b::two"], crate: [] })],
      ["rest", tests({ engine: ["b::two", "gone"], crate: [] })],
    ]);
    expect(coverProblems(all, byLeg)).toEqual([
      "engine: b::two is in legs a, rest",
      "crate: three is in no leg",
      "engine: leg rest selects gone, which the whole list lacks",
    ]);
  });
});

describe("envDelta", () => {
  it("keeps what cargo set or changed, never PATH or the script's own variables", () => {
    const parent = { HOME: "/home", PATH: "/bin", KEPT: "1" };
    const env = { HOME: "/home", PATH: "/cargo/bin:/bin", KEPT: "2", CARGO_MANIFEST_DIR: "/r/native", NATIVE_TESTS_CAPTURE: "/x" };
    expect(envDelta(env, parent)).toEqual({ KEPT: "2", CARGO_MANIFEST_DIR: "/r/native" });
  });
});

describe("libtest's output", () => {
  it("lists the tests, not the benchmarks", () => {
    expect(parseList("a::one: test\nb::two: test\nc: bench\n")).toEqual(["a::one", "b::two"]);
  });

  it("reads a summary line", () => {
    expect(parseResult("test result: FAILED. 3 passed; 1 failed; 2 ignored; 0 measured; 9 filtered out; finished in 1.00s")).toEqual({
      passed: 3, failed: 1, ignored: 2, measured: 0,
    });
    expect(parseResult("test a::one ... ok")).toBeUndefined();
  });

  it("names a failed test, and no other line", () => {
    expect(parseFailed("test a::one ... FAILED\r")).toBe("a::one");
    expect(parseFailed("test a::one ... FAILED <0.012s>")).toBe("a::one");
    expect(parseFailed("test a::one ... ok")).toBeUndefined();
    expect(parseFailed("    a::one")).toBeUndefined();
  });
});

describe("the known flakes' retry", () => {
  const toml = `[profile.default]
default-filter = "not test(=slow::one)"

[[profile.default.overrides]]
filter = "test(=fsevents::one)"
test-group = "fsevents"

[[profile.default.overrides]]
filter = """
    test(=a::flaky)
#  | test(=d::commented_out)
  | test(=b::flaky)
"""
retries = 1

[[profile.default.overrides]]
filter = "test(=e::no_retries)"
retries = 0

[[profile.second.overrides]]
filter = "test(=c::other_profile)"
retries = 1
`;

  it("retries the tests the default profile's overrides with retries name, and no comment's or other filter's", () => {
    expect([...retriedTests(toml)]).toEqual(["a::flaky", "b::flaky"]);
  });

  const retried = new Set(["a::flaky", "b::flaky"]);
  const result = (failed) => ({ passed: 5, failed, ignored: 0, measured: 0 });
  it.each([
    ["every failure a known flake", { code: 101, failed: ["a::flaky", "b::flaky"], result: result(2) }, ["a::flaky", "b::flaky"]],
    ["a failure no override names", { code: 101, failed: ["a::flaky", "c::real"], result: result(2) }, undefined],
    ["a crash", { code: null, failed: ["a::flaky"], result: undefined }, undefined],
    ["a failure the output did not name", { code: 101, failed: ["a::flaky"], result: result(2) }, undefined],
    ["a pass", { code: 0, failed: [], result: result(0) }, undefined],
  ])("after %s", (_, outcome, expected) => {
    expect(flakesToRetry(outcome, retried)).toEqual(expected);
  });
});
