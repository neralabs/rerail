import { loadNativeBinding } from "./native.js";

const reportedCauses: Map<string, true> = new Map();

function warnOnceFor(feature: string, error: unknown): void {
  const reason = error instanceof Error ? error.message : String(error);
  const key = `${feature}:${reason}`;
  if (reportedCauses.get(key)) return;
  reportedCauses.set(key, true);
  process.stderr.write(`rerail: the engine cannot ${feature}: ${reason}\n`);
}

export function engineSupportsSparse(): boolean {
  try {
    return loadNativeBinding().health().sparse === true;
  } catch (error) {
    warnOnceFor("report sparse checkout support", error);
    return false;
  }
}

export function engineSupportsFsmonitor(): boolean {
  try {
    return loadNativeBinding().health().fsmonitor === true;
  } catch (error) {
    warnOnceFor("report fsmonitor support", error);
    return false;
  }
}
