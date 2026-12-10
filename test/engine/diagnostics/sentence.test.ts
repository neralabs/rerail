import { describe, expect, it } from "vitest";
import { joinReasons, sentence } from "../../../src/engine/diagnostics/sentence.js";

describe("diagnostic sentence helpers", () => {
  it.each([
    ["plain clause", "plain clause."],
    ["already ended.", "already ended."],
    ["already ended.  ", "already ended."],
    ["urgent!", "urgent!"],
    ["question?", "question?"],
    ['has id "no-pass."', 'has id "no-pass.".'],
    ["holds `_`, `-` and `.`", "holds `_`, `-` and `.`."],
  ])("ends %j once as %j", (input, expected) => {
    expect(sentence(input)).toBe(expected);
  });

  it.each([
    [["one.", "two."], "one; two."],
    [["one.", "two"], "one; two."],
    [['has id "no-pass."', "pack.json: invalid"], 'has id "no-pass."; pack.json: invalid.'],
    [['has id "no-pass."'], 'has id "no-pass.".'],
    [["holds `_`, `-` and `.`.", "other."], "holds `_`, `-` and `.`; other."],
    [["wait...", "next"], "wait...; next."],
    [["first.", "what?"], "first; what?"],
  ])("joins %j into %j", (input, expected) => {
    expect(joinReasons(input)).toBe(expected);
  });
});
