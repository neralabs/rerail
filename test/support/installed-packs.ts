/**
 * Installs this repository's packs into the test file's Rerail home the way `rerail packs add <path>` does: npm links a
 * local directory into the prefix's `node_modules` and records it in the prefix's `package.json` as `file:<path>`.
 * Core ships no packs, so a test that needs one installs it.
 */
import { copyFileSync, cpSync, existsSync, mkdirSync, readFileSync, rmSync, statSync, symlinkSync, utimesSync, writeFileSync } from "node:fs";
import { dirname, isAbsolute, join } from "node:path";
import { defaultRerailHome, describeDeadlineMs, installedPacksPrefix, rulePackPackageOf, type ConversationRule } from "../../src/engine/index.js";
import type { PackStore } from "../../src/setup/index.js";
import { fixturesPath, repositoryPath } from "./oracles.js";
import { removeFolderSync } from "./platform/remove-folder.js";

/** The package `name` names, as `rerail packs add` reads it: a pack id is Rerail's own package, a package name itself. */
function packageNamed(name: string): string {
  const packageName = rulePackPackageOf(name);
  if (packageName === undefined) throw new Error(`${name} is neither a pack id nor a pack's package name`);
  return packageName;
}

/**
 * Writes `text` to `path` and leaves the file dated after its previous write, as npm leaves the files it writes: an
 * install takes npm far longer than one tick of the file clock (4 ms on some Linux kernels), while two writes here can
 * share a tick. An install that keeps every size (1.0.0 to 1.1.0) would then leave the catalog's stamp of the installed
 * packs, each file's time and size, as it was, and the catalog read before the install would come back.
 */
function writeDatedAfter(path: string, text: string): void {
  const previous = existsSync(path) ? statSync(path).mtimeMs : undefined;
  writeFileSync(path, text);
  if (previous === undefined || statSync(path).mtimeMs > previous) return;
  // A whole second later, so a file system that keeps whole seconds sees it too.
  const later = new Date(previous + 1000);
  utimesSync(path, later, later);
}

/** Sets or, with `spec` undefined, removes `packageName`'s entry in the prefix's `package.json` dependencies. */
function record(home: string, packageName: string, spec: string | undefined): void {
  const path = join(installedPacksPrefix(home), "package.json");
  const manifest = existsSync(path) ? JSON.parse(readFileSync(path, "utf8")) as { dependencies?: Record<string, string> } : {};
  const dependencies = { ...manifest.dependencies };
  if (spec === undefined) delete dependencies[packageName];
  else dependencies[packageName] = spec;
  writeDatedAfter(path, JSON.stringify({ ...manifest, dependencies }, null, 2));
}

/**
 * Links `directory` into `home`'s packs as package `name`: a pack id is Rerail's own `@neralabs/rerail-pack-<id>`, and a
 * package name (`rerail-pack-<id>`, `@<scope>/rerail-pack-<id>`) is itself. npm's record of it is `spec`: by default
 * `file:<directory>`, as `rerail packs add <folder>` leaves it; a version, as installing from the registry does.
 * Returns the installed path.
 */
export function installPackDirectory(directory: string, name: string, home: string = defaultRerailHome(), spec = `file:${directory}`): string {
  const packageName = packageNamed(name);
  const installed = join(installedPacksPrefix(home), "node_modules", packageName);
  mkdirSync(dirname(installed), { recursive: true });
  removeFolderSync(installed);
  symlinkSync(directory, installed, process.platform === "win32" ? "junction" : "dir");
  record(home, packageName, spec);
  return installed;
}

/**
 * A test's own limit for reading the shipped or installed packs cold, the python pack's rules among them: the
 * product's limit for that read (`describeDeadlineMs`, 5 minutes, decision 0771 §8) and a margin, 3 minutes on
 * Windows, whose runners read two to three times slower than Linux, 1 elsewhere. The test's limit sits above the
 * product's, so a read that runs out ends with the product's message rather than the test's timeout.
 */
export const COLD_PACK_READ_MS = describeDeadlineMs() + (process.platform === "win32" ? 180_000 : 60_000);

/** The version in the `package.json` of the pack in `directory`. */
export const versionOf = (directory: string): string => (JSON.parse(readFileSync(join(directory, "package.json"), "utf8")) as { version: string }).version;

/** Installs `packs/<id>` from this repository into `home` (the test file's Rerail home by default), as the registry would. */
export function installPack(id: string, home: string = defaultRerailHome()): string {
  const directory = repositoryPath("packs", id);
  return installPackDirectory(directory, id, home, versionOf(directory));
}

