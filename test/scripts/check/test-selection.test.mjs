// scripts/check/ci/test-selection.mjs: which unit test files a change can affect, and the shards that run them.
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import ts from "typescript";
import { describe, expect, it, onTestFinished, vi } from "vitest";
import { engineSources, isEngineInput } from "../../../scripts/check/ci/engine-inputs.mjs";
import { affected, namedPaths, names, outputs, SETUP, SHARDS, seen, select, shards, stringLiterals } from "../../../scripts/check/ci/test-selection.mjs";
import { fixturesPath } from "../../support/oracles.ts";
import { removeFolderSync } from "../../support/platform/remove-folder.ts";
import { assignShards, platformTimes, runMs } from "../../support/shards/shard-split.ts";
import { UNIT_TEST_TIMES } from "../../support/shards/unit-test-times.generated.ts";

const ROOT = fileURLToPath(new URL("../../..", import.meta.url));
// On this repository: its tracked files and engine sources, vitest's list and every test file's import closure, which
// take seconds here and grow with the repository and the runner's load: on CI's Windows runners 78 s for the prose
// case on main, past 110 s once the four packs-rerail files (each importing the pack validation for vitest's list)
// joined packs.test.ts, and past 230 s for the script under plain Node on a busy runner. So each such case waits for
// its answer with no limit of its own (vitest's 0): the answer decides, and CI's job limit ends a read that never ends.
const ON_THE_REPOSITORY = { timeout: 0 };

const literals = (text) => stringLiterals(ts, "x.ts", text);
const named = (file, text, top = ["packs", "native", "src", "test", ".rerail"]) => namedPaths(file, literals(text), new Set(top));
// The engine's inputs as engine-inputs.mjs's `engineSources` gives them: its crates' directories and the files it embeds.
const SOURCES = { dirs: ["native/", "accel/", "forest/", "languages/", "tools/bitlex/"], paths: new Set(["docs/rule-syntax/lib/core.rerail"]) };

describe("the paths a file names", () => {
  it("are its string literals, less the modules it imports", () => {
    const text = [
      'import { a } from "./a.js";',
      'export * from "./b.js";',
      'const c = await import("./c.js");',
      'vi.mock("./d.js");',
      'const p = join(root, "packs", `python/${name}`);',
    ].join("\n");
    expect(literals(text)).toEqual(["packs", "python/", ""]);
  });

  it("keep a path given to node:path's resolve, and drop a module given to require's or import.meta's", () => {
    const text = ['resolve("scripts/x.mjs");', 'path.resolve("scripts/y.mjs");', 'require.resolve("y");', 'import.meta.resolve("z");'].join("\n");
    expect(literals(text)).toEqual(["scripts/x.mjs", "scripts/y.mjs"]);
  });

  it("read from the root and, for ./ and ../, from the file's directory; one word only as a top-level entry", () => {
    const found = named("test/a/x.test.ts", 'f("packs"); f("src"); f("./data/in.json"); f("../../fixtures/host/*.json"); f("test"); f("no such word"); f("mode")');
    expect([...found.paths].sort()).toEqual(["data/in.json", "fixtures/host", "packs", "test/a/data/in.json"]);
    expect([...found.names]).toEqual(["in.json"]);
  });

  it("hold a changed file when they name it, a directory above it, or its file name", () => {
    const found = named("src/x.ts", 'f("packs"); f("bandit.expected.json")');
    expect(names(found, "packs/python/rules/a.rerail")).toBe(true);
    expect(names(found, "fixtures/host/lint-config/bandit/bandit.expected.json")).toBe(true);
    expect(names(found, "fixtures/host/other.json")).toBe(false);
  });
});

