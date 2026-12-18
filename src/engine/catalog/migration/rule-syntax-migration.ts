/**
 * The repository's `.rerail` rule files ported to the rule language of the Rerail that runs (Decisions 0797 §3, 0798):
 * the files of `.rerail/rules/` and of the `path` packs its configuration lists, each checked by this Rerail's engine as
 * it is, ported where the engine refuses a 0.2 construct (`migrateRerailSource`), and the port checked again.
 *
 * A rule's own `.test` blocks are what says it still finds what it found: they were written for the Rerail it was
 * written for. A rule this engine loads but whose tests fail finds other things now; it is not stamped as written for
 * this engine, and the migration says which tests fail and how. A port is written only when this engine loads it and
 * its tests pass. Nothing here writes into the repository: the port of a file is checked in a scratch copy of the
 * rule files it includes; external fixture inputs still read the repository's original files.
 */
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative, resolve, sep } from "node:path";
import { removeWithRetry } from "../../file-replace.js";
import { loadNativeBinding, type NativeRrTestResult } from "../../native/native.js";
import { describeRerailPolicies, type RrDescription } from "../../rr/rr-runner.js";
import { checkoutRealpath, physicalPath } from "../checkout-control.js";
import { parseDeclaredPacks, PACKS_FILE, readPacksFile, type DeclaredPack } from "../packs-file/packs-file.js";
import { REPOSITORY_MANIFEST_FILE } from "../repository-rules/repository-manifest.js";
import { treeConfiguration } from "../repository-rules/tree-configuration.js";
import { coreRerailLibrary } from "../rerail-rules/created-rerail-rule.js";
import { RERAIL_DOCUMENT_EXTENSION } from "../rerail-rules/rerail-rule.js";
import { worktreeRulesDirectory } from "../worktree-pack.js";
import {
  migrateRerailSource,
  rerailSignatures,
  rerailIncludes,
  rerailPolicyId,
  rerailSourceWithFixturePaths,
  type RerailSourceMigration,
} from "./rerail-source-migration.js";

/** What the migration does with one `.rerail` file. */
export interface RuleFilePort {
  /** The file, absolute. */
  readonly path: string;
  /** The file, relative to the repository's top level, with `/`. */
  readonly file: string;
  /** A policy (it states `.policy`), or a library a policy includes. */
  readonly kind: "policy" | "library";
  /** A policy's rule id; a library's file. */
  readonly id: string;
  /** `rewrite`: `text` is written. `keep`: nothing to do. `refuse`: the file stays, and `reason` says why. */
  readonly outcome: "rewrite" | "keep" | "refuse";
  /** The file as it is written when `outcome` is `rewrite`; as it is otherwise. */
  readonly text: string;
  readonly reason?: string;
  readonly fix?: string;
}

/** What a policy's tests and loading say on this engine. */
interface Checked {
  readonly description: RrDescription;
  readonly failed: readonly NativeRrTestResult[];
  /** Why its `.test` blocks could not run, when they could not. */
  readonly unrun: string | undefined;
}

const PORT_FIX = "Port it by hand with the table of changes in docs/writing-rules.md (\"Engine version header and migrating 0.2.x .rerail rules to 0.3.0\"), then run rerail rules test on it.";

/** Every `.rerail` file under `folder` (its subfolders too when `deep`), sorted; none when it is not a folder. */
function rerailFilesIn(folder: string, deep: boolean): string[] {
  let entries;
  try {
    entries = readdirSync(folder, { withFileTypes: true });
  } catch {
    return [];
  }
  return entries.flatMap(entry => {
    const path = join(folder, entry.name);
    if (entry.isFile() && entry.name.endsWith(RERAIL_DOCUMENT_EXTENSION)) return [path];
    return deep && entry.isDirectory() ? rerailFilesIn(path, true) : [];
  }).sort();
}

