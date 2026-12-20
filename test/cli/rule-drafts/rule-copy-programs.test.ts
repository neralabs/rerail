import { execFileSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, expect, it, vi } from "vitest";
import { runRuleDraftCommand } from "../../../src/cli/rule-draft.js";
import { expectStoredProgram } from "../../engine/rr/support/stored-program.js";
import { installPackDirectory } from "../../support/installed-packs.js";
import { fixturesPath } from "../../support/oracles.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { setUpTestRepository } from "../../support/repository-rules.js";

const home = realpathSync(mkdtempSync(join(tmpdir(), "rerail-rr-copy-")));
afterAll(() => removeFolder(home));

async function run(action: "show" | "add", args: string[]) {
  let stdout = "";
  let stderr = "";
  const exit = await runRuleDraftCommand(action, args, () => "usage", { stdout: { write: text => (stdout += text) }, stderr: { write: text => (stderr += text) } });
  return { exit, stdout, stderr };
}

// Reading a `.rerail` rule starts the runner's child, which takes seconds on a loaded machine.
it("prepares the programs of the repository a copy of a pack's rule is added to, and none for an edit of the copy", { timeout: 120_000 }, async () => {
  vi.stubEnv("RERAIL_HOME", home);
  const pack = join(home, "rr-sample");
  cpSync(fixturesPath("packs", "rr-sample"), pack, { recursive: true });
  installPackDirectory(pack, "rr-sample");
  const repo = join(home, "repo");
  mkdirSync(repo);
  execFileSync("git", ["init", "-q", "-b", "main"], { cwd: repo });
  setUpTestRepository(repo, { packs: ["rr-sample"] });
  const file = join(home, "print-call.rerail");
  try {
    writeFileSync(file, (await run("show", ["rr-sample-print-call", "--repo", repo])).stdout.replace("Use logging instead of print.", "Log it instead."));
    const copy = await run("add", [file, "--repo", repo]);
    expect(copy.exit).toBe(0);
    await expectStoredProgram(repo);
    expect(copy.stderr.split("\n")).toEqual([
      `Preparing pack rules for ${repo}…`, expect.stringMatching(/^Pack rule preparation took (?:\d+ min(?: \d+ s)?|\d+ s)\.$/u), "",
    ]);
    writeFileSync(file, (await run("show", ["rr-sample-print-call-copy", "--repo", repo])).stdout.replace("Log it instead.", "Log it, never print."));
    expect(await run("add", [file, "--repo", repo])).toMatchObject({ exit: 0, stderr: "" });
  } finally {
    vi.unstubAllEnvs();
  }
});
