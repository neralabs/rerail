import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { refreshPacksForCore, runPacksCommand } from "../../../src/cli/packs-cli.js";
import { openRerailDatabase, recordCheckout, setUpRepository } from "../../../src/engine/index.js";
import { runNpm } from "../../../src/runtime/index.js";
import { installPackDirectory, linkingPackStore, thirdPartyPack } from "../../support/installed-packs.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";

vi.mock("../../../src/runtime/npm.js", { spy: true });
const NAME = "@acme/rerail-pack-checks";
const versions = ["1.0.0", "1.1.0", "1.2.0", "1.3.0-canary.1"];
const homes: string[] = [];
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllEnvs();
  for (const home of homes.splice(0)) removeFolderSync(home);
});

function fixture(target: string) {
  const home = mkdtempSync(join(tmpdir(), "rerail-cli-refresh-"));
  homes.push(home);
  const repo = join(home, "repo");
  mkdirSync(join(repo, ".rerail"), { recursive: true });
  execFileSync("git", ["init", "-q", repo]);
  // A direct install's invoking core, not a different managed version, must check the updated packs.
  mkdirSync(join(home, "current"));
  writeFileSync(join(home, "current", "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "0.2.7" }));
  const old = thirdPartyPack(join(home, "source"), NAME, "checks", "1.0.0", ">=0.2.1");
  const next = thirdPartyPack(join(home, "source"), NAME, "checks", target, ">=0.3.0");
  installPackDirectory(old, NAME, home, "1.0.0");
  const store = { ...linkingPackStore(home, { [NAME]: next }), coreVersion: "0.3.4" };
  const db = openRerailDatabase(join(home, "rerail.sqlite"));
  const { repositoryKey } = recordCheckout(db, repo, "person");
  setUpRepository(db, repositoryKey, {
    packs: [{ packId: "checks", folder: "app" }],
    settings: [{ owner: { kind: "repository", repositoryKey }, folder: "app", targetKind: "rule", targetId: "checks-pass-statement", on: false, mode: "log", config: { example: true } }],
  });
  const before = { attachments: db.$client.prepare("SELECT * FROM rule_attachments").all(), settings: db.$client.prepare("SELECT * FROM rule_settings").all() };
  const stdout: string[] = [];
  const stderr: string[] = [];
  vi.spyOn(process.stdout, "write").mockImplementation(chunk => { stdout.push(String(chunk)); return true; });
  vi.spyOn(process.stderr, "write").mockImplementation(chunk => { stderr.push(String(chunk)); return true; });
  vi.spyOn(process, "cwd").mockReturnValue(repo);
  vi.mocked(runNpm).mockImplementation(async args => ({
    stdout: JSON.stringify(args.includes("dist-tags")
      ? { "dist-tags": { latest: "1.1.0", next: "1.2.0", canary: "1.3.0-canary.1" }, versions }
      : versions.map(version => ({ name: NAME, version, peerDependencies: { "@neralabs/rerail": ">=0.3.0" } }))),
    stderr: "",
  }));
  return { home, repo, store, db, before, stdout, stderr };
}

describe("the first-use CLI refresh", () => {
  it.each([
    { checkout: "canary", env: "next", recorded: "latest", restricted: false, target: "1.3.0-canary.1" },
    { checkout: undefined, env: "next", recorded: "latest", restricted: false, target: "1.2.0" },
    { checkout: undefined, env: undefined, recorded: "latest", restricted: false, target: "1.1.0" },
    { checkout: "canary", env: "next", recorded: "latest", restricted: true, target: "1.1.0" },
  ])("preserves channel intent and all attachments/settings: %j", async ({ checkout, env, recorded, restricted, target }) => {
    const { home, repo, store, db, before, stdout, stderr } = fixture(target);
    const state = `${JSON.stringify({ channel: recorded })}\n`;
    writeFileSync(join(home, "update-state.json"), state);
    if (checkout !== undefined) writeFileSync(join(repo, ".rerail", "rerail.json"), JSON.stringify({ core: ">=0.3.3-0", channel: checkout }));
    vi.stubEnv("RERAIL_CHANNEL", env);
    try {
      expect(await refreshPacksForCore(store, restricted), stderr.join("")).toBe(0);
      expect(store.installs).toEqual([[`${NAME}@${target}`]]);
      expect(await refreshPacksForCore(store, restricted), stderr.join("")).toBe(0);
      expect(store.installs).toEqual([[`${NAME}@${target}`]]);
      expect(stdout.join("")).toBe(""); // A JSON scan's stdout stays machine-readable.
      expect(readFileSync(join(home, "update-state.json"), "utf8")).toBe(state);
      expect({ attachments: db.$client.prepare("SELECT * FROM rule_attachments").all(), settings: db.$client.prepare("SELECT * FROM rule_settings").all() }).toEqual(before);
    } finally { db.$client.close(); }
  });

  it("fails visibly offline, retries next invocation, and shares the updater's explicit success receipt", async () => {
    const { store, db, stderr } = fixture("1.1.0");
    try {
      vi.mocked(runNpm).mockRejectedValueOnce(new Error("npm error code ECONNREFUSED"));
      expect(await refreshPacksForCore(store, false)).toBe(1);
      expect(stderr.join("")).toContain("Run `rerail packs update` to try again.");
      expect(await runPacksCommand(["update"], () => "usage", store)).toBe(0);
      vi.mocked(runNpm).mockRejectedValue(new Error("must not check twice"));
      expect(await refreshPacksForCore(store, false)).toBe(0);
      expect(store.installs).toEqual([[`${NAME}@1.1.0`]]);
    } finally { db.$client.close(); }
  });
});