/**
 * The folders of the `path` packs the repository lists, in `.rerail/rerail.json` or `.rerail/packs.json`, and why a
 * file's list could not be read. Each file is read on its own, so a configuration Rerail refuses as a whole (both files
 * listing packs, as an interrupted move leaves them; a listed folder missing) still names every pack either lists: the
 * migration ports the same files whichever step runs first.
 */
function repositoryPackFolders(root: string, coreVersion: string): { folders: string[]; problems: string[] } {
  const folders = new Set<string>();
  const problems: string[] = [];
  const configuration = treeConfiguration(root, undefined, coreVersion, { anyCore: true });
  for (const pack of configuration.packs?.packs ?? []) if (pack.kind === "repository") folders.add(pack.path);
  if (configuration.problem !== undefined) {
    const lists: [string, () => DeclaredPack[] | undefined][] = [
      [PACKS_FILE, () => readPacksFile(root)],
      [REPOSITORY_MANIFEST_FILE, () => {
        const text = readTextOrUndefined(join(root, REPOSITORY_MANIFEST_FILE));
        const entries = text === undefined ? undefined : (JSON.parse(text) as { packs?: unknown }).packs;
        return Array.isArray(entries) ? parseDeclaredPacks(entries as Record<string, unknown>[], REPOSITORY_MANIFEST_FILE, { following: true }) : undefined;
      }],
    ];
    for (const [file, read] of lists) {
      try {
        for (const pack of read() ?? []) if (pack.kind === "repository") folders.add(pack.path);
      } catch (error) {
        problems.push(`${file}: ${error instanceof Error ? error.message : String(error)}`);
      }
    }
  }
  return { folders: [...folders], problems };
}

/**
 * The repository's own `.rerail` files, as Rerail reads them: directly in `.rerail/rules/`, and in each `path` pack its
 * configuration lists directly in the pack's folder and anywhere under its `rules/` and `lib/`; then each file those
 * include by a path beside them. Rerail's own libraries (`#include "tsx/react.rerail"`) are not the repository's.
 * `problems`: the configuration files whose pack list could not be read, so whose packs' files are not listed.
 */
export function repositoryRerailFiles(root: string, coreVersion: string): { files: string[]; problems: string[] } {
  const found = new Set(rerailFilesIn(worktreeRulesDirectory(root), false));
  const { folders, problems } = repositoryPackFolders(root, coreVersion);
  for (const path of folders) {
    const folder = join(root, path);
    for (const path of [...rerailFilesIn(folder, false), ...rerailFilesIn(join(folder, "rules"), true), ...rerailFilesIn(join(folder, "lib"), true)]) found.add(path);
  }
  const library = coreRerailLibrary();
  const queue = [...found];
  while (queue.length > 0) {
    const path = queue.pop()!;
    const text = readTextOrUndefined(path);
    if (text === undefined) continue;
    for (const include of rerailIncludes(text)) {
      // `#include` reads Rerail's own library first, then the file beside.
      if (existsSync(join(library, include))) continue;
      const beside = resolve(dirname(path), include);
      if (found.has(beside) || !inside(root, beside) || !existsSync(beside)) continue;
      found.add(beside);
      queue.push(beside);
    }
  }
  return { files: [...found].sort(), problems };
}

function readTextOrUndefined(path: string): string | undefined {
  try {
    return readFileSync(path, "utf8");
  } catch {
    return undefined;
  }
}

function inside(root: string, path: string): boolean {
  const rel = relative(root, path);
  return rel !== "" && !rel.startsWith("..") && !rel.startsWith(sep);
}

/**
 * The column types of the relations Rerail's library declares in `file` (a path in it) and the files it includes, and
 * of its core, which every rule reads: memoised per library file, as many rules include the same.
 */
