/**
 * Repositories as a 0.2.x release left them, for the upgrade path's property tests: a root `.rerail/packs.json`
 * (`rerail.packs/1`, valid or broken the ways hand edits break it) listing packs in the repository, each a folder with
 * `pack.json` (`rerail.rule-pack/v1`, each rule with its `on`), a `package.json` naming the core range it was written
 * for (`>=0.2.1`, which 0.3.0 refuses), `rules/*.rerail` whose tests read `../cases/…`; published packs beside them;
 * now and then a `.rerail/rerail.json`, a `.rerail/rules/` of the repository's own, a folder that is only rules.
 * Drawn by seed; the content is invented.
 */
import type { Random } from "./random.js";
import { drawnRule, mutatedRuleDocument, ruleId, type DrawnRule, type RuleMutation } from "./rule-documents.js";
import type { Tree, TreeEntry } from "./trees.js";

/** A folder of the repository that a pack can live in or judge. Spaces and letters past ASCII are folder names too. */
const PROJECTS = ["web", "design-system", "services/billing", "apps/admin console", "clients/réact", "tools"];

/** The core ranges a repository pack's `package.json` was written with. */
export const PACK_CORE_RANGES = [">=0.2.1", ">=0.2.1", ">=0.2.1", "^0.2.1", ">=0.3.0-0", "*", ">=0.2.1 <0.4.0", "0.2.7"] as const;

/** Published packs a `.rerail/packs.json` can list. */
const PUBLISHED = ["complexity", "typescript", "react", "javascript", "python", "@acme/rerail-pack-sql"] as const;

/** A repository pack drawn into the tree. */
export interface DrawnPack {
  /** Its folder, `<project>/.rerail`, as `.rerail/packs.json` lists it. */
  readonly path: string;
  readonly layout: "pack" | "rules";
  readonly coreRange: string | undefined;
  readonly rules: readonly (DrawnRule & { readonly on: boolean; readonly file: string; readonly mutation?: RuleMutation })[];
}

/** How a drawn `.rerail/packs.json` was broken, if it was. */
export type PacksFileBreak =
  | "not-json"
  | "trailing-comma"
  | "duplicate-key"
  | "wrong-schema"
  | "no-schema"
  | "extra-key"
  | "packs-not-list"
  | "range-version"
  | "path-outside"
  | "backslash-path"
  | "absolute-path"
  | "listed-twice"
  | "empty-folders"
  | "config-not-object"
  | "missing-folder"
  | "control-character";

/** One drawn repository. */
export interface RepositoryWorld {
  readonly seed: number;
  readonly tree: Tree;
  /** The entries of `.rerail/packs.json` as written, when it has one that parses as JSON with a `packs` list. */
  readonly packsEntries: readonly unknown[] | undefined;
  /** How `.rerail/packs.json` was broken; undefined when it is valid or absent. */
  readonly packsBreak: PacksFileBreak | undefined;
  /** The `.rerail/rerail.json` written, when one was. */
  readonly manifest: Record<string, unknown> | undefined;
  readonly packs: readonly DrawnPack[];
  /** Rules of the repository's own `.rerail/rules/`. */
  readonly ownRules: readonly DrawnRule[];
  /** Every rule id the tree holds, in pack folders and `.rerail/rules/`. */
  readonly ruleIds: readonly string[];
}

/** JSON as people and tools write it: indented two, four or with tabs, on one line, with CRLF, or with a BOM. */
function jsonText(random: Random, value: unknown): string {
  const indent = random.pick([2, 2, 4, "\t", 0] as const);
  let text = `${JSON.stringify(value, null, indent === 0 ? undefined : indent)}${random.chance(0.8) ? "\n" : ""}`;
  if (random.chance(0.15)) text = text.replaceAll("\n", "\r\n");
  if (random.chance(0.05)) text = `\uFEFF${text}`;
  return text;
}

