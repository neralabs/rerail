import { execFile } from "node:child_process";
import { access, mkdtemp, readdir, readFile, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { promisify } from "node:util";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { parseRuleDraft, runRuleDraftCommand, testRerailRuleFile, testRuleDraft } from "../../src/cli/rule-draft.js";
import { CLAUSE_KINDS, LANGUAGE_REGISTRY } from "../../src/engine/index.js";
import { removeFolder } from "../support/platform/remove-folder.js";

/**
 * The `/rerail-create` skill (`skills/rerail-create/`): every rule draft it shows the agent is a fenced `rerail draft` or
 * `json draft` block, and each one must be valid with every case or test right, as `rerail rules test` would report it.
 * Its Markdown links must resolve. The drafts of the guides in `docs/`, which people copy, are held to the same bar.
 */

const SKILL = resolve("skills", "rerail-create");
const GUIDES = ["path-and-text-rules.md", "architecture-rule-examples.md"];

async function markdownFiles(directory: string): Promise<string[]> {
  const entries = await readdir(directory, { withFileTypes: true, recursive: true });
  return entries.filter(entry => entry.isFile() && entry.name.endsWith(".md")).map(entry => join(entry.parentPath, entry.name)).sort();
}

const files = await markdownFiles(SKILL);
const texts = new Map(await Promise.all(files.map(async file => [file, await readFile(file, "utf8")] as const)));

/** Each fenced `<format> draft` block of a file, by format: `json draft`, `rerail draft`. */
function draftBlocksOf(name: string, text: string): Array<{ name: string; format: string; text: string }> {
  return [...text.matchAll(/^```(\S+) draft\n([\s\S]*?)^```$/gmu)].map((match, index) => ({ name: `${name} #${index + 1}`, format: match[1]!, text: match[2]! }));
}

function jsonDrafts(blocks: Array<{ name: string; format: string; text: string }>): Array<{ name: string; json: string }> {
  return blocks.filter(block => block.format === "json").map(block => ({ name: block.name, json: block.text }));
}

const draftBlocks = [...texts].flatMap(([file, text]) => draftBlocksOf(file.slice(SKILL.length + 1), text));
const guideBlocks = (await Promise.all(GUIDES.map(async name => draftBlocksOf(`docs/${name}`, await readFile(resolve("docs", name), "utf8"))))).flat();
const drafts = jsonDrafts(draftBlocks);
const guideDrafts = jsonDrafts(guideBlocks);
const rerailDrafts = draftBlocks.filter(draft => draft.format === "rerail");
const guideRerailDrafts = guideBlocks.filter(draft => draft.format === "rerail");

/** The body of SKILL.md's `## <heading>` section, up to the next one. */
function section(heading: string): string {
  const skill = texts.get(join(SKILL, "SKILL.md"))!;
  const start = skill.indexOf(`\n## ${heading}\n`);
  if (start === -1) throw new Error(`SKILL.md is missing section ## ${heading}`);
  const bodyStart = start + `\n## ${heading}\n`.length;
  const next = skill.indexOf("\n## ", bodyStart);
  return next === -1 ? skill.slice(bodyStart) : skill.slice(bodyStart, next);
}

let repo = "";

beforeAll(async () => {
  repo = await mkdtemp(join(tmpdir(), "rerail-skill-drafts-"));
  await promisify(execFile)("git", ["init", "-q", "-b", "main"], { cwd: repo });
});

afterAll(async () => {
  await removeFolder(repo);
});

describe("rerail-create skill drafts", () => {
  // Code rules are drafted in .rerail (the `rerail draft` blocks below); JSON is kept for what .rerail cannot do yet, such
  // as a rule over the agent's commands.
  it("holds a conversation rule's draft", () => {
    expect(drafts.map(draft => (JSON.parse(draft.json) as { kind: string }).kind)).toContain("conversation");
  });

  it.each([...drafts, ...guideDrafts])("$name is valid and every case is right", async ({ json }) => {
    const report = await testRuleDraft(parseRuleDraft(JSON.parse(json)), repo);
    expect(report.valid).toBe(true);
    // `rules add` refuses a rule without a title, so a draft people copy must carry one.
    expect(report.refusal).toBeUndefined();
    expect(report.cases.filter(result => !result.ok)).toEqual([]);
    expect(report.cases.filter(result => result.expected === "caught").length).toBeGreaterThanOrEqual(1);
    expect(report.cases.filter(result => result.expected === "passed").length).toBeGreaterThanOrEqual(2);
  });
});

describe("rerail-create skill", () => {
  it("names itself in front matter the way agents load skills", () => {
    const skill = texts.get(join(SKILL, "SKILL.md"))!;
    expect(skill).toMatch(/^---\nname: rerail-create\ndescription: \S.*\n---\n/u);
  });

  it("asks before adding, with the read-back the command promises", () => {
    const skill = texts.get(join(SKILL, "SKILL.md"))!;
    expect(skill).toContain("rerail rules evidence --json");
    expect(skill).toContain("rerail rules test <tmp>/<name>.rerail");
    expect(skill).toContain("rerail rules add <tmp>/<name>.rerail");
    expect(skill).toContain("Add this rule?\n     1. Yes, add it\n     2. Change something\n     3. Show me the rule\n     4. Cancel");
  });

  it("writes team rules from Suggest and Write into .rerail/rules/, using rules add --personal for personal rules and rules add for Tune and Scope", () => {
    const skill = texts.get(join(SKILL, "SKILL.md"))!;
    const suggest = section("Suggest");
    const write = section("Write");
    const tune = section("Tune");
    const scope = section("Scope");

    // Suggest confirms before writing passing rules into .rerail/rules/ (following Write step 7), and never calls `rerail rules add`.
    expect(suggest).toContain("Add these <N> rules to .rerail/rules/?");
    expect(suggest).toContain("[Write](#write) step 7");
    expect(suggest).not.toMatch(/do not ask first/iu);
    expect(suggest).not.toMatch(/rerail rules add/u);
    expect(suggest).not.toMatch(/on this computer only/iu);

    // Write defaults to .rerail/rules/ (based on user_config_get defaultLocation), supports personal rules via
    // `rerail rules add --personal`, and never offers the retired "On this computer only" phrasing.
    expect(write).toContain("Where it lives   In the repo, in .rerail/rules/<file name>\n");
    expect(write).toContain(".rerail/rules/<short-kebab-name>.rerail");
    expect(write).toContain("git check-ignore");
    expect(write).toContain("user_config_get");
    expect(write).toContain("rerail rules add --personal <tmp>/<name>.rerail");
    expect(write).not.toMatch(/rerail rules add(?! --personal)/u);
    expect(write).not.toMatch(/on this computer only/iu);

    // Tune and Scope still save existing personal rules and By Rerail copies via `rerail rules add`,
    // and Tune directs the person to run `rerail rules move` in their own terminal rather than running it from the agent.
    expect(tune).toContain("rerail rules add <tmp>/<name>.rerail");
    expect(tune).toContain("rerail rules move");
    expect(tune).toContain("in a terminal of their own");
    expect(tune).not.toMatch(/run `rerail rules move --rule/u);
    expect(skill).not.toContain("rerail rules migrate");
    expect(scope).toContain("rerail rules add <tmp>/<name>.rerail");
  });

  it("takes a convention being adopted as a reason for the rule, asking once, not as the repo disagreeing", () => {
    const write = section("Write");
    expect(write).toContain("Is this a convention you're adopting?");
    expect(write).toContain("never ask the person to argue for it");
    expect(write).toContain("they stay as they are until someone edits them.");
    // That holds for the default ai-output audit scope; a checkout set to touched-files is told of whole edited files.
    expect(write).toContain('`rerail settings --session "$RERAIL_SESSION_ID" --json` gives this checkout\'s `settings.scope`');
    expect(write).not.toContain("A rule that matches hundreds of places fights the repo's convention.");
    // Suggest finds conventions the repo keeps: it leaves out what most of the repo breaks, and asks nothing.
    expect(section("Suggest")).toContain("question about a convention being adopted is Write's alone");
    const quality = texts.get(join(SKILL, "references", "rule-quality.md"))!;
    expect(quality).toMatch(/^\| Repo agreement \| Matches in no more than about 25 files, or the person is adopting this convention \|/mu);
  });

  it.each(files.map(file => [file.slice(SKILL.length + 1), file]))("%s links only to files that exist", async (_, file) => {
    const prose = texts.get(file)!.replace(/^```[\s\S]*?^```$/gmu, "");
    const links = [...prose.matchAll(/\]\(([^)#\s]+)(?:#[^)]*)?\)/gu)].map(match => match[1]!).filter(link => !/^[a-z]+:/u.test(link));
    for (const link of links) await expect(access(resolve(dirname(file), link)), link).resolves.toBeUndefined();
  });
});

/**
 * The rule file types `rerail rules add` stores, read from its own `--help` usage line (`<draft.json>`, or
 * `<draft.json | rule.rerail>` once it takes `.rerail`), as extensions.
 */
async function ruleAddFormats(): Promise<string[]> {
  let help = "";
  await runRuleDraftCommand("add", ["--help"], () => "usage", { stdout: { write: text => (help += text) } });
  const operands = /^\s*rerail rules add <([^>]+)>/mu.exec(help)?.[1];
  if (operands === undefined) throw new Error("rerail rules add --help prints no `rerail rules add <...>` usage line");
  return operands.split("|").map(operand => operand.trim().split(".").at(-1)!);
}

describe("rerail-create skill, the rule format it teaches", () => {
  // When `rules add` takes a new rule format, the skill must teach it: a skill that drafts only the old format has the
  // agent write rules the way Rerail no longer expects.
  it("drafts a rule in every format rerail rules add stores", async () => {
    const taught = new Set(draftBlocks.map(draft => draft.format));
    for (const format of await ruleAddFormats()) {
      expect(taught.has(format), `rules add stores .${format} rules, and the skill holds no \`${format} draft\` block`).toBe(true);
    }
  });

  // The guides' `.rerail` drafts too: people copy them, as the agent copies the skill's.
  it.each([...rerailDrafts, ...guideRerailDrafts])("$name passes its own tests", async ({ name, text }) => {
    const file = join(repo, `${name.replace(/\W+/gu, "-")}.rerail`);
    await writeFile(file, text);
    const report = await testRerailRuleFile(file, repo);
    expect(report.valid).toBe(true);
    // `rules add` refuses what `rules test` reports a refusal for, so a draft the agent copies must have none.
    expect(report.refusal).toBeUndefined();
    // Every test ran and passed: a draft whose tests were skipped, or that has none, proves nothing.
    expect(report.ok).toBe(true);
    expect(report.testsNotRun).toBeUndefined();
    const tests = report.tests ?? [];
    expect(tests.filter(result => result.status !== "pass")).toEqual([]);
    // As a JSON draft needs caught and passed cases: a test where the rule reports, and one where it reports nothing.
    expect(tests.some(result => result.findings.length > 0)).toBe(true);
    expect(tests.some(result => result.findings.length === 0)).toBe(true);
  }, 120_000);
});