function librarySignatures(library: string, file: string, into: Map<string, readonly string[]>, read: Map<string, Map<string, string[]> | null>, seen = new Set<string>()): void {
  if (seen.has(file)) return;
  seen.add(file);
  let signatures = read.get(file);
  if (signatures === undefined) {
    const text = readTextOrUndefined(join(library, file));
    signatures = text === undefined ? null : rerailSignatures(text);
    if (text !== undefined) {
      const inherited = new Map<string, readonly string[]>();
      for (const include of rerailIncludes(text)) librarySignatures(library, include, inherited, read, seen);
      for (const [name, types] of inherited) if (!signatures!.has(name)) signatures!.set(name, [...types]);
    }
    read.set(file, signatures);
  }
  for (const [name, types] of signatures ?? []) if (!into.has(name)) into.set(name, types);
}

/**
 * The port of each file, from its text: with the relations the repository's files it includes declare (never taken
 * for the engine's), and the column types Rerail's core and the libraries it includes declare.
 */
function portsOf(texts: ReadonlyMap<string, string>): Map<string, RerailSourceMigration> {
  const library = coreRerailLibrary();
  const read = new Map<string, Map<string, string[]> | null>();
  const out = new Map<string, RerailSourceMigration>();
  for (const [path, text] of texts) {
    const declaredElsewhere = new Set<string>();
    const signatures = new Map<string, readonly string[]>();
    const local = rerailIncludes(text).map(include => ({ include, from: path }));
    const visited = new Set<string>();
    while (local.length > 0) {
      const { include, from } = local.pop()!;
      if (existsSync(join(library, include))) {
        librarySignatures(library, include, signatures, read);
        continue;
      }
      const beside = resolve(dirname(from), include);
      const included = texts.get(beside);
      if (included === undefined || visited.has(beside)) continue;
      visited.add(beside);
      for (const [name, types] of rerailSignatures(included)) {
        declaredElsewhere.add(name);
        signatures.set(name, types);
      }
      local.push(...rerailIncludes(included).map(include => ({ include, from: beside })));
    }
    librarySignatures(library, "core.rerail", signatures, read);
    out.set(path, migrateRerailSource(text, { declaredElsewhere, signatures }));
  }
  return out;
}

/** Repository rule discovery using text alone: no native compiler, rule tests, scratch tree or writes. */
export function ruleSyntaxDiscovery(root: string, coreVersion: string): { readonly files: number; readonly needingPort: number } {
  const paths = repositoryRerailFiles(root, coreVersion).files;
  const texts = new Map(paths.flatMap(path => {
    const text = readTextOrUndefined(path);
    return text === undefined ? [] : [[path, text] as const];
  }));
  const needingPort = [...portsOf(texts)].filter(([path, port]) => port.source !== texts.get(path) || port.gaps.length > 0 || port.differences.length > 0).length;
  return { files: paths.length, needingPort };
}

/**
 * Materialize only rule files and their local includes. Rebase `.fixture … from` literals to the original inputs,
 * including inputs outside the repository, rather than copying unrelated checkout files or making privileged links.
 */
function scratchCopy(root: string, scratch: string, replaced: ReadonlyMap<string, string>): void {
  for (const [path, text] of replaced) {
    const target = join(scratch, relative(root, path));
    mkdirSync(dirname(target), { recursive: true });
    writeFileSync(target, rerailSourceWithFixturePaths(text, fixture => resolve(dirname(path), fixture)));
  }
}

/** The `.test` results of `paths` by this engine, by each file's real path; throws for a file whose tests cannot run. */
function testResults(paths: readonly string[]): Map<string, NativeRrTestResult[]> {
  const results = JSON.parse(loadNativeBinding().CodeRuleDslRuntime.testRr(JSON.stringify(paths), null)) as NativeRrTestResult[];
  const out = new Map<string, NativeRrTestResult[]>(paths.map(path => [checkoutRealpath(path), []]));
  for (const result of results) out.get(checkoutRealpath(result.file))?.push(result);
  return out;
}

/**
 * Each policy of `paths` described, and its `.test` blocks run by this engine, keyed by path: all in one run, or, when
 * a file's tests cannot run, file by file, so that file alone says why.
 */
