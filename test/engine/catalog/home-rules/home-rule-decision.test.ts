import { describe, expect, it } from "vitest";
import { decideHomeRule, type DecisionInput } from "../../../../src/engine/catalog/home-rules/home-rule-sync.js";
import { ABSENT } from "../../../../src/engine/catalog/home-rules/home-rules-file.js";

/** Digests by name: `t1` a text, `e1` an entry, `r1` a row; the row `r1` renders as `t1`/`e1` unless a case says otherwise. */
function input(overrides: Partial<DecisionInput> & { readonly fileText?: string; readonly fileEntry?: string }): DecisionInput {
  const { fileText = ABSENT, fileEntry = ABSENT, ...rest } = overrides;
  const file = { text: fileText, entry: fileEntry };
  return {
    record: undefined,
    file,
    fileAsRendered: file,
    row: ABSENT,
    rendered: undefined,
    folderListed: true,
    duplicate: false,
    ...rest,
  };
}

const R1 = { text: "t1", entry: "e1" };
const synced = { text: "t1", entry: "e1", row: "r1" };

describe("decideHomeRule", () => {
  it.each<[string, DecisionInput, ReturnType<typeof decideHomeRule>]>([
    // No record: the first sync, or a side made without the other.
    ["neither side", input({}), "none"],
    ["a row alone (first migration, or a rule an earlier Rerail added)", input({ row: "r1", rendered: R1 }), "export"],
    ["a damaged row alone stays a row", input({ row: "r1" }), "unrenderable"],
    ["a row and an entry left without its file, saying the same", input({ fileEntry: "e1", row: "r1", rendered: R1 }), "export"],
    ["a row and an entry left without its file, saying otherwise", input({ fileEntry: "e2", row: "r1", rendered: R1 }), "conflict"],
    ["a file alone (a new personal rule)", input({ fileText: "t1", fileEntry: "e1" }), "import"],
    ["both, the same (a run cut short after its writes)", input({ fileText: "t1", fileEntry: "e1", row: "r1", rendered: R1 }), "adopt"],
    ["both, the same text, the entry not written yet", input({ fileText: "t1", row: "r1", rendered: R1 }), "export"],
    ["both, different", input({ fileText: "t2", fileEntry: "e1", row: "r1", rendered: R1 }), "conflict"],
    // A record: which side moved since.
    ["in step", input({ record: synced, fileText: "t1", fileEntry: "e1", row: "r1", rendered: R1 }), "none"],
    ["the file changed", input({ record: synced, fileText: "t2", fileEntry: "e1", row: "r1", rendered: R1 }), "import"],
    ["the entry changed", input({ record: synced, fileText: "t1", fileEntry: "e2", row: "r1", rendered: R1 }), "import"],
    ["the file was removed", input({ record: synced, fileEntry: "e1", row: "r1", rendered: R1 }), "import"],
    ["the row changed (an earlier Rerail edited it)", input({ record: synced, fileText: "t1", fileEntry: "e1", row: "r2", rendered: { text: "t2", entry: "e1" } }), "export"],
    ["the row was removed (an earlier Rerail removed it)", input({ record: synced, fileText: "t1", fileEntry: "e1" }), "export"],
    ["an old edit invalidates an authored projection even though its canonical file is unchanged", input({ record: synced, fileText: "t1", fileEntry: "e1", row: "r2", rendered: { text: "t2", entry: "e1" }, authoredProjectionInvalidated: true }), "conflict"],
    ["an old removal cannot erase an authored projection", input({ record: synced, fileText: "t1", fileEntry: "e1", authoredProjectionInvalidated: true }), "conflict"],
    ["the row changed to one that cannot be written", input({ record: synced, fileText: "t1", fileEntry: "e1", row: "r2" }), "unrenderable"],
    ["both changed, to the same", input({ record: synced, fileText: "t2", fileEntry: "e1", row: "r2", rendered: { text: "t2", entry: "e1" } }), "adopt"],
    ["both changed, differently", input({ record: synced, fileText: "t2", fileEntry: "e1", row: "r2", rendered: { text: "t3", entry: "e1" } }), "conflict"],
    ["both removed", input({ record: synced }), "forget"],
    // Refusals before anything is judged.
    ["two files name the id", input({ record: synced, fileText: "t1", fileEntry: "e1", row: "r1", rendered: R1, duplicate: true }), "duplicate"],
    ["the folder cannot be listed", input({ record: synced, row: "r1", rendered: R1, folderListed: false }), "unlisted"],
  ])("%s", (_name, given, expected) => {
    expect(decideHomeRule(given)).toBe(expected);
  });

  describe("an export cut short between its writes finishes, and a person's edit since is not taken for it", () => {
    const pending = { text: "t1", entry: "e1", row: "r1", pending: { text: "t2", entry: "e2", row: "r2" } };
    const rendered = { text: "t2", entry: "e2" };
    it.each<[string, string, string, ReturnType<typeof decideHomeRule>]>([
      ["nothing written yet", "t1", "e1", "export"],
      ["rules.json written, not the file", "t1", "e2", "export"],
      ["the file written, not rules.json", "t2", "e1", "export"],
      ["both written, not recorded", "t2", "e2", "export"],
      ["the file edited by a person since", "t9", "e2", "conflict"],
    ])("%s", (_name, fileText, fileEntry, expected) => {
      expect(decideHomeRule(input({ record: pending, fileText, fileEntry, row: "r2", rendered }))).toBe(expected);
    });

    it("resumes an explicit database choice after an authored-projection conflict", () => {
      expect(decideHomeRule(input({ record: pending, fileText: "t1", fileEntry: "e1", row: "r2", rendered, authoredProjectionInvalidated: true }))).toBe("export");
    });

    it("a first export cut short (no file before it) finishes", () => {
      const first = { text: ABSENT, entry: ABSENT, row: ABSENT, pending: { text: "t1", entry: "e1", row: "r1" } };
      for (const [fileText, fileEntry] of [[ABSENT, ABSENT], [ABSENT, "e1"], ["t1", ABSENT], ["t1", "e1"]] as const) {
        expect(decideHomeRule(input({ record: first, fileText, fileEntry, row: "r1", rendered: R1 }))).toBe("export");
      }
    });

    it("a removal cut short (the row gone) finishes", () => {
      const removal = { ...synced, pending: { text: ABSENT, entry: ABSENT, row: ABSENT } };
      for (const [fileText, fileEntry] of [["t1", "e1"], ["t1", ABSENT], [ABSENT, "e1"], [ABSENT, ABSENT]] as const) {
        const decision = decideHomeRule(input({ record: removal, fileText, fileEntry, fileAsRendered: undefined }));
        expect(decision === "export" || decision === "forget").toBe(true);
      }
    });

    it("a row changed again since the export began is judged against the record", () => {
      expect(decideHomeRule(input({ record: pending, fileText: "t2", fileEntry: "e2", row: "r3", rendered: { text: "t3", entry: "e2" } }))).toBe("conflict");
    });
  });
});
