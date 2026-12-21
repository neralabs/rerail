import { describe, expect, it } from "vitest";
import {
  migrateRerailSource,
  PORTED_ENGINE_VERSION,
  rerailIncludes,
  rerailPolicyId,
  rerailSignatures,
  rerailSourceWithFixturePaths,
  rerailTokens,
} from "../../../../src/engine/catalog/migration/rerail-source-migration.js";

/** A 0.2-era policy: comments, a scope, a clause, a test reading a fixture beside it and one written inline. */
const RULE = [
  '.policy "syn-no-legacy-import" revision 1 // the rule',
  '.description "Import the client, not the legacy module."',
  ".language typescript",
  ".mode steer",
  '.scope include "app/src/**/*.ts"',
  '.scope exclude "app/src/**/*.test.ts"',
  "// A call of the legacy module's default export.",
  '.violation LegacyImport(at: node, m: symbol) "`{m}` is legacy: import the client."',
  'LegacyImport(n, m) :- kind(n, "import_statement"), field(n, "source", s), text(s, m), match(".*legacy.*", m).',
  "",
  ".test caught exactly",
  '    .fixture "app/src/a.ts" from "../cases/caught/a.ts"',
  '    .expect LegacyImport at "app/src/a.ts":1',
  ".end",
  "",
  ".test inline",
  '    .fixture "app/src/b.ts" ```',
  '        .policy "not-a-policy" revision 1',
  '        .engine "0.1.0"',
  "        .guests off",
  '        const x = text(sp, "y");',
  "    ```",
  ".end",
  "",
].join("\n");

/** The line a text appended to {@link RULE} starts on. */
const NEXT = RULE.split("\n").length;

const stamped = (rule: string): string => rule.replace(/^(\.policy [^\n]*\n)/u, `$1.engine "${PORTED_ENGINE_VERSION}"\n`);

