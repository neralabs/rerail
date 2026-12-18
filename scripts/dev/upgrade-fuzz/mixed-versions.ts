/**
 * The upgrade path against real releases: for each seed, a repository as 0.2.x left it (`test/support/upgrade/worlds.ts`)
 * with code its rules find and pass, scanned by Rerail 0.2.7 (from npm), migrated by this checkout's `rerail migrate`
 * (every step, `--repository-files`), then scanned by this checkout and by 0.2.7 again.
 *
 * - Findings kept (P6): where 0.2.7 and this checkout both complete their scans, this checkout's scan of the migrated
 *   repository finds what 0.2.7's found before it, rule by rule, path by path, line by line.
 * - 0.2.7 after the migration (P8): its scan of the migrated repository completes or fails with a message; it never
 *   crashes (a stack, a signal, an exit other than 0 and 1), never changes a file of the repository, and never runs
 *   fewer rules without saying so (a rule it ran before and runs no more, with no failure and no "not run" naming it,
 *   is a silent loss).
 *
 *   node --import tsx scripts/dev/upgrade-fuzz/mixed-versions.ts --r027 <bin> --first N --count N [--out DIR]
 *
 * Writes one JSON line per seed to `<out>/results.jsonl` and each seed whose property fails to `<out>/seed-<n>/`
 * (its repository before, the reports, the output). Exits 1 when any seed failed. At nice 19.
 */
