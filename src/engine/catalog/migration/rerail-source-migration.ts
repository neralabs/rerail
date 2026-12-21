/**
 * Porting a `.rerail` file written for Rerail 0.2.x to the 0.3 language (Decisions 0797 §3, 0798).
 *
 * The rewrite is text-level and exact: the file is read with the rule language's own lexer rules (comments, strings,
 * backtick literals and fixtures are opaque), and only the spans of the constructs ported change. Every other byte,
 * line endings, comments and fixture text included, stays as it is, so the diff a team reviews is the port alone.
 *
 * What it ports, each a construct the 0.3 engine refuses with no meaning lost:
 * - `.guests on` and `.scope embedded true` become `.embedded on`; `.guests off` and `.scope embedded false` go, as 0.3
 *   reads another language's code only under `.embedded on` (decision 0523).
 * - `tape_line(d, k, l)` becomes `src_line(d, k, l)`, which 0.3 numbers as 0.2's `tape_line` did.
 * - The readers of any place (`text`, `line`, `end_line`, `col`, `match_all`, `match_group`) become 0.3's typed reader of
 *   their subject's type, where the column it comes from fixes it as a line, a token or a match (or a node, for the
 *   regex relations): `text(l, s)` of a `source` line is `line_text(l, s)` (decision 0724).
 * - A policy file gains `.engine "0.3.0"` below `.policy` (an older `.engine` is raised to it): the engine it is
 *   written for, which a 0.2 engine ignores and an older 0.3 one checks.
 *
 * What it cannot port is a gap, with the reason and the 0.3 replacement: the 0.2 guest-document model (`guest`,
 * `doc_role`, `doc_root`, `embed`, `embed_value`) and line splits 0.3 has no relation for (`src_line_lf`, `split_line`,
 * `lf_line`). What still loads on 0.3 but may find other things is a difference, named per relation: the lines
 * `src_line` lists, and a placeless relation read per document (decision 0729).
 */

import { gte, valid } from "semver";

/** The `.engine` a ported policy declares: the first engine with the language it is now written in (Decision 0798). */
export const PORTED_ENGINE_VERSION = "0.3.0";

/** A change the port made, at the line it starts on (from 1) in the file as it was. */
export interface RerailSourceChange {
  readonly line: number;
  readonly code: string;
  readonly description: string;
}

/** A construct the port leaves, with why: it needs a manual port (`gap`) or reads differently (`difference`). */
export interface RerailSourceGap {
  readonly line: number;
  readonly code: string;
  readonly reason: string;
}

export interface RerailSourceMigration {
  /** The ported text; the input itself when nothing changed. */
  readonly source: string;
  readonly changes: readonly RerailSourceChange[];
  /** Constructs with no safe automatic port: a file with any is not ported (`source` is the input). */
  readonly gaps: readonly RerailSourceGap[];
  /** Constructs 0.3 loads that may give other findings than 0.2.x did. Also gaps for files targeting the old language. */
  readonly differences: readonly RerailSourceGap[];
}

export interface RerailSourceOptions {
  /** Relations the files this one includes declare: never taken for the engine's own. */
  readonly declaredElsewhere?: ReadonlySet<string>;
  /**
   * The column types, as the running Rerail declares them, of the relations the file reads from Rerail's core and the
   * libraries it includes: how the port tells a line, a token or a match from a node.
   */
  readonly signatures?: ReadonlyMap<string, readonly string[]>;
  /** Whether a policy file gains `.engine` (default true). */
  readonly stampEngine?: boolean;
}

type TokenKind = "id" | "str" | "tick" | "num" | "hash" | "p" | "bad";

interface Token {
  readonly kind: TokenKind;
  readonly text: string;
  readonly start: number;
  readonly end: number;
}

/** The rule language's punctuation, two-character first (`rr_syntax::syntax::PUNCT`). */
const PUNCT_TWO = new Set([":-", "=>", "!=", "<=", ">=", "<:", "->"]);
const PUNCT_ONE = new Set(["(", ")", ",", ".", ";", ":", "=", "<", ">", "!", "{", "}", "|", "@", "*", "[", "]", "-", "+", "/", "%", "~", "^", "&"]);

const isSpace = (c: string): boolean => c === " " || c === "\t" || c === "\n" || c === "\r" || c === "\f" || c === "\v";
const isDigit = (c: string): boolean => c >= "0" && c <= "9";
const isIdentStart = (c: string): boolean => (c >= "a" && c <= "z") || (c >= "A" && c <= "Z") || c === "_";
const isIdent = (c: string): boolean => isIdentStart(c) || isDigit(c);

/**
 * The tokens of `src` as the engine's lexer reads them (`rr_syntax::syntax::lex`), comments left out. Positions are
 * string indices. An unterminated string, literal or comment ends the tokens with one `bad`.
 */
