#!/usr/bin/env node
// Internal semi-automated migration driver for porting customer .rerail rules from Rerail 0.2.x to 0.3.0.
//
// Runs packs/rerail's declarative 0.2.x -> 0.3.0 migration rules (RR401-RR408, RR301, RR320-RR326, RR201-RR202)
// through the native .rerail runner (`runRerailPolicies`), applies their computed byte-span fixes iteratively,
// ensures `.engine "0.3.0"` is placed as the first non-comment directive, and validates the migrated file with
// `describeRerailPolicies`. Remaining semantic errors (cross-file restructuring or complex guest rewrites) are
// reported cleanly for manual translation.
//
//   node --import tsx scripts/migrate-rr-v2.ts <file-or-dir>... [--write] [--max-rounds 6]

import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { describeRerailPolicies, runRerailPolicies, type RrFinding } from "../src/engine/index.js";

const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = resolve(HERE, "..");
const PACK_RULES = join(ROOT, "packs", "rerail", "rules");

const MIGRATION_RULES = [
  "rr-engine-version.rerail",
  "rr-removed-guest-relations.rerail",
  "rr-legacy-place-relations.rerail",
  "rr-legacy-column-types.rerail",
  "rr-document-columns.rerail",
  "rr-cross-part-reads-a-base-relation.rerail",
  "rr-no-node-crosses-files.rerail",
  "rr-node-span-columns.rerail",
].map((name) => join(PACK_RULES, name));

interface ByteEdit {
  readonly startByte: number;
  readonly endByte: number;
  readonly text: string;
}

function collectRerailFiles(inputs: readonly string[]): string[] {
  const out: string[] = [];
  const walk = (p: string): void => {
    const abs = resolve(p);
    const st = statSync(abs);
    if (st.isFile()) {
      if (abs.endsWith(".rerail")) out.push(abs);
      return;
    }
    if (st.isDirectory()) {
      for (const entry of readdirSync(abs, { withFileTypes: true })) {
        if (entry.name === "node_modules" || entry.name === ".git" || entry.name === "target") continue;
        walk(join(abs, entry.name));
      }
    }
  };
  for (const input of inputs) walk(input);
  return [...new Set(out)].sort();
}

/** Ensure `.engine "0.3.0"` is the first non-comment directive of a policy file. */
function ensureEngineFirst(src: string): string {
  const nl = src.includes("\r\n") ? "\r\n" : "\n";
  const lines = src.split(/\r?\n/u);
  let hasPolicy = false;
  let firstNonComment = -1;
  let existingEngine = -1;
  for (let i = 0; i < lines.length; i += 1) {
    const t = lines[i]!.trim();
    if (t === "" || t.startsWith("//")) continue;
    if (firstNonComment === -1) firstNonComment = i;
    if (t.startsWith(".engine ")) existingEngine = i;
    if (t.startsWith(".policy ")) hasPolicy = true;
  }
  if (!hasPolicy || firstNonComment === -1) return src;
  if (existingEngine === firstNonComment) {
    if (/^\s*\.engine\s+"0\.[012]\.\d+"/u.test(lines[existingEngine]!)) {
      lines[existingEngine] = '.engine "0.3.0"';
      return lines.join(nl);
    }
    return src;
  }
  if (existingEngine !== -1) lines.splice(existingEngine, 1);
  lines.splice(firstNonComment, 0, '.engine "0.3.0"');
  return lines.join(nl);
}

/** Apply non-overlapping byte-offset edits from end to start. */
function applyEdits(src: string, edits: readonly ByteEdit[]): { text: string; applied: number } {
  const buf = Buffer.from(src, "utf8");
  const sorted = [...edits].sort((a, b) => b.startByte - a.startByte || b.endByte - a.endByte);
  const chosen: ByteEdit[] = [];
  let minStart = buf.length + 1;
  for (const e of sorted) {
    if (e.endByte <= minStart && e.startByte >= 0 && e.endByte <= buf.length && e.startByte <= e.endByte) {
      chosen.push(e);
      minStart = e.startByte;
    }
  }
  if (chosen.length === 0) return { text: src, applied: 0 };
  let out = buf;
  for (const e of chosen) {
    const replacement = Buffer.from(e.text, "utf8");
    out = Buffer.concat([out.subarray(0, e.startByte), replacement, out.subarray(e.endByte)]);
  }
  return { text: out.toString("utf8"), applied: chosen.length };
}