/** Removes an installed pack, a pack id naming Rerail's own package, as `rerail packs remove <package>` does. */
export function uninstallPack(name: string, home: string = defaultRerailHome()): void {
  const packageName = packageNamed(name);
  removeFolderSync(join(installedPacksPrefix(home), "node_modules", packageName));
  if (existsSync(join(installedPacksPrefix(home), "package.json"))) record(home, packageName, undefined);
}

/** Removes every pack installed in `home`: a test that installs packs leaves the next one a home without them. */
export function removeInstalledPacks(home: string = defaultRerailHome()): void {
  removeFolderSync(installedPacksPrefix(home));
}

/** The directory a `<package>@file:<directory>` spec names, or undefined for a spec of a version. */
export function fileSpecDirectory(spec: string): string | undefined {
  const at = spec.indexOf("@file:");
  return at === -1 ? undefined : spec.slice(at + "@file:".length);
}

/** A pack's rule as its pack.json lists it. */
interface PackRuleEntry {
  readonly id: string;
  readonly document: string;
  readonly parts?: readonly string[];
  readonly on?: boolean;
}

/** Keep the selected Python rules as shipped, plus enabled rules to exercise a large pack when requested. */
export function pythonPackOf(folder: string, ruleIds: readonly string[], enabled = 0): string {
  const python = repositoryPath("packs", "python");
  mkdirSync(join(folder, "rules"), { recursive: true });
  const pack = JSON.parse(readFileSync(join(python, "pack.json"), "utf8")) as { rules: PackRuleEntry[] };
  const extra = pack.rules.filter(rule => rule.on !== false).slice(0, enabled);
  const rules = pack.rules.filter(rule => ruleIds.includes(rule.id) || extra.includes(rule));
  writeFileSync(join(folder, "pack.json"), JSON.stringify({ ...pack, rules }));
  for (const file of ["package.json", ...rules.flatMap(rule => [rule.document, ...(rule.parts ?? [])])]) copyFileSync(join(python, file), join(folder, file));
  return folder;
}

/**
 * A copy in `copy` of the pack in `source` (its pack.json, package.json and rules) with each rule of `ruleIds` (every
 * rule, by default) as the JSON code rule it was before the pack shipped `.rerail`: its original, pinned at
 * docs/rule-syntax/packs/<pack>/originals/. A rule the pack already writes in JSON is kept as it is. A test whose
 * subject is a JSON rule's mechanics (copying a By Rerail rule, an older pack's rule form, an option's declared type)
 * takes its rule from here. Returns `copy`.
 */
export function withJsonRules(source: string, copy: string, ruleIds?: readonly string[]): string {
  for (const entry of ["pack.json", "package.json", "rules"]) cpSync(join(source, entry), join(copy, entry), { recursive: true });
  const manifest = join(copy, "pack.json");
  const pack = JSON.parse(readFileSync(manifest, "utf8")) as { id: string; rules: PackRuleEntry[] };
  const missing = ruleIds?.find(id => !pack.rules.some(rule => rule.id === id));
  if (missing !== undefined) throw new Error(`pack ${pack.id} has no rule ${missing}`);
  const rules = pack.rules.map(rule => {
    if (!rule.document.endsWith(".rerail") || (ruleIds !== undefined && !ruleIds.includes(rule.id))) return rule;
    for (const document of [rule.document, ...(rule.parts ?? [])]) rmSync(join(copy, document));
    const document = `rules/${rule.id}.json`;
    copyFileSync(repositoryPath("docs", "rule-syntax", "packs", pack.id, "originals", `${rule.id}.json`), join(copy, document));
    const { parts: _parts, ...entry } = rule;
    return { ...entry, document };
  });
  writeFileSync(manifest, JSON.stringify({ ...pack, rules }));
  return copy;
}

/**
 * Installs `packs/<id>` into `home` as {@link installPack} does, with each rule of `ruleIds` (every rule, by default) as
 * its JSON original ({@link withJsonRules}): the copy is kept in the home, so it goes with it. Returns the installed path.
 */
export function installJsonPack(id: string, ruleIds?: readonly string[], home: string = defaultRerailHome()): string {
  const copy = withJsonRules(repositoryPath("packs", id), join(home, "json-packs", id), ruleIds);
  return installPackDirectory(copy, id, home, versionOf(copy));
}

/**
 * A copy in `copy` of the pack in `source`, as one published for an earlier Rerail: its rule `ruleId`, a JSON code rule
 * as such a pack wrote it ({@link withJsonRules}), asks for the `print` token of Python 2's `print >>f, x`, which a
 * print statement implies and parsed files now leave out, so this Rerail loads the pack and does not run that rule.
 * Returns `copy`.
 */
