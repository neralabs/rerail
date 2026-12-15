import { execFileSync } from "node:child_process";
import { mkdir, mkdtemp, realpath, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { commandReach, reaches, stashesApplied } from "../../../../src/engine/code-rule/attribution/command-reach.js";
import { linkFolder, loopInPlace } from "../../../support/platform/links.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";
import { ProgramFailed, runProgram } from "../../../support/processes/run-program.js";

// A call's folders are absolute in the platform's form: on Windows they have a drive.
const MAIN = resolve("/", "repo", "main");
const W1 = resolve("/", "repo", "w1");

describe("a command's reach", () => {
  it.each([
    ["a plain command runs where it starts", "npm test", [MAIN], []],
    ["a leading cd moves the rest", "cd ../w1 && python3 gen.py", [W1], []],
    // A POSIX shell reads a backslash as an escape, so a Windows path in one is written with forward slashes.
    ["an absolute cd moves the rest", `cd ${W1.replaceAll("\\", "/")}; make`, [W1], []],
    ["pushd moves the rest", "pushd ../w1 && make", [W1], []],
    ["git -C runs Git there", "git -C ../w1 status", [W1], []],
    ["a cd to a variable is not followed", "cd $WT && make", [MAIN], []],
    // A subshell's cd moves the subshell alone: what follows runs where the command started.
    ["a cd in a subshell moves only the subshell", "(cd ../w1 && make) && make lint", [W1, MAIN], []],
    ["a backslash in double quotes that escapes nothing stays, as in a Windows path", 'cd "w\\1" && make', [join(MAIN, "w\\1")], []],
  ] as const)("%s", (_name, command, folders, targets) => {
    expect(commandReach(command, "posix", MAIN)).toEqual({ folders, targets });
  });

  it.each([
    ["a redirect", "python3 gen.py > src/out.py", [join(MAIN, "src", "out.py")]],
    ["an appending redirect", "echo x >> src/log.py", [join(MAIN, "src", "log.py")]],
    ["a heredoc into a file, whose body is no command", "cat > src/a.py <<'EOF'\nprint(1) > src/not.py\nEOF\n", [join(MAIN, "src", "a.py")]],
    ["a redirect after a cd", "cd ../w1 && printf 'x' > src/b.py", [join(W1, "src", "b.py")]],
    ["tee", "make | tee -a build.log out.txt", [join(MAIN, "build.log"), join(MAIN, "out.txt")]],
    ["sed -i", "sed -i 's/a/b/' src/a.py src/b.py", [join(MAIN, "src", "a.py"), join(MAIN, "src", "b.py")]],
    ["sed -i with -e", "sed -i -e 's/a/b/' src/a.py", [join(MAIN, "src", "a.py")]],
    ["perl -pi -e", "perl -pi -e 's/a/b/' src/a.py", [join(MAIN, "src", "a.py")]],
    ["a copy's destination folder, by its trailing slash", "cp a.ts src/", [join(MAIN, "src", "a.ts")]],
    ["a recursive copy into a folder", "cp -r template/ src/", [join(MAIN, "src", "template")]],
    ["a copy of several files into a folder", "cp a.ts b.ts out", [join(MAIN, "out", "a.ts"), join(MAIN, "out", "b.ts")]],
    ["a move's destination", "mv old.py src/new.py", [join(MAIN, "src", "new.py")]],
    ["touch", "touch src/a.py", [join(MAIN, "src", "a.py")]],
    ["dd of=", "dd if=/dev/zero of=blob.bin count=1", [join(MAIN, "blob.bin")]],
    // BSD sed takes the backup suffix as its own word: an empty one names no file, nor the folder the command runs in.
    ["BSD sed -i with an empty suffix and -e", "sed -i '' -e 's/a/b/' src/a.py", [join(MAIN, "src", "a.py")]],
    ["BSD sed -i with an empty suffix", "sed -i '' 's/a/b/' src/a.py", [join(MAIN, "src", "a.py")]],
    ["a redirect after a subshell's cd, where the command started", "(cd ../w1; make) > build.log", [join(MAIN, "build.log")]],
    ["an absolute file after a cd it cannot follow", `cd "$WT" && touch ${join(W1, "a.py").replaceAll("\\", "/")}`, [join(W1, "a.py")]],
    ["a relative file after a cd it can follow again", `cd "$WT"; cd ${W1.replaceAll("\\", "/")}; touch a.py`, [join(W1, "a.py")]],
  ] as const)("names the file %s writes", (_name, command, targets) => {
    expect(commandReach(command, "posix", MAIN).targets).toEqual(targets);
  });

  it.each([
    ["a script", "python3 gen.py"],
    ["sed without -i", "sed 's/a/b/' src/a.py"],
    ["a redirect to /dev/null", "make > /dev/null 2>&1"],
    ["a descriptor duplication", "make 2>&1"],
    ["an input redirect", "wc -l < src/a.py"],
    ["a quoted >", "echo 'a > b'"],
    // After a cd Rerail cannot follow, a relative name could be anywhere: it guesses none.
    ["a relative file after a cd to a variable", "cd \"$WT\" && echo x > src/a.py"],
    ["a relative file after a cd home", "cd ~ && touch notes.txt"],
    ["a relative file after a bare cd, then a relative cd", "cd; cd repo && sed -i 's/a/b/' a.py"],
    ["git -C relative after a cd it cannot follow", "cd $WT && git -C sub checkout -- . > out.txt"],
  ] as const)("names no file for %s", (_name, command) => {
    expect(commandReach(command, "posix", MAIN).targets).toEqual([]);
  });

  it("names each source's name in a destination folder that exists", async () => {
    const folder = await realpath(await mkdtemp(join(tmpdir(), "rerail-reach-")));
    try {
      await mkdir(join(folder, "src"));
      expect(commandReach("cp a.ts src", "posix", folder).targets).toEqual([join(folder, "src", "a.ts")]);
      expect(commandReach("mv lib/b.ts src", "posix", folder).targets).toEqual([join(folder, "src", "b.ts")]);
      expect(commandReach("install -D tool.sh src", "posix", folder).targets).toEqual([join(folder, "src", "tool.sh")]);
      // A destination that is not a folder is the file the copy writes.
      expect(commandReach("cp a.ts src/new.ts", "posix", folder).targets).toEqual([join(folder, "src", "new.ts")]);
      // One that cannot be looked at (a link that loops) is no folder either, and reading it throws nothing.
      await writeFile(join(folder, "loop"), "");
      loopInPlace(join(folder, "loop"));
      expect(commandReach("cp a.ts loop/x", "posix", folder).targets).toEqual([join(folder, "loop", "x")]);
    } finally {
      await removeFolder(folder);
    }
  });

  it("reads a PowerShell command's location and writes", () => {
    expect(commandReach("Set-Location ../w1; Set-Content -Path src/a.py -Value x", "powershell", MAIN)).toEqual({
      folders: [W1], targets: [join(W1, "src", "a.py")],
    });
  });

  it("says a file under a target folder is reached", () => {
    expect(reaches(join(MAIN, "src"), join(MAIN, "src", "a.py"))).toBe(true);
    expect(reaches(join(MAIN, "src"), join(MAIN, "srcs", "a.py"))).toBe(false);
  });

  it.each([
    ["a plain pop", "git stash pop", [{ ref: "stash@{0}", folder: MAIN }]],
    ["an apply of an entry by number, after a cd", "cd ../w1 && git stash apply --index 2", [{ ref: "stash@{2}", folder: W1 }]],
    ["a pop through git -C and its own options", "git -c core.pager=cat -C ../w1 stash pop -q stash@{1}", [{ ref: "stash@{1}", folder: W1 }]],
    ["a stash push, which applies nothing", "git stash push -m wip", []],
    ["a stash named by an object id, left to the walk", "git stash apply 1a2b3c4d", []],
    ["a pop after a cd Rerail cannot follow", "cd $WT && git stash pop", []],
    ["two pops, the first two entries", "git stash pop && git stash pop", [{ ref: "stash@{0}", folder: MAIN }, { ref: "stash@{1}", folder: MAIN }]],
    ["an apply then a pop, one entry", "git stash apply && git stash pop", [{ ref: "stash@{0}", folder: MAIN }, { ref: "stash@{0}", folder: MAIN }]],
    ["a drop then a pop, the second entry", "git stash drop; git stash pop", [{ ref: "stash@{1}", folder: MAIN }]],
    ["a pop of what the command stashed, none", "git stash -m wip && make && git stash pop", []],
    ["a pop of the entry under what the command stashed", "git stash && git stash pop stash@{1}", [{ ref: "stash@{0}", folder: MAIN }]],
    ["a pop after a clear, none", "git stash clear; git stash pop", []],
  ] as const)("names the stash %s applies", (_name, command, applied) => {
    expect(stashesApplied(command, "posix", MAIN)).toEqual(applied);
  });

  // Git keeps one stash list for a repository, its subfolders and linked worktrees included.
  it("follows one stash list across a repository's folders and worktrees", async () => {
    const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-reach-")));
    try {
      const main = join(root, "main");
      await mkdir(join(main, "src"), { recursive: true });
      const git = (...args: string[]) => execFileSync("git", ["-c", "user.name=t", "-c", "user.email=t@t", ...args], { cwd: main, stdio: "ignore" });
      git("init", "-q");
      git("commit", "-q", "--allow-empty", "-m", "first");
      git("worktree", "add", "-q", "--detach", join(root, "linked"));
      expect(stashesApplied("cd src && git stash pop && cd .. && git stash pop", "posix", main)).toEqual([
        { ref: "stash@{0}", folder: join(main, "src") }, { ref: "stash@{1}", folder: main },
      ]);
      expect(stashesApplied("git stash pop && git -C ../linked stash pop", "posix", main)).toEqual([
        { ref: "stash@{0}", folder: main }, { ref: "stash@{1}", folder: join(root, "linked") },
      ]);
    } finally {
      await removeFolder(root);
    }
  });

  it("follows one stash list into a checkout whose .git links to a linked worktree's Git folder exactly when Git does", async () => {
    const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-reach-link-")));
    try {
      const main = join(root, "main");
      await mkdir(main);
      const git = (cwd: string, ...args: string[]) => runProgram("git", ["-c", "user.name=t", "-c", "user.email=t@t", ...args], { cwd });
      git(main, "init", "-q");
      git(main, "commit", "-q", "--allow-empty", "-m", "first");
      git(main, "worktree", "add", "-q", "--detach", join(root, "target"));
      await mkdir(join(root, "linked"));
      linkFolder(join(main, ".git", "worktrees", "target"), join(root, "linked", ".git"));
      // Git for Windows takes `..` off the junction's path first, and finds no repository there.
      const common = async (cwd: string) => {
        try {
          return await realpath(git(cwd, "rev-parse", "--path-format=absolute", "--git-common-dir").trim());
        } catch (error) {
          if (error instanceof ProgramFailed && error.run.status === 128) return undefined;
          throw error;
        }
      };
      const shared = await common(join(root, "linked")) === await common(main);
      expect(stashesApplied("git stash pop && git -C ../linked stash pop", "posix", main)).toEqual([
        { ref: "stash@{0}", folder: main }, { ref: shared ? "stash@{1}" : "stash@{0}", folder: join(root, "linked") },
      ]);
    } finally {
      await removeFolder(root);
    }
  });
});
