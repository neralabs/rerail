/**
 * Rules created by you written in `.rerail` (`created-rerail-rule.ts`): stored in the library as their file's text and
 * the files they include from beside it, written out beside the database for the engine and the `.rerail` runner, and
 * held to the limits a pack's `.rerail` rule has.
 */
import { createHash } from "node:crypto";
import { chmodSync, existsSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { eq } from "drizzle-orm";
import { describe, expect, it, vi } from "vitest";
import {
  coreRerailLibrary,
  createdRerailRuleOf,
  createdRulesDirectory,
  policyIdOf,
  readCreatedRerailRule,
  storedRerailRuleSchema,
  withPolicyId,
  writtenRerailRule,
  type StoredRerailRule,
} from "../../../../src/engine/catalog/rerail-rules/created-rerail-rule.js";
import type { RerailDescription } from "../../../../src/engine/catalog/rerail-rules/rerail-rule.js";
import { physicalPath } from "../../../../src/engine/catalog/checkout-control.js";
import type { RrDescription } from "../../../../src/engine/rr/rr-runner.js";
import { loadPersonalCatalog, personalHomeForDatabase } from "../../../../src/engine/catalog/personal-rules/personal-pack.js";
import { exportRulesDump, importRulesDump } from "../../../../src/engine/catalog/rule-bootstrap.js";
import { getLibraryRule, libraryRuleDigest, listLibraryRules, quarantinedLibraryRules, storeLibraryRule, upsertLibraryRule } from "../../../../src/engine/catalog/rule-library.js";
import { stableJsonText } from "../../../../src/engine/stable-json.js";
import { openRerailDatabase } from "../../../../src/engine/storage/database.js";
import { libraryRules } from "../../../../src/engine/storage/schema.js";
import { NO_POSIX_MODES, POSIX_MODES } from "../../../support/platform/file-mode.js";
import { removeFolderSync } from "../../../support/platform/remove-folder.js";
import { codeRule, temporaryDatabase, temporaryDirectory, testBundle } from "../../../support/rule-configuration-builders.js";

/** Reading a `.rerail` rule starts the runner's child, which reads core's library; on a loaded machine that takes seconds. */
const CHILD_TIMEOUT = 120_000;

/** A rule reporting each `print(...)` call that reads a helper from `lib/calls.rerail`, beside it. */
const STORED: StoredRerailRule = {
  id: "mine-no-print",
  source: [
    '.policy "mine-no-print" revision 1',
    '.description "Use logging, not print."',
    ".language python",
    ".mode steer",
    '.scope include "**/*.py"',
    '#include "lib/calls.rerail"',
    '.violation P(at: node) code "P1" "no print"',
    'P(c) :- named_call(c, "print").',
    "",
  ].join("\n"),
  files: {
    "lib/calls.rerail": '.decl named_call(c: node, name: symbol)\nnamed_call(c, name) :- kind(c, "call"), field(c, "function", f), text(f, name).\n',
  },
};

/**
 * The payload hash of a created rule, computed here from what the library stores of it, its text and its own
 * files: nothing of core's library is in it.
 */
function storedDigest(stored: StoredRerailRule): string {
  return `sha256:${createHash("sha256").update(stableJsonText({ kind: "rerail", rule: stored })!).digest("hex")}`;
}

/** The permission bits of `path`. */
const modeOf = (path: string): number => statSync(path).mode & 0o777;

/** The modes of `created-rules/`, the rule's folder, its `lib/`, and the rule's two files, written at `path`. */
function modesBelow(directory: string, path: string): number[] {
  const lib = join(dirname(path), "lib");
  return [directory, dirname(path), lib, path, join(lib, "calls.rerail")].map(modeOf);
}

describe("a rule created by you written in .rerail", { timeout: CHILD_TIMEOUT }, () => {
  it("is written out by its content with the files it includes, and read by the engine there", async () => {
    const directory = createdRulesDirectory(join(await temporaryDirectory(), "rerail.sqlite"));

    const read = readCreatedRerailRule(directory, STORED);

    if (!read.ok) throw new Error(read.reason);
    expect(read.rule).toMatchObject({ id: "mine-no-print", revision: 1, mode: "steer", description: "Use logging, not print.", language: "python", codes: ["P1"] });
    expect(dirname(dirname(read.rule.path))).toBe(directory);
    // The engine names each file by its physical path (`/private/tmp` for macOS's `/tmp`).
    expect(read.rule.includes.map(file => file.path)).toContain(physicalPath(join(dirname(read.rule.path), "lib", "calls.rerail")));

    // A hand edit of the file is written over: the engine reads what the library stores.
    writeFileSync(read.rule.path, "edited\n");
    const again = readCreatedRerailRule(directory, STORED);
    expect(again.ok && again.rule.path).toBe(read.rule.path);
    expect(readFileSync(read.rule.path, "utf8")).toBe(STORED.source);
  });

  it("keeps the engine's reading beside its folder, so the daemon has it at once, and is only being read where it has none", async () => {
    const directory = createdRulesDirectory(join(await temporaryDirectory(), "rerail.sqlite"));
    const read = readCreatedRerailRule(directory, STORED);
    if (!read.ok) throw new Error(read.reason);
    const kept = `${dirname(read.rule.path)}.readings.json`;
    if (POSIX_MODES) expect(modeOf(kept)).toBe(0o600);

    // The daemon, as it starts: a process with no reading of its own, which reads rule files off its thread. Its modules
    // are imported afresh (`vi.resetModules`), as that state is theirs.
    const daemon = async () => {
      vi.resetModules();
      const reads = await import("../../../../src/engine/rr/rr-rule-reads.js");
      reads.readRuleFilesInBackground();
      return { reads, created: await import("../../../../src/engine/catalog/rerail-rules/created-rerail-rule.js") };
    };
    const first = await daemon();
    expect(first.created.readCreatedRerailRule(directory, STORED)).toEqual(read);

    // A daemon of another engine build has no reading kept for it: the rule is being read, not refused, until its own
    // read lands, which it keeps.
    rmSync(kept);
    const other = await daemon();
    expect(other.created.readCreatedRerailRule(directory, STORED)).toEqual({ ok: false, reason: other.reads.READING_IN_BACKGROUND, beingRead: true });
    expect(await other.reads.withRuleFilesRead(() => other.created.readCreatedRerailRule(directory, STORED))).toEqual(read);
    expect(existsSync(kept)).toBe(true);
  });

  it("is written in folders 0700 as files 0600, as every other file of the Rerail home, under a folder others can list", async ({ skip }) => {
    skip(!POSIX_MODES, NO_POSIX_MODES);
    const parent = await temporaryDirectory();
    chmodSync(parent, 0o755);
    const directory = createdRulesDirectory(join(parent, "rerail.sqlite"));

    const path = writtenRerailRule(directory, STORED);

    expect(modesBelow(directory, path)).toEqual([0o700, 0o700, 0o700, 0o600, 0o600]);
  });

  it("keeps its files to their owner when it writes them again, a file an earlier build wrote 0644 with the same text included", async ({ skip }) => {
    skip(!POSIX_MODES, NO_POSIX_MODES);
    const directory = createdRulesDirectory(join(await temporaryDirectory(), "rerail.sqlite"));
    const path = writtenRerailRule(directory, STORED);
    const lib = join(dirname(path), "lib", "calls.rerail");
    for (const file of [path, lib]) chmodSync(file, 0o644);
    const written = [path, lib].map(file => statSync(file).ino);

    expect(writtenRerailRule(directory, STORED)).toBe(path);

    // The same files, left in place since their text matches, with their mode set again.
    expect([path, lib].map(file => statSync(file).ino)).toEqual(written);
    expect([path, lib].map(modeOf)).toEqual([0o600, 0o600]);
  });

  it("is refused, in the engine's words, where its file does not read, or its .policy names another id", async () => {
    const directory = createdRulesDirectory(join(await temporaryDirectory(), "rerail.sqlite"));

    expect(readCreatedRerailRule(directory, { ...STORED, files: {} })).toEqual({ ok: false, reason: expect.stringContaining("lib/calls.rerail") });
    expect(readCreatedRerailRule(directory, { ...STORED, id: "another" })).toEqual({ ok: false, reason: "its .policy id is mine-no-print, not another" });
  });

  it("is written to a file of a fixed name whatever its id, so an id never decides where a file goes", async () => {
    const directory = createdRulesDirectory(join(await temporaryDirectory(), "rerail.sqlite"));
    for (const id of ["local:no-print", "../../escape"]) {
      const read = readCreatedRerailRule(directory, { ...STORED, id, source: withPolicyId(STORED.source, id) });
      if (!read.ok) throw new Error(read.reason);
      expect(read.rule.id).toBe(id);
      expect(read.rule.path).toBe(join(directory, basename(dirname(read.rule.path)), "rule.rerail"));
    }
    expect(readCreatedRerailRule(directory, { ...STORED, files: { "rule.rerail": "" } })).toEqual({ ok: false, reason: expect.stringContaining("rule.rerail: an included file's path") });
  });

  it("is refused where it includes a file outside its folder and core's library, which the library would not keep", async () => {
    const directory = createdRulesDirectory(join(await temporaryDirectory(), "rerail.sqlite"));
    // The engine reads an include only from core's library or below the including file's folder; this guards the rest.
    const elsewhere = join(directory, "elsewhere.rerail");
    const describe = (paths: readonly string[]): RrDescription[] => paths.map(path => ({
      path, ok: true, id: "mine-no-print", revision: 1, description: "d", mode: "steer", language: "python",
      scope: { include: [], exclude: [], text: [], toolCalls: false, calls: null }, codes: [], tests: 0,
      violations: [], options: [], listOptions: [], anyOption: false, runSettings: [], optionTakes: [],
      files: [{ path, sha256: "0" }, { path: join(dirname(path), "lib", "calls.rerail"), sha256: "1" }, { path: elsewhere, sha256: "2" }],
    }));

    expect(readCreatedRerailRule(directory, STORED, describe)).toEqual({
      ok: false, reason: `it includes ${physicalPath(elsewhere)}, outside its own folder and core's .rerail library: put the file beside the rule, under a folder of its own such as lib/`,
    });
  });

  it("has the limits a pack's .rerail rule has, and outside a pack reads no tool calls and offers no fix", () => {
    const described: RerailDescription = {
      path: "/x/r.rerail", ok: true, id: "r", revision: 1, description: "d", mode: "steer", language: "python",
      scope: { include: [], exclude: [], text: [], toolCalls: false, calls: null }, codes: [], tests: 0,
      violations: [], options: [], listOptions: [], anyOption: false, runSettings: [], optionTakes: [],
      files: [{ path: "/x/r.rerail", sha256: "0" }],
    };
    expect(createdRerailRuleOf({ ...described, mode: "block" }, "")).toEqual({ ok: false, reason: "block mode is not supported yet for a .rerail rule; use steer or log" });
    expect(createdRerailRuleOf({ ...described, scope: { ...described.scope, toolCalls: true } }, "")).toEqual({
      ok: false, reason: "a .rerail rule that reads tool calls (.scope tool_calls) is supported only in a rule pack yet",
    });
    expect(createdRerailRuleOf({ ...described, violations: [{ name: "V", suppress: [], fixes: ["v_fix"] }] }, "")).toEqual({
      ok: false, reason: "a .rerail rule whose findings carry a fix is supported only in a rule pack yet",
    });
    expect(createdRerailRuleOf({ ...described, violations: [{ name: "V", suppress: [{ tool: "ruff", rules: ["T201"] }], fixes: [] }] }, "")).toMatchObject({ ok: true });
    expect(createdRerailRuleOf({ path: "/x/r.rerail", ok: false, error: "line 1: no" }, "")).toEqual({ ok: false, reason: "line 1: no" });
  });

  it("is stored in the library as its text and its own files, at a digest of those, carried by a rules dump, and quarantined when a row names a file outside its folder", async () => {
    const db = await temporaryDatabase();
    const read = readCreatedRerailRule(createdRulesDirectory(db.$client.name), STORED);
    if (!read.ok) throw new Error(read.reason);

    const stored = storeLibraryRule(db, testBundle(), { kind: "rerail", rule: read.rule });

    expect(db.select({ document: libraryRules.document, kind: libraryRules.kind }).from(libraryRules).get()).toEqual({
      kind: "code", document: { kind: "rerail", rule: STORED },
    });
    expect(stored.payloadHash).toBe(storedDigest(STORED));
    expect(getLibraryRule(db, "mine-no-print")?.document).toMatchObject({ kind: "rerail", rule: { id: "mine-no-print", source: STORED.source } });

    // A rules dump carries it as the library stores it, and another machine reads it back the same.
    const dump = JSON.parse(JSON.stringify(exportRulesDump(db))) as ReturnType<typeof exportRulesDump>;
    expect(dump.library).toEqual([expect.objectContaining({ kind: "code", written: "rerail", rule: STORED })]);
    const other = await temporaryDatabase();
    importRulesDump(other, testBundle(), dump);
    expect(loadPersonalCatalog(personalHomeForDatabase(other.$client.name)!).rules.get("mine-no-print")).toMatchObject({
      payloadHash: stored.payloadHash,
      document: { kind: "rerail", rule: { source: STORED.source } },
    });

    db.update(libraryRules).set({ document: { kind: "rerail", rule: { ...STORED, files: { "../outside.rerail": "" } } } }).where(eq(libraryRules.ruleId, "mine-no-print")).run();
    expect(getLibraryRule(db, "mine-no-print")).toBeUndefined();
    expect(quarantinedLibraryRules(db)).toEqual([expect.objectContaining({ ruleId: "mine-no-print", kind: "code", reason: expect.stringContaining("stays below the rule's folder") })]);
  });

  it("is written 0600 in folders 0700 by a library read beside a database named outside the Rerail home, in a folder others can list", async ({ skip }) => {
    skip(!POSIX_MODES, NO_POSIX_MODES);
    // As `--database <file>` names one, in a folder others may share: the writer's open leaves its mode as it found it.
    const outside = await temporaryDirectory();
    chmodSync(outside, 0o755);
    const db = openRerailDatabase(join(outside, "rerail.sqlite"));
    try {
      const directory = createdRulesDirectory(db.$client.name);
      const read = readCreatedRerailRule(directory, STORED);
      if (!read.ok) throw new Error(read.reason);
      storeLibraryRule(db, testBundle(), { kind: "rerail", rule: read.rule });
      removeFolderSync(directory);

      const document = getLibraryRule(db, "mine-no-print")?.document;

      if (document?.kind !== "rerail") throw new Error(`the library read ${String(document?.kind)}, not the .rerail rule`);
      expect(modesBelow(directory, document.rule.path)).toEqual([0o700, 0o700, 0o700, 0o600, 0o600]);
      expect(modeOf(outside)).toBe(0o755);
    } finally {
      db.$client.close();
    }
  });

  it("is never replaced by a JSON rule under its id, while a row a damaged file left is still mended by one", async () => {
    const db = await temporaryDatabase();
    const read = readCreatedRerailRule(createdRulesDirectory(db.$client.name), STORED);
    if (!read.ok) throw new Error(read.reason);
    storeLibraryRule(db, testBundle(), { kind: "rerail", rule: read.rule });

    expect(() => upsertLibraryRule(db, testBundle(), codeRule("mine-no-print"), "code"))
      .toThrow("mine-no-print is written in .rerail: save your edit of its file with rerail rules add <file>.rerail, or remove it before storing a JSON rule under its id");
    expect(getLibraryRule(db, "mine-no-print")?.document.kind).toBe("rerail");

    db.$client.prepare("UPDATE library_rules SET document_json = 'not json' WHERE rule_id = ?").run("mine-no-print");
    expect(upsertLibraryRule(db, testBundle(), codeRule("mine-no-print"), "code").document.kind).toBe("code");
  });

  it("is hashed over its text and its own files, which an edit of its lib/ moves and core's library is not part of", async () => {
    const directory = createdRulesDirectory(join(await temporaryDirectory(), "rerail.sqlite"));
    const withCore: StoredRerailRule = { ...STORED, source: STORED.source.replace("#include", '#include "python/calls.rerail"\n#include') };

    const read = readCreatedRerailRule(directory, withCore);

    if (!read.ok) throw new Error(read.reason);
    // The engine read a file of core's library for it, and the digest is over the stored text and lib/ alone: a
    // Rerail update that changes core's library leaves the rule's payload hash as it is.
    expect(read.rule.includes.map(file => physicalPath(file.path))).toContain(join(coreRerailLibrary(), "python", "calls.rerail"));
    expect(libraryRuleDigest({ kind: "rerail", rule: read.rule })).toBe(storedDigest(withCore));

    const edited: StoredRerailRule = { ...withCore, files: { "lib/calls.rerail": `${withCore.files["lib/calls.rerail"]}// edited\n` } };
    const readEdited = readCreatedRerailRule(directory, edited);
    if (!readEdited.ok) throw new Error(readEdited.reason);
    expect(libraryRuleDigest({ kind: "rerail", rule: readEdited.rule })).toBe(storedDigest(edited));
    expect(libraryRuleDigest({ kind: "rerail", rule: readEdited.rule })).not.toBe(libraryRuleDigest({ kind: "rerail", rule: read.rule }));
  });

  it("is refused from a rules dump whose files name a path outside its folder, and nothing is written", async () => {
    const db = await temporaryDatabase();
    const read = readCreatedRerailRule(createdRulesDirectory(db.$client.name), STORED);
    if (!read.ok) throw new Error(read.reason);
    storeLibraryRule(db, testBundle(), { kind: "rerail", rule: read.rule });
    const dump = JSON.parse(JSON.stringify(exportRulesDump(db))) as ReturnType<typeof exportRulesDump>;
    const other = await temporaryDatabase();
    const home = dirname(other.$client.name);
    const files = (): string[] => readdirSync(home, { recursive: true, encoding: "utf8" }).filter(name => !name.startsWith(basename(other.$client.name))).sort();
    const before = files();

    for (const path of ["../../escaped.rerail", "lib\\..\\..\\escaped.rerail", "C:escaped.rerail", "/escaped.rerail"]) {
      const escaping = { ...dump, library: dump.library.map(entry => ({ ...entry, rule: { ...STORED, files: { [path]: "escaped" } } })) };
      expect(() => importRulesDump(other, testBundle(), escaping)).toThrow("rules dump library[0] is no code rule written in .rerail as Rerail stores one");
    }

    expect(listLibraryRules(other)).toEqual([]);
    expect(files()).toEqual(before);
  });
});

describe("a stored .rerail rule's file paths", () => {
  it.each(["lib/calls.rerail", "lib/deeper/calls.rerail"])("take %s, a plain path below the rule's folder", path => {
    expect(storedRerailRuleSchema.safeParse({ ...STORED, files: { [path]: "" } }).success).toBe(true);
  });

  // A `\` is a separator, and `C:` a drive, only on Windows: each is refused on every platform, so a stored rule reads the same everywhere.
  it.each(["../x.rerail", "lib/../../x.rerail", "lib\\x.rerail", "C:x.rerail", "/abs.rerail", "./x", "a//b", "lib/", "", "rule.rerail"])(
    "refuse %s, which leaves the rule's folder on some platform, is no plain relative path in / form, or is the rule's own file",
    path => {
      const parsed = storedRerailRuleSchema.safeParse({ ...STORED, files: { [path]: "" } });
      expect(parsed.success).toBe(false);
      expect(parsed.error?.issues[0]?.message).toBe(`${path}: an included file's path is relative and stays below the rule's folder`);
    },
  );
});

describe("a .rerail rule's .policy id", () => {
  it("is read, and replaced for a copy, wherever the line is and whatever it holds after the id", () => {
    const source = '// a comment\n  .policy "a-rule" revision 3\n.description "x"\n';
    expect(policyIdOf(source)).toBe("a-rule");
    expect(withPolicyId(source, "a-rule-copy")).toBe('// a comment\n  .policy "a-rule-copy" revision 3\n.description "x"\n');
    expect(policyIdOf(".description \"no id\"\n")).toBeUndefined();
  });
});
