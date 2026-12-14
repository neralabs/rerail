// scripts/hotspots/hotspots.mjs: the bug-fix heatmap's reading of main's history and its counts.

import { describe, expect, it } from "vitest";
import { candidates, heat, isCode, options, parseLog, render } from "../../scripts/hotspots/hotspots.mjs";

const DAY = 24 * 60 * 60 * 1000;
const until = new Date("2026-11-30T23:59:59Z");
const counts = (path) => path.startsWith("src/");

/** `count` commits changing `paths`, one a day back from `daysAgo` days before `until`. */
const commits = (count, daysAgo, paths, fix) =>
  Array.from({ length: count }, (_, index) => ({
    sha: `${index}${daysAgo}${paths[0].length}`.padEnd(40, "a"),
    time: until.getTime() - (daysAgo + index) * DAY,
    subject: `Walks: change ${index} (#${index})`,
    fix,
    files: paths,
  }));

describe("parseLog", () => {
  it("reads each commit's files, and takes one that adds a fixed- changelog entry as a fix", () => {
    const record = (sha, subject, changes) => `\x1e${sha}\x1f2026-11-20T10:00:00-05:00\x1f${subject}\x1f\n${changes}\n`;
    const [added, edited, elsewhere] = parseLog(
      record("a", "Walks: read once (#909)", "M\tsrc/a.ts\nA\t.changelog/fixed-walk.md") +
        record("b", "Walks: wording (#910)", "D\tsrc/a.ts\nM\t.changelog/fixed-walk.md\nA\t.changelog/changed-x.md") +
        record("c", "Docs (#911)", "A\tdocs/.changelog/fixed-x.md\nA\t.changelog/fixed/x.md"),
    );
    expect(added).toEqual({ sha: "a", time: Date.parse("2026-11-20T15:00:00Z"), subject: "Walks: read once (#909)", fix: true, files: ["src/a.ts", ".changelog/fixed-walk.md"] });
    // Editing a fix entry that is already there, or adding an entry of another type or in another folder, is not a fix.
    expect(edited).toMatchObject({ fix: false, files: ["src/a.ts", ".changelog/fixed-walk.md", ".changelog/changed-x.md"] });
    expect(elsewhere.fix).toBe(false);
  });
});

describe("isCode", () => {
  it("counts hand-written product code only", () => {
    const generated = [{ generated: "src/engine/lists/", generator: "scripts/generate/x.mjs" }];
    for (const path of ["src/a.ts", "native/src/git_ignore.rs", "ui/state.js"]) expect(isCode(path, generated), path).toBe(true);
    for (const path of ["test/a.test.ts", "src/a.test.ts", "native/src/x/tests.rs", "src/a.generated.ts", "src/engine/lists/a.ts", "native/vendor/x/lib.rs", "docs/a.md", "src/a.json"]) {
      expect(isCode(path, generated), path).toBe(false);
    }
  });
});

describe("heat", () => {
  const history = [
    ...commits(4, 1, ["src/rule/walks.ts", "src/rule/bridge.ts", "test/walks.test.ts"], true),
    ...commits(3, 1, ["src/rule/bridge.ts"], true),
    ...commits(2, 1, ["src/rule/bridge.ts", "src/cli/cli.ts"], false),
    // Before the window, and a fix that changes no code: neither is counted.
    ...commits(5, 21, ["src/rule/old.ts"], true),
    ...commits(2, 1, ["docs/a.md"], true),
  ];
  const map = heat(history, { until, isCode: counts });

  it("counts, per code file, the window's pull requests and the fixes among them, most fixes first", () => {
    expect(map.prs).toBe(9);
    expect(map.fixes).toHaveLength(7);
    expect(map.files).toEqual([
      { path: "src/rule/bridge.ts", prs: 9, fixes: 7 },
      { path: "src/rule/walks.ts", prs: 4, fixes: 4 },
      { path: "src/cli/cli.ts", prs: 2, fixes: 0 },
    ]);
  });

  it("counts a pull request once for a folder, however many of its files it changes", () => {
    expect(map.folders).toEqual([
      { path: "src/rule", prs: 9, fixes: 7 },
      { path: "src/cli", prs: 2, fixes: 0 },
    ]);
  });

  it("renders every fix with its commit and the listed files it changed, and leaves files with few fixes out of the tables", () => {
    const text = render(map);
    expect(text).toContain("9 pull requests changed code on main in these 21 days, and 7 of them were bug fixes");
    expect(text).toContain("| `src/rule/walks.ts` | 4 | 4 |");
    expect(text).not.toContain("| `src/cli/cli.ts` |");
    expect(text.match(/^- 2026-11-\d\d `[0-9a]{10}` Walks: change \d \(#\d\): .*`src\/rule\/bridge\.ts`/gm)).toHaveLength(7);
    expect(text.match(/^- .*`src\/rule\/walks\.ts`/gm)).toHaveLength(4);
  });
});

describe("candidates", () => {
  const map = heat(
    [
      ...commits(14, 1, ["src/rule/bridge.ts"], true),
      ...commits(10, 1, ["src/rule/walks.ts"], true),
      // Nine fixes are too few; ten that are under half of a file's pull requests do not count either.
      ...commits(9, 1, ["src/rule/few.ts"], true),
      ...commits(10, 1, ["src/cli/busy.ts"], true),
      ...commits(11, 1, ["src/cli/busy.ts"], false),
    ],
    { until, isCode: counts },
  );

  it("names the files a branch changes that at least ten fixes changed, when they were half of the file's pull requests", () => {
    const found = candidates(map, ["src/rule/walks.ts", "src/rule/few.ts", "src/cli/busy.ts", "src/rule/bridge.ts", "README.md"]);
    expect(found.title).toBe("Refactor candidate: bridge.ts, 14 bug fixes in 14 pull requests in 21 days, and 1 more");
    expect(found.annotations.map((annotation) => [annotation.path, annotation.start_line, annotation.annotation_level])).toEqual([
      ["src/rule/bridge.ts", 1, "notice"],
      ["src/rule/walks.ts", 1, "notice"],
    ]);
    // Each file's newest twelve fixes, with their commits, and how many came before.
    expect(found.summary.match(/^- 2026-11-\d\d `[0-9a]{10}` Walks: change \d+ \(#\d+\)$/gm)).toHaveLength(22);
    expect(found.summary).toContain("- and 2 before them\n");
  });

  it("says nothing of a branch that changes no candidate", () => {
    expect(candidates(map, ["src/rule/few.ts", "src/cli/busy.ts", "docs/a.md"])).toBeUndefined();
  });
});

describe("options", () => {
  it("reads each flag with its value, and refuses a flag without one or one it does not know", () => {
    expect(options(["--branch", "--ref", "HEAD^1", "--head", "HEAD", "--json"])).toEqual({ branch: true, ref: "HEAD^1", head: "HEAD", json: true });
    expect(() => options(["--until", "--branch"])).toThrow("--until takes a value");
    expect(() => options(["--branch", "--ref"])).toThrow("--ref takes a value");
    expect(() => options(["--brunch"])).toThrow("unknown argument --brunch");
  });
});