import { execFileSync, spawnSync } from "node:child_process";
import { appendFileSync, cpSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { random } from "../../../test/support/upgrade/random.js";
import { readTree, treeChanges, writeTree } from "../../../test/support/upgrade/trees.js";
import { repositoryWorld, type RepositoryWorld } from "../../../test/support/upgrade/worlds.js";

const ROOT = resolve(import.meta.dirname, "..", "..", "..");
const { values } = parseArgs({ options: { r027: { type: "string" }, first: { type: "string", default: "1" }, count: { type: "string", default: "20" }, out: { type: "string", default: join(ROOT, "tmp", "upgrade-mixed") } } });
const r027 = values.r027 ?? join(process.env.HOME ?? "", "r027", "node_modules", ".bin", "rerail");
const out = resolve(values.out!);
mkdirSync(out, { recursive: true });

interface Scan {
  readonly exit: number | null;
  readonly signal: string | null;
  readonly status: string | null;
  readonly findings: string[];
  readonly ran: string[];
  readonly said: string[];
  readonly output: string;
}

/** `rerail scan --json --no-send` of `root` by `command`, in its own home. */
function scan(command: readonly string[], root: string, home: string): Scan {
  const run = spawnSync("nice", ["-n", "19", ...command, "scan", "--json", "--no-send", "--repo", root], {
    cwd: root, encoding: "utf8", timeout: 600_000, maxBuffer: 256 * 1024 * 1024,
    env: { ...process.env, RERAIL_HOME: home, RERAIL_AUTOSTART: "0", RERAIL_TRAY: "0", RERAIL_MODIFY_PATH: "0", RERAIL_DEVICE_SECRET_STORE: "file" },
  });
  const output = `${run.stdout}\n${run.stderr}`;
  let report: { status?: string; violations?: { ruleId: string; path: string; start: { line: number } }[]; rules?: { ruleId: string }[]; failures?: { message: string; ruleId: string | null }[]; notRun?: { ruleId: string; reason: string }[] } = {};
  try {
    report = JSON.parse(run.stdout) as typeof report;
  } catch {
    // Not a report: the exit and the output say why.
  }
  return {
    exit: run.status,
    signal: run.signal,
    status: report.status ?? null,
    findings: (report.violations ?? []).map(v => `${v.ruleId} ${v.path}:${v.start.line}`).sort(),
    ran: (report.rules ?? []).map(rule => rule.ruleId).sort(),
    said: [...(report.failures ?? []).map(f => `${f.ruleId ?? ""} ${f.message}`), ...(report.notRun ?? []).map(n => `${n.ruleId} ${n.reason}`)],
    output,
  };
}

/** `world`'s tree with code each of its rules finds and passes, where its scope reads it. */
function withCode(world: RepositoryWorld): Record<string, string | { link: string }> {
  const tree: Record<string, string | { link: string }> = { ...world.tree };
  for (const pack of world.packs) {
    for (const rule of pack.rules) {
      const extension = rule.language === "python" ? "py" : rule.language === "javascript" ? "js" : "ts";
      for (const folder of ["src", "lib", pack.path.slice(0, -"/.rerail".length) + "/src"]) {
        tree[`${folder}/${rule.id}-caught.${extension}`] = rule.caught;
        tree[`${folder}/${rule.id}-passes.${extension}`] = rule.passes;
      }
    }
  }
  return tree;
}

function git(root: string, ...args: string[]): void {
  execFileSync("git", ["-c", "user.email=t@example.com", "-c", "user.name=T", ...args], { cwd: root, stdio: "ignore" });
}

const branch = ["node", "--import", "tsx", join(ROOT, "src", "cli", "cli.ts")];
const v027 = [r027];
let failed = 0;
for (let seed = Number(values.first); seed < Number(values.first) + Number(values.count); seed += 1) {
  const base = mkdtempSync(join(tmpdir(), `rerail-mixed-${seed}-`));
  const root = join(base, "app");
  mkdirSync(root);
  const world = repositoryWorld(random(seed), seed);
  git(root, "init", "--quiet", "--initial-branch=main");
  git(root, "remote", "add", "origin", "https://github.com/acme/app.git");
  writeTree(root, withCode(world));
  git(root, "add", "-A");
  git(root, "commit", "--quiet", "-m", "0.2.x");
  const problems: string[] = [];
  const before = scan(v027, root, join(base, "home-027"));
  const migrate = spawnSync("nice", ["-n", "19", ...branch, "migrate", "--apply", "--repository-files", "--json", "--repo", root], {
    cwd: root, encoding: "utf8", timeout: 600_000, env: { ...process.env, RERAIL_HOME: join(base, "home-branch"), RERAIL_AUTOSTART: "0", RERAIL_TRAY: "0" },
  });
  const migrated = readTree(root);
  const afterBranch = scan(branch, root, join(base, "home-branch"));
  const after027 = scan(v027, root, join(base, "home-027"));
  const touched = treeChanges(migrated, readTree(root)).filter(line => !line.includes(".rerail/sessions"));
  // P6: findings kept, where both scans complete.
  if (before.status === "completed" && afterBranch.status === "completed") {
    const now = new Set(afterBranch.findings);
    const lost = before.findings.filter(finding => !now.has(finding));
    const gained = afterBranch.findings.filter(finding => !before.findings.includes(finding));
    if (lost.length > 0 || gained.length > 0) problems.push(`P6: 0.2.7 before vs this checkout after: lost ${JSON.stringify(lost.slice(0, 10))}, gained ${JSON.stringify(gained.slice(0, 10))}`);
  }
  // P8: 0.2.7 after the migration.
  if (after027.signal !== null || (after027.exit !== 0 && after027.exit !== 1)) problems.push(`P8: 0.2.7 crashed (exit ${after027.exit}, signal ${after027.signal})`);
  if (/\n\s+at .+:\d+:\d+\)?\n/u.test(after027.output)) problems.push("P8: 0.2.7 printed a stack");
  if (after027.exit === 1 && after027.output.trim() === "") problems.push("P8: 0.2.7 failed without a message");
  if (touched.length > 0) problems.push(`P8: scans changed the repository: ${touched.slice(0, 5).join("; ")}`);
  if (before.status === "completed" && after027.status === "completed") {
    const silent = before.ran.filter(id => !after027.ran.includes(id) && !after027.said.some(line => line.includes(id)));
    if (silent.length > 0) problems.push(`P8: 0.2.7 runs ${silent.length} rules no more and says nothing: ${silent.slice(0, 8).join(", ")}`);
  }
  const line = { seed, packsBreak: world.packsBreak ?? null, packs: world.packs.length, rules: world.ruleIds.length, migrateExit: migrate.status, before: [before.exit, before.status, before.findings.length, before.ran.length], afterBranch: [afterBranch.exit, afterBranch.status, afterBranch.findings.length, afterBranch.ran.length], after027: [after027.exit, after027.status, after027.findings.length, after027.ran.length], problems };
  appendFileSync(join(out, "results.jsonl"), `${JSON.stringify(line)}\n`);
  if (problems.length > 0) {
    failed += 1;
    const kept = join(out, `seed-${seed}`);
    mkdirSync(kept, { recursive: true });
    writeFileSync(join(kept, "world.json"), JSON.stringify(world.tree, null, 1));
    writeFileSync(join(kept, "runs.json"), JSON.stringify({ before, migrate: { exit: migrate.status, stdout: migrate.stdout, stderr: migrate.stderr }, afterBranch, after027 }, null, 1));
    cpSync(root, join(kept, "migrated"), { recursive: true, filter: path => !path.includes("/.git/") });
    console.log(`seed ${seed}: ${problems.join(" | ")}`);
  } else {
    console.log(`seed ${seed}: ok (before ${before.status} ${before.findings.length}, after ${afterBranch.status} ${afterBranch.findings.length}, 0.2.7 after ${after027.status} ${after027.findings.length})`);
  }
  rmSync(base, { recursive: true, force: true });
}
console.log(`${failed} of ${values.count} seeds failed`);
process.exitCode = failed === 0 ? 0 : 1;
