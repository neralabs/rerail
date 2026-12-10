import { afterEach, describe, expect, it, vi } from "vitest";
import { mkdir, mkdtemp, realpath, unlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { nodeForChildren, pinnedNodePath } from "../../../src/engine/node/node-path.js";
import { LAUNCHER_DIR } from "../../../src/engine/storage/rerail-home.js";
import { linkFolder, symlinkOrSkip } from "../../support/platform/links.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const directories: string[] = [];

afterEach(async () => {
  vi.restoreAllMocks();
  await Promise.all(directories.splice(0).map(directory => removeFolder(directory)));
});

/** A Homebrew prefix holding `<formula>` at `version` in its Cellar; the keg's node is returned. */
async function keg(prefix: string, formula: string, version: string): Promise<string> {
  const node = join(prefix, "Cellar", formula, version, "bin", "node");
  await mkdir(dirname(node), { recursive: true });
  await writeFile(node, "", { mode: 0o755 });
  await mkdir(join(prefix, "opt"), { recursive: true });
  linkFolder(join("..", "Cellar", formula, version), join(prefix, "opt", formula));
  return node;
}

async function homebrew(): Promise<string> {
  const prefix = await realpath(await mkdtemp(join(tmpdir(), "rerail-node-path-")));
  directories.push(prefix);
  await mkdir(join(prefix, "bin"));
  return prefix;
}

/**
 * Homebrew runs on macOS and Linux only, so pinnedNodePath reads only its `/`-separated keg paths and records any
 * Windows node as it is. The two tests that link a keg into bin or opt would otherwise run wherever Windows lets the
 * process make symbolic links (an elevated CI runner) and expect a Homebrew link that Windows never has.
 */
const noHomebrew = process.platform === "win32";

describe("pinnedNodePath", () => {
  it.skipIf(noHomebrew)("records Homebrew's node by the link brew upgrade keeps, not its versioned keg", async context => {
    const prefix = await homebrew();
    const node = await keg(prefix, "node", "26.5.0");
    symlinkOrSkip(context, join("..", "Cellar", "node", "26.5.0", "bin", "node"), join(prefix, "bin", "node"), "file");
    expect(pinnedNodePath(node)).toBe(join(prefix, "bin", "node"));
  });

  it.skipIf(noHomebrew)("records a formula Homebrew does not link into bin by its opt link", async context => {
    const prefix = await homebrew();
    const linked = await keg(prefix, "node", "26.5.0");
    symlinkOrSkip(context, linked, join(prefix, "bin", "node"), "file");
    const node = await keg(prefix, "node@24", "24.22.1");
    expect(pinnedNodePath(node)).toBe(join(prefix, "opt", "node@24", "bin", "node"));
  });

  it("keeps the keg where no Homebrew link reaches it, and any other node as it is", async () => {
    const prefix = await homebrew();
    const node = join(prefix, "Cellar", "node", "26.5.0", "bin", "node");
    await mkdir(dirname(node), { recursive: true });
    await writeFile(node, "", { mode: 0o755 });
    expect(pinnedNodePath(node)).toBe(node);
    const nvm = join(prefix, ".nvm", "versions", "node", "v24.22.1", "bin", "node");
    expect(pinnedNodePath(nvm)).toBe(nvm);
  });
});

/**
 * The node a process starts its children with. Homebrew's cleanup after `brew upgrade` deletes the versioned keg a
 * running daemon's `process.execPath` names; every child started from that path then failed with `spawn … ENOENT`
 * until the daemon restarted.
 */
describe("nodeForChildren", () => {
  it("is this process's own node while its binary is there", () => {
    expect(nodeForChildren({ execPath: process.execPath, startedOn: process.execPath, home: tmpdir(), env: { PATH: "" } })).toEqual({ node: process.execPath });
  });

  it.skipIf(noHomebrew)("is the Homebrew link the process started on once brew upgrade's cleanup removed the keg it runs from", async context => {
    const prefix = await homebrew();
    const kegOf = (version: string): string => join(prefix, "Cellar", "node@24", version);
    const started = join(kegOf("24.21.0"), "bin", "node");
    await mkdir(dirname(started), { recursive: true });
    symlinkOrSkip(context, process.execPath, started, "file");
    await mkdir(join(prefix, "opt"));
    linkFolder(join("..", "Cellar", "node@24", "24.21.0"), join(prefix, "opt", "node@24"));
    const startedOn = pinnedNodePath(started);
    expect(startedOn).toBe(join(prefix, "opt", "node@24", "bin", "node"));

    // brew upgrade installs the next version and moves the formula's link to it; its cleanup removes the old keg.
    const next = join(kegOf("24.22.0"), "bin", "node");
    await mkdir(dirname(next), { recursive: true });
    symlinkOrSkip(context, process.execPath, next, "file");
    await unlink(join(prefix, "opt", "node@24"));
    linkFolder(join("..", "Cellar", "node@24", "24.22.0"), join(prefix, "opt", "node@24"));
    await removeFolder(kegOf("24.21.0"));

    expect(nodeForChildren({ execPath: started, startedOn, home: join(prefix, "no-home"), env: { PATH: "" } })).toEqual({ node: startedOn });
  });

  it("is the node the rerail launcher records where the node the process started on is gone", async () => {
    const folder = await homebrew();
    const home = join(folder, "home");
    await mkdir(join(home, LAUNCHER_DIR), { recursive: true });
    // The launcher's line that records the node set-up ran on, as `launcherRecordedNode` reads it.
    const [launcher, record] = process.platform === "win32" ? ["rerail.cmd", `set "RERAIL_NODE=${process.execPath}"\r\n`] : ["rerail", `NODE='${process.execPath}'\n`];
    await writeFile(join(home, LAUNCHER_DIR, launcher), record);
    const gone = join(folder, ".nvm", "versions", "node", "v24.0.0", "bin", "node");
    expect(nodeForChildren({ execPath: gone, startedOn: gone, home, env: { PATH: "" } })).toEqual({ node: process.execPath });
  });

  it("says what to do where no node is left, on the process's error output once", async () => {
    // A fresh module: it says so once in a process.
    vi.resetModules();
    const fresh = await import("../../../src/engine/node/node-path.js");
    const said = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    const folder = await homebrew();
    const gone = join(folder, "Cellar", "node@24", "24.21.0", "bin", "node");
    const search = { execPath: gone, startedOn: gone, home: join(folder, "home"), env: { PATH: "" } };
    const missing = `the Node this Rerail process runs on, ${gone}, is gone, as an upgrade of Node removes the version it replaced, and no other node was found in its place. Put Node 24 or newer first on PATH, run rerail install --refresh, then rerail daemon stop: the daemon starts again on that Node with a coding agent's next event, or with rerail daemon start`;
    expect(fresh.nodeForChildren(search)).toEqual({ missing });
    expect(fresh.nodeForChildren(search)).toEqual({ missing });
    expect(said.mock.calls).toEqual([[`rerail: ${missing}\n`]]);
  });

  // A node that `--version` answers for is a program of its own; on Windows only a `.exe` is found on PATH.
  it.skipIf(process.platform === "win32")("passes over a node older than Rerail runs on", async () => {
    vi.spyOn(process.stderr, "write").mockReturnValue(true);
    const folder = await homebrew();
    const old = join(folder, "old", "node");
    await mkdir(dirname(old));
    await writeFile(old, "#!/bin/sh\necho v22.12.0\n", { mode: 0o755 });
    const gone = join(folder, "Cellar", "node@24", "24.21.0", "bin", "node");
    const found = nodeForChildren({ execPath: gone, startedOn: gone, home: join(folder, "home"), env: { PATH: dirname(old) } });
    expect(found).toEqual({ missing: expect.stringContaining(`and none of ${old} runs as Node 24 or newer in its place.`) });
  });
});
