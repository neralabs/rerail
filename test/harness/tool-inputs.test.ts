import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { editEffect, namedPaths } from "../../src/harness/tool-inputs.js";

describe("namedPaths", () => {
  it("extracts the paths an edit tool's input names, any file, leaving out multi-line strings", () => {
    expect(namedPaths({ path: "src/a.py", content: "pass" })).toEqual(["src/a.py"]);
    expect(namedPaths({ patch: "[src/a.ts#A1B2]\nPUT 1.=1:\n+pass\n" })).toEqual(["src/a.ts"]);
    expect(namedPaths({ paths: ["src/a.rs", "docs/policy.md"] })).toEqual(["src/a.rs", "docs/policy.md"]);
    expect(namedPaths({ path: "Justfile", content: "build:\n" })).toEqual(["Justfile"]);
    expect(namedPaths({ input: "*** Begin Patch\n*** Update File: src/a.py\n@@\n-x\n+y\n*** End Patch\n" })).toEqual(["src/a.py"]);
    expect(namedPaths({ input: "patch body\nwith no file header\n" })).toEqual([]);
    expect(namedPaths({ path: "src/a.py\nsrc/b.py" })).toEqual([]);
  });
});

describe("editEffect", () => {
  const folder = resolve("session-folder");

  it("names each file an edit tool's input names, relative ones from the session's folder", () => {
    expect(editEffect({ path: "src/a.py", content: "pass" }, folder)).toEqual({ kind: "edit", files: [resolve(folder, "src/a.py")] });
    expect(editEffect({ paths: [resolve(folder, "src/a.rs"), "docs/policy.md"] }, folder)).toEqual({
      kind: "edit",
      files: [resolve(folder, "src/a.rs"), resolve(folder, "docs/policy.md")],
    });
  });

  it("gives an absolute path in the platform's form, as the checkout's watcher names it", () => {
    // On Windows `/abs/b.py` from a folder on `D:` is `D:\abs\b.py`; everywhere, `..` and `.` are resolved away.
    expect(editEffect({ path: "/abs/../abs/./b.py" }, folder)).toEqual({ kind: "edit", files: [resolve(folder, "/abs/b.py")] });
  });

  it("says an edit whose input names no file may write anything", () => {
    expect(editEffect({ input: "patch body\nwith no file header\n" }, folder)).toEqual({ kind: "other" });
  });
});
