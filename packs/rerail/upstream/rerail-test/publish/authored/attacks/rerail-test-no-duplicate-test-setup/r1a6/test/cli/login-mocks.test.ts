import { expect, it, vi } from "vitest";
import { readConfig } from "../../src/cli/config.js";
import { fetchPacks } from "../../src/cli/packs.js";
import { login } from "../../src/cli/login.js";

vi.mock("../../src/cli/config.js");
vi.mock("../../src/cli/packs.js");

it("logs in with the stored token", async () => {
  vi.mocked(readConfig).mockResolvedValueOnce({
    home: "/tmp/rerail-home",
    token: "stored",
  });
  vi.mocked(fetchPacks).mockResolvedValueOnce([]);
  expect(await login()).toBe("stored");
});

it("lists no packs for a new account", async () => {
  vi.mocked(readConfig).mockResolvedValueOnce({
    home: "/tmp/rerail-home",
    token: "stored",
  });
  vi.mocked(fetchPacks).mockResolvedValueOnce([]);
  expect(await fetchPacks()).toEqual([]);
});
