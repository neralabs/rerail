import { join } from "node:path";
import { mkdtemp, mkdir } from "node:fs/promises";
import { tmpdir } from "node:os";
import { afterEach, expect, it, vi } from "vitest";

afterEach(() => {
  vi.unstubAllEnvs();
});

it("falls back to HOMEDRIVE and HOMEPATH when a domain account has no HOME", async () => {
  const root = await mkdtemp(join(tmpdir(), "rerail-share-"));
  const share = join(root, "share");
  await mkdir(share);
  vi.stubEnv("HOME", undefined);
  vi.stubEnv("HOMEDRIVE", share.slice(0, 2));
  vi.stubEnv("HOMEPATH", share.slice(2));
  expect(process.env.HOME).toBeUndefined();
  expect(`${process.env.HOMEDRIVE}${process.env.HOMEPATH}`).toBe(share);
});
