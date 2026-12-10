import { loadNativeBinding } from "../native/binding.js";

let warnedAboutStartTime = false;
let warnedAboutImagePath = false;

export function processStartTime(pid: number): number | undefined {
  try {
    return loadNativeBinding().processStartTime?.(pid) ?? undefined;
  } catch (err) {
    if (!warnedAboutStartTime) {
      warnedAboutStartTime = true;
      const msg = err instanceof Error ? err.message : String(err);
      console.error(`rerail: could not read the start time of process ${pid}: ${msg}`);
    }
    return undefined;
  }
}

export function processImagePath(pid: number): string | undefined {
  try {
    return loadNativeBinding().processImagePath?.(pid) ?? undefined;
  } catch (err) {
    if (!warnedAboutImagePath) {
      warnedAboutImagePath = true;
      const msg = err instanceof Error ? err.message : String(err);
      console.error(`rerail: could not read the image path of process ${pid}: ${msg}`);
    }
    return undefined;
  }
}
