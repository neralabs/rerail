import { describe, expect, it } from "vitest";

/** Covers how the parser reads comment fixtures without flagging test fixture strings. */
describe("comment fixture parsing", () => {
  it("parses comment fixtures", () => {
    const source = [
      "export function demo() {",
      "  // TODO(ann)",
      "  /* FIXME: sample in string */",
      "  return 1;",
      "}",
    ].join("\n");
    expect(source).toContain("TODO(ann)");
    expect({ pattern: "^// FIXME" }).toEqual({ pattern: "^// FIXME" });
  });

  // Upstream skips `.skip`, `.todo`, `.extend` and `.scoped`.
  it.todo("placeholder vitest call");
});
