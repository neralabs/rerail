import { expect, it, vi } from "vitest";
import { readConfig } from "../../src/cli/config.js";
import { fetchPacks } from "../../src/cli/packs.js";
import { describeAccount } from "../../src/cli/account.js";

vi.mock("../../src/cli/config.js");
vi.mock("../../src/cli/packs.js");

it("names the packs of a signed-in account", async () => {
  vi.mocked(readConfig).mockResolvedValueOnce({
    home: "/home/ada/.rerail",
    token: "rr_live_1",
  });
  vi.mocked(fetchPacks).mockResolvedValueOnce(["python", "complexity"]);
  expect(await describeAccount()).toBe("signed in: python, complexity");
});

it("says when a signed-out account has no packs", async () => {
  vi.mocked(readConfig).mockResolvedValueOnce({
    home: "/tmp/empty-home",
    token: undefined,
  });
  vi.mocked(fetchPacks).mockResolvedValueOnce([]);
  expect(await describeAccount()).toBe("signed out");
});
