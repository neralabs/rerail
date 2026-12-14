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
    # Seeds for raw-byte and TOCTOU mapped-structure hardening fuzz targets.
    mapped_seeds = {
        "mapped-tape-f17p": [
            ("mapped/f17p-empty", b""),
            ("mapped/f17p-places-step-same", b"\x00\x84\x00\xf3\x00\x94\x00\xf5\x00\x95\x00\xff\x02\x44\x00"),
            ("mapped/f17p-e-at-corrupt", b"\x03\x44\x00\x02\x3c\x00\x03\x80\x00\x02\x24\x00"),
            ("mapped/f17p-stride-mismatch", b"\x0f\x01\x01\xff\x03\x80\x00\x02\x30\x00"),
            ("mapped/f17p-raw-magic", b"RR17" + b"\x00" * 56 + b"\x01\x00\x00\x00" + b"\x00" * 64),
        ],
        "mapped-tape-f17l": [
            ("mapped/f17l-empty", b""),
            ("mapped/f17l-line-groups-ff", b"\x03\x80\x00\x02\x40\x00\x03\xc0\x00\x02\x24\x00"),
            ("mapped/f17l-side-lines-ends", b"\x02\x30\x00\x02\x38\x00\x03\x90\x00\x00\x00\x00\xff"),
            ("mapped/f17l-raw-magic", b"RR17" + b"\x00" * 60 + b"\x00\x04\x00\x00" + b"\x00" * 60),
        ],
        "mapped-tape-f17": [
            ("mapped/f17-empty", b""),
            ("mapped/f17-step-same", b"\x00\x20\x00\xfe\x00\x28\x00\xff\x02\x10\x00"),
            ("mapped/f17-flood-ff", b"\x03\x00\x00\xff\xff\xff\xff\x03\x40\x00"),
            ("mapped/f17-raw-magic", b"RR17" + b"\x00" * 60),
        ],
        "mapped-tape-f16": [
            ("mapped/f16-empty", b""),
            ("mapped/f16-parts-max", b"\x02\x10\x00\x02\x14\x00\x03\x20\x00\x04\x40\x00"),
            ("mapped/f16-raw-magic", b"RRT1" + b"\x00" * 60),
        ],
        "mapped-tape-f16z": [
            ("mapped/f16z-empty", b""),
            ("mapped/f16z-lz4-bomb", b"\x03\x80\x00\x02\x20\x00\x05\x60\x00\xff\xff\xff\xff"),
            ("mapped/f16z-raw-magic", b"RRTZ" + b"\x00" * 60),
        ],
        "mapped-aux-newlines": [
            ("mapped/aux-rax1", b"RAX1\x01\x00\xff\xff" + b"\xff" * 40),
            ("mapped/nl-l32", b"\xff\xff\xff\xff\x20\x00\x00\x00\xff\xff\xff\xff\x00\x00\x00\x00\xff\xff\xff\xff"),
            ("mapped/aux-mut", b"\x02\x04\x00\x03\x20\x00\x01\x08\x00\xff"),
        ],
        "mapped-blocks": [
            ("mapped/plan-output", b"RRPOUT01" + b"\x01\x00\x00\x00" + b"\x00" * 48),
            ("mapped/prog-image", b"RRPROG01" + b"\x01\x00\x00\x00" + b"\x00" * 48),
            ("mapped/ane-const", b"RRBITS01" + b"\x00\x00\x00\x00\x00\x00\x00\x20\x01\x00\x00\x00\x00\x00\x00\x00"),
            ("mapped/node-index", b"\xe8\x03\x00\x00\xe8\x03\x00\x00" + b"\xff" * 56),
            ("mapped/runs-magic", b"\x00" * 264 + b"RUN0" + b"\x00" * 300),
            ("mapped/layer-magic", b"\x00" * 256 + b"LAY0\x01\x00\x00\x00" + b"\x00" * 300),
            ("mapped/runs-toctou-cycle", b"\x03\x80\x01\x02\x00\x01\x03\x00\x02\x02\x08\x01"),
            ("mapped/atoms-toctou-full", b"\x03\x00\x01\x03\x80\x01\x02\x40\x00\x00\x00\x02\xff"),
        ],
    }
    for mtarget, entries in mapped_seeds.items():
        for origin, data in entries:
            add(mtarget, origin, data)
    if extra:
        for path in sorted(extra.glob("*/*")):
            if path.is_file():
                add(path.parent.name, "additional/" + path.relative_to(extra).as_posix(), path.read_bytes())
    return corpus