function drawnPack(random: Random, project: string, prefix: string, seen: Set<string>): { pack: DrawnPack; tree: Record<string, TreeEntry> } {
  const path = `${project}/.rerail`;
  const layout = random.chance(0.8) ? "pack" : "rules";
  const coreRange = layout === "pack" && random.chance(0.9) ? random.pick(PACK_CORE_RANGES) : undefined;
  const tree: Record<string, TreeEntry> = {};
  const rules = Array.from({ length: random.int(layout === "pack" ? 1 : 0, 5) }, () => {
    let id = ruleId(random, prefix);
    while (seen.has(id)) id = `${id}-${seen.size}`;
    seen.add(id);
    const rule = drawnRule(random, id);
    const broken = random.chance(0.05) ? mutatedRuleDocument(random, rule) : undefined;
    const file = `rules/${id}.rerail`;
    tree[`${path}/${file}`] = broken?.text ?? rule.text;
    if (layout === "pack") for (const [at, text] of Object.entries(rule.cases)) tree[`${path}/${at}`] = text;
    return { ...rule, on: random.chance(0.85), file, ...(broken === undefined ? {} : { mutation: broken.mutation }) };
  });
  if (layout === "pack") {
    const id = project.replace(/[^a-z0-9]+/giu, "-").toLowerCase();
    tree[`${path}/pack.json`] = jsonText(random, {
      format: "rerail.rule-pack/v1",
      id,
      name: id,
      category: "framework",
      covers: `Conventions of ${project}.`,
      reason: `matches ${project}`,
      match: { any: [{ files: [`${project}/**/*.ts`], label: `${project} sources` }] },
      rules: rules.map(rule => ({
        id: rule.id,
        document: rule.file,
        title: `Rule ${rule.id}`,
        group: "Conventions",
        on: rule.on,
        examples: { caught: { path: `src/x.${rule.language === "python" ? "py" : "ts"}`, text: rule.caught }, passes: { path: `src/x.${rule.language === "python" ? "py" : "ts"}`, text: rule.passes } },
      })),
    });
    const packageJson: Record<string, unknown> = { name: `${id}-rerail-rules`, version: "0.0.0", private: true, description: `Rules for ${project}.`, files: ["pack.json", "rules", "README.md"] };
    if (coreRange !== undefined) {
      packageJson.peerDependencies = { "@neralabs/rerail": coreRange };
      packageJson.peerDependenciesMeta = { "@neralabs/rerail": { optional: true } };
    }
    tree[`${path}/package.json`] = jsonText(random, packageJson);
  }
  tree[`${project}/src/index.ts`] = "export const a = 1;\n";
  return { pack: { path, layout, coreRange, rules }, tree };
}

/** A published pack entry, now and then with `folders` and `config`. */
function publishedEntry(random: Random, id: string, projects: readonly string[]): Record<string, unknown> {
  const entry: Record<string, unknown> = { id, version: random.pick(["0.1.9", "0.3.2", "1.0.0", "0.3.3-canary.4"]) };
  const folders = random.chance(0.3) ? random.subset(projects, 0.6).slice(0, 2) : [];
  if (folders.length > 0) entry.folders = folders;
  if (random.chance(0.2)) entry.config = { ceiling: random.int(5, 80) };
  return entry;
}

/** Breaks `entries`, or the text they are written in, one way. */
function brokenPacksFile(random: Random, entries: Record<string, unknown>[]): { text: string; why: PacksFileBreak; entries: unknown[] | undefined } {
  const why = random.pick<PacksFileBreak>([
    "not-json", "trailing-comma", "duplicate-key", "wrong-schema", "no-schema", "extra-key", "packs-not-list", "range-version",
    "path-outside", "backslash-path", "absolute-path", "listed-twice", "empty-folders", "config-not-object", "missing-folder",
    "control-character",
  ]);
  const document = (packs: unknown, extra: Record<string, unknown> = {}): string => jsonText(random, { schema: "rerail.packs/1", packs, ...extra });
  const changed = (change: (entry: Record<string, unknown>) => Record<string, unknown>): unknown[] => {
    const at = random.int(0, Math.max(0, entries.length - 1));
    return entries.length === 0 ? [change({ path: "web/.rerail" })] : entries.map((entry, index) => (index === at ? change(entry) : entry));
  };
  switch (why) {
    case "not-json": return { why, entries: undefined, text: document(entries).slice(0, -3) };
    case "trailing-comma": return { why, entries: undefined, text: `{ "schema": "rerail.packs/1", "packs": ${JSON.stringify(entries)}, }\n` };
    case "duplicate-key": return { why, entries: undefined, text: `{ "schema": "rerail.packs/1", "packs": [], "packs": ${JSON.stringify(entries)} }\n` };
    case "wrong-schema": return { why, entries, text: jsonText(random, { schema: "rerail.packs/2", packs: entries }) };
    case "no-schema": return { why, entries, text: jsonText(random, { packs: entries }) };
    case "extra-key": return { why, entries, text: document(entries, { channel: "next" }) };
    case "packs-not-list": return { why, entries: undefined, text: document({ web: entries }) };
    case "range-version": { const packs = [...entries, { id: "complexity", version: "^0.1.9" }]; return { why, entries: packs, text: document(packs) }; }
    case "path-outside": { const packs = changed(() => ({ path: "../outside/.rerail" })); return { why, entries: packs, text: document(packs) }; }
    case "backslash-path": { const packs = changed(() => ({ path: "web\\.rerail" })); return { why, entries: packs, text: document(packs) }; }
    case "absolute-path": { const packs = changed(() => ({ path: "/etc/.rerail" })); return { why, entries: packs, text: document(packs) }; }
    case "listed-twice": { const packs = entries.length === 0 ? [{ id: "react", version: "1.0.0" }, { id: "react", version: "1.0.1" }] : [...entries, entries[0]!]; return { why, entries: packs, text: document(packs) }; }
    case "empty-folders": { const packs = changed(entry => ({ ...entry, folders: [] })); return { why, entries: packs, text: document(packs) }; }
    case "config-not-object": { const packs = changed(entry => ({ ...entry, config: [1] })); return { why, entries: packs, text: document(packs) }; }
    case "missing-folder": { const packs = [...entries, { path: "gone/.rerail" }]; return { why, entries: packs, text: document(packs) }; }
    case "control-character": { const packs = changed(entry => ({ ...entry, folders: ["web\u0007"] })); return { why, entries: packs, text: document(packs) }; }
  }
}

