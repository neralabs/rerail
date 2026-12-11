export function retry(fn, attempts = 3) {
  // Retries are capped at three — TODO: read the cap from settings
  for (let i = 0; i < attempts; i += 1) {
    try {
      return fn();
    } catch {
      continue;
    }
  }
  return undefined;
}