async function check(paths: readonly string[]): Promise<Map<string, Checked>> {
  const out = new Map<string, Checked>();
  if (paths.length === 0) return out;
  const descriptions = await describeRerailPolicies([...paths]);
  const loaded = paths.filter((_, index) => descriptions[index]!.ok);
  let together: Map<string, NativeRrTestResult[]> | undefined;
  try {
    together = loaded.length === 0 ? new Map() : testResults(loaded);
  } catch {
    together = undefined;
  }
  for (const [index, path] of paths.entries()) {
    const description = descriptions[index]!;
    if (!description.ok) {
      out.set(path, { description, failed: [], unrun: undefined });
      continue;
    }
    try {
      const results = together?.get(checkoutRealpath(path)) ?? testResults([path]).get(checkoutRealpath(path)) ?? [];
      out.set(path, { description, failed: results.filter(result => result.status !== "pass"), unrun: undefined });
    } catch (error) {
      // A test whose fixture is not there (a cases folder left out of Git) stops every test of the file.
      out.set(path, { description, failed: [], unrun: error instanceof Error ? error.message : String(error) });
    }
  }
  return out;
}

function failures(failed: readonly NativeRrTestResult[]): string {
  return failed.map(result => `${result.test} (line ${result.line}): ${result.failures.join("; ") || `found ${result.findings.join(", ") || "nothing"}`}`).join(" | ");
}

function errorOf(description: RrDescription): string {
  return description.ok ? "" : description.error;
}

/** `changes` and `differences` in words, for a rewritten file's reason. */
function said(port: RerailSourceMigration): string {
  const changed = port.changes.map(change => `line ${change.line}: ${change.description}`);
  const differ = port.differences.map(difference => `line ${difference.line}: ${difference.reason}`);
  return [...changed, ...differ.length === 0 ? [] : [`It may find other things than on Rerail 0.2: ${differ.join("; ")}`]].join(". ");
}

function refusalReasonFor(entry: RuleFilePort, blocked: readonly RuleFilePort[], ported: ReadonlyMap<string, string>): string {
  if (entry.kind === "policy") {
    const unported = blocked.filter(other => !ported.has(other.path));
    if (unported.length > 0) {
      return `it includes a library that cannot be ported: ${unported.map(other => `${other.file} (${other.reason ?? "cannot be ported"})`).join("; ")}. It is left unstamped.`;
    }
  }
  return `its port shares a changed library with files that cannot be ported: ${blocked.map(other => other.file).join(", ")}.`;
}

/**
 * What porting the repository at `root` to this Rerail's rule language does to each of its `.rerail` files, checked by
 * this engine; nothing is written.
 */
