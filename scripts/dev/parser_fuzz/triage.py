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
