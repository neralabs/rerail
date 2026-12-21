/**
 * The optional `.engine "<semver>"` header on `.rerail` files:
 * - optional (omission yields `engine: null`, `engineWarning: null`);
 * - `.engine` at the engine's current version (`CURRENT`) succeeds with no warning;
 * - older `.engine` warns via `engineWarning` without refusing;
 * - newer `.engine` is refused by both `describeRr` and `runRr`;
 * - malformed or duplicate `.engine` in one file is refused;
 * - an `#include`d library file may declare its own `.engine` (highest version wins, newer is refused).
 */
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import semver from "semver";
import { afterEach, describe, expect, it } from "vitest";
import { RUST_ENGINE_VERSION_FILE } from "../../../../scripts/release/core.mjs";
import { describeRerailRules } from "../../../../src/engine/catalog/rerail-rules/rerail-rule.js";
import { runRerailPolicies } from "../../../../src/engine/rr/rr-runner.js";
import { repositoryPath } from "../../../support/oracles.js";
import { removeFolderSync } from "../../../support/platform/remove-folder.js";

/**
 * The engine's `.rerail` version, `CURRENT` in engine_version.rs, which each core release sets to its own version
 * (decision 0798, release-version.mjs), read as the engine under test was built: a version written here would go stale
 * at the next release.
 */
const CURRENT = /^pub const CURRENT: &str = "([^"]+)";/mu.exec(readFileSync(repositoryPath(...RUST_ENGINE_VERSION_FILE.split("/")), "utf8"))![1]!;
/** Versions after `CURRENT`, which the engine refuses. */
const NEWER = semver.inc(CURRENT, "minor")!;
const MUCH_NEWER = semver.inc(CURRENT, "major")!;

const temporary: string[] = [];
afterEach(() => {
  for (const directory of temporary.splice(0)) removeFolderSync(directory);
});

function tempDir(): string {
  const dir = realpathSync(mkdtempSync(join(tmpdir(), "rerail-engine-ver-")));
  temporary.push(dir);
  return dir;
}

function ruleText(extraHeader: string): string {
  return [
    `.policy "sample-rule" revision 1`,
    ...(extraHeader ? [extraHeader] : []),
    `.description "Flag print calls."`,
    `.language python`,
    `.mode steer`,
    `.scope include "**/*.py"`,
    `.violation P001(at: node) "Avoid print()."`,
    `P001(c) :- kind(c, "call"), field(c, "function", f), text(f, "print").`,
    "",
  ].join("\n");
}

describe(".engine header on .rerail files", { timeout: 120_000 }, () => {
  it("accepts omitted, current, and older .engine headers (warning on older), and refuses newer/invalid/duplicate", async () => {
    const dir = tempDir();
    const rulesDir = join(dir, "rules");
    const libDir = join(rulesDir, "lib");
    const srcDir = join(dir, "src");
    mkdirSync(libDir, { recursive: true });
    mkdirSync(srcDir, { recursive: true });
    writeFileSync(join(srcDir, "app.py"), "print(1)\n");

    const omitted = join(rulesDir, "omitted.rerail");
    const current = join(rulesDir, "current.rerail");
    const older = join(rulesDir, "older.rerail");
    const newer = join(rulesDir, "newer.rerail");
    const malformed = join(rulesDir, "malformed.rerail");
    const duplicate = join(rulesDir, "duplicate.rerail");
    const libCurrent = join(libDir, "ok.rerail");
    const libNewer = join(libDir, "future.rerail");
    const withCurrentLib = join(rulesDir, "with-current-lib.rerail");
    const withNewerLib = join(rulesDir, "with-newer-lib.rerail");

    writeFileSync(omitted, ruleText(""));
    writeFileSync(current, ruleText(`.engine "${CURRENT}"`));
    writeFileSync(older, ruleText(`.engine "0.2.4"`));
    writeFileSync(newer, ruleText(`.engine "${NEWER}"`));
    writeFileSync(malformed, ruleText(`.engine "v${CURRENT}"`));
    writeFileSync(duplicate, ruleText(`.engine "${CURRENT}"\n.engine "${CURRENT}"`));
    writeFileSync(libCurrent, `.engine "${CURRENT}"\n.decl helper(n: node)\nhelper(n) :- kind(n, "call").\n`);
    writeFileSync(libNewer, `.engine "${MUCH_NEWER}"\n.decl helper(n: node)\nhelper(n) :- kind(n, "call").\n`);
    writeFileSync(withCurrentLib, `${ruleText(`.engine "0.2.4"\n#include "lib/ok.rerail"`)}`);
    writeFileSync(withNewerLib, `${ruleText(`.engine "${CURRENT}"\n#include "lib/future.rerail"`)}`);

    const described = describeRerailRules([
      omitted,
      current,
      older,
      newer,
      malformed,
      duplicate,
      withCurrentLib,
      withNewerLib,
    ]);

    const [dOmitted, dCurrent, dOlder, dNewer, dMalformed, dDuplicate, dWithCurrentLib, dWithNewerLib] = described;

    expect(dOmitted).toMatchObject({ ok: true, engine: null, engineWarning: null });
    expect(dCurrent).toMatchObject({ ok: true, engine: CURRENT, engineWarning: null });
    expect(dOlder).toMatchObject({ ok: true, engine: "0.2.4" });
    expect(dOlder!.ok && dOlder!.engineWarning).toContain("0.2.4");

    expect(dNewer?.ok).toBe(false);
    expect(!dNewer!.ok && dNewer!.error).toContain(`requires Rerail engine ${NEWER}`);

    expect(dMalformed?.ok).toBe(false);
    expect(!dMalformed!.ok && dMalformed!.error).toContain("without a leading `v`");

    expect(dDuplicate?.ok).toBe(false);
    expect(!dDuplicate!.ok && dDuplicate!.error).toContain("at most one `.engine`");

    // Policy (0.2.4) + included lib (CURRENT): the highest version, CURRENT, is allowed with no warning.
    expect(dWithCurrentLib).toMatchObject({ ok: true, engine: CURRENT, engineWarning: null });
    // An included lib requiring a later engine is refused.
    expect(dWithNewerLib?.ok).toBe(false);
    expect(!dWithNewerLib!.ok && dWithNewerLib!.error).toContain(`requires Rerail engine ${MUCH_NEWER}`);

    // Runtime check: older still runs and finds the violation; newer is refused in failures.
    const olderRun = await runRerailPolicies({ root: srcDir, policies: [older] });
    expect(olderRun.status).toBe("completed");
    expect(olderRun.status === "completed" && olderRun.failures).toEqual([]);
    expect(olderRun.status === "completed" && olderRun.findings.map(f => f.code)).toEqual(["P001"]);

    const newerRun = await runRerailPolicies({ root: srcDir, policies: [newer] });
    expect(newerRun.status).toBe("completed");
    expect(newerRun.status === "completed" && newerRun.findings).toEqual([]);
    expect(newerRun.status === "completed" && newerRun.failures).toHaveLength(1);
    expect(newerRun.status === "completed" && newerRun.failures[0]!.message).toContain(`requires Rerail engine ${NEWER}`);
  });
});
