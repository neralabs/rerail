#!/usr/bin/env node
// Generator and checker for the pull request rubric's two readings, from one source.
//
//   node scripts/generate/docs/pull-request-rubric.mjs
//     Writes docs/pull-request-rubric/README.md (the readable page) and docs/pull-request-rubric/rubric.html (the
//     illustrated page, self-contained, light and dark) from pull-request.scoring-spec.yaml and review-notes.yaml
//     beside them, each stamped with the SHA-256 of the two files' bytes.
//
//   node scripts/generate/docs/pull-request-rubric.mjs --check
//     Writes nothing; exits 1 when a reading's stamp is not the digest of the two files as they stand.
//
// The spec is a scoring spec (lenses, criteria, predicates) and holds every requirement; review-notes.yaml holds what
// the page shows beside it: the stages, the description's parts, the sources and the open questions. Both commands
// first check the spec and exit 2, naming each problem, when it is malformed or the notes name what it lacks. A reading
// is never edited by hand: change the spec, then run this. The YAML is read with the YAML 1.1 schema and integers kept
// apart from fractions, so `1.0` prints as `1.0`; text is collapsed on the whitespace Python's `str.split` splits on
// and escaped as Python's `html.escape` does, so a reading keeps its bytes whichever tool last wrote it.

import { createHash } from "node:crypto";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { parse } from "yaml";

const ROOT = dirname(dirname(dirname(dirname(fileURLToPath(import.meta.url)))));
const HERE = join(ROOT, "docs", "pull-request-rubric");
const SPEC = join(HERE, "pull-request.scoring-spec.yaml");
const NOTES = join(HERE, "review-notes.yaml");
const OUT_MD = join(HERE, "README.md");
const OUT_HTML = join(HERE, "rubric.html");
const GENERATOR = "scripts/generate/docs/pull-request-rubric.mjs";
const TIERS = ["mechanical", "judged"];
const STAMP = /spec-digest: ([0-9a-f]{64})/;
/** The characters Python's `str.split()` splits on. */
const SPACE = /[\t\n\x0b\x0c\r\x1c-\x20\x85\xa0\u1680\u2000-\u200a\u2028\u2029\u202f\u205f\u3000]+/u;

const readYaml = (bytes) => parse(bytes.toString("utf8"), { version: "1.1", intAsBigInt: true });

/** The spec, the notes, and the digest of both files' bytes. */
function load(spec = SPEC, notes = NOTES) {
  const specBytes = readFileSync(spec);
  const notesBytes = readFileSync(notes);
  const digest = createHash("sha256").update(specBytes).update(notesBytes).digest("hex");
  return { spec: readYaml(specBytes), notes: readYaml(notesBytes), digest };
}

/** `value` as Python's `str()` prints it: a fraction keeps its `.0`, and `true` is `True`. */
function text(value) {
  if (typeof value === "string") return value;
  if (typeof value === "bigint") return value.toString();
  if (typeof value === "boolean") return value ? "True" : "False";
  if (value === null || value === undefined) return "None";
  if (typeof value !== "number") throw new TypeError(`expected a scalar, found ${JSON.stringify(value)}`);
  if (Number.isNaN(value)) return "nan";
  if (!Number.isFinite(value)) return value > 0 ? "inf" : "-inf";
  const size = Math.abs(value);
  if (size !== 0 && (size < 1e-4 || size >= 1e16)) {
    return value.toExponential().replace(/e([+-])(\d)$/u, "e$10$2");
  }
  return Number.isInteger(value) ? value.toFixed(1) : String(value);
}

/** Python's truth value of a YAML value: an empty list or mapping is false, NaN is true. */
const truthy = (value) =>
  Array.isArray(value) ? value.length > 0
    : value !== null && typeof value === "object" ? Object.keys(value).length > 0
      : typeof value === "number" && Number.isNaN(value) ? true : Boolean(value);

/** Python's `==` between two YAML scalars: numbers and booleans compare by value, anything else by type and value. */
const same = (a, b) => {
  const numeric = (v) => ["number", "bigint", "boolean"].includes(typeof v);
  return numeric(a) && numeric(b) ? Number(a) === Number(b) : a === b;
};

