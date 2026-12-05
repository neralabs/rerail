import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readdirSync, realpathSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
  normalizeRemoteAddress,
  readCloneId,
  readCloneIdAt,
  readRemoteAddress,
  resolveCloneId,
} from "../../../src/engine/catalog/repository-identity.js";
import { linkFolder, symlinkOrSkip } from "../../support/platform/links.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";

/** When set, the next `mkdirSync` of a `.rerail` folder loses a race: another process creates it first. */
const race = vi.hoisted(() => ({ armed: false }));
/** A call a case can make fail once. */
type FailingCall = "openSync" | "readSync" | "writeFileSync" | "sync";
/** When set, the next call it names throws this error, as the system (a code) or a fault (none) would. */
const failing = vi.hoisted(() => ({ next: undefined as { readonly call: FailingCall; readonly error: Error } | undefined }));
/**
 * A watched call: a sync or a datasync, either of which makes a file's text durable, with the synced file's inode and
 * size at that moment, or a link, with its new name.
 */
type PlacingCall = { readonly call: "sync"; readonly ino: bigint; readonly size: bigint } | { readonly call: "linkSync"; readonly to: string };
/** When set, each `fsyncSync`, `fdatasyncSync` and `linkSync`, in order. */
const placing = vi.hoisted(() => ({ calls: undefined as PlacingCall[] | undefined }));
vi.mock("node:fs", async importOriginal => {
  const fs = await importOriginal<typeof import("node:fs")>();
  const fail = (call: FailingCall): void => {
    const next = failing.next;
    if (next?.call !== call) return;
    failing.next = undefined;
    throw next.error;
  };
  const synced = (descriptor: number): void => {
    const { ino, size } = fs.fstatSync(descriptor, { bigint: true });
    placing.calls?.push({ call: "sync", ino, size });
  };
  const fsyncSync = ((descriptor: number) => {
    fail("sync");
    synced(descriptor);
    fs.fsyncSync(descriptor);
  }) as typeof fs.fsyncSync;
  const fdatasyncSync = ((descriptor: number) => {
    fail("sync");
    synced(descriptor);
    fs.fdatasyncSync(descriptor);
  }) as typeof fs.fdatasyncSync;
  // A write that fails once its file is open: the file is there, without the text.
  const writeFileSync = ((...parameters: Parameters<typeof fs.writeFileSync>) => {
    const [file, , options] = parameters;
    if (failing.next?.call === "writeFileSync") fs.writeFileSync(file, "", options);
    fail("writeFileSync");
    fs.writeFileSync(...parameters);
  }) as typeof fs.writeFileSync;
  const linkSync = ((existingPath: Parameters<typeof fs.linkSync>[0], newPath: Parameters<typeof fs.linkSync>[1]) => {
    placing.calls?.push({ call: "linkSync", to: String(newPath) });
    fs.linkSync(existingPath, newPath);
  }) as typeof fs.linkSync;
  const mkdirSync = ((path: Parameters<typeof fs.mkdirSync>[0], options?: Parameters<typeof fs.mkdirSync>[1]) => {
    if (race.armed && String(path).endsWith(".rerail")) {
      race.armed = false;
      fs.mkdirSync(path, options);
      throw Object.assign(new Error(`EEXIST: file already exists, mkdir '${String(path)}'`), { code: "EEXIST" });
    }
    return fs.mkdirSync(path, options);
  }) as typeof fs.mkdirSync;
  const openSync = ((...parameters: Parameters<typeof fs.openSync>) => {
    fail("openSync");
    return fs.openSync(...parameters);
  }) as typeof fs.openSync;
  const readSync = ((...parameters: Parameters<typeof fs.readSync>) => {
    fail("readSync");
    return fs.readSync(...parameters);
  }) as typeof fs.readSync;
  const own = { mkdirSync, openSync, readSync, writeFileSync, fsyncSync, fdatasyncSync, linkSync };
  return { ...fs, ...own, default: { ...fs, ...own } };
});

