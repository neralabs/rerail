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
# The TypeScript check, beside this file: the commit's paths are read from the working folder, the check from here.
CHECKOUT_RECORDS = Path(__file__).resolve().parent / "ci" / "checkout-records.mjs"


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




def staged_text(p, every):
    try:
        return open(p).read() if every else git("show", f":{p}")
    except (OSError, subprocess.CalledProcessError):
        return ""


def prior_text(parent, path):
    try:
        return git("show", f"{parent}:{path}")
    except subprocess.CalledProcessError:
        return ""  # A new file has no previous declarations.


def changed_sources(every):
    """Each TypeScript file under src/ the commit adds, changes or moves, with its path before: a moved file's old one."""
    changes = [] if every else ["--cached"]
    fields = iter(git("diff", *changes, "HEAD", "--name-status", "--find-renames", "--diff-filter=AMR", "-z", "--", "src").split("\0"))
    for status in fields:
        before = next(fields, "")
        path = next(fields) if status.startswith("R") else before
        if path.endswith((".ts", ".cts", ".mts", ".tsx")):
            yield path, before


def checkouts(parents, every):
    # Compare declarations, not added lines: deleting only a subscription must fail too. A moved file is compared with
    # its old path, so the Maps and Sets it already had are not new.
    files = [dict(path=path, text=Path(path).read_text(encoding="utf-8") if every else git("show", f":{path}"),
                  parents=[prior_text(p, before) for p in parents]) for path, before in changed_sources(every)]
    if not files:
        return 0
    check = subprocess.run(["node", str(CHECKOUT_RECORDS)], input=json.dumps(files), text=True, stdout=subprocess.PIPE, check=True)
    print(check.stdout, end="", file=sys.stderr)
    return 2 if check.stdout else 0


def hunk_lines(line):
    m = re.search(r"\+(\d+)(?:,(\d+))?", line)
    start, count = int(m.group(1)), int(m.group(2) or "1")
    return range(start, start + count)


def lines_added_by(diff):
    lines_added = {}
    path = None
    for line in diff.splitlines():
        if line.startswith("+++ "):
            path = line[6:] if line.startswith("+++ b/") else None
        elif line.startswith("@@") and path:
            lines_added.setdefault(path, set()).update(hunk_lines(line))
    return lines_added


def in_both(added, lines_added):
    return {p: added[p] & lines_added[p] for p in added.keys() & lines_added.keys() if added[p] & lines_added[p]}


def added_lines(parents, every):
    """path -> the sorted numbers of the lines the commit adds to the engine's Rust sources that no parent has."""
    added = None
    for parent in parents:
        diff = git("diff", *([parent] if every else ["--cached", parent]), "-U0", "--no-color", "--", "native/src", "native/crates/*/src")
        lines_added = lines_added_by(diff)
        added = lines_added if added is None else in_both(added, lines_added)
    return {p: sorted(n) for p, n in added.items()}


def static_map(p, n, lines, listed):
    c = HEAD.match(lines[n - 1])
    if not c:
        return []
    decl = " ".join(lines[n - 1 : n + 3]).split(" = ")[0]
    if HELD.search(decl) and not PLAIN.search(decl) and f'"{c.group(1)}"' not in listed:
        return [f"{p}:{n}: a new static map `{c.group(1)}`. Fix the flow (compute it once and pass it on, or make it a fact); never a memo map."]
    return []


def new_tables(p, n, line, listed):
    return [f"{p}:{n}: a new table `{t.group(1)}`. A cache is rows of a relation, not a table of its own."
            for t in TABLE.finditer(line) if f'"{t.group(1)}"' not in listed]


def newly_listed(p, n, line, command):
    e = LIST_ENTRY.match(line) if p == FACTS_ONLY and "RERAIL_STATE_LISTED=" not in command else None
    return [f"{p}:{n}: `{e.group(1)}` newly listed. Say why in the command (RERAIL_STATE_LISTED=<reason>), or fix the flow instead."] if e else []


def line_problems(p, n, lines, listed, command):
    problems = static_map(p, n, lines, listed) if in_tree(p, MAP_DIRS) else []
    problems += new_tables(p, n, lines[n - 1], listed) if in_tree(p, TABLE_DIRS) else []
    return problems + newly_listed(p, n, lines[n - 1], command)


def refused(problems):
    print("Refused: the commit adds a cache beside the facts (decision 0104).", file=sys.stderr)
    for line in problems:
        print("  " + line, file=sys.stderr)
    return 2


def file_problems(p, numbers, lines, listed, command):
    return [problem for n in numbers if n - 1 < len(lines) for problem in line_problems(p, n, lines, listed, command)]


def engine_caches(parents, every, command):
    """The checks of the engine's Rust sources: 2 when the commit adds a cache beside the facts, else 0."""
    added = added_lines(parents, every)
    if not added:
        return 0
    listed = staged_text(FACTS_ONLY, every)
    problems = []
    for p, numbers in sorted(added.items()):
        if p.endswith(".rs") and not is_test(p):
            problems += file_problems(p, numbers, staged_text(p, every).split("\n"), listed, command)
    return refused(problems) if problems else 0


def merge_parents():
    # A merge adds only the lines no parent has: what the merged branch brings was checked where it was made.
    try:
        return ["HEAD", *git("rev-parse", "-q", "--verify", "MERGE_HEAD").split()]
    except subprocess.CalledProcessError:
        return ["HEAD"]


def main():
    every = "--all" in sys.argv
    command = sys.argv[sys.argv.index("--command") + 1] if "--command" in sys.argv else ""
    parents = merge_parents()
    if "--checkouts-only" in sys.argv:
        return checkouts(parents, every)
    # Both checks run and print what they refuse, the engine's first, whatever the other finds.
    engine = engine_caches(parents, every, command)
    return checkouts(parents, every) or engine


if __name__ == "__main__":
    sys.exit(main())
