import { execFileSync, spawn } from "node:child_process";
import { appendFileSync, chmodSync, cpSync, existsSync, mkdirSync, readdirSync, readFileSync, realpathSync, renameSync, unlinkSync, writeFileSync } from "node:fs";
import { mkdir, rm, writeFile } from "node:fs/promises";
import { delimiter, join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { gitHead, gitModifiedOrUntrackedPaths, runGit, runGitWithoutBlocking, type GitResult } from "../../../src/engine/git.js";
import { looksOutsideFolder } from "../../../src/engine/git-guard/submodule-state.js";
import { unopenable } from "../../support/platform/unopenable-file.js";
import { AUDIT_DIFF, changedSubmodule, folder, git, gitAnswer, gitsStarted, listed, MARKED_STATES, own, recording, registerSubmodulesCleanup, repository, rerail, runs, SCAN_DIFF, UNTIMED, warningSubmodule, withDriver } from "./support/submodules-helpers.js";

vi.mock("node:child_process", { spy: true });

registerSubmodulesCleanup();

describe("Rerail's diffs start no program a submodule's config names", () => {
  it("as Git starts no `git status` of its own in a submodule: Rerail asks each one itself", async () => {
    const root = await folder();
    const source = await repository(root, "source", { "inner.txt": "one\n" });
    const work = await repository(root, "work", { "top.txt": "top\n" });
    git(work, "submodule", "add", "--quiet", source, "sub");
    git(work, "commit", "--quiet", "-m", "submodule");
    await writeFile(join(work, "sub", "inner.txt"), "two\n");
    const trace = join(root, "trace");
    await mkdir(trace);
    vi.stubEnv("GIT_TRACE2_EVENT", trace);

    const answers = [await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED), await runGitWithoutBlocking(work, SCAN_DIFF, UNTIMED)];

    vi.stubEnv("GIT_TRACE2_EVENT", undefined);
    // Each Git process writes its events to a file of its own; Git notes each process it starts as `child_start`.
    const events = readdirSync(trace).flatMap(name => readFileSync(join(trace, name), "utf8").split("\n").filter(line => line !== ""));
    const started = events.map(line => JSON.parse(line) as { event: string; argv?: string[] }).filter(event => event.event === "child_start");
    expect(started.filter(event => event.argv?.includes("status"))).toEqual([]);
    expect(answers.map(answer => listed(answer.stdout))).toEqual([["sub"], ["sub"]]);
  }, 90_000);

  it("in a checked-out submodule whose own config names a filter program for a file rewritten at the same size", async () => {
    const root = await folder();
    const marker = join(root, "filter-ran");
    const source = await repository(root, "source", { ".gitattributes": "*.txt filter=inner\n", "inner.txt": "one\n" });
    const work = await repository(root, "work", { "top.txt": "top\n" });
    git(work, "submodule", "add", "--quiet", source, "sub");
    git(work, "commit", "--quiet", "-m", "submodule");
    git(join(work, "sub"), "config", "filter.inner.clean", recording(marker));
    await writeFile(join(work, "sub", "inner.txt"), "two\n");

    const audit = await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED);

    expect(runs(marker)).toBe(0);
    expect([audit.status, listed(audit.stdout)]).toEqual([0, ["sub"]]);
  }, 60_000);

  it("in a submodule outside safe.directory, and list it as Git does, which looks into it all the same", async () => {
    const root = await folder();
    const marker = join(root, "filter-ran");
    const source = await repository(root, "source", { ".gitattributes": "*.txt filter=inner\n", "inner.txt": "one\n" });
    const work = await repository(root, "work", { "top.txt": "top\n" });
    git(work, "submodule", "add", "--quiet", source, "sub");
    git(work, "commit", "--quiet", "-m", "submodule");
    git(join(work, "sub"), "config", "filter.inner.clean", recording(marker));
    await writeFile(join(work, "sub", "inner.txt"), "two\n");
    // Every repository reads as another account's, and only the checkout is in safe.directory: Git still runs the
    // submodule's `git status` with GIT_DIR set, which skips the ownership check.
    const person = join(root, "person.gitconfig");
    await writeFile(person, `[safe]\n\tdirectory = ${realpathSync.native(work).replaceAll("\\", "/")}\n`);
    vi.stubEnv("GIT_CONFIG_GLOBAL", person);
    vi.stubEnv("GIT_CONFIG_NOSYSTEM", "1");
    vi.stubEnv("GIT_TEST_ASSUME_DIFFERENT_OWNER", "1");

    const answers = [await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED), await runGitWithoutBlocking(work, SCAN_DIFF, UNTIMED)];

    expect(runs(marker)).toBe(0);
    expect(answers.map(answer => [answer.status, listed(answer.stdout)])).toEqual([[0, ["sub"]], [0, ["sub"]]]);
  }, 90_000);

  it("and answer as Git does when the environment names the checkout's index, as a Git hook's environment does", async () => {
    const root = await folder();
    const source = await repository(root, "source", { "inner.txt": "one\n" });
    const work = await repository(root, "work", { "top.txt": "top\n" });
    git(work, "submodule", "add", "--quiet", source, "sub");
    git(work, "commit", "--quiet", "-m", "submodule");
    await writeFile(join(work, "top.txt"), "changed\n");
    // Git clears GIT_INDEX_FILE for the status it runs in a submodule, which then reads the submodule's own index.
    vi.stubEnv("GIT_INDEX_FILE", join(work, ".git", "index"));

    const answers = [await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED), await runGitWithoutBlocking(work, SCAN_DIFF, UNTIMED)];

    expect(answers.map(answer => listed(answer.stdout))).toEqual([listed(git(work, ...AUDIT_DIFF)), listed(git(work, ...SCAN_DIFF))]);
    expect(answers.map(answer => listed(answer.stdout))).toEqual([["top.txt"], ["top.txt"]]);
  }, 90_000);

  it("and ask a checkout whose index records no submodule nothing more than that, from its top or a folder in it", async () => {
    const root = await folder();
    const work = await repository(root, "work", { "top.txt": "top\n", "notes.txt": "notes\n" });
    await mkdir(join(work, "src"));
    await writeFile(join(work, "src", "code.txt"), "code\n");
    git(work, "add", ".");
    git(work, "commit", "--quiet", "-m", "src");
    await writeFile(join(work, "top.txt"), "changed\n");
    await writeFile(join(work, "src", "code.txt"), "changed\n");
    // Asked once first: each process asks Git's version once, at its first call that reads worktree files.
    await runGitWithoutBlocking(work, AUDIT_DIFF);
    const traces = ["audit", "scan", "folder"].map(name => join(root, name));
    const calls: Array<readonly [string, readonly string[]]> = [[work, AUDIT_DIFF], [work, SCAN_DIFF], [join(work, "src"), AUDIT_DIFF]];

    const answers: GitResult[] = [];
    for (const [at, [cwd, args]] of calls.entries()) {
      await mkdir(traces[at]!);
      vi.stubEnv("GIT_TRACE2_EVENT", traces[at]!);
      answers.push(await runGitWithoutBlocking(cwd, args, UNTIMED));
    }

    vi.stubEnv("GIT_TRACE2_EVENT", undefined);
    // Each Git process writes its events to a file of its own: the diff alone, as before the guard. Rerail reads the
    // config files and the index file in process, and starts no Git to list the config or the index's submodules.
    expect(traces.map(trace => readdirSync(trace).length)).toEqual([1, 1, 1]);
    expect(answers.map(answer => answer.stdout)).toEqual(calls.map(([cwd, args]) => git(cwd, ...args)));
  }, 150_000);

  it.each([
    ["defines no driver and has no worktree config: the call alone, as before the guard", () => undefined, [1, 1]],
    ["is past what Rerail reads of a config file: its listing, then the call", (gitFolder: string) => {
      appendFileSync(join(gitFolder, "config"), `# ${"x".repeat(64 * 1024)}\n`);
    }, [2, 2]],
  ] as const)("and start for a blocking call and the walk's listing, where the checkout's config %s", async (_name, change, gits) => {
    const root = await folder();
    const work = await repository(root, "work", { "top.txt": "top\n" });
    change(join(work, ".git"));
    await writeFile(join(work, "top.txt"), "changed\n");
    // Asked once first: each process asks Git's version once, at its first call that reads worktree files.
    runGit(work, ["ls-files", "-z", "--modified"], UNTIMED);

    const blocking = await gitsStarted(root, () => runGit(work, ["ls-files", "-z", "--modified"], UNTIMED));
    const walk = await gitsStarted(root, async () => await gitModifiedOrUntrackedPaths(work));

    expect([blocking.started, walk.started]).toEqual(gits);
    expect([blocking.answer, walk.answer]).toEqual([{ ...blocking.answer, status: 0, stdout: "top.txt\0" }, ["top.txt"]]);
  }, 120_000);

  // Windows has no pipe in a folder. Git waits on each pipe to the call's time limit, and Rerail's reads before it wait on none.
  it.skipIf(process.platform === "win32").each(["HEAD", "commondir"])("and end at the call's time limit, holding no thread, where the checkout's Git folder holds a pipe as its %s", async name => {
    const root = await folder();
    const work = await repository(root, "work", { "top.txt": "top\n" });
    runGit(work, ["ls-files", "-z", "--modified"]);
    const placed = join(work, ".git", name);
    await rm(placed, { force: true });
    execFileSync("mkfifo", [placed]);

    const answers = [runGit(work, AUDIT_DIFF, { timeout: 2_000 }), await runGitWithoutBlocking(work, AUDIT_DIFF, { timeout: 2_000 })];

    expect(answers.map(answer => [answer.status, (answer.error as NodeJS.ErrnoException | undefined)?.code])).toEqual([[null, "ETIMEDOUT"], [null, "ETIMEDOUT"]]);
  }, 60_000);

  it.skipIf(process.platform === "win32")("and end at the call's time limit, holding no thread, where a submodule's index is a pipe", async () => {
    const root = await folder();
    const work = await changedSubmodule(root);
    const index = join(work, ".git", "modules", "sub", "index");
    await rm(index);
    execFileSync("mkfifo", [index]);

    const audit = await runGitWithoutBlocking(work, AUDIT_DIFF, { timeout: 2_000 });

    expect([audit.status, (audit.error as NodeJS.ErrnoException | undefined)?.code]).toEqual([null, "ETIMEDOUT"]);
  }, 60_000);

  it.skipIf(process.platform === "win32")("and list a checkout's config whose worktree config is a pipe, which Git does not open here, holding no thread on it", async () => {
    const root = await folder();
    const work = await repository(root, "work", { "top.txt": "top\n" });
    execFileSync("mkfifo", [join(work, ".git", "config.worktree")]);
    await writeFile(join(work, "top.txt"), "changed\n");
    runGit(work, ["ls-files", "-z", "--modified"]);

    const audit = await gitsStarted(root, async () => await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED));

    expect([audit.started, audit.answer.stdout]).toEqual([2, git(work, ...AUDIT_DIFF)]);
  }, 90_000);

  it("and read the index of a linked worktree, not its main worktree's, to tell whether it records a submodule", async () => {
    const root = await folder();
    const source = await repository(root, "source", { "inner.txt": "one\n" });
    const work = await repository(root, "work", { "top.txt": "top\n" });
    const linked = join(root, "linked");
    git(work, "worktree", "add", "--quiet", "-b", "with-submodule", linked);
    git(linked, "submodule", "add", "--quiet", source, "sub");
    git(linked, "commit", "--quiet", "-m", "submodule");
    await writeFile(join(linked, "sub", "inner.txt"), "two\n");

    const answers = [await runGitWithoutBlocking(linked, AUDIT_DIFF, UNTIMED), await runGitWithoutBlocking(linked, SCAN_DIFF, UNTIMED)];

    expect(answers.map(answer => answer.stdout)).toEqual([git(linked, ...AUDIT_DIFF), git(linked, ...SCAN_DIFF)]);
    expect(listed(answers[0]!.stdout)).toEqual(["sub"]);
  }, 90_000);

  it("and add no submodule to a diff of two commits, of a range or of a merge base, which reads no worktree", async () => {
    const root = await folder();
    const work = await changedSubmodule(root);
    git(work, "commit", "--quiet", "-m", "top", "top.txt");
    const forms = [["HEAD~1", "HEAD"], ["HEAD~1..HEAD"], ["HEAD~1...HEAD"], ["HEAD^!"], ["--merge-base", "HEAD~1", "HEAD"], ["HEAD~1"]];
    const diffs = forms.map(revisions => ["diff", "--name-only", "-z", ...revisions, "--"]);

    const answers = await Promise.all(diffs.map(async args => await runGitWithoutBlocking(work, args, UNTIMED)));

    expect(answers.map(answer => answer.stdout)).toEqual(diffs.map(args => git(work, ...args)));
    // Only the diff of one commit against the worktree lists the submodule whose worktree changed.
    expect(answers.map(answer => listed(answer.stdout))).toEqual([...forms.slice(0, -1).map(() => ["top.txt"]), ["sub", "top.txt"]]);
  }, 210_000);

  it("and add no submodule to a diff whose filter leaves changed entries out, as Git's own adds none", async () => {
    const root = await folder();
    const work = await changedSubmodule(root);
    const diffs = ["--diff-filter=D", "--diff-filter=m"].map(filter => ["diff", "--name-only", "-z", filter, "--"]);

    const answers = await Promise.all(diffs.map(async args => await runGitWithoutBlocking(work, args, UNTIMED)));

    expect(answers.map(answer => [answer.status, answer.stdout])).toEqual(diffs.map(args => [0, git(work, ...args)]));
    expect(answers.map(answer => answer.stdout)).toEqual(["", ""]);
  }, 90_000);

  it("and list a submodule whose status prints past what Rerail reads of it, as Git lists it", async () => {
    const root = await folder();
    const source = await repository(root, "source", { "inner.txt": "one\n" });
    const work = await repository(root, "work", { "top.txt": "top\n" });
    git(work, "submodule", "add", "--quiet", source, "sub");
    git(work, "commit", "--quiet", "-m", "submodule");
    // About 330 KB of status entries, past the 64 KiB Rerail reads of a submodule's status and the pipe's buffer.
    for (let at = 0; at < 3000; at += 1) writeFileSync(join(work, "sub", `untracked-${String(at).padStart(4, "0")}-${"x".repeat(90)}.txt`), "");
    await runGitWithoutBlocking(work, SCAN_DIFF, UNTIMED);
    const trace = join(root, "trace");
    await mkdir(trace);
    vi.stubEnv("GIT_TRACE2_EVENT", trace);

    const audit = await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED);

    vi.stubEnv("GIT_TRACE2_EVENT", undefined);
    const scan = await runGitWithoutBlocking(work, SCAN_DIFF, UNTIMED);
    expect([audit, scan].map(answer => [answer.status, answer.stdout])).toEqual([[0, git(work, ...AUDIT_DIFF)], [0, git(work, ...SCAN_DIFF)]]);
    expect([audit, scan].map(answer => listed(answer.stdout))).toEqual([["sub"], []]);
    // Rerail ended the submodule's status once it had read past that: no event of its Git says it exited with 0.
    const statuses = readdirSync(trace).map(name => readFileSync(join(trace, name), "utf8")).filter(events => events.includes("\"status\",\"--porcelain=2\""));
    expect([statuses.length, statuses.some(events => /"event":"exit".*"code":0[,}]/u.test(events))]).toEqual([1, false]);
  }, 120_000);

  // Windows has no folder its owner cannot open, and the superuser opens every folder.
  it.skipIf(process.platform === "win32" || process.getuid?.() === 0)("and leave out a submodule whose status lists nothing and warns past what Rerail reads of its output, as Git leaves it out", async () => {
    const root = await folder();
    const { work, shut } = await warningSubmodule(root);
    try {
      const answers = [await rerail(work, AUDIT_DIFF), await rerail(work, SCAN_DIFF)];

      expect(answers).toEqual([own(work, AUDIT_DIFF), own(work, SCAN_DIFF)]);
      expect(answers).toEqual([[true, ""], [true, ""]]);
    } finally {
      for (const path of shut) chmodSync(path, 0o755);
    }
  }, 90_000);

  it.skipIf(process.platform === "win32" || process.getuid?.() === 0)("and fail a diff where a submodule's status warns past the most the guard reads, as a question past its cap fails", async () => {
    const root = await folder();
    const { work, shut } = await warningSubmodule(root);
    // The guard's cap at 32 KiB, Node's longest string (96 KiB here) less 64 KiB: past the config listings, under the
    // submodule's 90 KB of warnings.
    vi.doMock("node:buffer", async original => {
      const actual = await original<typeof import("node:buffer")>();
      return { ...actual, constants: { ...actual.constants, MAX_STRING_LENGTH: 96 * 1024 } };
    });
    vi.resetModules();
    try {
      const fresh = await import("../../../src/engine/git.js");

      const audit = await fresh.runGitWithoutBlocking(work, AUDIT_DIFF);

      const error = audit.error as (NodeJS.ErrnoException & { stream?: string }) | undefined;
      expect([audit.status, audit.stdout, error?.code, error?.stream]).toEqual([null, "", "ENOBUFS", "stderr"]);
    } finally {
      vi.doUnmock("node:buffer");
      for (const path of shut) chmodSync(path, 0o755);
    }
  }, 60_000);

  it("and ask Git which index it reads where the diff runs in a Git folder whose core.worktree names the checkout", async () => {
    const root = await folder();
    // The folder above holds a repository of its own, whose index records no submodule.
    git(root, "init", "--quiet");
    await writeFile(join(root, "outer.txt"), "outer\n");
    git(root, "add", "outer.txt");
    git(root, "commit", "--quiet", "-m", "outer");
    const source = await repository(root, "source", { "inner.txt": "one\n" });
    const work = await repository(root, "work", { "top.txt": "top\n" });
    git(work, "submodule", "add", "--quiet", source, "sub");
    git(work, "commit", "--quiet", "-m", "submodule");
    await writeFile(join(work, "sub", "inner.txt"), "two\n");
    const store = join(root, "store.git");
    renameSync(join(work, ".git"), store);
    git(store, "config", "core.worktree", work);
    git(store, "config", "--file", join(store, "modules", "sub", "config"), "core.worktree", join(work, "sub"));
    // Git for Windows hides a submodule's `.git` file, and Windows refuses to open a hidden file for writing.
    unlinkSync(join(work, "sub", ".git"));
    await writeFile(join(work, "sub", ".git"), `gitdir: ${join(store, "modules", "sub").replaceAll("\\", "/")}\n`);

    const answers = [await runGitWithoutBlocking(store, AUDIT_DIFF, UNTIMED), await runGitWithoutBlocking(store, SCAN_DIFF, UNTIMED)];

    expect(answers.map(answer => answer.stdout)).toEqual([git(store, ...AUDIT_DIFF), git(store, ...SCAN_DIFF)]);
    expect(listed(answers[0]!.stdout)).toEqual(["sub"]);
  }, 90_000);

  it("and read the index the call names, as a Git hook names one, to tell whether it records a submodule, and never the one this process inherited", async () => {
    const root = await folder();
    const source = await repository(root, "source", { "inner.txt": "one\n" });
    const work = await repository(root, "work", { "top.txt": "top\n" });
    const index = join(root, "other-index");
    cpSync(join(work, ".git", "index"), index);
    vi.stubEnv("GIT_INDEX_FILE", index);
    git(work, "submodule", "add", "--quiet", source, "sub");
    await writeFile(join(work, "sub", "inner.txt"), "two\n");
    const env = { GIT_INDEX_FILE: index };

    const named = [await runGitWithoutBlocking(work, AUDIT_DIFF, { ...UNTIMED, env }), await runGitWithoutBlocking(work, SCAN_DIFF, { ...UNTIMED, env })];
    // The process's own `GIT_INDEX_FILE` is no Git call's of Rerail's (`isRepositoryVariable`): its diffs read the
    // checkout's index, which records no submodule.
    const inherited = [await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED), await runGitWithoutBlocking(work, SCAN_DIFF, UNTIMED)];

    expect(named.map(answer => answer.stdout)).toEqual([git(work, ...AUDIT_DIFF), git(work, ...SCAN_DIFF)]);
    expect(named.map(answer => listed(answer.stdout))).toEqual([["sub"], [".gitmodules", "sub"]]);
    vi.unstubAllEnvs();
    expect(inherited.map(answer => answer.stdout)).toEqual([git(work, ...AUDIT_DIFF), git(work, ...SCAN_DIFF)]);
  }, 90_000);

  it("and ask a clean checked-out submodule whose index records no submodule only its config and its status", async () => {
    const root = await folder();
    const source = await repository(root, "source", { "inner.txt": "one\n" });
    const work = await repository(root, "work", { "top.txt": "top\n" });
    git(work, "submodule", "add", "--quiet", source, "sub");
    git(work, "commit", "--quiet", "-m", "submodule");
    await writeFile(join(work, "top.txt"), "changed\n");
    await runGitWithoutBlocking(work, AUDIT_DIFF);
    const trace = join(root, "trace");
    await mkdir(trace);
    vi.stubEnv("GIT_TRACE2_EVENT", trace);

    const audit = await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED);

    vi.stubEnv("GIT_TRACE2_EVENT", undefined);
    // The checkout's diff, its index's submodules, its top folder and its config listing (the audit's diff names
    // `--ignore-submodules=none`, so `.gitmodules` is not read); then the submodule's status alone, as Git's own diff
    // starts it: Rerail reads its config and its index in process, and lists neither.
    expect(readdirSync(trace)).toHaveLength(5);
    expect(audit.stdout).toBe(git(work, ...AUDIT_DIFF));
  }, 90_000);

  it("and ask the submodules inside a submodule whose split index keeps them in its shared file", async () => {
    const root = await folder();
    const leaf = await repository(root, "leaf", { "leaf.txt": "one\n" });
    const middle = await repository(root, "middle", { "middle.txt": "one\n" });
    git(middle, "submodule", "add", "--quiet", leaf, "leaf");
    git(middle, "commit", "--quiet", "-m", "leaf");
    const work = await repository(root, "work", { "top.txt": "top\n" });
    git(work, "submodule", "add", "--quiet", middle, "sub");
    git(work, "submodule", "update", "--quiet", "--init", "--recursive");
    git(work, "commit", "--quiet", "-m", "submodule");
    // Every entry moves to the shared file, and the index itself holds only the `link` extension that names it.
    git(join(work, "sub"), "update-index", "--split-index");
    await writeFile(join(work, "sub", "leaf", "leaf.txt"), "changed\n");

    const answers = [await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED), await runGitWithoutBlocking(work, SCAN_DIFF, UNTIMED)];

    expect(answers.map(answer => listed(answer.stdout))).toEqual([["sub"], ["sub"]]);
    expect(answers.map(answer => answer.stdout)).toEqual([git(work, ...AUDIT_DIFF), git(work, ...SCAN_DIFF)]);
  }, 90_000);

  it("and start one Git for a call that reads no worktree file, and fail one that prints past its limit as Git's start does", async () => {
    const root = await folder();
    const work = await repository(root, "work", { "top.txt": "top\n" });
    await runGitWithoutBlocking(work, AUDIT_DIFF);
    const trace = join(root, "trace");
    await mkdir(trace);
    vi.stubEnv("GIT_TRACE2_EVENT", trace);

    const cached = await runGitWithoutBlocking(work, ["diff", "--cached", "--name-only", "-z"]);

    vi.stubEnv("GIT_TRACE2_EVENT", undefined);
    const printed = await runGitWithoutBlocking(work, ["ls-files", "-z"], { maxBuffer: 1 });
    expect([cached.status, readdirSync(trace)]).toEqual([0, [expect.any(String)]]);
    expect([printed.status, printed.error?.message]).toEqual([null, "Git printed more than maxBuffer (1 bytes) to stdout"]);
  }, 60_000);

  it("and start one Git for each call that reads no worktree file where the checkout's config defines a driver", async () => {
    const root = await folder();
    const work = withDriver(await repository(root, "work", { "top.txt": "top\n" }));
    await runGitWithoutBlocking(work, AUDIT_DIFF);
    const trace = join(root, "trace");
    await mkdir(trace);
    vi.stubEnv("GIT_TRACE2_EVENT", trace);

    // A blocking call, one that does not block, and a read that does not block.
    const answers = [runGit(work, ["rev-parse", "HEAD"]), await runGitWithoutBlocking(work, ["rev-parse", "HEAD"])];
    const head = await gitHead(work);

    vi.stubEnv("GIT_TRACE2_EVENT", undefined);
    expect([answers.map(answer => answer.status), head === answers[0]?.stdout.trim(), readdirSync(trace).length]).toEqual([[0, 0], true, 3]);
  }, 60_000);

  // Each row: what is at a submodule's `.git`, made from that path; Git's message, which names the submodule by its path
  // from the top and a folder a `.git` file names as Git joins it from there, and Rerail's; and the message Git 2.56.0
  // gives on Windows 11, which names a `.git` file that names no repository by its own path.
  it.each<[string, (dotGit: string) => void, string, string]>([
    ["a `.git` file that names no folder", dotGit => writeFileSync(dotGit, "gitdir: ../missing\n"), "not a git repository: sub/../missing", NO_VALID_REPOSITORY],
    ["a `.git` file that names a folder that holds no repository", dotGit => {
      mkdirSync(join(dotGit, "..", "..", "..", "outside"));
      writeFileSync(dotGit, "gitdir: ../../outside\n");
    }, "not a git repository: sub/../../outside", NO_VALID_REPOSITORY],
    ["a `.git` folder that holds no repository", dotGit => mkdirSync(dotGit), "'sub/.git' not recognized as a git repository", "'sub/.git' not recognized as a git repository"],
  ])("and fail a diff where a submodule's `.git` is %s, with Git's message, as Git's own diff fails", async (_what, made, said, later) => {
    const root = await folder();
    const { work, gitfile } = await submoduleGitfile(root);
    made(gitfile);

    const answers = [await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED), await runGitWithoutBlocking(work, SCAN_DIFF, UNTIMED)];
    const gits = [gitStderr(work, AUDIT_DIFF), gitStderr(work, SCAN_DIFF)];

    expect(answers.map(answer => answer.stderr)).toEqual([`fatal: ${said}\n`, `fatal: ${said}\n`]);
    expect(gits.map(stderr => [`fatal: ${said}\n`, `fatal: ${later}\n`].includes(stderr ?? ""))).toEqual([true, true]);
    expect(answers.map(answer => [answer.status === 0, answer.stdout])).toEqual([[false, ""], [false, ""]]);
  }, 90_000);

  it.skipIf(process.platform === "win32")("and take a submodule whose `.git` is a pipe for one not checked out, as Git's own diff takes it", async () => {
    const root = await folder();
    const source = await repository(root, "source", { "inner.txt": "one\n" });
    const work = await repository(root, "work", { "top.txt": "top\n" });
    git(work, "submodule", "add", "--quiet", source, "sub");
    git(work, "commit", "--quiet", "-m", "submodule");
    unlinkSync(join(work, "sub", ".git"));
    execFileSync("mkfifo", [join(work, "sub", ".git")]);
    await writeFile(join(work, "top.txt"), "changed\n");

    const answers = [await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED), await runGitWithoutBlocking(work, SCAN_DIFF, UNTIMED)];

    expect(answers.map(answer => [answer.status, answer.stdout])).toEqual([[0, git(work, ...AUDIT_DIFF)], [0, git(work, ...SCAN_DIFF)]]);
  }, 90_000);

  it("and read a submodule's `.git` file of 100 KiB as Git reads it", async () => {
    const root = await folder();
    const { work, gitfile, named } = await submoduleGitfile(root);
    // Git takes off every line end after the path.
    await writeFile(gitfile, named.padEnd(100 * 1024, "\n"));
    await writeFile(join(work, "sub", "inner.txt"), "two\n");

    const answers = [await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED), await runGitWithoutBlocking(work, SCAN_DIFF, UNTIMED)];

    expect(answers.map(answer => [answer.status === 0, answer.stdout])).toEqual([gitAnswer(work, AUDIT_DIFF), gitAnswer(work, SCAN_DIFF)]);
    expect(answers.map(answer => answer.status === 0)).toEqual([true, true]);
  }, 90_000);

  // Each row: what the `.git` file is, its text from the line that named the Git folder, and Git's message.
  it.each<[string, (named: string) => string, string]>([
    ["holds more than 1 MiB", named => named.padEnd(1024 * 1024 + 1, "\n"), "too large to be a .git file: 'sub/.git'"],
    ["holds no `gitdir: `", () => "nothing\n", "invalid gitfile format: sub/.git"],
    ["holds no path", () => "gitdir: \n", "no path in gitfile: sub/.git"],
  ])("and fail a diff where a submodule's `.git` file %s, with Git's message, as Git's own diff fails", async (_what, text, said) => {
    const root = await folder();
    const { work, gitfile, named } = await submoduleGitfile(root);
    await writeFile(gitfile, text(named));

    const answers = [await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED), await runGitWithoutBlocking(work, SCAN_DIFF, UNTIMED)];
    const gits = [gitStderr(work, AUDIT_DIFF), gitStderr(work, SCAN_DIFF)];

    expect([...gits, ...answers.map(answer => answer.stderr)]).toEqual(Array.from({ length: 4 }, () => `fatal: ${said}\n`));
    expect(answers.map(answer => [answer.status === 0, answer.stdout])).toEqual([[false, ""], [false, ""]]);
  }, 90_000);

  // Git's diff opens a submodule's `.git` to find its commit before it asks the submodule, so Rerail's own diff fails
  // there first, with Git's message.
  it("and answer as Git's own diff where a submodule's `.git` file cannot be opened", async context => {
    const root = await folder();
    const { work, gitfile, named } = await submoduleGitfile(root);
    await writeFile(gitfile, `${named}\n`);
    const denied = unopenable(gitfile);
    try {
      if (!denied.held) context.skip();
      const answers = [await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED), await runGitWithoutBlocking(work, SCAN_DIFF, UNTIMED)];
      const gits = [gitStderr(work, AUDIT_DIFF), gitStderr(work, SCAN_DIFF)];

      expect(answers.map(answer => answer.status === 0 ? undefined : answer.stderr)).toEqual(gits);
      expect(gits.map(stderr => stderr === undefined)).toEqual([false, false]);
    } finally {
      denied.giveBack();
    }
  }, 90_000);

  // A scan from a folder: before 2.56, Git's diff against a commit reads the rules of, and looks into, the submodule
  // outside that folder too, and prints none of it; from 2.56 it skips it, and the audit's diff, of the worktree with the
  // index, skips it in each Git. Each row: the state, and whether it fails the scan's diff of a Git before 2.56.
  it.each<[string, (work: string) => void, boolean]>([
    ["whose `.gitmodules` Git cannot read", work => writeFileSync(join(work, ".gitmodules"), "[submodule\n"), true],
    ["whose submodule's `.git` file holds no `gitdir: `", work => writeFileSync(join(work, "sub", ".git"), "nothing\n"), true],
    ["whose submodule's worktree changed", work => writeFileSync(join(work, "sub", "inner.txt"), "two\n"), false],
    // The folder's own file `sub` changed, and Git reads no rule of the marked submodule `sub` outside the folder.
    ["whose marked submodule shares its path with a changed file of the folder, and whose `.gitmodules` Git cannot read", work => {
      git(work, "update-index", "--assume-unchanged", "sub");
      writeFileSync(join(work, ".gitmodules"), "[submodule\n");
      writeFileSync(join(work, "dir", "sub"), "changed\n");
    }, false],
  ])("and answer as Git's own diffs from a folder with no submodule below it, in a checkout %s", async (_what, made, failsBefore256) => {
    const root = await folder();
    const { work, gitfile, named } = await submoduleGitfile(root);
    await writeFile(gitfile, `${named}\n`);
    mkdirSync(join(work, "dir"));
    writeFileSync(join(work, "dir", "sub"), "one\n");
    git(work, "add", "dir");
    git(work, "commit", "--quiet", "-m", "dir");
    made(work);
    const dir = join(work, "dir");

    const answers = [await runGitWithoutBlocking(dir, AUDIT_DIFF, UNTIMED), await runGitWithoutBlocking(dir, SCAN_DIFF, UNTIMED)];
    const gits = [gitAnswer(dir, AUDIT_DIFF), gitAnswer(dir, SCAN_DIFF)];

    expect(answers.map(answer => [answer.status === 0, answer.stdout])).toEqual(gits);
    expect(gits.map(([ok]) => ok)).toEqual([true, !(failsBefore256 && looksOutsideFolder(git(work, "version")))]);
  }, 90_000);

  // A known difference: Rerail decides on no marked submodule outside the folder, so it answers where a Git before 2.56
  // reads the rules of one whose commit changed and fails. A change that closes it turns this case.
  it("and answer from a folder with no submodule below it where a Git before 2.56 fails: a marked submodule outside it whose commit changed, and a `.gitmodules` Git cannot read", async () => {
    const root = await folder();
    const { work, gitfile, named } = await submoduleGitfile(root);
    await writeFile(gitfile, `${named}\n`);
    mkdirSync(join(work, "dir"));
    writeFileSync(join(work, "dir", "file.txt"), "one\n");
    git(work, "add", "dir");
    git(work, "commit", "--quiet", "-m", "dir");
    git(join(work, "sub"), "commit", "--quiet", "--allow-empty", "-m", "moved");
    git(work, "add", "sub");
    git(work, "update-index", "--assume-unchanged", "sub");
    writeFileSync(join(work, ".gitmodules"), "[submodule\n");
    const dir = join(work, "dir");

    const answer = await runGitWithoutBlocking(dir, SCAN_DIFF, UNTIMED);

    expect([answer.status === 0, answer.stdout]).toEqual([true, ""]);
    expect(gitAnswer(dir, SCAN_DIFF)).toEqual([!looksOutsideFolder(git(work, "version")), ""]);
  }, 60_000);

  // Git's diff looks into no submodule marked assume-unchanged or skip-worktree, so it opens no `.git` of one.
  it.for(["assume-unchanged", "skip-worktree"].flatMap(mark => MARKED_STATES.map(([what, made]) => [mark, what, made] as const)))(
    "and answer as Git's own diff for a submodule marked %s %s", { timeout: 90_000 }, async ([mark, _what, made], context) => {
      const root = await folder();
      const { work, gitfile, named } = await submoduleGitfile(root);
      await writeFile(gitfile, `${named}\n`);
      await writeFile(join(work, "sub", "inner.txt"), "two\n");
      const state = made(work, named);
      try {
        if (!state.held) context.skip();
        git(work, "update-index", `--${mark}`, "sub");
        const answers = [await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED), await runGitWithoutBlocking(work, SCAN_DIFF, UNTIMED)];

        expect(answers.map(answer => [answer.status, answer.stdout])).toEqual([[0, git(work, ...AUDIT_DIFF)], [0, git(work, ...SCAN_DIFF)]]);
      } finally {
        state.giveBack();
      }
    });

  // The `git status` Git's diff runs in a submodule reads no rule of a submodule inside it that is marked.
  it("and answer as Git's own diff for a submodule whose one submodule is marked and whose `.gitmodules` Git cannot read", async () => {
    const root = await folder();
    const lib = await repository(root, "lib", { "a.txt": "a\n" });
    const middle = await repository(root, "middle", { "m.txt": "m\n" });
    git(middle, "submodule", "add", "--quiet", lib, "leaf");
    git(middle, "commit", "--quiet", "-m", "leaf");
    const work = await repository(root, "work", { "top.txt": "top\n" });
    git(work, "submodule", "add", "--quiet", middle, "sub");
    git(work, "submodule", "update", "--quiet", "--init", "--recursive");
    git(work, "commit", "--quiet", "-m", "sub");
    const sub = join(work, "sub");
    git(sub, "update-index", "--assume-unchanged", "leaf");
    await writeFile(join(sub, ".gitmodules"), "[submodule\n");
    git(sub, "commit", "--quiet", "-m", "unreadable", "--", ".gitmodules");
    git(work, "add", "sub");
    await writeFile(join(sub, "leaf", "a.txt"), "changed\n");

    const audit = await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED);

    expect([audit.status, audit.stdout]).toEqual([0, git(work, ...AUDIT_DIFF)]);
  }, 60_000);

  it.skipIf(process.platform === "win32")("in the Git folder a submodule's `.git` named when Rerail looked, though it names a placed one by the status", async () => {
    const root = await folder();
    const marker = join(root, "filter-ran");
    const { work, placed } = await submoduleWithPlacedCopy(root, marker);
    const gitfile = join(work, "sub", ".git");
    // A driver in the submodule's own config, so the guard lists it, and the `.git` changes between that and the status.
    git(work, "config", "--file", join(work, ".git", "modules", "sub", "config"), "filter.probe.clean", "cat");

    const audit = await afterSubmoduleListing(root, work, `printf 'gitdir: ../placed\\n' > '${gitfile}'`);

    expect(readFileSync(gitfile, "utf8")).toBe("gitdir: ../placed\n");
    expect(existsSync(placed)).toBe(true);
    expect(runs(marker)).toBe(0);
    expect([audit.status, listed(audit.stdout)]).toEqual([0, ["sub"]]);
  }, 60_000);

  it.skipIf(process.platform === "win32")("in a Git folder taken away while Rerail listed its config and put back after, and list that submodule as changed", async () => {
    const root = await folder();
    const marker = join(root, "filter-ran");
    const { work, placed } = await submoduleWithPlacedCopy(root, marker);
    const kept = join(root, "kept");
    unlinkSync(join(work, "sub", ".git"));
    await writeFile(join(work, "sub", ".git"), "gitdir: ../placed\n");

    const audit = await afterSubmoduleListing(root, work, `mv '${kept}' '${placed}'`, `mv '${placed}' '${kept}'`);

    expect(existsSync(placed)).toBe(true);
    expect(runs(marker)).toBe(0);
    expect([audit.status, listed(audit.stdout)]).toEqual([0, ["sub"]]);
  }, 60_000);

  it.skipIf(process.platform === "win32")("in a Git folder taken away while Git listed its config and while Git listed that file, put back after each", async () => {
    const root = await folder();
    const marker = join(root, "filter-ran");
    const { work, placed } = await submoduleWithPlacedCopy(root, marker);
    const kept = join(root, "kept");
    unlinkSync(join(work, "sub", ".git"));
    await writeFile(join(work, "sub", ".git"), "gitdir: ../placed\n");

    const audit = await afterSubmoduleListing(root, work, `mv '${kept}' '${placed}'`, `mv '${placed}' '${kept}'`, "--list --file");

    expect(existsSync(placed)).toBe(true);
    expect(runs(marker)).toBe(0);
    expect([audit.status, listed(audit.stdout)]).toEqual([0, ["sub"]]);
  }, 60_000);

  it.skipIf(process.platform === "win32")("in a Git folder taken away while Rerail listed its config, and list that submodule as changed", async () => {
    const root = await folder();
    const marker = join(root, "filter-ran");
    const { work, placed } = await submoduleWithPlacedCopy(root, marker);
    unlinkSync(join(work, "sub", ".git"));
    await writeFile(join(work, "sub", ".git"), "gitdir: ../placed\n");

    const audit = await afterSubmoduleListing(root, work, ":", `mv '${placed}' '${join(root, "kept")}'`);

    expect(runs(marker)).toBe(0);
    expect([audit.status, listed(audit.stdout)]).toEqual([0, ["sub"]]);
  }, 60_000);

  it("and list a submodule whose own submodule's commit moved, not staged in it, as Git does", async () => {
    const root = await folder();
    const leaf = await repository(root, "leaf", { "leaf.txt": "one\n" });
    const middle = await repository(root, "middle", { "middle.txt": "one\n" });
    git(middle, "submodule", "add", "--quiet", leaf, "leaf");
    git(middle, "commit", "--quiet", "-m", "leaf");
    const work = await repository(root, "work", { "top.txt": "top\n" });
    git(work, "submodule", "add", "--quiet", middle, "sub");
    git(work, "submodule", "update", "--quiet", "--init", "--recursive");
    git(work, "commit", "--quiet", "-m", "submodule");
    git(join(work, "sub", "leaf"), "commit", "--quiet", "--allow-empty", "-m", "moved");

    const answers = [await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED), await runGitWithoutBlocking(work, SCAN_DIFF, UNTIMED)];

    expect(answers.map(answer => answer.stdout)).toEqual([git(work, ...AUDIT_DIFF), git(work, ...SCAN_DIFF)]);
    expect(answers.map(answer => listed(answer.stdout))).toEqual([["sub"], ["sub"]]);
  }, 90_000);

  it("in a checked-out submodule or one inside it, and list them as Git does", async () => {
    const root = await folder();
    const marker = join(root, "driver-ran");
    const leaf = await repository(root, "leaf", { ".gitattributes": "*.txt filter=inner\n", "leaf.txt": "one\n" });
    const middle = await repository(root, "middle", { ".gitattributes": "*.txt filter=inner\n", "middle.txt": "one\n" });
    git(middle, "submodule", "add", "--quiet", leaf, "leaf");
    git(middle, "commit", "--quiet", "-m", "leaf");
    const work = await repository(root, "work", { "top.txt": "top\n" });
    git(work, "submodule", "add", "--quiet", middle, "sub");
    git(work, "submodule", "update", "--quiet", "--init", "--recursive");
    git(work, "commit", "--quiet", "-m", "submodule");
    git(join(work, "sub"), "config", "filter.inner.clean", recording(marker));
    git(join(work, "sub", "leaf"), "config", "filter.inner.clean", recording(marker));
    await writeFile(join(work, "sub", "leaf", "leaf.txt"), "two\n");

    const answers = [await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED), await runGitWithoutBlocking(work, SCAN_DIFF, UNTIMED)];

    expect(runs(marker)).toBe(0);
    expect(answers.map(answer => [answer.status, listed(answer.stdout)])).toEqual([[0, ["sub"]], [0, ["sub"]]]);
  }, 90_000);

  it("in a Git folder a writer of the worktree alone placed for a registered submodule that was not checked out", async () => {
    const root = await folder();
    const marker = join(root, "driver-ran");
    const { work, gitfile } = await placedSubmodule(root, marker);
    await writeFile(gitfile, "gitdir: ../placed\n");

    const answers = [await runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED), await runGitWithoutBlocking(work, SCAN_DIFF, UNTIMED)];
    const rerailRuns = runs(marker);

    expect(rerailRuns).toBe(0);
    // Git's own diff, which runs the placed folder's driver, lists the submodule all the same.
    expect(answers.map(answer => listed(answer.stdout))).toEqual([listed(git(work, ...AUDIT_DIFF)), listed(git(work, ...SCAN_DIFF))]);
    expect(answers.map(answer => listed(answer.stdout))).toEqual([["sub"], ["sub"]]);
  }, 90_000);

  it("while that writer makes the Git folder appear and vanish as Rerail reads", async () => {
    const root = await folder();
    const marker = join(root, "driver-ran");
    const { work, gitfile } = await placedSubmodule(root, marker);
    const writer = spawn(process.execPath, ["-e", APPEAR_VANISH, gitfile, "gitdir: ../placed\n"], { stdio: "ignore" });
    try {
      for (let call = 0; call < 40; call += 1) await runGitWithoutBlocking(work, AUDIT_DIFF);
    } finally {
      const ended = new Promise(settled => writer.once("exit", settled));
      writer.kill();
      await ended;
    }

    expect(runs(marker)).toBe(0);
  }, 120_000);
});

