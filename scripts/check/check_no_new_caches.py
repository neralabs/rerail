#!/usr/bin/env python3
"""Refuses a commit that adds a cache beside the engine's facts (decision 0104).

Reads the lines a commit adds (the index against HEAD, and in a merge against every parent; with --all, the working tree against HEAD) and refuses:

- a `static` behind a lock or a cell that holds more than a number, a flag or an instant (what
  `logic::facts_only::maps` finds), in the engine's run path, unless `facts_only.rs` lists it;
- a `CREATE TABLE` in the code that keeps a run's state, unless `facts_only.rs` lists the table;
- a new entry in `facts_only.rs`'s lists of state or of caches not yet facts, unless the commit command says why
  with `RERAIL_STATE_LISTED=<reason>`: listing a map as state is how a cache gets in unseen.

A repeated computation is fixed by flow (computed once where first needed and passed on, or derived once as a
fact), never by a memo map behind the callers. `facts_only`'s tests check the whole tree; this checks a commit in
under a second, before it is made.

For TypeScript, a new module or field Map or Set must follow checkout removal or say what else it holds.
The commit hook runs just that check with --checkouts-only.

Usage: check_no_new_caches.py [--all] [--checkouts-only] [--command '<the git commit command>']
"""
import json
from pathlib import Path
import re
import subprocess
import sys

FACTS_ONLY = "native/crates/logic/src/code_rule_dsl/logic/facts_only.rs"
# The whole engine: PR #508's pattern, probe and literal memos (2026-11-19) sat in `language.rs`, `prefilter/` and
# `matcher/`, outside the run's directories this once read, and came in unseen.
MAP_DIRS = ("native/src/code_rule_dsl/", "native/src/content_store/")
TABLE_DIRS = ("native/src/code_rule_dsl/logic/", "native/src/content_store/", "native/src/code_rule_dsl/stats", "native/src/code_rule_dsl/slice")
# A directory of the engine's module tree is in every crate that keeps a part of it (native/crates/*/src/...), as well
# as in the engine's own native/src: each crate's sources are in its own src/.
CRATE_SRC = re.compile(r"^native/crates/[^/]+/src/")


def in_tree(path, dirs):
    return path.startswith(dirs) or CRATE_SRC.sub("native/src/", path).startswith(dirs)


HEAD = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?static\s+([A-Z_][A-Z_0-9]*)\s*:")
HELD = re.compile(r"(Mutex|RwLock|RefCell|OnceLock|LazyLock|Cell)\s*<")
PLAIN = re.compile(
    r"(Mutex|RwLock|RefCell|OnceLock|LazyLock|Cell)\s*<\s*(\(\s*\)|bool|u8|u16|u32|u64|usize|i32|i64|f64|"
    r"std::time::Instant|Instant|std::time::Duration|Option<\s*(usize|u64|i64|bool|f64|std::time::Instant)\s*>|"
    r"\(\s*(Option<usize>|usize|u64|f64)\s*,\s*(usize|u64|f64)\s*\))\s*>"
)
TABLE = re.compile(r"CREATE\s+(?:TEMP\s+|TEMPORARY\s+)?TABLE\s+(?:IF\s+NOT\s+EXISTS\s+)?(?:[a-z_]+\.)?([A-Za-z_][A-Za-z_0-9]*)")
LIST_ENTRY = re.compile(r'^\s*\(\s*"[^"]+"\s*,\s*"([A-Z_][A-Z_0-9]*)"')


def git(*args):
    return subprocess.run(["git", *args], capture_output=True, text=True, check=True).stdout


def is_test(path):
    name = path.rsplit("/", 1)[-1]
    return "/tests/" in path or name == "tests.rs" or name.endswith("_tests.rs")


def prior_text(parent, path):
    try:
        return git("show", f"{parent}:{path}")
    except subprocess.CalledProcessError:
        return ""  # A new file has no previous declarations.


