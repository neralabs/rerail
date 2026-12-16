/**
 * A rule's "How it works" tab: how Rerail checks it, where it applies (a line built from its scope, then the scope in
 * full), what it catches, and the rule's own file. "What it catches" shows the rule's tests as examples, a few lines
 * each with the reported line marked, once the rules API sends them (`rule.examples`); until then it names the codes
 * the rule reports (`rule.codes`).
 */
import { h, icon, setContent } from "../dom.js";
import { fmt, plural } from "../format.js";
import { scopeText } from "../derive.js";

const LANG = { python: "Python", typescript: "TypeScript", tsx: "TypeScript", javascript: "JavaScript", rust: "Rust", php: "PHP", sql: "SQL", vue: "Vue", blade: "Blade", json: "JSON" };
const EXT = { py: "Python", ts: "TypeScript", tsx: "TypeScript", js: "JavaScript", jsx: "JavaScript", rs: "Rust", php: "PHP", sql: "SQL", vue: "Vue" };

/** Which kinds of path a scope leaves out, in words: tests, generated code, installed packages, then any others. */
function leftOut(exclude) {
  const kinds = [], other = [];
  const has = name => { if (!kinds.includes(name)) kinds.push(name); };
  for (const g of exclude) {
    if (/test|spec|conftest/i.test(g)) has("tests");
    else if (/generated/i.test(g)) has("generated code");
    else if (/node_modules|venv|site-packages|vendor|dist|build/i.test(g)) has("installed packages and build output");
    else other.push(g);
  }
  return [...kinds, ...other.slice(0, 2), ...(other.length > 2 ? [`${other.length - 2} more`] : [])];
}
const andJoin = items => (items.length <= 1 ? items.join("") : `${items.slice(0, -1).join(", ")} and ${items.at(-1)}`);

/** Where it looks, built from the rule itself: which files, and what it leaves out. */
function whereLine(stored) {
  const rule = stored.rule, scope = rule.scope ?? { include: ["**/*"], exclude: [] };
  const include = scope.include ?? [], exclude = scope.exclude ?? [];
  const ext = include.map(g => g.match(/\*\.(\w+)$/)?.[1]).find(Boolean);
  const lang = LANG[rule.language] ?? EXT[ext] ?? null;
  const everywhere = include.every(g => /^\*\*\/\*(\.\w+)?$/.test(g));
  const folder = g => g.replace(/\/\*\*\/\*(\.\w+)?$/, "").replace(/\/\*(\.\w+)?$/, "") || g;
  const where = everywhere ? [lang ? `Every ${lang} file` : "Every file"]
    : [`${lang ? `${lang} files` : "Files"} in `, ...include.slice(0, 2).flatMap((g, i) => [i ? ", " : "", h("span.mono", null, folder(g))]), include.length > 2 ? ` and ${include.length - 2} more` : ""];
  const out = leftOut(exclude);
  return [...where, out.length ? `, except ${andJoin(out)}` : "", "."];
}

/** One example from the rule's tests: a few lines of code, the line it reports marked. */
function exampleCard(kind, ex) {
  const rows = ex.lines.map((line, k) => {
    const n = ex.from + k, hit = kind === "catch" && n === ex.line;
    return h(hit ? "div.ln.hit" : "div.ln", null, h("i", null, String(n)), h("code", null, line === "" ? " " : line));
  });
  return h(`div.excard.${kind}`, null,
    h("div.exhead", null, h("span.exkind", null, kind === "catch" ? "Catches" : "Lets pass"), h("span.mono", null, kind === "catch" ? `${ex.path}, line ${ex.line}` : ex.path)),
    h("div.codebody", null, rows, ex.more ? h("div.ln", null, h("i", null, ""), h("code.c", null, `… ${ex.more} more lines`)) : null));
}

