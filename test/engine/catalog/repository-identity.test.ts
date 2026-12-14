import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readdirSync, realpathSync, writeFileSync } from "node:fs";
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
import { refuseFileOperation, watchPublication } from "../../support/platform/durable-writes.js";
import { linkFolder, symlinkOrSkip } from "../../support/platform/links.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";

/** When set, the next `mkdirSync` of a `.rerail` folder loses a race: another process creates it first. */
const race = vi.hoisted(() => ({ armed: false }));
/** A call a case can make fail once. */
type FailingCall = "openSync" | "readSync";
/** When set, the next call it names throws this error, as the system (a code) or a fault (none) would. */
const failing = vi.hoisted(() => ({ next: undefined as { readonly call: FailingCall; readonly error: Error } | undefined }));
vi.mock("node:fs", async importOriginal => {
  const { observingFs } = await import("../../support/platform/durable-writes.js");
  const fs = observingFs(await importOriginal<typeof import("node:fs")>());
  const fail = (call: FailingCall): void => {
    const next = failing.next;
    if (next?.call !== call) return;
    failing.next = undefined;
    throw next.error;
  };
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
  const own = { mkdirSync, openSync, readSync };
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
    failing.next = undefined;
    for (const root of roots.splice(0)) removeFolderSync(root);
  });
  const folder = (): string => {
    const root = realpathSync(mkdtempSync(join(tmpdir(), "rerail-identity-")));
    roots.push(root);
    return root;
  };

  it.each([
    ["a Git clone", [".git", "rerail-repository-id"]],
    ["a folder outside Git", [".rerail", "repository-id"]],
  ] as const)("makes the whole id durable before its name appears for %s", (kind, parts) => {
    const root = folder();
    if (kind === "a Git clone") execFileSync("git", ["init", "-q"], { cwd: root });
    const target = join(root, ...parts);
    const crash = watchPublication(root, target);

    const { cloneId } = resolveCloneId(root);

    expect(crash.publication()?.hadTarget).toBe(false);
    expect(crash.publication()?.recovered?.toString()).toBe(`${cloneId}\n`);
    expect(readCloneId(root)).toBe(cloneId);
  });

  // Nothing in Rerail removes a file left beside the id file later.
  it.for([
    ["writing", "ENOSPC: no space left on device", "write"],
    ["making durable", "EIO: i/o error", "flush"],
  ] as const)("throws a failure while %s a clone's new id and leaves no file of it in .git", ([, message, operation]) => {
    const root = folder();
    execFileSync("git", ["init", "-q"], { cwd: root });
    const gitDir = join(root, ".git");
    const before = readdirSync(gitDir).sort();
    const error = Object.assign(new Error(message), { code: message.slice(0, message.indexOf(":")) });
    refuseFileOperation(gitDir, operation, error);

    expect(() => resolveCloneId(root)).toThrow(error);
    expect(readdirSync(gitDir).sort()).toEqual(before);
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

  it("checks the complete identity file at the byte limit", () => {
    const root = folder();
    mkdirSync(join(root, ".rerail"));
    const path = join(root, ".rerail", "repository-id");
    const id = "short-id".padEnd(128, " ");
    writeFileSync(path, id);
    expect(resolveCloneId(root).cloneId).toBe("short-id");
    for (const suffix of [" ", "trailing-content"]) {
      writeFileSync(path, id + suffix);
      expect(() => resolveCloneId(root)).toThrow(/malformed/u);
    }
  });

  it.skipIf(process.platform === "win32")("rejects a pipe without waiting for a writer", () => {
    const root = folder();
    mkdirSync(join(root, ".rerail"));
    execFileSync("mkfifo", [join(root, ".rerail", "repository-id")]);
    const reader = new URL("../../../src/engine/catalog/repository-identity.ts", import.meta.url);
    const out = execFileSync(process.execPath, ["--import", "tsx", "--input-type=module", "-e", `
      const {resolveCloneId} = await import(process.argv[1]);
      try { resolveCloneId(process.argv[2]); } catch (error) { process.stdout.write(error.message); }
    `, reader.href, root], { encoding: "utf8", timeout: 4000 });
    expect(out).toMatch(/not a regular file/u);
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
