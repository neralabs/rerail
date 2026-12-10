import { vi } from "vitest";

/**
 * Points the user home at `dir` for the current test on every platform:
 * POSIX reads HOME, Windows reads USERPROFILE. Undone by vi.unstubAllEnvs().
 */
export function stubUserHome(dir: string): void {
  vi.stubEnv("HOME", dir);
  vi.stubEnv("USERPROFILE", dir);
}
