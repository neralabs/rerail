"""Build the Rerail logic syntax page: out/index.html and out/data/*.json.

    ENGINE=<rerail-engine> python3 docs/rule-syntax/site/build.py [--dlre <Data-layer-rule-expressivity worktree>] [--ndl <data-layer checkout>]
        [--yaml-rev <data-layer revision with the earlier YAML port>]

The generated view of each JSON rule is the engine's translator (decision 0175, `rerail-engine translate-json
--display`); ENGINE defaults to the worktree's target/profiling/rerail-engine.
"""

import argparse
import html
import glob
import json
import os
import re
import subprocess
import sys
import tempfile
import types

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
RS = os.path.join(ROOT, "docs", "rule-syntax")
sys.path.insert(0, HERE)
import runpy  # noqa: E402

LIBS = [
    ("core", "native", "What the binary provides: tape relations, tree arithmetic, value builtins, repository readers."),
    ("python/names", "datalog", "Scopes, bindings, references and qualified names. Python's scope lookup and rebinding, adapted from an earlier Datalog prototype."),
    ("python/imports", "datalog", "What each import binds and loads, the import-time module graph, and module exports."),
    ("python/calls", "datalog", "Call targets and call chains: which function a call can reach, with unknown targets kept as unknown, joined from the typing program's answers; and the call syntax helpers."),
    ("python/types", "datalog", "What class each expression may hold: type_of, proven_type, possible_type and their open sides, joined from the typing program's answers."),
    ("typing/python", "program", "The Python typing program, the analysis phase's: points-to, call targets, method lookup through bases, and types, keyed by terms and symbols (decision 0677). These are its cross-file rules; python/points-to-file holds the per-file ones. The engine runs them as the phase points_to, and as the program calls_p3.", "lib/python/points-to-solve.rerail"),
    ("python/ast", "datalog", "Python as CPython's ast sees it: Name and context, frames with decorators inside the def, parameters by kind, assignments, constants, qualified names, and visit order."),
    ("python/flow", "datalog", "Statement order within a body, and blocks that always raise. Tree arithmetic only."),
    ("data-layer/signing", "datalog", "The data-layer repository's signed allowlists and ratchet baselines, verified in Datalog: the signed bytes rebuilt with join, checked with @ed25519_ok."),
    ("tsx/names", "datalog", "TypeScript and JavaScript scopes after eslint-scope, import specifier resolution, exports and symbols across files."),
    ("tsx/jsx", "datalog", "JSX tags, components, and what renders under what."),
    ("tsx/statements", "datalog", "Statement bodies, braces, dangling if/else, one-liners and ASI hazards, and declarations with their declarators: what curly and one-var need."),
    ("tsx/modules", "datalog", "Directive prologues and strict mode, source type, and import declarations as sort-imports sees them."),
    ("tsx/values", "datalog", "Which Node.js built-in or global API an expression denotes: require, imports, destructuring, globalThis."),
]
DATA_LAYER = [
    ("layer-violations", "layer-violations", "check_layer_violations.py"),
    ("public-api-triples", "public-api-triples", "lint_public_api_triples.py"),
    ("plan-scope-side-effects", "plan-scope-side-effects", "lint_plan_scope_side_effects.py"),
    ("missing-async-pairs", "missing-async-pairs", "lint_missing_async_pairs.py"),
    ("post-op-no-internal-dispatch", "post-op-no-internal-dispatch", "lint_post_op_no_internal_dispatch.py"),
    ("swallowed-exceptions", "swallowed-exceptions", "lint_swallowed_exceptions.py"),
    ("file-length", "file-length", "lint_file_length.py"),
    ("noqa-sec-ratchet", "noqa-sec-ratchet", "lint_noqa_sec_ratchet.py"),
    ("versioned-table-names", "versioned-table-names", "lint_versioned_table_name_manipulation.py"),
    ("test-budget", "test-budget", "check_test_budget.py"),
]
# The data-layer port's later batches (7-10), hand-written from the Python linters at NDL_COMMIT.
DATA_LAYER += [(s, s, f"lint_{s.replace('-', '_')}.py") for s in """
    authentication-plan-purity bootstrap-cache-health bootstrap-eager-resolve bootstrap-engine-invariants
    bootstrap-lazy-sql bounded-composed-graph-paths conditional-architecture connection-mode-split
    connection-service-architecture connection-structural-boundaries declared-fact-interrogation eager-resolve
    embedding-vector-orchestration executor-publication-repairs generated-index-sources grammar-mutation-invalidation
    graph-lazy-sql-plan graphql-plan-ownership history-serverplan-projection hnsw-architecture lazy-adapter-ownership
    lazy-architecture lazy-sql-surface legacy-callback-quarantine matching-architecture plan-composition-architecture
    plan-helpers-allowlist plan-optimizer-v2 post-op-side-effects publication-registry-writes pure-lazy-runtime-purity
    readthrough-authority-architecture revision-ancestry-invariants schema-architecture schema-bootstrap-contracts
    schema-introspection-data-paths unknown-contract-defaults""".split()]
