/**
 * Gives vitest's own process, where the global setups run (`warm-pack-descriptions.ts` reads every shipped pack there),
 * a user home of its own for the run, so a read that falls back to os.homedir() never reaches the person's profile.
 * Global setups run before any test file, outside a test, so this sets the variables itself and puts them back in its
 * teardown; both are set because os.homedir() reads HOME on POSIX and USERPROFILE on Windows.
 */
import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { removeFolder } from "../../support/platform/remove-folder.js";

export default function setup(): () => Promise<void> {
  const prior = { HOME: process.env.HOME, USERPROFILE: process.env.USERPROFILE };
  const home = mkdtempSync(join(tmpdir(), "rerail-global-setup-home-"));
  process.env.HOME = home;
  process.env.USERPROFILE = home;
  return async () => {
    for (const [name, value] of Object.entries(prior)) {
      if (value === undefined) delete process.env[name];
      else process.env[name] = value;
    }
    await removeFolder(home);
  };
}
