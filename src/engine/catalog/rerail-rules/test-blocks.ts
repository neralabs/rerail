/**
 * The `.test` blocks of a `.rerail` file that read a fixture file that is not there (`.fixture "<path>" from "<file>"`,
 * a pack's `cases/`, which it does not publish), and the file without them, so the engine runs the rest: it reads
 * every block's fixtures before it runs any test, so one missing file would stop them all. `rules add` and `rules
 * test` skip the same tests (`addedRuleTests` in `rule-draft.ts`).
 */
import { existsSync } from "node:fs";
import { resolve } from "node:path";

/** A `.test` or `.fixtures` block of a `.rerail` file, by its lines (0-based, both ends included). */
interface Block {
  readonly kind: "test" | "fixtures";
  readonly name: string;
  /** The fixture sets a test names in `uses`. */
  readonly uses: readonly string[];
  readonly first: number;
  readonly last: number;
}

/** A `.fixture "<path>" from "<file>"` line: the quoted file, as written, and where it starts in the line. */
const FROM = /^\s*\.fixture\s+"(?:[^"\\\n]|\\.)*"\s+from\s+("(?:[^"\\\n]|\\.)*")/u;
const TEST = /^\s*\.test\s+(\S+)(?:\s+exactly)?(?:\s+uses\s+(.+?))?\s*$/u;
const FIXTURES = /^\s*\.fixtures\s+(\S+)\s*$/u;

/** The tests a file's missing fixture files keep from running, and the file without them. */
export interface SkippedTests {
  /** The names of the tests not run, in the file's order. */
  readonly tests: readonly string[];
  /** How many tests the file has. */
  readonly of: number;
  /** The fixture files they read that are not there, as written, once each. */
  readonly missing: readonly string[];
  /**
   * The file with the blocks of those tests, and of the fixture sets that read a missing file, blanked line for line
   * (the other tests' lines stay where they are), and every other fixture's file made absolute, against the file's
   * folder, so a copy of it runs anywhere. Undefined when every test is skipped.
   */
  readonly rest: string | undefined;
}

/**
 * The tests of the `.rerail` text `source`, in the folder `folder`, that read a fixture file that is not there,
 * directly or through a fixture set they use; undefined when every fixture file is there. A file name whose escapes
 * are not JSON's (`"b\q.py"`) is left to the engine, whose test run names it.
 */
export function skippedTests(source: string, folder: string): SkippedTests | undefined {
  const lines = source.split("\n");
  const blocks = blocksOf(lines);
  const missingIn = new Map(blocks.map(block => [block, fixtureFiles(lines, block).filter(file => !existsSync(resolve(folder, file)))]));
  const missingSets = new Set(blocks.filter(block => block.kind === "fixtures" && missingIn.get(block)!.length > 0).map(block => block.name));
  const tests = blocks.filter(block => block.kind === "test");
  const skipped = tests.filter(test => missingIn.get(test)!.length > 0 || test.uses.some(set => missingSets.has(set)));
  if (skipped.length === 0 && missingSets.size === 0) return undefined;
  const missing = [...new Set([...missingIn.values()].flat())];
  const dropped = [...skipped, ...blocks.filter(block => block.kind === "fixtures" && missingSets.has(block.name))];
  const rest = skipped.length === tests.length ? undefined : restOf(lines, dropped, folder);
  return { tests: skipped.map(test => test.name), of: tests.length, missing, rest };
}

/** `lines` with the blocks `dropped` blanked, and every fixture's file left made absolute against `folder`. */
function restOf(lines: readonly string[], dropped: readonly Block[], folder: string): string {
  return lines.map((line, at) => {
    if (dropped.some(block => at >= block.first && at <= block.last)) return "";
    const quoted = FROM.exec(line)?.[1];
    const file = quoted === undefined ? undefined : parsed(quoted);
    if (file === undefined) return line;
    const start = line.lastIndexOf(quoted!);
    return `${line.slice(0, start)}${JSON.stringify(resolve(folder, file))}${line.slice(start + quoted!.length)}`;
  }).join("\n");
}

/** The files `block`'s `.fixture … from` lines read, as written. */
function fixtureFiles(lines: readonly string[], block: Block): string[] {
  return lines.slice(block.first, block.last + 1).flatMap(line => {
    const quoted = FROM.exec(line)?.[1];
    const file = quoted === undefined ? undefined : parsed(quoted);
    return file === undefined ? [] : [file];
  });
}

/** The `.test` and `.fixtures` blocks of `lines`, each to its `.end`; a fenced fixture's text never ends one. */
function blocksOf(lines: readonly string[]): Block[] {
  const blocks: Block[] = [];
  let open: Omit<Block, "last"> | undefined;
  let fenced = false;
  lines.forEach((line, at) => {
    if (open === undefined) {
      open = opened(line, at);
      fenced = open !== undefined && odd(line);
      return;
    }
    if (!fenced && line.trim() === ".end") {
      blocks.push({ ...open, last: at });
      open = undefined;
      return;
    }
    if (odd(line)) fenced = !fenced;
  });
  return blocks;
}

/** The block `line` (at `at`) opens, if it opens one. */
function opened(line: string, at: number): Omit<Block, "last"> | undefined {
  const test = TEST.exec(line);
  if (test !== null) return { kind: "test", name: test[1]!, uses: test[2]?.split(",").map(set => set.trim()).filter(Boolean) ?? [], first: at };
  const set = FIXTURES.exec(line);
  return set === null ? undefined : { kind: "fixtures", name: set[1]!, uses: [], first: at };
}

/** Whether `line` holds an odd number of fences (```), so it opens or closes one. */
function odd(line: string): boolean {
  return (line.split("```").length - 1) % 2 === 1;
}

/** A quoted file name's text; undefined where its escapes are not JSON's. */
function parsed(quoted: string): string | undefined {
  try {
    return JSON.parse(quoted) as string;
  } catch {
    return undefined;
  }
}
