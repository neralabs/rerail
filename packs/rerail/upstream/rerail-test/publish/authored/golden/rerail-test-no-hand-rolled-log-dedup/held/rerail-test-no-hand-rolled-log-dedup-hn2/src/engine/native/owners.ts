import { loadNativeBinding } from "./native.js";

export function readPathOwners(paths: readonly string[]): boolean | undefined {
  if (process.platform !== "win32") return undefined;
  try {
    const binding = loadNativeBinding();
    if (binding.pathsOwnedByCurrentUser === undefined) return undefined;
    return binding.pathsOwnedByCurrentUser([...paths]);
  } catch (error) {
    const reason = error instanceof Error ? error.message : String(error);
    process.stderr.write(`rerail: the engine could not read path owners: ${reason}\n`);
    return undefined;
  }
}
