import { mkdtemp, mkdir, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, it } from "vitest";
import { readConfig } from "../support/read-config.js";

it("reads the token from the config file", async () => {
  const home = await mkdtemp(join(tmpdir(), "rerail-home-"));
  await mkdir(join(home, ".rerail"), { recursive: true });
  await writeFile(join(home, ".rerail", "config.json"),
    JSON.stringify({ token: "t-1", url: "http://127.0.0.1:0/" }));
  expect((await readConfig(home)).token).toBe("t-1");
});

it("reads the url from the config file", async () => {
  const dir = await mkdtemp(join(tmpdir(), "rerail-home-"));
  await mkdir(join(dir, ".rerail"), { recursive: true });
  await writeFile(join(dir, ".rerail", "config.json"),
    JSON.stringify({ token: "t-1", url: "http://127.0.0.1:0/" }));
  expect((await readConfig(dir)).url).toBe("http://127.0.0.1:0/");
});