describe("what the tests see of a change", () => {
  it("is the addon for the engine's inputs and dist/ for src/", () => {
    expect(seen(["native/src/lib.rs", "src/cli/cli.ts"], SOURCES).sort()).toEqual(["dist/cli/cli.js", "native/rerail_engine.node", "native/src/lib.rs", "src/cli/cli.ts"]);
    expect(seen(["Cargo.lock"], SOURCES)).toContain("native/rerail_engine.node");
  });

  it("is the addon for a crate the engine reaches and a file it embeds outside native/, not for the rest", () => {
    expect(seen(["tools/bitlex/src/lib.rs"], SOURCES)).toContain("native/rerail_engine.node");
    expect(seen(["docs/rule-syntax/lib/core.rerail"], SOURCES)).toContain("native/rerail_engine.node");
    expect(seen(["src/engine/native.ts"], SOURCES)).not.toContain("native/rerail_engine.node");
    expect(seen(["docs/rule-syntax/README.md"], SOURCES)).not.toContain("native/rerail_engine.node");
  });

  it("takes the engine's inputs from engine-inputs.mjs", ON_THE_REPOSITORY, () => {
    const sources = engineSources(ROOT);
    expect(isEngineInput("tools/bitlex/Cargo.toml", sources)).toBe(true);
    expect(isEngineInput("docs/rule-syntax/lib/core.rerail", sources)).toBe(true);
    expect(isEngineInput("src/cli/index.ts", sources)).toBe(false);
  });
});

describe("affected", () => {
  // a imports lib.ts; b names "native" (the engine's loader); c spawns scripts/run.mjs, which imports helper.mjs.
  const closure = new Map([
    ["test/a.test.ts", new Set(["test/a.test.ts", "src/lib.ts"])],
    ["test/b.test.ts", new Set(["test/b.test.ts", "src/engine/native.ts"])],
    ["test/c.test.ts", new Set(["test/c.test.ts", "scripts/run.mjs", "scripts/helper.mjs"])],
  ]);
  const texts = { "src/engine/native.ts": 'join(root, "native", file)' };
  const graph = { closure, named: (file) => named(file, texts[file] ?? "") };
  const tests = [...closure.keys()];

  it("selects the tests whose closure holds the change, or names it", () => {
    expect(affected(tests, graph, ["src/lib.ts"], SOURCES)).toEqual(["test/a.test.ts"]);
    expect(affected(tests, graph, ["native/src/x.rs"], SOURCES)).toEqual(["test/b.test.ts"]);
    expect(affected(tests, graph, ["accel/src/y.rs"], SOURCES)).toEqual(["test/b.test.ts"]);
    expect(affected(tests, graph, ["tools/bitlex/src/z.rs"], SOURCES)).toEqual(["test/b.test.ts"]);
    expect(affected(tests, graph, ["scripts/helper.mjs"], SOURCES)).toEqual(["test/c.test.ts"]);
    expect(affected(tests, graph, ["docs/readme.md"], SOURCES)).toEqual([]);
  });
});

