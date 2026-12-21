import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
vi.mock("node:fs", { spy: true });
vi.mock("../../../src/engine/catalog/rule-catalog.js", { spy: true });
import { runConfigCommand, type ConfigDocument } from "../../../src/cli/config/config-cli.js";
import { addAttachment, ENTRY_POINTS, nativePlatformSuffix, openRerailDatabase, recordCheckout, runningCoreVersion } from "../../../src/engine/index.js";
import type { NpmRunner } from "../../../src/runtime/index.js";
import { installPackDirectory } from "../../support/installed-packs.js";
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
const PACKS = [{ id: "complexity", version: "0.3.2", config: { ceiling: 50 } }, { path: "packs/own" }];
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
          { from: "npm", id: "complexity", packageName: "@neralabs/rerail-pack-complexity", version: "0.3.2", config: { ceiling: 50 }, file },
          { from: "repository", path: "packs/own", file },
        ],
      },
      rules: { checked: true, files: 2 },
      problems: [],
      warnings: [],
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
        warnings: [],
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
        warnings: [],
      },
    });
    const { status: plainStatus, out } = await config(root, "check", "--rules-ref", "no-such-ref");
    expect({ status: plainStatus, out }).toEqual({ status: 1, out: expect.stringMatching(/^Cannot resolve --rules-ref no-such-ref in .*\n$/su) });
  });

  it("refuses an option it does not know, as the CLI's other commands do", async () => {
    runningRerail();
    await expect(config(repository({}), "check", "--fix")).rejects.toThrow(/^Unknown config check option: --fix/u);
  });

  describe("pinned pre-0.3 @neralabs/* packs (B11)", () => {
    it.each([
      {
        name: ".rerail/rerail.json",
        files: { ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", packs: [{ id: "typescript", version: "0.2.2" }] }) },
        file: ".rerail/rerail.json",
        pin: "@neralabs/rerail-pack-typescript@0.2.2",
      },
      {
        name: ".rerail/packs.json",
        files: { ".rerail/packs.json": packsFile([{ id: "complexity", version: "0.1.9" }]) },
        file: ".rerail/packs.json",
        pin: "@neralabs/rerail-pack-complexity@0.1.9",
      },
      {
        name: "a referenced folder's .rerail/rerail.json",
        files: {
          ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", configs: ["web"] }),
          "web/.rerail/rerail.json": manifest({ packs: [{ id: "react", version: "0.2.1" }] }),
          "web/a.py": "",
        },
        file: "web/.rerail/rerail.json",
        pin: "@neralabs/rerail-pack-react@0.2.1",
      },
    ])("warns offline when $name pins a pre-0.3 @neralabs/* pack on a 0.3+ core, from working tree, --rules-ref, and --no-rules", async ({ files, file, pin }) => {
      const home = runningRerail("0.3.3");
      const root = repository(files);
      for (const extra of [[], ["--no-rules"], ["--rules-ref", "HEAD"]]) {
        const { status, document } = await checkJson(root, ...extra);
        const prefix = extra.includes("HEAD") ? "HEAD:" : "";
        expect({ status, valid: document.valid, problems: document.problems }).toEqual({ status: 0, valid: true, problems: [] });
        expect(document.warnings).toEqual([{
          file,
          message: expect.stringContaining(`${prefix}${file} pins ${pin}, published before Rerail 0.3.0`),
        }]);
      }
      const human = await config(root, "check");
      expect(human.status).toBe(0);
      expect(human.out).toContain(`warning: ${file} pins ${pin}, published before Rerail 0.3.0`);
      expect(readdirSync(home)).toEqual(["current"]);
    });

    it.each([
      {
        name: "a 0.3+ @neralabs/* pin and a 0.3.0 prerelease pin",
        running: "0.3.3",
        files: { ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", packs: [{ id: "complexity", version: "0.3.2" }, { id: "react", version: "0.3.0-canary.1" }] }) },
      },
      {
        name: "a channel-following @neralabs/* pack without a version",
        running: "0.3.3",
        files: { ".rerail/rerail.json": manifest({ core: ">=0.3.3-0", packs: [{ id: "react" }] }) },
      },
      {
        name: "a third-party pack pinned below 0.3.0 and a repository path pack",
        running: "0.3.3",
        files: { ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", packs: [{ id: "@acme/rerail-pack-sql", version: "0.1.0" }, { path: "packs/own" }] }), ...OWN_PACK },
      },
      {
        name: "a pre-0.3 @neralabs/* pin checked on a pre-0.3 core",
        running: "0.2.7",
        files: { ".rerail/packs.json": packsFile([{ id: "typescript", version: "0.2.2" }]) },
      },
    ])("emits no warning for $name", async ({ running, files }) => {
      runningRerail(running);
      const root = repository(files);
      const { status, document } = await checkJson(root, "--no-rules");
      expect({ status, valid: document.valid, problems: document.problems, warnings: document.warnings }).toEqual({ status: 0, valid: true, problems: [], warnings: [] });
      const human = await config(root, "check", "--no-rules");
      expect(human.status).toBe(0);
      expect(human.out).not.toContain("warning:");
    });
  });
});

describe("rerail config migrate", () => {
  const ENTRIES = [{ path: "packs/own", folders: ["packs"] }, { id: "complexity", version: "0.1.9", config: { ceiling: 50 } }];
  const CONFIRM = "--every-scanner-updated";

  /** The two configuration files' bytes, undefined where there is none, and Git's view of the whole tree. */
  function snapshot(root: string): { manifest: string | undefined; packsFile: string | undefined; status: string } {
    const text = (path: string): string | undefined => existsSync(join(root, path)) ? readFileSync(join(root, path), "latin1") : undefined;
    return { manifest: text(".rerail/rerail.json"), packsFile: text(".rerail/packs.json"), status: git(root, "status", "--porcelain", "--untracked-files=all") };
  }

  it.each([
    { name: "without a manifest, writing core >=0.3.2-0", files: {}, running: "0.3.2", written: { core: ">=0.3.2-0", packs: ENTRIES } },
    { name: "keeping a manifest's core that admits no release before 0.3.2", files: { ".rerail/rerail.json": manifest({ core: ">=0.3.2" }) }, running: "0.3.2", written: { core: ">=0.3.2", packs: ENTRIES } },
    {
      name: "raising a hand-written core that admits releases before 0.3.2, which would scan without the packs",
      files: { ".rerail/rerail.json": manifest({ core: ">=0.3.0" }) },
      running: "0.3.2",
      written: { core: ">=0.3.2-0", packs: ENTRIES },
      says: 'Set "core" to ">=0.3.2-0" (it was ">=0.3.0"): the oldest Rerail that reads "packs" from .rerail/rerail.json is 0.3.2.',
    },
    {
      name: "raising a caret core, upper bound and all",
      files: { ".rerail/rerail.json": manifest({ core: "^0.3.1" }) },
      running: "0.3.2",
      written: { core: ">=0.3.2-0", packs: ENTRIES },
      says: 'Set "core" to ">=0.3.2-0" (it was "^0.3.1")',
    },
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
      says: 'Set "core" to ">=0.3.3-0" (it was ">=0.3.2-0"): the oldest Rerail that reads "channel", or a pack without "version", is 0.3.3.',
    },
    {
      name: "setting core to the channel's floor for a manifest that references a folder whose own file lists a pack without version",
      files: { ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", configs: ["web"] }), "web/.rerail/rerail.json": manifest({ packs: [{ id: "react" }] }), "web/a.py": "" },
      running: "0.3.3",
      written: { core: ">=0.3.3-0", packs: ENTRIES, configs: ["web"] },
    },
  ])("moves the entries as written and in order $name, removes .rerail/packs.json, and a second run changes no byte", async ({ files, running, written, says }) => {
    runningRerail(running);
    const root = repository({ ".rerail/packs.json": packsFile(ENTRIES), ...OWN_PACK, ...files });
    const { status, out } = await config(root, "migrate", CONFIRM);
    expect(status).toBe(0);
    expect(out.indexOf("Rerail 0.2.x and earlier read neither .rerail/rerail.json nor the packs it lists")).toBe(0);
    expect(out).toContain("Moved 2 packs from .rerail/packs.json into .rerail/rerail.json and removed .rerail/packs.json.");
    if (says !== undefined) expect(out).toContain(says);
    expect(readFileSync(join(root, ".rerail", "rerail.json"), "utf8")).toBe(`${JSON.stringify(written, null, 2)}\n`);
    expect(existsSync(join(root, ".rerail", "packs.json"))).toBe(false);
    expect(await checkJson(root)).toMatchObject({ status: 0, document: { valid: true, packs: { file: ".rerail/rerail.json" } } });
    const after = snapshot(root);
    expect(await config(root, "migrate", CONFIRM)).toEqual({ status: 0, out: "There is nothing to move: .rerail/rerail.json already lists this repository's packs.\n" });
    expect(snapshot(root)).toEqual(after);
  });

  it.each([
    { name: "CRLF line endings", text: packsFile(ENTRIES).replace(/,/gu, ",\r\n") },
    { name: "indented, with a final newline", text: `${JSON.stringify({ schema: "rerail.packs/1", packs: ENTRIES }, null, 4)}\n` },
    { name: "keys in another order", text: JSON.stringify({ packs: ENTRIES.map(entry => Object.fromEntries(Object.entries(entry).reverse())), schema: "rerail.packs/1" }) },
  ])("writes the same .rerail/rerail.json for a .rerail/packs.json written with $name", async ({ text }) => {
    runningRerail();
    const root = repository({ ".rerail/packs.json": text, ...OWN_PACK });
    expect((await config(root, "migrate", CONFIRM)).status).toBe(0);
    expect(JSON.parse(readFileSync(join(root, ".rerail", "rerail.json"), "utf8"))).toEqual({ core: ">=0.3.2-0", packs: JSON.parse(text).packs });
  });

  it("moves the packs of folders nested in the repository, listed from the top level, each judging the whole tree", async () => {
    runningRerail();
    const nested = [{ path: "apps/web/.rerail" }, { path: "libs/ui/.rerail" }];
    const root = repository({
      ".rerail/packs.json": packsFile(nested),
      "apps/web/.rerail/web-rule.json": needle("web-rule", "WEB"),
      "libs/ui/.rerail/ui-rule.json": needle("ui-rule", "UI"),
    });
    expect((await config(root, "migrate", CONFIRM)).status).toBe(0);
    expect(JSON.parse(readFileSync(join(root, ".rerail", "rerail.json"), "utf8"))).toEqual({ core: ">=0.3.2-0", packs: nested });
    expect(await checkJson(root)).toMatchObject({ status: 0, document: { valid: true, rules: { checked: true, files: 2 } } });
  });

  it.each([
    { name: "a path that is not in the tree", entries: [{ path: "packs/gone" }], files: {}, says: ".rerail/rerail.json lists packs/gone, which is not in the repository" },
    {
      name: "a path renamed since, naming the folders that hold a pack no entry lists",
      entries: [{ path: "app/.rerail" }],
      files: { "renamed-app/.rerail/pack.json": "{}" },
      says: "Folders in this repository that hold a pack no entry lists: renamed-app/.rerail. If an entry means one of them (a folder renamed or moved), correct its \"path\"",
    },
  ])("writes nothing for $name, and says why", async ({ entries, files, says }) => {
    runningRerail();
    const root = repository({ ".rerail/packs.json": packsFile(entries), ...files });
    const { status, out } = await config(root, "migrate", CONFIRM);
    expect(status).toBe(1);
    expect(out).toMatch(/^Nothing was moved: the result would not be a valid configuration\./u);
    expect(out).toContain(says);
    expect(git(root, "status", "--porcelain")).toBe("");
  });

  it.each([
    { name: "two entries for one folder", text: packsFile([{ path: "packs/own" }, { path: "packs/own", folders: ["packs"] }]), says: "lists packs/own twice" },
    { name: "a key the format does not define", text: packsFile([{ path: "packs/own", on: false }]), says: '"on"' },
    { name: "a key the file does not define", text: JSON.stringify({ schema: "rerail.packs/1", packs: [], comment: "x" }), says: "comment" },
    { name: "a comment", text: `// packs\n${packsFile(ENTRIES)}`, says: "is not valid JSON" },
    { name: "a trailing comma", text: packsFile(ENTRIES).replace(/\]\}$/u, ",]}"), says: "is not valid JSON" },
    {
      name: "a byte order mark",
      text: `\uFEFF${packsFile(ENTRIES)}`,
      says: ".rerail/packs.json starts with a byte order mark (U+FEFF), which no Rerail reads: save it as UTF-8 without one",
    },
    { name: "a version range", text: packsFile([{ id: "complexity", version: "^0.1.9" }]), says: "must be one exact version" },
  ])("writes nothing for a .rerail/packs.json no Rerail reads ($name), naming what is wrong", async ({ text, says }) => {
    runningRerail();
    const root = repository({ ".rerail/packs.json": text, ...OWN_PACK });
    const { status, out } = await config(root, "migrate", CONFIRM);
    expect(status).toBe(1);
    expect(out).toMatch(/^Nothing was moved: this repository's Rerail configuration is not valid\./u);
    expect(out).toContain(says);
    expect(git(root, "status", "--porcelain")).toBe("");
  });

  it.each([
    {
      name: "a core the running Rerail is outside",
      files: { ".rerail/packs.json": packsFile(ENTRIES), ".rerail/rerail.json": manifest({ core: ">=0.4.0" }), ...OWN_PACK },
      says: "This repository needs Rerail >=0.4.0 (you have 0.3.2). Run rerail update.",
    },
    {
      name: "a manifest with a key no Rerail defines, which raising core does not fix",
      files: { ".rerail/packs.json": packsFile(ENTRIES), ".rerail/rerail.json": manifest({ core: ">=0.3.0", owners: ["x"] }), ...OWN_PACK },
      says: 'unrecognized key(s): "owners"',
    },
    {
      name: "a manifest that is a symbolic link",
      files: { ".rerail/packs.json": packsFile(ENTRIES), "elsewhere.json": manifest({ core: ">=0.3.2-0" }), ...OWN_PACK },
      links: { ".rerail/rerail.json": "../elsewhere.json" },
      says: ".rerail/rerail.json is a symbolic link",
    },
    {
      name: "two files listing different packs",
      files: { ".rerail/packs.json": packsFile(ENTRIES), ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", packs: [ENTRIES[0], { id: "typescript", version: "0.3.4" }] }), ...OWN_PACK },
      says: "Only .rerail/packs.json lists: complexity 0.1.9.\nOnly .rerail/rerail.json lists: typescript 0.3.4.\nMake .rerail/rerail.json's \"packs\" the list the repository runs, remove .rerail/packs.json, and commit both.",
    },
    {
      name: "two files listing the same packs in another order",
      files: { ".rerail/packs.json": packsFile(ENTRIES), ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", packs: [...ENTRIES].reverse() }), ...OWN_PACK },
      says: "They list the same entries in another order.",
    },
    {
      name: "a folder it references without its file, under a core it would raise to the channel's floor",
      files: { ".rerail/packs.json": packsFile(ENTRIES), ".rerail/rerail.json": manifest({ core: ">=0.3.2-0", channel: "canary", configs: ["web"] }), ...OWN_PACK, "web/a.py": "" },
      says: ".rerail/rerail.json lists web in configs, which holds no web/.rerail/rerail.json",
      running: "0.3.3",
    },
    {
      name: ".rerail as a symbolic link, through which no Rerail reads either file",
      files: { "shared/packs.json": packsFile(ENTRIES), ...OWN_PACK },
      links: { ".rerail": "shared" },
      says: "Nothing was moved: .rerail is a symbolic link. No Rerail reads a repository's configuration through one, so neither .rerail/packs.json nor .rerail/rerail.json behind it has run.",
    },
  ])("writes nothing for $name, and says why", async ({ files, links, says, running }) => {
    runningRerail(running);
    const root = repository(files, links);
    const before = snapshot(root);
    const { status, out } = await config(root, "migrate", CONFIRM);
    expect(status).toBe(1);
    expect(out).toMatch(/^Nothing was moved: /u);
    expect(out).toContain(says);
    expect(out).not.toContain("Rerail 0.2.x and earlier");
    expect(snapshot(root)).toEqual(before);
  });

  it.each([
    { name: ".rerail/packs.json read-only", mode: { ".rerail/packs.json": 0o444 }, says: ".rerail/packs.json is read-only: make it writable, then run rerail config migrate again." },
    { name: ".rerail/rerail.json read-only", mode: { ".rerail/rerail.json": 0o444 }, says: ".rerail/rerail.json is read-only: make it writable" },
    { name: "a .rerail folder this user may not write in", mode: { ".rerail": 0o555 }, says: ".rerail/rerail.json cannot be written: this user may not write in .rerail." },
  ])("writes nothing with $name, so both files stay as they were", { skip: process.platform === "win32" || process.getuid?.() === 0 }, async ({ mode, says }) => {
    runningRerail();
    const root = repository({ ".rerail/packs.json": packsFile(ENTRIES), ".rerail/rerail.json": manifest({ core: ">=0.3.2-0" }), ...OWN_PACK });
    for (const [path, bits] of Object.entries(mode)) chmodSync(join(root, path), bits);
    const before = snapshot(root);
    try {
      const { status, out } = await config(root, "migrate", CONFIRM);
      expect(status).toBe(1);
      expect(out).toContain(says);
      expect(snapshot(root)).toEqual(before);
    } finally {
      chmodSync(join(root, ".rerail"), 0o755);
    }
  });

  it("finishes a move that stopped before removing .rerail/packs.json, which every Rerail from 0.3.2 refuses, and the run after that changes nothing", async () => {
    runningRerail();
    const written = `${JSON.stringify({ core: ">=0.3.2-0", packs: ENTRIES }, null, 2)}\n`;
    // As the move leaves it between its two writes, or a merge that brought the earlier file back: the same entries, keys in another order.
    const root = repository({ ".rerail/rerail.json": written, ".rerail/packs.json": packsFile(ENTRIES.map(entry => Object.fromEntries(Object.entries(entry).reverse()))), ...OWN_PACK });
    expect(await checkJson(root)).toMatchObject({ status: 1, document: { problems: [{ message: expect.stringContaining("when both list the same packs, rerail config migrate removes .rerail/packs.json") }] } });
    const { status, out } = await config(root, "migrate", CONFIRM);
    expect(status).toBe(0);
    expect(out).toContain("Removed .rerail/packs.json: .rerail/rerail.json already lists the same packs (a move that stopped before removing it, or a merge that brought it back). Commit the change.\n");
    expect(snapshot(root)).toMatchObject({ manifest: written, packsFile: undefined });
    expect(await checkJson(root)).toMatchObject({ status: 0, document: { valid: true } });
    expect((await config(root, "migrate", CONFIRM)).status).toBe(0);
    expect(snapshot(root)).toMatchObject({ manifest: written, packsFile: undefined });
  });

  it("says the move is unfinished when .rerail/packs.json cannot be removed, and the next run finishes it", async () => {
    runningRerail();
    const root = repository({ ".rerail/packs.json": packsFile(ENTRIES), ...OWN_PACK });
    const real = (await vi.importActual<typeof fs>("node:fs")).rmSync;
    vi.mocked(fs.rmSync).mockImplementation((path, options) => {
      if (String(path).endsWith("packs.json")) throw Object.assign(new Error("EACCES: permission denied, unlink"), { code: "EACCES" });
      return real(path, options);
    });
    const { status, out } = await config(root, "migrate", CONFIRM);
    expect(status).toBe(1);
    expect(out).toContain("Wrote .rerail/rerail.json, but .rerail/packs.json could not be removed (EACCES: permission denied, unlink). Run rerail config migrate --every-scanner-updated again, or remove it by hand");
    expect(existsSync(join(root, ".rerail", "packs.json"))).toBe(true);
    vi.mocked(fs.rmSync).mockRestore();
    expect((await config(root, "migrate", CONFIRM)).status).toBe(0);
    expect(snapshot(root)).toMatchObject({ manifest: `${JSON.stringify({ core: ">=0.3.2-0", packs: ENTRIES }, null, 2)}\n`, packsFile: undefined });
  });

  it.each([
    { name: "packs listed by exact version", files: {}, running: "0.3.2", floor: "0.3.2" },
    { name: "a channel, which only 0.3.3 reads", files: { ".rerail/rerail.json": manifest({ core: ">=0.3.3-0", channel: "next" }) }, running: "0.3.3", floor: "0.3.3" },
  ])("moves nothing until the person says every scanner runs the Rerail that reads the result ($name), and --dry-run prints the change", async ({ files, running, floor }) => {
    runningRerail(running);
    const root = repository({ ".rerail/packs.json": packsFile(ENTRIES), ...OWN_PACK, ...files, ".github/workflows/scan.yml": "steps:\n  - run: npx -y @neralabs/rerail@0.2.7 scan\n" });
    const before = snapshot(root);
    const refused = await config(root, "migrate");
    expect(refused.status).toBe(1);
    expect(refused.out).toContain(`Releases from 0.3.0 and before ${floor} stop instead, asking for an update. So commit this only once every machine and CI job that scans this repository runs Rerail ${floor} or later; until then .rerail/packs.json is read by every release.`);
    expect(refused.out).toContain(`.github/workflows/scan.yml installs @neralabs/rerail@0.2.7: move it to ${floor} or later first.`);
    expect(refused.out).toContain(`Nothing was written. Run rerail config migrate --every-scanner-updated once every machine and CI job that scans this repository runs Rerail ${floor} or later.`);
    expect(snapshot(root)).toEqual(before);

    const dry = await config(root, "migrate", "--dry-run");
    expect(dry.status).toBe(0);
    expect(snapshot(root)).toEqual(before);
    const written = JSON.stringify({ core: floor === "0.3.3" ? ">=0.3.3-0" : ">=0.3.2-0", ...floor === "0.3.3" ? { channel: "next" } : {}, packs: ENTRIES }, null, 2);
    expect(dry.out).toContain(`--- ${files[".rerail/rerail.json"] === undefined ? "/dev/null" : "a/.rerail/rerail.json"}\n+++ b/.rerail/rerail.json\n`);
    for (const line of written.split("\n")) expect(dry.out).toContain(`+${line}\n`);
    expect(dry.out).toContain(`--- a/.rerail/packs.json\n+++ /dev/null\n@@ -1,1 +0,0 @@\n-${packsFile(ENTRIES)}\n`);
    expect(dry.out).toContain("Would say once written:\nMoved 2 packs from .rerail/packs.json into .rerail/rerail.json and removed .rerail/packs.json. Commit both changes.\n");
    expect(dry.out).toContain(`Dry run: nothing was written. Run rerail config migrate --every-scanner-updated once every machine and CI job that scans this repository runs Rerail ${floor} or later.\n`);

    expect((await config(root, "migrate", CONFIRM)).status).toBe(0);
    expect(snapshot(root).manifest).toBe(`${written}\n`);
  });

  it("names what the running Rerail does not run of the configuration it moves, which the move does not change", async () => {
    runningRerail();
    const root = repository({ ".rerail/packs.json": packsFile([{ path: "packs/own" }]), "packs/own/own-rule.json": "{ not json" });
    const { status, out } = await config(root, "migrate", CONFIRM);
    expect(status).toBe(0);
    expect(out).toContain("Rerail 0.3.2 does not run all of what this repository lists, before the move or after it (the move leaves every rule file as it is); rerail config check says the same:\n");
    expect(out.replaceAll("\\", "/")).toContain("packs/own/own-rule.json");
    expect(out).toContain("Moved 1 pack from .rerail/packs.json into .rerail/rerail.json");
  });

  it("says which pinned Rerail packs it moves were published before 0.3.0, which 0.3.0 refuses when their rules are older", async () => {
    runningRerail();
    const root = repository({ ".rerail/packs.json": packsFile([{ id: "typescript", version: "0.2.2" }, { id: "@acme/rerail-pack-sql", version: "0.1.0" }, { id: "complexity", version: "0.3.0" }]) });
    const { status, out } = await config(root, "migrate", CONFIRM);
    expect(status).toBe(0);
    expect(out).toContain("Pinned at a version published before Rerail 0.3.0: typescript 0.2.2. Rerail 0.3.0 and later refuse such a pack when its rules were written for an earlier Rerail (a scan names each)");
  });

  describe("the packs this machine runs in the repository, which no file lists", () => {
    /** A pack installed in `home` as npm installs one from the registry (`version`), or from a folder (`local`). */
    function installed(home: string, id: string, version: string, local = false): void {
      const source = join(folder("rerail-config-pack-"), id);
      write(source, { "pack.json": JSON.stringify({ id }), "package.json": JSON.stringify({ name: `@neralabs/rerail-pack-${id}`, version }) });
      installPackDirectory(source, id, home, local ? `file:${source}` : version);
    }

    /** `root` recorded in `home`'s database with the packs `attached` (id → folders) attached to its repository. */
    function attach(home: string, root: string, attached: Record<string, string[]>): void {
      const database = openRerailDatabase(join(home, "rerail.sqlite"));
      try {
        const { repositoryKey } = recordCheckout(database, root, "person");
        for (const [sourceId, folders] of Object.entries(attached)) for (const at of folders) addAttachment(database, { repositoryKey, sourceKind: "pack", sourceId, folder: at });
      } finally {
        database.$client.close();
      }
    }

    function machine(root: string): string {
      const home = runningRerail("0.3.3");
      for (const [id, version] of [["node", "0.3.4"], ["react", "0.3.1"], ["complexity", "0.3.0"]] as const) installed(home, id, version);
      installed(home, "team", "1.0.0", true);
      attach(home, root, { node: [""], react: ["web", "admin"], complexity: [""], team: [""], gone: [""] });
      return home;
    }

    it.each([
      { name: "an upgraded database", pending: [] },
      // Right after `rerail update`, before the daemon ran this release's schema steps: what 0.2.7 left.
      { name: "a database this release's schema steps have not run on yet", pending: ["sessions-canonical-cwd", "checkouts-bare-main"] },
    ])("names them and leaves them this machine's, unless the person asks to list them, from $name", async ({ pending }) => {
      const root = repository({ ".rerail/packs.json": packsFile([{ id: "complexity", version: "0.3.0" }]), "web/a.py": "", "admin/a.py": "" });
      const home = machine(root);
      const database = openRerailDatabase(join(home, "rerail.sqlite"));
      for (const id of pending) database.$client.prepare("DELETE FROM schema_migrations WHERE id = ?").run(id);
      database.$client.close();
      const { status, out } = await config(root, "migrate", CONFIRM);
      expect(status).toBe(0);
      expect(out).toContain("This machine's Rerail also runs 4 packs in this repository that no file lists: gone, node 0.3.4, react 0.3.1 (admin, web), team.\n");
      expect(out).toContain("gone stays this machine's own: it is not installed in this machine's Rerail.\n");
      expect(out).toContain("team stays this machine's own: it is installed from a folder or tarball on this machine.\n");
      expect(out).toContain("To run them for everyone, rerail config migrate --add-home-packs lists them in .rerail/rerail.json, following the channel; the installed versions above are not pins.\n");
      expect(JSON.parse(snapshot(root).manifest!)).toEqual({ core: ">=0.3.2-0", packs: [{ id: "complexity", version: "0.3.0" }] });
    });

    it.each([undefined, "canary"])("lists them following channel %s and at their folders, preserves existing pins, and a second run changes no byte", async channel => {
      const root = repository({
        ".rerail/packs.json": packsFile([{ id: "complexity", version: "0.3.0", config: { ceiling: 50 } }]),
        ...(channel === undefined ? {} : { ".rerail/rerail.json": manifest({ core: ">=0.3.3-0", channel }) }),
        "web/a.py": "", "admin/a.py": "",
      });
      machine(root);
      const { status, out } = await config(root, "migrate", CONFIRM, "--add-home-packs");
      expect(status).toBe(0);
      expect(out).toContain("Listed 2 packs this machine runs here in .rerail/rerail.json, following the channel (installed here: node 0.3.4, react 0.3.1 (admin, web)). Existing version pins are unchanged.\n");
      const packs = [{ id: "complexity", version: "0.3.0", config: { ceiling: 50 } }, { id: "node" }, { id: "react", folders: ["admin", "web"] }];
      expect(JSON.parse(snapshot(root).manifest!)).toEqual({ core: ">=0.3.3-0", ...(channel === undefined ? {} : { channel }), packs });
      const after = snapshot(root);
      const again = await config(root, "migrate", CONFIRM, "--add-home-packs");
      expect(again.status).toBe(0);
      expect(again.out).toContain("There is nothing to move");
      expect(again.out).not.toContain("node 0.3.4");
      expect(snapshot(root)).toEqual(after);
    });

    it("requires readiness consent before writing following packs for a rules-only repository, retaining bytes without it", async () => {
      const root = repository({
        ".rerail/rules/own-rule.json": needle("own-rule", "OWN"),
        ".github/workflows/scan.yml": "steps:\n  - run: npx -y @neralabs/rerail@0.2.7 scan\n",
        "web/a.py": "",
        "admin/a.py": "",
      });
      machine(root);
      const before = snapshot(root);
      const named = await config(root, "migrate");
      expect(named.status).toBe(0);
      expect(named.out).toMatch(/^There is nothing to move: this repository has no \.rerail\/packs\.json\.\nThis machine's Rerail also runs 5 packs/u);
      expect(snapshot(root)).toEqual(before);

      const unconfirmed = await config(root, "migrate", "--add-home-packs");
      expect(unconfirmed.status).toBe(1);
      expect(unconfirmed.out).toContain("Releases from 0.3.0 and before 0.3.3 stop instead, asking for an update. So commit this only once every machine and CI job that scans this repository runs Rerail 0.3.3 or later.");
      expect(unconfirmed.out).toContain(".github/workflows/scan.yml installs @neralabs/rerail@0.2.7: move it to 0.3.3 or later first.");
      expect(unconfirmed.out).toContain("Nothing was written. Run rerail config migrate --every-scanner-updated --add-home-packs once every machine and CI job that scans this repository runs Rerail 0.3.3 or later.");
      expect(snapshot(root)).toEqual(before);

      const dry = await config(root, "migrate", "--dry-run", "--add-home-packs");
      expect(dry.status).toBe(0);
      expect(dry.out).toContain("Dry run: nothing was written. Run rerail config migrate --every-scanner-updated --add-home-packs once every machine and CI job that scans this repository runs Rerail 0.3.3 or later.");
      expect(snapshot(root)).toEqual(before);

      const listed = await config(root, "migrate", CONFIRM, "--add-home-packs");
      expect(listed.status).toBe(0);
      expect(JSON.parse(snapshot(root).manifest!)).toEqual({ core: ">=0.3.3-0", packs: [{ id: "complexity" }, { id: "node" }, { id: "react", folders: ["admin", "web"] }] });
    });

    it("requires readiness consent before adding following packs to an existing manifest without .rerail/packs.json", async () => {
      const root = repository({
        ".rerail/rerail.json": manifest({ core: ">=0.3.2-0" }),
        "web/a.py": "",
        "admin/a.py": "",
      });
      machine(root);
      const before = snapshot(root);
      const unconfirmed = await config(root, "migrate", "--add-home-packs");
      expect(unconfirmed.status).toBe(1);
      expect(unconfirmed.out).toContain("Rerail 0.3.3 or later");
      expect(snapshot(root)).toEqual(before);

      const listed = await config(root, "migrate", CONFIRM, "--add-home-packs");
      expect(listed.status).toBe(0);
      expect(JSON.parse(snapshot(root).manifest!)).toEqual({ core: ">=0.3.3-0", packs: [{ id: "complexity" }, { id: "node" }, { id: "react", folders: ["admin", "web"] }] });
    });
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
  ])("with nothing to move, sets core alone to the channel's floor for a manifest already on .rerail/rerail.json that $name, with no confirmation", async ({ files }) => {
    runningRerail("0.3.3");
    const root = repository(files);
    const before = JSON.parse(files[".rerail/rerail.json"]) as Record<string, unknown>;
    expect(await checkJson(root)).toMatchObject({ status: 1, document: { valid: false } });
    expect(await config(root, "migrate")).toEqual({
      status: 0,
      out: `Set "core" to ">=0.3.3-0" (it was "${String(before.core)}"): the oldest Rerail that reads "channel", or a pack without "version", is 0.3.3.\nNo other value in .rerail/rerail.json changed; it is written back as indented JSON. Commit the change.\n`,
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
    const named = specs.map(each => {
      const at = each.lastIndexOf("@");
      return at > 0 ? { name: each.slice(0, at), version: each.slice(at + 1) } : { name: each, version: "" };
    });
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
      const pkgDir = join(prefix, "node_modules", name);
      mkdirSync(pkgDir, { recursive: true });
      writeFileSync(join(pkgDir, "package.json"), JSON.stringify({ name, version }));
      if (args.includes("--save-exact")) recorded[name] = version;
      if (name === "@neralabs/rerail") {
        const cliPath = join(pkgDir, ...ENTRY_POINTS.cli.split("/"));
        mkdirSync(join(cliPath, ".."), { recursive: true });
        writeFileSync(cliPath, `// cli ${version}\n`);
        mkdirSync(join(prefix, "node_modules", ".bin"), { recursive: true });
        writeFileSync(join(prefix, "node_modules", ".bin", process.platform === "win32" ? "rerail.cmd" : "rerail"), `#!/bin/sh\n# ${version}\n`);
      } else if (name.startsWith("@neralabs/rerail-engine-")) {
        writeFileSync(join(pkgDir, `rerail_engine.${nativePlatformSuffix()}.node`), `addon-${version}`);
      } else if (name.includes("rerail-pack-")) {
        const id = name.slice(name.lastIndexOf("rerail-pack-") + "rerail-pack-".length);
        writeFileSync(join(pkgDir, "pack.json"), JSON.stringify({
          format: "rerail.rule-pack/v1",
          id,
          name: id,
          category: "framework",
          covers: "Test pack.",
          reason: "test",
          match: { any: [{ files: ["**/*.py"], label: "py" }] },
          rules: [{ id: `${id}-rule`, document: `rules/${id}-rule.json`, title: id, group: id }],
        }));
        mkdirSync(join(pkgDir, "rules"), { recursive: true });
        writeFileSync(join(pkgDir, "rules", `${id}-rule.json`), needle(`${id}-rule`, id.toUpperCase()));
      }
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
    expect(existsSync(join(prefix, "packs", "node_modules", "@neralabs", "rerail-pack-react"))).toBe(true);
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