/** What it catches: the codes it reports, and its tests as examples where the API sends them. */
function catches(stored) {
  const ex = stored.rule.examples, codes = [...new Set(stored.rule.codes ?? [])];
  const reports = codes.length ? [" It reports ", ...codes.slice(0, 3).flatMap((c, i) => [i ? ", " : "", h("span.mono", null, c)]), codes.length > 3 ? ` and ${codes.length - 3} more` : "", "."] : null;
  // No examples from the API yet: only what it reports. A rule the API says has no tests says so.
  if (!ex) return reports === null ? null : [h("p", null, "It reports ", ...reports.slice(1))];
  if (ex.tests === 0) return [h("p", null, "No examples in this rule’s file.", reports)];
  const cards = [...ex.catches.map(c => exampleCard("catch", c)), ...ex.passes.map(c => exampleCard("pass", c))];
  const counted = `Before it ships, its tests check that it reports ${fmt(ex.places)} ${plural(ex.places, "place")} in ${fmt(ex.files)} example ${plural(ex.files, "file")}${cards.length ? ", and nothing in code like the last." : "."}`;
  return [
    cards.length ? h("div.examples", null, cards) : null,
    h("p.toldcap", null, counted, reports, cards.length ? null : " That example code isn’t published with the pack, so it can’t show here yet."),
  ];
}

/** The rule's own file: a `.rerail` rule's `source`, a JSON rule as JSON. */
export function ruleFileOf(stored) {
  const rule = stored.rule;
  if (stored.kind === "rerail") return { name: rule.file ?? `${rule.id}.rerail`, text: rule.source ?? "" };
  const { format, id, revision, mode, description, scope, clauses } = rule;
  const text = JSON.stringify({ format, id, revision, mode, description, scope, clauses }, null, 2);
  const where = stored.source?.kind === "pack" ? ".rerail/rules" : "~/.rerail/rules";
  return { name: `${where}/${id}.json`, text };
}

/** One line, lightly coloured: comments, directives, strings. */
function codeLine(text) {
  if (/^\s*\/\//.test(text)) return h("span.c", null, text);
  const out = [];
  let last = 0;
  for (const m of text.matchAll(/("(?:[^"\\]|\\.)*")|(^\s*[.#][A-Za-z]\w*)/g)) {
    if (m.index > last) out.push(text.slice(last, m.index));
    out.push(h(m[1] ? "span.s" : "span.d", null, m[0]));
    last = m.index + m[0].length;
  }
  out.push(text.slice(last));
  return out;
}

/** Bring the tab up to date with rule `stored`. */
export function renderHow(el, stored, id) {
  const f = ruleFileOf(stored);
  setContent(el, JSON.stringify([id, stored.kind, f.text, scopeText(stored), stored.rule.codes ?? null, stored.rule.examples ? 1 : 0]), () => {
    const how = stored.kind === "conversation"
      ? "A model reads what this rule watches and decides whether it applies."
      : "Rerail runs this rule on each file your coding agent edits, as it edits it. The rule matches or it doesn’t; no model decides.";
    const lines = f.text.replace(/\n$/, "").split("\n");
    const code = f.text === ""
      ? h("p.muted", null, "This rule’s file can’t show here.")
      : h("div.code.fixed", null,
        h("div.codehead", null, h("span.mono", { title: f.name }, f.name.split("/").pop()), h("span.muted.nw", null, `${fmt(lines.length)} ${plural(lines.length, "line")}`), h("span.grow"),
          h("button.btn.sm.ghost.link", { "data-act": "rulecopy" }, icon("copy"), "Copy")),
        h("div.codebody", null, lines.map((line, k) => h("div.ln", null, h("i", null, String(k + 1)), h("code", null, line === "" ? " " : codeLine(line))))));
    const caught = stored.kind === "rerail" ? catches(stored) : null;
    return [
      h("p.hoodlede", null, how),
      h("div.psec", null, h("h3", null, "Where it applies"), h("p", null, whereLine(stored)), h("p.scopefull.mono", null, scopeText(stored))),
      caught === null ? null : h("div.psec", null, h("h3", null, "What it catches"), caught),
      h("div.psec", null, h("h3", null, stored.kind === "rerail" ? "The rule" : "The rule, as JSON"), code),
    ];
  });
}