describe("the import closures", () => {
  /**
   * test-selection.mjs's `closures` over an empty folder, with esbuild's `build` given and a `stop` that records its
   * calls. The folder holds no file, so none names a path to bundle next and one round of builds runs: the entries
   * given and the setup files.
   */
  async function withEsbuild(build) {
    const stop = vi.fn(async () => {});
    vi.doMock("esbuild", () => ({ build, stop }));
    vi.resetModules();
    onTestFinished(() => {
      vi.doUnmock("esbuild");
      vi.resetModules();
    });
    const { closures } = await import("../../../scripts/check/ci/test-selection.mjs");
    const root = mkdtempSync(join(tmpdir(), "rerail-test-selection-"));
    onTestFinished(() => removeFolderSync(root));
    return { stop, closures: (entries) => closures(root, entries) };
  }

  // esbuild's service keeps its memory until it ends: left running in a test worker on Windows, it held about 7 GB
  // beside the next selection's own service.
  it("stop esbuild's service once their builds end, and once when a build fails", async () => {
    const output = { entryPoint: "a.test.ts", inputs: { "a.test.ts": {} }, imports: [] };
    const build = vi.fn(async () => ({ metafile: { inputs: {}, outputs: { "out/a.test.js": output } } }));
    const built = await withEsbuild(build);
    await built.closures(["a.test.ts"]);
    expect(built.stop).toHaveBeenCalledOnce();
    expect(built.stop.mock.invocationCallOrder[0]).toBeGreaterThan(Math.max(...build.mock.invocationCallOrder));
    const failed = await withEsbuild(
      vi.fn(async () => {
        throw new Error("The service was stopped");
      }),
    );
    await expect(failed.closures(["a.test.ts"])).rejects.toThrow("The service was stopped");
    expect(failed.stop).toHaveBeenCalledOnce();
  });

  // A build returns every entry's whole bundle at once: built together, every test file's came to about 480 MB and
  // the service to about 6 GB.
  it("bundle at most 50 entries a build, and keep each entry's closure", async () => {
    const build = vi.fn(async ({ entryPoints }) => ({
      metafile: { inputs: {}, outputs: Object.fromEntries(entryPoints.map((entry) => [`out/${entry}.js`, { entryPoint: entry, inputs: { [entry]: {}, "src/lib.ts": {} }, imports: [] }])) },
    }));
    const { closures } = await withEsbuild(build);
    const entries = Array.from({ length: 120 }, (_, i) => `test/t${i}.test.ts`);
    const { closure } = await closures(entries);
    // Each entry and setup file once, in builds of at most 50 entries, as few builds as that allows.
    const parts = build.mock.calls.map(([options]) => options.entryPoints);
    expect(parts.flat().sort()).toEqual([...entries, ...SETUP].sort());
    expect(Math.max(...parts.map((part) => part.length))).toBeLessThanOrEqual(50);
    expect(parts).toHaveLength(Math.ceil((entries.length + SETUP.length) / 50));
    for (const entry of entries) expect(closure.get(entry)).toEqual(new Set([entry, "src/lib.ts", ...SETUP]));
  });

  // esbuild decides which code is live across all the entries of one build, so a batch could in principle change an
  // entry's closure: here `x.ts` is reached only through a dynamic import in a function `a` never calls and `b` calls.
  it("give an entry the same closure built alone and built beside another entry", async () => {
    const files = {
      "a.test.ts": 'import { now } from "./lib.ts";\nconsole.log(now());\n',
      "b.test.ts": 'import { later } from "./lib.ts";\nconsole.log(await later());\n',
      "lib.ts": 'export const now = () => 1;\nexport const later = () => import("./x.ts");\n',
      "x.ts": "export const x = 1;\n",
    };
    const root = mkdtempSync(join(tmpdir(), "rerail-test-selection-"));
    onTestFinished(() => removeFolderSync(root));
    for (const path of [...SETUP, ...Object.keys(files)]) {
      mkdirSync(dirname(join(root, path)), { recursive: true });
      writeFileSync(join(root, path), files[path] ?? "");
    }
    const { closures } = await import("../../../scripts/check/ci/test-selection.mjs");
    const alone = (await closures(root, ["a.test.ts"])).closure;
    const beside = (await closures(root, ["a.test.ts", "b.test.ts"])).closure;
    expect(beside.get("b.test.ts")).toContain("x.ts");
    expect(beside.get("a.test.ts")).toEqual(alone.get("a.test.ts"));
  });
});