describe("normalizeRemoteAddress", () => {
  it("gives the ssh, https and differently cased addresses of one repository the same key", () => {
    const keys = [
      "git@github.com:acme/data-layer.git",
      "https://github.com/acme/data-layer.git",
      "https://github.com/Acme/data-layer",
    ].map(normalizeRemoteAddress);
    expect(keys).toEqual(Array(3).fill("remote:github.com/acme/data-layer"));
  });

  it("drops the user, the port, doubled and trailing slashes", () => {
    expect(normalizeRemoteAddress("ssh://git@github.com:22/acme//data-layer.git/")).toBe("remote:github.com/acme/data-layer");
    expect(normalizeRemoteAddress("https://user:token@gitlab.example.com:8443/team/web/")).toBe("remote:gitlab.example.com/team/web");
  });

  it("reads the scp form as host/path and keeps an ssh Host alias distinct", () => {
    expect(normalizeRemoteAddress("github.com:acme/web.git")).toBe("remote:github.com/acme/web");
    expect(normalizeRemoteAddress("github-work:acme/web")).toBe("remote:github-work/acme/web");
  });

  it("gives no key for a local path, a file URL or a Windows drive path", () => {
    expect(normalizeRemoteAddress("/srv/git/web.git")).toBeUndefined();
    expect(normalizeRemoteAddress("../web")).toBeUndefined();
    expect(normalizeRemoteAddress("file:///srv/git/web.git")).toBeUndefined();
    expect(normalizeRemoteAddress(String.raw`C:\repos\web`)).toBeUndefined();
    expect(normalizeRemoteAddress("C:/repos/web")).toBeUndefined();
  });
});

describe("readRemoteAddress", () => {
  const roots: string[] = [];
  afterEach(() => {
    for (const root of roots.splice(0)) removeFolderSync(root);
  });

  const repository = (...remotes: [string, string][]): string => {
    const root = mkdtempSync(join(tmpdir(), "rerail-remote-"));
    roots.push(root);
    execFileSync("git", ["init", "-q", root]);
    for (const [name, url] of remotes) execFileSync("git", ["-C", root, "remote", "add", name, url]);
    return root;
  };

  it("prefers origin over any other remote", () => {
    const root = repository(["upstream", "https://github.com/acme/upstream.git"], ["origin", "git@git.example.com:acme/web.git"]);
    expect(readRemoteAddress(root)).toEqual({ name: "origin", url: "git@git.example.com:acme/web.git" });
  });

  it("uses the only remote when it is not called origin", () => {
    const root = repository(["upstream", "https://github.com/acme/web.git"]);
    expect(readRemoteAddress(root)).toEqual({ name: "upstream", url: "https://github.com/acme/web.git" });
  });

  it("gives none with two remotes and no origin, or with no remote", () => {
    expect(readRemoteAddress(repository(["a", "https://github.com/acme/a.git"], ["b", "https://github.com/acme/b.git"]))).toBeUndefined();
    expect(readRemoteAddress(repository())).toBeUndefined();
  });
});

