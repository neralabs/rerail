import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
vi.mock("node:fs", { spy: true });
vi.mock("../../../src/engine/catalog/rule-catalog.js", { spy: true });
import { runConfigCommand, type ConfigDocument } from "../../../src/cli/config/config-cli.js";
import { runningCoreVersion } from "../../../src/engine/index.js";
import type { NpmRunner } from "../../../src/runtime/index.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";

const roots: string[] = [];
afterEach(() => {
  vi.unstubAllEnvs();
  vi.mocked(fs.rmSync).mockRestore();
  vi.mocked(runningCoreVersion).mockReset();
  for (const root of roots.splice(0)) removeFolderSync(root);
});

function folder(prefix: string): string {
  const root = realpathSync(mkdtempSync(join(tmpdir(), prefix)));
  roots.push(root);
  return root;
}

function git(cwd: string, ...args: string[]): string {
  return execFileSync("git", ["-c", "user.email=test@example.com", "-c", "user.name=Test", ...args], { cwd, encoding: "utf8" }).trim();
}

/**
 * The Rerail the command runs as: core `version` (`runningCoreVersion()`), by default 0.3.2, the first that reads packs
 * in the manifest, with a home whose managed install is core `managed`.
 */
function runningRerail(version = "0.3.2", managed = version): string {
  const home = folder("rerail-config-home-");
  mkdirSync(join(home, "current"));
  writeFileSync(join(home, "current", "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: managed }));
  vi.stubEnv("RERAIL_HOME", home);
  vi.mocked(runningCoreVersion).mockReturnValue(version);
  return home;
}

/** A rule that flags `code` in Python files. */
const needle = (id: string, code: string): string => JSON.stringify({
  format: "rerail.policy/v1", id, revision: 1, mode: "steer", description: `Keep ${code} out of Python files.`,
  scope: { include: ["**/*.py"], exclude: [] },
  clauses: [{ id: "needle", violation: { code, anchor: "witness.span", message: `No ${code}` }, forbid: { regex: { pattern: code, source: "file.content" } } }],
});

/** A `.rerail` rule written for `engine`. */
const rerailRule = (id: string, engine = "0.3.0"): string => [
  `.policy "${id}" revision 1`,
  `.engine "${engine}"`,
  `.description "No ternaries."`,
  ".language typescript",
  ".mode steer",
  `.scope include "**/*"`,
  `.violation no_ternary(at: node) code "no-ternary" "Ternary operator used."`,
  `no_ternary(t) :- kind(t, "ternary_expression").`,
  "",
].join("\n");

/** Writes `files` (path → text) under `root`. */
function write(root: string, files: Record<string, string>): void {
  for (const [path, text] of Object.entries(files)) {
    mkdirSync(join(root, path, ".."), { recursive: true });
    writeFileSync(join(root, path), text);
  }
}

/** A Git repository holding `files` and the symbolic links `links` (path → target), committed. */
function repository(files: Record<string, string>, links: Record<string, string> = {}): string {
  const root = folder("rerail-config-repo-");
  git(root, "init", "--quiet", "--initial-branch=main");
  write(root, { "a.py": "a = 1\n", ...files });
  for (const [path, target] of Object.entries(links)) {
    mkdirSync(join(root, path, ".."), { recursive: true });
    symlinkSync(target, join(root, path));
  }
  git(root, "add", "-A");
  git(root, "commit", "--quiet", "-m", "seed");
  return root;
}

const manifest = (value: unknown): string => JSON.stringify(value);
const packsFile = (packs: unknown): string => JSON.stringify({ schema: "rerail.packs/1", packs });

/** Runs `rerail config <args>` in `root`, with `npm` for its registry; what it printed, and its exit code. */
async function config(root: string, ...args: string[]): Promise<{ status: number; out: string }> {
  return await configWith(undefined, root, ...args);
}

async function configWith(npm: NpmRunner | undefined, root: string, ...args: string[]): Promise<{ status: number; out: string }> {
  return await configIn({ npm, env: {} }, root, ...args);
}

/** `rerail config <args>` in `root` with `npm` for its registry and `env` for `RERAIL_CHANNEL`. */
async function configIn({ npm, env, home }: { npm: NpmRunner | undefined; env: NodeJS.ProcessEnv; home?: string }, root: string, ...args: string[]): Promise<{ status: number; out: string }> {
  const out: string[] = [];
  const status = await runConfigCommand(args, () => "usage", { cwd: root, out: { write: text => out.push(text) }, env, ...(npm === undefined ? {} : { npm }), ...(home === undefined ? {} : { home }) });
  return { status, out: out.join("") };
}

async function checkJson(root: string, ...args: string[]): Promise<{ status: number; document: ConfigDocument }> {
  const { status, out } = await config(root, "check", "--json", ...args);
  return { status, document: JSON.parse(out) as ConfigDocument };
}

/** The record's example pack list: a published pack with options, and a folder of rules kept in the repository. */
const PACKS = [{ id: "complexity", version: "0.1.9", config: { ceiling: 50 } }, { path: "packs/own" }];
const OWN_PACK = { "packs/own/own-rule.json": needle("own-rule", "OWN") };

describe("rerail config check", () => {
  it.each([
    {
      name: "packs in .rerail/rerail.json",
      files: { ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", packs: PACKS }), ...OWN_PACK },
      core: { range: ">=0.3.2-0", running: "0.3.2", satisfied: true },
      file: ".rerail/rerail.json",
    },
    {
      name: "packs in .rerail/packs.json alone",
      files: { ".rerail/packs.json": packsFile(PACKS), ...OWN_PACK },
      core: null,
      file: ".rerail/packs.json",
    },
  ])("is valid for $name, as rerail.config/1 says, from the working tree and from --rules-ref", async ({ files, core, file }) => {
    const home = runningRerail();
    const root = repository({ ...files, ".rerail/rules/mine.json": needle("mine", "MINE") });
    const expected: ConfigDocument = {
      schema: "rerail.config/1",
      valid: true,
      ref: null,
      core,
      channel: null,
      packs: {
        file,
        files: [file],
        list: [
          { from: "npm", id: "complexity", packageName: "@neralabs/rerail-pack-complexity", version: "0.1.9", config: { ceiling: 50 }, file },
          { from: "repository", path: "packs/own", file },
        ],
      },
      rules: { checked: true, files: 2 },
      problems: [],
    };
    expect(await checkJson(root)).toEqual({ status: 0, document: expected });
    expect(await checkJson(root, "--rules-ref", "HEAD")).toEqual({ status: 0, document: { ...expected, ref: "HEAD" } });
    expect(await config(root, "check")).toEqual({ status: 0, out: `This repository's Rerail configuration is valid: ${file} lists 2 packs, and its 2 rule files load.\n` });
    // Nothing was installed, and no database or daemon file was made: the home holds only what the test put there.
    expect(readdirSync(home)).toEqual(["current"]);
  });

  it("is valid for a tree with no configuration, which declares no packs", async () => {
    runningRerail();
    const { status, document } = await checkJson(repository({}));
    expect(status).toBe(0);
    expect(document).toMatchObject({ valid: true, core: null, packs: null, rules: { checked: true, files: 0 }, problems: [] });
  });

  it("checks core against the running Rerail, not the home's managed install of another version", async () => {
    runningRerail("0.3.3", "0.2.7");
    const { status, document } = await checkJson(repository({ ".rerail/rerail.json": manifest({ core: "^0.3.3-0", channel: "next" }) }));
    expect(status).toBe(0);
    expect(document).toMatchObject({ valid: true, core: { range: "^0.3.3-0", running: "0.3.3", satisfied: true }, problems: [] });
  });

  it("reports a core the running Rerail is outside, with the range it needs, and reads no rule", async () => {
    runningRerail();
    const root = repository({ ".rerail/rerail.json": manifest({ core: ">=9.0.0", packs: [] }) });
    expect(await checkJson(root)).toEqual({
      status: 1,
      document: {
        schema: "rerail.config/1",
        valid: false,
        ref: null,
        core: { range: ">=9.0.0", running: "0.3.2", satisfied: false },
        channel: null,
        packs: null,
        rules: { checked: false },
        problems: [{ file: ".rerail/rerail.json", message: "This repository needs Rerail >=9.0.0 (you have 0.3.2). Run rerail update." }],
      },
    });
    expect(await config(root, "check")).toEqual({ status: 1, out: ".rerail/rerail.json: This repository needs Rerail >=9.0.0 (you have 0.3.2). Run rerail update.\n" });
  });

  it.each([
    {
      name: "both files listing packs",
      files: { ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", packs: [] }), ".rerail/packs.json": packsFile([]) },
      problem: { file: ".rerail/packs.json", message: expect.stringMatching(/^\.rerail\/rerail\.json lists packs, and so does \.rerail\/packs\.json: /u) },
    },
    {
      name: "a manifest with packs whose core admits 0.3.1",
      files: { ".rerail/rerail.json": manifest({ core: ">=0.3.1", packs: [] }) },
      problem: { file: ".rerail/rerail.json", message: expect.stringContaining('Write "core": ">=0.3.2-0".') },
    },
    {
      name: "a listed folder not in the tree",
      files: { ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", packs: [{ id: "complexity", version: "0.1.9", folders: ["web"] }] }) },
      problem: { file: ".rerail/rerail.json", message: ".rerail/rerail.json lists the folder web for @neralabs/rerail-pack-complexity@0.1.9, which is not in the repository" },
    },
    {
      name: "a .rerail/packs.json that does not parse",
      files: { ".rerail/packs.json": "{" },
      problem: { file: ".rerail/packs.json", message: expect.stringMatching(/^\.rerail\/packs\.json is not valid JSON/u) },
    },
  ])("is not valid for $name, naming the file, and loads no rule then", async ({ files, problem }) => {
    runningRerail();
    const { status, document } = await checkJson(repository(files));
    expect(status).toBe(1);
    expect(document).toMatchObject({ valid: false, rules: { checked: false }, problems: [problem] });
  });

  // Each case loads its rules with the engine five times (working tree and ref, with and without --no-rules): a cold
  // engine compiles the first `.rerail` file of a run in seconds on a loaded machine.
  describe("the rule files in the repository", { timeout: 60_000 }, () => {
    const listed = { ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", packs: [{ path: "packs/own" }] }), ...OWN_PACK };
    it.each([
      { name: "a .rerail file with a syntax error", files: { ".rerail/rules/broken.rerail": ".policy \"broken\" revision 1\n.engine \"0.3.0\"\nno_ternary(t) :- (\n" }, file: ".rerail/rules/broken.rerail" },
      { name: "a JSON rule document that does not parse", files: { ".rerail/rules/broken.json": "{" }, file: ".rerail/rules/broken.json" },
      { name: "a JSON rule document that is not a rule", files: { ".rerail/rules/broken.json": JSON.stringify({ format: "rerail.policy/v1", id: "broken" }) }, file: ".rerail/rules/broken.json" },
      { name: "a .rerail file written for a later engine", files: { ".rerail/rules/later.rerail": rerailRule("later", "99.0.0") }, file: ".rerail/rules/later.rerail" },
      { name: "a broken file in a path pack", files: { "packs/own/broken.json": "{" }, file: ".rerail/rerail.json", names: "broken.json" },
    ])("is not valid for $name, naming the file, from the working tree and from --rules-ref; --no-rules skips it", async ({ files, file, names }) => {
      runningRerail();
      const root = repository({ ...listed, ".rerail/rules/mine.rerail": rerailRule("mine"), ...files });
      for (const ref of [[], ["--rules-ref", "HEAD"]]) {
        const { status, document } = await checkJson(root, ...ref);
        expect(status, JSON.stringify(document)).toBe(1);
        expect(document.rules.checked).toBe(true);
        expect(document.problems).toEqual([{ file, message: expect.stringContaining(names ?? "") }]);
        expect(await checkJson(root, ...ref, "--no-rules")).toMatchObject({ status: 0, document: { valid: true, rules: { checked: false }, problems: [] } });
      }
      const human = await config(root, "check");
      expect(human.status).toBe(1);
      expect(human.out).toContain(names ?? file);
    });

    it("is not valid for a path pack's config its rules do not declare, as a scan refuses it", async () => {
      runningRerail();
      const root = repository({ ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", packs: [{ path: "packs/own", config: { ceiling: 3 } }] }), ...OWN_PACK });
      const { status, document } = await checkJson(root);
      expect(status).toBe(1);
      expect(document.problems).toEqual([{ file: ".rerail/rerail.json", message: expect.stringContaining("sets config.ceiling for packs/own, which no rule of that pack declares") }]);
    });

    it("counts a valid .rerail rule among the files that load", async () => {
      runningRerail();
      const { status, document } = await checkJson(repository({ ".rerail/rules/mine.rerail": rerailRule("mine") }));
      expect({ status, rules: document.rules, problems: document.problems }).toEqual({ status: 0, rules: { checked: true, files: 1 }, problems: [] });
    });

    it("is valid for packs a team on 0.2 keeps in nested folders, with core >=0.2.1, on each release from 0.3.0 on", async () => {
      const keptPack = (folder: string, id: string, rules: readonly string[]): Record<string, string> => ({
        [`${folder}/.rerail/pack.json`]: JSON.stringify({
          format: "rerail.rule-pack/v1", id, name: id, category: "repository", covers: "The team's rules.", reason: "kept in the repository",
          match: { any: [{ files: ["**/*.ts"], label: "*.ts files" }] },
          rules: rules.map(rule => ({ id: rule, document: `rules/${rule}.rerail`, title: rule, group: id, on: rule !== rules[0] })),
        }),
        [`${folder}/.rerail/package.json`]: JSON.stringify({ name: `@acme/rerail-pack-${id}`, version: "1.0.0", private: true, files: ["pack.json", "rules"], peerDependencies: { "@neralabs/rerail": ">=0.2.1" } }),
        ...Object.fromEntries(rules.map(rule => [`${folder}/.rerail/rules/${rule}.rerail`, rerailRule(rule, "0.2.4").replace(`.engine "0.2.4"\n`, "")])),
        [`${folder}/.rerail/cases/${rules[0]}.ts`]: "const a = b ? 1 : 2;\n",
      });
      const root = repository({
        ".rerail/packs.json": packsFile([{ path: "web/.rerail" }, { path: "kit/.rerail", folders: ["kit"] }]),
        "kit/index.ts": "export const kit = 1;\n",
        ...keptPack("web", "web-rules", ["web-one", "web-two"]),
        ...keptPack("kit", "kit-rules", ["kit-one"]),
      });
      for (const version of ["0.3.0", "0.3.3", "0.3.4-canary.1", "0.3.4"]) {
        runningRerail(version);
        const { status, document } = await checkJson(root);
        expect({ version, status, rules: document.rules, problems: document.problems }).toEqual({ version, status: 0, rules: { checked: true, files: 3 }, problems: [] });
      }
    });
  });

  describe("a folder's own configuration, which the file above it references", { timeout: 60_000 }, () => {
    const WEB = "web/.rerail/rerail.json";
    const API = "web/api/.rerail/rerail.json";
    const monorepo = (web: unknown, more: Record<string, string> = {}): Record<string, string> => ({
      ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", configs: ["web"] }),
      [WEB]: manifest(web),
      ...more,
    });

    it("reads the referenced files, two levels down, naming each pack's file, from the working tree and from --rules-ref", async () => {
      runningRerail();
      const root = repository(monorepo(
        { packs: [{ id: "complexity", version: "0.1.9" }, { path: "packs/own", folders: ["src"] }], configs: ["api"] },
        {
          "web/src/a.py": "a = 1\n",
          "web/packs/own/own-rule.json": needle("own-rule", "OWN"),
          "web/.rerail/rules/web-rule.json": needle("web-rule", "WEB"),
          [API]: manifest({ packs: [{ id: "complexity", version: "0.1.9" }] }),
          // No file references this one, so it is not read: its text would be refused.
          "admin/.rerail/rerail.json": "{",
        },
      ));
      for (const ref of [[], ["--rules-ref", "HEAD"]]) {
        const { status, document } = await checkJson(root, ...ref);
        expect({ status, packs: document.packs, rules: document.rules, problems: document.problems }).toEqual({
          status: 0,
          packs: {
            file: ".rerail/rerail.json",
            files: [".rerail/rerail.json", WEB, API],
            list: [
              { from: "npm", id: "complexity", packageName: "@neralabs/rerail-pack-complexity", version: "0.1.9", folders: ["web"], file: WEB },
              { from: "repository", path: "web/packs/own", folders: ["web/src"], file: WEB },
              { from: "repository", path: "web/.rerail", folders: ["web"], file: WEB },
              { from: "npm", id: "complexity", packageName: "@neralabs/rerail-pack-complexity", version: "0.1.9", folders: ["web/api"], file: API },
            ],
          },
          rules: { checked: true, files: 2 },
          problems: [],
        });
      }
    });

    it.each([
      {
        name: "a referenced folder without the file",
        files: { ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", configs: ["web"] }), "web/a.py": "" },
        problem: { file: ".rerail/rerail.json", message: ".rerail/rerail.json lists web in configs, which holds no web/.rerail/rerail.json" },
      },
      {
        name: "a referenced folder holding a .rerail/packs.json instead",
        files: { ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", configs: ["web"] }), "web/.rerail/packs.json": packsFile([]) },
        problem: { file: ".rerail/rerail.json", message: expect.stringContaining("which holds no web/.rerail/rerail.json, only a .rerail/packs.json") },
      },
      {
        name: "a referenced file with a core",
        files: monorepo({ core: ">=0.3.2-0", packs: [] }),
        problem: { file: WEB, message: expect.stringMatching(/^web\/\.rerail\/rerail\.json has a core, /u) },
      },
      {
        name: "a referenced pack without a version under a top-level core that admits releases before 0.3.3",
        files: monorepo({ packs: [{ id: "complexity" }] }),
        problem: { file: WEB, message: expect.stringMatching(/^web\/\.rerail\/rerail\.json, which \.rerail\/rerail\.json references, lists @neralabs\/rerail-pack-complexity without a version, which Rerail reads from 0\.3\.3, /u) },
      },
      {
        name: "a path that leaves its folder",
        files: monorepo({ packs: [{ path: "../packs/own" }] }),
        problem: { file: WEB, message: expect.stringMatching(/^web\/\.rerail\/rerail\.json packs\[0\]\.path "\.\.\/packs\/own" must name a folder inside/u) },
      },
      {
        name: "folders that leave their folder",
        files: monorepo({ packs: [{ id: "complexity", version: "0.1.9", folders: ["../admin"] }] }),
        problem: { file: WEB, message: expect.stringMatching(/^web\/\.rerail\/rerail\.json packs\[0\]\.folders\[0\] "\.\.\/admin" must name a folder inside/u) },
      },
      {
        name: "a reference that leaves its folder",
        files: monorepo({ packs: [], configs: ["../admin"] }),
        problem: { file: WEB, message: expect.stringMatching(/^web\/\.rerail\/rerail\.json configs\[0\] "\.\.\/admin" must name a folder inside/u) },
      },
      {
        name: "one pack at two versions in two files",
        files: {
          ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", packs: [{ id: "complexity", version: "0.1.9" }], configs: ["web"] }),
          [WEB]: manifest({ packs: [{ id: "complexity", version: "0.1.8" }] }),
        },
        problem: { file: WEB, message: expect.stringMatching(/^\.rerail\/rerail\.json and web\/\.rerail\/rerail\.json list @neralabs\/rerail-pack-complexity at 0\.1\.9 and 0\.1\.8: /u) },
      },
      {
        name: "one pack pinned in one file and following the channel in another",
        files: {
          ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", packs: [{ id: "complexity", version: "0.1.9" }], configs: ["web"] }),
          [WEB]: manifest({ packs: [{ id: "complexity" }] }),
        },
        problem: { file: WEB, message: expect.stringMatching(/^\.rerail\/rerail\.json and web\/\.rerail\/rerail\.json list @neralabs\/rerail-pack-complexity at 0\.1\.9 and the channel's version: /u) },
      },
      {
        name: "one pack with two configs in two files",
        files: {
          ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", packs: [{ id: "complexity", version: "0.1.9", config: { ceiling: 50 } }], configs: ["web"] }),
          [WEB]: manifest({ packs: [{ id: "complexity", version: "0.1.9", config: { ceiling: 10 } }] }),
        },
        problem: { file: WEB, message: expect.stringContaining("set different config for @neralabs/rerail-pack-complexity") },
      },
      {
        // The top level wins: a folder cannot turn a rule of the top level's off by reusing its id.
        name: "a folder's rule that reuses the id of a rule of the top level's",
        files: monorepo({ packs: [] }, {
          ".rerail/rules/no-secrets.json": needle("no-secrets", "SECRET"),
          "web/.rerail/rules/x.json": needle("no-secrets", "MATCHESNOTHING"),
        }),
        problem: { file: WEB, message: expect.stringMatching(/^web\/\.rerail\/rerail\.json brings in the rule no-secrets \(in web\/\.rerail\), which the top level's \.rerail\/rules\/no-secrets\.json already holds: /u) },
      },
      {
        name: "two referenced folders whose rules share an id",
        files: {
          ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", configs: ["web", "api"] }),
          [WEB]: manifest({ packs: [] }),
          "web/.rerail/rules/shared.json": needle("shared", "WEB"),
          "api/.rerail/rerail.json": manifest({ packs: [] }),
          "api/.rerail/rules/shared.json": needle("shared", "API"),
        },
        problem: {
          file: "api/.rerail/rerail.json",
          message: expect.stringMatching(/^api\/\.rerail\/rerail\.json brings in the rule shared \(in api\/\.rerail\), which web\/\.rerail \(listed in web\/\.rerail\/rerail\.json\) already holds: /u),
        },
      },
      {
        name: "two folder packs whose paths give one pack id",
        files: {
          ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", packs: [{ path: "a/b/.rerail" }, { path: "a-b/.rerail" }] }),
          "a/b/.rerail/rules/one.json": needle("one", "ONE"),
          "a-b/.rerail/rules/two.json": needle("two", "TWO"),
        },
        problem: {
          file: ".rerail/rerail.json",
          message: expect.stringMatching(/^\.rerail\/rerail\.json lists a-b\/\.rerail, whose pack id a-b-rerail is also the id of a\/b\/\.rerail \(listed in \.rerail\/rerail\.json\): /u),
        },
      },
      {
        name: "an entry for a folder's own rules that judges other folders than they do",
        files: {
          ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", packs: [{ path: "web/.rerail" }], configs: ["web"] }),
          [WEB]: manifest({ packs: [] }),
          "web/.rerail/rules/web-rule.json": needle("web-rule", "WEB"),
        },
        problem: {
          file: ".rerail/rerail.json",
          message: expect.stringMatching(/^\.rerail\/rerail\.json lists web\/\.rerail as a pack judging the whole repository, and it is web's own rules, which web\/\.rerail\/rerail\.json runs judging web alone: /u),
        },
      },
      {
        name: "a folder two files reference",
        files: {
          ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", configs: ["web", "web/api"] }),
          [WEB]: manifest({ packs: [], configs: ["api"] }),
          [API]: manifest({ packs: [] }),
          "web/api/.rerail/rules/api-rule.json": needle("api-rule", "API"),
        },
        problem: {
          file: WEB,
          message: "web/.rerail/rerail.json lists web/api in configs, and so does .rerail/rerail.json: a folder's configuration is referenced from one place, so remove one of the references",
        },
      },
      {
        name: "a reference with a control character",
        files: { ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", configs: ["a\u0000b"] }) },
        problem: { file: ".rerail/rerail.json", message: '.rerail/rerail.json configs[0] "a\\u0000b" has a control character' },
      },
      {
        name: "a referenced file's path with a control character",
        files: monorepo({ packs: [{ path: "a\u0000b" }] }),
        problem: { file: WEB, message: expect.stringContaining('web/.rerail/rerail.json packs[0].path "a\\u0000b" has a control character') },
      },
      {
        name: "a referenced file over 16 KiB",
        files: { ...monorepo({ packs: [] }), [WEB]: `${manifest({ packs: [] })}${" ".repeat(16 * 1024)}` },
        problem: { file: WEB, message: "web/.rerail/rerail.json is larger than 16 KiB" },
      },
    ])("is not valid for $name, naming the file, from the working tree and from --rules-ref", async ({ files, problem }) => {
      runningRerail();
      const root = repository(files);
      for (const ref of [[], ["--rules-ref", "HEAD"]]) {
        const { status, document } = await checkJson(root, ...ref);
        // At a ref the same problem names its file after `HEAD:`.
        expect({ status, problems: document.problems }).toEqual({ status: 1, problems: [ref.length === 0 ? problem : { file: problem.file, message: expect.stringContaining(`HEAD:${problem.file}`) }] });
      }
    });

    it("names the folder's file when a folder's rule reuses a rule id of the top level's, in its words", async () => {
      runningRerail();
      const root = repository(monorepo({ packs: [] }, {
        ".rerail/rules/no-secrets.json": needle("no-secrets", "SECRET"),
        "web/.rerail/rules/x.json": needle("no-secrets", "MATCHESNOTHING"),
      }));
      expect(await config(root, "check")).toEqual({
        status: 1,
        out: "web/.rerail/rerail.json brings in the rule no-secrets (in web/.rerail), which the top level's .rerail/rules/no-secrets.json already holds: a rule id names one rule across the top level and every folder it references, so rename one of them\n",
      });
    });

    it.skipIf(process.platform === "win32").each([
      { name: "the folder's .rerail", links: { "web/.rerail": "shared" }, files: { "web/shared/rerail.json": manifest({ packs: [] }) } },
      { name: "the folder's file", links: { [WEB]: "../shared.json" }, files: { "web/shared.json": manifest({ packs: [] }) } },
    ])("is not valid for a symbolic link at $name, from the working tree and from --rules-ref", async ({ links, files }) => {
      runningRerail();
      const root = repository({ ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", configs: ["web"] }), ...files }, links);
      for (const ref of ["", "HEAD"]) {
        const { status, document } = await checkJson(root, ...ref === "" ? [] : ["--rules-ref", ref]);
        const named = ref === "" ? "" : `${ref}:`;
        expect({ status, problems: document.problems }).toEqual({
          status: 1,
          problems: [{ file: ".rerail/rerail.json", message: `${named}.rerail/rerail.json lists web in configs, whose path goes through a symbolic link` }],
        });
      }
    });

    it.skipIf(process.platform === "win32" || process.getuid?.() === 0)("is not valid for a referenced file it may not read, and says why instead of failing", async () => {
      runningRerail();
      const root = repository(monorepo({ packs: [] }));
      chmodSync(join(root, WEB), 0o000);
      try {
        const { status, document } = await checkJson(root);
        expect({ status, problems: document.problems }).toEqual({
          status: 1,
          problems: [{ file: WEB, message: expect.stringMatching(/^web\/\.rerail\/rerail\.json cannot be read: .*EACCES/u) }],
        });
      } finally {
        chmodSync(join(root, WEB), 0o644);
      }
    });

    it.each([
      {
        name: "a folder whose .rerail/rules holds no rule document",
        files: monorepo({ packs: [] }, { "web/.rerail/rules/.gitkeep": "" }),
        list: [],
      },
      {
        name: "the entry for a folder's own rules that judges that folder, as configs runs them",
        files: {
          ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", packs: [{ path: "web/.rerail", folders: ["web"] }], configs: ["web"] }),
          [WEB]: manifest({ packs: [] }),
          "web/.rerail/rules/web-rule.json": needle("web-rule", "WEB"),
        },
        list: [{ from: "repository", path: "web/.rerail", folders: ["web"], file: ".rerail/rerail.json" }],
      },
      {
        name: "packs in .rerail/packs.json and configs in .rerail/rerail.json",
        files: {
          ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", configs: ["web"] }),
          ".rerail/packs.json": packsFile([{ id: "complexity", version: "0.1.9" }]),
          [WEB]: manifest({ packs: [] }),
          "web/.rerail/rules/web-rule.json": needle("web-rule", "WEB"),
        },
        list: [
          { from: "npm", id: "complexity", packageName: "@neralabs/rerail-pack-complexity", version: "0.1.9", file: ".rerail/packs.json" },
          { from: "repository", path: "web/.rerail", folders: ["web"], file: WEB },
        ],
      },
    ])("is valid for $name, from the working tree and from --rules-ref", async ({ files, list }) => {
      runningRerail();
      const root = repository(files);
      for (const ref of [[], ["--rules-ref", "HEAD"]]) {
        const { status, document } = await checkJson(root, ...ref);
        expect({ status, list: document.packs?.list, problems: document.problems }).toEqual({ status: 0, list, problems: [] });
      }
    });

    it("stops reading past 256 configuration files at a ref whose trees reuse one subtree under many names", async () => {
      runningRerail();
      const root = repository({});
      const run = (args: string[], input: string): string => execFileSync("git", args, { cwd: root, input, encoding: "utf8" }).trim();
      const rerailFolder = (value: unknown): string => run(["mktree"], `100644 blob ${run(["hash-object", "-w", "--stdin"], manifest(value))}\trerail.json\n`);
      // Each level's folder references `a` and `b`, which are both the level below: nine levels are 1,023 files to read
      // from a few dozen objects.
      let level = run(["mktree"], `040000 tree ${rerailFolder({ packs: [] })}\t.rerail\n`);
      for (let depth = 0; depth < 8; depth += 1) {
        level = run(["mktree"], [`040000 tree ${rerailFolder({ packs: [], configs: ["a", "b"] })}\t.rerail`, `040000 tree ${level}\ta`, `040000 tree ${level}\tb`, ""].join("\n"));
      }
      const top = run(["mktree"], [`040000 tree ${rerailFolder({ core: ">=0.3.2-0", configs: ["a", "b"] })}\t.rerail`, `040000 tree ${level}\ta`, `040000 tree ${level}\tb`, ""].join("\n"));
      const commit = run(["-c", "user.email=test@example.com", "-c", "user.name=Test", "commit-tree", top, "-m", "doubling"], "");
      const { status, document } = await checkJson(root, "--rules-ref", commit);
      expect({ status, problems: document.problems }).toEqual({
        status: 1,
        problems: [{ file: expect.stringMatching(/\.rerail\/rerail\.json$/u), message: expect.stringContaining("past the 256 configuration files Rerail reads for one repository, the top level's among them") }],
      });
    });
  });

  it("answers a --rules-ref that names no commit with a document that is not valid and names the ref, or a line without --json", async () => {
    runningRerail();
    const root = repository({ ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", packs: [] }) });
    const { status, document } = await checkJson(root, "--rules-ref", "no-such-ref");
    expect({ status, document }).toEqual({
      status: 1,
      document: {
        schema: "rerail.config/1", valid: false, ref: "no-such-ref", core: null, channel: null, packs: null, rules: { checked: false },
        problems: [{ file: "", message: expect.stringMatching(/^Cannot resolve --rules-ref no-such-ref in /u) }],
      },
    });
    const { status: plainStatus, out } = await config(root, "check", "--rules-ref", "no-such-ref");
    expect({ status: plainStatus, out }).toEqual({ status: 1, out: expect.stringMatching(/^Cannot resolve --rules-ref no-such-ref in .*\n$/su) });
  });

  it("refuses an option it does not know, as the CLI's other commands do", async () => {
    runningRerail();
    await expect(config(repository({}), "check", "--fix")).rejects.toThrow(/^Unknown config check option: --fix/u);
  });
});

describe("rerail config migrate", () => {
  const ENTRIES = [{ path: "packs/own", folders: ["packs"] }, { id: "complexity", version: "0.1.9", config: { ceiling: 50 } }];

  it.each([
    { name: "without a manifest, writing core >=0.3.2-0", files: {}, running: "0.3.2", written: { core: ">=0.3.2-0", packs: ENTRIES } },
    { name: "keeping a manifest's core that admits no release before 0.3.2", files: { ".rerail/rerail.json": manifest({ core: ">=0.3.2" }) }, running: "0.3.2", written: { core: ">=0.3.2", packs: ENTRIES } },
    {
      name: "keeping the channel a manifest names",
      files: { ".rerail/rerail.json": manifest({ core: ">=0.3.3-0", channel: "next" }) },
      running: "0.3.3",
      written: { core: ">=0.3.3-0", channel: "next", packs: ENTRIES },
    },
    {
      name: "setting core to the channel's floor for a manifest whose core admits releases that do not read channel",
      files: { ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", channel: "canary" }) },
      running: "0.3.3",
      written: { core: ">=0.3.3-0", channel: "canary", packs: ENTRIES },
    },
    {
      name: "setting core to the channel's floor for a manifest that references a folder whose own file lists a pack without version",
      files: { ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", configs: ["web"] }), "web/.rerail/rerail.json": manifest({ packs: [{ id: "react" }] }), "web/a.py": "" },
      running: "0.3.3",
      written: { core: ">=0.3.3-0", packs: ENTRIES, configs: ["web"] },
    },
  ])("moves the entries as written and in order $name, and removes .rerail/packs.json", async ({ files, running, written }) => {
    runningRerail(running);
    const root = repository({ ".rerail/packs.json": packsFile(ENTRIES), ...OWN_PACK, ...files });
    const { status, out } = await config(root, "migrate");
    expect(status).toBe(0);
    expect(out.indexOf("A Rerail release before 0.3.0 reads neither")).toBe(0);
    expect(out).toContain("Moved 2 packs from .rerail/packs.json into .rerail/rerail.json and removed .rerail/packs.json.");
    expect(readFileSync(join(root, ".rerail", "rerail.json"), "utf8")).toBe(`${JSON.stringify(written, null, 2)}\n`);
    expect(existsSync(join(root, ".rerail", "packs.json"))).toBe(false);
    expect(await checkJson(root)).toMatchObject({ status: 0, document: { valid: true, packs: { file: ".rerail/rerail.json" } } });
  });

  it("says to remove .rerail/packs.json by hand when it cannot be removed after .rerail/rerail.json is written", async () => {
    runningRerail();
    const root = repository({ ".rerail/packs.json": packsFile(ENTRIES), ...OWN_PACK });
    const real = (await vi.importActual<typeof fs>("node:fs")).rmSync;
    vi.mocked(fs.rmSync).mockImplementation((path, options) => {
      if (String(path).endsWith("packs.json")) throw Object.assign(new Error("EACCES: permission denied, unlink"), { code: "EACCES" });
      return real(path, options);
    });
    const { status, out } = await config(root, "migrate");
    expect(status).toBe(1);
    expect(out).toContain("Wrote .rerail/rerail.json; remove .rerail/packs.json by hand: it could not be removed (EACCES: permission denied, unlink), and a repository that lists its packs in both files is refused.\n");
    expect(JSON.parse(readFileSync(join(root, ".rerail", "rerail.json"), "utf8"))).toEqual({ core: ">=0.3.2-0", packs: ENTRIES });
    expect(existsSync(join(root, ".rerail", "packs.json"))).toBe(true);
  });

  it.each([
    {
      name: "a core it would have to rewrite",
      files: { ".rerail/packs.json": packsFile(ENTRIES), ".rerail/rerail.json": manifest({ core: ">=0.3.1" }), ...OWN_PACK },
      says: 'Write "core": ">=0.3.2-0" in .rerail/rerail.json, then run rerail config migrate again.',
    },
    {
      name: "a result that is not valid",
      files: { ".rerail/packs.json": packsFile([{ path: "packs/gone" }]) },
      says: ".rerail/rerail.json lists packs/gone, which is not in the repository",
    },
    {
      name: "a configuration that is not valid now",
      files: { ".rerail/packs.json": packsFile([]), ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", packs: [] }) },
      says: ".rerail/rerail.json lists packs, and so does .rerail/packs.json",
    },
    {
      name: "a manifest whose core it raises to the channel's floor, and which references a folder without its file",
      files: { ".rerail/packs.json": packsFile(ENTRIES), ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", channel: "canary", configs: ["web"] }), ...OWN_PACK, "web/a.py": "" },
      says: ".rerail/rerail.json lists web in configs, which holds no web/.rerail/rerail.json",
      running: "0.3.3",
    },
  ])("writes nothing for $name, and says why", async ({ files, says, running }) => {
    runningRerail(running);
    const root = repository(files);
    const { status, out } = await config(root, "migrate");
    expect(status).toBe(1);
    expect(out).toMatch(/^Nothing was moved: /u);
    expect(out).toContain(says);
    expect(out).not.toContain("A Rerail release before 0.3.0");
    expect(git(root, "status", "--porcelain")).toBe("");
  });

  it.each([
    { name: "no .rerail/packs.json", files: {}, says: "There is nothing to move: this repository has no .rerail/packs.json.\n" },
    { name: "packs already in .rerail/rerail.json", files: { ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", packs: [] }) }, says: "There is nothing to move: .rerail/rerail.json already lists this repository's packs.\n" },
  ])("says there is nothing to move with $name", async ({ files, says }) => {
    runningRerail();
    const root = repository(files);
    expect(await config(root, "migrate")).toEqual({ status: 0, out: says });
    expect(git(root, "status", "--porcelain")).toBe("");
  });

  it.each([
    { name: "names a channel", files: { ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", channel: "next" }) } },
    {
      name: "lists a pack without version, beside a pinned one and a folder in the repository",
      files: { ".rerail/rerail.json": manifest({ core: "^0.3.2-0", packs: [{ id: "react", folders: ["web"] }, { path: "packs/own" }, { id: "complexity", version: "0.1.9", config: { ceiling: 50 } }] }), ...OWN_PACK, "web/a.py": "" },
    },
    {
      name: "references a folder whose own file lists a pack without version",
      files: { ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", configs: ["web"] }), "web/.rerail/rerail.json": manifest({ packs: [{ id: "react" }] }), "web/a.py": "" },
    },
  ])("with nothing to move, sets core alone to the channel's floor for a manifest already on .rerail/rerail.json that $name", async ({ files }) => {
    runningRerail("0.3.3");
    const root = repository(files);
    const before = JSON.parse(files[".rerail/rerail.json"]) as Record<string, unknown>;
    expect(await checkJson(root)).toMatchObject({ status: 1, document: { valid: false } });
    expect(await config(root, "migrate")).toEqual({
      status: 0,
      out: 'Set "core" to ">=0.3.3-0": the oldest Rerail that reads "channel", or a pack without "version", is 0.3.3.\nNo other value in .rerail/rerail.json changed; it is written back as indented JSON. Commit the change.\n',
    });
    expect(readFileSync(join(root, ".rerail", "rerail.json"), "utf8")).toBe(`${JSON.stringify({ ...before, core: ">=0.3.3-0" }, null, 2)}\n`);
    expect(git(root, "status", "--porcelain")).toBe("M .rerail/rerail.json");
    expect(await checkJson(root)).toMatchObject({ status: 0, document: { valid: true } });
  });

  it("with nothing to move, changes no core when the file written back as indented JSON would pass 16 KiB", async () => {
    runningRerail("0.3.3");
    // Under 16 KiB as written on one line, over it indented.
    const packs = Array.from({ length: 400 }, (_, index) => ({ id: `p${index}`, version: "1.0.0" }));
    const root = repository({ ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", channel: "next", packs }) });
    expect(await config(root, "migrate")).toEqual({
      status: 1,
      out: "Nothing was changed: the result would not be a valid configuration.\n.rerail/rerail.json would be larger than 16 KiB.\n",
    });
    expect(git(root, "status", "--porcelain")).toBe("");
  });

  it("with nothing to move, changes no core when the result would still be refused", async () => {
    runningRerail("0.3.3");
    const root = repository({ ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", channel: "next", packs: [{ id: "react" }] }), ".rerail/packs.json": packsFile([]) });
    expect(await config(root, "migrate")).toEqual({
      status: 1,
      out: "Nothing was changed: the result would not be a valid configuration.\n.rerail/rerail.json lists packs, and so does .rerail/packs.json: a repository lists its packs in one file. Remove .rerail/packs.json, or \"packs\" from .rerail/rerail.json.\n",
    });
    expect(git(root, "status", "--porcelain")).toBe("");
  });
});

/** A package on the fake registry: its dist-tags, and each version with the core range it names (none for core). */
interface RegistryPackage {
  readonly tags: Record<string, string>;
  readonly versions: Record<string, string | undefined>;
}

/**
 * npm over a registry holding `packages`, as `config resolve` and `config install` run it: `view` answers from them,
 * `install` puts each package it names into its prefix (core with a shrinkwrap pinning the engine package it installed
 * beside it, as a released core does, and its lockfile recording it), and the packs prefix records each pack as
 * `--save-exact` does. Its registry publishes no signing keys. `installs` lists each install's specs.
 */
function registryNpm(packages: Record<string, RegistryPackage>): { npm: NpmRunner; installs: string[][]; audit: { fails: boolean } } {
  const installs: string[][] = [];
  const audit = { fails: false };
  const pinned = (name: string): string => `sha512-${Buffer.from(name).toString("base64")}`;
  const npm: NpmRunner = async args => {
    const [command, spec = ""] = args;
    const ok = (stdout: unknown) => ({ stdout: JSON.stringify(stdout), stderr: "" });
    if (command === "audit" && audit.fails) throw new Error("npm error 1 package has an invalid registry signature");
    if (command === "audit") throw new Error("npm error found no dependencies to audit that were installed from a supported registry");
    if (command === "view") {
      const name = spec.startsWith("@") ? `@${spec.slice(1).split("@")[0]}` : spec;
      const found = packages[name];
      if (found === undefined) throw new Error(`npm error code E404\nnpm error 404 Not Found - GET ${name}`);
      if (args[2] === "dist-tags") return ok({ "dist-tags": found.tags, versions: Object.keys(found.versions) });
      if (args[2] === "version") return ok(spec.slice(name.length + 1));
      const named = spec.slice(name.length + 1).split(" || ").filter(version => version in found.versions);
      const answers = named.map(version => ({ name, version, peerDependencies: { "@neralabs/rerail": found.versions[version] } }));
      return ok(answers.length === 1 ? answers[0] : answers);
    }
    const prefix = args[args.indexOf("--prefix") + 1]!;
    const specs = args.includes("--") ? args.slice(args.indexOf("--") + 1) : args.filter(argument => argument.startsWith("@"));
    const named = specs.map(each => ({ name: each.slice(0, each.lastIndexOf("@")), version: each.slice(each.lastIndexOf("@") + 1) }));
    const recorded = existsSync(join(prefix, "package.json")) ? (JSON.parse(readFileSync(join(prefix, "package.json"), "utf8")) as { dependencies: Record<string, string> }).dependencies : {};
    if (command === "uninstall") {
      for (const { name } of named) {
        removeFolderSync(join(prefix, "node_modules", name));
        Reflect.deleteProperty(recorded, name);
      }
      writeFileSync(join(prefix, "package.json"), JSON.stringify({ dependencies: recorded }));
      return { stdout: "", stderr: "" };
    }
    installs.push(specs);
    for (const { name, version } of named) {
      mkdirSync(join(prefix, "node_modules", name), { recursive: true });
      writeFileSync(join(prefix, "node_modules", name, "package.json"), JSON.stringify({ name, version }));
      if (args.includes("--save-exact")) recorded[name] = version;
    }
    writeFileSync(join(prefix, "package.json"), JSON.stringify({ dependencies: recorded }));
    const engines = named.filter(({ name }) => name !== "@neralabs/rerail");
    if (engines.length < named.length) {
      const lock = Object.fromEntries(engines.map(({ name }) => [`node_modules/${name}`, { integrity: pinned(name) }]));
      writeFileSync(join(prefix, "node_modules", ".package-lock.json"), JSON.stringify({ packages: lock }));
      writeFileSync(join(prefix, "node_modules", "@neralabs", "rerail", "npm-shrinkwrap.json"), JSON.stringify({ packages: lock }));
    }
    return { stdout: "", stderr: "" };
  };
  return { npm, installs, audit };
}

/** Core on npm: 0.3.2 on next, and canaries of 0.3.3; react follows each with a build of its own. */
const REGISTRY: Record<string, RegistryPackage> = {
  "@neralabs/rerail": { tags: { latest: "0.2.7", next: "0.3.2", canary: "0.3.3-canary.2" }, versions: { "0.2.7": undefined, "0.3.2": undefined, "0.3.3-canary.1": undefined, "0.3.3-canary.2": undefined } },
  "@neralabs/rerail-pack-react": { tags: { latest: "0.2.2", next: "0.3.2", canary: "0.3.3-canary.1" }, versions: { "0.2.2": ">=0.2.0 <0.3.0", "0.3.2": ">=0.3.2-0", "0.3.3-canary.1": ">=0.3.3-0" } },
  "@neralabs/rerail-pack-complexity": { tags: { latest: "0.1.9" }, versions: { "0.1.9": ">=0.3.0-0" } },
};

/** The acceptance file: canary, a pack that follows it, and one pinned. */
const CANARY = { core: "^0.3.3-0", channel: "canary", packs: [{ id: "react" }, { id: "complexity", version: "0.1.9" }] };

describe("rerail config resolve", () => {
  it("prints exact versions as rerail.resolve/1, whichever Rerail runs, for --repo from another folder", async () => {
    runningRerail("0.3.2");
    const root = repository({ ".rerail/rerail.json": manifest(CANARY) });
    const { npm } = registryNpm(REGISTRY);
    const { status, out } = await configWith(npm, folder("rerail-config-elsewhere-"), "resolve", "--json", "--repo", root);
    expect({ status, document: JSON.parse(out) as unknown }).toEqual({
      status: 0,
      document: {
        schema: "rerail.resolve/1",
        channel: "canary",
        core: { range: "^0.3.3-0", version: "0.3.3-canary.2", from: "canary" },
        packs: [
          { id: "react", packageName: "@neralabs/rerail-pack-react", version: "0.3.3-canary.1", pinned: false, from: "canary" },
          { id: "complexity", packageName: "@neralabs/rerail-pack-complexity", version: "0.1.9", pinned: true, from: null },
        ],
        problems: [],
      },
    });
    expect(await configWith(npm, root, "resolve")).toEqual({
      status: 0,
      out: "@neralabs/rerail@0.3.3-canary.2 (canary)\n@neralabs/rerail-pack-react@0.3.3-canary.1\n@neralabs/rerail-pack-complexity@0.1.9 (pinned)\n",
    });
  });

  it("takes --channel, else RERAIL_CHANNEL, only where the file names no channel, and exits 1 when the channel's core is outside core", async () => {
    runningRerail("0.3.2");
    const { npm } = registryNpm(REGISTRY);
    const unnamed = repository({ ".rerail/rerail.json": manifest({ core: ">=0.3.2-0" }) });
    const resolved = async (env: NodeJS.ProcessEnv, ...args: string[]) => JSON.parse((await configIn({ npm, env }, unnamed, "resolve", "--json", ...args)).out) as { channel: string; core: { version: string } };
    const channels = [await resolved({ RERAIL_CHANNEL: "next" }, "--channel", "canary"), await resolved({ RERAIL_CHANNEL: "next" })];
    expect(channels.map(({ channel, core }) => [channel, core.version])).toEqual([["canary", "0.3.3-canary.2"], ["next", "0.3.2"]]);
    const named = repository({ ".rerail/rerail.json": manifest({ core: ">=0.3.3-0", channel: "next" }) });
    const { status, out } = await configIn({ npm, env: { RERAIL_CHANNEL: "canary" } }, named, "resolve", "--channel", "canary");
    expect({ status, out }).toEqual({ status: 1, out: ".rerail/rerail.json: The next channel is at 0.3.2, which this file's core (>=0.3.3-0) doesn't admit. Change channel, or widen core.\n" });
    await expect(configWith(npm, unnamed, "resolve", "--channel", "beta")).rejects.toThrow(/^--channel takes latest, next, canary, not beta/u);
  });

  it("refuses a file whose core admits releases that do not read channel, naming the core to write", async () => {
    runningRerail("0.3.2");
    const root = repository({ ".rerail/rerail.json": manifest({ ...CANARY, core: "^0.3.2-0" }) });
    const { status, out } = await configWith(registryNpm(REGISTRY).npm, root, "resolve", "--json");
    expect({ status, problems: (JSON.parse(out) as { problems: unknown }).problems }).toEqual({
      status: 1,
      problems: [{ file: ".rerail/rerail.json", message: '.rerail/rerail.json names a channel, which Rerail reads from 0.3.3, but its core ^0.3.2-0 admits earlier releases, which would refuse it. Write "core": ">=0.3.3-0" in .rerail/rerail.json.' }],
    });
  });
});

describe("rerail config install", () => {
  it("installs what resolve gives into --prefix, core and its engine and the packs, installs nothing the second time, and removes a pack the file drops", async () => {
    vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    runningRerail("0.3.2");
    const root = repository({ ".rerail/rerail.json": manifest(CANARY) });
    const prefix = join(folder("rerail-config-prefix-"), "x");
    const { npm, installs } = registryNpm(REGISTRY);
    const { status, out } = await configWith(npm, root, "install", "--prefix", prefix, "--json");
    expect(status).toBe(0);
    const bin = join(prefix, "core", "node_modules", ".bin", process.platform === "win32" ? "rerail.cmd" : "rerail");
    expect(JSON.parse(out)).toMatchObject({
      schema: "rerail.install/1",
      prefix,
      bin,
      packsPrefix: join(prefix, "packs"),
      resolve: { core: { version: "0.3.3-canary.2" } },
      problems: [],
    });
    const version = (path: string): unknown => (JSON.parse(readFileSync(join(path, "package.json"), "utf8")) as { version: unknown }).version;
    expect([
      version(join(prefix, "core", "node_modules", "@neralabs", "rerail")),
      version(join(prefix, "packs", "node_modules", "@neralabs", "rerail-pack-react")),
      version(join(prefix, "packs", "node_modules", "@neralabs", "rerail-pack-complexity")),
    ]).toEqual(["0.3.3-canary.2", "0.3.3-canary.1", "0.1.9"]);
    expect(installs.map(specs => specs.filter(spec => !spec.startsWith("@neralabs/rerail-") || spec.includes("-pack-")))).toEqual([
      ["@neralabs/rerail@0.3.3-canary.2"],
      ["@neralabs/rerail-pack-react@0.3.3-canary.1", "@neralabs/rerail-pack-complexity@0.1.9"],
    ]);

    installs.length = 0;
    expect(await configWith(npm, root, "install", "--prefix", prefix)).toEqual({ status: 0, out: `${bin}\n` });
    expect(installs).toEqual([]);

    write(root, { ".rerail/rerail.json": manifest({ ...CANARY, packs: [{ id: "react" }] }) });
    expect((await configWith(npm, root, "install", "--prefix", prefix)).status).toBe(0);
    expect(installs).toEqual([]);
    expect(existsSync(join(prefix, "packs", "node_modules", "@neralabs", "rerail-pack-complexity"))).toBe(false);
  });

  it("installs without --prefix into a folder of the Rerail home's own for each repository", async () => {
    vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    runningRerail("0.3.2");
    const home = folder("rerail-config-install-home-");
    const { npm } = registryNpm(REGISTRY);
    const bins = [];
    for (const root of [repository({ ".rerail/rerail.json": manifest(CANARY) }), repository({ ".rerail/rerail.json": manifest(CANARY) })]) {
      const { status, out } = await configIn({ npm, env: {}, home }, root, "install", "--json");
      expect(status).toBe(0);
      bins.push((JSON.parse(out) as { bin: string }).bin);
    }
    expect(bins.map(bin => bin.startsWith(join(home, "rerail-config-installs")))).toEqual([true, true]);
    expect(bins[0]).not.toBe(bins[1]);
  });

  it("leaves no core behind when its signature check fails, so the next run installs it again", async () => {
    vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    runningRerail("0.3.2");
    const root = repository({ ".rerail/rerail.json": manifest({ core: "^0.3.3-0", channel: "canary" }) });
    const prefix = join(folder("rerail-config-prefix-"), "x");
    const { npm, installs, audit } = registryNpm(REGISTRY);
    audit.fails = true;
    const failed = await configWith(npm, root, "install", "--prefix", prefix, "--json");
    expect({ status: failed.status, document: JSON.parse(failed.out) as unknown }).toMatchObject({
      status: 1,
      document: { bin: null, problems: [{ message: expect.stringContaining("@neralabs/rerail@0.3.3-canary.2 was not installed into") }] },
    });
    expect(readdirSync(prefix).filter(name => name.includes("core"))).toEqual([]);
    // What a killed run would leave: the next run removes it under the lock before it stages its own.
    mkdirSync(join(prefix, ".core.killed.staging", "node_modules"), { recursive: true });
    audit.fails = false;
    installs.length = 0;
    expect((await configWith(npm, root, "install", "--prefix", prefix)).status).toBe(0);
    expect(installs.map(specs => specs.filter(spec => spec.startsWith("@neralabs/rerail@")))).toEqual([["@neralabs/rerail@0.3.3-canary.2"]]);
    expect(readdirSync(prefix).filter(name => name.includes("core"))).toEqual(["core"]);
  });

  it("installs nothing and exits 1 when the configuration does not resolve", async () => {
    runningRerail("0.3.2");
    const root = repository({ ".rerail/rerail.json": manifest({ ...CANARY, packs: [{ id: "nope" }] }) });
    const prefix = join(folder("rerail-config-prefix-"), "x");
    const { npm, installs } = registryNpm(REGISTRY);
    const { status, out } = await configWith(npm, root, "install", "--prefix", prefix, "--json");
    expect({ status, document: JSON.parse(out) as unknown }).toMatchObject({ status: 1, document: { bin: null, problems: [{ message: expect.stringContaining("@neralabs/rerail-pack-nope") }] } });
    expect({ installs, prefix: existsSync(prefix) }).toEqual({ installs: [], prefix: false });
  });
});