DATA_LAYER += [("versioned-merged-identity", "versioned-merged-identity", "check_versioned_merged_identity.py"),
               ("cached-pure-lazy-allowlist", "cached-pure-lazy-allowlist", "verify_cached_pure_lazy_allowlist.py")]
NDL_COMMIT = "2b1504adc4291daaf080b2e932962b134da1a69a"


def read(p):
    with open(p, encoding="utf-8") as f:
        return f.read()


def compact(obj):
    return json.dumps(obj, ensure_ascii=False, separators=(",", ":"))


def description(rr):
    m = re.search(r'^\.description\s+"((?:[^"\\]|\\.)*)"', rr, re.M)
    return json.loads('"' + m.group(1) + '"') if m else ""


def display(paths):
    """Each JSON policy's display translation by the engine's translator (`translate-json --display`): its file stem
    to (text, JSON terms left as `ast(..)` atoms, ungrounded rules). A policy the translator cannot take is left out."""
    engine = os.environ.get("ENGINE") or os.path.join(ROOT, "target", "profiling", "rerail-engine")
    os.makedirs(os.path.join(ROOT, "tmp"), exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="site-display.", dir=os.path.join(ROOT, "tmp")) as out:
        subprocess.run([engine, "translate-json", "--display", *paths, "--out", out], check=True, capture_output=True)
        counts = json.loads(read(os.path.join(out, "counts.json")))
        return {stem: (read(os.path.join(out, stem + ".rerail")), c["untranslated"], c["ungrounded"]) for stem, c in counts.items()}


def git_show(repo, rev, path):
    if not rev:
        return None
    try:
        return subprocess.run(["git", "-C", repo, "show", f"{rev}:{path}"], check=True, capture_output=True, text=True).stdout
    except (subprocess.CalledProcessError, FileNotFoundError):
        return None


def load_libs():
    libs = {}
    for mod, kind, blurb, *path in LIBS:
        src = os.path.join(RS, *path) if path else os.path.join(RS, "lib", mod + ".rerail")
        libs[mod] = {"kind": kind, "src": read(src), "blurb": blurb}
    return libs


def lib_decl_counts(libs):
    """The `.decl` and `.edit` declarations in the native library and in the Datalog libraries."""
    n_native = sum(len(re.findall(r"^\.(?:decl|edit)\s", l["src"], re.M)) for l in libs.values() if l["kind"] == "native")
    n_datalog = sum(len(re.findall(r"^\.(?:decl|edit)\s", l["src"], re.M)) for m, l in libs.items() if l["kind"] == "datalog")
    return n_native, n_datalog


