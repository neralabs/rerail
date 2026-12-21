/** Predefined 0.2.7-supported controls, not a filter over whichever unrestricted rules survive a scan. */
import type { DrawnRule } from "./rule-documents.js";
import type { RepositoryWorld } from "./worlds.js";

export interface CompatibilityControl {
  readonly world: RepositoryWorld;
  readonly format: "rerail" | "json";
  readonly file: string;
  /** No restrictive manifest: the effective core range admits both 0.2.7 and the target. */
  readonly coreRange: "*";
  readonly expected: readonly { readonly ruleId: string; readonly code: string; readonly path: string; readonly line: number }[];
  readonly passing: readonly string[];
}

/** Four known forms selected up front: TS/JS debugger nodes, Python call nodes, and legacy JSON file-content regex. */
export function compatibleControl(seed: number): CompatibilityControl {
  const variant = seed % 4;
  const language = variant === 0 ? "typescript" : variant === 1 ? "javascript" : "python";
  const format = variant === 3 ? "json" : "rerail";
  const extension = language === "typescript" ? "ts" : language === "javascript" ? "js" : "py";
  const id = `local:compat-${seed}`;
  const caught = language === "python" ? "print(1)\n" : "debugger;\n";
  const passes = language === "python" ? "value = 1\n" : "const value = 1;\n";
  const include = format === "json" ? ["**/*"] : [`src/**/*.${extension}`];
  const text = format === "json" ? JSON.stringify({
    format: "rerail.policy/v1", id, revision: 1, mode: "steer",
    clauses: [{ id: `${id}:print`, violation: { anchor: "witness.span", code: "CONTROL", message: "Synthetic print control" },
      forbid: { regex: { pattern: "\\bprint\\(", source: "file.content" } } }],
  }, null, 2) + "\n" : [
    `.policy "${id}" revision 1`, '.description "Synthetic compatibility control."', `.language ${language}`, ".mode steer",
    `.scope include "src/**/*.${extension}"`, '.violation Control(at: node) code "CONTROL" "Synthetic control"',
    `Control(n) :- kind(n, "${language === "python" ? "call" : "debugger_statement"}").`, "",
  ].join("\n");
  const rule: DrawnRule = { id, language, mode: "steer", include, exclude: [], violation: "CONTROL", caught, passes, text, cases: {} };
  const file = `.rerail/rules/compat-${seed}.${format === "json" ? "json" : "rerail"}`;
  const positive = `src/caught.${extension}`;
  const negative = `src/passes.${extension}`;
  return {
    world: { seed, tree: { [file]: text, [positive]: caught, [negative]: passes }, packsEntries: undefined,
      packsBreak: undefined, manifest: undefined, packs: [], ownRules: [rule], ruleIds: [id] },
    format, file, coreRange: "*", expected: [{ ruleId: id, code: "CONTROL", path: positive, line: 1 }], passing: [negative],
  };
}
