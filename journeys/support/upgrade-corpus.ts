/**
 * A team's Rerail state on the last 0.2 release, and what an update from it must keep. The corpus is a repository laid
 * out as a team that wrote its own rule packs has it: a root `.rerail/packs.json` (`rerail.packs/1`) that lists two
 * packs kept in the repository's own folders, each a `<folder>/.rerail/` with its `pack.json` (`rerail.rule-pack/v1`,
 * each rule's title, group, `on` and examples), a `package.json` whose core range (`>=0.2.1`) the 0.3 releases refuse,
 * `.rerail` rule files with `.test` blocks whose fixtures are read `from "../cases/…"`, and the cases. On top of it the
 * person adds Rerail's own packs, keeps rules on this computer (in the database), and turns rules off and to Log.
 *
 * {@link syntheticCorpus} is that shape with invented rules. `RERAIL_JOURNEY_UPGRADE_CORPUS` names a folder of the same
 * shape to use instead (a team's real packs, run where they may be read, and never committed here).
 *
 * {@link recordState} reads what the person has, through the installed Rerail's own commands and API, so a record taken
 * before an update and one taken after it compare field by field ({@link compareRecords}).
 */
import { lstatSync, mkdirSync, readdirSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { dirname, join, relative, sep } from "node:path";
import { describeDeadlineMs } from "../../src/engine/index.js";
import { auditSettled } from "./audit.js";
import { daemonClient } from "./daemon-client.js";
import { pollUntil, type Sandbox } from "./sandbox.js";
import { scriptedSession, type TurnResult } from "./scripted-agent.js";
import { commitFiles, gitAsPerson } from "./situations.js";

/** The release the update starts from: the last 0.2 release, before 0.3 changed what a repository's `.rerail/` holds. */
export const UPGRADE_FROM = "0.2.7";

/** Rerail's own packs the person added on top of the repository's: set-up recommends some, the person adds the rest. */
export const RERAIL_PACKS_ADDED = ["node", "typescript", "react", "javascript", "python", "complexity"];

/** The repository's files, by path relative to its root. */
export type CorpusFiles = Map<string, string>;

const json = (value: unknown): string => `${JSON.stringify(value, null, 2)}\n`;

/** A repository pack's `package.json`, with the core range a 0.2 release wrote and a 0.3 release refuses. */
const packPackage = (name: string): string => json({
  name: `rerail-pack-${name}`,
  version: "0.1.0",
  description: `Rerail rule pack: ${name}'s review conventions.`,
  keywords: ["rerail", "rerail-pack", "rules"],
  license: "MIT",
  private: true,
  files: ["pack.json", "rules", "README.md"],
  peerDependencies: { "@neralabs/rerail": ">=0.2.1" },
  peerDependenciesMeta: { "@neralabs/rerail": { optional: true } },
});

/** One case of a rule's `.test` blocks: the file it holds, and the line each finding is expected at (none for a pass). */
interface CorpusCase {
  name: string;
  path: string;
  text: string;
  expect?: number[];
}

/** One rule of a synthetic pack: its `.rerail` file's head and clauses, its cases, and its `pack.json` entry's fields. */
interface CorpusRule {
  id: string;
  title: string;
  group: string;
  on: boolean;
  mode: "steer" | "log";
  description: string;
  include: string[];
  exclude?: string[];
  violation: string;
  message: string;
  clauses: string[];
  cases: CorpusCase[];
}

const SYNTHETIC_PACKS: Array<{ folder: string; id: string; covers: string; rules: CorpusRule[] }> = [
  {
    folder: "web-app",
    id: "web-app",
    covers: "Conventions the shop's reviewers repeat on the web app.",
    rules: [
      {
        id: "wa-no-alert",
        title: "web-app: alert() instead of the app's dialog",
        group: "UI practice",
        on: true,
        mode: "steer",
        description: "Use the app's dialog component, not window.alert.",
        include: ["web-app/src/**/*.ts", "web-app/src/**/*.tsx"],
        exclude: ["web-app/src/**/*.test.ts", "web-app/src/**/*.test.tsx"],
        violation: "AlertCall",
        message: "Show the message with the app's Dialog component instead of alert().",
        clauses: ['AlertCall(n) :- kind(n, "call_expression"), text(n, t), match("(?s)(window\\\\.)?alert\\\\(.*", t).'],
        cases: [
          { name: "caught_alert", path: "web-app/src/pages/Save.tsx", text: 'export function save(): void {\n  alert("Saved");\n}\n', expect: [2] },
          { name: "caught_window_alert", path: "web-app/src/pages/Delete.ts", text: 'export function remove(): void {\n  window.alert("Deleted");\n}\n', expect: [2] },
          { name: "passes_dialog", path: "web-app/src/pages/Save.tsx", text: 'export function save(): void {\n  showDialog("Saved");\n}\n' },
          { name: "passes_test_file", path: "web-app/src/pages/Save.test.ts", text: 'alert("in a test");\n' },
        ],
      },
      {
        id: "wa-todo-names-ticket",
        title: "web-app: a TODO that names no ticket",
        group: "Hygiene",
        on: true,
        mode: "steer",
        description: "A TODO comment names its ticket, as TODO(SHOP-123).",
        include: ["web-app/src/**/*.ts", "web-app/src/**/*.tsx"],
        violation: "TodoWithoutTicket",
        message: "Name the ticket in this TODO, as // TODO(SHOP-123): ...",
        clauses: ['TodoWithoutTicket(c) :- kind(c, "comment"), text(c, t), match("//\\\\s*TODO\\\\s*:.*", t).'],
        cases: [
          { name: "caught_bare_todo", path: "web-app/src/cart.ts", text: "export const items: string[] = [];\n// TODO: empty the cart on sign-out\n", expect: [2] },
          { name: "passes_ticket_todo", path: "web-app/src/cart.ts", text: "// TODO(SHOP-12): empty the cart on sign-out\nexport const items: string[] = [];\n" },
        ],
      },
      {
        id: "wa-no-default-export",
        title: "web-app: a component exported as default",
        group: "UI practice",
        on: false,
        mode: "steer",
        description: "Export components by name, so a rename reaches every import.",
        include: ["web-app/src/**/*.tsx"],
        violation: "DefaultExport",
        message: "Export this component by name instead of as the default export.",
        clauses: ['DefaultExport(n) :- kind(n, "export_statement"), text(n, t), match("(?s)export\\\\s+default\\\\b.*", t).'],
        cases: [
          { name: "caught_default_component", path: "web-app/src/components/Banner.tsx", text: "export default function Banner() {\n  return <p>Sale</p>;\n}\n", expect: [1] },
          { name: "passes_named", path: "web-app/src/components/Banner.tsx", text: "export function Banner() {\n  return <p>Sale</p>;\n}\n" },
        ],
      },
      {
        id: "wa-tests-no-only",
        title: "web-app: a focused test left in",
        group: "Tests",
        on: true,
        mode: "steer",
        description: "Do not commit it.only or describe.only: the rest of the file stops running.",
        include: ["web-app/src/**/*.test.ts", "web-app/src/**/*.test.tsx"],
        violation: "OnlyCall",
        message: "Remove .only so the file's other tests run too.",
        clauses: ['OnlyCall(n) :- kind(n, "call_expression"), text(n, t), match("(?s)(it|describe|test)\\\\.only\\\\(.*", t).'],
        cases: [
          { name: "caught_it_only", path: "web-app/src/cart.test.ts", text: 'import { it } from "vitest";\n\nit.only("adds an item", () => {});\n', expect: [3] },
          { name: "passes_plain_it", path: "web-app/src/cart.test.ts", text: 'import { it } from "vitest";\n\nit("adds an item", () => {});\n' },
        ],
      },
    ],
  },
  {
    folder: "ui-kit",
    id: "ui-kit",
    covers: "Conventions of the shop's component library.",
    rules: [
      {
        id: "uk-no-inline-style",
        title: "ui-kit: an inline style object",
        group: "Styling",
        on: true,
        mode: "steer",
        description: "Components take their styles from class names, not inline style objects.",
        include: ["ui-kit/src/**/*.tsx"],
        exclude: ["ui-kit/src/**/*.stories.tsx"],
        violation: "InlineStyle",
        message: "Move this inline style into the component's class names.",
        clauses: ['InlineStyle(a) :- kind(a, "jsx_attribute"), text(a, t), match("(?s)style=\\\\{\\\\{.*", t).'],
        cases: [
          { name: "caught_inline_style", path: "ui-kit/src/Button.tsx", text: 'export function Button() {\n  return <button style={{ color: "red" }}>Buy</button>;\n}\n', expect: [2] },
          { name: "passes_class_name", path: "ui-kit/src/Button.tsx", text: 'export function Button() {\n  return <button className="button">Buy</button>;\n}\n' },
          { name: "passes_story", path: "ui-kit/src/Button.stories.tsx", text: 'export const Red = () => <button style={{ color: "red" }}>Buy</button>;\n' },
        ],
      },
      {
        id: "uk-no-hex-colors",
        title: "ui-kit: a hex colour outside the theme",
        group: "Styling",
        on: true,
        mode: "log",
        description: "Colours come from the theme's tokens; only ui-kit/src/theme/ spells out hex values.",
        include: ["ui-kit/src/**/*.ts", "ui-kit/src/**/*.tsx"],
        exclude: ["ui-kit/src/theme/**"],
        violation: "HexColor",
        message: "Use a colour token from the theme instead of a hex value.",
        clauses: ['HexColor(s) :- kind(s, "string"), str(s, v), match("#[0-9a-fA-F]{6}", v).'],
        cases: [
          { name: "caught_hex", path: "ui-kit/src/Badge.ts", text: 'export const badgeColor = "#ff0000";\n', expect: [1] },
          { name: "passes_token", path: "ui-kit/src/Badge.ts", text: 'import { red } from "./theme/colors";\nexport const badgeColor = red;\n' },
          { name: "passes_theme_folder", path: "ui-kit/src/theme/colors.ts", text: 'export const red = "#ff0000";\n' },
        ],
      },
    ],
  },
];

const quoted = (values: readonly string[]): string => values.map((value) => JSON.stringify(value)).join(", ");

/** `rule` as a `.rerail` file of a pack at `<folder>/.rerail/`, its fixtures read from `../cases/<rule>/<case>/<path>`. */
function ruleFile(rule: CorpusRule): string {
  const tests = rule.cases.map((each) => [
    `.test ${each.name} exactly`,
    `    .fixture ${JSON.stringify(each.path)} from ${JSON.stringify(`../cases/${rule.id}/${each.name}/${each.path}`)}`,
    ...(each.expect ?? []).map((line) => `    .expect ${rule.violation} at ${JSON.stringify(each.path)}:${line}`),
    ".end",
  ].join("\n"));
  return [
    `.policy ${JSON.stringify(rule.id)} revision 1`,
    `.description ${JSON.stringify(rule.description)}`,
    ".language typescript",
    `.mode ${rule.mode}`,
    `.scope include ${quoted(rule.include)}`,
    ...(rule.exclude === undefined ? [] : [`.scope exclude ${quoted(rule.exclude)}`]),
    "",
    `.violation ${rule.violation}(at: node) ${JSON.stringify(rule.message)}`,
    ...rule.clauses,
    "",
    tests.join("\n\n"),
    "",
  ].join("\n");
}

/**
 * The synthetic corpus: a shop's repository with a web app and a component library, each with a pack of its own,
 * listed in the root `.rerail/packs.json`. One rule is off in its `pack.json` and one is in Log in its file.
 */
export function syntheticCorpus(): CorpusFiles {
  const files: CorpusFiles = new Map();
  files.set("package.json", json({ name: "shop", private: true, workspaces: ["web-app", "ui-kit"], dependencies: { react: "^19.0.0" }, devDependencies: { typescript: "^5.0.0" } }));
  files.set("tools/report.py", "def total(rows):\n    return sum(rows)\n");
  files.set(".rerail/packs.json", json({ schema: "rerail.packs/1", packs: SYNTHETIC_PACKS.map((pack) => ({ path: `${pack.folder}/.rerail` })) }));
  for (const pack of SYNTHETIC_PACKS) {
    const root = `${pack.folder}/.rerail`;
    files.set(`${root}/package.json`, packPackage(pack.id));
    files.set(`${root}/pack.json`, json({
      format: "rerail.rule-pack/v1",
      id: pack.id,
      name: pack.id,
      category: "framework",
      covers: pack.covers,
      reason: `matches ${pack.folder}`,
      match: { any: [{ files: [`${pack.folder}/**/*.ts`, `${pack.folder}/**/*.tsx`], label: `${pack.folder} sources` }] },
      rules: pack.rules.map((rule) => {
        const caught = rule.cases.find((each) => each.expect !== undefined)!;
        const passes = rule.cases.find((each) => each.expect === undefined)!;
        return {
          id: rule.id,
          document: `rules/${rule.id}.rerail`,
          title: rule.title,
          group: rule.group,
          on: rule.on,
          examples: { caught: { path: caught.path, text: caught.text }, passes: { path: passes.path, text: passes.text } },
        };
      }),
    }));
    for (const rule of pack.rules) {
      files.set(`${root}/rules/${rule.id}.rerail`, ruleFile(rule));
      for (const each of rule.cases) files.set(`${root}/cases/${rule.id}/${each.name}/${each.path}`, each.text);
    }
  }
  return files;
}

/** Every file under `folder`, by its path relative to it with `/`. */
function filesUnder(folder: string): CorpusFiles {
  const files: CorpusFiles = new Map();
  const visit = (dir: string): void => {
    for (const name of readdirSync(dir).sort()) {
      const path = join(dir, name);
      if (lstatSync(path).isDirectory()) visit(path);
      else files.set(relative(folder, path).split(sep).join("/"), readFileSync(path, "utf8"));
    }
  };
  visit(folder);
  return files;
}

/** The corpus a run uses: the folder `RERAIL_JOURNEY_UPGRADE_CORPUS` names, else {@link syntheticCorpus}. */
export function upgradeCorpus(): CorpusFiles {
  const folder = process.env.RERAIL_JOURNEY_UPGRADE_CORPUS ?? "";
  return folder === "" ? syntheticCorpus() : filesUnder(folder);
}

/** A pack `.rerail/packs.json` lists by `path`: its folder, and its `pack.json`'s rules. */
export interface RepositoryPack {
  path: string;
  id: string;
  rules: Array<{ id: string; document: string; on?: boolean; examples?: Record<string, { path: string; text: string }> }>;
}

/** The packs the corpus's `.rerail/packs.json` lists by `path`. */
export function repositoryPacks(files: CorpusFiles): RepositoryPack[] {
  const listed = JSON.parse(files.get(".rerail/packs.json") ?? '{"packs":[]}') as { packs: Array<{ path?: string }> };
  return listed.packs.flatMap((entry) => {
    if (entry.path === undefined) return [];
    const pack = JSON.parse(files.get(`${entry.path}/pack.json`) ?? "null") as Omit<RepositoryPack, "path"> | null;
    return pack === null ? [] : [{ path: entry.path, id: pack.id, rules: pack.rules }];
  });
}

/**
 * The source tree the packs' own examples make: each example at its path, a caught one before a passing one where two
 * share a path, and the first of each. It stands in for the repository's source, which the scan judges.
 */
export function examplesTree(packs: readonly RepositoryPack[]): Map<string, string> {
  const tree = new Map<string, string>();
  for (const kind of ["caught", "passes"]) {
    for (const pack of packs) {
      for (const rule of pack.rules) {
        const example = rule.examples?.[kind];
        if (example !== undefined && !tree.has(example.path)) tree.set(example.path, example.text);
      }
    }
  }
  return tree;
}

/** Writes the corpus and its examples tree into the sandbox's repository and commits them, as the team has them. */
export function layOutCorpus(sandbox: Sandbox, files: CorpusFiles): RepositoryPack[] {
  const packs = repositoryPacks(files);
  commitFiles(sandbox, Object.fromEntries([...examplesTree(packs), ...files]), "The team's rule packs and source");
  return packs;
}

/** Every `.rerail` rule file of the repository's packs, relative to the repository. */
export function packRuleFiles(packs: readonly RepositoryPack[]): string[] {
  return packs.flatMap((pack) => pack.rules.filter((rule) => rule.document.endsWith(".rerail")).map((rule) => `${pack.path}/${rule.document}`)).sort();
}

// ---------------------------------------------------------------------------------------------------------------------
// The rules the person keeps on this computer
// ---------------------------------------------------------------------------------------------------------------------

/** A JSON code rule kept on this computer and added to the repository: imported, then `rules add` of its tested draft. */
export const KEPT_RULE = {
  id: "local:no-legacy-request",
  marker: "legacyRequest",
};

/** A JSON code rule kept on this computer and added to no repository: imported alone. */
export const UNATTACHED_RULE = {
  id: "local:no-print-debug",
  marker: "printDebug",
};

/** A `.rerail` rule kept on this computer, added with `rules add` while personal rules were on. */
export const PERSONAL_RERAIL_RULE = {
  id: "personal-no-sleep",
  marker: "sleepFor",
};

/** The draft of a JSON code rule that forbids a call of `marker` in any TypeScript file. */
export function keptRuleDraft(rule: { id: string; marker: string }, mode: "steer" | "log" = "steer"): Record<string, unknown> {
  const description = `Do not call ${rule.marker}(): it is gone.`;
  return {
    kind: "code",
    rule: {
      format: "rerail.policy/v1",
      id: rule.id,
      revision: 1,
      mode,
      title: `No ${rule.marker} call`,
      description,
      scope: { include: ["**/*.ts", "**/*.tsx"], exclude: [] },
      clauses: [{ id: "forbidden-call", forbid: { regex: { source: "file.content", pattern: `\\b${rule.marker}\\(` } }, violation: { code: "FORBIDDEN_CALL", anchor: "witness.span", message: description } }],
    },
    cases: { caught: [{ path: "src/a.ts", content: `${rule.marker}();\n` }], passed: [{ path: "src/a.ts", content: "current();\n" }] },
  };
}

/** {@link PERSONAL_RERAIL_RULE} as a `.rerail` file with its own test. */
export function personalRerailRule(): string {
  const { id, marker } = PERSONAL_RERAIL_RULE;
  return [
    `.policy ${JSON.stringify(id)} revision 1`,
    `.description "Wait on the event, not a fixed ${marker}()."`,
    ".language typescript",
    ".mode steer",
    '.scope include "**/*.ts", "**/*.tsx"',
    ".guests off",
    "",
    `.violation SleepCall(at: node) "Wait for the event instead of calling ${marker}()."`,
    `SleepCall(n) :- kind(n, "call_expression"), text(n, t), match("(?s)${marker}\\\\(.*", t).`,
    "",
    ".test caught_sleep exactly",
    '    .fixture "src/wait.ts" ```',
    `        ${marker}(100);`,
    "        ```",
    '    .expect SleepCall at "src/wait.ts":1',
    ".end",
    "",
    ".test passes_event exactly",
    '    .fixture "src/wait.ts" ```',
    "        await ready();",
    "        ```",
    ".end",
    "",
  ].join("\n");
}

/** Writes the self-contained {@link personalRerailRule} under `folder`, and answers the rule file's path. */
export function writePersonalRerailRule(folder: string): string {
  mkdirSync(folder, { recursive: true });
  const file = join(folder, `${PERSONAL_RERAIL_RULE.id}.rerail`);
  writeFileSync(file, personalRerailRule());
  return file;
}

/** The files a session writes to break each rule kept on this computer that runs in the repository: path → text. */
export function keptRuleBreaks(): Record<string, string> {
  return Object.fromEntries([KEPT_RULE, PERSONAL_RERAIL_RULE].map(({ marker }) => [`src/${marker}.ts`, `${marker}(1);\n`]));
}

// ---------------------------------------------------------------------------------------------------------------------
// The record
// ---------------------------------------------------------------------------------------------------------------------

/** One `.test` block's result, as `rerail rules test --json` gives it. */
export interface TestResult {
  test: string;
  status: string;
  findings: string[];
}

/** One finding of `rerail scan --json`, without what names the scan. */
export interface ScanFinding {
  ruleId: string;
  path: string;
  line: number;
  code: string;
  mode: string;
}

/** A rule as the dashboard lists it for the repository: where it comes from, whether it is on, and its mode. */
export interface ListedRule {
  id: string;
  source: string;
  folder: string;
  on: boolean;
  mode: string;
  copiedFromRuleId: string | null;
  inactive: string | null;
}

/** Everything a person can see of their rules, read one way before and after an update. */
export interface StateRecord {
  version: string;
  /** `rerail packs list`, as printed. */
  packsList: string;
  /** Each repository pack rule file's `.test` blocks, by file. */
  ruleTests: Record<string, TestResult[]>;
  /** What `rerail rules test` printed for a file whose tests did not run. */
  ruleTestErrors: Record<string, string>;
  /** `rerail scan --json` of the repository: its status and findings, or why it failed. */
  scan: { status: string; findings: ScanFinding[]; rules: string[]; error?: string };
  /** The repository's rules, as `GET /api/repository/rules` lists them, by id. */
  rules: Record<string, ListedRule>;
  /** The rules kept on this computer, as `GET /api/library-rules` lists them: id and document. */
  library: Record<string, unknown>;
  /** The installed published packs, by id: their versions. */
  packs: Record<string, string>;
  /** The rules a session was steered by for each file that breaks one, by file. */
  steered: Record<string, string[]>;
  /** `git status --porcelain` of the repository. */
  gitStatus: string;
}

interface ApiRule {
  rule: { id: string };
  source: { kind: string; id: string };
  folder: string;
  on: boolean;
  mode: string;
  copiedFromRuleId?: string | null;
  inactive?: { code: string; reason: string };
}

/** The one repository the daemon lists, and the checkout it is read for. */
async function repositoryTarget(sandbox: Sandbox, checkout = sandbox.repo): Promise<{ repository: string; checkout: string }> {
  const { repositories } = await daemonClient(sandbox).get<{ repositories: Array<{ repositoryKey: string }> }>("/api/repositories");
  if (repositories.length !== 1) throw new Error(`expected one repository, the daemon lists ${repositories.length}`);
  return { repository: repositories[0]!.repositoryKey, checkout: realpathSync(checkout) };
}

/** The repository's rules, as the dashboard lists them. */
export async function listedRules(sandbox: Sandbox): Promise<ApiRule[]> {
  const target = await repositoryTarget(sandbox);
  return (await daemonClient(sandbox).get<{ rules: ApiRule[] }>("/api/repository/rules", target)).rules;
}

/** Runs `rerail rules test --json` on each file, `parallel` at a time. */
async function ruleTests(sandbox: Sandbox, files: readonly string[], parallel = 4): Promise<Pick<StateRecord, "ruleTests" | "ruleTestErrors">> {
  const ruleTestsByFile: Record<string, TestResult[]> = {};
  const errors: Record<string, string> = {};
  const queue = [...files];
  const worker = async (): Promise<void> => {
    for (let file = queue.shift(); file !== undefined; file = queue.shift()) {
      const ran = await sandbox.rerail(["rules", "test", file, "--json"]);
      try {
        const report = JSON.parse(ran.stdout) as { tests?: Array<{ test: string; status: string; findings?: string[] }> };
        ruleTestsByFile[file] = (report.tests ?? []).map((each) => ({ test: each.test, status: each.status, findings: [...(each.findings ?? [])].sort() }));
        if (ran.status !== 0) errors[file] = `${ran.stdout}\n${ran.stderr}`.trim();
        else if (ruleTestsByFile[file]!.length === 0) errors[file] = "No test blocks were reported for this rule file.";
      } catch {
        errors[file] = `exit ${ran.status}: ${ran.stdout}\n${ran.stderr}`.trim();
      }
    }
  };
  await Promise.all(Array.from({ length: parallel }, worker));
  return { ruleTests: Object.fromEntries(Object.entries(ruleTestsByFile).sort()), ruleTestErrors: errors };
}

/** `rerail scan --json` of the repository, its findings sorted. */
async function scan(sandbox: Sandbox): Promise<StateRecord["scan"]> {
  const ran = await sandbox.rerail(["scan", "--json"], { killAfterMs: 900_000 });
  try {
    const report = JSON.parse(ran.stdout) as { status: string; violations: Array<ScanFinding & { start: { line: number } }>; rules: Array<{ ruleId: string }> };
    const findings = report.violations.map((each) => ({ ruleId: each.ruleId, path: each.path, line: each.start.line, code: each.code, mode: each.mode }))
      .sort((one, other) => `${one.ruleId}\0${one.path}\0${one.line}`.localeCompare(`${other.ruleId}\0${other.path}\0${other.line}`));
    return { status: report.status, findings, rules: report.rules.map((rule) => rule.ruleId).sort(), ...(ran.status === 0 ? {} : { error: ran.stderr.trim() }) };
  } catch {
    return { status: "failed", findings: [], rules: [], error: `exit ${ran.status}: ${ran.stdout}\n${ran.stderr}`.trim() };
  }
}

/** A session that writes each file in `breaks` (relative to the repository), and the rules each write was steered by. */
async function steeredBy(sandbox: Sandbox, sessionId: string, breaks: Record<string, string>): Promise<Record<string, string[]>> {
  const api = daemonClient(sandbox);
  const session = scriptedSession(sandbox, "claude-code", sessionId);
  await session.start();
  const steered: Record<string, string[]> = {};
  try {
    for (const [path, text] of Object.entries(breaks).sort()) {
      const turns: TurnResult[] = [await session.write(path, text)];
      // Wait for cold checks (such as `.rerail` rules after an upgrade) to finish before the next call collects late steers.
      await auditSettled(api, sessionId);
      turns.push(await session.shell("git status --short"));
      const ids = new Set<string>();
      for (const steer of turns.flatMap((turn) => turn.steers)) {
        if (!steer.files.some((file) => file === path || file.endsWith(`/${path}`))) continue;
        // A finding's line ends with its rule's id: `- <place> — <message> [<rule>]`.
        for (const match of steer.text.matchAll(/\[([^\]\s]+)\]$/gmu)) ids.add(match[1]!);
      }
      steered[path] = [...ids].sort();
    }
  } finally {
    await session.stop();
  }
  return steered;
}