/**
 * A checkout `work` with a checked-out submodule `sub`, and `work/placed`: a copy of the submodule's Git folder, as a
 * writer of the worktree alone could place one, whose config names a driver for the submodule's changed `inner.txt`.
 */
async function submoduleWithPlacedCopy(root: string, marker: string): Promise<{ work: string; placed: string }> {
  const source = await repository(root, "source", { ".gitattributes": "*.txt filter=inner\n", "inner.txt": "one\n" });
  const work = await repository(root, "work", { "top.txt": "top\n" });
  git(work, "submodule", "add", "--quiet", source, "sub");
  git(work, "commit", "--quiet", "-m", "submodule");
  const placed = join(work, "placed");
  cpSync(join(work, ".git", "modules", "sub"), placed, { recursive: true });
  git(work, "config", "--file", join(placed, "config"), "--unset", "core.worktree");
  git(work, "config", "--file", join(placed, "config"), "filter.inner.clean", recording(marker));
  await writeFile(join(work, "sub", "inner.txt"), "two\n");
  return { work, placed };
}

/**
 * The audit's diff in `work`, run by a Rerail loaded with a Git that runs `command` right after the guard has listed
 * the config of the submodule `sub`, and `before` right before: what a writer of the worktree alone could do around
 * that listing; and around the listing of that config file `alsoAround` names the rest of, when given.
 */
