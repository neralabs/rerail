import { execFileSync, spawn } from "node:child_process";
import { once } from "node:events";
import { mkdirSync, readFileSync, rmSync, truncateSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { listedPackCatalog } from "../../../../src/engine/catalog/packs-file/checkout-packs.js";
import { loadRuleCatalog, readRuleCatalog } from "../../../../src/engine/catalog/rule-catalog.js";
import { MAX_RULE_FILE_BYTES, MAX_RULES_FOLDER_ENTRIES, readRuleFileText } from "../../../../src/engine/catalog/rule-documents.js";
import { readRulePack } from "../../../../src/engine/catalog/rule-packs.js";
import { WORKTREE_PACK_ID, worktreeRuleCatalog, worktreeRulesStamp } from "../../../../src/engine/catalog/worktree-pack.js";
import type { RrDescription } from "../../../../src/engine/rr/rr-runner.js";
import { installPackDirectory, removeInstalledPacks, thirdPartyPack } from "../../../support/installed-packs.js";
import { symlinkOrSkip } from "../../../support/platform/links.js";
import { temporaryDirectory, testBundle } from "../../../support/rule-configuration-builders.js";

const cleanups: Array<() => Promise<void> | void> = [];
// Registered after the temporary folders' removal, so it runs before it: no writer is left in a folder that goes.
afterEach(async () => {
  for (const cleanup of cleanups.splice(0).reverse()) await cleanup();
});

/** The text an outside file holds, which no reason a pack is left out for may quote. */
const SECRET = "password=hunter2-OUTSIDE-0123456789";

/** The JSON pack `acme` as `rerail-pack-acme` publishes it, in `root`; its rules are `acme-assert-used` and `acme-pass-statement`. */
const acmePack = (root: string): string => thirdPartyPack(root, "rerail-pack-acme", "acme");

/** {@link acmePack} with its rule `acme-pass-statement` listed as written in `.rerail`, a document the caller puts there. */
function rerailDocumentPack(root: string): string {
  const folder = acmePack(root);
  const manifest = join(folder, "pack.json");
  const pack = JSON.parse(readFileSync(manifest, "utf8")) as { rules: Array<{ id: string; document: string }> };
  writeFileSync(manifest, JSON.stringify({ ...pack, rules: pack.rules.map(rule => rule.id === "acme-pass-statement" ? { ...rule, document: "rules/acme-pass-statement.rerail" } : rule) }));
  rmSync(join(folder, "rules", "acme-pass-statement.json"));
  return folder;
}

/**
 * A named pipe at `path`, in place of what was there. A writer opens it after a few seconds, so a read that waits on
 * the pipe ends, with no text, and fails the test rather than hanging the run. The writer is one process, which the
 * case's cleanup stops and waits out.
 */
function pipeAt(path: string): void {
  rmSync(path, { force: true });
  execFileSync("mkfifo", [path]);
  const writer = spawn(process.execPath, ["-e", "setTimeout(() => require('node:fs').openSync(process.argv[1], 'w'), 5000)", path], { stdio: "ignore" });
  // Listened for from the start, so an exit before the cleanup is not missed.
  const exited = once(writer, "exit");
  cleanups.push(async () => {
    writer.kill("SIGKILL");
    await exited;
  });
}

/** Lists `packs` (folders relative to `root`) in `root`'s `.rerail/packs.json`. */
function listPacks(root: string, ...packs: string[]): void {
  mkdirSync(join(root, ".rerail"), { recursive: true });
  writeFileSync(join(root, ".rerail", "packs.json"), JSON.stringify({ schema: "rerail.packs/1", packs: packs.map(path => ({ path })) }));
}

/** `count` empty files in the new folder `directory`. */
function fill(directory: string, count: number): void {
  mkdirSync(directory, { recursive: true });
  for (let at = 0; at < count; at += 1) writeFileSync(join(directory, `entry-${at}.txt`), "");
}

/** A code rule forbidding `NEEDLE` in Python files, as a person writes one into `.rerail/rules`. */
const needle = (id: string): unknown => ({
  format: "rerail.policy/v1", id, revision: 1, mode: "steer", description: "Keep NEEDLE out of Python files.",
  scope: { include: ["**/*.py"], exclude: [] },
  clauses: [{ id: "needle", violation: { code: "NEEDLE", anchor: "witness.span", message: "No NEEDLE" }, forbid: { regex: { pattern: "NEEDLE", source: "file.content" } } }],
});

/** Writing a folder of rules as large as the cap takes a few thousand file writes; on a loaded machine, seconds. */
const FILL_TIMEOUT = 20_000;

describe("a file a pack is read from", () => {
  it("is read when it is a regular file of at most 1 MiB, and refused unread when it is larger", async () => {
    const root = await temporaryDirectory();
    const fits = join(root, "fits.json");
    writeFileSync(fits, " ".repeat(MAX_RULE_FILE_BYTES));
    expect(readRuleFileText(fits)).toHaveLength(MAX_RULE_FILE_BYTES);
    const large = join(root, "large.json");
    // Sparse: its size alone refuses it, so nothing is read.
    writeFileSync(large, "");
    truncateSync(large, 64 * MAX_RULE_FILE_BYTES);
    expect(() => readRuleFileText(large)).toThrow(`${large} is larger than 1 MiB`);
  });

  it("is never read through a symbolic link", async context => {
    const root = await temporaryDirectory();
    writeFileSync(join(root, "secret.txt"), SECRET);
    symlinkOrSkip(context, join(root, "secret.txt"), join(root, "linked.json"));
    expect(() => readRuleFileText(join(root, "linked.json"))).toThrow(`${join(root, "linked.json")} is a symbolic link`);
  });

  it.skipIf(process.platform === "win32")("is never opened when it is a pipe", async () => {
    const root = await temporaryDirectory();
    pipeAt(join(root, "pack.json"));
    expect(() => readRuleFileText(join(root, "pack.json"))).toThrow(`${join(root, "pack.json")} is not a regular file`);
  });
});

describe.skipIf(process.platform === "win32")("a pack with a pipe where it is read from", () => {
  const placements = ["package.json", "pack.json", "rules/acme-pass-statement.json"];

  it.each(placements)("is left out of a checkout's listed packs, with why, its pipe at %s never opened", async placement => {
    const root = await temporaryDirectory();
    acmePack(root);
    pipeAt(join(root, "rerail-pack-acme", "1.0.0", ...placement.split("/")));
    listPacks(root, "rerail-pack-acme/1.0.0");
    const catalog = listedPackCatalog(testBundle(), root);
    expect(catalog.packs.has("acme")).toBe(false);
    expect(catalog.skipped.map(entry => entry.reason)).toContain(`.rerail/packs.json lists rerail-pack-acme/1.0.0, which holds ${placement}, which is not a regular file`);
  });

  it.each(placements)("is left out of the installed catalog, with why, its pipe at %s never opened", async placement => {
    const directory = acmePack(await temporaryDirectory());
    pipeAt(join(directory, ...placement.split("/")));
    // With a core version, the pack's core range is looked up in its package.json too.
    const { packs, skipped } = readRuleCatalog([directory], { coreVersion: "0.1.0" });
    expect(packs.size).toBe(0);
    expect(skipped).toEqual([expect.objectContaining({ path: directory, reason: `${join(directory, ...placement.split("/"))} is not a regular file: a pack is read only from the regular files in its folder` })]);
  });
});

describe("a pack file larger than 1 MiB", () => {
  it.each(["package.json", "pack.json", "rules/acme-pass-statement.json"])("is refused unread at %s", async placement => {
    const directory = acmePack(await temporaryDirectory());
    const path = join(directory, ...placement.split("/"));
    truncateSync(path, 64 * MAX_RULE_FILE_BYTES);
    const { packs, skipped } = readRuleCatalog([directory], { coreVersion: "0.1.0" });
    expect(packs.size).toBe(0);
    expect(skipped.map(entry => entry.reason)).toEqual([expect.stringContaining(`${path} is larger than 1 MiB`)]);
  });
});

describe("a folder pack added with `rerail packs add <folder>`", () => {
  afterEach(() => removeInstalledPacks());

  it.for(["rules/acme-pass-statement.json", "rules/lib/shared.rerail"])("is refused, quoting none of it, when %s is a symbolic link to a file outside it", async (placement, context) => {
    const root = await temporaryDirectory();
    writeFileSync(join(root, "secret.txt"), `${SECRET}\nsecond line\n`);
    const folder = acmePack(join(root, "author"));
    const link = join(folder, ...placement.split("/"));
    mkdirSync(join(link, ".."), { recursive: true });
    rmSync(link, { force: true });
    symlinkOrSkip(context, join(root, "secret.txt"), link);
    installPackDirectory(folder, "rerail-pack-acme");
    const { packs, skipped } = loadRuleCatalog();
    expect(packs.has("acme")).toBe(false);
    const reasons = skipped.map(entry => entry.reason);
    expect(reasons).toEqual([expect.stringContaining(`${join(...placement.split("/"))} is a symbolic link`)]);
    expect(reasons.join("\n")).not.toMatch(/password|hunter2|second line/u);
  });

  it("never hands a linked .rerail document to the engine", async context => {
    const root = await temporaryDirectory();
    writeFileSync(join(root, "secret.txt"), SECRET);
    const folder = rerailDocumentPack(join(root, "author"));
    symlinkOrSkip(context, join(root, "secret.txt"), join(folder, "rules", "acme-pass-statement.rerail"));
    const described: string[][] = [];
    expect(() => readRulePack(folder, paths => {
      described.push([...paths]);
      return [];
    })).toThrow(`${join("rules", "acme-pass-statement.rerail")} is a symbolic link`);
    expect(described).toEqual([]);
  });

  it("is refused in the engine's words without the document's text the engine quotes", async () => {
    const folder = rerailDocumentPack(await temporaryDirectory());
    writeFileSync(join(folder, "rules", "acme-pass-statement.rerail"), `${SECRET}\n`);
    const refusal = (paths: readonly string[]): RrDescription[] =>
      paths.map((path): RrDescription => ({ path, ok: false, error: `${path}: line 1: expected "(", got Id("password") near "${SECRET}\\nseco"` }));
    let message = "";
    try {
      readRulePack(folder, refusal);
    } catch (error) {
      message = (error as Error).message;
    }
    expect(message).toMatch(/whose document rules\/acme-pass-statement\.rerail the engine refuses: .*: line 1: expected "\("$/u);
    expect(message).not.toMatch(/password|hunter2/u);
  });
});

describe("a folder of rules past the entries a read lists", () => {
  it("is a checkout's own rules read up to the cap, and refused with why past it, its stamp then no longer walked", { timeout: FILL_TIMEOUT }, async () => {
    const root = await temporaryDirectory();
    const directory = join(root, ".rerail", "rules");
    mkdirSync(directory, { recursive: true });
    writeFileSync(join(directory, "a.json"), JSON.stringify(needle("worktree-needle")));
    // `a.json`, `lib` and what is in `lib`: the cap exactly.
    fill(join(directory, "lib"), MAX_RULES_FOLDER_ENTRIES - 2);
    const installed = testBundle();
    expect(worktreeRuleCatalog(installed, root).packs.has(WORKTREE_PACK_ID)).toBe(true);

    writeFileSync(join(directory, "lib", "one-more.txt"), "");
    const refused = worktreeRuleCatalog(installed, root);
    expect(refused.packs.has(WORKTREE_PACK_ID)).toBe(false);
    expect(refused.skipped).toEqual([...installed.skipped, {
      path: directory, packageName: null, version: null,
      reason: `it holds more than ${MAX_RULES_FOLDER_ENTRIES} files and folders, more than Rerail reads in a folder of rules`,
    }]);
    const stamp = await worktreeRulesStamp(root);
    writeFileSync(join(directory, "lib", "another.txt"), "");
    expect(await worktreeRulesStamp(root)).toBe(stamp);
  });

  it("is a listed pack refused with why", { timeout: FILL_TIMEOUT }, async () => {
    const root = await temporaryDirectory();
    acmePack(root);
    fill(join(root, "rerail-pack-acme", "1.0.0", "rules", "lib"), MAX_RULES_FOLDER_ENTRIES);
    listPacks(root, "rerail-pack-acme/1.0.0");
    const catalog = listedPackCatalog(testBundle(), root);
    expect(catalog.packs.has("acme")).toBe(false);
    expect(catalog.skipped.map(entry => entry.reason)).toContain(
      `.rerail/packs.json lists rerail-pack-acme/1.0.0, which holds more than ${MAX_RULES_FOLDER_ENTRIES} files and folders, more than Rerail reads in a folder of rules`,
    );
  });
});