export function rerailTokens(src: string): Token[] {
  const out: Token[] = [];
  let pos = 0;
  while (pos < src.length) {
    while (pos < src.length && isSpace(src[pos]!)) pos += 1;
    if (pos >= src.length) break;
    const start = pos;
    const c = src[pos]!;
    const d = src[pos + 1] ?? "";
    if (c === "/" && d === "/") {
      const end = src.indexOf("\n", pos);
      pos = end === -1 ? src.length : end;
      continue;
    }
    if (c === "/" && d === "*") {
      const end = src.indexOf("*/", pos + 2);
      if (end === -1) {
        out.push({ kind: "bad", text: src.slice(start), start, end: src.length });
        break;
      }
      pos = end + 2;
      continue;
    }
    if (c === '"') {
      let end = pos + 1;
      while (end < src.length && src[end] !== '"') end += src[end] === "\\" ? 2 : 1;
      if (end >= src.length) {
        out.push({ kind: "bad", text: src.slice(start), start, end: src.length });
        break;
      }
      out.push({ kind: "str", text: src.slice(start, end + 1), start, end: end + 1 });
      pos = end + 1;
      continue;
    }
    if (c === "`") {
      let n = 0;
      while (src[pos + n] === "`") n += 1;
      const fence = "`".repeat(n);
      const close = src.indexOf(fence, pos + n);
      if (close === -1) {
        if (n === 2) {
          out.push({ kind: "tick", text: "``", start, end: pos + 2 });
          pos += 2;
          continue;
        }
        out.push({ kind: "bad", text: src.slice(start), start, end: src.length });
        break;
      }
      out.push({ kind: "tick", text: src.slice(start, close + n), start, end: close + n });
      pos = close + n;
      continue;
    }
    if (isDigit(c)) {
      let end = pos;
      while (end < src.length && isDigit(src[end]!)) end += 1;
      if (src[end] === "." && isDigit(src[end + 1] ?? "")) {
        end += 1;
        while (end < src.length && isDigit(src[end]!)) end += 1;
      }
      out.push({ kind: "num", text: src.slice(start, end), start, end });
      pos = end;
      continue;
    }
    if (c === "#") {
      let end = pos + 1;
      while (end < src.length && isIdent(src[end]!)) end += 1;
      out.push({ kind: "hash", text: src.slice(start, end), start, end });
      pos = end;
      continue;
    }
    if (PUNCT_TWO.has(c + d)) {
      out.push({ kind: "p", text: c + d, start, end: pos + 2 });
      pos += 2;
      continue;
    }
    if (PUNCT_ONE.has(c)) {
      out.push({ kind: "p", text: c, start, end: pos + 1 });
      pos += 1;
      continue;
    }
    if (isIdentStart(c)) {
      let end = pos;
      while (end < src.length && isIdent(src[end]!)) end += 1;
      out.push({ kind: "id", text: src.slice(start, end), start, end });
      pos = end;
      continue;
    }
    const width = (src.codePointAt(pos) ?? 0) > 0xffff ? 2 : 1;
    out.push({ kind: "bad", text: src.slice(start, pos + width), start, end: pos + width });
    pos += width;
  }
  return out;
}

/** A directive (`.word …`) of the file: its word, its tokens, and whether it is inside a `.test` or `.fixtures` block. */
interface Directive {
  readonly key: string;
  readonly first: number;
  readonly last: number;
  readonly inTest: boolean;
}

/** A clause: its tokens, the index of its `:-` (or -1 for a fact), and the index where its edits (`=>`) begin, or `last + 1`. */
interface Clause {
  readonly first: number;
  readonly last: number;
  readonly neck: number;
  readonly edits: number;
}

/** An atom of a clause: its relation's token, its arguments' token ranges, and whether it is under `!` or an aggregate. */
interface Atom {
  readonly name: Token;
  readonly nameIndex: number;
  readonly close: number;
  readonly args: readonly (readonly [number, number])[];
  readonly negated: boolean;
  readonly nested: boolean;
  readonly inBody: boolean;
}

/** The words that continue a `.violation` on the lines after its first. */
const VIOLATION_TAIL: Record<string, true> = { code: true, fix: true, suppress: true, code_in: true, tag: true, cross_file: true, options: true, over: true };

const STRING_ESCAPES: Record<string, string> = { '"': '"', "\\": "\\", n: "\n", r: "\r", t: "\t" };