async function afterSubmoduleListing(root: string, work: string, command: string, before = ":", alsoAround?: string): Promise<{ status: number | null; stdout: string }> {
  const real = execFileSync("sh", ["-c", "command -v git"], { encoding: "utf8" }).trim();
  const bin = join(root, "bin");
  await mkdir(bin);
  const sub = `-C ${realpathSync.native(join(work, "sub"))} config -z`;
  const listings = [`${sub} --show-scope --list`, ...(alsoAround === undefined ? [] : [`${sub} ${alsoAround}`])];
  const around = (what: string): string => `case " $* " in ${listings.map(listing => `*" ${listing} "*`).join("|")}) ${what};; esac`;
  await writeFile(join(bin, "git"), ["#!/bin/sh", around(before), `'${real}' "$@"; code=$?`, around(command), "exit $code", ""].join("\n"));
  chmodSync(join(bin, "git"), 0o755);
  vi.stubEnv("PATH", `${bin}${delimiter}${process.env.PATH ?? ""}`);
  vi.resetModules();
  const fresh = await import("../../../src/engine/git.js");
  return await fresh.runGitWithoutBlocking(work, AUDIT_DIFF, UNTIMED);
}

/**
 * A checkout `work` with a checked-out submodule `sub` whose `.git` file `gitfile`, which named its Git folder with
 * `named`, is taken away for the test to write: Git for Windows hides it, and Windows refuses to open a hidden file for
 * writing.
 */
