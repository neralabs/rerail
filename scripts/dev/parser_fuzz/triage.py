"""Triage deduplicated parser fuzzing findings and promote reproducers to TDD regressions."""

import collections
import contextlib
import hashlib
import json
from pathlib import Path
import re
import sqlite3
import sys

from .build import ROOT
from .campaign import DB, LIBFUZZER_ARTIFACT

REGRESSIONS_PATH = ROOT / "native/crates/tests_tape/src/code_rule_dsl/tape/fuzz_regressions.jsonl"
CATEGORY_PRIORITY = {
    "crash": 0,
    "oom": 1,
    "timeout": 2,
    "slow-unit": 3,
    "table-missing": 4,
    "mismatch": 5,
    "other": 6,
}


def load_regressions(path=REGRESSIONS_PATH):
    """Return parsed regression entries from fuzz_regressions.jsonl."""
    entries = []
    if not path.is_file():
        return entries
    for line in path.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        entries.append(json.loads(line))
    return entries


def classify_and_signature(diagnostic):
    """Classify a diagnostic string and normalize it into a deduplication signature."""
    first = diagnostic.split(" | ")[0].strip() if diagnostic else ""
    if "code Entry {" in first:
        return "table-missing", first[first.index("code Entry {") :]
    if "node record mismatch" in first:
        prefix = first.split(":", 1)[0]
        kinds = re.findall(r'kind:\s*"([^"]+)"', first)[:2]
        return "mismatch", f"{prefix}:mismatch:{'!='.join(kinds)}"
    if "statement parser disagrees" in first:
        return "mismatch", "statement parser disagrees"
    if "disagrees" in first:
        return "mismatch", first.split(": ", 1)[-1][:120]
    normalized = re.sub(r"\d+", "#", first[:120])
    return "other", normalized or "unknown"


def _attempt_metadata(out):
    db_path = out / DB
    if not db_path.is_file():
        return {}
    info = {}
    with contextlib.closing(sqlite3.connect(db_path.resolve().as_uri() + "?mode=ro", uri=True)) as db:
        for row in db.execute("SELECT id, target, state, revision, detail FROM attempts"):
            info[str(row[0])] = {
                "attempt": row[0],
                "target": row[1],
                "state": row[2],
                "revision": row[3] or "",
                "detail": row[4] or "",
            }
    return info


def collect_findings(out, *, dialects=None, include_covered=False, regressions_path=REGRESSIONS_PATH):
    """Scan campaign findings (diagnostics + crash/oom/timeout artifacts) and group by signature."""
    out = Path(out)
    selected = set(dialects) if dialects else None
    regressions = load_regressions(regressions_path)
    covered_texts = {(r["dialect"], r["text"]) for r in regressions}
    covered_hashes = {
        (r["dialect"], hashlib.sha256(r["text"].encode("utf-8")).hexdigest()) for r in regressions
    }
    attempts = _attempt_metadata(out)

    groups = collections.OrderedDict()

    def record(target, category, signature, input_path, data, attempt_id, sample_diag):
        try:
            text = data.decode("utf-8")
        except UnicodeDecodeError:
            text = None
        sha256 = hashlib.sha256(data).hexdigest()
        covered = (target, sha256) in covered_hashes or (text is not None and (target, text) in covered_texts)
        key = (target, category, signature)
        entry = groups.get(key)
        rev = attempts.get(attempt_id, {}).get("revision", "")
        if entry is None:
            entry = {
                "target": target,
                "category": category,
                "signature": signature,
                "count": 0,
                "covered": False,
                "revisions": set(),
                "shortest_bytes": len(data),
                "sample_input": str(input_path),
                "sample_sha256": sha256,
                "sample_diagnostic": sample_diag[:240],
                "utf8": text is not None,
            }
            groups[key] = entry
        entry["count"] += 1
        entry["covered"] = entry["covered"] or covered
        if rev:
            entry["revisions"].add(rev[:10])
        if len(data) < entry["shortest_bytes"]:
            entry["shortest_bytes"] = len(data)
            entry["sample_input"] = str(input_path)
            entry["sample_sha256"] = sha256
            entry["sample_diagnostic"] = sample_diag[:240]
            entry["utf8"] = text is not None

    for target_dir in sorted(p for p in out.iterdir() if p.is_dir()):
        target = target_dir.name
        if selected and target not in selected:
            continue
        findings_dir = target_dir / "findings"
        if not findings_dir.is_dir():
            continue
        for path in sorted(findings_dir.rglob("*")):
            if not path.is_file():
                continue
            attempt_id = path.parent.name if path.parent != findings_dir else ""
            artifact = LIBFUZZER_ARTIFACT.fullmatch(path.name)
            if artifact:
                kind = artifact.group(1)
                data = path.read_bytes()
                record(target, kind, f"libfuzzer:{kind}", path, data, attempt_id, f"libFuzzer {kind} artifact")
            elif path.suffix == ".diagnostic":
                inp = path.with_suffix(".input")
                if not inp.is_file():
                    continue
                diag = path.read_text(encoding="utf-8", errors="replace").strip()
                category, signature = classify_and_signature(diag)
                data = inp.read_bytes()
                record(target, category, signature, inp, data, attempt_id, diag)

    # Also surface failed attempts (e.g. fatal crashes/OOMs before artifact persistence existed).
    for attempt_id, meta in sorted(attempts.items(), key=lambda kv: kv[1]["attempt"]):
        if meta["state"] != "failed":
            continue
        target = meta["target"]
        if selected and target not in selected:
            continue
        detail = meta["detail"]
        category = "crash"
        if "oom" in detail.lower() or "out-of-memory" in detail.lower():
            category = "oom"
        elif "timeout" in detail.lower() or "did not advance" in detail.lower():
            category = "timeout"
        key = (target, category, f"attempt-failed:{category}")
        if key not in groups:
            groups[key] = {
                "target": target,
                "category": category,
                "signature": f"failed attempt {attempt_id} ({category})",
                "count": 1,
                "covered": False,
                "revisions": {meta["revision"][:10]} if meta["revision"] else set(),
                "shortest_bytes": 0,
                "sample_input": "",
                "sample_sha256": "",
                "sample_diagnostic": detail[:240],
                "utf8": True,
            }
        else:
            groups[key]["count"] += 1
            if meta["revision"]:
                groups[key]["revisions"].add(meta["revision"][:10])

    result = []
    for entry in groups.values():
        if entry["covered"] and not include_covered:
            continue
        entry["revisions"] = sorted(entry["revisions"])
        result.append(entry)

    result.sort(
        key=lambda g: (
            CATEGORY_PRIORITY.get(g["category"], 99),
            g["covered"],
            -g["count"],
            g["target"],
            g["signature"],
        )
    )
    return result


