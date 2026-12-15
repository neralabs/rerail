# Cone Lab — Repeatable Multi-Engine & Multi-Iteration Benchmark Harness

Tracks Rerail's per-cone join health against **SQLite**, **Postgres** (default & per-step analyzed), and **Soufflé** (interpreter & compiled C++), across multiple rule suites (`refgraph-golden`, `refgraph-chunk`, `python-317`, `django`) and multiple engine commits / execution shapes (`setfix`, `RERAIL_CLASS_EXEC`, `RERAIL_CONE_EXEC`, `RERAIL_CLASS_JIT`, `python_cones`).

## Quick start

```zsh
# 1. List configured suites
python3 scripts/bench/conelab/conelab.py suites

# 2. Capture a suite's cones once (only needed when rules or corpus change)
python3 scripts/bench/conelab/conelab.py capture \
  --suite django --bin target/profiling/rerail-engine --out tmp/conelab-data/captures/django

# 3. Run SQLite, Postgres, and Soufflé baselines (with row verification & plan dumps)
python3 scripts/bench/conelab/conelab.py baseline \
  --suite django --capture tmp/conelab-data/captures/django --out tmp/conelab-data \
  --engines sqlite,pg-nojit,souffle,souffle-c --pg 127.0.0.1:15499 --jobs 6

# 4. Measure any engine binary / commit / execution shape (Step-0 kept-plan edit chain)
python3 scripts/bench/conelab/conelab.py measure \
  --suite django --baseline tmp/conelab-data/baseline-django.json \
  --label "wolfeel-rules" --bin target/profiling/rerail-engine \
  --env RERAIL_CONES=rules --runs 4 \
  --out tmp/conelab-data/runs/django/wolfeel-rules.json

# Compare another branch or execution shape on the exact same baseline:
python3 scripts/bench/conelab/conelab.py measure \
  --suite django --baseline tmp/conelab-data/baseline-django.json \
  --label "rr-align-jit" --bin ../final-shape-rr-align/target/profiling/rerail-engine \
  --env RERAIL_CLASS_EXEC=on --env RERAIL_CONE_EXEC=on --env RERAIL_CLASS_JIT=on --runs 4 \
  --out tmp/conelab-data/runs/django/rr-align-jit.json

# 5. Render the interactive multi-suite, multi-iteration dashboard
python3 scripts/bench/conelab/conelab.py render \
  --data-dir tmp/conelab-data --out tmp/conelab-site
python3 -m http.server 8766 -d tmp/conelab-site
```

## Notes on runtime bounds for large packs
- `python-317` defaults to a deterministic 25-file slice of `tmp/corpus0` and selects 60 representative cones (top 40 heaviest + 20 stratified small/medium) with a 30 s per-cone timeout, so capture + baselines + engine runs complete in a few minutes.
- `django` defaults to a round-robin 40-file slice across all 28 Django rule case directories and 60 representative cones.
- Override with `--max-files 0 --max-cones 0` for exhaustive runs.
