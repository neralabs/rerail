#!/usr/bin/env node
// Fast cross-platform compile check for `#[cfg(windows)]` Rust code against `x86_64-pc-windows-msvc`
// without waiting for a 20+ minute Windows CI build.
//
// Modes:
//   node scripts/check/check-windows-rust.mjs --pure-rust
//       Checks every pure-Rust workspace crate with Windows-only code (`PURE_RUST_WINDOWS_CRATES`).
//       Needs only `rustup target add x86_64-pc-windows-msvc` (no MSVC SDK, no linker, no C compiler).
//       Runs in CI's `Rust engine (fmt, clippy)` job in seconds.
//   node scripts/check/check-windows-rust.mjs --changed [base-ref]
//       Checks only workspace crates whose changed `.rs` / `Cargo.toml` files belong to a crate that
//       contains Windows-only Rust code (`#[cfg(windows)]`, `target_os = "windows"`, or `windows_sys`).
//       Uses `cargo xwin check --lib --tests` when `cargo-xwin` is installed (covers C deps + Windows
//       unit tests), otherwise `cargo check --lib` on pure-Rust crates.
//   node scripts/check/check-windows-rust.mjs -p <crate> [-p <crate> ...]
//       Checks the named workspace crates against `x86_64-pc-windows-msvc`.
import { spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
const TARGET = "x86_64-pc-windows-msvc";

/**
 * Workspace crates containing Windows-specific Rust code (`#[cfg(windows)]` / `windows-sys`) whose
 * `--lib` dependency graph has zero C build scripts (`cc-rs`), so plain `cargo check --lib --target
 * x86_64-pc-windows-msvc` typechecks them on Linux/macOS with only `rust-std` installed.
 */
export const PURE_RUST_WINDOWS_CRATES = [
  "rerail-device",
  "rerail-vector",
  "rerail-blocks",
  "rerail-tree-watch",
];

const PURE_RUST_SET = new Set(PURE_RUST_WINDOWS_CRATES);
const WINDOWS_CODE_RE = /cfg\(windows\)|target_os\s*=\s*"windows"|windows_sys/u;

function run(cmd, args, opts = {}) {
  return spawnSync(cmd, args, { cwd: ROOT, encoding: "utf8", ...opts });
}

function hasCargoXwin() {
  const res = run("cargo", ["xwin", "--version"], { stdio: "ignore" });
  return res.status === 0;
}

function hasWindowsTarget() {
  if (process.platform === "win32") return true;
  const res = run("rustup", ["target", "list", "--installed"]);
  if (res.status !== 0) return false;
  return res.stdout.split(/\r?\n/u).some((line) => line.trim() === TARGET);
}

/** Finds the nearest Cargo.toml enclosing `repoRelPath` and returns `{ name, dir }` or null. */
function owningCrate(repoRelPath) {
  let cur = resolve(ROOT, dirname(repoRelPath));
  while (cur.startsWith(ROOT)) {
    const manifest = join(cur, "Cargo.toml");
    if (existsSync(manifest)) {
      const text = readFileSync(manifest, "utf8");
      const m = /^\s*name\s*=\s*"([^"]+)"/mu.exec(text);
      if (m !== null) {
        return { name: m[1], dir: cur };
      }
    }
    const parent = dirname(cur);
    if (parent === cur) break;
    cur = parent;
  }
  return null;
}

/** Returns true if any `.rs` file under `dir` contains Windows-only Rust code. */
function crateHasWindowsCode(dir) {
  const stack = [dir];
  while (stack.length > 0) {
    const cur = stack.pop();
    for (const entry of readdirSync(cur, { withFileTypes: true })) {
      if (entry.name === "target" || entry.name === "node_modules" || entry.name.startsWith(".")) continue;
      const full = join(cur, entry.name);
      if (entry.isDirectory()) {
        // Avoid descending into nested workspace crates when checking a parent crate like `native/`.
        if (existsSync(join(full, "Cargo.toml"))) continue;
        stack.push(full);
      } else if (entry.isFile() && entry.name.endsWith(".rs")) {
        if (WINDOWS_CODE_RE.test(readFileSync(full, "utf8"))) return true;
      }
    }
  }
  return false;
}

function changedFiles(baseRef) {
  const files = new Set();
  const collect = (args) => {
    const res = run("git", args);
    if (res.status !== 0) return;
    for (const line of res.stdout.split(/\r?\n/u)) {
      const trimmed = line.trim();
      if (trimmed !== "") files.add(trimmed);
    }
  };
  // Staged + unstaged changes in the working tree.
  collect(["diff", "--name-only", "HEAD"]);
  collect(["diff", "--name-only", "--cached"]);
  collect(["ls-files", "--others", "--exclude-standard"]);
  if (baseRef !== undefined) {
    collect(["diff", "--name-only", `${baseRef}...HEAD`]);
  }
  return [...files];
}