def print_triage(out, *, dialects=None, include_covered=False, as_json=False, regressions_path=REGRESSIONS_PATH):
    groups = collect_findings(
        out, dialects=dialects, include_covered=include_covered, regressions_path=regressions_path
    )
    if as_json:
        print(json.dumps(groups, indent=2))
        return 0
    if not groups:
        print("No untriaged findings.")
        return 0
    print(f"Found {len(groups)} distinct finding group(s) in {out}:")
    for idx, g in enumerate(groups, 1):
        status = " [covered]" if g["covered"] else ""
        revs = ",".join(g["revisions"]) or "unknown"
        print(
            f"{idx:2d}. [{g['category']}] {g['target']} (hits={g['count']}, min={g['shortest_bytes']}B, rev={revs}){status}"
        )
        print(f"    sig:  {g['signature']}")
        if g["sample_input"]:
            print(f"    file: {g['sample_input']}")
            print(
                f"    next: scripts/dev/fuzz-parsers --promote {g['sample_input']} "
                f"--dialect {g['target']} --id {g['target']}-<slug> --issue \"<why>\""
            )
    return 0


def promote_finding(
    input_path,
    *,
    dialect,
    regression_id,
    issue,
    regressions_path=REGRESSIONS_PATH,
):
    """Append a reproducer input file to fuzz_regressions.jsonl as a checked-in TDD testcase."""
    src = Path(input_path)
    if not src.is_file():
        raise ValueError(f"Input file not found: {src}")
    raw = src.read_bytes()
    try:
        text = raw.decode("utf-8")
    except UnicodeDecodeError as exc:
        raise ValueError(f"Regression input must be valid UTF-8: {exc}") from exc

    existing = load_regressions(regressions_path)
    if any(r["id"] == regression_id for r in existing):
        raise ValueError(f"Regression id already exists: {regression_id}")
    if any(r["dialect"] == dialect and r["text"] == text for r in existing):
        raise ValueError(f"Identical ({dialect}) regression text already exists in {regressions_path}")

    entry = {"id": regression_id, "dialect": dialect, "issue": issue, "text": text}
    line = json.dumps(entry, ensure_ascii=False) + "\n"
    regressions_path.parent.mkdir(parents=True, exist_ok=True)
    with regressions_path.open("a", encoding="utf-8") as f:
        f.write(line)
    print(f"Added {regression_id} ({dialect}, {len(raw)} bytes) to {regressions_path}")
    print(
        "Verify with:\n"
        f"  RERAIL_REGRESSION_FILTER={regression_id} scripts/dev/test-remote --os linux --arch arm64 --memory 16 -- "
        "cargo test -p rerail-tests-tape --lib --features test-hooks -- "
        "--exact code_rule_dsl::tape::corpus_parity::generated::fuzz_regressions::fuzz_regressions_pass --nocapture"
    )
    return entry