/** `value` with `digits` decimals, rounded as Python's `format(value, ".nf")`: an exact half goes to the even digit. */
function fixed(value, digits) {
  const halves = value * 2 ** (digits + 1);
  if (Number.isInteger(halves) && Math.abs(halves) % 2 === 1) {
    const scaled = value * 10 ** digits;
    const low = Math.floor(scaled);
    return ((low % 2 === 0 ? low : low + 1) / 10 ** digits).toFixed(digits);
  }
  return value.toFixed(digits);
}

/** The length of `value` in code points, as Python's `len`. */
const length = (value) => [...value].length;

/** Python's ordering of strings, by code point. */
const byCodePoint = (a, b) => {
  const [x, y] = [[...a].map((c) => c.codePointAt(0)), [...b].map((c) => c.codePointAt(0))];
  for (let i = 0; i < Math.min(x.length, y.length); i += 1) if (x[i] !== y[i]) return x[i] - y[i];
  return x.length - y.length;
};

/** Python's `int()` of a predicate id's last part, which stops the run as Python's `ValueError` does. */
function ordinalOf(part) {
  if (!/^\s*[+-]?\d+(?:_\d+)*\s*$/u.test(part)) throw new Error(`invalid literal for int() with base 10: '${part}'`);
  return Number(part.replace(/_/gu, ""));
}

/** Python's `str.rpartition(".")`. */
function rpartition(value) {
  const at = value.lastIndexOf(".");
  return at < 0 ? ["", "", value] : [value.slice(0, at), ".", value.slice(at + 1)];
}

/** Every [lens, criterion, predicate] in the spec's order. */
const predicates = (spec) => spec.lenses.flatMap((lens) => lens.criteria.flatMap((crit) => crit.predicates.map((pred) => [lens, crit, pred])));

/** The values of `items` that occur more than once, sorted. */
const twice = (items) => [...new Set(items.filter((item, index) => items.indexOf(item) !== index))].sort(byCodePoint);

/** What makes a predicate malformed. */
function predicateProblems(crit, pred) {
  const found = [];
  const [owner, , ordinal] = rpartition(pred.id);
  if (owner !== crit.id || !/^\p{Nd}+$/u.test(ordinal)) found.push(`${pred.id}: a predicate's id is <its criterion>.<n>`);
  if (!TIERS.includes(pred.tier)) found.push(`${pred.id}: tier is mechanical or judged`);
  for (const key of ["text", "judge_instruction"]) if (!truthy(pred[key])) found.push(`${pred.id}: no ${key}`);
  return found;
}

/** What makes the spec malformed, and what the notes name that the spec lacks. */
function problems(spec, notes) {
  const rows = predicates(spec);
  const ids = rows.map(([, , pred]) => pred.id);
  const crits = spec.lenses.flatMap((lens) => lens.criteria);
  const critIds = crits.map((crit) => crit.id);
  const found = [
    ...twice(ids).map((id) => `predicate id used twice: ${id}`),
    ...twice(critIds).map((id) => `criterion id used twice: ${id}`),
    ...rows.flatMap(([, crit, pred]) => predicateProblems(crit, pred)),
  ];
  for (const crit of crits) {
    const numbers = crit.predicates.map((pred) => ordinalOf(rpartition(pred.id)[2]));
    if (numbers.some((number, index) => number !== index + 1)) {
      found.push(`${crit.id}: its predicates are numbered 1 to ${numbers.length} in order`);
    }
  }
  if (!same(spec.changelog[0].version, spec.version)) found.push("the changelog's first entry is not the spec's version");
  const counts = `${critIds.length} criteria in ${spec.lenses.length} lenses, ${ids.length} `;
  if (!oneLine(spec.identity.summary).includes(counts)) found.push(`identity.summary does not say '${counts.trim()}'`);
  const lensIds = new Set(spec.lenses.map((lens) => lens.id));
  const named = notes.anatomy.flatMap((part) => part.predicates);
  found.push(...named.filter((id) => !ids.includes(id)).map((id) => `review-notes names a predicate the spec lacks: ${id}`));
  const staged = new Set([...notes.stages.flatMap((stage) => stage.lenses), ...Object.keys(notes.sources)]);
  found.push(...[...staged].filter((lens) => !lensIds.has(lens)).sort(byCodePoint).map((lens) => `review-notes names a lens the spec lacks: ${lens}`));
  return found;
}

