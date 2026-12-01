import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { commandReach, reaches } from "../../../../src/engine/code-rule/attribution/command-reach.js";

const MAIN = join("/", "repo", "main");
const W1 = join("/", "repo", "w1");

describe("a command's reach", () => {
  it.each([
    ["a plain command runs where it starts", "npm test", [MAIN], []],
    ["a leading cd moves the rest", "cd ../w1 && python3 gen.py", [W1], []],
    ["an absolute cd moves the rest", `cd ${W1}; make`, [W1], []],
    ["pushd moves the rest", "pushd ../w1 && make", [W1], []],
    ["git -C runs Git there", "git -C ../w1 status", [W1], []],
    ["a cd to a variable is not followed", "cd $WT && make", [MAIN], []],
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
    ["a copy's destination", "cp -r template/ src/", [join(MAIN, "src")]],
    ["a move's destination", "mv old.py src/new.py", [join(MAIN, "src", "new.py")]],
    ["touch", "touch src/a.py", [join(MAIN, "src", "a.py")]],
    ["dd of=", "dd if=/dev/zero of=blob.bin count=1", [join(MAIN, "blob.bin")]],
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
  ] as const)("names no file for %s", (_name, command) => {
    expect(commandReach(command, "posix", MAIN).targets).toEqual([]);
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
});
