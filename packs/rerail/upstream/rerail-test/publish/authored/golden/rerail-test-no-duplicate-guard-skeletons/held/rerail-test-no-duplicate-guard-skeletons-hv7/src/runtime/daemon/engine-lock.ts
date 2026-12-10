import { loadNativeBinding, type NativeBinding } from "../native/binding.js";

export type LockHolder = { pid: number; startedAt: number };
export type LockHolderAnswer = LockHolder | "no-lock" | "not-asked";

/** The process holding the engine's lock file at `path`, as the OS records it. */
export async function lockHolder(
  path: string,
  binding: () => Pick<NativeBinding, "fileLockHolder"> = loadNativeBinding,
): Promise<LockHolderAnswer> {
  try {
    const native = binding();
    if (native.fileLockHolder === undefined) return "not-asked";
    return (await native.fileLockHolder(path)) ?? "no-lock";
  } catch (error) {
    reportLockHolderFailure(path, error);
    return "not-asked";
  }
}

/** Whether a failure to ask which process holds the lock was reported in this process. */
let lockHolderFailureReported = false;

function reportLockHolderFailure(path: string, error: unknown): void {
  if (lockHolderFailureReported) return;
  lockHolderFailureReported = true;
  const reason = error instanceof Error ? error.message : String(error);
  process.stderr.write(`rerail: the engine could not ask which process holds the lock ${path}, so the engine must prove it holds the capability daemon.json records: ${reason}\n`);
}
