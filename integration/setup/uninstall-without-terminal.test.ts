/**
 * `rerail install --remove` run by the built CLI from a process with no terminal, as a coding agent's shell, CI or a
 * script runs it: it asks nothing, keeps the data where it is and says so first, and `--delete-data` then removes
 * everything. The question and both answers are driven in-process in `test/cli/setup-cli.test.ts`; this is the real
 * process's check for a terminal. The home holds Rerail's data and no installation, as one does once an uninstall kept
 * it; `RERAIL_MODIFY_PATH=0` keeps the removal off the shell startup files and the Windows user `Path`, and the device
 * secret store is the file one, as every test's is.
 */
import { spawn } from "node:child_process";
import { once } from "node:events";
import { existsSync } from "node:fs";
import { mkdir, mkdtemp, readFile, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { text } from "node:stream/consumers";
import { afterAll, describe, expect, it } from "vitest";
import { ENTRY_POINTS } from "../../src/engine/index.js";
import { removeFolder } from "../../test/support/platform/remove-folder.js";

const folders: string[] = [];

afterAll(async () => {
  await Promise.all(folders.splice(0).map(folder => removeFolder(folder)));
});

/** The built CLI with `args`, stdin the null device and stdout a pipe: no terminal at either end. */
async function rerail(args: readonly string[], env: NodeJS.ProcessEnv): Promise<{ code: number | null; stdout: string; stderr: string }> {
  const child = spawn(process.execPath, [resolve(ENTRY_POINTS.cli), ...args], { env, stdio: ["ignore", "pipe", "pipe"], windowsHide: true });
  const [stdout, stderr, [code]] = await Promise.all([text(child.stdout), text(child.stderr), once(child, "close") as Promise<[number | null]>]);
  return { code, stdout, stderr };
}

describe("rerail install --remove with no terminal", () => {
  it("keeps the data and says so first, and --delete-data removes it", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-uninstall-"));
    folders.push(root);
    const user = join(root, "user");
    const home = join(user, ".rerail");
    await mkdir(home, { recursive: true });
    await writeFile(join(home, "rerail.sqlite"), "rules and history");
    await writeFile(join(home, "consent.json"), "{}");
    const inherited = Object.fromEntries(Object.entries(process.env).filter(([name]) => !name.startsWith("RERAIL_")));
    const env = { ...inherited, HOME: user, USERPROFILE: user, RERAIL_HOME: home, RERAIL_MODIFY_PATH: "0", RERAIL_DEVICE_SECRET_STORE: "file" };

    const kept = await rerail(["install", "--remove"], env);

    expect(kept.code, `${kept.stdout}\n${kept.stderr}`).toBe(0);
    expect(kept.stdout.split("\n")[0]).toBe("Nobody to ask at a terminal, and neither --keep-data nor --delete-data given: the uninstall keeps your data. Run it with --delete-data to remove everything.");
    expect(kept.stdout).toContain(`Kept your data in ${home}:\n  rerail.sqlite: the rules kept on this computer and every repository's history\n`);
    expect(await readFile(join(home, "rerail.sqlite"), "utf8")).toBe("rules and history");

    const deleted = await rerail(["install", "--remove", "--delete-data"], env);

    expect(deleted.code, `${deleted.stdout}\n${deleted.stderr}`).toBe(0);
    expect(deleted.stdout).not.toContain("Nobody to ask");
    expect(existsSync(home)).toBe(false);
  });
});