const oneLine = (value) => text(value).split(SPACE).filter(Boolean).join(" ");

/** The short labels a predicate carries beside its tier. */
function marks(pred) {
  const out = [];
  if (truthy(pred.na_allowed)) out.push("may be n/a");
  if (pred.bounded_failures === 0n || pred.bounded_failures === 0 || pred.bounded_failures === false) out.push("one hit fails it");
  if (truthy(pred.anti_gaming)) out.push("check the substance");
  if (truthy(pred.applies_to)) out.push(`for ${pred.applies_to.map((kind) => kind.replaceAll("_", " ")).join(", ")}`);
  return out;
}

const mechanicalCount = (rows) => rows.filter(([, , pred]) => pred.tier === "mechanical").length;

// ------------------------------------------------------------------ the readable page (Markdown)

/** The readable page: every line in a table per criterion, how each is decided folded under it. */
function markdown(spec, notes, digest) {
  const rows = predicates(spec);
  const mechanical = mechanicalCount(rows);
  const out = [
    `<!-- Generated by ${GENERATOR}; do not edit. Made from pull-request.scoring-spec.yaml and review-notes.yaml. spec-digest: ${digest} -->`,
    "",
    `# ${text(spec.identity.title)}`,
    "",
    `Version ${text(spec.version)} (${text(spec.status)}). ${oneLine(spec.goal)}`,
    "",
    `**Who it is for.** ${oneLine(spec.target_reader)}`,
    "",
    "## How to use it",
    "",
    "- **An author, person or agent,** checks the pull request against every line before marking it ready, and " +
      "says in the description what could not pass (`runs.5`).",
    "- **A reviewer** answers each line with pass, fail or not applicable, and quotes the line of the page, the " +
      "diff or a run that decides it.",
    `- **Mechanical** lines (${mechanical} of ${rows.length}) are decided by a command, by CI or by GitHub's own ` +
      `state. **Judged** lines (${rows.length - mechanical}) are decided by reading.`,
    "- A criterion scores its passes over its applicable lines. The pull request's score is the mean of its " +
      `criteria. Ready for a maintainer is ${text(spec.thresholds.item_accept)}.`,
    "",
  ];
  for (const lens of spec.lenses) {
    out.push(`## ${text(lens.title)}`, "", oneLine(lens.summary), "");
    for (const crit of lens.criteria) {
      out.push(`### ${text(crit.title)}`, "", "| Id | The pull request passes when | Decided | Notes |", "| --- | --- | --- | --- |");
      for (const pred of crit.predicates) {
        out.push(`| \`${text(pred.id)}\` | ${oneLine(pred.text)} | ${text(pred.tier)} | ${marks(pred).join("; ")} |`);
      }
      out.push("", "<details><summary>How each line is decided</summary>", "");
      out.push(...crit.predicates.map((pred) => `- \`${text(pred.id)}\`: ${oneLine(pred.judge_instruction)}`));
      out.push("", "</details>", "");
    }
  }
  out.push("## Questions for the maintainers", "", "| | About | Question | Proposed |", "| --- | --- | --- | --- |");
  out.push(...notes.open_questions.map((q) => `| ${text(q.id)} | \`${text(q.about)}\` | ${oneLine(q.question)} | ${oneLine(q.proposed)} |`));
  out.push("", "## Where each lens comes from", "");
  for (const lens of spec.lenses) {
    out.push(`- **${text(lens.title)}:** ${notes.sources[lens.id].map(oneLine).join("; ")}.`);
  }
  return `${out.join("\n")}\n`;
}

// ------------------------------------------------------------------ the illustrated page (HTML)