describe("clone identity files", () => {
  const roots: string[] = [];
  afterEach(() => {
    placing.calls = undefined;
    failing.next = undefined;
    for (const root of roots.splice(0)) removeFolderSync(root);
  });
  const folder = (): string => {
    const root = realpathSync(mkdtempSync(join(tmpdir(), "rerail-identity-")));
    roots.push(root);
    return root;
  };

  /** Records `root`'s clone id for the first time and checks its id file was synced, holding the whole id, before its link. */
  const expectSyncedBeforeLink = (root: string): void => {
    placing.calls = [];
    const { cloneId, location } = resolveCloneId(root);
    const calls = placing.calls;
    placing.calls = undefined;

    // The calls up to the link that put the id file in place: among them, a sync of that same file holding the whole
    // id. A sync elsewhere, before or after, is not what this case guards.
    const placed = statSync(location.identityPath, { bigint: true });
    const upToLink = calls.slice(0, calls.findIndex(call => call.call === "linkSync" && call.to === location.identityPath) + 1);
    expect(upToLink.at(-1)).toEqual({ call: "linkSync", to: location.identityPath });
    expect(upToLink).toContainEqual({ call: "sync", ino: placed.ino, size: BigInt(Buffer.byteLength(`${cloneId}\n`)) });
    expect(readCloneId(root)).toBe(cloneId);
  };

  // Without the sync, a power cut or system crash just after the link can leave the clone's id file empty, which every
  // reader refuses until the person writes the id back.
  it("syncs a clone's new id file to the disk before it links the file in as the clone's id file", () => {
    const root = folder();
    execFileSync("git", ["init", "-q"], { cwd: root });
    expectSyncedBeforeLink(root);
  });

  it("syncs a folder's new id file outside Git to the disk before it links the file in as .rerail/repository-id", () => {
    expectSyncedBeforeLink(folder());
  });

  // Nothing in Rerail removes a file left beside the id file later.
  it.for([
    ["writeFileSync", "ENOSPC: no space left on device, write"],
    ["sync", "EIO: i/o error, fsync"],
  ] as const)("throws the failure of %s for a clone's new id and leaves no file of it in .git", ([call, message]) => {
    const root = folder();
    execFileSync("git", ["init", "-q"], { cwd: root });
    const error = Object.assign(new Error(message), { code: message.slice(0, message.indexOf(":")) });
    failing.next = { call, error };

    expect(() => resolveCloneId(root)).toThrow(error);
    expect(readdirSync(join(root, ".git")).filter(name => name.startsWith("rerail-repository-id"))).toEqual([]);
  });

  it("refuses an identity that is a symlink, malformed, or kept in a symlinked .rerail, and never follows one", context => {
    const outside = folder();
    writeFileSync(join(outside, "secret"), "git:aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee\n");

    const malformed = folder();
    mkdirSync(join(malformed, ".rerail"));
    writeFileSync(join(malformed, ".rerail", "repository-id"), "../../etc\n");
    expect(readCloneId(malformed)).toBeUndefined();
    expect(() => resolveCloneId(malformed)).toThrow(/malformed/u);

    const linkedDirectory = folder();
    linkFolder(outside, join(linkedDirectory, ".rerail"));
    expect(() => resolveCloneId(linkedDirectory)).toThrow(/not a directory/u);
    expect(readdirSync(outside)).toEqual(["secret"]);

    // Last, since a Windows machine that cannot make a file link skips the rest of the test here.
    const linkedFile = folder();
    mkdirSync(join(linkedFile, ".rerail"));
    symlinkOrSkip(context, join(outside, "secret"), join(linkedFile, ".rerail", "repository-id"));
    expect(readCloneId(linkedFile)).toBeUndefined();
    expect(() => resolveCloneId(linkedFile)).toThrow(/not a regular file/u);
    expect(readdirSync(outside)).toEqual(["secret"]);
  });

  it("creates its identity when another process creates .rerail at the same moment", () => {
    const root = folder();
    race.armed = true;
    const { cloneId } = resolveCloneId(root);
    expect(race.armed).toBe(false);
    expect(resolveCloneId(root).cloneId).toBe(cloneId);
  });

  it("creates a well-formed id once and reads the same id back", () => {
    const root = folder();
    const { cloneId } = resolveCloneId(root);
    expect(cloneId).toMatch(/^[0-9a-f-]{36}$/u);
    expect(resolveCloneId(root).cloneId).toBe(cloneId);
    expect(readCloneId(root)).toBe(cloneId);
  });

  it.for(["git:myproject", "git:42", "git:cafe", "git:deadbeef", "deadbeef-0"])("adopts a clone's rerail.repository-id config value %s, which starts as an id Rerail makes but is none, and reads it back", id => {
    const root = folder();
    execFileSync("git", ["init", "-q"], { cwd: root });
    execFileSync("git", ["config", "rerail.repository-id", id], { cwd: root });
    expect(resolveCloneId(root).cloneId).toBe(id);
    expect(readCloneId(root)).toBe(id);
  });

  it("names the system's code where the id file's open fails for any reason but a link or a folder", () => {
    const path = join(folder(), "id");
    writeFileSync(path, "legacy-id\n");
    failing.next = { call: "openSync", error: Object.assign(new Error(`EMFILE: too many open files, open '${path}'`), { code: "EMFILE" }) };
    expect(readCloneIdAt(path)).toEqual({ kind: "refused", reason: `Rerail repository identity at ${path} cannot be read: EMFILE` });
  });

  it.for(["openSync", "readSync"] as const)("throws on an error with no system code from %s, a fault in Rerail rather than a refused file", call => {
    const path = join(folder(), "id");
    writeFileSync(path, "legacy-id\n");
    const fault = new TypeError("a fault");
    failing.next = { call, error: fault };
    expect(() => readCloneIdAt(path)).toThrow(fault);
    expect(readCloneIdAt(path)).toEqual({ kind: "id", cloneId: "legacy-id" });
  });
});
