import { mkdirSync, mkdtempSync, readFileSync, realpathSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { type RuleFileReads, watchRuleFiles, WatchedRuleFiles } from "../../../../src/engine/catalog/watch/rule-file-reads.js";
import type { TreeNotice, TreeWatch } from "../../../../src/engine/code-rule/tree-watch.js";
import { unchangedRules } from "../../../../src/engine/rr/rr-rule-files.js";
import { ruleFileSha256 } from "../../../../src/engine/rr/rr-rule-reads.js";
import { StampTreeWatch } from "../../code-rule/worktree-walks/support/stamp-tree-watch.js";
import { linkFolder } from "../../../support/platform/links.js";
import { removeFolderSync } from "../../../support/platform/remove-folder.js";

const roots: string[] = [];
const releases: Array<() => void> = [];
afterEach(() => {
  for (const release of releases.splice(0)) release();
  for (const root of roots.splice(0)) removeFolderSync(root);
});

/** A folder of its own, by its physical path, holding `rules/<name>` with `text`. */
function rulesFolder(text = "one", name = "a.rerail"): { readonly root: string; readonly rules: string; readonly file: string } {
  const root = realpathSync(mkdtempSync(join(tmpdir(), "rerail-rule-file-reads-")));
  roots.push(root);
  const rules = join(root, "rules");
  mkdirSync(rules);
  const file = join(rules, name);
  writeFileSync(file, text);
  return { root, rules, file };
}

function text(reads: RuleFileReads, path: string): string {
  return reads.derived("text", path, file => readFileSync(file, "utf8"));
}

/** A watch whose takes hand on what a test queued (`tell`), and which watches every root it is asked to. */
class ToldWatch implements TreeWatch {
  readonly #told: TreeNotice[] = [];
  tell(notice: Partial<TreeNotice> & { readonly root: string }): void {
    this.#told.push({ changed: [], renamed: [], lost: false, ended: false, ...notice });
  }
  watch(): boolean {
    return true;
  }
  unwatch(): void {}
  take(): TreeNotice[] {
    return this.#told.splice(0);
  }
  close(): void {}
}

describe("the rule file reads every catalog's freshness check takes", () => {
  it("keeps a read while the watch reports nothing of its entry, and reads it again once the watch reports a change", async () => {
    const { rules, file } = rulesFolder();
    const watch = new StampTreeWatch();
    const reads = new WatchedRuleFiles(watch);
    const first = reads.check();
    expect(text(first, file)).toBe("one");
    await watch.unnoticed(rules, async () => writeFileSync(file, "two"));
    const kept = reads.check();
    expect([text(kept, file), kept.seen]).toEqual(["one", first.seen]);
    writeFileSync(file, "three");
    const after = reads.check();
    expect(text(after, file)).toBe("three");
    expect(after.seen).not.toBe(first.seen);
  });

  it("keeps a read and what it saw when another entry of its folder changes", () => {
    const { rules, file } = rulesFolder();
    const reads = new WatchedRuleFiles(new StampTreeWatch());
    const first = reads.check();
    first.stat(file);
    writeFileSync(join(rules, "other.json"), "{}");
    expect(reads.check().seen).toBe(first.seen);
  });

  it.each([
    ["lost its notices", (watch: StampTreeWatch, root: string) => watch.lose(root)],
    ["ended", (watch: StampTreeWatch, root: string) => watch.end(root)],
  ])("reads the folder again when its watch %s", async (_what, fail) => {
    const { rules, file } = rulesFolder();
    const watch = new StampTreeWatch();
    const reads = new WatchedRuleFiles(watch);
    const first = reads.check();
    text(first, file);
    await watch.unnoticed(rules, async () => writeFileSync(file, "two"));
    fail(watch, rules);
    const after = reads.check();
    expect([text(after, file), after.seen === first.seen]).toEqual(["two", false]);
  });

  it("keeps nothing it read where no watch is had, and moves what it saw at each check that reads there", () => {
    const { rules, file } = rulesFolder();
    const watch = new StampTreeWatch();
    watch.unwatchable(rules);
    const reads = new WatchedRuleFiles(watch);
    const first = reads.check();
    text(first, file);
    const second = reads.check();
    expect(second.seen).not.toBe(first.seen);
    writeFileSync(file, "two");
    expect(text(second, file)).toBe("two");
  });

  it.each(["throws", "gives no digest"])("retries a read that %s without a change notice", failure => {
    const { file } = rulesFolder();
    const reads = new WatchedRuleFiles(new ToldWatch());
    const first = reads.check();
    if (failure === "throws") {
      expect(() => first.derived("sha256", file, () => { throw new Error("EMFILE"); })).toThrow("EMFILE");
    } else {
      expect(first.derived("sha256", file, () => undefined)).toBeUndefined();
    }
    const next = reads.check();
    expect(next.derived("sha256", file, ruleFileSha256)).toBe("7692c3ad3540bb803c020b3aee66cd8887123234ea0c6e7143c0add73ff431ed");
    expect(next.seen).not.toBe(first.seen);
  });

  it.each(["pack", "manifest"])("sees the linked %s when the target returns outside the link's folder", entry => {
    const { root, rules } = rulesFolder();
    const target = join(root, "pack");
    const link = join(rules, "linked");
    linkFolder(target, link);
    const reads = new WatchedRuleFiles(new StampTreeWatch());
    const first = reads.check();
    const path = entry === "pack" ? link : join(link, "pack.json");
    expect(() => first.stat(path)).toThrow(/ENOENT/u);
    mkdirSync(target);
    writeFileSync(join(target, "pack.json"), "{}");
    const next = reads.check();
    expect(next.stat(path).isDirectory()).toBe(entry === "pack");
    expect(next.seen).not.toBe(first.seen);
  });

  it("reads through a link again when the link is pointed elsewhere, which only the link's folder reports", () => {
    const { root, rules } = rulesFolder();
    // A name of another length: the stand-in watch tells a link by its stamp, which a link made again may otherwise share.
    const other = join(root, "other-rules");
    mkdirSync(other);
    writeFileSync(join(other, "a.rerail"), "elsewhere");
    const link = join(root, "linked");
    const kind = process.platform === "win32" ? "junction" : "dir";
    symlinkSync(rules, link, kind);
    const reads = new WatchedRuleFiles(new StampTreeWatch());
    expect(text(reads.check(), join(link, "a.rerail"))).toBe("one");
    removeFolderSync(link);
    symlinkSync(other, link, kind);
    expect(text(reads.check(), join(link, "a.rerail"))).toBe("elsewhere");
    writeFileSync(join(other, "a.rerail"), "elsewhere, edited");
    expect(text(reads.check(), join(link, "a.rerail"))).toBe("elsewhere, edited");
  });

  it("reads through a folder put back as a link, and again when that link is pointed elsewhere", () => {
    const { root, rules } = rulesFolder();
    const [first, second] = ["first-target", "second-target-folder"].map(name => {
      mkdirSync(join(root, name));
      writeFileSync(join(root, name, "a.rerail"), name);
      return join(root, name);
    });
    const kind = process.platform === "win32" ? "junction" : "dir";
    const reads = new WatchedRuleFiles(new StampTreeWatch());
    expect(text(reads.check(), join(rules, "a.rerail"))).toBe("one");
    removeFolderSync(rules);
    symlinkSync(first!, rules, kind);
    expect(text(reads.check(), join(rules, "a.rerail"))).toBe("first-target");
    removeFolderSync(rules);
    symlinkSync(second!, rules, kind);
    expect(text(reads.check(), join(rules, "a.rerail"))).toBe("second-target-folder");
  });

  it("keeps a missing entry's read, watched in the nearest folder above it, and reads it once it is made", () => {
    const { root } = rulesFolder();
    const missing = join(root, "lib", "b.rerail");
    const reads = new WatchedRuleFiles(new StampTreeWatch({ byFolder: true }));
    const first = reads.check();
    expect(() => text(first, missing)).toThrow(/ENOENT/u);
    expect(reads.check().seen).toBe(first.seen);
    mkdirSync(join(root, "lib"));
    writeFileSync(missing, "made");
    expect(text(reads.check(), missing)).toBe("made");
    writeFileSync(missing, "made again");
    expect(text(reads.check(), missing)).toBe("made again");
  });

  it("reads a folder made between its lookup and its watch again at each edit in it", () => {
    const { root } = rulesFolder();
    const missing = join(root, "lib", "b.rerail");
    const watch = new StampTreeWatch({ byFolder: true });
    const watchRoot = watch.watch.bind(watch);
    // The folder is made after the read found it missing, and before the folder above it is watched.
    vi.spyOn(watch, "watch").mockImplementationOnce((at, folders) => {
      mkdirSync(join(root, "lib"));
      writeFileSync(missing, "made");
      return watchRoot(at, folders);
    });
    const reads = new WatchedRuleFiles(watch);
    expect(text(reads.check(), missing)).toBe("made");
    writeFileSync(missing, "edited");
    expect(text(reads.check(), missing)).toBe("edited");
  });

  it.each([
    ["win32", "a.rerail", "A.RERAIL", true],
    ["linux", "a.rerail", "A.RERAIL", false],
    ["win32", "rr-sample-assert.rerail", "RR-SAM~1.RER", true],
  ] as const)("on %s, takes a notice naming %s as %s for a change to it: %s", (platform, name, named, dropped) => {
    const { rules, file } = rulesFolder("one", name);
    const watch = new ToldWatch();
    const reads = new WatchedRuleFiles(watch, platform);
    const first = reads.check();
    text(first, file);
    watch.tell({ root: rules, changed: [named] });
    expect(reads.check().seen !== first.seen).toBe(dropped);
  });

  it.each(["win32", "darwin"] as const)("on %s, whose watch hands a change over after the write, refuses a rule edited after its digest was read", platform => {
    const { rules, file } = rulesFolder();
    const watch = new StampTreeWatch();
    releases.push(watchRuleFiles(watch, platform));
    const read = [{ id: "a", files: [{ path: file, sha256: ruleFileSha256(file)! }] }];
    expect(unchangedRules(read).failures).toEqual([]);
    watch.hold(rules);
    writeFileSync(file, "two");
    expect(unchangedRules(read).failures.map(failure => failure.ruleId)).toEqual(["a"]);
  });
});
