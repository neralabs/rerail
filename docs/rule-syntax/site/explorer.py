"""Build the explorer beside the syntax page: out/explorer.html and out/explorer/ (the worker, the engine runner,
python.json and rerail-engine.wasm), from explorer/.

    python3 docs/rule-syntax/site/explorer.py

The page runs the engine in the browser (native/wasm/README.md), instantiated once and called at each edit: it needs
the Python-only long-lived (reactor) build first ("A long-lived engine" there):

    . native/wasm/env.sh
    CARGO_TARGET_DIR=target/wasm-reactor \\
    CARGO_TARGET_WASM32_WASIP1_RUSTFLAGS="${CARGO_TARGET_WASM32_WASIP1_RUSTFLAGS/crt1-command.o/crt1-reactor.o}" \\
      cargo build --release -p rerail-engine --lib --target wasm32-wasip1 --no-default-features --features headless,lang-python,lang-rr

python.json holds every shipped Python pack rule (packs/python/rules/<id>.rerail, its part files, the fact tables it
includes from the pack's rules/lib/, and its description, from its JSON original) and the library files they include,
transitively: the page mounts them where `logic` looks for them (/lib, and beside the rule). It
also holds the scenarios in explorer/scenarios: a rule with Python files that show what it finds and what it leaves.
"""

import glob
import json
import os
import re
import shutil
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
RS = os.path.join(ROOT, "docs", "rule-syntax")
LIB = os.path.join(RS, "lib")
RULES = os.path.join(ROOT, "packs", "python", "rules")
WASM = os.path.join(ROOT, "target", "wasm-reactor", "wasm32-wasip1", "release", "rerail_engine.wasm")
INCLUDE = re.compile(r'^\s*#include\s+"([^"]+)"', re.M)


def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def library_closure(texts):
    """Library files (paths relative to lib/) the texts include, and what those include, `core.rerail` always."""
    found, todo = {}, ["core.rerail"]
    for text in texts:
        todo += INCLUDE.findall(text)
    while todo:
        name = todo.pop()
        path = os.path.join(LIB, name)
        if name in found or not os.path.exists(path):
            continue  # a part file beside its rule, not the library's
        found[name] = read(path)
        todo += [n if os.path.exists(os.path.join(LIB, n)) else os.path.join(os.path.dirname(name), n)
                 for n in INCLUDE.findall(found[name])]
    return found


def scenarios(rule_ids):
    """The page's pre-baked scenarios, in explorer/scenarios/order.json's order: each folder holds scenario.json
    (title, rule, note) and the Python files the rule runs over. Their files are also the ones "Add file" offers."""
    base = os.path.join(HERE, "explorer", "scenarios")
    found = []
    for slug in json.loads(read(os.path.join(base, "order.json"))):
        meta = json.loads(read(os.path.join(base, slug, "scenario.json")))
        if meta["rule"] not in rule_ids:
            sys.exit(f"scenario {slug}: no rule {meta['rule']}")
        files = {os.path.basename(f): read(f) for f in sorted(glob.glob(os.path.join(base, slug, "*.py")))}
        found.append({"id": slug, **meta, "files": files})
    return found


def main():
    out = os.path.join(HERE, "out")
    os.makedirs(os.path.join(out, "explorer"), exist_ok=True)
    described = {}
    for f in glob.glob(os.path.join(RS, "packs", "python", "originals", "*.json")):
        doc = json.loads(read(f))
        described[doc.get("id", os.path.basename(f)[:-5])] = doc.get("description", "")
    rules = []
    for f in sorted(glob.glob(os.path.join(RULES, "*.rerail"))):
        rid = os.path.basename(f).removesuffix(".rerail")
        if "." in rid:
            continue  # a part file: <id>.<part>.rerail
        rr = read(f)
        # Its part files, and the tables it includes from beside it ("lib/<table>.rerail"), by their path from the rule.
        names = [os.path.basename(p) for p in glob.glob(os.path.join(RULES, rid + ".*.rerail"))]
        names += [n for n in INCLUDE.findall(rr) if os.path.exists(os.path.join(RULES, n))]
        parts = {n: read(os.path.join(RULES, n)) for n in sorted(set(names))}
        rules.append({"id": rid, "d": described.get(rid, ""), "rr": rr, "parts": parts})
    lib = library_closure([r["rr"] for r in rules] + [t for r in rules for t in r["parts"].values()])
    bundle = {"rules": rules, "lib": lib, "scenarios": scenarios({r["id"] for r in rules})}
    with open(os.path.join(out, "explorer", "python.json"), "w", encoding="utf-8") as f:
        json.dump(bundle, f, ensure_ascii=False, separators=(",", ":"))
    if not os.path.exists(WASM):
        sys.exit(f"{WASM}: build the browser engine first (see this file's docstring)")
    # The page shows download progress against the engine's size where the response does not give its length.
    page = re.sub(r"const ENGINE_BYTES = \d+;", f"const ENGINE_BYTES = {os.path.getsize(WASM)};",
                  read(os.path.join(HERE, "explorer", "explorer.html")), count=1)
    with open(os.path.join(out, "explorer.html"), "w", encoding="utf-8") as f:
        f.write(page)
    for name in ("worker.js", "engine.js"):
        shutil.copyfile(os.path.join(HERE, "explorer", name), os.path.join(out, "explorer", name))
    shutil.copyfile(WASM, os.path.join(out, "explorer", "rerail-engine.wasm"))
    # The WASI shim, vendored (explorer/shim/README.md): a CDN module import fails in some browsers' frames.
    shutil.copytree(os.path.join(HERE, "explorer", "shim"), os.path.join(out, "explorer", "shim"), dirs_exist_ok=True)
    size = os.path.getsize(os.path.join(out, "explorer", "python.json"))
    print(f"{len(rules)} rules, {len(lib)} library files, python.json {size / 1e6:.1f} MB, "
          f"engine {os.path.getsize(WASM) / 1e6:.1f} MB")


if __name__ == "__main__":
    main()