def add_hand_written(entry, name, rid, hand, totals):
    entry["h"] = read(hand)
    totals.hand_rules += 1
    totals.hand_rr += len("\n".join(l for l in entry["h"].split("\n") if not l.lstrip().startswith("//")))
    # Its parts beside it (<id>.<part>.rerail) and the fact tables it includes from lib/ (<id>.<table>.rerail).
    rules = os.path.join(ROOT, "packs", name, "rules")
    extra = glob.glob(os.path.join(rules, rid + ".*.rerail")) + glob.glob(os.path.join(rules, "lib", rid + ".*.rerail"))
    entry["hx"] = {os.path.basename(x)[len(rid) + 1:-len(".rerail")]: read(x) for x in sorted(extra)}


def pack_rule(name, f, shown, totals):
    """One pack rule's entry: its JSON original, its generated view and its shipped form, adding to `totals`."""
    doc = json.loads(read(f))
    rr, u, ug = shown[os.path.basename(f)[:-5]]
    totals.ungrounded += ug
    pretty = json.dumps(doc, indent=2, ensure_ascii=False)
    rid = doc.get("id", os.path.basename(f))
    entry = {"id": rid, "d": doc.get("description", ""), "m": doc.get("mode", "log"),
             "j": compact(doc), "r": rr, "u": u, "jl": pretty.count("\n") + 1, "rl": rr.count("\n")}
    # The shipped rule, written by hand: packs/<pack>/rules/<id>.rerail, with its parts and fact tables.
    hand = os.path.join(ROOT, "packs", name, "rules", rid + ".rerail")
    if os.path.exists(hand):
        add_hand_written(entry, name, rid, hand, totals)
    totals.total_json += len(pretty)
    totals.total_rr += len("\n".join(l for l in rr.split("\n") if not l.lstrip().startswith("//")))  # code only
    totals.atom_rules += bool(u)
    return entry


def build_packs(out):
    """Writes out/data/pack-<name>.json for each pack whose rules have JSON originals
    (docs/rule-syntax/packs/<name>/originals); returns the packs, largest first, and the totals."""
    packs = []
    totals = types.SimpleNamespace(total_json=0, total_rr=0, atom_rules=0, n_rules=0, ungrounded=0,
                                   hand_rules=0, hand_rr=0)   # hand-written pack rules and their size, code only (tables excluded)
    for pdir in sorted(glob.glob(os.path.join(ROOT, "packs", "*", "rules"))):
        name = pdir.split(os.sep)[-2]
        rules = []
        files = sorted(glob.glob(os.path.join(RS, "packs", name, "originals", "*.json")))
        shown = display(files) if files else {}
        for f in files:
            rules.append(pack_rule(name, f, shown, totals))
        if not rules:
            continue
        totals.n_rules += len(rules)
        with open(os.path.join(out, "data", f"pack-{name}.json"), "w", encoding="utf-8") as fh:
            fh.write(compact(rules))
        rules.sort(key=lambda r: "h" not in r)  # hand-written exemplars first, then the JSON's order
        packs.append({"name": name, "count": len(rules), "hand": sum("h" in r for r in rules)})
    packs.sort(key=lambda p: (-p["count"], p["name"]))
    return packs, totals


def data_layer_port(dlre, slug):
    """The data-layer JSON port of `slug` in the DLRE checkout, candidates first, or "" when there is none."""
    return next((c for c in (os.path.join(dlre, "packs", "data-layer", d, "rules", f"data-layer-{slug}.json")
                             for d in ("candidates", ".")) if os.path.exists(c)), "")


def add_json_port(entry, views, cand):
    if os.path.exists(cand):
        doc = json.loads(read(cand))
        entry["json"] = compact(doc)
        views[0]["panes"].append({"title": "Today: JSON port", "src": "json", "lang": "json"})
        shown = display([cand]).get(os.path.basename(cand)[:-5])
        if shown:   # a port the translator cannot take gets no generated view
            entry["gen"] = shown[0]
            views.append({"label": "JSON port vs generated", "panes": [{"title": "JSON port in today's format", "src": "json", "lang": "json"}, {"title": "Generated .rerail", "src": "gen", "lang": "rr"}]})