function runCargoCheck(crates, { useXwin, includeTests }) {
  const args = [];
  if (useXwin) {
    args.push("xwin", "check");
  } else {
    args.push("check");
  }
  args.push("--manifest-path", "Cargo.toml");
  for (const c of crates) {
    args.push("-p", c);
  }
  args.push("--lib");
  if (includeTests) {
    args.push("--tests");
  }
  if (process.platform !== "win32") {
    args.push("--target", TARGET);
  }

  const label = useXwin ? "cargo xwin check" : "cargo check";
  console.log(`check-windows-rust: ${label} (${crates.join(", ")}) [${includeTests ? "lib+tests" : "lib"}]`);
  const cmd = process.platform === "win32" ? "cargo" : "nice";
  const cmdArgs = process.platform === "win32" ? args : ["-n", "19", "cargo", ...args];
  const res = run(cmd, cmdArgs, { stdio: "inherit" });
  if (res.error !== undefined) throw res.error;
  return res.status ?? 1;
}

function parseArgs(argv) {
  let mode = null;
  let baseRef;
  const crates = [];
  for (let i = 0; i < argv.length; i += 1) {
    const a = argv[i];
    if (a === "--pure-rust") {
      mode = "pure-rust";
    } else if (a === "--changed") {
      mode = "changed";
      const next = argv[i + 1];
      if (next !== undefined && !next.startsWith("-")) {
        baseRef = next;
        i += 1;
      }
    } else if (a === "-p" || a === "--package") {
      const pkg = argv[i + 1];
      if (pkg === undefined) throw new Error(`${a} requires a crate name`);
      crates.push(pkg);
      i += 1;
    } else {
      throw new Error(`unknown argument: ${a}`);
    }
  }
  if (crates.length > 0) return { mode: "explicit", crates };
  return { mode: mode ?? "pure-rust", baseRef, crates: [] };
}

if (process.argv[1] !== undefined && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const { mode, baseRef, crates: explicit } = parseArgs(process.argv.slice(2));

  let targetCrates = [];
  if (mode === "pure-rust") {
    targetCrates = [...PURE_RUST_WINDOWS_CRATES];
  } else if (mode === "explicit") {
    targetCrates = [...new Set(explicit)];
  } else {
    const files = changedFiles(baseRef).filter((f) => f.endsWith(".rs") || f.endsWith("Cargo.toml"));
    const byCrate = new Map();
    for (const f of files) {
      const owner = owningCrate(f);
      if (owner !== null && !byCrate.has(owner.name)) {
        byCrate.set(owner.name, owner.dir);
      }
    }
    for (const [name, dir] of byCrate) {
      if (crateHasWindowsCode(dir)) {
        targetCrates.push(name);
      }
    }
    targetCrates.sort();
    if (targetCrates.length === 0) {
      console.log("check-windows-rust: no Windows-specific Rust crates changed");
      process.exit(0);
    }
  }

  if (!hasWindowsTarget()) {
    console.error(
      `check-windows-rust: Rust target ${TARGET} is not installed for crates: ${targetCrates.join(", ")}\n` +
        `  Install it once with: rustup target add ${TARGET}\n` +
        "  (For full Windows check including C deps & tests, also install: cargo install cargo-xwin)",
    );
    process.exit(1);
  }

  if (process.platform === "win32") {
    process.exit(runCargoCheck(targetCrates, { useXwin: false, includeTests: true }));
  }

  const useXwin = mode !== "pure-rust" && hasCargoXwin();
  if (useXwin) {
    process.exit(runCargoCheck(targetCrates, { useXwin: true, includeTests: true }));
  }

  const pureRust = targetCrates.filter((c) => PURE_RUST_SET.has(c));
  const needsXwin = targetCrates.filter((c) => !PURE_RUST_SET.has(c));
  if (needsXwin.length > 0) {
    console.error(
      `check-windows-rust: note: crates with C build dependencies (${needsXwin.join(", ")}) require cargo-xwin for cross-checking on ${process.platform}; install with: cargo install cargo-xwin`,
    );
  }
  if (pureRust.length === 0) {
    console.log("check-windows-rust: no pure-Rust Windows crates to check without cargo-xwin");
    process.exit(0);
  }
  process.exit(runCargoCheck(pureRust, { useXwin: false, includeTests: false }));
}
