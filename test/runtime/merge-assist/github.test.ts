import type { ChildProcess, spawn } from "node:child_process";
import { EventEmitter } from "node:events";
import { chmodSync, mkdtempSync, readFileSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { PassThrough } from "node:stream";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { loopInPlace } from "../../support/platform/links.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";
import {
  createGithubClient,
  GithubError,
  PULL_REQUEST_LIMIT,
  type GithubRepository,
} from "../../../src/runtime/merge-assist/github.js";
import { ghConfigDir, ghSignInStamps, type SignInStamp } from "../../../src/runtime/merge-assist/gh-config.js";

const REPOSITORY: GithubRepository = { host: "github.com", owner: "neralabs", name: "rerail" };
const COMMIT = "ed0e9fcf09b181eb3440042af2cb24e5cc63b722";
const ACCEPT = "Accept: application/vnd.github+json";
const PR_FIELDS = "number,title,url,headRefName,headRefOid,headRepositoryOwner,isCrossRepository,baseRefName,author,isDraft,updatedAt";
const WINDOWS = process.platform === "win32";
/** The file name of a program called `name` on this platform: Windows runs only a file with an extension in PATHEXT. */
const program = (name: string): string => (WINDOWS ? `${name}.exe` : name);
/**
 * How a stopped gh is ended: asked with SIGTERM, or on Windows, which has no signal that asks, its tree ended at once,
 * which for this stand-in (no pid, so no tree to reach) kills it alone.
 */
const STOP_SIGNALS = WINDOWS ? ["SIGKILL"] : ["SIGTERM"];

/** What the fake `gh` does for one invocation. */
interface Reply {
  readonly code?: number;
  readonly stdout?: string | Buffer;
  readonly stderr?: string;
  /** Never exits on its own; only `kill` ends it. */
  readonly hang?: boolean;
  readonly error?: NodeJS.ErrnoException;
}

interface Call {
  readonly command: string;
  readonly args: readonly string[];
  readonly options: { env?: NodeJS.ProcessEnv; shell?: boolean; stdio?: unknown };
  readonly kills: string[];
}

interface FakeGh { readonly spawn: typeof spawn; readonly calls: Call[] }

function fakeGh(reply: (args: readonly string[]) => Reply): FakeGh {
  const calls: Call[] = [];
  const fake = (command: string, args: readonly string[], options: Call["options"]): ChildProcess => {
    const call: Call = { command, args, options, kills: [] };
    calls.push(call);
    const child = new EventEmitter() as EventEmitter & {
      stdout: PassThrough; stderr: PassThrough; exitCode: number | null; signalCode: string | null; kill: (signal: string) => boolean;
    };
    child.stdout = new PassThrough();
    child.stderr = new PassThrough();
    child.exitCode = null;
    child.signalCode = null;
    const close = (code: number | null, signal: string | null): void => {
      if (child.exitCode !== null || child.signalCode !== null) return;
      child.exitCode = code;
      child.signalCode = signal;
      child.stdout.end();
      child.stderr.end();
      setImmediate(() => child.emit("close", code, signal));
    };
    child.kill = (signal: string) => {
      call.kills.push(signal);
      close(null, signal);
      return true;
    };
    const response = reply(args);
    setImmediate(() => {
      if (response.error !== undefined) {
        child.emit("error", response.error);
        return;
      }
      if (response.stdout !== undefined) child.stdout.write(response.stdout);
      if (response.stderr !== undefined) child.stderr.write(response.stderr);
      if (response.hang !== true) close(response.code ?? 0, null);
    });
    return child as unknown as ChildProcess;
  };
  return { spawn: fake as unknown as typeof spawn, calls };
}

let home: string;
let env: NodeJS.ProcessEnv;

beforeEach(() => {
  home = mkdtempSync(join(tmpdir(), "rerail-github-"));
  // The gh PATH finds. The one test that starts it for real rewrites it as a POSIX shell script.
  const gh = join(home, program("gh"));
  writeFileSync(gh, "#!/bin/sh\nexit 0\n");
  chmodSync(gh, 0o755);
  env = {
    PATH: home, ...(WINDOWS ? { PATHEXT: ".exe" } : {}), HOME: home,
    GH_FORCE_TTY: "1", GH_TOKEN_SAMPLE: "kept", GH_ENTERPRISE_TOKEN: "ghe-secret", GITHUB_ENTERPRISE_TOKEN: "ghe-secret-2",
  };
});

afterEach(() => {
  removeFolderSync(home);
});

describe("gh invocation", () => {
  it("runs the resolved gh with an args array, no shell, and prompts, pagers and colour off", async () => {
    const gh = fakeGh(() => ({ stdout: "[]" }));
    await createGithubClient({ env, spawn: gh.spawn }).openPullRequests(REPOSITORY);
    expect(gh.calls).toHaveLength(1);
    const [call] = gh.calls;
    expect(call?.command).toBe(join(home, program("gh")));
    expect(call?.args).toEqual([
      "pr", "list", "--repo=github.com/neralabs/rerail", "--state", "open", "--limit", "200", "--json", PR_FIELDS,
    ]);
    expect(call?.options.shell).toBe(false);
    expect(call?.options.stdio).toEqual(["ignore", "pipe", "pipe"]);
    expect(call?.options.env).toMatchObject({
      GH_PROMPT_DISABLED: "1",
      GH_NO_UPDATE_NOTIFIER: "1",
      NO_COLOR: "1",
      GH_PAGER: "cat",
      GH_TOKEN_SAMPLE: "kept",
      PATH: home,
    });
    expect(call?.options.env?.GH_FORCE_TTY).toBeUndefined();
    expect(call?.options.env?.GH_ENTERPRISE_TOKEN).toBeUndefined();
    expect(call?.options.env?.GITHUB_ENTERPRISE_TOKEN).toBeUndefined();
  });

  it("reads the API only with GET, an explicit host and the GitHub media type", async () => {
    const gh = fakeGh(() => ({ stdout: JSON.stringify({ login: "jdoe" }) }));
    await createGithubClient({ env, spawn: gh.spawn }).readiness({ ...REPOSITORY, host: "github.example.com" });
    expect(gh.calls.map(call => call.args)).toEqual([
      ["auth", "status", "--hostname", "github.example.com"],
      ["api", "--method", "GET", "--hostname", "github.example.com", "-H", ACCEPT, "user"],
    ]);
  });

  it("never passes an Enterprise token, and reads an Enterprise host only through a stored gh login for it", async () => {
    // A remote of github.evil.example makes it a GitHub Enterprise host to Rerail; gh would send GH_ENTERPRISE_TOKEN to it.
    const lookalike = { ...REPOSITORY, host: "github.evil.example" };
    const gh = fakeGh(args => (args[0] === "auth" ? { code: 1, stderr: "You are not logged into any accounts on github.evil.example\n" } : { stdout: "[]" }));
    const client = createGithubClient({ env, spawn: gh.spawn });
    await expect(client.openPullRequests(lookalike)).rejects.toMatchObject({ reason: "failed", message: expect.stringContaining("not signed in to github.evil.example") });
    await expect(client.readiness(lookalike)).resolves.toEqual({ state: "signed-out", login: null, repository: "neralabs/rerail" });
    expect(gh.calls.map(call => call.args[0])).toEqual(["auth", "auth"]);
    for (const call of gh.calls) {
      expect(call.options.env?.GH_ENTERPRISE_TOKEN).toBeUndefined();
      expect(call.options.env?.GITHUB_ENTERPRISE_TOKEN).toBeUndefined();
    }
  });

  it("asks gh auth status once per Enterprise host it reads, and never for github.com", async () => {
    const gh = fakeGh(args => (args[0] === "auth" ? {} : { stdout: "[]" }));
    const client = createGithubClient({ env, spawn: gh.spawn });
    const enterprise = { ...REPOSITORY, host: "github.example.com" };
    await client.openPullRequests(enterprise);
    await client.openPullRequests(enterprise);
    await client.openPullRequests(REPOSITORY);
    expect(gh.calls.map(call => call.args[0])).toEqual(["auth", "pr", "pr", "pr"]);
  });

  it("stops gh that does not answer in time and says so", async () => {
    const gh = fakeGh(() => ({ hang: true }));
    const client = createGithubClient({ env, spawn: gh.spawn, timeoutMs: 20 });
    const error = await client.openPullRequests(REPOSITORY).catch((caught: unknown) => caught);
    expect(error).toBeInstanceOf(GithubError);
    expect(error).toMatchObject({ reason: "timeout" });
    expect(gh.calls[0]?.kills).toEqual(STOP_SIGNALS);
  });

  // gh stands in as a shell script, which Windows does not start without a shell; settling on gh's exit is the same code there.
  it.skipIf(WINDOWS)("answers at its timeout even when a process gh started still holds its output open", async () => {
    const orphanPidFile = join(home, "orphan.pid");
    // A gh wrapper that does not exec: the shell is stopped, the process it started keeps stdout open until cleaned up.
    writeFileSync(join(home, "gh"), `#!/bin/sh\n/bin/sleep 60 &\necho $! > '${orphanPidFile}'\nwait\n`);
    let orphanPid: number | undefined;
    try {
      const error = await createGithubClient({ env, timeoutMs: 300 }).openPullRequests(REPOSITORY).catch((caught: unknown) => caught);
      expect(error).toMatchObject({ reason: "timeout" });
      const pid = Number(readFileSync(orphanPidFile, "utf8").trim());
      orphanPid = pid;
      // The process gh started is still alive and holding stdout open: the client answered without waiting for it.
      expect(() => process.kill(pid, 0)).not.toThrow();
    } finally {
      if (orphanPid !== undefined && Number.isInteger(orphanPid) && orphanPid > 0) {
        try { process.kill(orphanPid, "SIGKILL"); } catch { /* already exited */ }
      }
    }
  });

  it("stops gh that prints more than 4 MiB", async () => {
    const gh = fakeGh(() => ({ stdout: Buffer.alloc(4 * 1024 * 1024 + 1, 0x20), hang: true }));
    const error = await createGithubClient({ env, spawn: gh.spawn }).openPullRequests(REPOSITORY).catch((caught: unknown) => caught);
    expect(error).toMatchObject({ name: "GithubError", reason: "output" });
    expect(gh.calls[0]?.kills).toEqual(STOP_SIGNALS);
  });

  it("refuses an owner, name or host that could change the API path, without running gh", async () => {
    const gh = fakeGh(() => ({ stdout: "[]" }));
    const client = createGithubClient({ env, spawn: gh.spawn });
    const repositories: GithubRepository[] = [
      { ...REPOSITORY, owner: "../neralabs" },
      { ...REPOSITORY, owner: "neralabs/rerail" },
      { ...REPOSITORY, owner: "-neralabs" },
      { ...REPOSITORY, name: ".." },
      { ...REPOSITORY, name: "rerail/contents" },
      { ...REPOSITORY, name: "rerail?ref=main" },
      { ...REPOSITORY, name: "rerail#x" },
      { ...REPOSITORY, host: "github.com/evil" },
      { ...REPOSITORY, host: "-github.com" },
    ];
    for (const repository of repositories) {
      await expect(client.openPullRequests(repository)).rejects.toMatchObject({ reason: "invalid-input" });
      await expect(client.readiness(repository)).resolves.toEqual({ state: "not-github", login: null, repository: null });
    }
    expect(gh.calls).toEqual([]);
  });
});

describe("readiness", () => {
  it("is not-github without a GitHub repository, and runs nothing", async () => {
    const gh = fakeGh(() => ({}));
    await expect(createGithubClient({ env, spawn: gh.spawn }).readiness(null))
      .resolves.toEqual({ state: "not-github", login: null, repository: null });
    expect(gh.calls).toEqual([]);
  });

  it("is missing when gh is not on PATH", async () => {
    const gh = fakeGh(() => ({}));
    const client = createGithubClient({ env: { ...env, PATH: join(home, "nowhere") }, spawn: gh.spawn });
    await expect(client.readiness(REPOSITORY)).resolves.toEqual({ state: "missing", login: null, repository: "neralabs/rerail" });
    await expect(client.openPullRequests(REPOSITORY)).rejects.toMatchObject({ reason: "missing" });
    expect(gh.calls).toEqual([]);
  });

  it("is missing when gh cannot be started", async () => {
    const enoent = Object.assign(new Error("spawn gh ENOENT"), { code: "ENOENT" });
    const gh = fakeGh(() => ({ error: enoent }));
    await expect(createGithubClient({ env, spawn: gh.spawn }).readiness(REPOSITORY))
      .resolves.toMatchObject({ state: "missing" });
  });

  it("is signed-out when gh auth status fails for the host", async () => {
    const gh = fakeGh(() => ({ code: 1, stderr: "You are not logged into any accounts on github.example.com\n" }));
    const repository = { ...REPOSITORY, host: "github.example.com" };
    await expect(createGithubClient({ env, spawn: gh.spawn }).readiness(repository))
      .resolves.toEqual({ state: "signed-out", login: null, repository: "neralabs/rerail" });
    expect(gh.calls.map(call => call.args)).toEqual([["auth", "status", "--hostname", "github.example.com"]]);
  });

  it("is signed-out in each wording gh uses for a host it holds no login for", async () => {
    for (const stderr of [
      "You are not logged into any GitHub hosts. To log in, run: gh auth login\n",
      "You are not logged into any GitHub hosts. Run gh auth login to authenticate.\n",
      "Hostname \"github.example.com\" not found among authenticated GitHub hosts\n",
    ]) {
      const gh = fakeGh(() => ({ code: 1, stderr }));
      await expect(createGithubClient({ env, spawn: gh.spawn }).readiness({ ...REPOSITORY, host: "github.example.com" }), stderr)
        .resolves.toMatchObject({ state: "signed-out" });
    }
  });

  it("is unavailable, not signed-out, when gh auth status fails with a login it could not check", async () => {
    // gh prints this for a rejected token, and for one it could not check because the network failed.
    const stderr = "github.com\n  X Failed to log in to github.com account akim (keyring)\n  - Active account: true\n  - The token in keyring is invalid.\n";
    const gh = fakeGh(() => ({ code: 1, stderr }));
    await expect(createGithubClient({ env, spawn: gh.spawn }).readiness(REPOSITORY))
      .resolves.toEqual({ state: "unavailable", login: null, repository: "neralabs/rerail" });
  });

  it("is unavailable, not signed-out, when gh auth status does not answer in time", async () => {
    const gh = fakeGh(() => ({ hang: true }));
    await expect(createGithubClient({ env, spawn: gh.spawn, timeoutMs: 20 }).readiness(REPOSITORY))
      .resolves.toEqual({ state: "unavailable", login: null, repository: "neralabs/rerail" });
  });

  it("is signed-in with the login GitHub reports for the user", async () => {
    // `gh api --method GET user --jq '{login}'` → {"login":"dlee"}
    const gh = fakeGh(args => (args[0] === "auth" ? { stdout: "github.com\n  ✓ Logged in to github.com account dlee (keyring)\n" } : { stdout: JSON.stringify({ login: "dlee", id: 1, type: "User" }) }));
    await expect(createGithubClient({ env, spawn: gh.spawn }).readiness(REPOSITORY))
      .resolves.toEqual({ state: "signed-in", login: "dlee", repository: "neralabs/rerail" });
    expect(gh.calls[1]?.args).toEqual(["api", "--method", "GET", "--hostname", "github.com", "-H", ACCEPT, "user"]);
  });

  it("stays signed-in without a login when the login is not one", async () => {
    const gh = fakeGh(args => (args[0] === "auth" ? {} : { stdout: JSON.stringify({ login: "evil\u001b[2J" }) }));
    await expect(createGithubClient({ env, spawn: gh.spawn }).readiness(REPOSITORY))
      .resolves.toEqual({ state: "signed-in", login: null, repository: "neralabs/rerail" });
  });
});

describe("the stamp of gh's sign-in", () => {
  it("finds gh's configuration folder in gh's own order on each system", () => {
    expect(ghConfigDir({ GH_CONFIG_DIR: "/c/gh", XDG_CONFIG_HOME: "/x", HOME: "/h" }, "linux")).toBe("/c/gh");
    expect(ghConfigDir({ GH_CONFIG_DIR: "", XDG_CONFIG_HOME: "/x", HOME: "/h" }, "linux")).toBe("/x/gh");
    expect(ghConfigDir({ APPDATA: "/a", HOME: "/h" }, "darwin")).toBe("/h/.config/gh");
    expect(ghConfigDir({ AppData: "C:\\Users\\t\\AppData\\Roaming", USERPROFILE: "C:\\Users\\t" }, "win32")).toBe("C:\\Users\\t\\AppData\\Roaming\\GitHub CLI");
    expect(ghConfigDir({ xdg_config_home: "D:\\cfg", APPDATA: "C:\\Roaming" }, "win32")).toBe("D:\\cfg\\gh");
    expect(ghConfigDir({ UserProfile: "C:\\Users\\t" }, "win32")).toBe("C:\\Users\\t\\.config\\gh");
  });

  it("moves its file part when gh writes, rewrites or removes its hosts file, and holds otherwise", async () => {
    const folder = mkdtempSync(join(tmpdir(), "rerail-gh-config-"));
    try {
      const stamps = ghSignInStamps({ GH_CONFIG_DIR: folder });
      const file = async (): Promise<string> => await stamps().file;
      const hosts = join(folder, "hosts.yml");
      const none = await file();
      // gh auth login writes the file; gh auth switch rewrites it in place, here at the same length.
      writeFileSync(hosts, "github.com:\n    user: akim\n");
      utimesSync(hosts, 1_700_000_000, 1_700_000_000);
      const login = await file();
      writeFileSync(hosts, "github.com:\n    user: jdoe01\n");
      utimesSync(hosts, 1_700_000_001, 1_700_000_001);
      const switched = await file();
      // gh auth logout of the last account leaves the file with no login.
      writeFileSync(hosts, "{}\n");
      const loggedOut = await file();
      expect(new Set([none, login, switched, loggedOut]).size).toBe(4);
      expect(await file()).toBe(loggedOut);
      rmSync(hosts);
      expect(await file()).toBe(none);
    } finally {
      removeFolderSync(folder);
    }
  });

  it("stamps a hosts file it cannot read apart from an absent one and the readable one, and moves again once it can", async () => {
    const folder = mkdtempSync(join(tmpdir(), "rerail-gh-config-"));
    const hosts = join(folder, "hosts.yml");
    try {
      const file = async (): Promise<string> => await ghSignInStamps({ GH_CONFIG_DIR: folder })().file;
      const absent = await file();
      writeFileSync(hosts, "github.com:\n    user: akim\n");
      const readable = await file();
      loopInPlace(hosts);
      const unreadable = await file();
      expect(unreadable).toMatch(/^unreadable:/u);
      expect(new Set([absent, readable, unreadable]).size).toBe(3);
      // Readable again: the file written anew in the link's place.
      rmSync(hosts);
      writeFileSync(hosts, "github.com:\n    user: akim\n");
      const reopened = await file();
      expect([reopened === absent, reopened === unreadable]).toEqual([false, false]);
    } finally {
      removeFolderSync(folder);
    }
  });

  it("tells environments apart by gh's folder and the token variables set, not by their values", () => {
    const environment = (env: NodeJS.ProcessEnv): string => ghSignInStamps(env, "linux", async () => "absent")().environment;
    const shell = environment({ GH_CONFIG_DIR: "/c/gh" });
    const withToken = environment({ GH_CONFIG_DIR: "/c/gh", GH_TOKEN: "a" });
    const withOther = environment({ GH_CONFIG_DIR: "/c/gh", GITHUB_TOKEN: "a" });
    const elsewhere = environment({ GH_CONFIG_DIR: "/d/gh" });
    expect(new Set([shell, withToken, withOther, elsewhere]).size).toBe(4);
    expect(environment({ GH_CONFIG_DIR: "/c/gh", GH_TOKEN: "b" })).toBe(withToken);
    expect(environment({ GH_CONFIG_DIR: "/c/gh", GITHUB_TOKEN: "" })).toBe(shell);
    expect(environment({ XDG_CONFIG_HOME: "/c" })).toBe(shell);
  });

  it("runs one stat of the hosts file at a time: stamps asked while one does not answer share it", async () => {
    const asked: string[] = [];
    let answer: (stamp: string) => void = () => undefined;
    const stamps = ghSignInStamps({ GH_CONFIG_DIR: "/slow/gh" }, "linux", async file => {
      asked.push(file);
      return await new Promise<string>(resolve => { answer = resolve; });
    });
    const waiting: SignInStamp[] = [stamps(), stamps(), stamps()];
    expect(asked).toEqual(["/slow/gh/hosts.yml"]);
    answer("answered");
    expect(await Promise.all(waiting.map(async stamp => await stamp.file))).toEqual(["answered", "answered", "answered"]);
    // Once it has answered, the next stamp reads the file again.
    void stamps().file;
    expect(asked).toHaveLength(2);
  });
});

describe("openPullRequests", () => {
  // The shape `gh pr list --json <PR_FIELDS>` prints (gh 2.89).
  const real = {
    author: { id: "U_kgDOAAAAAA", is_bot: false, login: "dlee", name: "Dana Lee" },
    baseRefName: "main",
    headRefName: "dlee/changelog-entries",
    headRefOid: COMMIT,
    headRepositoryOwner: { id: "O_kgDOCHyD1g", login: "neralabs" },
    isCrossRepository: false,
    isDraft: false,
    number: 389,
    title: "Release notes: changelog entries wait in .changelog/",
    updatedAt: "2026-11-02T20:09:43Z",
    url: "https://github.com/neralabs/rerail/pull/389",
  };

  it("parses gh's list and leaves out entries that fail validation", async () => {
    const entries = [
      real,
      { ...real, number: 390, url: "https://github.com/neralabs/rerail/pull/390", author: { id: "BOT_x", is_bot: true, login: "app/dependabot" }, isDraft: true, title: "Bump\u0007 zod\u202e" },
      { ...real, number: 391, url: "https://github.com/neralabs/rerail/pull/391", headRefOid: "main" },
      { ...real, number: 392, url: "javascript:alert(1)" },
      { ...real, number: 393, url: "https://evil.example/neralabs/rerail/pull/393" },
      { ...real, number: 394, url: "https://github.com/neralabs/rerail/pull/1" },
      { ...real, number: 395, url: "https://github.com/neralabs/rerail/pull/395", headRefName: "../../etc" },
      { ...real, number: 396, url: "https://github.com/neralabs/rerail/pull/396", baseRefName: "-x" },
      { ...real, number: 397, url: "https://github.com/neralabs/rerail/pull/397", author: { login: "a/b/c" } },
      { ...real, number: 398, url: "https://github.com/neralabs/rerail/pull/398", updatedAt: "yesterday" },
      "not an object",
      // A fork's pull request names its head's owner; a deleted fork's names none.
      { ...real, number: 399, url: "https://github.com/neralabs/rerail/pull/399", isCrossRepository: true, headRepositoryOwner: { id: "U_x", login: "dlee" } },
      { ...real, number: 400, url: "https://github.com/neralabs/rerail/pull/400", isCrossRepository: true, headRepositoryOwner: null },
    ];
    const gh = fakeGh(() => ({ stdout: JSON.stringify(entries) }));
    const { pulls, truncated } = await createGithubClient({ env, spawn: gh.spawn }).openPullRequests(REPOSITORY);
    expect(truncated).toBe(false);
    expect(pulls).toEqual([
      {
        number: 389,
        title: "Release notes: changelog entries wait in .changelog/",
        url: "https://github.com/neralabs/rerail/pull/389",
        headRefName: "dlee/changelog-entries",
        headCommit: COMMIT,
        baseRefName: "main",
        author: "dlee",
        isDraft: false,
        updatedAt: "2026-11-02T20:09:43Z",
        crossRepository: false,
        headOwner: "neralabs",
      },
      expect.objectContaining({ number: 390, author: "dependabot[bot]", isDraft: true, title: "Bump zod" }),
      expect.objectContaining({ number: 399, crossRepository: true, headOwner: "dlee" }),
      expect.objectContaining({ number: 400, crossRepository: true, headOwner: null }),
    ]);
  });

  it("says when the listing stopped at its limit, invalid entries counted", async () => {
    const entries = Array.from({ length: PULL_REQUEST_LIMIT }, (_, index) => (index === 0 ? "not an object" : { ...real, number: index, url: `https://github.com/neralabs/rerail/pull/${index}` }));
    const gh = fakeGh(() => ({ stdout: JSON.stringify(entries) }));
    const listing = await createGithubClient({ env, spawn: gh.spawn }).openPullRequests(REPOSITORY);
    expect(listing).toMatchObject({ truncated: true, pulls: expect.any(Array) });
    expect(listing.pulls).toHaveLength(PULL_REQUEST_LIMIT - 1);
  });

  it("throws when gh fails, rather than reporting no pull requests", async () => {
    const gh = fakeGh(() => ({ code: 1, stderr: "HTTP 401: Bad credentials (https://api.github.com/graphql)\n" }));
    await expect(createGithubClient({ env, spawn: gh.spawn }).openPullRequests(REPOSITORY))
      .rejects.toMatchObject({ reason: "failed", message: expect.stringContaining("Bad credentials") });
  });

  it("throws on output that is not a list", async () => {
    const gh = fakeGh(() => ({ stdout: "{\"message\":\"nope\"}" }));
    await expect(createGithubClient({ env, spawn: gh.spawn }).openPullRequests(REPOSITORY)).rejects.toMatchObject({ reason: "invalid-response" });
  });
});
