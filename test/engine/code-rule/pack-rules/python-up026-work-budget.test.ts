/**
 * ruff-up026-deprecated-mock-import (packs/python/) must check a long file within its work budget. Its string branch
 * reports `mock.mock` inside a string annotation only where a `mock` import is in the module: an earlier port searched
 * the module for that import from every node in the file before its string check turned the node away, so a file of a
 * few hundred lines ran out of budget and lost its findings.
 *
 * Diagnostic locations and alias behavior match Ruff 0.16.9 (UP026).
 */
import { describe, expect, it } from "vitest";
import { PACK_RULE_TIMEOUT, packRuleFindings, startOf } from "../../../support/engine/pack-rerail-rule.js";

async function check(source: string): Promise<(string | number)[][]> {
  const findings = await packRuleFindings("python", "ruff-up026-deprecated-mock-import", [{ path: "example.py", source }]);
  return findings.map(finding => [finding.code, ...startOf(finding)]).sort();
}

describe("UP026 annotation matching stays within its work budget", { timeout: PACK_RULE_TIMEOUT }, () => {
  it.each([500, 5_000])("finds both violations after %i ordinary calls", async count => {
    expect(await check("row.get('title')\n".repeat(count) + "import mock\nmock.mock.Mock()\n"))
      .toEqual([["UP026", count + 1, 8], ["UP026", count + 2, 1]]);
  });

  it.each(["", "from unittest import mock\nmock.mock.Mock()\n"])("completes a long clean file with suffix %j", async suffix => {
    expect(await check("row.get('title')\n".repeat(5_000) + suffix)).toEqual([]);
  });

  it.each([
    ["import mock\nx: \"mock.mock.Mock\"\n", [["UP026", 501, 8], ["UP026", 502, 5]]],
    ["import mock as m\nx: \"m.mock.Mock\"\n", [["UP026", 501, 8]]],
    ["import mock\nx = \"mock.mock.Mock\"\n", [["UP026", 501, 8]]],
    ["import mock  # noqa: UP026\nmock.mock.Mock()  # noqa: UP026\n", []],
  ])("preserves annotation and suppression behavior for %s", async (suffix, expected) => {
    expect(await check("row.get('title')\n".repeat(500) + suffix)).toEqual(expected);
  });
});
