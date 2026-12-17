// Builds the synthetic Git repository and worktree field matching the load harness:
//   home/factory                          main checkout of the large repository
//   home/factory/.scratch/assets/<name>   nested clones (tool, lib, review)
//   home/factory/.scratch/work            plain folder for the second lead session
//   home/graph                            second repository, with its own worktrees
//   home/repo-NN                          small started repositories
//   wt/factory-NNN, wt/tool-NN, wt/graph-NN   linked Git worktrees

import { execFile } from "node:child_process";
import { appendFileSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { promisify } from "node:util";
import { random } from "./rng.mjs";

const execFileAsync = promisify(execFile);
const GIT_IDENTITY = [
  "-c", "user.name=Load",
  "-c", "user.email=load@example.invalid",
  "-c", "commit.gpgsign=false",
  "-c", "core.autocrlf=false",
];

async function git(cwd, args) {
  const { stdout } = await execFileAsync("git", [...GIT_IDENTITY, ...args], {
    cwd,
    maxBuffer: 64 * 1024 * 1024,
    windowsHide: true,
  });
  return stdout.trim();
}

function pythonModule(rng, name) {
  const lines = [`"""${name}: generated for the Rerail planted-breaks simulator."""`, "", "import os", ""];
  const count = 2 + Math.floor(rng() * 6);
  for (let i = 0; i < count; i += 1) {
    lines.push(`def ${name}_step_${i}(value, limit=${Math.floor(rng() * 90) + 10}):`);
    lines.push(`    """Return value scaled while it stays under limit."""`);
    lines.push(`    total = value * ${i + 1}`);
    lines.push("    if total > limit:");
    lines.push("        return limit");
    lines.push("    return total + len(os.sep)", "");
  }
  return `${lines.join("\n")}\n`;
}

function typescriptModule(rng, name) {
  const lines = [`// ${name}: generated for the Rerail planted-breaks simulator.`, ""];
  const count = 2 + Math.floor(rng() * 5);
  for (let i = 0; i < count; i += 1) {
    lines.push(`export function ${name}Step${i}(value: number, limit = ${Math.floor(rng() * 90) + 10}): number {`);
    lines.push(`  const total = value * ${i + 1};`);
    lines.push("  return total > limit ? limit : total;");
    lines.push("}", "");
  }
  return `${lines.join("\n")}\n`;
}

function markdownPage(rng, name) {
  const words = ["checkout", "worktree", "rule", "session", "landing", "train", "port", "adapter", "suite", "host"];
  const body = Array.from({ length: 6 + Math.floor(rng() * 20) }, () => words[Math.floor(rng() * words.length)]).join(" ");
  return `# ${name}\n\n${body}.\n`;
}

function factoryFiles(rng, count) {
  const shares = [
    ["tests", 0.46, "py"],
    ["src/factory", 0.21, "py"],
    ["bench", 0.18, "py"],
    ["docs", 0.09, "md"],
    ["deploy", 0.02, "yaml"],
    ["scripts", 0.02, "py"],
  ];
  const files = [];
  for (const [top, share, kind] of shares) {
    const n = Math.max(1, Math.round(count * share));
    for (let i = 0; i < n; i += 1) {
      const folder = `${top}/pkg_${String(Math.floor(i / 25)).padStart(2, "0")}`;
      const stem = `${top === "tests" ? "test_" : ""}mod_${String(i % 25).padStart(2, "0")}`;
      files.push({ path: `${folder}/${stem}.${kind}`, kind, stem });
    }
  }
  return files;
}

function smallFiles(rng, count, language) {
  return Array.from({ length: count }, (_, i) => {
    const kind = i % 7 === 0 ? "md" : language;
    const stem = `mod_${String(i % 30).padStart(2, "0")}`;
    return { path: `src/part_${String(Math.floor(i / 30)).padStart(2, "0")}/${stem}.${kind}`, kind, stem };
  });
}

function contentOf(rng, file) {
  if (file.kind === "py") return pythonModule(rng, file.stem);
  if (file.kind === "ts") return typescriptModule(rng, file.stem.replace(/_/g, ""));
  if (file.kind === "yaml") return `name: ${file.stem}\nreplicas: ${1 + Math.floor(rng() * 4)}\n`;
  return markdownPage(rng, file.stem);
}

async function makeRepository(rng, root, files, ignore) {
  mkdirSync(root, { recursive: true });
  for (const file of files) {
    const target = join(root, file.path);
    mkdirSync(dirname(target), { recursive: true });
    writeFileSync(target, contentOf(rng, file));
  }
  writeFileSync(join(root, ".gitignore"), `${ignore.join("\n")}\n`);
  writeFileSync(join(root, "README.md"), "# Planted-breaks simulator repository\n");
  await git(root, ["init", "-q", "-b", "main"]);
  await git(root, ["add", "-A"]);
  await git(root, ["commit", "-q", "-m", "Base"]);
  return git(root, ["rev-parse", "HEAD"]);
}

const worktreeNames = (prefix, count) =>
  Array.from({ length: count }, (_, i) => `${prefix}-${String(i + 1).padStart(3, "0")}`);
const nestedNames = count => ["tool", "lib", "review"].slice(0, count);
const otherName = n => `repo-${String(n).padStart(2, "0")}`;

async function addWorktrees(main, sha, folder, prefix, count, concurrency) {
  if (count <= 0) return [];
  const names = worktreeNames(prefix, count);
  const refs = names.map(name => `create refs/heads/${name} ${sha}`).join("\n");
  await new Promise((resolve, reject) => {
    const child = execFile("git", ["update-ref", "--stdin"], { cwd: main, windowsHide: true }, error =>
      error ? reject(error) : resolve(),
    );
    child.stdin.end(`${refs}\n`);
  });
  mkdirSync(folder, { recursive: true });
  const paths = names.map(name => join(folder, name));
  for (let i = 0; i < names.length; i += 1) {
    await git(main, ["worktree", "add", "-q", "--no-checkout", paths[i], names[i]]);
  }
  let next = 0;
  const worker = async () => {
    while (next < paths.length) await git(paths[next++], ["reset", "-q", "--hard"]);
  };
  await Promise.all(Array.from({ length: Math.min(concurrency, paths.length) }, worker));
  return paths;
}

function dirty(rng, worktrees, files, share) {
  const python = files.filter(f => f.kind === "py");
  let count = 0;
  for (const worktree of worktrees) {
    if (rng() >= share) continue;
    const file = python[Math.floor(rng() * python.length)];
    appendFileSync(join(worktree, file.path), "\n# work in progress\n");
    writeFileSync(join(worktree, "NOTES.md"), "# notes\nwork in progress\n");
    count += 1;
  }
  return count;
}

const extensionOf = language => (language === "typescript" ? "ts" : "py");

// The clones nested in the factory checkout; only the tool clone has worktrees and is TypeScript.
async function nestedRepositories(rng, options, factory, wt, concurrency) {
  const repositories = [];
  for (const name of nestedNames(options.nested)) {
    const tool = name === "tool";
    const language = tool ? "typescript" : "python";
    const count = tool ? Math.min(600, Math.max(60, Math.round(options.files * 0.24))) : Math.min(250, Math.max(40, Math.round(options.files * 0.1)));
    const list = smallFiles(rng, count, extensionOf(language));
    const main = join(factory, ".scratch", "assets", name);
    const sha = await makeRepository(rng, main, list, ["node_modules/", "dist/", "out/"]);
    const worktrees = await addWorktrees(main, sha, wt, name, tool ? options.sideWorktrees : 0, concurrency);
    repositories.push({ name, language, main, worktrees, files: list.map(f => f.path), nestedIn: "factory" });
  }
  return repositories;
}

// The small started repositories, every second one TypeScript.
async function otherRepositories(rng, options, home) {
  const repositories = [];
  for (let i = 1; i <= options.otherRepos; i += 1) {
    const name = otherName(i);
    const language = i % 2 === 0 ? "typescript" : "python";
    const list = smallFiles(rng, 40 + Math.floor(rng() * 160), extensionOf(language));
    const main = join(home, name);
    await makeRepository(rng, main, list, ["node_modules/", "out/"]);
    repositories.push({ name, language, main, worktrees: [], files: list.map(f => f.path) });
  }
  return repositories;
}

export async function buildField(options, log) {
  const rng = random(options.seed);
  const root = options.fieldRoot;
  const home = join(root, "home");
  const wt = join(root, "wt");
  const t0 = Date.now();
  const concurrency = process.platform === "win32" ? 6 : 8;

  const factoryList = factoryFiles(rng, options.files);
  const factory = join(home, "factory");
  const factorySha = await makeRepository(rng, factory, factoryList, [".scratch/", "__pycache__/", ".pytest_cache/", "out/"]);
  mkdirSync(join(factory, ".scratch", "work"), { recursive: true });
  log(`field: factory ${factoryList.length} files`);
  const factoryWorktrees = await addWorktrees(factory, factorySha, wt, "factory", options.worktrees, concurrency);
  const dirtyCount = dirty(rng, factoryWorktrees, factoryList, options.dirty);
  log(`field: factory ${factoryWorktrees.length} worktrees (${dirtyCount} dirty) in ${Math.round((Date.now() - t0) / 1000)} s`);

  const repositories = [
    { name: "factory", language: "python", main: factory, worktrees: factoryWorktrees, files: factoryList.map(f => f.path) },
  ];
  repositories.push(...(await nestedRepositories(rng, options, factory, wt, concurrency)));

  const graphCount = Math.min(800, Math.max(80, Math.round(options.files * 0.32)));
  const graphList = smallFiles(rng, graphCount, "py");
  const graph = join(home, "graph");
  const graphSha = await makeRepository(rng, graph, graphList, [".venv/", "out/"]);
  const graphWorktrees = await addWorktrees(graph, graphSha, wt, "graph", options.sideWorktrees, concurrency);
  repositories.push({ name: "graph", language: "python", main: graph, worktrees: graphWorktrees, files: graphList.map(f => f.path) });
  repositories.push(...(await otherRepositories(rng, options, home)));

  const worktreeCount = repositories.reduce((sum, repo) => sum + repo.worktrees.length, 0);
  const seconds = Math.round((Date.now() - t0) / 1000);
  log(`field: ${repositories.length} repositories, ${worktreeCount} worktrees built in ${seconds} s`);
  return { root, home, wt, repositories, scratchWork: join(factory, ".scratch", "work"), worktreeCount, seconds };
}

/** Retry directory removal for Windows EBUSY/EPERM transient locks. */
export async function removeDirWithRetry(dir) {
  for (let attempt = 0; attempt < 8; attempt += 1) {
    try {
      rmSync(dir, { recursive: true, force: true });
      return;
    } catch {
      await delay(250 * (attempt + 1));
    }
  }
  try {
    rmSync(dir, { recursive: true, force: true });
  } catch {
    // Best effort after retries.
  }
}