/** How the skill names each language a person's code rule can set, by its registry id. */
const LANGUAGE_NAMES: Record<string, string> = {
  python: "Python",
  typescript: "TypeScript",
  javascript: "JavaScript",
  php: "PHP",
  blade: "Blade",
  rust: "Rust",
  sql: "SQL",
  vue: "Vue",
  json: "JSON",
  java: "Java",
  kotlin: "Kotlin",
  scala: "Scala",
  swift: "Swift",
  csharp: "C#",
  html: "HTML",
  css: "CSS",
  markdown: "Markdown",
  go: "Go",
  c: "C",
  cpp: "C++",
};

/**
 * The languages a person's rule can set, from the engine's registry: every supported one except those only the engine
 * reads, Rerail's own rule files (parser `rr`) and the format strings inside code (parser `literal`).
 */
const ruleLanguages = LANGUAGE_REGISTRY.filter(language =>
  language.status === "supported" && language.dialects.every(dialect => dialect.parser !== "rr" && dialect.parser !== "literal"));
/** Those with no semantic capability: their rules read syntax only. */
const syntaxOnly = ruleLanguages.filter(language => Object.values(language.capabilities).every(state => state !== "supported"));
const ids = (languages: typeof ruleLanguages): string[] => languages.map(language => language.id).sort();