describe("migrateRerailSource", () => {
  it("adds .engine below .policy and changes no other byte, fixtures and comments included", () => {
    const port = migrateRerailSource(RULE);
    expect(port.source).toBe(stamped(RULE));
    expect(port.changes).toEqual([{ line: 1, code: "RR408", description: expect.stringContaining(`.engine "${PORTED_ENGINE_VERSION}"`) }]);
    expect(port.gaps).toEqual([]);
    expect(port.differences).toEqual([]);
  });

  it.each([
    ["CRLF line endings", RULE.replaceAll("\n", "\r\n"), (out: string) => out.startsWith(`.policy "syn-no-legacy-import" revision 1 // the rule\r\n.engine "${PORTED_ENGINE_VERSION}"\r\n.description`)],
    ["CR line endings", RULE.replaceAll("\n", "\r").replace(" // the rule", ""), (out: string) => out.startsWith(`.policy "syn-no-legacy-import" revision 1\r.engine "${PORTED_ENGINE_VERSION}"\r.description`)],
    ["a .policy on the last line, with no line end", '.policy "x" revision 1', (out: string) => out === `.policy "x" revision 1\n.engine "${PORTED_ENGINE_VERSION}"`],
    ["a .policy on the last line of a CRLF file", '// c\r\n.policy "x" revision 1', (out: string) => out === `// c\r\n.policy "x" revision 1\r\n.engine "${PORTED_ENGINE_VERSION}"`],
  ])("keeps the file's line endings: %s", (_, text, holds) => {
    expect(holds(migrateRerailSource(text).source)).toBe(true);
  });

  it.each([
    ['.engine "0.2.7"', `.engine "${PORTED_ENGINE_VERSION}"`, "RR407"],
    ['.engine "0.1.0"', `.engine "${PORTED_ENGINE_VERSION}"`, "RR407"],
    ['.engine "0.3.0"', '.engine "0.3.0"', undefined],
    ['.engine "0.3.3"', '.engine "0.3.3"', undefined],
  ])("an existing %s becomes %s", (engine, after, code) => {
    const rule = RULE.replace("\n.description", `\n${engine}\n.description`);
    const port = migrateRerailSource(rule);
    expect(port.source).toBe(rule.replace(engine, after));
    expect(port.changes.map(change => change.code)).toEqual(code === undefined ? [] : [code]);
  });

  it("stamps no library, and no policy when asked not to", () => {
    const library = ".decl helper(n: node)\nhelper(n) :- kind(n, \"identifier\").\n";
    expect(migrateRerailSource(library).source).toBe(library);
    expect(migrateRerailSource(RULE, { stampEngine: false }).source).toBe(RULE);
  });

  it.each([
    [".guests off", ""],
    [".scope embedded false", ""],
    [".guests on", ".embedded on\n"],
    [".scope embedded true", ".embedded on\n"],
  ])("ports the retired %s", (directive, replacement) => {
    const rule = RULE.replace(".mode steer\n", `.mode steer\n${directive}\n`);
    const port = migrateRerailSource(rule, { stampEngine: false });
    expect(port.source).toBe(rule.replace(`${directive}\n`, replacement));
    expect(port.changes).toEqual([{ line: 5, code: "RR402", description: expect.stringContaining(directive) }]);
  });

  it("keeps a comment on the line of a removed .guests off", () => {
    const rule = RULE.replace(".mode steer\n", ".mode steer\n.guests off // host only\n");
    expect(migrateRerailSource(rule, { stampEngine: false }).source).toBe(rule.replace(".guests off // host only", " // host only"));
  });

  it("ports the readers of a line, a match and a token to their typed relations", () => {
    const signatures = rerailSignatures([
      ".decl source(d: doc, sp: line)",
      ".decl op_token(n: node, t: token)",
      ".decl kind(n: node, k: symbol)",
    ].join("\n"));
    const clauses = [
      'Whole(sp) :- source(_, sp), text(sp, s), contains("TODO", s).',
      'Hit(m) :- source(_, sp), match_all("TODO", sp, m), text(m, s), line(m, k), k > 1.',
      'Group(g) :- source(_, sp), match_group("(?P<x>a)", sp, _, "x", g), col(g, c), c > 0.',
      'Op(t) :- op_token(n, t), text(t, o), end_line(t, e), line(n, e), o = "==".',
      'Node(m) :- kind(n, "string"), match_all("a", n, m).',
      'Tape(l) :- tape_line(_, 1, l), text(l, s), s = "".',
    ];
    const rule = `${RULE}${clauses.join("\n")}\n`;
    const port = migrateRerailSource(rule, { stampEngine: false, signatures });
    expect(port.gaps).toEqual([]);
    expect(port.source).toBe(`${RULE}${[
      'Whole(sp) :- source(_, sp), line_text(sp, s), contains("TODO", s).',
      'Hit(m) :- source(_, sp), line_regex_match("TODO", sp, m), match_text(m, s), match_line_number(m, k), k > 1.',
      'Group(g) :- source(_, sp), line_regex_group("(?P<x>a)", sp, _, "x", g), match_start_column(g, c), c > 0.',
      'Op(t) :- op_token(n, t), token_text(t, o), token_end_line_number(t, e), line(n, e), o = "==".',
      'Node(m) :- kind(n, "string"), node_regex_match("a", n, m).',
      'Tape(l) :- src_line(_, 1, l), line_text(l, s), s = "".',
    ].join("\n")}\n`);
  });

  it("leaves a reader whose subject has no type, or two, and a relation the file or its includes declare", () => {
    const signatures = rerailSignatures(".decl source(d: doc, sp: line)\n.decl kind(n: node, k: symbol)");
    const rule = `${RULE}${[
      "Unknown(x) :- helper(x), text(x, s).",
      'Both(x) :- source(_, x), kind(x, "a"), text(x, s).',
      ".decl tape_line(d: number, k: number, s: symbol)",
      "Own(d) :- tape_line(d, 1, s).",
    ].join("\n")}\n`;
    const port = migrateRerailSource(rule, { stampEngine: false, signatures, declaredElsewhere: new Set(["helper"]) });
    expect(port.source).toBe(rule);
    expect(port.changes).toEqual([]);
  });

  it.each([
    ["guest(g, d, at, gr)", "RR401", "parsed(at, grammar, root)"],
    ["doc_role(d, r)", "RR401", "doc_grammar(d, g)"],
    ["doc_root(d, r)", "RR401", "kind(r, \\\"program\\\")"],
    ["embed(d, at, \"sql\", r)", "RR401", ".embedded on"],
    ["embed_value(d, at, \"sql\", r, t)", "RR401", ".embedded on"],
    ["src_line_lf(d, 1, l)", "RR403", "src_line(d, k, l)"],
    ["split_line(d, 1, t)", "RR403", "py_line(d, k, s)"],
    ["lf_line(d, 1, t)", "RR403", "split it with a regex"],
  ])("leaves a file reading %s as it is, with why and what 0.3 has instead", (atom, code, hint) => {
    const rule = `${RULE.replace(".mode steer\n", ".mode steer\n.guests off\n")}V(c) :- kind(c, "program"), docof(c, d), ${atom}.\n`;
    const port = migrateRerailSource(rule);
    expect(port.source).toBe(rule);
    expect(port.changes).toEqual([]);
    expect(port.gaps).toEqual([{ line: NEXT + 1, code, reason: expect.stringContaining(hint.replaceAll("\\\"", "\"")) }]);
  });

  it("leaves known semantic changes unstamped and reports the exact reasons", () => {
    const rule = `${RULE}${[
      ".decl local_def(x: symbol)",
      'local_def(x) :- kind(n, "function_declaration"), field(n, "name", m), text(m, x).',
      ".decl seen(d: number, x: symbol)",
      "seen(d, x) :- doc(d, _, _), local_def(x).",
      "Tied(d, x) :- doc(d, p, _), local_def(p).",
      "Lines(c, k) :- kind(c, \"program\"), docof(c, d), k = count : { src_line(d, _, _) }.",
      "Last(c) :- kind(c, \"program\"), docof(c, d), src_line(d, 3, _).",
    ].join("\n")}\n`;
    const port = migrateRerailSource(rule);
    expect(port.source).toBe(rule);
    expect(port.gaps).toEqual(port.differences);
    expect(port.differences).toEqual([
      { line: NEXT + 3, code: "per-document", reason: expect.stringContaining("`seen` binds a document and reads `local_def`") },
      { line: NEXT + 5, code: "lines", reason: expect.stringContaining("one more line, empty") },
      { line: NEXT + 6, code: "lines", reason: expect.stringContaining("one more line, empty") },
    ]);
  });

  it.each([
    [
      "core node document fact",
      [
        ".decl defs(x: symbol)",
        'defs(x) :- kind(n, "function_declaration"), field(n, "name", m), text(m, x).',
        ".decl seen(d: number, x: symbol)",
        'seen(d, x) :- node(d, root, "program", _, _), defs(x).',
        '.violation V(at: node) "Sees foo"',
        'V(n) :- kind(n, "program"), docof(n, d), seen(d, "foo").',
      ],
    ],
    [
      "declared place-bearing derived relation",
      [
        ".decl defs(x: symbol)",
        'defs(x) :- kind(n, "function_declaration"), field(n, "name", m), text(m, x).',
        ".decl prog(n: node, d: number)",
        'prog(n, d) :- kind(n, "program"), docof(n, d).',
        ".decl seen(d: number, x: symbol)",
        "seen(d, x) :- prog(r, d), defs(x).",
      ],
    ],
    [
      "declared doc-bearing derived relation",
      [
        ".decl defs(x: symbol)",
        'defs(x) :- kind(n, "function_declaration"), field(n, "name", m), text(m, x).',
        ".decl target_doc(d: doc)",
        "target_doc(d) :- doc(d, _, _).",
        ".decl seen(d: number, x: symbol)",
        "seen(d, x) :- target_doc(d), defs(x).",
      ],
    ],
  ])("detects per-document keying when document binding flows through %s", (_, body) => {
    const source = `${RULE}${body.join("\n")}\n`;
    const port = migrateRerailSource(source);
    expect(port.source).toBe(source);
    expect(port.changes).toEqual([]);
    expect(port.gaps).toEqual(port.differences);
    expect(port.differences).toEqual([
      expect.objectContaining({
        code: "per-document",
        reason: expect.stringContaining("`seen` binds a document and reads `defs`"),
      }),
    ]);
  });

  it.each([
    [
      "place-bearing violation reading an unkeyed placeless relation",
      [
        ".decl defs(x: symbol)",
        'defs(x) :- kind(n, "function_declaration"), field(n, "name", m), text(m, x).',
        '.violation V(at: node, d: number) "Sees foo {d}"',
        'V(n, d) :- kind(n, "program"), docof(n, d), defs("foo").',
      ],
    ],
    [
      "place-bearing derived relation reading an unkeyed placeless relation",
      [
        ".decl defs(x: symbol)",
        'defs(x) :- kind(n, "function_declaration"), field(n, "name", m), text(m, x).',
        ".decl seen(n: node, x: symbol)",
        'seen(n, x) :- kind(n, "program"), docof(n, d), defs(x).',
      ],
    ],
    [
      "placeless relation reading a constant fact table beside a document binder",
      [
        ".decl wanted(x: symbol)",
        'wanted("foo").',
        ".decl seen(d: number, x: symbol)",
        'seen(d, x) :- node(d, root, "program", _, _), wanted(x).',
      ],
    ],
  ])("does not flag unkeyed placeless reads for %s", (_, body) => {
    const source = `${RULE}${body.join("\n")}\n`;
    const port = migrateRerailSource(source);
    expect(port.gaps).toEqual([]);
    expect(port.differences).toEqual([]);
    expect(port.source).toBe(stamped(source));
  });

  it.each([
    ['#include "vue/vue-01.rerail"', "implicit Vue view-grammar specialization"],
    ['V(n) :- annotation(n), kind(n, "call").', "Python string annotations"],
  ])("leaves legacy implicit contexts unstamped: %s", (construct, reason) => {
    const source = `${RULE}${construct}\n`;
    const port = migrateRerailSource(source);
    expect(port.source).toBe(source);
    expect(port.changes).toEqual([]);
    expect(port.gaps).toEqual([expect.objectContaining({ code: "context", reason: expect.stringContaining(reason) })]);
    expect(port.differences).toEqual(port.gaps);
  });

  it("does not reinterpret a rule already targeting the new line semantics", () => {
    const rule = `${stamped(RULE)}V(c) :- kind(c, "program"), docof(c, d), src_line(d, 3, _).\n`;
    const port = migrateRerailSource(rule);
    expect(port.source).toBe(rule);
    expect(port.gaps).toEqual([]);
    expect(port.differences).toEqual([]);
  });

  it("uses included relation types without rewriting their names", () => {
    const rule = `${RULE}Hit(l) :- custom_lines(_, l), text(l, s), contains("TODO", s).\n`;
    const port = migrateRerailSource(rule, {
      stampEngine: false,
      declaredElsewhere: new Set(["custom_lines"]),
      signatures: new Map([["custom_lines", ["doc", "line"]], ["contains", ["symbol", "symbol"]]]),
    });
    expect(port.source).toBe(rule.replace("text(l, s)", "line_text(l, s)"));
    expect(port.differences).toEqual([]);
  });

  it("does not port a file it cannot read", () => {
    const rule = `${RULE}.guests off\nV(c) :- text(c, "unterminated).\n`;
    const port = migrateRerailSource(rule);
    expect(port.source).toBe(rule);
    expect(port.gaps).toEqual([{ line: NEXT + 1, code: "syntax", reason: expect.stringContaining("does not read as .rerail") }]);
  });

  it("is idempotent and keeps every fixture and comment, over generated files", () => {
    const fragments = [
      '.policy "gen" revision 1', '.policy "gen" revision 1 // c', '.engine "0.2.1"', '.engine "0.3.0"', ".guests off", ".guests on",
      ".scope embedded false", '.description "d"', "// .engine \"0.1.0\" in a comment", "/* .guests off */",
      'V(c) :- source(_, c), text(c, s).', 'V(c) :- kind(c, "x"), docof(c, d), src_line(d, 1, _).', ".decl seen(d: number, x: symbol)",
      ".test t\n    .fixture \"a.ts\" ```\n        .guests off\n        .policy \"in-fixture\"\n    ```\n.end", "", "nest_fn(\"a\"). nest_fn(\"b\").",
    ];
    let seed = 20261218;
    const next = (): number => {
      seed = (seed * 1103515245 + 12345) % 2147483648;
      return seed;
    };
    for (let round = 0; round < 400; round += 1) {
      const lines = Array.from({ length: 1 + (next() % 9) }, () => fragments[next() % fragments.length]!);
      const text = lines.join(next() % 3 === 0 ? "\r\n" : "\n") + (next() % 2 === 0 ? "\n" : "");
      const once = migrateRerailSource(text).source;
      expect(migrateRerailSource(once).source).toBe(once);
      const opaque = (source: string): string[] => rerailTokens(source).filter(token => token.kind === "tick").map(token => token.text);
      expect(opaque(once)).toEqual(opaque(text));
      expect(once.match(/\/\/[^\r\n]*|\/\*[\s\S]*?\*\//gu) ?? []).toEqual(text.match(/\/\/[^\r\n]*|\/\*[\s\S]*?\*\//gu) ?? []);
    }
  });
});

describe("what a .rerail file states", () => {
  it("rebases only external fixture literals for scratch validation", () => {
    const source = `${RULE}/* .fixture "fake.ts" from "not-read.ts" */\n`;
    const paths: string[] = [];
    const scratch = rerailSourceWithFixturePaths(source, path => {
      paths.push(path);
      return "/original/" + path;
    });
    expect(paths).toEqual(["../cases/caught/a.ts"]);
    expect(scratch).toBe(source.replace('from "../cases/caught/a.ts"', 'from "/original/../cases/caught/a.ts"'));
    expect(rerailPolicyId(scratch)).toBe("syn-no-legacy-import");
  });

  it("reads .rerail escapes without imposing JSON string syntax", () => {
    const source = String.raw`#include "lib/\u{61}.rerail"
.policy "local:\u{1F600}" revision 1
`;
    expect(rerailIncludes(source)).toEqual(["lib/a.rerail"]);
    expect(rerailPolicyId(source)).toBe("local:😀");
    expect(rerailPolicyId(String.raw`.policy "local:\d" revision 1`)).toBe(String.raw`local:\d`);
  });

  it("reads the policy id, includes and declarations, not text in fixtures", () => {
    const rule = `#include "lib/helpers.rerail"\n${RULE}.decl seen(d: number, x: symbol)\n`;
    expect(rerailPolicyId(rule)).toBe("syn-no-legacy-import");
    expect(rerailPolicyId(".decl x(n: node)\n")).toBeUndefined();
    expect(rerailIncludes(rule)).toEqual(["lib/helpers.rerail"]);
    expect([...rerailSignatures(rule)]).toEqual([["seen", ["number", "symbol"]]]);
  });
});