describe("shards and outputs", () => {
  // Ten files, 1,000 ms on each platform: one heavy file and nine light ones.
  const light = ["l1", "l2", "l3", "l4", "l5", "l6", "l7", "l8", "l9"].map((name) => `${name}.test.ts`);
  const files = { "h.test.ts": 910, ...Object.fromEntries(light.map((path) => [path, 10])) };
  const TIMES = { linux: { firstShardExtraMs: 0, files }, win32: { firstShardExtraMs: 0, files } };
  // Each unit job's platform in the times, and its output.
  const JOBS = [
    ["linux", "linux", "unit-shards"],
    ["windows", "win32", "windows-shards"],
  ];

  it("run as many shards as the larger of the selection's share of the files and of the job's time needs, at least one", () => {
    expect(shards("windows", ["h.test.ts"], 10, TIMES)).toEqual([1, 2, 3, 4, 5]);
    expect(shards("linux", ["h.test.ts"], 10, TIMES)).toEqual([1, 2, 3]);
    expect(shards("windows", light.slice(0, 5), 10, TIMES)).toEqual([1, 2, 3]);
    expect(shards("linux", light.slice(0, 5), 10, TIMES)).toEqual([1, 2]);
    expect(shards("windows", [], 10, TIMES)).toEqual([1]);
    expect(shards("windows", Object.keys(files), 10, TIMES)).toEqual([1, 2, 3, 4, 5]);
  });

  it("count each job by its own platform's times", () => {
    const swapped = { ...TIMES, win32: { firstShardExtraMs: 0, files: { ...files, "h.test.ts": 10, "l1.test.ts": 910 } } };
    expect(shards("windows", ["h.test.ts"], 10, swapped)).toEqual([1]);
    expect(shards("windows", ["l1.test.ts"], 10, swapped)).toEqual([1, 2, 3, 4, 5]);
    expect(shards("linux", ["l1.test.ts"], 10, swapped)).toEqual([1]);
  });

  it("run every shard when the times give the whole run no time", () => {
    const zero = { firstShardExtraMs: 0, files: Object.fromEntries(Object.keys(files).map((path) => [path, 0])) };
    expect(shards("windows", ["h.test.ts"], 10, { linux: zero, win32: zero })).toEqual([1, 2, 3, 4, 5]);
  });

  // The 186 of 552 test files CI selected for a change to the daemon's tests: a third of the files and three fifths of
  // Windows' time. Counted by the files, two Windows shards each held half of it, and one was cancelled at 15 minutes.
  it("hold no more time in a shard of a selection heavy by time than in a shard of every file", () => {
    const heavy = readFileSync(fixturesPath("host", "ci-shards", "heavy-selection.txt"), "utf8").split("\n").filter(Boolean);
    for (const [job, platform, output] of JOBS) {
      const times = platformTimes(UNIT_TEST_TIMES, platform);
      const count = JSON.parse(outputs({ unit: "some", tests: heavy, all: 552, windowsExtra: false })[output]).length;
      const wholeShard = runMs(Object.keys(times.files), times) / SHARDS[job];
      expect.soft(runMs(heavy, times) / count, `${job}: ${count} shards`).toBeLessThanOrEqual(wholeShard);
    }
  });

  // As the sequencer splits it, a shard of the selection holds no more than a shard of every file plus one file: the
  // split is even up to the last file it places.
  it("hold, in each shard of a selection the sequencer splits, at most a whole run's shard and one file", () => {
    for (const [job, platform, output] of JOBS) {
      const times = platformTimes(UNIT_TEST_TIMES, platform);
      const byPath = Object.keys(times.files).sort();
      const byTime = [...byPath].sort((a, b) => times.files[b] - times.files[a]);
      const tenth = Math.ceil(byPath.length / 10);
      const selections = [
        ...[1, 2, 5, 10, 20, 50, 100, 200, 300, 400].flatMap((k) => [byTime.slice(0, k), byTime.slice(-k)]),
        ...Array.from({ length: 10 }, (_, i) => byPath.slice(i * tenth, (i + 1) * tenth)),
      ];
      const wholeShard = runMs(byPath, times) / SHARDS[job];
      for (const selection of selections) {
        const count = JSON.parse(outputs({ unit: "some", tests: selection, all: byPath.length, windowsExtra: false })[output]).length;
        const loads = Array.from({ length: count }, (_, shard) => (shard === 0 ? times.firstShardExtraMs : 0));
        for (const [path, shard] of assignShards(selection, times, count)) loads[shard] += times.files[path];
        const heaviest = Math.max(...selection.map((path) => times.files[path]));
        expect(Math.max(...loads), `${job}: ${selection.length} files on ${count} shards`).toBeLessThanOrEqual(wholeShard + heaviest);
      }
    }
  });

  it("run no unit shard for none, and Windows' first shard when its hook test is selected", () => {
    expect(outputs({ unit: "none", tests: [], all: 449, windowsExtra: true })).toEqual({ unit: "none", "unit-tests": "", "unit-shards": "[]", "windows-shards": "[1]" });
    expect(outputs({ unit: "none", tests: [], all: 449, windowsExtra: false })["windows-shards"]).toBe("[]");
    expect(outputs({ unit: "some", tests: ["test/a.test.ts"], all: 449, windowsExtra: false })).toEqual({ unit: "some", "unit-tests": "test/a.test.ts", "unit-shards": "[1]", "windows-shards": "[1]" });
    expect(outputs({ unit: "all", tests: [], all: 449, windowsExtra: true })["unit-shards"]).toBe("[1,2,3]");
  });

  it("run Linux's shards and no Windows shard for prose alone", () => {
    expect(outputs({ unit: "some", tests: ["test/a.test.ts"], all: 449, windowsExtra: true, prose: true })).toEqual({ unit: "some", "unit-tests": "test/a.test.ts", "unit-shards": "[1]", "windows-shards": "[]" });
    expect(outputs({ unit: "none", tests: [], all: 449, windowsExtra: true, prose: true })["windows-shards"]).toBe("[]");
  });

  it("give a change of prose alone no Windows shard, and one that also changes code its Windows shards", ON_THE_REPOSITORY, async () => {
    const prose = await select(ROOT, [".changeset/x.md", "docs/release.md"]);
    expect(prose.prose).toBe(true);
    expect(outputs(prose)["windows-shards"]).toBe("[]");
    const code = await select(ROOT, [".changeset/x.md", "docs/release.md", "src/cli/cli.ts"]);
    expect(code.prose).toBe(false);
    expect(JSON.parse(outputs(code)["windows-shards"]).length).toBeGreaterThan(0);
  });

  // CI's select-tests job starts the script with plain Node, which strips the types of the .ts files it imports but,
  // unlike vitest, finds no .ts file for a .js import: an import it cannot find fails the script, and the job's fallback
  // runs every shard. The case waits for the script's exit, as the job does: its exit status and output decide. The
  // script also falls back to every shard itself when it fails, with exit 0 and its error on stderr, so each check
  // prints the exit, stderr and stdout.
  it("come from the script under plain Node as CI starts it, for a change of prose alone", ON_THE_REPOSITORY, () => {
    const dir = mkdtempSync(join(tmpdir(), "rerail-test-selection-"));
    onTestFinished(() => removeFolderSync(dir));
    const list = join(dir, "changed.txt");
    writeFileSync(list, "CHANGELOG.md\n");
    const options = { cwd: ROOT, encoding: "utf8" };
    const run = spawnSync(process.execPath, ["scripts/check/ci/test-selection.mjs", list, "--github"], options);
    const said = `exit status ${run.status}, signal ${run.signal}, spawn error ${run.error?.message ?? "none"}, stderr:\n${run.stderr}\nstdout:\n${run.stdout}`;
    expect(run.status, said).toBe(0);
    const lines = run.stdout.split(/\r?\n/u);
    expect(lines.filter((line) => /^unit-shards=\[[\d,]*\]$/u.test(line)), said).toHaveLength(1);
    expect(lines, said).toContain("windows-shards=[]");
    expect(run.stderr.split(/\r?\n/u).filter((line) => line !== "" && !line.startsWith("test-selection: ")), said).toEqual([]);
  });
});