def checkouts(parents, every):
    # Compare declarations, not added lines: deleting only a subscription must fail too.
    files = []
    changes = [] if every else ["--cached"]
    paths = git("diff", *changes, "HEAD", "--name-only", "--no-renames", "--diff-filter=AM", "-z", "--", "src")
    for path in paths.split("\0"):
        if path.endswith((".ts", ".cts", ".mts", ".tsx")):
            text = Path(path).read_text(encoding="utf-8") if every else git("show", f":{path}")
            files.append(dict(path=path, text=text, parents=[prior_text(p, path) for p in parents]))
    if not files:
        return 0
    check = subprocess.run(["node", "scripts/check/ci/checkout-records.mjs"], input=json.dumps(files),
                           text=True, stdout=subprocess.PIPE, check=True)
    if not check.stdout:
        return 0
    print(check.stdout, end="", file=sys.stderr)
    return 2


def main():
    every = "--all" in sys.argv
    command = sys.argv[sys.argv.index("--command") + 1] if "--command" in sys.argv else ""
    # A merge adds only the lines no parent has: what the merged branch brings was checked where it was made.
    try:
        parents = ["HEAD", *git("rev-parse", "-q", "--verify", "MERGE_HEAD").split()]
    except subprocess.CalledProcessError:
        parents = ["HEAD"]
    result = checkouts(parents, every)
    if result or "--checkouts-only" in sys.argv:
        return result
    added = None  # path -> {new line numbers}
    for parent in parents:
        diff = git("diff", *([parent] if every else ["--cached", parent]), "-U0", "--no-color", "--", "native/src", "native/crates/*/src")
        lines_added = {}
        path = None
        for line in diff.splitlines():
            if line.startswith("+++ "):
                path = line[6:] if line.startswith("+++ b/") else None
            elif line.startswith("@@") and path:
                m = re.search(r"\+(\d+)(?:,(\d+))?", line)
                start, count = int(m.group(1)), int(m.group(2) or "1")
                lines_added.setdefault(path, set()).update(range(start, start + count))
        added = lines_added if added is None else {
            p: added[p] & lines_added[p] for p in added.keys() & lines_added.keys() if added[p] & lines_added[p]
        }
    added = {p: sorted(n) for p, n in added.items()}
    if not added:
        return 0

    def text(p):
        try:
            return open(p).read() if every else git("show", f":{p}")
        except (OSError, subprocess.CalledProcessError):
            return ""

    listed = text(FACTS_ONLY)
    problems = []
    for p, numbers in sorted(added.items()):
        if not p.endswith(".rs") or is_test(p):
            continue
        lines = text(p).split("\n")
        for n in numbers:
            if n - 1 >= len(lines):
                continue
            line = lines[n - 1]
            if in_tree(p, MAP_DIRS):
                c = HEAD.match(line)
                if c:
                    decl = " ".join(lines[n - 1 : n + 3]).split(" = ")[0]
                    if HELD.search(decl) and not PLAIN.search(decl) and f'"{c.group(1)}"' not in listed:
                        problems.append(f"{p}:{n}: a new static map `{c.group(1)}`. Fix the flow (compute it once and pass it on, or make it a fact); never a memo map.")
            if in_tree(p, TABLE_DIRS):
                for t in TABLE.finditer(line):
                    if f'"{t.group(1)}"' not in listed:
                        problems.append(f"{p}:{n}: a new table `{t.group(1)}`. A cache is rows of a relation, not a table of its own.")
            if p == FACTS_ONLY and "RERAIL_STATE_LISTED=" not in command:
                e = LIST_ENTRY.match(line)
                if e:
                    problems.append(f"{p}:{n}: `{e.group(1)}` newly listed. Say why in the command (RERAIL_STATE_LISTED=<reason>), or fix the flow instead.")
    if problems:
        print("Refused: the commit adds a cache beside the facts (decision 0104).", file=sys.stderr)
        for line in problems:
            print("  " + line, file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
