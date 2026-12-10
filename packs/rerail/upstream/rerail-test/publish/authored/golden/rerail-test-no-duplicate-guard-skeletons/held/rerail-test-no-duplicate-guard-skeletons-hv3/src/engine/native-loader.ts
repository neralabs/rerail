import { createRequire } from "node:module";

export interface NativeBinding {
  readonly version: string;
  readonly processStartedAt?: (pid: number) => number | null;
}

const require = createRequire(import.meta.url);

let loadFailureReported = false;

/** Writes the first failure to load the engine to stderr, once per process. */
function reportLoadFailure(error: unknown): void {
  if (loadFailureReported) return;
  loadFailureReported = true;
  const reason = error instanceof Error ? error.message : String(error);
  process.stderr.write(`rerail: the engine could not be loaded: ${reason}\n`);
}

let versionFailureReported = false;

/** Writes the first failure to check the engine's version to stderr, once per process. */
function reportVersionFailure(problem: unknown): void {
  if (versionFailureReported) return;
  versionFailureReported = true;
  const why = problem instanceof Error ? problem.message : String(problem);
  process.stderr.write(`rerail: the engine's version could not be checked: ${why}\n`);
}

export function loadNativeBinding(path = "../../native/rerail.node"): NativeBinding | undefined {
  try {
    return require(path) as NativeBinding;
  } catch (error) {
    reportLoadFailure(error);
    return undefined;
  }
}

export function engineVersionMatches(expected: string, binding: NativeBinding | undefined = loadNativeBinding()): boolean {
  try {
    if (binding === undefined) throw new Error("no engine is loaded");
    return binding.version === expected;
  } catch (error) {
    reportVersionFailure(error);
    return false;
  }
}
