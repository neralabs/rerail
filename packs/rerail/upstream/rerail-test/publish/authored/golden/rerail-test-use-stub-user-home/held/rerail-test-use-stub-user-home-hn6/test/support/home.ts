import { vi } from "vitest";

/** Moves the user's home to `dir` on every platform: Node reads HOME on POSIX and USERPROFILE on Windows. */
export function stubUserHome(dir: string): void {
  vi.stubEnv("HOME", dir);
  vi.stubEnv("USERPROFILE", dir);
}