/** The manifests a repository on 0.2.x may already hold: 0797 §2's core-only file, or one a teammate on 0.3 wrote. */
function drawnManifest(random: Random): Record<string, unknown> | undefined {
  if (random.chance(0.7)) return undefined;
  return random.pick<Record<string, unknown>>([
    { core: ">=0.2.1" },
    { core: ">=0.3.0" },
    { core: ">=0.3.2-0" },
    { core: ">=0.3.3-0" },
    { core: "^0.3.2-0" },
    { core: ">=0.3.2-0", channel: "next" },
    { core: ">=0.3.2-0", packs: [] },
    { core: "not a range" },
    { core: ">=0.3.2-0", owner: "someone" },
  ]);
}

/** One repository as 0.2.x left it, by `seed`. `prefix` starts every rule id. */
export function repositoryWorld(random: Random, seed: number, { prefix = "acme" }: { prefix?: string } = {}): RepositoryWorld {
  const tree: Record<string, TreeEntry> = { "README.md": "# A repository\n" };
  const seen = new Set<string>();
  const projects = random.shuffle(PROJECTS).slice(0, random.int(0, 3));
  const drawn = projects.map(project => drawnPack(random, project, prefix, seen));
  for (const { tree: files } of drawn) Object.assign(tree, files);
  const packs = drawn.map(({ pack }) => pack);
  const ownRules = random.chance(0.3) ? Array.from({ length: random.int(1, 3) }, () => {
    let id = ruleId(random, `${prefix}-own`);
    while (seen.has(id)) id = `${id}-${seen.size}`;
    seen.add(id);
    const rule = drawnRule(random, id);
    // A repository's own rule reads no cases folder: its tests are inline in 0.2.x's sense, or it has none.
    tree[`.rerail/rules/${id}.rerail`] = rule.text.split("\n.test")[0]!.trimEnd() + "\n";
    return rule;
  }) : [];
  // The entries: the pack folders, and published packs, in an order people chose.
  const entries: Record<string, unknown>[] = random.shuffle([
    ...packs.map(pack => {
      const entry: Record<string, unknown> = { path: pack.path };
      const project = pack.path.slice(0, -".rerail".length - 1);
      if (random.chance(0.25)) entry.folders = [project];
      return entry;
    }),
    ...random.subset(PUBLISHED, 0.2).map(id => publishedEntry(random, id, projects)),
  ]);
  let packsEntries: unknown[] | undefined;
  let packsBreak: PacksFileBreak | undefined;
  if (random.chance(0.92)) {
    if (random.chance(0.2)) {
      const broken = brokenPacksFile(random, entries);
      tree[".rerail/packs.json"] = broken.text;
      packsEntries = broken.entries;
      packsBreak = broken.why;
    } else {
      // Keys in the order a person or a tool wrote them.
      const ordered = entries.map(entry => Object.fromEntries(random.shuffle(Object.entries(entry))));
      tree[".rerail/packs.json"] = jsonText(random, random.chance(0.5) ? { schema: "rerail.packs/1", packs: ordered } : { packs: ordered, schema: "rerail.packs/1" });
      packsEntries = ordered;
    }
  }
  const manifest = drawnManifest(random);
  if (manifest !== undefined) tree[".rerail/rerail.json"] = jsonText(random, manifest);
  const ruleIds = [...packs.flatMap(pack => pack.rules.map(rule => rule.id)), ...ownRules.map(rule => rule.id)];
  return { seed, tree, packsEntries, packsBreak, manifest, packs, ownRules, ruleIds };
}