const CSS = `
:root{--bg:#f7f6f2;--card:#ffffff;--ink:#1d2330;--soft:#5b6475;--line:#dcd9d0;--accent:#0b6e6e;--accent-soft:#d9efec;
--mech:#2f6fb5;--mech-soft:#dfeaf7;--judge:#a8571b;--judge-soft:#f6e6d6;--warn:#8a2c2c;--code:#eef0f3}
:root:not([data-theme="light"]){color-scheme:light dark}
@media (prefers-color-scheme: dark){:root:not([data-theme="light"]){--bg:#14171d;--card:#1c2029;--ink:#e8eaf0;--soft:#a2aabb;
--line:#323846;--accent:#4fc4bd;--accent-soft:#173a3a;--mech:#7fb2ee;--mech-soft:#1c2f48;--judge:#e8a565;--judge-soft:#3f2a16;
--warn:#f09a9a;--code:#262b36}}
:root[data-theme="dark"]{--bg:#14171d;--card:#1c2029;--ink:#e8eaf0;--soft:#a2aabb;--line:#323846;--accent:#4fc4bd;
--accent-soft:#173a3a;--mech:#7fb2ee;--mech-soft:#1c2f48;--judge:#e8a565;--judge-soft:#3f2a16;--warn:#f09a9a;--code:#262b36}
*{box-sizing:border-box}
body{margin:0;background:var(--bg);color:var(--ink);font:16px/1.55 "Segoe UI",system-ui,-apple-system,Helvetica,Arial,sans-serif}
main{max-width:1080px;margin:0 auto;padding:28px 16px 80px}
h1{font-size:34px;line-height:1.15;margin:0 0 8px;letter-spacing:-.01em}
h2{font-size:23px;margin:46px 0 6px;letter-spacing:-.005em}
h3{font-size:17px;margin:22px 0 8px}
p{margin:8px 0}.lede{font-size:18px;color:var(--soft);max-width:70ch}
.tag{display:inline-block;font-size:12px;font-weight:600;padding:2px 9px;border-radius:999px;background:var(--accent-soft);color:var(--accent);margin-right:6px}
.kicker{font-size:12px;font-weight:700;letter-spacing:.09em;text-transform:uppercase;color:var(--accent)}
.sub{color:var(--soft);max-width:75ch}
.numbers{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px;margin:22px 0 4px}
.num{background:var(--card);border:1px solid var(--line);border-radius:12px;padding:14px 16px}
.num b{display:block;font-size:30px;line-height:1.1}.num span{font-size:13px;color:var(--soft)}
.card{background:var(--card);border:1px solid var(--line);border-radius:14px;padding:18px 20px;margin:14px 0}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(300px,1fr));gap:14px}
.lens{background:var(--card);border:1px solid var(--line);border-radius:14px;padding:16px 18px;display:flex;flex-direction:column;gap:8px}
.lens h3{margin:0;font-size:17px}.lens p{margin:0;font-size:14px;color:var(--soft)}
.lens a{color:var(--accent);font-size:13px;font-weight:600;text-decoration:none}
.bar{display:flex;height:10px;border-radius:6px;overflow:hidden;background:var(--line)}
.bar i{display:block;height:100%}.bar .m{background:var(--mech)}.bar .j{background:var(--judge)}
.legend{font-size:12px;color:var(--soft);display:flex;gap:14px;flex-wrap:wrap}
.dot{display:inline-block;width:9px;height:9px;border-radius:50%;margin-right:5px;vertical-align:1px}
.flow{overflow-x:auto}.flow svg{min-width:860px;width:100%;height:auto;display:block}
.anat{display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1fr);gap:18px;align-items:start}
@media (max-width:760px){.anat{grid-template-columns:1fr}}
.page{border:1px solid var(--line);border-radius:12px;background:var(--card);overflow:hidden}
.page .bar2{background:var(--code);padding:8px 14px;font-size:12px;color:var(--soft);border-bottom:1px solid var(--line)}
.part{display:flex;gap:10px;align-items:flex-start;padding:9px 14px;border-bottom:1px dashed var(--line);font-size:14px}
.part:last-child{border-bottom:0}.part .n{flex:0 0 24px;height:24px;border-radius:50%;background:var(--accent);color:var(--bg);font-weight:700;font-size:12px;display:grid;place-items:center}
.part.tpl .n{background:var(--soft)}.part small{display:block;color:var(--soft);font-size:12px}
.ids{display:flex;flex-wrap:wrap;gap:4px}
code{font:13px/1.4 ui-monospace,"Cascadia Code",Consolas,monospace;background:var(--code);padding:1px 5px;border-radius:5px}
table{width:100%;border-collapse:collapse;font-size:14px}
th{text-align:left;font-size:12px;letter-spacing:.05em;text-transform:uppercase;color:var(--soft);padding:8px 10px;border-bottom:2px solid var(--line)}
td{padding:10px;border-bottom:1px solid var(--line);vertical-align:top}
tr:last-child td{border-bottom:0}
.tier{display:inline-block;font-size:11px;font-weight:700;padding:2px 8px;border-radius:999px;white-space:nowrap}
.tier.mechanical{background:var(--mech-soft);color:var(--mech)}.tier.judged{background:var(--judge-soft);color:var(--judge)}
.mark{display:inline-block;font-size:11px;color:var(--soft);border:1px solid var(--line);border-radius:999px;padding:1px 7px;margin:2px 4px 0 0;white-space:nowrap}
details{margin-top:6px}summary{cursor:pointer;color:var(--accent);font-size:12px;font-weight:600}
details p{font-size:13px;color:var(--soft);margin:6px 0 0}
.tools{display:flex;gap:8px;flex-wrap:wrap;margin:10px 0 0}
button{font:inherit;font-size:13px;padding:6px 12px;border-radius:8px;border:1px solid var(--line);background:var(--card);color:var(--ink);cursor:pointer}
button[aria-pressed="true"]{background:var(--accent);color:var(--bg);border-color:var(--accent)}
.score{display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:14px}
.formula{font:15px/1.5 ui-monospace,Consolas,monospace;background:var(--code);border-radius:10px;padding:12px 14px;margin:8px 0}
.q{border-left:4px solid var(--accent);padding:10px 14px;background:var(--card);border-radius:0 10px 10px 0;margin:10px 0;border-top:1px solid var(--line);border-right:1px solid var(--line);border-bottom:1px solid var(--line)}
.q b{display:block}.q .p{color:var(--soft);font-size:14px;margin-top:4px}
footer{margin-top:48px;font-size:12px;color:var(--soft);border-top:1px solid var(--line);padding-top:14px;word-break:break-all}
.tablewrap{overflow-x:auto}
`;