def add_data_layer(hand_data, hand_meta, dlre, ndl):
    for key, slug, pyfile in DATA_LAYER:
        p = os.path.join(RS, "data-layer", slug + ".rerail")
        if not os.path.exists(p):
            continue
        final = read(p)
        cand = data_layer_port(dlre, slug)
        entry = {"final": final}
        views = [{"label": "Final form", "panes": [{"title": slug + ".rerail", "src": "final", "lang": "rr"}]}]
        add_json_port(entry, views, cand)
        src = git_show(ndl, NDL_COMMIT, "scripts/" + pyfile)
        if src:
            entry["py"] = src
            views.append({"label": "Python linter vs .rerail", "panes": [{"title": "scripts/" + pyfile, "src": "py", "lang": "text"}, {"title": slug + ".rerail", "src": "final", "lang": "rr"}]})
        hand_data[key] = entry
        hand_meta.append({"key": key, "title": slug, "tags": ["data-layer"], "summary": description(final), "views": views})


def code_lines(text):
    return sum(1 for l in text.split("\n") if l.strip() and not l.strip().startswith("//"))


def data_layer_sizes(hand_data):
    """The data-layer examples' Python linter lines and .rerail code lines."""
    dl_py = sum(e["py"].count("\n") for k, e in hand_data.items() if k not in ("router", "fli") and "py" in e)
    dl_rr = sum(code_lines(e["final"]) for e in hand_data.values() if "final" in e)
    return dl_py, dl_rr


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dlre", default=os.path.join(os.path.dirname(ROOT), "Data-layer-rule-expressivity"))
    ap.add_argument("--ndl", default=os.path.join(os.path.dirname(os.path.dirname(ROOT)), "data-layer-base-audit"))
    ap.add_argument("--yaml-rev", help="the data-layer revision that holds the earlier YAML port of function-level-imports")
    ap.add_argument("--out", default=os.path.join(HERE, "out"))
    a = ap.parse_args()
    runpy.run_path(os.path.join(HERE, "pages.py"))   # writes intro.html and syntax.html
    os.makedirs(os.path.join(a.out, "data"), exist_ok=True)

    libs = load_libs()
    n_native, n_datalog = lib_decl_counts(libs)

    packs, totals = build_packs(a.out)

    hand_meta, hand_data = [], {}
    router_path = os.path.join(RS, "nested-routers.json")
    router_json = json.loads(read(router_path))
    b1, b2 = read(os.path.join(RS, "nested-routers.b1.rerail")), read(os.path.join(RS, "nested-routers.b2.rerail"))
    hand_data["router"] = {"json": compact(router_json), "gen": display([router_path])["nested-routers"][0], "b1": b1, "b2": b2}
    hand_meta.append({"key": "router", "title": "no-nested-routers", "tags": ["worked example", "typescript"],
                      "summary": "A react-router router nested inside another. Today's JSON, its generated form, the same meaning written by hand, and a more accurate version that follows components across files.",
                      "views": [
                          {"label": "More accurate", "panes": [{"title": "Accurate version .rerail", "src": "b2", "lang": "rr"}, {"title": "Same meaning as the JSON .rerail", "src": "b1", "lang": "rr"}]},
                          {"label": "Today vs .rerail", "panes": [{"title": "Today: JSON", "src": "json", "lang": "json"}, {"title": "Same meaning .rerail", "src": "b1", "lang": "rr"}]},
                          {"label": "Today vs generated", "panes": [{"title": "Today: JSON", "src": "json", "lang": "json"}, {"title": "Generated .rerail", "src": "gen", "lang": "rr"}]},
                      ]})

    fli1, fli2 = read(os.path.join(RS, "function-level-imports.b1.rerail")), read(os.path.join(RS, "function-level-imports.b2.rerail"))
    yaml = git_show(a.ndl, a.yaml_rev, "scripts/lint_specs/lint_function_level_imports.yaml") or "# The earlier YAML port is not available in this checkout\n"
    py = git_show(a.ndl, NDL_COMMIT, "scripts/lint_function_level_imports.py") or "# The Python linter is not available in this checkout\n"
    hand_data["fli"] = {"yaml": yaml, "b1": fli1, "b2": fli2, "py": py}
    hand_meta.append({"key": "fli", "title": "function-level-imports", "tags": ["data-layer", "ratchet"],
                      "summary": "Classifies imports inside functions. One version matches today's Python linter exactly; the accurate version classifies from evidence: proven import cycles, annotation-only use, ImportError guards.",
                      "views": [
                          {"label": "From evidence", "panes": [{"title": "Accurate version .rerail", "src": "b2", "lang": "rr"}, {"title": "Same meaning as the Python linter .rerail", "src": "b1", "lang": "rr"}]},
                          {"label": "Earlier YAML attempt vs .rerail", "panes": [{"title": "Earlier attempt: YAML with embedded SQL", "src": "yaml", "lang": "yaml"}, {"title": "Same meaning as the Python linter .rerail", "src": "b1", "lang": "rr"}]},
                          {"label": "Python linter vs .rerail", "panes": [{"title": "scripts/lint_function_level_imports.py", "src": "py", "lang": "text"}, {"title": "Same meaning as the Python linter .rerail", "src": "b1", "lang": "rr"}]},
                      ]})

    add_data_layer(hand_data, hand_meta, a.dlre, a.ndl)

    with open(os.path.join(a.out, "data", "hand.json"), "w", encoding="utf-8") as fh:
        fh.write(compact(hand_data))

    dl_py, dl_rr = data_layer_sizes(hand_data)
    lib_lines = lambda fam: sum(code_lines(l["src"]) for m, l in libs.items() if m.startswith(fam))
    router_pretty = json.dumps(router_json, indent=2, ensure_ascii=False)
    stats = {"rules": f"{totals.n_rules:,}", "hand_rules": f"{totals.hand_rules:,}", "hand_mb": f"{totals.hand_rr / 1e6:.1f} MB",
             "router_json_lines": str(router_pretty.count("\n") + 1), "router_b1_code": str(code_lines(b1)),
             "dl_py_lines": f"{dl_py:,}", "dl_rr_code": f"{dl_rr:,}",
             "lib_py_lines": f"{lib_lines('python/'):,}", "lib_tsx_lines": f"{lib_lines('tsx/'):,}", "json_mb": f"{totals.total_json / 1e6:.1f} MB", "rr_mb": f"{totals.total_rr / 1e6:.1f} MB",
             "atom_rules": f"{totals.atom_rules:,}", "ungrounded": f"{totals.ungrounded:,}", "lib_native": str(n_native), "lib_datalog": str(n_datalog)}

    def embed(obj):
        return compact(obj).replace("</", "<\\/")

    page = read(os.path.join(HERE, "page.html"))
    page = (page.replace("__LIBS__", embed(libs)).replace("__HAND__", embed(hand_meta)).replace("__PACKS__", embed(packs))
            .replace("__STATS__", embed(stats)).replace("__SYNTAX__", read(os.path.join(HERE, "syntax.html")))
            .replace("__INTRO__", read(os.path.join(HERE, "intro.html"))
                     .replace("@@router_json@@", html.escape(router_pretty)).replace("@@router_b1@@", html.escape(b1.rstrip("\n")))))
    with open(os.path.join(a.out, "index.html"), "w", encoding="utf-8") as fh:
        fh.write(page)
    print(json.dumps({"rules": totals.n_rules, "packs": len(packs), "hand": len(hand_meta), **stats}))


if __name__ == "__main__":
    main()