/**
 * Reads the person's state: `rerail packs list`, each repository pack rule file's tests, a scan of the repository, the
 * repository's rules and the rules kept on this computer as the dashboard lists them, the installed packs, and a
 * session's steers for `breaks` (path → text, written then removed, so the repository is as it was).
 */
export async function recordState(sandbox: Sandbox, options: { files: readonly string[]; breaks: Record<string, string>; sessionId: string; rules: readonly string[] }): Promise<StateRecord> {
  // A fresh daemon reads `.rerail` rule files in a child process: their rules are listed once read, or never when refused.
  await pollUntil(async () => {
    const listed = new Set((await listedRules(sandbox)).map((each) => each.rule.id));
    return options.rules.every((id) => listed.has(id));
  }, describeDeadlineMs(sandbox.env("person")) + 30_000);
  const version = (await sandbox.rerail(["version"])).stdout.trim().replace(/^rerail /u, "");
  const gitStatus = gitAsPerson(sandbox, ["status", "--porcelain"]);
  const packsList = await sandbox.rerail(["packs", "list"]);
  const tests = await ruleTests(sandbox, options.files);
  const scanned = await scan(sandbox);
  const api = daemonClient(sandbox);
  const rules = Object.fromEntries((await listedRules(sandbox)).map((each): [string, ListedRule] => [`${each.rule.id}@${each.folder}`, {
    id: each.rule.id,
    source: `${each.source.kind}:${each.source.id}`,
    folder: each.folder,
    on: each.on,
    mode: each.mode,
    copiedFromRuleId: each.copiedFromRuleId ?? null,
    inactive: each.inactive?.code ?? null,
  }]).sort(([one], [other]) => one.localeCompare(other)));
  // A rule's `tags` (0.3.1) is listed as `[]` for a rule that has none, which an earlier release left out.
  const library = Object.fromEntries((await api.get<{ rules: Array<{ rule?: { id: string; tags?: unknown[] }; id?: string }> }>("/api/library-rules")).rules
    .map((each) => {
      const { tags, ...rule } = each.rule ?? { id: each.id ?? "?" };
      return [rule.id, { ...each, ...(each.rule === undefined ? {} : { rule: tags === undefined || tags.length === 0 ? rule : each.rule }) }] as const;
    })
    .sort(([one], [other]) => one.localeCompare(other)));
  const packs = Object.fromEntries((await api.get<{ packs: Array<{ id: string; version: string }> }>("/api/rule-packs", { checkout: realpathSync(sandbox.repo) })).packs
    .map((pack) => [pack.id, pack.version] as const).sort(([one], [other]) => one.localeCompare(other)));
  const steered = await steeredBy(sandbox, options.sessionId, options.breaks);
  for (const path of Object.keys(options.breaks)) gitAsPerson(sandbox, ["clean", "-fq", "--", path]);
  return { version, packsList: `${packsList.stdout}${packsList.stderr === "" ? "" : `\n--- stderr ---\n${packsList.stderr}`}`, ...tests, scan: scanned, rules, library, packs, steered, gitStatus };
}