const SCRIPT = `
const buttons=[...document.querySelectorAll('[data-show]')];
function show(tier){document.querySelectorAll('tr[data-tier]').forEach(r=>{r.hidden=tier!=='all'&&r.dataset.tier!==tier});
buttons.forEach(b=>b.setAttribute('aria-pressed',String(b.dataset.show===tier)))}
buttons.forEach(b=>b.addEventListener('click',()=>show(b.dataset.show)));
document.getElementById('open-all').addEventListener('click',e=>{const open=e.target.getAttribute('aria-pressed')!=='true';
document.querySelectorAll('td details').forEach(d=>d.open=open);e.target.setAttribute('aria-pressed',String(open))});
`;

const ESCAPES = { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#x27;" };
/** `value` escaped as Python's `html.escape` escapes it. */
const html = (value) => value.replace(/[&<>"']/gu, (c) => ESCAPES[c]);
const esc = (value) => html(oneLine(value));
/** Escaped text with `code` spans. */
const rich = (value) => esc(value).replace(/`([^`]+)`/gu, "<code>$1</code>");

/** The text on at most two lines of about `width` characters, broken between words. */
function twoLines(value, width) {
  if (length(value) <= width) return [value];
  const words = value.split(SPACE).filter(Boolean);
  let first = "";
  while (words.length > 0 && length(first) + length(words[0]) + 1 <= width) first = `${first} ${words.shift()}`.trim();
  return [first, words.join(" ")];
}

const SHORT = new Map([["purpose", "Purpose"], ["proof", "Proof"], ["description", "Description"], ["currency", "Current with main"],
  ["outside_reader", "Outside reader"], ["review", "Review conduct"], ["floor", "Repository floor"]]);

/** One stage's box, its arrow to the next, and the lenses read there. */
function stageSvg(stage, index, { step, box, last, titles }) {
  const x = index * step + (step - box) / 2;
  const middle = x + box / 2;
  const out = [`<rect x="${fixed(x, 0)}" y="18" width="${box}" height="80" rx="12" fill="var(--card)" stroke="var(--accent)" stroke-width="1.5"/>`,
    `<text x="${fixed(middle, 0)}" y="43" text-anchor="middle" font-size="14" font-weight="700" fill="var(--ink)">${esc(stage.title)}</text>`];
  twoLines(oneLine(stage.note), 24).forEach((line, row) => {
    out.push(`<text x="${fixed(middle, 0)}" y="${63 + row * 14}" text-anchor="middle" font-size="10.5" fill="var(--soft)">${html(line)}</text>`);
  });
  if (!last) out.push(`<line x1="${fixed(x + box + 3, 0)}" y1="58" x2="${fixed(x + step - 3, 0)}" y2="58" stroke="var(--soft)" stroke-width="1.5" marker-end="url(#a)"/>`);
  stage.lenses.forEach((lens, row) => {
    const y = 118 + row * 30;
    const name = SHORT.has(lens) ? SHORT.get(lens) : titles.get(lens);
    out.push(`<rect x="${fixed(x, 0)}" y="${y}" width="${box}" height="24" rx="12" fill="var(--accent-soft)"/>`,
      `<text x="${fixed(middle, 0)}" y="${y + 16}" text-anchor="middle" font-size="11.5" font-weight="600" fill="var(--accent)">${esc(name)}</text>`);
  });
  return out;
}

/** The pull request's life, left to right, with the lenses read at each stage. */
function flowSvg(spec, notes) {
  const titles = new Map(spec.lenses.map((lens) => [lens.id, lens.title.split(",")[0]]));
  const { stages } = notes;
  if (stages.length === 0) throw new RangeError("review-notes has no stages: division by zero");
  const [width, box] = [1120, 136];
  const step = width / stages.length;
  const out = [`<svg viewBox="0 0 ${width} 250" role="img" aria-label="The stages of a pull request and the lenses read at each">`,
    '<defs><marker id="a" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto">' +
      '<path d="M0 0L10 5L0 10z" fill="var(--soft)"/></marker></defs>'];
  stages.forEach((stage, index) => out.push(...stageSvg(stage, index, { step, box, last: index === stages.length - 1, titles })));
  out.push('<text x="6" y="238" font-size="11.5" fill="var(--soft)">Each stage reads the lenses under it. A lens that fails sends the pull request back to its stage, not forward.</text>');
  out.push("</svg>");
  return out.join("");
}

/** One card per lens: its summary and its share of mechanical and judged lines. */
function lensCards(spec) {
  return spec.lenses.map((lens) => {
    const preds = lens.criteria.flatMap((crit) => crit.predicates);
    if (preds.length === 0) throw new RangeError(`lens ${lens.id} has no predicates: division by zero`);
    const mech = preds.filter((pred) => pred.tier === "mechanical").length;
    const share = (100 * mech) / preds.length;
    return `<div class="lens"><h3>${esc(lens.title)}</h3><p>${rich(lens.summary)}</p>` +
      `<div class="bar" title="${mech} mechanical, ${preds.length - mech} judged"><i class="m" style="width:${fixed(share, 1)}%"></i>` +
      `<i class="j" style="width:${fixed(100 - share, 1)}%"></i></div>` +
      `<div class="legend"><span>${preds.length} lines</span><span><i class="dot" style="background:var(--mech)"></i>${mech} mechanical</span>` +
      `<span><i class="dot" style="background:var(--judge)"></i>${preds.length - mech} judged</span></div>` +
      `<a href="#lens-${text(lens.id)}">Read its lines</a></div>`;
  }).join("");
}

/** The description's parts, top to bottom, beside the lines that read each. */
function anatomy(notes) {
  const parts = [];
  const legend = [];
  notes.anatomy.forEach((part, index) => {
    const number = index + 1;
    const template = part.where.startsWith("template");
    parts.push(`<div class="part${template ? " tpl" : ""}"><span class="n">${number}</span><div>${esc(part.part)}` +
      `<small>${esc(part.where)}</small></div></div>`);
    const ids = part.predicates.map((id) => `<code>${esc(id)}</code>`).join("");
    legend.push(`<tr><td><b>${number}</b></td><td>${esc(part.part)}</td><td><div class="ids">${ids}</div></td></tr>`);
  });
  return `<div class="anat"><div class="page"><div class="bar2">A pull request&#39;s description, top to bottom</div>${parts.join("")}</div>` +
    `<div class="tablewrap"><table><thead><tr><th></th><th>Part</th><th>Lines that read it</th></tr></thead><tbody>${legend.join("")}</tbody></table>` +
    '<p class="sub" style="font-size:13px">Grey numbers are parts of the repository&#39;s own template. Coloured numbers are the parts ' +
    "the rubric adds around them.</p></div></div>";
}

/** One predicate's row: its id, its text with how it is decided folded under it, its tier and marks. */
const predicateRow = (pred) =>
  `<tr data-tier="${text(pred.tier)}"><td><code>${esc(pred.id)}</code></td><td>${rich(pred.text)}` +
  `<details><summary>How it is decided</summary><p>${rich(pred.judge_instruction)}</p></details></td>` +
  `<td><span class="tier ${text(pred.tier)}">${text(pred.tier)}</span><br>${marks(pred).map((mark) => `<span class="mark">${esc(mark)}</span>`).join("")}</td></tr>`;

/** Every line, a section per lens and a table per criterion. */
function lensTables(spec, notes) {
  return spec.lenses.map((lens) => {
    const sources = notes.sources[lens.id].map((source) => `<li>${rich(source)}</li>`).join("");
    const tables = lens.criteria.map((crit) =>
      `<div class="card"><h3>${esc(crit.title)}</h3><div class="tablewrap"><table><thead><tr><th>Id</th>` +
      `<th>The pull request passes when</th><th>Decided</th></tr></thead><tbody>${crit.predicates.map(predicateRow).join("")}</tbody></table></div></div>`);
    return `<section id="lens-${text(lens.id)}"><h2>${esc(lens.title)}</h2><p class="sub">${rich(lens.summary)}</p>${tables.join("")}` +
      `<details><summary>Where this lens comes from</summary><ul class="sub">${sources}</ul></details></section>`;
  }).join("");
}

/** The illustrated page. */
function page(spec, notes, digest) {
  const rows = predicates(spec);
  const mech = mechanicalCount(rows);
  const criteria = spec.lenses.reduce((sum, lens) => sum + lens.criteria.length, 0);
  const questions = notes.open_questions.map((q) => `<div class="q"><b>${esc(q.id)}. ${rich(q.question)}</b><span class="tag" style="margin-top:6px">` +
    `${esc(q.about)}</span><div class="p">Proposed: ${rich(q.proposed)}</div></div>`).join("");
  const outputs = spec.reporting.declared_outputs.map((o) => `<tr><td><code>${esc(o.name)}</code></td><td>${rich(o.interpretation)}</td></tr>`).join("");
  return `<!doctype html>
<!-- Generated by ${GENERATOR}; do not edit. Made from pull-request.scoring-spec.yaml and review-notes.yaml. spec-digest: ${digest} -->
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Rerail pull request rubric</title>
<style>${CSS}</style></head><body><main>
<div class="kicker">Rerail &middot; for the maintainers&#39; review</div>
<h1>${esc(spec.identity.title)}</h1>
<p><span class="tag">version ${esc(spec.version)}</span><span class="tag">${esc(spec.status)}</span><span class="tag">scoring spec: lenses, criteria, predicates</span></p>
<p class="lede">${rich(spec.goal)}</p>
<div class="numbers"><div class="num"><b>${spec.lenses.length}</b><span>lenses</span></div><div class="num"><b>${criteria}</b><span>criteria</span></div>
<div class="num"><b>${rows.length}</b><span>lines, each pass, fail or n/a</span></div><div class="num"><b>${mech}</b><span>decided by a tool</span></div>
<div class="num"><b>${rows.length - mech}</b><span>decided by reading</span></div></div>
<div class="card"><b>Who it is for.</b> ${rich(spec.target_reader)}</div>

<h2>A pull request&#39;s life, and what is read when</h2>
<p class="sub">The rubric is not one gate at the end. Each stage has its lenses, so a problem is met where it is cheap to repair.</p>
<div class="card flow">${flowSvg(spec, notes)}</div>

<h2>The seven lenses</h2>
<p class="sub">Blue is decided by a command, by CI or by GitHub&#39;s own state. Orange is decided by a reader, who quotes the line that decides it.</p>
<div class="grid">${lensCards(spec)}</div>

<h2>The page a maintainer reads</h2>
<p class="sub">The description keeps the repository&#39;s template and leads with what a maintainer needs first. Each part is read by the lines beside it.</p>
${anatomy(notes)}

<h2>How it is scored</h2>
<div class="score"><div class="card"><h3>A criterion</h3><div class="formula">passes &divide; (lines &minus; not applicable)</div>
<p class="sub">A line is not applicable only where the rubric allows it and the pull request&#39;s kind makes it so.</p></div>
<div class="card"><h3>The pull request</h3><div class="formula">mean of its applicable criteria</div>
<p class="sub">Ready for a maintainer at <b>${esc(spec.thresholds.item_accept)}</b>: every applicable line passes. Below it, the failed lines are the work left.</p></div></div>
<div class="card"><h3>What a check reports</h3><div class="tablewrap"><table><tbody>${outputs}</tbody></table></div></div>

<h2>Every line</h2>
<div class="tools"><button data-show="all" aria-pressed="true">All ${rows.length}</button><button data-show="mechanical" aria-pressed="false">Mechanical ${mech}</button>
<button data-show="judged" aria-pressed="false">Judged ${rows.length - mech}</button><button id="open-all" aria-pressed="false">Show how each is decided</button></div>
${lensTables(spec, notes)}

<h2>Questions for the maintainers</h2>
<p class="sub">Six choices are yours. Each has a proposal, so the draft is usable as it stands.</p>
${questions}

<footer>Made from <code>pull-request.scoring-spec.yaml</code> and <code>review-notes.yaml</code> by <code>${GENERATOR}</code>; never edited by hand.
<code>${GENERATOR} --check</code> fails when this page was not made from the spec as it stands. spec-digest: ${digest}</footer>
</main><script>${SCRIPT}</script></body></html>
`;
}

/** The readings whose stamp is missing or is not `digest`. */
function stale(digest) {
  return [OUT_MD, OUT_HTML].filter((path) => !existsSync(path) || STAMP.exec(readFileSync(path, "utf8"))?.[1] !== digest);
}

function main(argv) {
  const { spec, notes, digest } = load();
  const found = problems(spec, notes);
  if (found.length > 0) {
    process.stdout.write(`${found.map((line) => `SPEC: ${line}`).join("\n")}\n`);
    return 2;
  }
  if (argv.includes("--check")) {
    const names = stale(digest).map((path) => path.slice(HERE.length + 1));
    process.stdout.write(`CHECK: ${names.length === 0 ? "both readings were made from the spec as it stands" : `stale: ${names.join(", ")}`}\n`);
    return names.length === 0 ? 0 : 1;
  }
  writeFileSync(OUT_MD, markdown(spec, notes, digest));
  writeFileSync(OUT_HTML, page(spec, notes, digest));
  const rows = predicates(spec);
  process.stdout.write(`wrote README.md and rubric.html: ${spec.lenses.length} lenses, ${rows.length} lines, digest ${digest.slice(0, 12)}\n`);
  return 0;
}

process.exitCode = main(process.argv.slice(2));
