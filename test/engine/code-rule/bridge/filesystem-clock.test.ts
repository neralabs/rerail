import { mkdirSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";

const { mkdtempSpy } = vi.hoisted(() => ({ mkdtempSpy: vi.fn() }));

vi.mock("node:fs/promises", async (importOriginal) => {
  const actual = await importOriginal<typeof import("node:fs/promises")>();
  return {
    ...actual,
    mkdtemp: (...args: Parameters<typeof actual.mkdtemp>) => {
      mkdtempSpy(...args);
      return actual.mkdtemp(...args);
    },
  };
});

import { filesystemClock } from "../../../../src/engine/code-rule/code-rule-bridge.js";
import { temporaryDirectories } from "../../../support/hook-events.js";

const temporaryDirectory = temporaryDirectories("rerail-fs-clock-");

describe("filesystemClock", () => {
  it("samples the kernel filesystem clock without mkdtemp churn after warmup on POSIX", async () => {
    if (process.platform === "win32") return;
    const root = await temporaryDirectory();
    const probeDir = join(root, "clock-probe");
    mkdirSync(probeDir);

    mkdtempSpy.mockClear();
    const first = await filesystemClock(probeDir);
    expect(Number.isFinite(first)).toBe(true);
    // Probe file is unlinked immediately on creation, leaving zero entries behind.
    expect(readdirSync(probeDir)).toEqual([]);

    const beforeMtime = statSync(probeDir, { bigint: true }).mtimeNs;
    await new Promise(resolveTimer => setTimeout(resolveTimer, 25));
    let latest = first;
    for (let i = 0; i < 10; i += 1) {
      latest = await filesystemClock(probeDir);
    }
    expect(latest - first).toBeGreaterThanOrEqual(10);
    expect(readdirSync(probeDir)).toEqual([]);
    // Zero mkdtemp directory creates/deletes on POSIX: directory mtime stays constant.
    expect(mkdtempSpy).not.toHaveBeenCalled();
    expect(statSync(probeDir, { bigint: true }).mtimeNs).toBe(beforeMtime);
  });
});
