import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { allowedCpus, cgroupCpuQuota, quotaCores } from "../../../src/engine/rr/cpu-quota.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";

const roots: string[] = [];
afterEach(() => {
  for (const root of roots.splice(0)) removeFolderSync(root);
});

/** A file system root holding `files` (path from the root: text), as a container's `/proc` and `/sys/fs/cgroup` read. */
function root(files: Record<string, string>): string {
  const folder = mkdtempSync(join(tmpdir(), "rerail-cpu-quota-"));
  roots.push(folder);
  for (const [path, text] of Object.entries(files)) {
    mkdirSync(dirname(join(folder, path)), { recursive: true });
    writeFileSync(join(folder, path), text);
  }
  return folder;
}

describe("cgroupCpuQuota", () => {
  it.each([
    ["v2, a fractional quota", { "proc/self/cgroup": "0::/\n", "sys/fs/cgroup/cpu.max": "150000 100000\n" }, 1.5],
    ["v2, the process's own cgroup", { "proc/self/cgroup": "0::/kubepods/pod1/ctr\n", "sys/fs/cgroup/kubepods/pod1/ctr/cpu.max": "350000 100000\n", "sys/fs/cgroup/cpu.max": "max 100000\n" }, 3.5],
    ["v2, a host path the container does not see: the hierarchy's root", { "proc/self/cgroup": "0::/kubepods/pod1/ctr\n", "sys/fs/cgroup/cpu.max": "50000 100000\n" }, 0.5],
    ["v2, a parent slice's quota over an unlimited child", { "proc/self/cgroup": "0::/slice/ctr\n", "sys/fs/cgroup/slice/ctr/cpu.max": "max 100000\n", "sys/fs/cgroup/slice/cpu.max": "250000 100000\n", "sys/fs/cgroup/cpu.max": "max 100000\n" }, 2.5],
    ["v2, the lowest quota on the way up", { "proc/self/cgroup": "0::/slice/ctr\n", "sys/fs/cgroup/slice/ctr/cpu.max": "300000 100000\n", "sys/fs/cgroup/slice/cpu.max": "150000 100000\n" }, 1.5],
    ["v2, no quota", { "proc/self/cgroup": "0::/\n", "sys/fs/cgroup/cpu.max": "max 100000\n" }, undefined],
    ["v1, a fractional quota", { "proc/self/cgroup": "12:memory:/ctr\n4:cpu,cpuacct:/ctr\n", "sys/fs/cgroup/cpu,cpuacct/ctr/cpu.cfs_quota_us": "150000\n", "sys/fs/cgroup/cpu,cpuacct/ctr/cpu.cfs_period_us": "100000\n" }, 1.5],
    ["v1, mounted as cpu", { "proc/self/cgroup": "4:cpu,cpuacct:/ctr\n", "sys/fs/cgroup/cpu/cpu.cfs_quota_us": "200000\n", "sys/fs/cgroup/cpu/cpu.cfs_period_us": "100000\n" }, 2],
    ["v1, a parent's quota over an unlimited child", { "proc/self/cgroup": "4:cpu,cpuacct:/slice/ctr\n", "sys/fs/cgroup/cpu,cpuacct/slice/ctr/cpu.cfs_quota_us": "-1\n", "sys/fs/cgroup/cpu,cpuacct/slice/ctr/cpu.cfs_period_us": "100000\n", "sys/fs/cgroup/cpu,cpuacct/slice/cpu.cfs_quota_us": "150000\n", "sys/fs/cgroup/cpu,cpuacct/slice/cpu.cfs_period_us": "100000\n" }, 1.5],
    ["v1, no quota", { "proc/self/cgroup": "4:cpu,cpuacct:/\n", "sys/fs/cgroup/cpu,cpuacct/cpu.cfs_quota_us": "-1\n", "sys/fs/cgroup/cpu,cpuacct/cpu.cfs_period_us": "100000\n" }, undefined],
    ["hybrid: v1's cpu controller where v2 has no cpu.max", { "proc/self/cgroup": "0::/ctr\n4:cpu,cpuacct:/ctr\n", "sys/fs/cgroup/cpu,cpuacct/ctr/cpu.cfs_quota_us": "250000\n", "sys/fs/cgroup/cpu,cpuacct/ctr/cpu.cfs_period_us": "100000\n" }, 2.5],
    ["no cgroup at all", {}, undefined],
  ] as const)("%s", (_name, files, quota) => {
    expect(cgroupCpuQuota(root(files))).toBe(quota);
  });
});

describe("allowedCpus", () => {
  it.each([
    ["a range", "Cpus_allowed_list:\t0-1\n", 2],
    ["ranges and single CPUs", "Name:\tnode\nCpus_allowed:\tff\nCpus_allowed_list:\t0-3,6,8-9\nMems_allowed_list:\t0\n", 7],
    ["one CPU", "Cpus_allowed_list:\t0\n", 1],
    ["nothing to read", undefined, undefined],
  ] as const)("%s", (_name, status, count) => {
    expect(allowedCpus(root(status === undefined ? {} : { "proc/self/status": status }))).toBe(count);
  });
});

describe("quotaCores", () => {
  it.each([
    ["a fractional quota rounded up, where Node rounds it down", 1, 1.5, 2, 2],
    ["a larger fractional quota", 3, 3.5, 4, 4],
    ["a whole quota as it is", 2, 2, 8, 2],
    ["no quota", 8, undefined, 8, 8],
    ["a quota under one CPU", 1, 0.5, 4, 1],
    ["the CPUs the process may run on, as many as the quota's whole CPUs, bound it", 1, 1.5, 1, 1],
    ["the CPUs the process may run on, fewer than the quota's whole CPUs, bound it", 2, 3.5, 2, 2],
    ["the online CPUs, fewer than a quota above them, bound it", 4, 6, 4, 4],
  ] as const)("%s", (_name, available, quota, allowed, cores) => {
    expect(quotaCores(available, quota, allowed)).toBe(cores);
  });
});