export async function planRuleSyntaxPorts(root: string, coreVersion: string): Promise<RuleFilePort[]> {
  const { files: paths, problems } = repositoryRerailFiles(root, coreVersion);
  const texts = new Map<string, string>();
  const unreadable: RuleFilePort[] = problems.map(problem => {
    const file = problem.slice(0, problem.indexOf(":"));
    return { path: join(root, file), file, kind: "library", id: file, outcome: "refuse", text: "", reason: `its pack list cannot be read, so the .rerail files of the packs it lists are not ported: ${problem.slice(file.length + 2)}`, fix: "Correct the file (rerail config check names what is wrong), then run rerail migrate again." };
  });
  for (const path of paths) {
    const raw = readFileSync(path);
    const text = raw.toString("utf8");
    if (!Buffer.from(text, "utf8").equals(raw)) {
      unreadable.push({ path, file: relative(root, path).split(sep).join("/"), kind: "library", id: relative(root, path).split(sep).join("/"), outcome: "refuse", text, reason: "it is not UTF-8 text, so it is left as it is." });
      continue;
    }
    texts.set(path, text);
  }
  const ports = portsOf(texts);
  const policies = [...texts].filter(([, text]) => rerailPolicyId(text) !== undefined).map(([path]) => path);
  const asIs = await check(policies);

  // Check the complete proposed texts, including headers, with includes resolved from each including file.
  const ported = new Map([...ports].filter(([path, port]) => port.gaps.length === 0 && port.source !== texts.get(path)).map(([path, port]) => [path, port.source] as const));
  const dependencies = new Map<string, Set<string>>();
  const library = coreRerailLibrary();
  for (const policy of policies) {
    const seen = new Set<string>([policy]);
    const queue = [policy];
    while (queue.length > 0) {
      const from = queue.pop()!;
      for (const include of rerailIncludes(texts.get(from) ?? "")) {
        if (existsSync(join(library, include))) continue;
        const beside = resolve(dirname(from), include);
        if (seen.has(beside) || !texts.has(beside)) continue;
        seen.add(beside);
        queue.push(beside);
      }
    }
    seen.delete(policy);
    dependencies.set(policy, seen);
  }
  const includesOf = (path: string): readonly string[] => [...dependencies.get(path) ?? []];
  const touched = policies.filter(path => ported.has(path) || includesOf(path).some(include => ported.has(include)));
  let afterPort = new Map<string, Checked>();
  let portTree: string | undefined;
  if (touched.length > 0) {
    let scratch: string | undefined;
    try {
      scratch = mkdtempSync(join(tmpdir(), "rerail-rule-port-"));
      portTree = physicalPath(scratch);
      scratchCopy(root, portTree, new Map([...texts].map(([path, text]) => [path, ported.get(path) ?? text])));
      const tree = portTree;
      const checked = await check(touched.map(path => join(tree, relative(root, path))));
      afterPort = new Map(touched.map(path => [path, checked.get(join(tree, relative(root, path)))!] as const));
    } finally {
      if (scratch !== undefined) await removeWithRetry(scratch);
    }
  }

  const out: RuleFilePort[] = [...unreadable];
  const verdicts = new Map<string, RuleFilePort["outcome"]>();
  for (const path of policies) {
    const text = texts.get(path)!;
    const port = ports.get(path)!;
    const now = asIs.get(path)!;
    const file = relative(root, path).split(sep).join("/");
    const id = now.description.ok ? now.description.id : rerailPolicyId(text)!;
    const base = { path, file, kind: "policy" as const, id };
    const verdict = ((): RuleFilePort => {
      if (now.description.ok) {
        if (now.failed.length > 0) {
          return { ...base, outcome: "refuse", text, reason: `Rerail ${coreVersion} loads it, but ${now.failed.length} of its .test blocks fail, so it finds other things than its tests say: ${failures(now.failed)}. ${said({ ...port, changes: [] })} It is not marked as written for this Rerail.`, fix: "Compare the tests' expectations with what the rule finds now (rerail rules test <file>), correct the rule or the tests, then run rerail migrate again." };
        }
        if (port.gaps.length > 0) return { ...base, outcome: "refuse", text, reason: `It loads, but has no safe automatic port: ${port.gaps.map(gap => `line ${gap.line}: ${gap.reason}`).join("; ")}. It is left unstamped.`, fix: PORT_FIX };
        if (now.unrun !== undefined) return { ...base, outcome: "refuse", text, reason: `Its .test blocks could not run: ${now.unrun}. ${said({ ...port, changes: [] })}`, fix: "Restore its fixtures and run rerail rules test <file>, then run rerail migrate again." };
        if (!touched.includes(path)) return { ...base, outcome: "keep", text, ...port.differences.length === 0 ? {} : { reason: said(port) } };
      }
      const error = errorOf(now.description);
      if (/requires Rerail engine/u.test(error)) return { ...base, outcome: "refuse", text, reason: `it is written for a later Rerail than ${coreVersion}: ${error}`, fix: "Run rerail update." };
      if (port.gaps.length > 0) {
        return { ...base, outcome: "refuse", text, reason: `Rerail ${coreVersion} cannot load it (${error}), and it uses what has no automatic port: ${port.gaps.map(gap => `line ${gap.line}: ${gap.reason}`).join("; ")}.`, fix: PORT_FIX };
      }
      const after = afterPort.get(path);
      if (after === undefined) return { ...base, outcome: "refuse", text, reason: `Rerail ${coreVersion} cannot load it: ${error}.`, fix: PORT_FIX };
      if (!after.description.ok) return { ...base, outcome: "refuse", text, reason: `Rerail ${coreVersion} cannot load it (${error}), nor its automatic port (${errorOf(after.description)}).`, fix: PORT_FIX };
      if (after.failed.length > 0) return { ...base, outcome: "refuse", text, reason: `Rerail ${coreVersion} cannot load it (${error}); its automatic port loads, but ${after.failed.length} of its .test blocks fail: ${failures(after.failed)}.`, fix: PORT_FIX };
      if (after.unrun !== undefined) return { ...base, outcome: "refuse", text, reason: `Its port's .test blocks could not run: ${after.unrun}.`, fix: "Restore its fixtures and run rerail rules test <file>, then run rerail migrate again." };
      const untested = after.description.tests === 0 ? " It has no .test blocks, so nothing shows the port finds what the rule found." : "";
      return { ...base, outcome: port.source === text ? "keep" : "rewrite", text: port.source, reason: `${now.description.ok ? "" : `Rerail ${coreVersion} cannot load it as it is (${error}). `}${said(port)}.${untested}` };
    })();
    verdicts.set(path, verdict.outcome);
    // Candidate diagnostics must name the person's files, not a random scratch tree already removed above.
    out.push(portTree !== undefined && verdict.reason?.includes(portTree)
      ? { ...verdict, reason: verdict.reason.replaceAll(portTree, root) }
      : verdict);
  }

  // A library is ported when it changes and every policy that includes it is; else it stays.
  for (const [path, text] of texts) {
    if (policies.includes(path)) continue;
    const port = ports.get(path)!;
    const file = relative(root, path).split(sep).join("/");
    const base = { path, file, kind: "library" as const, id: file };
    const users = policies.filter(policy => includesOf(policy).includes(path));
    if (port.gaps.length > 0) {
      out.push({ ...base, outcome: "refuse", text, reason: `it uses what has no automatic port to Rerail ${coreVersion}: ${port.gaps.map(gap => `line ${gap.line}: ${gap.reason}`).join("; ")}.`, fix: PORT_FIX });
    } else if (port.source === text) {
      out.push({ ...base, outcome: "keep", text });
    } else if (users.length > 0 && users.every(user => verdicts.get(user) === "rewrite" || verdicts.get(user) === "keep")) {
      out.push({ ...base, outcome: "rewrite", text: port.source, reason: said(port) });
    } else {
      out.push({ ...base, outcome: "refuse", text, reason: users.length === 0 ? "no rule file includes it, so its port cannot be checked." : `a rule file that includes it cannot be ported: ${users.filter(user => verdicts.get(user) === "refuse").map(user => relative(root, user).split(sep).join("/")).join(", ")}.`, fix: PORT_FIX });
    }
  }
  // A refused library (whether refused for its own semantic hazards or because another consumer of a changed library
  // failed) prevents every direct or transitive consumer policy from being stamped or rewritten, and a refused policy
  // prevents any changed library it includes from being partially ported underneath it.
  let propagated: boolean;
  do {
    propagated = false;
    for (const [index, entry] of out.entries()) {
      if (entry.outcome === "refuse") continue;
      const blocked = entry.kind === "policy"
        ? out.filter(other => other.kind === "library" && other.outcome === "refuse" && includesOf(entry.path).includes(other.path))
        : entry.outcome === "rewrite" ? out.filter(other => other.kind === "policy" && other.outcome === "refuse" && includesOf(other.path).includes(entry.path)) : [];
      if (blocked.length === 0) continue;
      out[index] = { ...entry, outcome: "refuse", text: texts.get(entry.path)!, reason: refusalReasonFor(entry, blocked, ported), fix: PORT_FIX };
      propagated = true;
    }
  } while (propagated);
  return out.sort((a, b) => a.file.localeCompare(b.file));
}
