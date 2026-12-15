import { mkdirSync, mkdtempSync, realpathSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { WatchedRuleFiles } from "../../../../src/engine/catalog/watch/rule-file-reads.js";
import type { TreeNotice, TreeWatch } from "../../../../src/engine/code-rule/tree-watch.js";
import { StampTreeWatch } from "../../code-rule/worktree-walks/support/stamp-tree-watch.js";
import { removeFolderSync } from "../../../support/platform/remove-folder.js";

const roots: string[] = [];
afterEach(() => {
  for (const root of roots.splice(0)) removeFolderSync(root);
});

/** A folder of its own, by its physical path, holding `rules/a.rerail` with `text`. */
function rulesFolder(text = "one"): { readonly root: string; readonly rules: string; readonly file: string } {
  const root = realpathSync(mkdtempSync(join(tmpdir(), "rerail-rule-file-reads-")));
  roots.push(root);
  const rules = join(root, "rules");
  mkdirSync(rules);
  const file = join(rules, "a.rerail");
  writeFileSync(file, text);
  return { root, rules, file };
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
    expect(first.readText(file)).toBe("one");
    await watch.unnoticed(rules, async () => writeFileSync(file, "two"));
    const kept = reads.check();
    expect([kept.readText(file), kept.seen]).toEqual(["one", first.seen]);
    writeFileSync(file, "three");
    const after = reads.check();
    expect(after.readText(file)).toBe("three");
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
    first.readText(file);
    await watch.unnoticed(rules, async () => writeFileSync(file, "two"));
    fail(watch, rules);
    const after = reads.check();
    expect([after.readText(file), after.seen === first.seen]).toEqual(["two", false]);
  });

  it("keeps nothing it read where no watch is had, and moves what it saw at each check that reads there", () => {
    const { rules, file } = rulesFolder();
    const watch = new StampTreeWatch();
    watch.unwatchable(rules);
    const reads = new WatchedRuleFiles(watch);
    const first = reads.check();
    first.readText(file);
    const second = reads.check();
    expect(second.seen).not.toBe(first.seen);
    writeFileSync(file, "two");
    expect(second.readText(file)).toBe("two");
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
    expect(reads.check().readText(join(link, "a.rerail"))).toBe("one");
    removeFolderSync(link);
    symlinkSync(other, link, kind);
    expect(reads.check().readText(join(link, "a.rerail"))).toBe("elsewhere");
    writeFileSync(join(other, "a.rerail"), "elsewhere, edited");
    expect(reads.check().readText(join(link, "a.rerail"))).toBe("elsewhere, edited");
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
    expect(reads.check().readText(join(rules, "a.rerail"))).toBe("one");
    removeFolderSync(rules);
    symlinkSync(first!, rules, kind);
    expect(reads.check().readText(join(rules, "a.rerail"))).toBe("first-target");
    removeFolderSync(rules);
    symlinkSync(second!, rules, kind);
    expect(reads.check().readText(join(rules, "a.rerail"))).toBe("second-target-folder");
  });

  it("watches a folder not there yet in the nearest one above it, and reads it once it is made", async () => {
    const { root } = rulesFolder();
    const missing = join(root, "lib", "b.rerail");
    const watch = new StampTreeWatch();
    const reads = new WatchedRuleFiles(watch);
    expect(() => reads.check().readText(missing)).toThrow(/ENOENT/u);
    await watch.unnoticed(root, async () => {
      mkdirSync(join(root, "lib"));
      writeFileSync(missing, "made");
    });
    expect(() => reads.check().readText(missing)).toThrow(/ENOENT/u);
    writeFileSync(missing, "made again");
    expect(reads.check().readText(missing)).toBe("made again");
  });

  it.each([
    ["win32", "A.RERAIL", true],
    ["linux", "A.RERAIL", false],
  ] as const)("on %s, takes a notice naming %s as one of a.rerail: %s", (platform, named, dropped) => {
    const { rules, file } = rulesFolder();
    const watch = new ToldWatch();
    const reads = new WatchedRuleFiles(watch, platform);
    const first = reads.check();
    first.readText(file);
    watch.tell({ root: rules, changed: [named] });
    expect(reads.check().seen !== first.seen).toBe(dropped);
  });
});
