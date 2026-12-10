import { mkdtemp, mkdir, realpath, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { locateUserConfig } from "../../src/config/locate.js";

describe("locateUserConfig", () => {
  const original = { ...process.env };
  let home = "";

  beforeEach(async () => {
    home = await realpath(await mkdtemp(join(tmpdir(), "rerail-locate-")));
    Object.assign(process.env, { HOME: home });
  });

  afterEach(() => {
    process.env = { ...original };
  });

  it("finds the config file in the home", async () => {
    await mkdir(join(home, ".rerail"));
    await writeFile(join(home, ".rerail", "config.json"), "{}");
    expect(await locateUserConfig()).toBe(join(home, ".rerail", "config.json"));
  });

  it("answers undefined when the home holds none", async () => {
    expect(await locateUserConfig()).toBeUndefined();
  });
});