async function runMigrationLint(fileContent: string): Promise<RrFinding[]> {
  const work = mkdtempSync(join(tmpdir(), "rerail-migrate-"));
  const target = join(work, "rule.rerail");
  mkdirSync(dirname(target), { recursive: true });
  writeFileSync(target, fileContent);
  try {
    const outcome = await runRerailPolicies({ root: work, policies: MIGRATION_RULES });
    if (outcome.status !== "completed") return [];
    return outcome.findings;
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
}

async function main(): Promise<void> {
  const { positionals, values } = parseArgs({
    allowPositionals: true,
    options: {
      write: { type: "boolean", default: false },
      "max-rounds": { type: "string", default: "6" },
    },
  });

  if (positionals.length === 0) {
    console.error("usage: migrate-rr-v2.ts <file-or-dir>... [--write] [--max-rounds 6]");
    process.exit(2);
  }

  process.env.RERAIL_RR_LIB ??= join(ROOT, "docs", "rule-syntax", "lib");
  process.env.RERAIL_TAPE_CACHE ??= "off";

  const maxRounds = Number(values["max-rounds"]);
  const files = collectRerailFiles(positionals);
  if (files.length === 0) {
    console.log("No .rerail files found.");
    return;
  }

  let cleanCount = 0;
  let manualCount = 0;

  for (const file of files) {
    const original = readFileSync(file, "utf8");
    let current = original;
    let totalEdits = 0;
    let lastFindings: RrFinding[] = [];
    const rel = relative(process.cwd(), file);

    for (let round = 0; round < maxRounds; round += 1) {
      lastFindings = await runMigrationLint(current);
      const edits: ByteEdit[] = [];
      for (const f of lastFindings) {
        if (f.fix !== null) {
          edits.push({ startByte: f.fix.span.startByte, endByte: f.fix.span.endByte, text: f.fix.text });
        }
      }
      if (edits.length === 0) break;
      const next = applyEdits(current, edits);
      if (next.applied === 0 || next.text === current) break;
      current = next.text;
      totalEdits += next.applied;
    }

    current = ensureEngineFirst(current);
    const changed = current !== original;

    let checkPath = file;
    let tempDir: string | null = null;
    if (values.write) {
      if (changed) writeFileSync(file, current);
    } else if (changed) {
      tempDir = mkdtempSync(join(tmpdir(), "rerail-mig-check-"));
      checkPath = join(tempDir, "rule.rerail");
      writeFileSync(checkPath, current);
    }
    const [described] = await describeRerailPolicies([checkPath]);
    if (tempDir !== null) rmSync(tempDir, { recursive: true, force: true });

    if (described?.ok === true) {
      cleanCount += 1;
      const status = changed ? (values.write ? "MIGRATED" : "WOULD_MIGRATE") : "ALREADY_OK";
      console.log(`[${status}] ${rel} (applied ${totalEdits} edit(s), engine=${described.engine ?? "none"})`);
    } else {
      manualCount += 1;
      console.log(`[NEEDS_MANUAL] ${rel} (applied ${totalEdits} edit(s))`);
      console.log(`  describe: ${described?.ok === false ? described.error : "unknown error"}`);
      for (const f of lastFindings) {
        console.log(`  ${f.code} line ${f.line}: ${f.message}`);
      }
    }
  }

  console.log(`\nSummary: ${cleanCount}/${files.length} clean on 0.3.0, ${manualCount} need manual migration${values.write ? "" : " (dry run; pass --write to save)"}`);
  if (manualCount > 0) process.exit(1);
}

await main();