const IDS_BY_NAME = new Map(Object.entries(LANGUAGE_NAMES).map(([id, name]) => [name, id]));

/** The languages a passage lists, as ids; a name the registry has no language for stays as written, so it fails the match. */
function listedIn(text: string): string[] {
  return text.replace(/\([^)]*\)/gu, "")
    .split(/,|\bor\b|\band\b/u)
    .map(name => name.replace(/\s+/gu, " ").trim())
    .filter(name => name !== "")
    .map(name => IDS_BY_NAME.get(name) ?? name)
    .sort();
}

describe("rerail-create skill, the languages it names", () => {
  const codeRules = texts.get(join(SKILL, "references", "code-rules.md"))!;
  const passage = (pattern: RegExp, what: string): string => {
    const found = pattern.exec(codeRules)?.slice(1).join(", ");
    if (found === undefined) throw new Error(`references/code-rules.md no longer has ${what}: point this test at the text that lists them now`);
    return found;
  };

  it("has a name for every language the engine parses for a person's rule", () => {
    expect(ids(ruleLanguages).filter(id => LANGUAGE_NAMES[id] === undefined)).toEqual([]);
  });

  it.each([
    ["the sentence of what a code pattern matches", /^A code pattern matches a call, an expression or a statement in ([^.]+?), or a node of an? ([^.]+?) file\./mu],
    ["the sentence of what Rerail parses", /^Rerail parses ([\s\S]*?)\.\s/mu],
  ])("names every language, and no other, in %s", (what, pattern) => {
    expect(listedIn(passage(pattern, what))).toEqual(ids(ruleLanguages));
  });

  it("lists every language as a value of a rule's language", () => {
    const values = passage(/`language`\) is set to ([\s\S]*?)\.\n/u, "the language values a rule sets");
    expect([...values.matchAll(/`([^`]+)`/gu)].map(match => match[1]!).sort()).toEqual(ids(ruleLanguages));
  });

  it("names, as read by syntax only, exactly the languages with no semantic capability", () => {
    expect(listedIn(passage(/\.\s+For ([^.]+?) it reads syntax only/u, "the languages read by syntax only"))).toEqual(ids(syntaxOnly));
  });
});

describe("rerail-create skill, what a rule can check", () => {
  const codeRules = texts.get(join(SKILL, "references", "code-rules.md"))!;

  // A JSON clause kind the engine adds, or drops, has to be named here, as the languages are: the skill once taught only
  // `forbid`, and agents dropped rules the engine could check across files.
  it("names exactly the engine's JSON clause kinds", () => {
    const bullet = /^- \*\*Clause kinds\.\*\* ([\s\S]*?)\n(?=- |\n)/mu.exec(codeRules)?.[1];
    if (bullet === undefined) throw new Error("references/code-rules.md no longer has its Clause kinds bullet: point this test at the text that names them now");
    expect([...bullet.matchAll(/`([^`]+)`/gu)].map(match => match[1]!).sort()).toEqual([...CLAUSE_KINDS].sort());
  });

  it("drafts a .rerail rule that reads one file against another", () => {
    const acrossFiles = rerailDrafts.filter(draft => /\bdoc\(/u.test(draft.text) && /(?:^|[\s,])!\w+\(|count : \{/mu.test(draft.text));
    expect(acrossFiles.map(draft => draft.name)).not.toEqual([]);
  });
});
