/**
 * How many cores the `.rerail` engine's children may use (`rr-budgets.ts`): Node's `availableParallelism`, except that
 * a Linux cgroup's CPU quota is counted rounded up, where Node rounds it down. A container given 1.5 CPUs is 1 core to
 * Node, and a child on 1 thread leaves the other half CPU idle; on 2 threads the quota throttles the child to the 1.5
 * CPUs it gives, and a pack's first read, CPU-bound, ends about a third sooner.
 */
import { readFileSync } from "node:fs";
import { availableParallelism, cpus } from "node:os";
import { join } from "node:path";

/**
 * The CPU quota, in CPUs, of the cgroup this process runs in, read under `root` (the file system's root; a test's
 * folder): cgroup v2's `cpu.max`, or v1's `cpu.cfs_quota_us` over `cpu.cfs_period_us`, of the cgroup
 * `/proc/self/cgroup` names, else of the hierarchy's root, which is the process's own cgroup in a container that sees
 * only its own. Undefined where there is no quota (`max`, `-1`) or nothing to read (not Linux, no cgroup mounted).
 */
export function cgroupCpuQuota(root = "/"): number | undefined {
  const membership = text(join(root, "proc/self/cgroup"));
  if (membership === undefined) return undefined;
  for (const line of membership.split("\n")) {
    const entry = /^(\d+):([^:]*):(.*)$/u.exec(line.trim());
    if (entry === null) continue;
    const [, hierarchy = "", controllers = "", path = ""] = entry;
    if (hierarchy === "0" && controllers === "") {
      const max = first([join(root, "sys/fs/cgroup", path, "cpu.max"), join(root, "sys/fs/cgroup/cpu.max")]);
      if (max === undefined) continue;
      const [quota, period] = max.trim().split(/\s+/u);
      return ratio(quota, period);
    }
    if (!controllers.split(",").includes("cpu")) continue;
    const folders = [controllers, "cpu"].flatMap(mount => [join(root, "sys/fs/cgroup", mount, path), join(root, "sys/fs/cgroup", mount)]);
    for (const folder of folders) {
      const quota = text(join(folder, "cpu.cfs_quota_us"));
      if (quota !== undefined) return ratio(quota.trim(), text(join(folder, "cpu.cfs_period_us"))?.trim());
    }
  }
  return undefined;
}

/**
 * The cores `available` (Node's `availableParallelism`: the CPUs this process may run on, and a quota's whole CPUs)
 * come to with the CPU quota `quota` rounded up, at most the machine's `online` CPUs. Where the CPUs this process may
 * run on are fewer than the quota's whole CPUs, they bound it, and `available` stands.
 */
export function quotaCores(available: number, quota: number | undefined, online: number): number {
  if (quota === undefined || available < Math.floor(quota)) return available;
  return Math.max(available, Math.min(Math.ceil(quota), online));
}

let cores: number | undefined;

/** `quotaCores` of this process, read once (a cgroup's quota is set when its container starts). */
export function engineCores(): number {
  cores ??= quotaCores(availableParallelism(), process.platform === "linux" ? cgroupCpuQuota() : undefined, cpus().length);
  return cores;
}

/** `quota` CPU-time over `period`, in CPUs, where both are whole numbers above 0: else no quota. */
function ratio(quota: string | undefined, period: string | undefined): number | undefined {
  const [q, p] = [Number(quota), Number(period)];
  return Number.isInteger(q) && Number.isInteger(p) && q > 0 && p > 0 ? q / p : undefined;
}

/** The first of `paths` that reads. */
function first(paths: readonly string[]): string | undefined {
  for (const path of paths) {
    const read = text(path);
    if (read !== undefined) return read;
  }
  return undefined;
}

/** The file at `path` as text, or undefined where it cannot be read. */
function text(path: string): string | undefined {
  try {
    return readFileSync(path, "utf8");
  } catch {
    return undefined;
  }
}
