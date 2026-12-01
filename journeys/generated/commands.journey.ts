/**
 * Command happy paths (`.design-release-journeys.md`, "4b. Command happy paths"): every command the candidate's usage
 * text documents has a case in `commands.ts`: run here in one started sandbox and checked for its exit status and
 * output, run by a journey that already covers it, or exempt with its reason. The usage text is read from the checkout
 * for the list of commands only; the commands run from the installed candidate.
 */
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
import { CORE_PACKAGE } from "../support/candidate-set.js";
import { setUpRerail } from "../support/install.js";
import { cliCommands } from "../support/inventories.js";
import { journeyCandidate } from "../support/run-config.js";
import { createSandbox, type Sandbox } from "../support/sandbox.js";
import { COMMAND_CASES, DRAFT, DRAFT_FILE } from "./commands.js";

const HOSTS = ["claude-code", "codex", "cursor"];
/** npx downloads core and its engine package. */
const SETUP_TIMEOUT_MS = 1_200_000;

describe("every command of the usage text", () => {
  let sandbox: Sandbox | undefined;
  let failed = false;

  const installed = (): Sandbox => {
    if (sandbox === undefined) throw new Error("the sandbox was not set up");
    return sandbox;
  };

  beforeAll(async () => {
    // Failed until set-up finishes: a set-up that throws, or that the hook's timeout cuts short, keeps the sandbox.
    failed = true;
    const candidate = await journeyCandidate();
    sandbox = await createSandbox({ name: "commands" });
    sandbox.registry.setLatest({ [CORE_PACKAGE]: candidate.core, ...candidate.packs });
    await setUpRerail(sandbox, { version: candidate.core, agents: HOSTS });
    writeFileSync(join(sandbox.repo, DRAFT_FILE), JSON.stringify(DRAFT, null, 2));
    failed = false;
  }, SETUP_TIMEOUT_MS);

  afterEach((context) => {
    if (context.task.result?.state === "fail") failed = true;
  });

  afterAll(async () => {
    if (sandbox === undefined) return;
    await sandbox.rerail(["daemon", "stop"]);
    if (failed) console.error(`commands failed; its sandbox is kept at ${sandbox.root}`);
    await sandbox.close({ keepFiles: failed });
  }, 120_000);

  it("has a case for every command", () => {
    const missing = cliCommands().filter((key) => COMMAND_CASES[key] === undefined).map((key) => `no journey case for "rerail ${key}"`);
    expect(missing).toEqual([]);
  });

  // The cases run in the order `commands.ts` lists them, each in the one sandbox.
  for (const [key, each] of Object.entries(COMMAND_CASES)) {
    if (!("run" in each)) continue;
    it(`rerail ${key} runs and prints what it should`, async () => {
      const result = await installed().rerail(each.run);
      expect(result.status, `${result.stdout}\n${result.stderr}`).toBe(each.status);
      await each.check?.(result, installed());
    });
  }
});
