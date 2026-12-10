import { mkdtemp, realpath } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, beforeAll, expect, it } from "vitest";
import { runRerail } from "../../test/support/cli.js";
import { gitRepository } from "../../test/support/git.js";
import { removeFolder } from "../../test/support/platform/remove-folder.js";

let root: string;
let checkout: string;

beforeAll(async () => {
  root = await realpath(await mkdtemp(join(tmpdir(), "rerail-status-")));
  checkout = await gitRepository(root, "gamma", "https://example.invalid/team/gamma.git");
});

afterAll(async () => {
  await removeFolder(root);
});

it("reports the remote's repository when no daemon runs", async () => {
  const stdout = await runRerail(["status"], { cwd: checkout, home: join(root, "home") });
  expect(stdout.split("\n")[0]).toContain("gamma");
});

it("reports the same repository on a second read", async () => {
  const stdout = await runRerail(["status"], { cwd: checkout, home: join(root, "home") });
  expect(stdout.split("\n")[0]).toContain("gamma");
});