export function withOlderTokenRule(source: string, copy: string, ruleId: string): string {
  withJsonRules(source, copy, [ruleId]);
  const path = join(copy, "rules", `${ruleId}.json`);
  const document = JSON.parse(readFileSync(path, "utf8")) as Record<string, unknown>;
  writeFileSync(path, JSON.stringify({
    ...document,
    clauses: [{
      id: "print-token",
      violation: { anchor: "witness.start", code: "PRINT", message: "never" },
      forbid: { ast: { language: "python", rule: { regex: "^print$", inside: { kind: "print_statement" } } } },
    }],
  }));
  return copy;
}

/**
 * A copy in `copy` of the pack in `source` that also ships the conversation rule `rule`, filed under group Git and
 * started as the rule's own document says (on, in its mode). Returns `copy`.
 */
export function withConversationRule(source: string, copy: string, rule: ConversationRule): string {
  for (const entry of ["pack.json", "package.json", "rules"]) cpSync(join(source, entry), join(copy, entry), { recursive: true });
  writeFileSync(join(copy, "rules", `${rule.id}.json`), JSON.stringify(rule));
  const manifest = join(copy, "pack.json");
  const pack = JSON.parse(readFileSync(manifest, "utf8")) as { rules: object[] };
  pack.rules.push({ id: rule.id, document: `rules/${rule.id}.json`, title: rule.title ?? rule.id, group: "Git" });
  writeFileSync(manifest, JSON.stringify(pack));
  return copy;
}

/**
 * A copy, under `root`, of the valid fixture pack as a third party publishes it: package `packageName`, pack id `id`,
 * each rule id `<id>-<rule>` (so it can clash with another pack only by its pack id), at `version` and, with `range`,
 * for those versions of core. Returns its folder.
 */
export function thirdPartyPack(root: string, packageName: string, id: string, version = "1.0.0", range?: string): string {
  const copy = join(root, packageName, version);
  cpSync(fixturesPath("packs", "valid"), copy, { recursive: true, filter: source => !source.includes("upstream") });
  const pack = JSON.parse(readFileSync(join(copy, "pack.json"), "utf8")) as { rules: { id: string }[] };
  const rules = pack.rules.map(rule => {
    const document = JSON.parse(readFileSync(join(copy, "rules", `${rule.id}.json`), "utf8")) as Record<string, unknown>;
    rmSync(join(copy, "rules", `${rule.id}.json`));
    writeFileSync(join(copy, "rules", `${id}-${rule.id}.json`), JSON.stringify({ ...document, id: `${id}-${rule.id}` }));
    return { ...rule, id: `${id}-${rule.id}`, document: `rules/${id}-${rule.id}.json` };
  });
  writeFileSync(join(copy, "pack.json"), JSON.stringify({ ...pack, id, name: `${packageName}'s ${id}`, rules }));
  const manifest = JSON.parse(readFileSync(join(copy, "package.json"), "utf8")) as Record<string, unknown>;
  const peerDependencies = range === undefined ? {} : { peerDependencies: { "@neralabs/rerail": range } };
  writeFileSync(join(copy, "package.json"), JSON.stringify({ ...manifest, name: packageName, version, repository: undefined, ...peerDependencies }));
  return copy;
}

/**
 * A `PackStore` on `home` that installs `<package>@<version>` by linking `folders[package]`, recorded as that version as
 * npm records a registry install, and `<package>@file:<folder>` from that folder, recorded as `file:<folder>`; it
 * records each install's and removal's arguments.
 */
export function linkingPackStore(home: string, folders: Readonly<Record<string, string>>): PackStore & { installs: string[][]; removes: string[][] } {
  const installs: string[][] = [];
  const removes: string[][] = [];
  return {
    home,
    installs,
    removes,
    fetch: async () => ({ fetched: [], problems: [], release: async () => {} }),
    async install(specs) {
      installs.push([...specs]);
      for (const spec of specs) {
        // A folder (`rerail packs add <folder>`) installs under the name its package.json gives, recorded as `file:`.
        if (isAbsolute(spec)) {
          installPackDirectory(spec, (JSON.parse(readFileSync(join(spec, "package.json"), "utf8")) as { name: string }).name, home);
          continue;
        }
        const at = spec.indexOf("@", 1);
        const name = spec.slice(0, at);
        const local = fileSpecDirectory(spec);
        const folder = local ?? folders[name];
        if (folder === undefined) throw new Error(`npm error code E404\nnpm error 404 Not Found - ${name}`);
        installPackDirectory(folder, name, home, local === undefined ? spec.slice(at + 1) : `file:${local}`);
      }
    },
    async remove(packageNames) {
      removes.push([...packageNames]);
      for (const packageName of packageNames) uninstallPack(packageName, home);
    },
  };
}