/** Decode the rule language's strings: JSON escapes plus `\\u{…}`, with unknown regex escapes kept as written. */
function rerailString(token: Token): string {
  return token.text.slice(1, -1).replace(/\\(u\{[0-9a-f]+\}|u[0-9a-f]{4}|["\\nrt])/giu, (written: string, escape: string) => {
    if (escape[0] === "u") {
      const hex = escape[1] === "{" ? escape.slice(2, -1) : escape.slice(1);
      const point = Number.parseInt(hex, 16);
      return point <= 0x10ffff ? String.fromCodePoint(point) : written;
    }
    return STRING_ESCAPES[escape] ?? written;
  });
}

class RerailFile {
  readonly tokens: Token[];
  readonly directives: Directive[] = [];
  readonly clauses: Clause[] = [];
  readonly includes: { readonly path: string; readonly token: Token }[] = [];
  private readonly lineStarts: number[] = [0];

  constructor(readonly src: string) {
    for (let i = 0; i < src.length; i += 1) {
      if (src[i] === "\r" && src[i + 1] === "\n") {
        this.lineStarts.push(i + 2);
        i += 1;
      } else if (src[i] === "\r" || src[i] === "\n") this.lineStarts.push(i + 1);
    }
    this.tokens = rerailTokens(src);
    this.read();
  }

  /** The line (from 1) of string index `at`. */
  lineOf(at: number): number {
    let low = 0;
    let high = this.lineStarts.length - 1;
    while (low < high) {
      const mid = (low + high + 1) >> 1;
      if (this.lineStarts[mid]! <= at) low = mid;
      else high = mid - 1;
    }
    return low + 1;
  }

  /** Whether only spaces stand before token `i` on its line. */
  private lineStart(i: number): boolean {
    const at = this.tokens[i]!.start;
    for (let k = at - 1; k >= 0 && this.src[k] !== "\n" && this.src[k] !== "\r"; k -= 1) if (!isSpace(this.src[k]!)) return false;
    return true;
  }

  private isDirectiveStart(i: number): boolean {
    const t = this.tokens[i];
    return t !== undefined && t.kind === "p" && t.text === "." && this.tokens[i + 1]?.kind === "id" && this.lineStart(i);
  }

  /** The index after the bracket group opened at `i`, or the end. */
  private skipGroup(i: number): number {
    const open = this.tokens[i]!.text;
    const close = open === "(" ? ")" : open === "{" ? "}" : "]";
    let depth = 0;
    for (let k = i; k < this.tokens.length; k += 1) {
      const t = this.tokens[k]!;
      if (t.kind !== "p") continue;
      if (t.text === open) depth += 1;
      else if (t.text === close) {
        depth -= 1;
        if (depth === 0) return k + 1;
      }
    }
    return this.tokens.length;
  }

  /** The index after the tokens left on the line of token `from` (bracket groups whole). */
  private restOfLine(from: number, line: number): number {
    let k = from;
    while (k < this.tokens.length && this.lineOf(this.tokens[k]!.start) === line) {
      const t = this.tokens[k]!;
      k = t.kind === "p" && (t.text === "(" || t.text === "{" || t.text === "[") ? this.skipGroup(k) : k + 1;
    }
    return k;
  }

  /** The index after the directive starting at `i` (its `.`), as the engine's parser reads its extent. */
  private directiveEnd(i: number, key: string): number {
    const line = this.lineOf(this.tokens[i]!.start);
    if (key === "test" || key === "fixtures" || key === "end") return this.restOfLine(i, line);
    if (key === "violation") {
      let k = this.restOfLine(i, line);
      while (k < this.tokens.length && !this.isDirectiveStart(k) && this.lineStart(k)) {
        const t = this.tokens[k]!;
        const tail = t.kind === "str" || (t.kind === "id" && VIOLATION_TAIL[t.text] === true && this.tokens[k + 1]?.text !== "(" && this.tokens[k + 1]?.text !== ":-");
        if (!tail) break;
        k = this.restOfLine(k, this.lineOf(t.start));
      }
      return k;
    }
    // A setting's text runs to the end of its line, and on to the next while a line ends in `,`.
    let k = this.restOfLine(i, line);
    while (k < this.tokens.length && this.tokens[k - 1]?.text === "," && this.tokens[k - 1]?.kind === "p" && !this.isDirectiveStart(k)) {
      k = this.restOfLine(k, this.lineOf(this.tokens[k]!.start));
    }
    return k;
  }

  private read(): void {
    let inTest = false;
    let i = 0;
    while (i < this.tokens.length) {
      const t = this.tokens[i]!;
      if (t.kind === "hash") {
        const path = this.tokens[i + 1];
        if (t.text === "#include" && path?.kind === "str") this.includes.push({ path: rerailString(path), token: path });
        i += path?.kind === "str" ? 2 : 1;
        continue;
      }
      if (this.isDirectiveStart(i)) {
        const key = this.tokens[i + 1]!.text;
        const end = this.directiveEnd(i, key);
        if (key === "test" || key === "fixtures") inTest = true;
        this.directives.push({ key, first: i, last: end - 1, inTest });
        if (key === "end") inTest = false;
        i = end;
        continue;
      }
      // A clause, to the `.` that ends it.
      let k = i;
      let neck = -1;
      let edits = -1;
      while (k < this.tokens.length) {
        const u = this.tokens[k]!;
        if (u.kind === "p" && u.text === ":-" && neck === -1) neck = k;
        if (u.kind === "p" && u.text === "=>" && edits === -1) edits = k;
        if (u.kind === "p" && (u.text === "(" || u.text === "{" || u.text === "[")) {
          k = this.skipGroup(k);
          continue;
        }
        if (k > i && this.isDirectiveStart(k)) {
          k -= 1;
          break;
        }
        if (u.kind === "p" && u.text === ".") break;
        k += 1;
      }
      const last = Math.min(k, this.tokens.length - 1);
      this.clauses.push({ first: i, last, neck, edits: edits === -1 ? last + 1 : edits });
      i = last + 1;
    }
  }

  /** The atoms of `clause`: each name followed by `(`, but a functor (`@f(`) and what its edits (`=>`) write. */
  atoms(clause: Clause): Atom[] {
    const out: Atom[] = [];
    const braces: number[] = [];
    for (let k = clause.first; k < clause.edits && k <= clause.last; k += 1) {
      const t = this.tokens[k]!;
      if (t.kind === "p" && t.text === "{") braces.push(this.skipGroup(k) - 1);
      while (braces.length > 0 && k > braces[braces.length - 1]!) braces.pop();
      if (t.kind !== "id" || this.tokens[k + 1]?.text !== "(" || this.tokens[k + 1]?.kind !== "p") continue;
      if (this.tokens[k - 1]?.kind === "p" && this.tokens[k - 1]?.text === "@") continue;
      const close = this.skipGroup(k + 1) - 1;
      const args: [number, number][] = [];
      let from = k + 2;
      for (let a = k + 2; a <= close; a += 1) {
        const u = this.tokens[a]!;
        if (u.kind === "p" && (u.text === "(" || u.text === "{" || u.text === "[")) {
          a = this.skipGroup(a) - 1;
          continue;
        }
        if ((u.kind === "p" && u.text === ",") || a === close) {
          if (a > from) args.push([from, a - 1]);
          from = a + 1;
        }
      }
      out.push({
        name: t,
        nameIndex: k,
        close,
        args,
        negated: this.tokens[k - 1]?.kind === "p" && this.tokens[k - 1]?.text === "!",
        nested: braces.length > 0,
        inBody: clause.neck !== -1 && k > clause.neck,
      });
    }
    return out;
  }

  /** The variable an argument is, or undefined (a constant, a wildcard, an expression). */
  variable(arg: readonly [number, number]): string | undefined {
    if (arg[0] !== arg[1]) return undefined;
    const t = this.tokens[arg[0]]!;
    return t.kind === "id" && t.text !== "_" ? t.text : undefined;
  }

  /** The relations the file declares (`.decl name(…)`), with their columns' types. */
  declarations(): Map<string, string[]> {
    const out = new Map<string, string[]>();
    for (const directive of this.directives) {
      if (directive.key !== "decl") continue;
      const name = this.tokens[directive.first + 2];
      if (name?.kind !== "id" || this.tokens[directive.first + 3]?.text !== "(") continue;
      const close = this.skipGroup(directive.first + 3) - 1;
      const types: string[] = [];
      for (let k = directive.first + 4; k < close; k += 1) {
        if (this.tokens[k]!.text === ":" && this.tokens[k + 1]?.kind === "id") types.push(this.tokens[k + 1]!.text);
      }
      out.set(name.text, types);
    }
    return out;
  }

  /** Relations this file declares as `cross_file`, `staged`, or `.input` (never keyed per file by `DocKey`). */
  nonPerFileDeclarations(): Set<string> {
    const out = new Set<string>();
    for (const directive of this.directives) {
      if (directive.inTest) continue;
      if (directive.key === "input") {
        for (let k = directive.first + 2; k <= directive.last; k += 1) {
          const token = this.tokens[k]!;
          if (token.kind === "id") out.add(token.text);
        }
        continue;
      }
      if (directive.key !== "decl") continue;
      const name = this.tokens[directive.first + 2];
      if (name?.kind !== "id" || this.tokens[directive.first + 3]?.text !== "(") continue;
      const close = this.skipGroup(directive.first + 3) - 1;
      for (let k = close + 1; k <= directive.last; k += 1) {
        const qualifier = this.tokens[k]!.text;
        if (qualifier === "cross_file" || qualifier === "staged") out.add(name.text);
      }
    }
    return out;
  }

  /** Relations stated by at least one bare fact (`name(…).`, no `:-`): `DocKey` never keys fact-bearing relations. */
  factHeads(): Set<string> {
    const out = new Set<string>();
    for (const clause of this.clauses) {
      if (clause.neck !== -1) continue;
      const head = this.tokens[clause.first];
      if (head?.kind === "id" && this.tokens[clause.first + 1]?.text === "(") out.add(head.text);
    }
    return out;
  }

  /** The words of a setting directive after its key, as written. */
  settingWords(directive: Directive): Token[] {
    return this.tokens.slice(directive.first + 2, directive.last + 1);
  }

  /** The string index where line `at`'s line starts, and where its terminator ends (or the end). */
  lineBounds(at: number): { start: number; end: number; lineEnd: number } {
    let start = at;
    while (start > 0 && this.src[start - 1] !== "\n" && this.src[start - 1] !== "\r") start -= 1;
    let lineEnd = at;
    while (lineEnd < this.src.length && this.src[lineEnd] !== "\n" && this.src[lineEnd] !== "\r") lineEnd += 1;
    let end = lineEnd;
    if (this.src[end] === "\r" && this.src[end + 1] === "\n") end += 2;
    else if (end < this.src.length) end += 1;
    return { start, end, lineEnd };
  }

  /** The line terminator the file writes after line `at`: its own, else the file's first, else `\n`. */
  newline(at: number): string {
    const { lineEnd, end } = this.lineBounds(at);
    if (end > lineEnd) return this.src.slice(lineEnd, end);
    const first = this.src.search(/\r\n|\n|\r/u);
    return first === -1 ? "\n" : this.src.startsWith("\r\n", first) ? "\r\n" : this.src[first]!;
  }
}

interface Edit {
  readonly start: number;
  readonly end: number;
  readonly text: string;
}

type PlaceType = "node" | "line" | "token" | "match";

/**
 * Columns whose type 0.3 fixes whatever the relations' declarations say: what `tape_line` (ported to `src_line`) binds,
 * and the matches `match_all` and `match_group` bind (ported to the typed regex relations, which bind matches).
 */
const FIXED_COLUMNS: Record<string, readonly (readonly [number, PlaceType])[]> = {
  tape_line: [[2, "line"]],
  match_all: [[2, "match"]],
  match_group: [[2, "match"], [4, "match"]],
};

/**
 * The 0.2 readers of any place that 0.3 reads of a node alone, each with its subject's column, its arity, and the
 * typed reader 0.3 has by the subject's type (decision 0724 §4).
 */
const TYPED_READERS: Record<string, { readonly subject: number; readonly arity: number; readonly by: Partial<Record<PlaceType, string>> }> = {
  text: { subject: 0, arity: 2, by: { line: "line_text", token: "token_text", match: "match_text" } },
  line: { subject: 0, arity: 2, by: { line: "line_number", token: "token_line_number", match: "match_line_number" } },
  end_line: { subject: 0, arity: 2, by: { line: "line_number", token: "token_end_line_number", match: "match_end_line_number" } },
  col: { subject: 0, arity: 2, by: { token: "token_start_column", match: "match_start_column" } },
  match_all: { subject: 1, arity: 3, by: { node: "node_regex_match", line: "line_regex_match", token: "token_regex_match", match: "match_regex_match" } },
  match_group: { subject: 1, arity: 5, by: { node: "node_regex_group", line: "line_regex_group", token: "token_regex_group", match: "match_regex_group" } },
};

const PLACE_TYPE: Record<string, PlaceType> = { node: "node", line: "line", token: "token", match: "match" };

/** 0.2 relations 0.3 removed with no exact replacement, each with what 0.3 offers. */
const REMOVED: Record<string, { code: string; reason: string }> = Object.fromEntries([
  ["guest", { code: "RR401", reason: "`guest` was removed in Rerail 0.3.0 (decision 0431): read embedded code with `parsed(at, grammar, root)` and `guest_of(n, s)`, or `guest_place(n, s, l, c)` for a string's code" }],
  ["doc_role", { code: "RR401", reason: "`doc_role` was removed in Rerail 0.3.0 (decision 0431): `doc_grammar(d, g)` gives a file's grammar, and embedded code has no document of its own" }],
  ["doc_root", { code: "RR401", reason: "`doc_root` was removed in Rerail 0.3.0 (decision 0431): a document's root is `kind(r, \"program\")` (its grammar's root kind), an embed's `parsed(at, grammar, root)`" }],
  ["embed", { code: "RR401", reason: "`embed` was removed in Rerail 0.3.0 (decision 0431): code embedded in a string is read with `parsed(s, grammar, root)` under `.embedded on`" }],
  ["embed_value", { code: "RR401", reason: "`embed_value` was removed in Rerail 0.3.0 (decision 0431): code embedded in a computed text is read with `parsed(s, grammar, root)` under `.embedded on`" }],
  ["src_line_lf", { code: "RR403", reason: "`src_line_lf` (lines split at \\n alone) was removed in Rerail 0.3.0: `src_line(d, k, l)` splits at the language's own line ends, so a `\\r` alone ends a line there; match `\\n` in `document_source(d, s)`'s `line_text` to keep \\n alone" }],
  ["split_line", { code: "RR403", reason: "`split_line` (Python's str.splitlines()) was removed in Rerail 0.3.0: `py_line(d, k, s)` of `#include \"data-layer/pub-lines.rerail\"` splits as Python does" }],
  ["lf_line", { code: "RR403", reason: "`lf_line` (str.split('\\n')) was removed in Rerail 0.3.0: no 0.3 relation splits at \\n alone; read `document_source(d, s)`'s `line_text` and split it with a regex" }],
] as const);

/** Column types that hold a place or document in 0.2/0.3: a relation with none of them is placeless (`doc_key.rs`). */
const PLACE_OR_DOC_TYPES: Record<string, true> = { node: true, loc: true, span: true, place: true, line: true, token: true, match: true, doc: true };

/**
 * Core relations that bind a document (`doc_key.rs::document_facts`: `front::document_column` plus core place-bearing
 * relations). Used when `options.signatures` does not supply `core.rerail` declarations.
 */
// not checkout-keyed: static core relation names from front::document_column and core.rerail
const CORE_DOCUMENT_BINDERS: ReadonlySet<string> = new Set([
  "doc", "docof", "node", "pkg", "unpackaged", "tape_error", "path_part", "file_name",
  "syntax_error", "cpython_syntax_error", "source", "src_line", "clone_line", "line_count",
  "tape_of", "rr_program", "doc_grammar", "tape_line",
  "kind", "field", "child", "text", "op", "line", "end_line", "col", "list_len",
  "value", "str", "strprefix", "name", "comment", "static_value", "value_type_of", "static_value_type_of",
  "fstring_piece", "fstring_template", "node_text", "op_at", "prev_token", "token",
  "first_token", "last_token", "token_before", "token_after", "end_point",
  "structural_before", "structural_after", "within", "inside", "has", "within_stop",
  "nearest", "precedes", "next_sibling", "precedes_stop", "parsed", "sub_tape",
  "host_node", "guest_of", "guest_place", "spread", "earlier", "def_digest",
  "visit_index", "ast_depth", "def_unit", "dfs_first", "dfs_first_memo",
  "match_all", "match_group",
  "node_line_number", "node_end_line_number", "node_start_column", "node_to_line",
  "node_to_end_line", "line_to_node", "node_to_first_token", "node_to_last_token",
  "node_to_token_before", "node_to_token_after", "node_to_end_position", "match_to_node",
  "document_line", "document_source", "document_line_by_number", "line_number", "line_text",
  "line_document", "token_text", "token_document", "token_line_number", "token_end_line_number",
  "token_start_column", "token_previous", "token_next", "match_text", "match_document",
  "match_line_number", "match_end_line_number", "match_start_column", "place_to_node",
  "place_text", "place_document", "place_line_number", "place_end_line_number",
  "place_start_column", "place_to_first_token", "place_to_last_token", "place_to_token_before",
  "place_to_token_after", "place_to_end_position",
  "node_regex_match", "node_regex_group", "line_regex_match", "line_regex_group",
  "token_regex_match", "token_regex_group", "match_regex_match", "match_regex_group",
]);

interface PlacelessContext {
  readonly localRelations: ReadonlyMap<string, readonly string[]>;
  readonly signatures: ReadonlyMap<string, readonly string[]> | undefined;
  readonly nonPerFile: ReadonlySet<string>;
  readonly facts: ReadonlySet<string>;
}

interface SourcePort {
  readonly changes: RerailSourceChange[];
  readonly gaps: RerailSourceGap[];
  readonly differences: RerailSourceGap[];
  readonly edits: Edit[];
}

interface PolicyDirectives {
  readonly policy: Directive | undefined;
  readonly engine: Directive | undefined;
}

/** Port retired settings while identifying the policy and its existing engine header. */
function portDirectives(file: RerailFile, port: SourcePort): PolicyDirectives {
  const source = file.src;
  let policy: Directive | undefined;
  let engine: Directive | undefined;
  for (const directive of file.directives) {
    if (directive.inTest) continue;
    const words = file.settingWords(directive).map(token => token.text);
    const span = { start: file.tokens[directive.first]!.start, end: file.tokens[directive.last]!.end };
    const line = file.lineOf(span.start);
    if (directive.key === "policy" && policy === undefined) policy = directive;
    if (directive.key === "engine" && engine === undefined) engine = directive;
    const guests = directive.key === "guests" && words.length === 1 ? words[0] : directive.key === "scope" && words.length === 2 && words[0] === "embedded" ? (words[1] === "true" ? "on" : words[1] === "false" ? "off" : undefined) : undefined;
    if (guests === "on") {
      port.edits.push({ ...span, text: ".embedded on" });
      port.changes.push({ line, code: "RR402", description: `\`${source.slice(span.start, span.end)}\` is \`.embedded on\` in Rerail 0.3 (decision 0523)` });
    } else if (guests === "off") {
      const bounds = file.lineBounds(span.start);
      const alone = source.slice(bounds.start, span.start).trim() === "" && source.slice(span.end, bounds.lineEnd).trim() === "";
      port.edits.push(alone ? { start: bounds.start, end: bounds.end, text: "" } : { ...span, text: "" });
      port.changes.push({ line, code: "RR402", description: `\`${source.slice(span.start, span.end)}\` removed: Rerail 0.3 reads another language's code only under \`.embedded on\` (decision 0523)` });
    }
  }
  return { policy, engine };
}

/** Port typed readers and collect the constructs that need deliberate semantic review. */
function portClauses(file: RerailFile, options: RerailSourceOptions, legacySemantics: boolean, port: SourcePort): void {
  const { changes, gaps, differences, edits } = port;
  const declared = file.declarations();
  const localRelations = new Map<string, readonly string[]>(declared);
  for (const name of options.declaredElsewhere ?? []) {
    const types = options.signatures?.get(name);
    if (types !== undefined) localRelations.set(name, types);
  }
  const own = (name: string): boolean => declared.has(name) || options.declaredElsewhere?.has(name) === true;
  const placelessCtx: PlacelessContext = {
    localRelations,
    signatures: options.signatures,
    nonPerFile: file.nonPerFileDeclarations(),
    facts: file.factHeads(),
  };
  if (legacySemantics) {
    for (const include of file.includes) {
      if (include.path !== "vue/vue-01.rerail") continue;
      differences.push({
        line: file.lineOf(include.token.start),
        code: "context",
        reason: "`vue/vue-01.rerail` uses implicit Vue view-grammar specialization: Rerail 0.3 can load the old rule but miss script findings. Port script queries to `vue/component.rerail` with an explicit `.context script of vue roots vscript_root exports …` and `.from script …`; a library rename alone does not preserve the query",
      });
    }
  }

  // Clauses: removed relations, lines read as text, and the differences 0.3 reads.
  for (const clause of file.clauses) {
    const atoms = file.atoms(clause);
    // Each variable's place type, from the columns that fix one; a variable two types claim has none.
    const typed = new Map<string, PlaceType | null>();
    const claim = (variable: string | undefined, type: PlaceType): void => {
      if (variable === undefined) return;
      const before = typed.get(variable);
      typed.set(variable, before === undefined || before === type ? type : null);
    };
    for (const atom of atoms) {
      const name = atom.name.text;
      const columns = declared.get(name) ?? options.signatures?.get(name);
      columns?.forEach((type, index) => {
        if (Object.hasOwn(PLACE_TYPE, type) && atom.args[index] !== undefined) claim(file.variable(atom.args[index]!), PLACE_TYPE[type]!);
      });
      if (!own(name) && Object.hasOwn(FIXED_COLUMNS, name)) for (const [index, type] of FIXED_COLUMNS[name]!) if (atom.args[index] !== undefined) claim(file.variable(atom.args[index]!), type);
    }
    for (const atom of atoms) {
      const name = atom.name.text;
      if (own(name)) continue;
      const line = file.lineOf(atom.name.start);
      const removed = Object.hasOwn(REMOVED, name) ? REMOVED[name] : undefined;
      if (removed !== undefined) {
        gaps.push({ line, code: removed.code, reason: removed.reason });
      } else if (name === "tape_line") {
        edits.push({ start: atom.name.start, end: atom.name.end, text: "src_line" });
        changes.push({ line, code: "RR403", description: "`tape_line` is `src_line` in Rerail 0.3, which numbers lines as `tape_line` did" });
      } else if (Object.hasOwn(TYPED_READERS, name) && atom.args.length === TYPED_READERS[name]!.arity) {
        const reader = TYPED_READERS[name]!;
        const subject = file.variable(atom.args[reader.subject]!);
        const type = subject === undefined ? undefined : typed.get(subject);
        const typedName = type === undefined || type === null ? undefined : reader.by[type];
        if (typedName !== undefined) {
          edits.push({ start: atom.name.start, end: atom.name.end, text: typedName });
          changes.push({ line, code: "RR404", description: `\`${name}\` of the ${type} \`${subject}\` is \`${typedName}\` in Rerail 0.3 (decision 0724)` });
        }
      }
      if (legacySemantics && name === "annotation" && atom.inBody) {
        differences.push({
          line,
          code: "context",
          reason: "`annotation` formerly specialized the clause's node queries into Python string annotations: Rerail 0.3 can load that rule but omit those findings. Port the annotation query to an explicit `.context annotation of python roots ann_tree exports …` and import its results with `.from annotation …`; no safe span-only rewrite chooses the exported query",
        });
      }
      if (legacySemantics && name === "src_line" && atom.inBody) {
        differences.push({
          line,
          code: "lines",
          reason: `\`${name}\`: in Rerail 0.3 a file that ends with a line terminator has one more line, empty, after it (0.2's \`src_line\` did not list it; \`line_count\` still does not count it), so a count of \`src_line\` rows or a read of the last one can differ`,
        });
      }
    }
    if (legacySemantics) placelessReads(file, clause, atoms, placelessCtx).forEach(difference => differences.push(difference));
  }
}

/** Stamp the engine without moving comments, changing line endings or touching a newer header. */
function portEngineHeader(file: RerailFile, { policy, engine }: PolicyDirectives, port: SourcePort): void {
  if (policy === undefined) return;
  if (engine === undefined) {
    const end = file.tokens[policy.last]!.end;
    const bounds = file.lineBounds(end);
    const newline = file.newline(end);
    const insertAt = bounds.end > bounds.lineEnd ? bounds.end : bounds.lineEnd;
    port.edits.push({ start: insertAt, end: insertAt, text: bounds.end > bounds.lineEnd ? `.engine "${PORTED_ENGINE_VERSION}"${newline}` : `${newline}.engine "${PORTED_ENGINE_VERSION}"` });
    port.changes.push({ line: file.lineOf(file.tokens[policy.first]!.start), code: "RR408", description: `\`.engine "${PORTED_ENGINE_VERSION}"\` added below \`.policy\` (decision 0798)` });
  } else {
    const version = file.tokens[engine.first + 2];
    // A 0.0.x, 0.1.x or 0.2.x engine: the language before 0.3.0's.
    if (version?.kind === "str" && /^"0\.[012]\.\d/u.test(version.text)) {
      port.edits.push({ start: version.start, end: version.end, text: `"${PORTED_ENGINE_VERSION}"` });
      port.changes.push({ line: file.lineOf(file.tokens[engine.first]!.start), code: "RR407", description: `\`.engine ${version.text}\` raised to \`"${PORTED_ENGINE_VERSION}"\` (decision 0798)` });
    }
  }
}

/** Apply disjoint source spans from right to left, leaving every other byte untouched. */
function applySourceEdits(source: string, edits: Edit[]): string {
  edits.sort((a, b) => b.start - a.start || b.end - a.end);
  let out = source;
  for (const edit of edits) out = out.slice(0, edit.start) + edit.text + out.slice(edit.end);
  return out;
}

/**
 * `source` ported to Rerail 0.3's `.rerail` language, byte for byte outside the spans it changes, with what it
 * changed, what it cannot port (then `source` is the input) and what may read differently. Running it again on its
 * output changes nothing.
 */
export function migrateRerailSource(source: string, options: RerailSourceOptions = {}): RerailSourceMigration {
  const file = new RerailFile(source);
  const bad = file.tokens.find(token => token.kind === "bad");
  if (bad !== undefined) return { source, changes: [], differences: [], gaps: [{ line: file.lineOf(bad.start), code: "syntax", reason: "the file does not read as .rerail here, so nothing is ported" }] };
  const port: SourcePort = { changes: [], gaps: [], differences: [], edits: [] };
  const directives = portDirectives(file, port);
  const engineToken = directives.engine === undefined ? undefined : file.tokens[directives.engine.first + 2];
  const engineVersion = engineToken?.kind === "str" ? valid(engineToken.text.slice(1, -1)) : null;
  portClauses(file, options, engineVersion === null || !gte(engineVersion, PORTED_ENGINE_VERSION), port);
  if (options.stampEngine !== false) portEngineHeader(file, directives, port);
  const { changes, gaps, differences, edits } = port;

  // Passing examples cannot establish equivalence over every input. Leave a known semantic change unstamped,
  // including for automatic home-rule consumers that only inspect gaps, until the person ports it by hand.
  gaps.push(...differences);
  if (gaps.length > 0) return { source, changes: [], gaps, differences };
  if (edits.length === 0) return { source, changes, gaps, differences };
  return { source: applySourceEdits(source, edits), changes: changes.sort((a, b) => a.line - b.line), gaps, differences };
}

function hasPlaceOrDoc(types: readonly string[] | undefined): boolean {
  return types !== undefined && types.some(type => PLACE_OR_DOC_TYPES[type] === true);
}

function isLocalPlaceless(name: string, ctx: PlacelessContext): boolean {
  const types = ctx.localRelations.get(name);
  return types !== undefined && !hasPlaceOrDoc(types) && !ctx.nonPerFile.has(name) && !ctx.facts.has(name);
}

function bindsDocument(name: string, ctx: PlacelessContext): boolean {
  const local = ctx.localRelations.get(name);
  if (local !== undefined) return hasPlaceOrDoc(local);
  const external = ctx.signatures?.get(name);
  if (external !== undefined) return hasPlaceOrDoc(external);
  return CORE_DOCUMENT_BINDERS.has(name);
}

/**
 * The reads of `clause` Rerail 0.3 keys to one document where 0.2 read every file (decision 0729, `doc_key.rs`'s
 * `within_doc`): a placeless per-file rule that binds a document (through a document fact or a place/`doc`-bearing
 * relation) and positively reads a placeless per-file relation sharing no variable with what binds it.
 */
function placelessReads(file: RerailFile, clause: Clause, atoms: readonly Atom[], ctx: PlacelessContext): RerailSourceGap[] {
  const head = file.tokens[clause.first]?.text;
  if (head === undefined || !isLocalPlaceless(head, ctx)) return [];
  const body = atoms.filter(atom => atom.inBody && !atom.negated && !atom.nested);
  const binders = body.filter(atom => bindsDocument(atom.name.text, ctx));
  if (binders.length === 0) return [];
  const bound = new Set(binders.flatMap(atom => atom.args.map(arg => file.variable(arg)).filter((v): v is string => v !== undefined)));
  if (bound.size === 0) return [];
  const out: RerailSourceGap[] = [];
  for (const atom of body) {
    if (!isLocalPlaceless(atom.name.text, ctx)) continue;
    const variables = atom.args.map(arg => file.variable(arg)).filter((v): v is string => v !== undefined);
    if (variables.some(variable => bound.has(variable))) continue;
    out.push({
      line: file.lineOf(atom.name.start),
      code: "per-document",
      reason: `\`${head}\` binds a document and reads \`${atom.name.text}\`, which holds no place and shares no variable with that document: Rerail 0.3 reads \`${atom.name.text}\` from that document's own file (decision 0729), where 0.2 read it from every file read with it`,
    });
  }
  return out;
}

/** The files `source` includes by a path beside it (`#include "lib/x.rerail"`), not Rerail's own libraries. */
export function rerailIncludes(source: string): string[] {
  return new RerailFile(source).includes.map(include => include.path);
}

/**
 * Rebase only external fixture inputs for a scratch validation. The logical fixture paths, inline contents and all
 * executable clauses stay unchanged; the candidate can read the original files without mirroring a whole checkout.
 */
export function rerailSourceWithFixturePaths(source: string, resolvePath: (path: string) => string): string {
  const file = new RerailFile(source);
  const edits: Edit[] = [];
  for (const directive of file.directives) {
    if (directive.key !== "fixture" || !directive.inTest) continue;
    const words = file.settingWords(directive);
    const input = words[2];
    if (words.length !== 3 || words[0]?.kind !== "str" || words[1]?.text !== "from" || input?.kind !== "str") continue;
    edits.push({ start: input.start, end: input.end, text: JSON.stringify(resolvePath(rerailString(input))) });
  }
  return applySourceEdits(source, edits);
}

/** The rule id a policy file's `.policy "<id>"` states; undefined for a library (no `.policy`). */
export function rerailPolicyId(source: string): string | undefined {
  const file = new RerailFile(source);
  const policy = file.directives.find(directive => directive.key === "policy" && !directive.inTest);
  const id = policy === undefined ? undefined : file.tokens[policy.first + 2];
  return id?.kind === "str" ? rerailString(id) : undefined;
}

/** The relations `source` declares, each with its columns' types. */
export function rerailSignatures(source: string): Map<string, string[]> {
  return new RerailFile(source).declarations();
}