/** One difference between two records: where, and the value before and after. */
export interface Difference {
  path: string;
  before: unknown;
  after: unknown;
}

/** Every leaf that differs between `before` and `after`, by its path (`rules.<id>.mode`). */
export function compareRecords(before: unknown, after: unknown, path = ""): Difference[] {
  if (before === after) return [];
  const isObject = (value: unknown): value is Record<string, unknown> => value !== null && typeof value === "object";
  if (isObject(before) && isObject(after) && Array.isArray(before) === Array.isArray(after)) {
    const keys = [...new Set([...Object.keys(before), ...Object.keys(after)])].sort();
    return keys.flatMap((key) => compareRecords(before[key], after[key], path === "" ? key : `${path}.${key}`));
  }
  return [{ path, before, after }];
}

/** Writes `value` as JSON to `<sandbox root>/artifacts/<name>.json`, where a kept sandbox shows it. */
export function keepRecord(sandbox: Pick<Sandbox, "root">, name: string, value: unknown): string {
  const file = join(sandbox.root, "artifacts", `${name}.json`);
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, json(value));
  const copyTo = process.env.RERAIL_JOURNEY_UPGRADE_RECORDS ?? "";
  if (copyTo !== "") {
    mkdirSync(copyTo, { recursive: true });
    writeFileSync(join(copyTo, `${name}.json`), json(value));
  }
  return file;
}

