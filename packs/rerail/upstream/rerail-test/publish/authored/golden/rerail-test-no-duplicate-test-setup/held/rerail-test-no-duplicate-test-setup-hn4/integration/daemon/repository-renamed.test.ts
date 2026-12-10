import { mkdtemp, realpath } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, beforeAll, expect, it } from "vitest";
import { readDaemonApi, startDaemon, stopDaemon, type TestDaemon } from "../../test/support/daemon.js";
import { removeFolder } from "../../test/support/platform/remove-folder.js";
import { setUpTestRepository } from "../../test/support/repository-rules.js";
import { gitRepository } from "../../test/support/git.js";

let root: string;
let daemon: TestDaemon;
let checkout: string;

beforeAll(async () => {
  root = await realpath(await mkdtemp(join(tmpdir(), "rerail-renamed-")));
  const home = join(root, "home");
  checkout = setUpTestRepository(await gitRepository(root, "alpha", "https://example.invalid/team/alpha.git"), {}, join(home, "rerail.sqlite"));
  daemon = await startDaemon({ home });
});

afterAll(async () => {
  await stopDaemon(daemon);
  await removeFolder(root);
});

it("names the repository in the dashboard", async () => {
  const page = (await readDaemonApi(daemon, "/api/repository", { checkout })) as { repository: { repositoryKey: string } };
  expect(page.repository.repositoryKey).toContain("alpha");
});
