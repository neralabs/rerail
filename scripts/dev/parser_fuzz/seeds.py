"""Load initial parser, AOT, and tape seeds from the checked-in catalog and regression corpus."""

import collections
import hashlib
import json
from pathlib import Path

from . import tape_seeds
from .build import ROOT

CATALOG = Path(__file__).resolve().parent / "seeds.jsonl"
REGRESSIONS = ROOT / "native/crates/tests_tape/src/code_rule_dsl/tape/fuzz_regressions.jsonl"

AOT_SOURCE_DIALECTS = {
    "aot-json": "json",
    "aot-kotlin": "kotlin",
    "aot-python": "python",
    "aot-rr": "rr",
}

UGLYCL_SEEDS = [
    (
        "uglycl/levels",
        b"; a program\n(define (levels n-levels naf nab buckets depth)\n  (word w)\n  (do ((d 0 (+ d 1)))\n      ((= d n-levels))\n    (splitKernel #:buckets buckets #:depthInfo depth #:naf naf)\n    (when (> depth.numActivePartitions 0)\n      (clearKernel #:bucketsOut buckets ... #:over (bucket depth.numActiveBuckets)))))\n",
    ),
    (
        "uglycl/queue-phase",
        b"(define (work n src out)\n  (room tmp uint32_t #:capacity (+ n 16))\n  (queue q #:capacity n)\n  (seed q #:from src #:count n)\n  (phase #:accumulates ((count 0))\n    (drain q #:most 8 (worker #:in q.slots #:out tmp ...)))\n  (by-kind #:kinds tmp #:n n #:form strided (0 (k0 #:out out)) (1 (k1 #:out out))))\n",
    ),
    (
        "uglycl/control-flow",
        b"(define (countdown most b)\n  (word w)\n  (loop #:most most #:until (= w 0)\n    (if (< w 10) (begin (k1 #:x b) (break)) (unless (= w 2) (k2 #:x b)))))\n",
    ),
    (
        "uglycl/comments-and-call",
        b"; leading comment\n(define (helper x) (k #:x x #:n 12))\n(define (main a b) ; inline comment\n  (call helper #:x a)\n  (k #:x b #:n (max (min 1 2) (quotient (+ 4 2) 3))))\n",
    ),
    (
        "uglycl/malformed-unclosed",
        b"(define (p b)\n  (k #:x b)\n",
    ),
    (
        "uglycl/malformed-brackets",
        b"(define (p b)\n  [k #:x b])\n",
    ),
]


def seed_sources_stamp(revision):
    """Cheap fingerprint of checked-in seed inputs used to skip redundant seed syncs."""
    cat_mtime = CATALOG.stat().st_mtime_ns if CATALOG.is_file() else 0
    reg_mtime = REGRESSIONS.stat().st_mtime_ns if REGRESSIONS.is_file() else 0
    return f"{revision}:{cat_mtime}:{reg_mtime}"


def load_seeds(extra=None):
    corpus = collections.defaultdict(dict)

    def add(dialect, origin, data):
        digest = hashlib.sha256(data).hexdigest()
        corpus[dialect].setdefault(digest, (origin, data))

    for line in CATALOG.read_text(encoding="utf-8").split("\n"):
        if not line.strip():
            continue
        entry = json.loads(line)
        if "file" in entry:
            path = entry["file"]
            add(entry["dialect"], path, (ROOT / path).read_bytes())
        else:
            add(entry["dialect"], entry["origin"], entry["text"].encode())
    if REGRESSIONS.is_file():
        for line in REGRESSIONS.read_text(encoding="utf-8").split("\n"):
            line = line.strip()
            if not line or line.startswith("#"):
                continue
            entry = json.loads(line)
            add(entry["dialect"], "regression/" + entry["id"], entry["text"].encode("utf-8"))
    for aot_target, src_dialect in AOT_SOURCE_DIALECTS.items():
        for _, (origin, data) in list(corpus.get(src_dialect, {}).items()):
            add(aot_target, f"{src_dialect}/{origin}", data)
    for origin, data in UGLYCL_SEEDS:
        add("aot-uglycl", origin, data)
    for origin, shape in tape_seeds.seeds():
        add("tape", origin, shape)
    if extra:
        for path in sorted(extra.glob("*/*")):
            if path.is_file():
                add(path.parent.name, "additional/" + path.relative_to(extra).as_posix(), path.read_bytes())
    return corpus
