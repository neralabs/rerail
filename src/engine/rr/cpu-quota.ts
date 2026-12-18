/**
 * How many cores the `.rerail` engine's children may use (`rr-budgets.ts`): Node's `availableParallelism`, except that
 * a Linux cgroup's CPU quota is counted rounded up, where Node rounds it down. A container given 1.5 CPUs is 1 core to
 * Node, and a child on 1 thread leaves the other half CPU idle; on 2 threads the quota throttles the child to the 1.5
 * CPUs it gives instead.
 */
import { readFileSync } from "node:fs";
import { availableParallelism, cpus } from "node:os";
import { join, posix } from "node:path";

/**
 * The CPU quota, in CPUs, of the cgroup this process runs in, read under `root` (the file system's root; a test's
 * folder): the lowest of cgroup v2's `cpu.max`, or of v1's `cpu.cfs_quota_us` over `cpu.cfs_period_us`, over the
 * cgroup `/proc/self/cgroup` names and each cgroup above it up to the hierarchy's root, so a parent slice's quota
 * below the child's is the one rounded up (`quotaCores` never counts fewer cores than Node does, so a quota Node does
 * not see, such as an ancestor's over an unlimited child, lowers nothing). Only the folders mounted under
 * `root/sys/fs/cgroup` are read: in a container that sees only its own cgroup, the hierarchy's root is it, and the
 * host's cgroups above it are out of sight. Undefined where no cgroup on the way has a quota (`max`, `-1`) or there is
 * nothing to read (not Linux, no cgroup mounted).
 */
export function cgroupCpuQuota(root = "/"): number | undefined {
  const membership = text(join(root, "proc/self/cgroup"));
  if (membership === undefined) return undefined;
  for (const line of membership.split("\n")) {
    const entry = /^(\d+):([^:]*):(.*)$/u.exec(line.trim());
    if (entry === null) continue;
    const [, hierarchy = "", controllers = "", path = ""] = entry;
    if (hierarchy === "0" && controllers === "") {
      const quotas = upward(path).map(folder => text(join(root, "sys/fs/cgroup", folder, "cpu.max")));
      if (quotas.every(max => max === undefined)) continue;
      return lowest(quotas.map(max => max?.trim().split(/\s+/u)).map(fields => ratio(fields?.[0], fields?.[1])));
    }
    if (!controllers.split(",").includes("cpu")) continue;
    for (const mount of [controllers, "cpu"]) {
      const folders = upward(path).map(folder => join(root, "sys/fs/cgroup", mount, folder));
      const quotas = folders.map(folder => text(join(folder, "cpu.cfs_quota_us"))?.trim());
      if (quotas.every(quota => quota === undefined)) continue;
      return lowest(folders.map((folder, at) => ratio(quotas[at], text(join(folder, "cpu.cfs_period_us"))?.trim())));
    }
  }
  return undefined;
}

/**
 * How many CPUs this process may run on (`Cpus_allowed_list` of `/proc/self/status` under `root`, as `0-1,4`), or
 * undefined where that cannot be read.
 */
export function allowedCpus(root = "/"): number | undefined {
  const list = /^Cpus_allowed_list:\s*(\S+)\s*$/mu.exec(text(join(root, "proc/self/status")) ?? "")?.[1];
  if (list === undefined) return undefined;
  let count = 0;
  for (const range of list.split(",")) {
    const [from, to = from] = range.split("-").map(Number);
    if (from === undefined || to === undefined || !Number.isInteger(from) || !Number.isInteger(to) || to < from) return undefined;
    count += to - from + 1;
  }
  return count;
}

/**
 * The cores `available` (Node's `availableParallelism`: the CPUs this process may run on, and its own cgroup's quota
 * in whole CPUs) come to with the CPU quota `quota` rounded up: that, capped at the `allowed` CPUs, and never below
 * `available`.
 */
export function quotaCores(available: number, quota: number | undefined, allowed: number): number {
  if (quota === undefined) return available;
  return Math.max(available, Math.min(Math.ceil(quota), allowed));
}

/** How long `engineCores` keeps what it read: the budgets ask on every check, and a resize in place is rare. */
const CORES_KEPT_MS = 10_000;

let kept: { cores: number; at: number } | undefined;

/**
 * `quotaCores` of this process, read again after `CORES_KEPT_MS`, so a quota changed while the daemon runs (a
 * container resized in place) is seen within seconds. The CPUs it may run on are capped by those online too: a
 * virtual machine's affinity mask can list CPUs it may plug in later.
 */
export function engineCores(): number {
  if (process.platform !== "linux") return availableParallelism();
  const now = performance.now();
  if (kept === undefined || now - kept.at >= CORES_KEPT_MS) {
    kept = { cores: quotaCores(availableParallelism(), cgroupCpuQuota(), Math.min(allowedCpus() ?? Infinity, cpus().length || Infinity)), at: now };
  }
  return kept.cores;
}

/** The cgroup `path` and each cgroup above it, up to the hierarchy's root (`/`). */
function upward(path: string): string[] {
  const folders = [];
  for (let folder = posix.normalize(`/${path}`); ; folder = posix.dirname(folder)) {
    folders.push(folder);
    if (folder === "/") return folders;
  }
}

/** The lowest of `quotas`, or undefined where none is set. */
function lowest(quotas: readonly (number | undefined)[]): number | undefined {
  const set = quotas.filter(quota => quota !== undefined);
  return set.length === 0 ? undefined : Math.min(...set);
}

/** `quota` CPU-time over `period`, in CPUs, where both are whole numbers above 0: else no quota. */
function ratio(quota: string | undefined, period: string | undefined): number | undefined {
  const [q, p] = [Number(quota), Number(period)];
  return Number.isInteger(q) && Number.isInteger(p) && q > 0 && p > 0 ? q / p : undefined;
}

/** The file at `path` as text, or undefined where it cannot be read. */
function text(path: string): string | undefined {
  try {
    return readFileSync(path, "utf8");
  } catch {
    return undefined;
  }
}