def ddmin_chunks(chunks, oracle):
    """Delta-debugging (ddmin) over a sequence of chunks while `oracle(b''.join(chunks))` stays True."""
    current = list(chunks)
    if len(current) <= 1:
        return current
    n = 2
    while len(current) >= 2:
        chunk_size = max(1, (len(current) + n - 1) // n)
        reduced = False
        # First try keeping only one chunk (fast collapse when failure is localized).
        for start in range(0, len(current), chunk_size):
            subset = current[start : start + chunk_size]
            if len(subset) < len(current) and oracle(b"".join(subset)):
                current = subset
                n = 2
                reduced = True
                break
        if reduced:
            continue
        # Next try removing each chunk complement.
        for start in range(0, len(current), chunk_size):
            complement = current[:start] + current[start + chunk_size :]
            if complement and oracle(b"".join(complement)):
                current = complement
                n = max(n - 1, 2)
                reduced = True
                break
        if not reduced:
            if n >= len(current):
                break
            n = min(len(current), n * 2)
    return current


def minimize_bytes(data: bytes, oracle) -> bytes:
    """Progressively minimize `data` by lines -> tokens -> single bytes while `oracle` holds."""
    if not data or not oracle(data):
        return data
    # Pass 1: lines
    lines = data.splitlines(keepends=True)
    if len(lines) > 1:
        data = b"".join(ddmin_chunks(lines, oracle))
    # Pass 2: whitespace/punctuation-delimited tokens
    tokens = re.findall(rb"\s+|[A-Za-z0-9_]+|.", data, flags=re.DOTALL)
    if len(tokens) > 1:
        data = b"".join(ddmin_chunks(tokens, oracle))
    # Pass 3: individual bytes (for short-enough inputs)
    if 1 < len(data) <= 512:
        data = b"".join(ddmin_chunks([bytes([b]) for b in data], oracle))
    return data


def fallback_report(out, *, dialects=None, as_json=False):
    """Report lean-parser fallback rate and coverage velocity across targets in campaign.sqlite3."""
    out = Path(out)
    db_path = out / DB
    if not db_path.is_file():
        raise ValueError(f"No saved campaign database in {out}")
    selected = set(dialects) if dialects else None
    per_target = {}
    with contextlib.closing(sqlite3.connect(db_path.resolve().as_uri() + "?mode=ro", uri=True)) as db:
        rows = db.execute(
            "SELECT target, state, stats FROM attempts WHERE state='done' ORDER BY id"
        ).fetchall()
    for target, _, raw_stats in rows:
        if selected and target not in selected:
            continue
        if target.startswith(("tree-", "reader-", "literal-", "fragment-")) or target == "tape":
            continue
        stats = json.loads(raw_stats or "{}")
        texts = stats.get("texts_checked", 0)
        valid_texts = stats.get("valid_texts", 0)
        fallbacks = stats.get("tree_sitter_fallbacks", 0)
        valid_fallbacks = stats.get("valid_fallbacks", 0)
        edges = stats.get("edges", 0)
        item = per_target.setdefault(
            target,
            {
                "target": target,
                "turns": 0,
                "texts_checked": 0,
                "valid_texts": 0,
                "tree_sitter_fallbacks": 0,
                "valid_fallbacks": 0,
                "differences": 0,
                "prev_edges": 0,
                "edges": 0,
            },
        )
        item["turns"] += 1
        item["texts_checked"] += texts
        item["valid_texts"] += valid_texts
        item["tree_sitter_fallbacks"] += fallbacks
        item["valid_fallbacks"] += valid_fallbacks
        item["differences"] += stats.get("differences", 0)
        item["prev_edges"] = item["edges"]
        item["edges"] = max(item["edges"], edges)

    report = []
    for item in per_target.values():
        texts = item["texts_checked"]
        valid = item["valid_texts"]
        rate = (100.0 * item["tree_sitter_fallbacks"] / texts) if texts else 0.0
        vrate = (100.0 * item["valid_fallbacks"] / valid) if valid else 0.0
        report.append(
            {
                "target": item["target"],
                "turns": item["turns"],
                "texts_checked": texts,
                "valid_texts": valid,
                "tree_sitter_fallbacks": item["tree_sitter_fallbacks"],
                "valid_fallbacks": item["valid_fallbacks"],
                "fallback_rate_pct": round(rate, 2),
                "valid_fallback_rate_pct": round(vrate, 2),
                "edges": item["edges"],
                "delta_edges_last_turn": max(0, item["edges"] - item["prev_edges"]),
                "differences": item["differences"],
            }
        )
    report.sort(
        key=lambda r: (-r["valid_fallback_rate_pct"], -r["fallback_rate_pct"], -r["differences"], r["target"])
    )
    if as_json:
        print(json.dumps(report, indent=2))
        return 0
    if not report:
        print("No completed file-parser turns recorded yet.")
        return 0
    print(
        f"{'Target':<14} {'Turns':>5} {'Texts':>9} {'Fallbks':>9} {'Rate':>7} "
        f"{'Valid':>7} {'ValFB':>7} {'ValRate':>8} {'Edges':>7} {'Diffs':>6}"
    )
    for r in report:
        val_rate = f"{r['valid_fallback_rate_pct']:>7.1f}%" if r["valid_texts"] else f"{'n/a':>8}"
        print(
            f"{r['target']:<14} {r['turns']:>5} {r['texts_checked']:>9} "
            f"{r['tree_sitter_fallbacks']:>9} {r['fallback_rate_pct']:>6.1f}% "
            f"{r['valid_texts']:>7} {r['valid_fallbacks']:>7} {val_rate} "
            f"{r['edges']:>7} {r['differences']:>6}"
        )
    return 0
