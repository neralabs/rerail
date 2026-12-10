import { defineConfig } from "vitest/config";

// The release journeys (journeys/README.md): `*.journey.ts` files, which `vitest.config.ts` leaves out. Each journey
// builds a sandbox with its own home, so no setup file points the home at a shared one.
export default defineConfig({
  test: {
    include: ["journeys/**/*.journey.ts"],
    exclude: ["**/node_modules/**", ".worktrees/**", ".claude/**"],
    pool: "forks",
    testTimeout: 600_000,
    env: { RERAIL_AUTOSTART: "0", BROWSER: "none" },
  },
});
