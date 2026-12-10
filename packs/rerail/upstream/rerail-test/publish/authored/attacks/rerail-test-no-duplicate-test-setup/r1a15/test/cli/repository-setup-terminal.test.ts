/** Set-up in a terminal: the person answers each question there. */
import { existsSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";

// Set-up fetches rule packs through the fake environment's store: this repository's TypeScript pack.
// The pack matcher's scan, passed through and watched: a run that must read no code never scans the repository.
const readsRepository = vi.hoisted(() => vi.fn<(root: string) => void>());
vi.mock("../../src/engine/catalog/rule-pack-matcher.js", async (importOriginal) => {
  const actual = await importOriginal<{ scanRepository: (root: string) => unknown }>();
  return { ...actual, scanRepository: (root: string) => (readsRepository(root), actual.scanRepository(root)) };
});
import { runSetup } from "../../src/cli/repository-setup.js";
import { removeInstalledPacks } from "../support/installed-packs.js";
import { fakeSetupEnvironment } from "../support/fake-setup-environment.js";
import { removeFixtures, TS_PACKS, fixture, terminalIo, request, selected, SETUP_TIMEOUT_MS } from "../support/repository-setup.js";

afterEach(async () => {
  readsRepository.mockClear();
  removeInstalledPacks();
  vi.unstubAllEnvs();
  await removeFixtures();
});

describe("set-up in a terminal", { timeout: SETUP_TIMEOUT_MS }, () => {
  it("says yes, starts with the recommended packs, and shows the summary straight away", async () => {
    const setup = await fixture();
    const environment = fakeSetupEnvironment();
    const io = terminalIo(["", "1"]);
    expect(await runSetup(io, request(setup, environment))).toMatchObject({ status: "started" });
    expect(io.left).toEqual([]);
    expect(selected(setup)).toEqual(TS_PACKS);
    expect(existsSync(join(setup.repo, ".rerail"))).toBe(true);
    mkdirSync(join(setup.repo, "src"), { recursive: true });
  });
});
