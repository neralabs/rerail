/**
 * bandit-b101-assert-used (on by default, steer) must not report test code. Bandit's default configuration skips no
 * file, so its B101 reports every pytest `assert`, where `assert` is the idiom; Bandit users skip B101 for tests. The
 * port excludes `tests/` directories and `test_*.py`, `*_test.py` and `conftest.py` files at any depth, and still
 * reports every other file, including a library's own `test/` package (django/test/), a Django app's `tests.py` and
 * names that only resemble a test file.
 *
 * Each case is one path holding the same assert on line 2; the test asserts whether the shipped rule reports it.
 */
import { describe, expect, it } from "vitest";
import { PACK_RULE_TIMEOUT, packRuleFindings, startOf } from "../../../support/engine/pack-rerail-rule.js";

const RULE_ID = "bandit-b101-assert-used";

/** The sorted 1-based lines the rule reports in a file at `path` holding one assert on line 2. */
async function reportedLines(path: string): Promise<number[]> {
  const findings = await packRuleFindings("python", RULE_ID, [{ path, source: "def check(user):\n    assert user.is_admin\n" }]);
  return findings.map(finding => startOf(finding)[0]).sort((a, b) => a - b);
}

/** Test code, where `assert` is the idiom: not reported. */
const SKIPPED: readonly string[] = [
  "tests/test_users.py",
  "tests/helpers.py",
  "tests/unit/models/factories.py",
  "pkg/tests/test_users.py",
  "src/pkg/tests/fixtures/data.py",
  "test_users.py",
  "src/pkg/test_users.py",
  "users_test.py",
  "src/pkg/users_test.py",
  "conftest.py",
  "tests/conftest.py",
  "src/pkg/conftest.py",
];

/** Source code, including names that only resemble test code: reported. */
const REPORTED: readonly string[] = [
  "app/checks.py",
  "src/pkg/users.py",
  "app/tests.py",
  "django/test/client.py",
  "src/testing_utils.py",
  "src/pkg/testing/helpers.py",
  "src/tests_helpers.py",
  "src/pkg/contest.py",
  "src/pkg/latest.py",
  "src/pkg/attest_users.py",
  "src/protests/views.py",
];

describe(RULE_ID, { timeout: PACK_RULE_TIMEOUT }, () => {
  it.each(SKIPPED)("skips %s", async path => {
    expect(await reportedLines(path)).toEqual([]);
  });

  it.each(REPORTED)("reports %s", async path => {
    expect(await reportedLines(path)).toEqual([2]);
  });
});