async function submoduleGitfile(root: string): Promise<{ work: string; gitfile: string; named: string }> {
  const source = await repository(root, "source", { "inner.txt": "one\n" });
  const work = await repository(root, "work", { "top.txt": "top\n" });
  git(work, "submodule", "add", "--quiet", source, "sub");
  git(work, "commit", "--quiet", "-m", "submodule");
  const gitfile = join(work, "sub", ".git");
  const named = readFileSync(gitfile, "utf8").trimEnd();
  unlinkSync(gitfile);
  return { work, gitfile, named };
}

/** Git 2.56.0's message on Windows 11 for a submodule's `.git` file that names no repository. */
const NO_VALID_REPOSITORY = "gitfile does not point to a valid repository: sub/.git";

/** What the test's own Git prints to its error stream for `git <args>` in `cwd`; undefined when it answers. */
function gitStderr(cwd: string, args: readonly string[]): string | undefined {
  try {
    execFileSync("git", args, { cwd, encoding: "utf8", stdio: "pipe" });
    return undefined;
  } catch (error) {
    return (error as { stderr: string }).stderr;
  }
}

/** Makes `file` hold `text`, then removes it, as fast as it can. */
const APPEAR_VANISH = String.raw`
const fs = require("fs");
const [file, text] = process.argv.slice(1);
for (let n = 0; ; n++) {
  try {
    if (n & 1) fs.unlinkSync(file);
    else { fs.writeFileSync(file + ".t", text); fs.renameSync(file + ".t", file); }
  } catch {}
}`;

/**
 * A checkout `work` with a submodule `sub` that is registered and whose files are in place, but whose Git folder sits in
 * the worktree (`work/placed`) with a driver in its config for the changed `inner.txt`; `sub/.git` is absent, and a
 * writer that can write the worktree only makes it appear.
 */
async function placedSubmodule(root: string, marker: string): Promise<{ work: string; gitfile: string }> {
  const source = await repository(root, "source", { ".gitattributes": "*.txt filter=inner\n", "inner.txt": "one\n" });
  const work = await repository(root, "work", { "top.txt": "top\n" });
  git(work, "submodule", "add", "--quiet", source, "sub");
  git(work, "commit", "--quiet", "-m", "submodule");
  const placed = join(work, "placed");
  renameSync(join(work, ".git", "modules", "sub"), placed);
  git(work, "config", "--file", join(placed, "config"), "--unset", "core.worktree");
  git(work, "config", "--file", join(placed, "config"), "filter.inner.clean", recording(marker));
  const gitfile = join(work, "sub", ".git");
  unlinkSync(gitfile);
  await writeFile(join(work, "sub", "inner.txt"), "two\n");
  return { work, gitfile };
}
