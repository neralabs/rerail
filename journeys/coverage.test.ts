/**
 * The coverage check: every journey file is declared in the manifest, and every command, skill, slash command, route,
 * host and situation the product ships is covered by a journey or exempt with a reason. It runs in every PR's
 * `npm test`, so a new item with no journey fails CI instead of shipping untested.
 */
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { EXEMPT } from "./exemptions.js";
import { COMMAND_CASES } from "./checks/commands.js";
import { JOURNEYS, type Covers } from "./manifest.js";
import { REVIEWED_JOURNEYS } from "./review/steps.js";
import { cliCommands, hosts, routes, skills, slashCommands } from "./support/inventories.js";
import { KNOWN_BUGS } from "./support/known-bugs.js";
import { situations } from "./support/situations.js";

const JOURNEYS_DIR = dirname(fileURLToPath(import.meta.url));

/** Each inventory, by the `Covers` field that names its items. */
const INVENTORIES: { [K in keyof Covers]-?: () => string[] } = {
  commands: cliCommands,
  skills,
  slashCommands,
  routes,
  hosts,
  situations,
};
const KINDS = Object.keys(INVENTORIES) as (keyof Covers)[];

/** The `*.journey.ts` files under `journeys/`, relative to it with `/` separators. */
function journeyFiles(directory: string = JOURNEYS_DIR): string[] {
  return readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) return entry.name === "node_modules" ? [] : journeyFiles(path);
    return entry.name.endsWith(".journey.ts") ? [relative(JOURNEYS_DIR, path).split("\\").join("/")] : [];
  });
}

/** The commands a `COMMAND_CASES` entry covers: one with a `run` or a `coveredBy`, not an exempt one. */
function coveredCommandCases(): string[] {
  return Object.entries(COMMAND_CASES).filter(([, each]) => !("exempt" in each)).map(([key]) => key);
}

function coveredBy(kind: keyof Covers): Set<string> {
  const items = new Set(JOURNEYS.flatMap((journey) => journey.covers[kind] ?? []));
  if (kind === "commands") for (const key of coveredCommandCases()) items.add(key);
  return items;
}

describe("the journeys' manifest", () => {
  it("has exactly one entry for each journey file, and no entry for a file that is missing", () => {
    const files = journeyFiles();
    const declared = JOURNEYS.map((journey) => journey.file);
    expect(files.filter((file) => declared.filter((each) => each === file).length === 0), "journey files with no JOURNEYS entry").toEqual([]);
    expect(declared.filter((file) => !files.includes(file)), "JOURNEYS entries whose file does not exist").toEqual([]);
    expect(declared.filter((file, index) => declared.indexOf(file) !== index), "files with more than one JOURNEYS entry").toEqual([]);
    expect(JOURNEYS.map((journey) => journey.id).filter((id, index, ids) => ids.indexOf(id) !== index), "ids used twice").toEqual([]);
  });

  it("puts each journey's file under the folder of its tier", () => {
    const wrong = JOURNEYS.filter((journey) => journey.tier === "agent" !== journey.file.startsWith("agent/")).map((journey) => `${journey.id}: ${journey.tier} in ${journey.file}`);
    expect(wrong).toEqual([]);
  });

  // The flows are the user stories the review shows; a check is never reviewed (README.md, "The two suites").
  it("reviews the flows and only them, in the manifest's order", () => {
    expect(REVIEWED_JOURNEYS.map((journey) => journey.id)).toEqual(JOURNEYS.filter((journey) => journey.suite === "flow").map((journey) => journey.id));
  });

  it("keeps each scripted flow in flows/ and each scripted check in checks/", () => {
    const folder = { flow: "flows/", check: "checks/" } as const;
    const wrong = JOURNEYS.filter((journey) => journey.tier === "scripted" && !journey.file.startsWith(folder[journey.suite])).map((journey) => `${journey.id}: a ${journey.suite} in ${journey.file}`);
    expect(wrong).toEqual([]);
  });
});

describe("what the journeys cover", () => {
  for (const kind of KINDS) {
    it(`covers or exempts every item of the ${kind} inventory`, () => {
      const covered = coveredBy(kind);
      const exempt = EXEMPT[kind];
      const uncovered = INVENTORIES[kind]().filter((item) => !covered.has(item) && !(item in exempt));
      expect(uncovered, `${kind} no journey covers and no EXEMPT entry excuses; add the item to the \`covers\` of a journey that exercises it, or exempt it with a reason`).toEqual([]);
    });

    it(`names nothing the ${kind} inventory lacks, in a journey's covers or in EXEMPT`, () => {
      const inventory = new Set(INVENTORIES[kind]());
      const stale = [
        ...JOURNEYS.flatMap((journey) => (journey.covers[kind] ?? []).filter((item) => !inventory.has(item)).map((item) => `${journey.id} covers "${item}"`)),
        ...Object.keys(EXEMPT[kind]).filter((item) => !inventory.has(item)).map((item) => `EXEMPT ${kind} "${item}"`),
      ];
      expect(stale, `stale claims about ${kind}`).toEqual([]);
    });
  }

  it("has a reason for every exemption, and no item both covered and exempt", () => {
    const blank = KINDS.flatMap((kind) => Object.entries(EXEMPT[kind]).filter(([, reason]) => reason.trim() === "").map(([item]) => `${kind} "${item}"`));
    expect(blank, "exemptions without a reason").toEqual([]);
    const both = KINDS.flatMap((kind) => {
      const covered = new Set(JOURNEYS.flatMap((journey) => journey.covers[kind] ?? []));
      return Object.keys(EXEMPT[kind]).filter((item) => covered.has(item)).map((item) => `${kind} "${item}"`);
    });
    expect(both, "items a journey covers and EXEMPT also excuses").toEqual([]);
  });

  it("covers every skill and slash command in an agent-tier journey, or exempts it", () => {
    for (const kind of ["skills", "slashCommands"] as const) {
      const byAgent = new Set(JOURNEYS.filter((journey) => journey.tier === "agent").flatMap((journey) => journey.covers[kind] ?? []));
      const missing = INVENTORIES[kind]().filter((item) => !byAgent.has(item) && !(item in EXEMPT[kind]));
      expect(missing, `${kind} no agent-tier journey covers and no EXEMPT entry excuses`).toEqual([]);
    }
  });

  it("names a journey that exists wherever a command case says it is covered by one", () => {
    const ids = new Set(JOURNEYS.map((journey) => journey.id));
    const unknown = Object.entries(COMMAND_CASES).flatMap(([key, each]) => ("coveredBy" in each && !ids.has(each.coveredBy) ? [`${key}: ${each.coveredBy}`] : []));
    expect(unknown).toEqual([]);
  });
});

describe("the known bugs", () => {
  it("lists in KNOWN_BUGS every issue a journey's knownBug call names", () => {
    const called = journeyFiles().flatMap((file) => [...readFileSync(join(JOURNEYS_DIR, file), "utf8").matchAll(/\bknownBug\(\s*(\d+)\s*,/gu)].map((match) => Number(match[1])));
    expect(called.length, "the scan found no knownBug calls").toBeGreaterThan(0);
    expect([...new Set(called)].filter((issue) => !KNOWN_BUGS.includes(issue)), "issues a journey's knownBug names that KNOWN_BUGS lacks").toEqual([]);
  });
});
