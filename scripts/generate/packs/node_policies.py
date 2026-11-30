#!/usr/bin/env python3
"""Writes the Node pack's generated Rerail policies.

Run offline by a maintainer, never in CI:

    python3 scripts/generate/packs/node_policies.py [--tools <dir>] [--root <dir>]

--tools defaults to the nearest `.rerail/tools/node` above the repository (eslint-plugin-n 18.4.1 and globals 17.13.0
installed there; the script refuses other versions). --root (default: the repository) is where the files are
written, for comparing a regeneration against the committed files.

Data read from the pinned tools (through `node`):
- eslint-plugin-n 18.4.1 `lib/unsupported-features/node-builtins.js` NodeBuiltinModules (builtin module names);
- eslint-plugin-n 18.4.1 `lib/rules/no-deprecated-api.js` rawModules and globals (the deprecation trace map);
- globals 17.13.0 `node` (Node's globals).

Writes JSON documents (every other policy of the pack is hand-written: the original
docs/rule-syntax/packs/node/originals/n-no-process-exit.json):
- docs/rule-syntax/packs/node/originals/<id>.json: the JSON originals of the ports in SHIPPED, the ones that pass the
  pack's conformance check on eslint-plugin-n's tests and on the tool-pack's real-code samples (samples.lock); the pack
  ships each as its hand-written translation, packs/node/rules/<id>.rerail, which a change to the original is carried
  into by hand; each one's candidates/rules copy removed;
- packs/node/candidates/rules/<id>.json: every other port. A candidate that passes joins SHIPPED, and the other way;
- packs/node/candidates/probes/rules/<id>.json: the seven probes.
The pack manifests, recordings and the probes' hand-labelled expectations are not written here.

Each port's violations name its rule under suppress.eslint and, for a rule oxlint 1.88.0 implements (OXLINT_NODE_RULES),
under suppress.oxlint. suppress.biome belongs to scripts/generate/packs/biome-suppression.mjs: this script carries each
violation's suppress.biome over from the committed document, and biome-suppression.mjs, run after it, updates it.
A document keeps its committed revision when nothing else in it changes; a shipped one (an original) that changes
bumps it, as biome-suppression.mjs does. A document with no committed version starts at revision 1.

The utilities emulate @eslint-community/eslint-utils' ReferenceTracker (legacy mode) and ESTree shapes over
tree-sitter's. Each port's description (DESCRIPTIONS) is the steer an agent reads, written by hand. Some helpers exist in two spellings (e.g. a string constant matched by
its string_fragment or by its value; member property tested before or after the object) because the committed
policies were authored with both; regeneration reproduces them byte for byte.
"""
import argparse
import json
import os
import re
import subprocess

HERE = os.path.dirname(os.path.abspath(__file__))
REPOSITORY = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
# The pack's directory and its originals' directory, relative to the repository.
PACK = os.path.join("packs", "node")
ORIGINALS = os.path.join("docs", "rule-syntax", "packs", "node", "originals")
PINS = {"eslint-plugin-n": "18.4.1", "globals": "17.13.0"}
# The rules of oxlint 1.88.0's `node` plugin (`oxlint --rules --format json`, scope `node`; oxc tag oxlint_v1.88.0,
# `rules::node::*` in crates/oxc_linter/src/generated/rules_enum.rs). The plugin ports eslint-plugin-node, of which
# eslint-plugin-n is the fork, so a port of `n/<rule>` for one of these names carries suppress.oxlint `<rule>` (as
# set-up's `oxlintRuleOfPort` maps it).
OXLINT_NODE_RULES = {"callback-return", "exports-style", "global-require", "handle-callback-err", "no-exports-assign",
                     "no-mixed-requires", "no-new-require", "no-path-concat", "no-process-env", "no-sync", "no-top-level-await"}
# The ports that pass the pack's conformance check on eslint-plugin-n's tests and on its real-code samples, whose JSON
# originals are written to docs/rule-syntax/packs/node/originals/ (n-no-process-exit, hand-written, ships too); every
# other port is written to packs/node/candidates/rules/. Each is removed from the other directory, so promoting a port
# moves its document.
SHIPPED = {"n-callback-return", "n-exports-style", "n-no-path-concat", "n-prefer-global-buffer", "n-prefer-global-process", "n-global-require", "n-handle-callback-err", "n-hashbang", "n-no-callback-literal",
           "n-no-deprecated-api", "n-no-exports-assign", "n-no-mixed-requires", "n-no-new-require", "n-no-process-env",
           "n-no-sync", "n-prefer-global-console", "n-prefer-global-text-decoder", "n-prefer-global-text-encoder",
           "n-prefer-global-url", "n-prefer-global-url-search-params", "n-prefer-node-protocol", "n-prefer-promises-dns",
           "n-prefer-promises-fs", "n-prefer-global-crypto", "n-prefer-global-timers", "n-prefer-import-assert-strict",
           "n-prefer-process-get-builtin-module", "n-no-unsupported-features-node-builtins", "n-no-unsupported-features-es-builtins",
           "n-no-top-level-await", "n-no-unpublished-bin", "n-no-missing-import", "n-no-missing-require",
           "n-no-unpublished-import", "n-no-unpublished-require", "n-no-extraneous-require"}

INCLUDE = ["**/*.ts", "**/*.mts", "**/*.cts", "**/*.tsx", "**/*.js", "**/*.jsx", "**/*.mjs", "**/*.cjs"]


# ---- pinned data -------------------------------------------------------------------------------------------------

def tools_dir():
    """The toolchain this run reads: the --tools main() was given (it exports it, so modules this one imports read the
    same), else the nearest .rerail/tools/node."""
    return os.environ.get("RERAIL_NODE_POLICIES_TOOLS") or nearest_tools()


def nearest_tools():
    directory = REPOSITORY
    while True:
        candidate = os.path.join(directory, ".rerail", "tools", "node")
        if os.path.isdir(candidate):
            return candidate
        if os.path.dirname(directory) == directory:
            raise SystemExit(f"no .rerail/tools/node above {REPOSITORY}")
        directory = os.path.dirname(directory)


def node_json(tools, cwd, script, *args):
    result = subprocess.run(["node", "--input-type=module", "-e", script, *args], cwd=cwd, capture_output=True, text=True, check=True)
    return json.loads(result.stdout)


def load_data(tools):
    for name, version in PINS.items():
        found = json.load(open(os.path.join(tools, "node_modules", name, "package.json")))["version"]
        if found != version:
            raise SystemExit(f"{name} {found} under {tools}; this generator pins {version}")
    plugin = os.path.join(tools, "node_modules", "eslint-plugin-n")
    builtins = node_json(tools, plugin, 'import { NodeBuiltinModules } from "./lib/unsupported-features/node-builtins.js"; console.log(JSON.stringify(Object.keys(NodeBuiltinModules)))')
    globals_node = node_json(tools, tools, 'import { createRequire } from "node:module"; const require = createRequire(process.cwd() + "/package.json"); console.log(JSON.stringify(require("globals").node))')
    utils_module = os.path.join(tools, "node_modules", "@eslint-community", "eslint-utils", "index.mjs")
    trace = node_json(tools, plugin, r'''
import fs from "node:fs";
import { pathToFileURL } from "node:url";
const U = pathToFileURL(process.argv[1]).href;
let src = fs.readFileSync("lib/rules/no-deprecated-api.js", "utf8");
const base = pathToFileURL(process.cwd() + "/lib/rules/").href;
src = src.replace(/from "(\.\.?\/[^"]+)"/g, (m, p) => `from "${new URL(p, base).href}"`).replace(/from "@eslint-community\/eslint-utils"/, `from "${U}"`);
src = src.replace(/export default \{[\s\S]*$/, "export { rawModules, globals }");
const { rawModules, globals } = await import("data:text/javascript," + encodeURIComponent(src));
const { READ, CALL, CONSTRUCT } = await import(U);
function conv(o) { const r = {}; for (const [k, v] of Object.entries(o)) r[k] = conv(v); if (o[READ]) r.$READ = 1; if (o[CALL]) r.$CALL = 1; if (o[CONSTRUCT]) r.$CONSTRUCT = 1; return r; }
console.log(JSON.stringify({ modules: conv(rawModules), globals: conv(globals) }));
''', utils_module)
    # n/no-unsupported-features/node-builtins' trace maps, each entry's info kept; a map that contains itself
    # (module.Module.Module) is cut where it repeats.
    node_builtin_maps = node_json(tools, plugin, r'''
import { pathToFileURL } from "node:url";
const { NodeBuiltinModules, NodeBuiltinGlobals, NodeBuiltinImportMeta } = await import(pathToFileURL(process.cwd() + "/lib/unsupported-features/node-builtins.js").href);
const { READ, CALL, CONSTRUCT } = await import(pathToFileURL(process.argv[1]).href);
function conv(o, seen) {
  const r = {};
  for (const [k, v] of Object.entries(o)) if (!seen.includes(v)) r[k] = conv(v, [...seen, v]);
  for (const [flag, symbol] of [["$READ", READ], ["$CALL", CALL], ["$CONSTRUCT", CONSTRUCT]]) if (o[symbol]) r[flag] = { supported: o[symbol].supported ?? [], experimental: o[symbol].experimental ?? [] };
  return r;
}
const node = { modules: conv(NodeBuiltinModules, []), globals: conv(NodeBuiltinGlobals, []), meta: conv(NodeBuiltinImportMeta, []) };
// n/no-unsupported-features/es-builtins keeps its trace map private: the rule module, imported with it exported.
let src = (await import("node:fs")).readFileSync("lib/rules/no-unsupported-features/es-builtins.js", "utf8");
const base = pathToFileURL(process.cwd() + "/lib/rules/no-unsupported-features/").href;
src = src.replace(/from "(\.\.?\/[^"]+)"/g, (m, p) => `from "${new URL(p, base).href}"`).replace(/from "@eslint-community\/eslint-utils"/, `from "${pathToFileURL(process.argv[1]).href}"`);
src = src.replace(/export default \{[\s\S]*$/, "export { traceMap }");
const { traceMap } = await import("data:text/javascript," + encodeURIComponent(src));
console.log(JSON.stringify({ node, es: { modules: conv(traceMap.modules, []), globals: conv(traceMap.globals, []) } }));
''', utils_module)
    # Node's isBuiltin, which n/prefer-process-get-builtin-module calls, reads the running Node's builtinModules.
    node_builtins = node_json(tools, tools, 'import { builtinModules } from "node:module"; console.log(JSON.stringify(builtinModules))')
    es_syntax = json.load(open(os.path.join(plugin, "lib", "rules", "no-unsupported-features", "es-syntax.json")))
    return builtins, globals_node, trace, node_builtins, node_builtin_maps, es_syntax


# ---- documents ---------------------------------------------------------------------------------------------------

def suppress(upstream):
    rules = {"eslint": {"rules": [upstream]}}
    if upstream.startswith("n/") and upstream[2:] in OXLINT_NODE_RULES:
        rules["oxlint"] = {"rules": [upstream[2:]]}
    return rules


def policy(rid, upstream, description, checks):
    doc = {"format": "rerail.policy/v1", "id": rid, "revision": 1, "mode": "steer", "description": description,
           "scope": {"include": INCLUDE, "exclude": []}, "clauses": []}
    for check in checks:
        doc["clauses"].append({"id": check["id"], "forbid": {"ast": {"language": "typescript", **check["ast"]}},
                              "violation": {"anchor": check.get("anchor", "witness.span"), "code": upstream, "message": check["message"],
                                            "suppress": suppress(upstream)}})
    return doc


def probe(pid, description, checks):
    doc = policy(pid, pid, description, checks)
    for check in doc["clauses"]:
        check["violation"].pop("suppress", None)
    return doc


def hoist(doc):
    """Clauses that all carry the same utils share them through one define."""
    forbid = [c for c in doc["clauses"] if "forbid" in c]
    shared = [c["forbid"]["ast"].get("utils") for c in forbid]
    if len(forbid) < 2 or any(u is None for u in shared) or any(json.dumps(u, sort_keys=True) != json.dumps(shared[0], sort_keys=True) for u in shared):
        return doc
    for check in forbid:
        del check["forbid"]["ast"]["utils"]
    doc["clauses"] = [{"id": "shared", "define": {"language": "typescript", "utils": shared[0]}}] + forbid
    return doc


def hoist_common(doc):
    """Utilities that two or more clauses carry verbatim, under one id, move to one define, as far as each moved utility
    names only moved ones (a shared utility sees no clause's own); an id whose clauses carry different bodies stays."""
    forbid = [c for c in doc["clauses"] if "forbid" in c]
    bodies, counts = {}, {}
    for check in forbid:
        for uid_, body in check["forbid"]["ast"].get("utils", {}).items():
            text = json.dumps(body, sort_keys=True)
            bodies.setdefault(uid_, set()).add(text)
            counts[uid_] = counts.get(uid_, 0) + 1
    existing = next((c for c in doc["clauses"] if "define" in c and c["define"].get("language") == "typescript" and "utils" in c["define"]), None)
    known = set(existing["define"]["utils"]) if existing else set()
    shared = {u for u in counts if counts[u] >= 2 and len(bodies[u]) == 1 and u not in known}

    def named(value):
        if isinstance(value, dict):
            yield from ([value["matches"]] if isinstance(value.get("matches"), str) else [])
            for item in value.values():
                yield from named(item)
        elif isinstance(value, list):
            for item in value:
                yield from named(item)

    texts = {u: json.loads(next(iter(bodies[u]))) for u in shared}
    while True:
        stay = {u for u in shared if any(n not in shared and n not in known for n in named(texts[u]))}
        if not stay:
            break
        shared -= stay
    if not shared:
        return doc
    for check in forbid:
        utils = check["forbid"]["ast"].get("utils")
        if utils:
            for u in shared & set(utils):
                del utils[u]
            if not utils:
                del check["forbid"]["ast"]["utils"]
    if existing is not None:
        existing["define"]["utils"].update({u: texts[u] for u in sorted(shared)})
        return doc
    define = {"id": "shared", "define": {"language": "typescript", "utils": {u: texts[u] for u in sorted(shared)}}}
    doc["clauses"] = [define] + [c for c in doc["clauses"] if "forbid" not in c] + forbid
    return doc


RULE_RELATIONS = ("has", "inside", "follows", "precedes", "not")
BINDING_RULES = ("site", "value", "occurrence")


def rule_positions(rule):
    """Yields (holder, key) for every AST rule nested in `rule` (relations, `any`/`all` items, a binding's sub-rules)."""
    if not isinstance(rule, dict):
        return
    for key in RULE_RELATIONS:
        if isinstance(rule.get(key), dict):
            yield rule, key
            yield from rule_positions(rule[key])
    for key in ("any", "all"):
        for index, item in enumerate(rule.get(key) or []):
            if isinstance(item, dict):
                yield rule[key], index
                yield from rule_positions(item)
    binding = (rule.get("resolves") or {}).get("binding") if isinstance(rule.get("resolves"), dict) else None
    if isinstance(binding, dict):
        for key in BINDING_RULES:
            if isinstance(binding.get(key), dict):
                yield binding, key
                yield from rule_positions(binding[key])


def direct_positions(rule):
    """The AST rules directly inside `rule` (one level of `rule_positions`)."""
    if not isinstance(rule, dict):
        return
    for key in RULE_RELATIONS:
        if isinstance(rule.get(key), dict):
            yield rule, key
    for key in ("any", "all"):
        for index, item in enumerate(rule.get(key) or []):
            if isinstance(item, dict):
                yield rule[key], index
    binding = (rule.get("resolves") or {}).get("binding") if isinstance(rule.get("resolves"), dict) else None
    if isinstance(binding, dict):
        for key in BINDING_RULES:
            if isinstance(binding.get(key), dict):
                yield binding, key


def references_of(value):
    if isinstance(value, dict):
        if isinstance(value.get("matches"), str):
            yield value["matches"]
        for item in value.values():
            yield from references_of(item)
    elif isinstance(value, list):
        for item in value:
            yield from references_of(item)


def binds_captures(value):
    if isinstance(value, dict):
        return "pattern" in value or "compare" in value or any(binds_captures(item) for item in value.values())
    if isinstance(value, list):
        return any(binds_captures(item) for item in value)
    return False


def compact_doc(doc, minimum=64):
    """Writes each AST sub-rule the document spells out more than once (64 canonical bytes or more, its own: no `field`
    or `stopBy` of the relation holding it, no captures, naming only shared utilities) once, as a shared utility of the
    document's TypeScript define that every copy calls (`matches`): the conformance check's compact gate counts a
    subtree written out twice as expansion. Clause utilities that two or more clauses carry verbatim are shared first."""
    # A copy: the generators share fragment objects (FIRST, NOT_TAGGED, …) between rules and documents.
    doc = hoist_common(json.loads(json.dumps(doc)))
    define = next((c for c in doc["clauses"] if "define" in c and c["define"].get("language") == "typescript" and "utils" in c["define"]), None)
    if define is None:
        define = {"id": "shared", "define": {"language": "typescript", "utils": {}}}
        at = next((i for i, c in enumerate(doc["clauses"]) if "define" not in c), len(doc["clauses"]))
        doc["clauses"].insert(at, define)
    shared = define["define"]["utils"]

    def canonical(value):
        return json.dumps(value, sort_keys=True, separators=(",", ":"))

    def eligible(value):
        return not ("field" in value or "stopBy" in value or set(value) == {"matches"})

    def roots():
        for clause in doc["clauses"]:
            ast = (clause.get("forbid") or {}).get("ast")
            if ast is not None:
                if isinstance(ast.get("rule"), dict):
                    yield ast, "rule"
                for name in list((ast.get("utils") or {}).keys()):
                    yield ast["utils"], name
        for name in list(shared.keys()):
            yield shared, name

    def positions():
        for holder, key in roots():
            yield holder, key, True
            for inner_holder, inner_key in rule_positions(holder[key]):
                yield inner_holder, inner_key, False

    # A repeated nthChild or count term of a rule becomes a rule of its own (`{"nthChild": …}`), called from the rule's
    # `all`, so the loop below can share it.
    split = {}
    for holder, key in list(roots()):
        for h, k in [(holder, key)] + list(rule_positions(holder[key])):
            for term in ("nthChild", "count"):
                if isinstance(h[k], dict) and isinstance(h[k].get(term), dict):
                    split.setdefault(canonical({term: h[k][term]}), []).append((h, k, term))
    for text, places in split.items():
        if len(places) < 2 or len(text) < minimum:
            continue
        for h, k, term in places:
            rule = h[k]
            value = rule.pop(term)
            rule["all"] = [*rule.get("all", []), {term: value}]

    serial = 0
    while True:
        # One pass: every eligible position's text, and whether a position above it (in the same root) is a repeat
        # too, so only the outermost repeats are extracted this round (what they hold is extracted with them).
        found = []
        counts = {}
        for holder, key in list(roots()):
            # Walk depth-first, carrying the nearest eligible ancestor's index into `found`.
            def walk(h, k, parent, skip_self):
                value = h[k]
                index = None
                if not skip_self and eligible(value):
                    text = canonical(value)
                    if len(text) >= minimum:
                        index = len(found)
                        found.append((h, k, text, parent))
                        counts[text] = counts.get(text, 0) + 1
                for inner_holder, inner_key in direct_positions(value):
                    walk(inner_holder, inner_key, index if index is not None else parent, False)
            walk(holder, key, None, holder is shared)
        repeated = {text for text, n in counts.items()
                    if n >= 2 and not binds_captures(json.loads(text)) and all(name in shared for name in references_of(json.loads(text)))}

        def nested(parent):
            while parent is not None:
                if found[parent][2] in repeated:
                    return True
                parent = found[parent][3]
            return False

        chosen = {}
        for h, k, text, parent in found:
            if text in repeated and not nested(parent):
                chosen.setdefault(text, []).append((h, k))
        chosen = {text: places for text, places in chosen.items() if len(places) >= 2}
        if not chosen:
            break
        for text in sorted(chosen, key=lambda text: (-len(text), text)):
            serial += 1
            name = f"c{serial}"
            while name in shared:
                serial += 1
                name = f"c{serial}"
            shared[name] = json.loads(text)
            for h, k in chosen[text]:
                h[k] = {"matches": name}
    if not shared:
        doc["clauses"].remove(define)
    return doc


# ---- shared rule fragments -----------------------------------------------------------------------------------------

NOT_TAGGED = {"not": {"has": {"field": "arguments", "kind": "template_string"}}}
NOT_COMMENT = {"not": {"kind": "comment"}}
FIRST = {"position": 1, "ofRule": NOT_COMMENT}
LAST = {"position": 1, "reverse": True, "ofRule": NOT_COMMENT}
SECOND_LAST = {"position": 2, "reverse": True, "ofRule": NOT_COMMENT}
# No sourceType is pinned.
# eslint-plugin-n's configs give each file its module system by extension and package.json `type` alone
# (flat/mixed-esm-and-cjs: .mjs/.mts modules, .cjs/.cts CommonJS, any other file a module only under `type: module`,
# CommonJS otherwise and without a manifest), so the rules that reach CommonJS names through scope read it so too.
FILE_LO = {"moduleSystem": "package-type"}
NODE_LO = {**FILE_LO, "globals": {"process": "readonly"}}
# Each port's description: the steer an agent reads.
DESCRIPTIONS = {
    "n-callback-return": "Return right after calling a callback named callback, cb or next; otherwise the function keeps running and the callback can fire twice.",
    "n-exports-style": "Use module.exports instead of the bare exports shortcut in CommonJS files, for one consistent export style.",
    "n-global-require": "Keep require() calls at the top level of a module, not inside functions or blocks; nested requires hide dependencies and load synchronously mid-run.",
    "n-handle-callback-err": "Handle the err parameter of error-first callbacks instead of leaving it unused; ignoring it silently swallows failures.",
    "n-hashbang": "Start the files that package.json lists as bin executables with a node shebang line, and leave the shebang off every other file.",
    "n-no-callback-literal": "Pass an Error or null, not a string, number, array or object literal, as the first argument of error-first callbacks named callback or cb.",
    "n-no-deprecated-api": "Avoid deprecated Node.js APIs, such as new Buffer() or the domain module; they may be removed and usually have safer replacements.",
    "n-no-exports-assign": "Don't assign to exports in CommonJS files; it breaks the link to module.exports, so assign to module.exports instead.",
    "n-no-mixed-requires": "Keep require() declarations separate from other variable declarations instead of mixing them in one statement.",
    "n-no-new-require": "Don't use new directly on a require() call; require the module into a variable first, then construct it, for readability.",
    "n-no-path-concat": "Use path.join() or path.resolve() instead of concatenating __dirname, __filename or import.meta paths with strings; hand-built paths break across platforms.",
    "n-no-process-env": "Avoid reading process.env directly; pass configuration in explicitly so dependencies on the environment stay visible and testable.",
    "n-no-sync": "Avoid calling methods whose name ends in Sync, such as readFileSync; they block the Node.js event loop.",
    "n-no-top-level-await": "Avoid top-level await in modules npm publishes; require() cannot load an ES module that uses it, so move the await into an async function the module exports or calls.",
    "n-no-unpublished-bin": "Publish every file package.json lists as a bin executable: keep it in package.json's files field and out of .npmignore, or npm leaves the command out of the package.",
    "n-file-extension-in-import": "Spell out the file extension in relative and absolute import specifiers, such as ./util.js; Node.js ES modules add none, so ./util fails to load.",
    "n-no-extraneous-import": "Import only packages package.json lists in its dependency fields (or the workspace root's package.json does); an unlisted package loads only while something else happens to install it.",
    "n-no-extraneous-require": "Require only packages package.json lists in its dependency fields (or the workspace root's package.json does); an unlisted package loads only while something else happens to install it.",
    "n-no-missing-import": "Import only modules that exist: each import source must resolve, as Node.js resolves it, to an installed package or a file in the repository.",
    "n-no-missing-require": "Require only modules that exist: each require() target must resolve, as Node.js resolves it, to an installed package or a file in the repository.",
    "n-no-unpublished-import": "In a file npm publishes, do not import files npm leaves out of the package or packages listed only in devDependencies; the published package cannot load them.",
    "n-no-unpublished-require": "In a file npm publishes, do not require files npm leaves out of the package or packages listed only in devDependencies; the published package cannot load them.",
    "n-prefer-global-buffer": "Use the global Buffer instead of importing or requiring it from the buffer module; it is always available in Node.js.",
    "n-no-restricted-import": "Do not import the modules this repository restricts (the restricted option).",
    "n-no-restricted-require": "Do not require the modules this repository restricts (the restricted option).",
    "n-no-unsupported-features-es-builtins": "Use only the ECMAScript built-ins that every Node.js version in the package's engines.node range provides, or raise that range.",
    "n-no-unsupported-features-es-syntax": "Use only the ECMAScript syntax that every Node.js version in the package's engines.node range supports, or raise that range.",
    "n-no-unsupported-features-node-builtins": "Use only the Node.js built-in APIs that every Node.js version in the package's engines.node range provides, or raise that range.",
    "n-prefer-global-crypto": "Use the global crypto object instead of reading webcrypto from the crypto module; Node.js provides it as a global.",
    "n-prefer-global-timers": "Use the global timer functions, such as setTimeout, instead of reading them from the timers module.",
    "n-prefer-import-assert-strict": "Import node:assert/strict instead of node:assert, so assertions use strict equality.",
    "n-prefer-process-get-builtin-module": "Load Node.js built-in modules with process.getBuiltinModule() instead of require() or await import(), when the project's Node versions support it.",
    "n-prefer-global-console": "Use the global console instead of importing or requiring the console module; it is always available in Node.js.",
    "n-prefer-global-process": "Use the global process instead of importing or requiring the process module; it is always available in Node.js.",
    "n-prefer-global-text-decoder": "Use the global TextDecoder instead of importing or requiring it from the util module; it is always available in Node.js.",
    "n-prefer-global-text-encoder": "Use the global TextEncoder instead of importing or requiring it from the util module; it is always available in Node.js.",
    "n-prefer-global-url": "Use the global URL instead of importing or requiring it from the url module; it is always available in Node.js.",
    "n-prefer-global-url-search-params": "Use the global URLSearchParams instead of importing or requiring it from the url module; it is always available in Node.js.",
    "n-prefer-node-protocol": "Load Node.js built-in modules with the node: prefix, such as node:fs, when the project's Node versions support it; it marks them as built-ins npm packages can't shadow.",
    "n-prefer-promises-dns": "Use the promise-based dns API instead of the callback-style dns functions and Resolver, for cleaner async code.",
    "n-prefer-promises-fs": "Use the promise-based fs API instead of callback-style fs functions such as readFile and writeFile, for cleaner async code.",
}


def esc(text):
    return re.escape(text)


def alt_rx(names):
    return "^(?:" + "|".join(esc(n) for n in names) + ")$"


def op(rx):
    return {"has": {"field": "operator", "regex": rx}}


def str_fragment_const(rx):
    """A string or substitution-free template whose string_fragment matches."""
    return {"any": [{"kind": "string", "has": {"kind": "string_fragment", "regex": rx}},
                    {"kind": "template_string", "not": {"has": {"kind": "template_substitution"}}, "has": {"kind": "string_fragment", "regex": rx}}]}


def str_const(rx):
    """A string or substitution-free template whose decoded value matches (getStringIfConstant)."""
    return {"any": [{"kind": "string"}, {"kind": "template_string", "not": {"has": {"kind": "template_substitution"}}}], "value": {"regex": rx}}


def first_arg(rx):
    return {"has": {"field": "arguments", "kind": "arguments", "has": {"nthChild": FIRST, **str_const(rx)}}}


def key_named(rx):
    return {"any": [{"kind": "property_identifier", "regex": rx}, str_const(rx), {"kind": "computed_property_name", "has": str_const(rx)}]}


def ident(name):
    return {"kind": "identifier", "regex": f"^{name}$", "resolves": {"global": [name]}}


def member_object_first(obj_util, rx):
    return {"any": [{"kind": "member_expression", "all": [{"has": {"field": "object", "matches": obj_util}}, {"has": {"field": "property", "kind": "property_identifier", "regex": rx}}]},
                    {"kind": "subscript_expression", "all": [{"has": {"field": "object", "matches": obj_util}}, {"has": {"field": "index", **str_const(rx)}}]}]}


def member_property_first(obj_util, rx):
    return {"any": [{"kind": "member_expression", "all": [{"has": {"field": "property", "kind": "property_identifier", "regex": rx}}, {"has": {"field": "object", "matches": obj_util}}]},
                    {"kind": "subscript_expression", "all": [{"has": {"field": "index", **str_const(rx)}}, {"has": {"field": "object", "matches": obj_util}}]}]}


def pattern_from(value_util):
    """An object pattern destructuring `value_util` (declarator, assignment or default)."""
    return {"kind": "object_pattern", "any": [
        {"inside": {"kind": "variable_declarator", "field": "name", "has": {"field": "value", "matches": value_util}}},
        {"inside": {"kind": "assignment_expression", "field": "left", "has": {"field": "right", "matches": value_util}}},
        {"inside": {"kind": "assignment_pattern", "field": "left", "has": {"field": "right", "matches": value_util}}}]}


# ---- module references (ReferenceTracker, legacy mode) ---------------------------------------------------------------

# An aliasing branch below reads every occurrence of a binding, once per reference it tests: quadratic in a file that
# references an imported or const function thousands of times. No running program reassigns an import or a const, so
# for the n/prefer-promises ports, which read every call, those bindings skip the branch.
NOT_REASSIGNABLE = [{"not": {"resolves": {"binding": {"form": "import"}}}},
                    {"not": {"resolves": {"binding": {"site": {"kind": "variable_declarator", "has": {"field": "name", "kind": "identifier"},
                                                               "inside": {"kind": "lexical_declaration", "regex": "^const\\b"}}}}}}]


def occurrence_branch(occurrence, guarded):
    """An identifier whose binding has an `occurrence`; `guarded` skips bindings no running program reassigns."""
    return {"kind": "identifier", **({"all": NOT_REASSIGNABLE} if guarded else {}), "resolves": {"binding": {"occurrence": occurrence}}}


def module_utils(rx, guarded=False):
    """module-call: require(M) with the global require or process.getBuiltinModule(M) with the global process;
    module-value: that call or a constant alias, an ESM default/namespace import (and its .default). `guarded`: see
    `NOT_REASSIGNABLE`."""
    return {
        "require-callee": {"any": [{"kind": "identifier", "regex": "^require$", "resolves": {"global": ["require"]}},
                                   {"kind": "parenthesized_expression", "has": {"matches": "require-callee"}}]},
        "builtin-callee": {"any": [{"kind": "member_expression", "all": [
            {"has": {"field": "object", "kind": "identifier", "regex": "^process$", "resolves": {"global": ["process"]}}},
            {"has": {"field": "property", "kind": "property_identifier", "regex": "^getBuiltinModule$"}}]},
            {"kind": "parenthesized_expression", "has": {"matches": "builtin-callee"}}]},
        "module-call": {"kind": "call_expression", **NOT_TAGGED, "all": [first_arg(rx), {"has": {"field": "function", "any": [{"matches": "require-callee"}, {"matches": "builtin-callee"}]}}]},
        "module-value": {"any": [{"matches": "module-call"},
                                 {"kind": "parenthesized_expression", "has": {"matches": "module-value"}},
                                 {"kind": "assignment_expression", "has": {"field": "right", "matches": "module-value"}},
                                 {"kind": "identifier", "resolves": {"binding": {"destructuredValue": False, "value": {"matches": "module-value"}}}},
                                 occurrence_branch({"inside": {"kind": "assignment_expression", "field": "left", "has": {"field": "right", "matches": "module-value"}}}, guarded),
                                 {"matches": "esm-ref"},
                                 {"kind": "member_expression", "all": [{"has": {"field": "object", "matches": "esm-ref"}}, {"has": {"field": "property", "kind": "property_identifier", "regex": "^default$"}}]}]},
        "esm-source": {"kind": "string", "has": {"kind": "string_fragment", "regex": rx}},
        "esm-whole-module": {"any": [{"kind": "namespace_import"}, {"kind": "import_clause"}, {"kind": "identifier", "inside": {"kind": "import_clause"}}],
                             "inside": {"stopBy": "end", "kind": "import_statement", "has": {"field": "source", "matches": "esm-source"}}},
        "esm-ref": {"kind": "identifier", "resolves": {"binding": {"site": {"matches": "esm-whole-module"}}}},
    }


def prefer_global_checks(rx, prop, mod, messages=None):
    """`prop`: the member the global is, a name or a tuple of names (one export-all clause each, as upstream reports
    `export *` once per member it re-exports; its message formats `{name}`); `messages` overrides the member clauses'
    messages, by clause id, where the global is not named `prop`."""
    utils = module_utils(rx)
    if prop is None:
        return [{"id": "module-call", "ast": {"languageOptions": NODE_LO, "utils": utils, "rule": {"matches": "module-call"}}, "message": f"Use the global {mod} instead of requiring the {mod} module."},
                {"id": "esm-declaration", "ast": {"languageOptions": NODE_LO, "utils": utils, "rule": {"any": [{"kind": "import_statement"}, {"kind": "export_statement"}], "has": {"field": "source", "matches": "esm-source"}}}, "message": f"Use the global {mod} instead of importing or re-exporting the {mod} module."}]
    names = prop if isinstance(prop, tuple) else (prop,)
    prx = f"^(?:{'|'.join(names)})$" if isinstance(prop, tuple) else f"^{prop}$"
    messages = {
        "member": f"Use the global {prop} instead of reading {prop} from the {mod} module.",
        "destructured": f"Drop {prop} from this destructuring and use the global {prop} instead.",
        "esm-specifier": f"Remove {prop} from this import or export and use the global {prop} instead.",
        "esm-export-all": f"Re-export only the names you need from the {mod} module; {prop} is already a global.",
        **(messages or {})}
    pattern = {"kind": "object_pattern", "any": [
        {"inside": {"kind": "variable_declarator", "field": "name", "has": {"field": "value", "matches": "module-value"}}},
        {"inside": {"kind": "assignment_expression", "field": "left", "has": {"field": "right", "matches": "module-value"}}},
        {"inside": {"kind": "assignment_pattern", "field": "left", "has": {"field": "right", "matches": "module-value"}}}]}
    return [
        {"id": "member", "ast": {"languageOptions": NODE_LO, "utils": utils, "rule": {"any": [
            {"kind": "member_expression", "all": [{"has": {"field": "object", "matches": "module-value"}}, {"has": {"field": "property", "kind": "property_identifier", "regex": prx}}]},
            {"kind": "subscript_expression", "all": [{"has": {"field": "object", "matches": "module-value"}}, {"has": {"field": "index", **str_const(prx)}}]}]}}, "message": messages["member"]},
        {"id": "destructured", "ast": {"languageOptions": NODE_LO, "utils": utils, "rule": {"inside": pattern, "any": [
            {"kind": "shorthand_property_identifier_pattern", "regex": prx},
            {"kind": "pair_pattern", "has": {"field": "key", "any": [{"kind": "property_identifier", "regex": prx}, str_const(prx), {"kind": "computed_property_name", "has": str_const(prx)}]}},
            {"kind": "object_assignment_pattern", "has": {"field": "left", "kind": "shorthand_property_identifier_pattern", "regex": prx}}]}}, "message": messages["destructured"]},
        {"id": "esm-specifier", "ast": {"languageOptions": NODE_LO, "utils": utils, "rule": {"any": [
            {"kind": "import_specifier", "has": {"field": "name", "regex": prx}, "inside": {"stopBy": "end", "kind": "import_statement", "has": {"field": "source", "matches": "esm-source"}}},
            {"kind": "export_specifier", "has": {"field": "name", "regex": prx}, "inside": {"stopBy": "end", "kind": "export_statement", "has": {"field": "source", "matches": "esm-source"}}}]}}, "message": messages["esm-specifier"]},
    ] + [
        {"id": "esm-export-all" if len(names) == 1 else f"esm-export-all-{name.lower()}",
         "ast": {"languageOptions": NODE_LO, "utils": utils, "rule": {"kind": "export_statement", "has": {"field": "source", "matches": "esm-source"}, "not": {"has": {"kind": "export_clause"}}}},
         "message": messages["esm-export-all"].format(name=name)} for name in names]


TIMERS = ("clearImmediate", "clearInterval", "clearTimeout", "setImmediate", "setInterval", "setTimeout")
PREFER_GLOBAL = {
    "buffer": ("^(?:node:)?buffer$", "Buffer", "buffer"),
    "console": ("^(?:node:)?console$", None, "console"),
    "process": ("^(?:node:)?process$", None, "process"),
    "url": ("^(?:node:)?url$", "URL", "url"),
    "url-search-params": ("^(?:node:)?url$", "URLSearchParams", "url"),
    "text-decoder": ("^(?:node:)?util$", "TextDecoder", "util"),
    "text-encoder": ("^(?:node:)?util$", "TextEncoder", "util"),
    "crypto": ("^(?:node:)?crypto$", "webcrypto", "crypto", {
        "member": "Use the global crypto instead of reading webcrypto from the crypto module.",
        "destructured": "Drop webcrypto from this destructuring and use the global crypto instead.",
        "esm-specifier": "Remove webcrypto from this import or export and use the global crypto instead.",
        "esm-export-all": "Re-export only the names you need from the crypto module; its webcrypto is the global crypto."}),
    "timers": ("^(?:node:)?timers$", TIMERS, "timers", {
        "member": "Use the global timer function instead of reading it from the timers module.",
        "destructured": "Drop the timer functions from this destructuring and use the global ones instead.",
        "esm-specifier": "Remove the timer functions from this import or export and use the global ones instead.",
        "esm-export-all": "Re-export only the names you need from the timers module; this export * also re-exports {name}, which is a global."}),
}


def prefer_global_docs():
    docs = []
    for name, (rx, prop, mod, *messages) in PREFER_GLOBAL.items():
        docs.append(hoist(policy(f"n-prefer-global-{name}", f"n/prefer-global/{name}", DESCRIPTIONS[f"n-prefer-global-{name}"], prefer_global_checks(rx, prop, mod, *messages))))
    return docs


def fn_utils(rx_mod, rx_fn, guarded=False):
    """fn-value: a value naming member rx_fn of the module: a member, a constant alias, a destructured property or an
    import specifier. `guarded`: see `NOT_REASSIGNABLE`."""
    utils = module_utils(rx_mod, guarded)
    utils["fn-value"] = {"any": [member_object_first("module-value", rx_fn),
                                 {"kind": "parenthesized_expression", "has": {"matches": "fn-value"}},
                                 {"kind": "identifier", "resolves": {"binding": {"destructuredValue": False, "value": {"matches": "fn-value"}}}},
                                 occurrence_branch({"any": [
                                     {"kind": "shorthand_property_identifier_pattern", "regex": rx_fn, "inside": pattern_from("module-value")},
                                     {"kind": "identifier", "inside": {"kind": "pair_pattern", "field": "value", "has": {"field": "key", **key_named(rx_fn)}, "inside": pattern_from("module-value")}},
                                     {"kind": "identifier", "inside": {"kind": "object_assignment_pattern", "has": {"field": "left", "kind": "shorthand_property_identifier_pattern", "regex": rx_fn}, "inside": pattern_from("module-value")}}]}, guarded),
                                 {"kind": "identifier", "resolves": {"binding": {"site": {"kind": "import_specifier", "has": {"field": "name", "regex": rx_fn},
                                                                                          "inside": {"stopBy": "end", "kind": "import_statement", "has": {"field": "source", "matches": "esm-source"}}}}}}]}
    return utils


# Upstream also reports `watch`; Rerail does not (declared in packs/node/divergences.json): fs.promises.watch
# returns an async iterator of change events, not an FSWatcher, so it is not a drop-in replacement.
FS_FNS = "access copyFile open rename truncate rmdir mkdir readdir readlink symlink lstat stat link unlink chmod lchmod lchown chown utimes realpath mkdtemp writeFile appendFile readFile cp glob lutimes opendir rm statfs".split()
DNS_CALL = "lookup lookupService getServers resolve resolve4 resolve6 resolveAny resolveCname resolveMx resolveNaptr resolveNs resolvePtr resolveSoa resolveSrv resolveTxt reverse setServers".split()


def plain_alt(names):
    return "^(?:" + "|".join(names) + ")$"


def promises_utils(mod, rx_fn):
    """`fn_utils` for an n/prefer-promises port, guarded, with file-names-module: a file holding a string naming the
    module, which every call the port reports needs (a needle, `mod` or an escape, anchors the walk)."""
    return {"file-names-module": {"kind": "program", "has": {
        "stopBy": "end", "any": [{"kind": "string"}, {"kind": "template_string", "not": {"has": {"kind": "template_substitution"}}}],
        "regex": f"{mod}|\\\\", "value": {"regex": f"^(?:node:)?{mod}$"}}},
        **fn_utils(f"^(?:node:)?{mod}$", rx_fn, guarded=True)}


IN_FILE_NAMING_MODULE = {"inside": {"stopBy": "end", "matches": "file-names-module"}}


def prefer_promises_docs():
    docs = []
    for mod, calls, constructs in (("fs", FS_FNS, []), ("dns", DNS_CALL, ["Resolver"])):
        checks = [{"id": "call", "ast": {"languageOptions": NODE_LO, "utils": promises_utils(mod, plain_alt(calls)),
                                         "rule": {"kind": "call_expression", **IN_FILE_NAMING_MODULE, **NOT_TAGGED, "has": {"field": "function", "matches": "fn-value"}}}, "message": f"Use the {mod}.promises version of this function and await it instead of passing a callback."}]
        if constructs:
            checks.append({"id": "construct", "ast": {"languageOptions": NODE_LO, "utils": promises_utils(mod, plain_alt(constructs)),
                                                      "rule": {"kind": "new_expression", **IN_FILE_NAMING_MODULE, "has": {"field": "constructor", "matches": "fn-value"}}}, "message": f"Construct {mod}.promises.Resolver instead of the callback-style {mod}.Resolver."})
        docs.append(policy(f"n-prefer-promises-{mod}", f"n/prefer-promises/{mod}", DESCRIPTIONS[f"n-prefer-promises-{mod}"], checks))
    return docs


def no_path_concat_doc():
    slash_text = {"any": [{"kind": "string_fragment", "regex": "^/"}, {"kind": "escape_sequence", "regex": "^\\\\/$"}]}
    from node_es_syntax.globals import WRITE_SLOT
    utils = fn_utils("^(?:node:)?path$", "^sep$")
    # ReferenceTracker skips a global the file writes anywhere (isModifiedGlobal): after `__dirname = '.'` it is not
    # Node's __dirname. One verdict per name at the program, as node_es_syntax/globals.py does.
    wrapper_names = ("__dirname", "__filename")
    for name in wrapper_names:
        utils[f"modified:{name}"] = {"kind": "program", "has": {"stopBy": "end", "any": [{"kind": "identifier"}, {"kind": "shorthand_property_identifier_pattern"}],
                                                                "regex": f"^{name}$", "resolves": {"global": [name]}, "matches": "write-slot"}}
    utils["write-slot"] = WRITE_SLOT
    utils["path-source"] = {"any": [
        *({"kind": "identifier", "regex": f"^{name}$", "resolves": {"global": [name]}, "not": {"inside": {"stopBy": "end", "kind": "program", "matches": f"modified:{name}"}}}
          for name in wrapper_names),
        {"kind": "member_expression", "all": [{"has": {"field": "object", "kind": "meta_property"}}, {"has": {"field": "property", "kind": "property_identifier", "regex": "^(?:dirname|filename|url)$"}}]},
        {"kind": "subscript_expression", "all": [{"has": {"field": "object", "kind": "meta_property"}}, {"has": {"field": "index", **str_const("^(?:dirname|filename|url)$")}}]}]}
    utils["first-slash"] = {"any": [
        {"any": [{"kind": "string"}, {"kind": "template_string", "not": {"has": {"kind": "template_substitution"}}}], "value": {"startsWith": "/"}},
        {"any": [{"kind": "identifier"}, {"kind": "member_expression"}], "value": {"startsWith": "/", "follow": True}},
        {"matches": "fn-value"},
        {"kind": "assignment_expression", "has": {"field": "right", "matches": "first-slash"}},
        {"kind": "binary_expression", "has": {"field": "left", "matches": "first-slash"}},
        {"kind": "binary_expression", "all": [op("^(?:\\|\\||&&|\\?\\?)$"), {"has": {"field": "right", "matches": "first-slash"}}]},
        {"kind": "ternary_expression", "any": [{"has": {"field": "consequence", "matches": "first-slash"}}, {"has": {"field": "alternative", "matches": "first-slash"}}]},
        {"kind": "parenthesized_expression", "has": {"matches": "first-slash"}},
        {"kind": "template_string", "has": {"nthChild": 1, "any": [slash_text, {"kind": "template_substitution", "has": {"matches": "first-slash"}}]}}]}
    # __dirname/__filename are CommonJS wrapper bindings: declared only where the file is CommonJS.
    commonjs = {"when": {"sourceType": "commonjs"}, "languageOptions": {**FILE_LO, "globals": {"process": "readonly", "__dirname": "readonly", "__filename": "readonly"}}}
    other = {"when": {"sourceType": ["script", "module"]}, "languageOptions": NODE_LO}
    checks = []
    for suffix, options in (("", other), ("-commonjs", commonjs)):
        checks += [
            {"id": "binary" + suffix, "ast": {**options, "utils": utils, "rule": {"kind": "binary_expression", "all": [op("^\\+$"), {"has": {"field": "left", "matches": "path-source"}}, {"has": {"field": "right", "matches": "first-slash"}}]}}, "message": "Build this path with path.join() or path.resolve() instead of concatenating strings."},
            {"id": "template" + suffix, "ast": {**options, "utils": utils, "rule": {"kind": "template_string", "has": {"kind": "template_substitution", "has": {"matches": "path-source"},
                                                                                                                       "precedes": {"any": [slash_text, {"kind": "template_substitution", "has": {"matches": "first-slash"}}]}}}}, "message": "Build this path with path.join() or path.resolve() instead of a template string."}]
    return hoist(policy("n-no-path-concat", "n/no-path-concat", DESCRIPTIONS["n-no-path-concat"], checks))


def prefer_node_protocol_doc(builtins):
    plain = [k for k in builtins if not k.startswith("node:") and "node:" + k in builtins]
    builtin = {"kind": "string", "value": {"regex": "^(?:" + "|".join(re.escape(b).replace("\\/", "/") for b in plain) + ")$"}}
    require_call = {"kind": "call_expression", "not": {"has": {"kind": "optional_chain"}}, "has": {"field": "function", "kind": "identifier", "regex": "^require$"}}
    get_builtin_module = {"kind": "call_expression", "has": {"field": "function", "any": [
        {"kind": "member_expression", "all": [{"has": {"field": "property", "kind": "property_identifier", "regex": "^getBuiltinModule$"}},
                                              {"has": {"field": "object", "any": [{"kind": "identifier", "regex": "^process$"},
                                                                                  {"kind": "member_expression", "all": [{"has": {"field": "object", "kind": "identifier", "regex": "^globalThis$"}}, {"has": {"field": "property", "kind": "property_identifier", "regex": "^process$"}}]},
                                                                                  {"kind": "subscript_expression", "all": [{"has": {"field": "object", "kind": "identifier", "regex": "^globalThis$"}}, {"has": {"field": "index", **str_fragment_const("^process$")}}]}]}}]},
        {"kind": "subscript_expression", "all": [{"has": {"field": "index", **str_fragment_const("^getBuiltinModule$")}}, {"has": {"field": "object", "kind": "identifier", "regex": "^process$"}}]}]}}
    import_call = {"kind": "call_expression", "has": {"field": "function", "kind": "import"}}

    def first_argument_of(call):
        return {"nthChild": FIRST, "inside": {"kind": "arguments", "inside": {"field": "arguments", **call}}}

    message = "Prefer `node:<module>` over `<module>`."
    # isEnablingThisRule: the configured Node range must be a subset of supportedRangeForEsm, and for require also of
    # supportedRangeForCjs, which lies inside it (so the require gate is that range alone); getBuiltinModule is ungated.
    esm = {"package": {"nodeVersion": {"subsetOf": "^12.20.0 || >=14.13.1"}}}
    cjs = {"package": {"nodeVersion": {"subsetOf": "^14.18.0 || >=16.0.0"}}}
    checks = [
        {"id": "require", "ast": {"file": cjs, "rule": {**builtin, "nthChild": FIRST, "inside": {"kind": "arguments", "not": {"has": {"nthChild": {"position": 2, "ofRule": NOT_COMMENT}}}, "inside": {"field": "arguments", **require_call}}}}, "message": message},
        {"id": "get-builtin-module", "ast": {"rule": {**builtin, **first_argument_of(get_builtin_module)}}, "message": message},
        {"id": "import-export-source", "ast": {"file": esm, "rule": {**builtin, "inside": {"field": "source", "any": [{"kind": "import_statement"}, {"kind": "export_statement"}]}}}, "message": message},
        {"id": "import-expression", "ast": {"file": esm, "rule": {**builtin, **first_argument_of(import_call)}}, "message": message}]
    return policy("n-prefer-node-protocol", "n/prefer-node-protocol", DESCRIPTIONS["n-prefer-node-protocol"], checks)


# visitImport's targets: the string source of an import or export declaration, or the literal of an import() (ESTree's
# Literal: a string, number, boolean, null or regular expression, whose String() is the name).
IMPORT_SOURCE = {"any": [
    {"kind": "string", "inside": {"field": "source", "any": [{"kind": "import_statement"}, {"kind": "export_statement"}]}},
    {"any": [{"kind": kind} for kind in ("string", "number", "true", "false", "null", "regex")],
     "nthChild": FIRST, "inside": {"kind": "arguments", "inside": {"field": "arguments", "kind": "call_expression", "has": {"field": "function", "kind": "import"}}}}]}
# visitRequire's targets: the first argument of a call of the global require or require.resolve (ReferenceTracker),
# whatever constant it folds to.
REQUIRE_ARGUMENT = {"nthChild": FIRST, "inside": {"kind": "arguments", "inside": {"field": "arguments", "kind": "call_expression", **NOT_TAGGED, "has": {"field": "function", "any": [
    {"matches": "require-callee"},
    {"kind": "member_expression", "all": [{"has": {"field": "object", "matches": "require-callee"}}, {"has": {"field": "property", "kind": "property_identifier", "regex": "^resolve$"}}]}]}}}}
REQUIRE_CALLEE_UTILS = {"require-callee": {"any": [{"kind": "identifier", "regex": "^require$", "resolves": {"global": ["require"]}},
                                                   {"kind": "parenthesized_expression", "has": {"matches": "require-callee"}}]}}


def no_restricted_docs():
    """n/no-restricted-import and n/no-restricted-require: a target whose name (the specifier up to its first `!`) a
    restriction matches. Upstream's default restricts nothing; the restrictions are this port's `restricted` option,
    regular expressions over the name where eslint-plugin-n takes globs (and a message per entry, which this port has
    not), so a repository sets them for its own modules. With none, nothing is reported."""
    options = {"id": "options", "define": {"options": {"restricted": {
        "type": "array", "items": "string", "default": [],
        "description": "Modules to restrict: regular expressions, each matching a whole module name (the specifier up to its first !)."}}}}
    name = {"value": {"regex": {"$option": "restricted", "map": "(?:{})", "join": "|", "template": "^(?:{})(?:!.*)?$"}},
            "not": {"value": {"regex": "^(?:!.*)?$"}}}
    docs = []
    for kind, rule, utils in (("import", {**IMPORT_SOURCE, **name}, None),
                              ("require", {**REQUIRE_ARGUMENT, **name}, REQUIRE_CALLEE_UTILS)):
        doc = policy(f"n-no-restricted-{kind}", f"n/no-restricted-{kind}", DESCRIPTIONS[f"n-no-restricted-{kind}"], [
            {"id": "restricted", "ast": {"languageOptions": FILE_LO, **({"utils": utils} if utils else {}), "rule": rule},
             "message": f"This module is restricted in this repository; do not {kind} it."}])
        doc["clauses"] = [options] + doc["clauses"]
        docs.append(doc)
    return docs


def resolution_docs():
    """The rules that read where an import or require target resolves (`importTarget`), at their default options:
    visitImport's and visitRequire's targets, built-in modules left out (includeCore false), each resolved by
    enhanced-resolve as ImportTarget resolves it, over the files the workspace holds and disk below its root.

    - n/no-missing-import, n/no-missing-require (checkExistence): a target whose resolution fails (no allowModules).
    - n/file-extension-in-import (`always`, no overrides): a relative or absolute target that resolved to a file whose
      expected extension (a TypeScript file's mapped to JavaScript; a folder's index file's) the specifier does not end
      with.
    - n/no-unpublished-import, n/no-unpublished-require (checkPublish, ignorePrivate true): in a file npm publishes of
      a package that is not private, a path target npm does not publish, or a package only devDependencies lists.
    - n/no-extraneous-import, n/no-extraneous-require (checkExtraneous): a resolved package target that neither the
      importing file's package.json nor the workspace root claiming it lists (a type import also by its @types
      package), and that no tsconfig paths alias names."""
    published = {"package": {"published": True, "private": False}}
    specs = [
        ("no-missing", None, [("upstream", {"failed": True}, "This module cannot be resolved: no installed package or file in the repository provides it.")]),
        ("file-extension-in", None, [("upstream", {"moduleType": ["relative", "absolute"], "extensionSpelled": False},
                                      "Spell out the file extension of the file this specifier resolves to.")]),
        ("no-unpublished", published, [
            ("private-file", {"published": False}, "npm does not publish this file, so the published package cannot load it."),
            ("dev-package", {"devDependency": True}, "This package is only a devDependency, so the published package cannot load it.")]),
        ("no-extraneous", None, [("upstream", {"resolved": True, "declared": False, "aliased": False},
                                  "package.json does not list this package in its dependencies.")]),
    ]
    docs = []
    for name, file, checks in specs:
        for kind in ("import", "require"):
            if name == "file-extension-in" and kind == "require":
                continue
            rid = f"{name}-{kind}"
            source = IMPORT_SOURCE if kind == "import" else REQUIRE_ARGUMENT
            clauses = []
            for cid, facts, message in checks:
                ast = {"languageOptions": FILE_LO, **({"utils": REQUIRE_CALLEE_UTILS} if kind == "require" else {}),
                       **({"file": file} if file else {}),
                       "rule": {**source, "importTarget": {"via": kind, "builtin": False, **facts}}}
                clauses.append({"id": cid, "ast": ast, "message": message})
            docs.append(hoist(policy(f"n-{rid}", f"n/{rid}", DESCRIPTIONS[f"n-{rid}"], clauses)))
    return docs


def prefer_import_assert_strict_doc():
    """n/prefer-import/assert-strict: the literal "node:assert" (exactly; no template, no bare "assert") as the source of
    an import, export or import(), or the first argument of a call of any function named require, unless only `strict`
    is taken from it: import or export specifiers that all name strict; a require read as `.strict`/`["strict"]`, or
    destructured into properties that are all strict (a string key is not), or assigned to a `.strict` member."""
    src = {"kind": "string", "value": {"regex": "^node:assert$"}}
    strict_name = {"any": [{"kind": "identifier", "regex": "^strict$"}, {"kind": "string", "value": {"regex": "^strict$"}}]}
    strict_member = {"any": [{"kind": "member_expression", "has": {"field": "property", "kind": "property_identifier", "regex": "^strict$"}},
                             {"kind": "subscript_expression", "has": {"field": "index", "kind": "string", "value": {"regex": "^strict$"}}}]}
    strict_property = {"any": [{"kind": "shorthand_property_identifier_pattern", "regex": "^strict$"},
                               {"kind": "pair_pattern", "has": {"field": "key", "any": [{"kind": "property_identifier", "regex": "^strict$"},
                                                                                        {"kind": "computed_property_name", "has": {"kind": "string", "value": {"regex": "^strict$"}}}]}},
                               {"kind": "object_assignment_pattern", "has": {"field": "left", "kind": "shorthand_property_identifier_pattern", "regex": "^strict$"}}]}
    property_kinds = [{"kind": k} for k in ("shorthand_property_identifier_pattern", "pair_pattern", "object_assignment_pattern", "rest_pattern")]
    only_strict_pattern = {"kind": "object_pattern", "has": {"any": property_kinds}, "not": {"has": {"any": property_kinds, "not": strict_property}}}
    strict_parent = {"any": [
        {"inside": {"field": "object", **strict_member}},
        {"inside": {"kind": "variable_declarator", "field": "value", "has": {"field": "name", **only_strict_pattern}}},
        {"inside": {"kind": "assignment_expression", "field": "right", "has": {"field": "left", "any": [only_strict_pattern, strict_member]}}}]}
    # ESTree has no parentheses: `(require("node:assert")).strict` takes only strict too.
    only_strict_require = {"any": [strict_parent, {"inside": {"kind": "parenthesized_expression", **strict_parent}}]}
    require_call = {"kind": "call_expression", "has": {"field": "function", "kind": "identifier", "regex": "^require$"}, "not": only_strict_require}
    only_strict_import = {"has": {"kind": "import_clause", "not": {"has": {"any": [{"kind": "identifier"}, {"kind": "namespace_import"}]}},
                                  "has": {"kind": "named_imports", "has": {"kind": "import_specifier"},
                                          "not": {"has": {"kind": "import_specifier", "not": {"has": {"field": "name", **strict_name}}}}}}}
    only_strict_export = {"has": {"kind": "export_clause", "has": {"kind": "export_specifier"},
                                  "not": {"has": {"kind": "export_specifier", "not": {"has": {"field": "name", **strict_name}}}}}}
    message = "Import node:assert/strict instead of node:assert, so assertions compare strictly."
    return policy("n-prefer-import-assert-strict", "n/prefer-import/assert-strict", DESCRIPTIONS["n-prefer-import-assert-strict"], [
        {"id": "require", "ast": {"rule": {**src, "nthChild": FIRST, "inside": {"kind": "arguments", "inside": {"field": "arguments", **require_call}}}}, "message": message},
        {"id": "import", "ast": {"rule": {**src, "inside": {"field": "source", "kind": "import_statement", "not": only_strict_import}}}, "message": message},
        {"id": "export", "ast": {"rule": {**src, "inside": {"field": "source", "kind": "export_statement", "not": only_strict_export}}}, "message": message},
        {"id": "import-expression", "ast": {"rule": {**src, "nthChild": FIRST, "inside": {"kind": "arguments", "inside": {"field": "arguments", "kind": "call_expression", "has": {"field": "function", "kind": "import"}}}}}, "message": message}])


def prefer_process_get_builtin_module_doc(builtins, node_builtins):
    """n/prefer-process-get-builtin-module, enabled where the configured Node range is within ^20.16.0 || >=22.3.0:
    `require(M)` (one argument, not optional, `require` unshadowed or a const made by createRequire imported from
    module or node:module) and `await import(M)` (no options), M a constant string naming a built-in module (Node's
    isBuiltin: the plugin's list, each with and without node:, and module.builtinModules of the Node.js running this
    generator, the deprecated constants and sys included), unless a binding named process is in scope."""
    names = sorted({b for b in builtins} | {b if b.startswith("node:") else "node:" + b for b in builtins} | set(node_builtins))
    constant = {"value": {"regex": "^(?:" + "|".join(re.escape(b).replace("\\/", "/") for b in names) + ")$"}}
    builtin = {"any": [constant, {"kind": "parenthesized_expression", "has": {"stopBy": {"not": {"kind": "parenthesized_expression"}}, **constant}}]}
    gate = {"package": {"nodeVersion": {"subsetOf": "^20.16.0 || >=22.3.0"}}}
    one_argument = {"field": "arguments", "kind": "arguments", "has": {"nthChild": FIRST, **builtin}, "not": {"has": {"nthChild": {"position": 2, "ofRule": NOT_COMMENT}}}}
    module_source = {"kind": "string", "value": {"regex": "^(?:node:)?module$"}}
    create_require = {"kind": "identifier", "resolves": {"binding": {"site": {"kind": "import_specifier", "has": {"field": "name", "kind": "identifier", "regex": "^createRequire$"},
                                                                               "inside": {"stopBy": "end", "kind": "import_statement", "has": {"field": "source", **module_source}}}}}}
    node_require = {"kind": "identifier", "regex": "^require$", "any": [
        {"resolves": {"global": ["require"], "declared": False}},
        {"resolves": {"binding": {"site": {"kind": "variable_declarator", "has": {"field": "name", "kind": "identifier"},
                                         "inside": {"kind": "lexical_declaration", "has": {"field": "kind", "regex": "^const$"}},
                                         "all": [{"has": {"field": "value", "kind": "call_expression", "has": {"field": "function", **create_require}}}]}}}}]}
    declares_process = {"any": [
        {"kind": "variable_declarator", "has": {"field": "name", "any": [{"kind": "identifier", "regex": "^process$"}, {"has": {"stopBy": "end", "any": [{"kind": "identifier"}, {"kind": "shorthand_property_identifier_pattern"}], "regex": "^process$"}}]}},
        {"any": [{"kind": "function_declaration"}, {"kind": "class_declaration"}], "has": {"field": "name", "regex": "^process$"}},
        {"kind": "import_statement", "has": {"kind": "import_clause", "has": {"stopBy": "end", "kind": "identifier", "regex": "^process$", "not": {"inside": {"field": "name", "kind": "import_specifier", "has": {"field": "alias", "kind": "identifier"}}}}}}]}
    statement_declares_process = {"any": [{"kind": "lexical_declaration"}, {"kind": "variable_declaration"}], "has": declares_process}
    functions = [{"kind": k} for k in ("function_declaration", "function_expression", "arrow_function", "method_definition", "generator_function", "generator_function_declaration")]
    # isProcessShadowed (findVariable: a variable named process with a definition, in any scope from the node's up),
    # read structurally: a declaration of process directly in an enclosing block or program, a var anywhere in an
    # enclosing function's body, or a parameter of an enclosing function or catch clause.
    var_process = {"kind": "variable_declaration", "has": declares_process}
    shadowed = {"inside": {"stopBy": "end", "any": [
        {"any": [{"kind": "program"}, {"kind": "statement_block"}, {"kind": "class_body"}], "has": {"any": [statement_declares_process, declares_process]}},
        {"any": [{"kind": "program"}, *functions], "has": {"stopBy": {"any": functions}, **var_process}},
        {"kind": "catch_clause", "has": {"field": "parameter", "any": [{"kind": "identifier", "regex": "^process$"}, {"has": {"stopBy": "end", "any": [{"kind": "identifier"}, {"kind": "shorthand_property_identifier_pattern"}], "regex": "^process$"}}]}},
        {"any": functions, "has": {"field": "parameters", "has": {"stopBy": "end", "kind": "identifier", "regex": "^process$", "not": {"inside": {"stopBy": "end", "field": "right", "kind": "assignment_pattern"}}}}},
        {"kind": "arrow_function", "has": {"field": "parameter", "regex": "^process$"}}]}}
    return policy("n-prefer-process-get-builtin-module", "n/prefer-process-get-builtin-module", DESCRIPTIONS["n-prefer-process-get-builtin-module"], [
        {"id": "require", "ast": {"languageOptions": FILE_LO, "file": gate, "rule": {"kind": "call_expression", "has": {"field": "function", **node_require},
                                                                                    "all": [{"has": one_argument}, {"not": {"has": {"kind": "optional_chain"}}}, {"not": shadowed}]}},
         "message": "Load this built-in module with process.getBuiltinModule() instead of require()."},
        {"id": "import", "ast": {"languageOptions": FILE_LO, "file": gate, "rule": {"kind": "await_expression", "has": {"kind": "call_expression", "has": {"field": "function", "kind": "import"},
                                                                                                                     "all": [{"has": one_argument}]},
                                                                                    "not": shadowed}},
         "message": "Load this built-in module with process.getBuiltinModule() instead of await import()."}])


# ---- hand-shaped syntax rules ----------------------------------------------------------------------------------------

def syntax_docs():
    docs = []
    docs.append(policy("n-no-new-require", "n/no-new-require", DESCRIPTIONS["n-no-new-require"], [
        {"id": "upstream", "ast": {"rule": {"kind": "new_expression", "has": {"field": "constructor", "kind": "identifier", "regex": "^require$"}}}, "message": "Require the module into a variable first, then call new on that variable."}]))
    docs.append(policy("n-no-process-env", "n/no-process-env", DESCRIPTIONS["n-no-process-env"], [
        {"id": "upstream", "ast": {"rule": {"any": [
            {"kind": "member_expression", "all": [{"has": {"field": "object", "kind": "identifier", "regex": "^process$"}}, {"has": {"field": "property", "kind": "property_identifier", "regex": "^env$"}}]},
            {"kind": "subscript_expression", "all": [{"has": {"field": "object", "kind": "identifier", "regex": "^process$"}}, {"has": {"field": "index", "kind": "string", "has": {"kind": "string_fragment", "regex": "^env$"}}}]}]}}, "message": "Pass this value in as configuration instead of reading process.env here."}]))

    accept = ["assignment_expression", "augmented_assignment_expression", "variable_declarator", "member_expression", "subscript_expression", "expression_statement", "call_expression",
              "ternary_expression", "program", "lexical_declaration", "variable_declaration", "arguments", "parenthesized_expression"]
    chain = {"any": [{"has": {"kind": "optional_chain"}},
                     {"inside": {"stopBy": "end", "any": [{"kind": "call_expression"}, {"kind": "member_expression"}, {"kind": "subscript_expression"}],
                                 "has": {"stopBy": {"any": [{"kind": "arguments"}, {"kind": "parenthesized_expression"}, {"kind": "template_string"}]}, "kind": "optional_chain"}}}]}
    docs.append(policy("n-global-require", "n/global-require", DESCRIPTIONS["n-global-require"], [
        {"id": "upstream", "ast": {"languageOptions": FILE_LO, "rule": {"kind": "call_expression",
                                                                                         "has": {"field": "function", "kind": "identifier", "regex": "^require$", "resolves": {"global": ["require"], "declared": False}},
                                                                                         "any": [{"inside": {"stopBy": "end", "not": {"any": [{"kind": k} for k in accept]}}}, chain]}}, "message": "Move this require() to the top level of the module."}]))

    module_exports = {"kind": "member_expression", "all": [{"has": {**ident("module"), "field": "object"}}, {"has": {"field": "property", "kind": "property_identifier", "regex": "^exports$"}}]}
    exports_assign = {"any": [{"kind": "assignment_expression"}, {"kind": "augmented_assignment_expression"}],
                      "has": {**ident("exports"), "field": "left"},
                      "not": {"any": [
                          {"inside": {"kind": "assignment_expression", "all": [{"has": {"field": "left", **module_exports}}]}, "nthChild": {"position": 1, "reverse": True}},
                          {"has": {"field": "right", "kind": "assignment_expression", "has": {"field": "left", **module_exports}}}]}}
    exports_message = "Assign to module.exports instead of exports, which only rebinds a local variable."
    docs.append(policy("n-no-exports-assign", "n/no-exports-assign", DESCRIPTIONS["n-no-exports-assign"], [
        {"id": "upstream", "ast": {"languageOptions": FILE_LO, "rule": exports_assign}, "message": exports_message}]))

    sync_id = {"any": [{"kind": "identifier"}, {"kind": "property_identifier"}], "regex": "Sync$"}
    callee_member = {"kind": "member_expression", "inside": {"kind": "call_expression", "field": "function", **NOT_TAGGED}}
    call_child = {"kind": "call_expression", **NOT_TAGGED, "any": [{"has": {"field": "function", **sync_id}}, {"has": {"field": "arguments", "kind": "arguments", "has": sync_id}}]}
    docs.append(policy("n-no-sync", "n/no-sync", DESCRIPTIONS["n-no-sync"], [
        {"id": "call-child", "ast": {"rule": call_child}, "message": "Replace this Sync call with its async or promise-based version, such as fs.promises.readFile() for readFileSync()."},
        {"id": "callee-member-descendant", "ast": {"rule": {"has": sync_id, "any": [callee_member, {"inside": {"stopBy": "end", **callee_member}}], "not": {"any": [{"kind": "arguments"}, call_child]}}}, "message": "Replace this Sync call with its async or promise-based version, such as fs.promises.readFile() for readFileSync()."}]))

    require_init = {"require-init": {"not": {"has": {"kind": "optional_chain"}}, "any": [
        {"kind": "call_expression", **NOT_TAGGED, "has": {"field": "function", "kind": "identifier", "regex": "^require$"}},
        {"any": [{"kind": "member_expression"}, {"kind": "subscript_expression"}], "has": {"field": "object", "matches": "require-init"}},
        {"kind": "parenthesized_expression", "has": {"matches": "require-init"}}]}}
    docs.append(policy("n-no-mixed-requires", "n/no-mixed-requires", DESCRIPTIONS["n-no-mixed-requires"], [
        {"id": "upstream", "ast": {"utils": require_init, "rule": {"any": [{"kind": "variable_declaration"}, {"kind": "lexical_declaration"}], "all": [
            {"has": {"kind": "variable_declarator", "has": {"field": "value", "matches": "require-init"}}},
            {"has": {"kind": "variable_declarator", "not": {"has": {"field": "value", "matches": "require-init"}}}}]}}, "message": "Do not mix 'require' and other declarations."}]))

    docs.append(policy("n-exports-style", "n/exports-style", DESCRIPTIONS["n-exports-style"], [
        {"id": "upstream", "ast": {"languageOptions": FILE_LO, "rule": {"any": [{"kind": "identifier"}, {"kind": "shorthand_property_identifier"}], "regex": "^exports$", "resolves": {"global": ["exports"]}}}, "message": "Replace this bare exports with module.exports."}]))

    err_id = {"kind": "identifier", "regex": "^err$", "binds": {"form": "parameter", "referenced": False}}
    first_err = {"any": [err_id,
                         {"any": [{"kind": "required_parameter"}, {"kind": "optional_parameter"}], "has": {"field": "pattern", "any": [err_id, {"kind": "rest_pattern", "has": err_id}]}},
                         {"kind": "assignment_pattern", "has": {"field": "left", **err_id}},
                         {"kind": "rest_pattern", "has": err_id}]}
    fn_kinds = ["function_declaration", "function_expression", "generator_function_declaration", "generator_function", "arrow_function"]
    docs.append(policy("n-handle-callback-err", "n/handle-callback-err", DESCRIPTIONS["n-handle-callback-err"], [
        {"id": "function", "ast": {"utils": {"first-err": first_err}, "rule": {"any": [
            {"any": [{"kind": k} for k in fn_kinds], "has": {"field": "parameters", "has": {"nthChild": FIRST, "matches": "first-err"}}},
            {"kind": "arrow_function", "has": {"field": "parameter", **err_id}},
            {"kind": "formal_parameters", "inside": {"kind": "method_definition", "field": "parameters"}, "has": {"nthChild": FIRST, "matches": "first-err"}}]}}, "message": "Expected error to be handled."}]))

    cannot_be_error = {"any": [
        {"any": [{"kind": "string"}, {"kind": "number"}, {"kind": "true"}, {"kind": "false"}, {"kind": "regex"}, {"kind": "array"}, {"kind": "object"}, {"kind": "template_string"}]},
        {"kind": "parenthesized_expression", "has": {"nthChild": FIRST, "matches": "cannot-be-error"}},
        {"kind": "assignment_expression", "has": {"field": "right", "matches": "cannot-be-error"}},
        {"kind": "sequence_expression", "has": {"nthChild": LAST, "matches": "cannot-be-error"}},
        {"kind": "binary_expression", "all": [op("^(?:\\|\\||&&|\\?\\?)$"), {"has": {"field": "left", "matches": "cannot-be-error"}}, {"has": {"field": "right", "matches": "cannot-be-error"}}]},
        {"kind": "ternary_expression", "all": [{"has": {"field": "consequence", "matches": "cannot-be-error"}}, {"has": {"field": "alternative", "matches": "cannot-be-error"}}]}]}
    docs.append(policy("n-no-callback-literal", "n/no-callback-literal", DESCRIPTIONS["n-no-callback-literal"], [
        {"id": "upstream", "ast": {"utils": {"cannot-be-error": cannot_be_error}, "rule": {"kind": "call_expression", **NOT_TAGGED, "all": [
            {"has": {"field": "function", "kind": "identifier", "regex": "^(?:callback|cb)$"}},
            {"has": {"field": "arguments", "kind": "arguments", "has": {"nthChild": FIRST, "matches": "cannot-be-error"}}}]}}, "message": "Pass an Error or null as this callback's first argument, unless its API expects a different first argument."}]))

    stop = {"any": [{"kind": "statement_block"}, {"kind": "return_statement"}, {"kind": "arrow_function"}]}
    any_func = {"any": [{"kind": k} for k in ["function_declaration", "function_expression", "generator_function_declaration", "generator_function", "arrow_function", "method_definition"]]}

    def statement_of_call(extra):
        return {"any": [{"inside": {"kind": "expression_statement", **extra}},
                        {"inside": {"kind": "binary_expression", "field": "right", "inside": {"kind": "expression_statement", **extra}}}]}

    ok_last = statement_of_call({"nthChild": LAST, "inside": {"kind": "statement_block", "inside": {**any_func, "field": "body"}}})
    ok_before_return = statement_of_call({"nthChild": SECOND_LAST, "inside": {"kind": "statement_block", "has": {"kind": "return_statement", "nthChild": LAST}}})
    # The two statement positions exempt a plain call only: ESTree wraps an optional call `cb?.()` in a ChainExpression,
    # which upstream's `parentNode.expression === node` check never accepts, so upstream reports it there. The JavaScript
    # grammar marks the call with an optional_chain child, the TypeScript grammar with a bare `?.` token.
    optional_call = {"any": [{"has": {"kind": "optional_chain"}}, {"has": {"regex": "^\\?\\.$"}}]}
    docs.append(policy("n-callback-return", "n/callback-return", DESCRIPTIONS["n-callback-return"], [
        {"id": "upstream", "ast": {"rule": {"kind": "call_expression", **NOT_TAGGED, "all": [
            {"has": {"field": "function", "kind": "identifier", "regex": "^(?:callback|cb|next)$"}},
            {"not": {"inside": {"stopBy": stop, "any": [{"kind": "return_statement"}, {"kind": "arrow_function"}]}}},
            {"any": [optional_call, {"all": [{"not": ok_last}, {"not": ok_before_return}]}]},
            {"inside": {"stopBy": "end", **any_func}}]}}, "message": "Expected return with your callback function."}]))
    return docs


# ---- candidates ------------------------------------------------------------------------------------------------------

def uid(path):
    return "v:" + ".".join(path)


def tracker(modules, globals_, meta=None, group=None, export_all=None, exact=(), roots=None):
    """ReferenceTracker (legacy mode) over a trace map: per trie node a value utility v:<path>, and the report rules
    per key (READ at members, destructured properties, specifiers; CALL/CONSTRUCT at calls and `new`).

    `meta`: a map traced from `import.meta` (iteratePropertyReferences). `group(flag, path, info)`: the report key of
    the entry at `path` flagged `flag` (`$READ`, `$CALL`, `$CONSTRUCT`), given its info; by default its root, a module
    or `global <name>`. `export_all(module, member, key, ordinal)`: the key of the `export * from` report of a module's
    READ member, `ordinal` counting the members before it that share `key`; by default one per member.
    `exact`: the modules a node: prefix does not also name (each other module key stands for itself with and without
    node:). `roots`: module name → the info of
    its own READ, for modules whose name alone (node: or not, exactly) decides it."""
    utils = {
        "require-callee": {"any": [{"kind": "identifier", "regex": "^require$", "resolves": {"global": ["require"]}},
                                   {"kind": "parenthesized_expression", "has": {"matches": "require-callee"}}]},
        "builtin-callee": {"any": [{"kind": "member_expression", "all": [
            {"has": {"field": "property", "kind": "property_identifier", "regex": "^getBuiltinModule$"}},
            {"has": {"field": "object", "matches": "v:g.process"}}]},
            {"kind": "parenthesized_expression", "has": {"matches": "builtin-callee"}}]},
        "global-object": {"any": [{"kind": "identifier", "regex": "^(?:global|globalThis)$", "resolves": {"global": ["global", "globalThis"]}},
                                  {"kind": "parenthesized_expression", "has": {"matches": "global-object"}},
                                  {"kind": "identifier", "resolves": {"binding": {"destructuredValue": False, "value": {"matches": "global-object"}}}}]},
    }
    if not modules:
        del utils["require-callee"], utils["builtin-callee"]
    report = {}
    current = [None]

    def out(key):
        return report.setdefault(key, [])

    def grouped(flag, path, node, names):
        """`names` (children of the trie node at `path` flagged `flag`) by report key, in order."""
        keys = {}
        for k in names:
            keys.setdefault(current[0] if group is None else group(flag, path + [k], node[k][flag]), []).append(k)
        return list(keys.items())

    def root_key(flag, path, node):
        return current[0] if group is None else group(flag, path, node[flag])

    def aliases(u):
        return [{"kind": "parenthesized_expression", "has": {"matches": u}},
                {"kind": "assignment_expression", "has": {"field": "right", "matches": u}},
                {"kind": "identifier", "resolves": {"binding": {"destructuredValue": False, "value": {"matches": u}}}},
                {"kind": "identifier", "resolves": {"binding": {"occurrence": {"any": [
                    {"inside": {"kind": "assignment_expression", "field": "left", "has": {"field": "right", "matches": u}}},
                    {"inside": {"kind": "assignment_pattern", "field": "left", "has": {"field": "right", "matches": u}}}]}}}}]

    def pattern_util(path, parent_path, key):
        pid = "pat:" + ".".join(path)
        alts = pattern_from(uid(path))["any"]
        if parent_path is not None:
            alts = alts + [{"inside": {"kind": "pair_pattern", "field": "value", "has": {"field": "key", **key_named(f"^{esc(key)}$")},
                                       "inside": {"matches": "pat:" + ".".join(parent_path)}}}]
        utils[pid] = {"kind": "object_pattern", "any": alts}
        return pid

    def destructured(pid, krx):
        return {"any": [{"kind": "shorthand_property_identifier_pattern", "regex": krx},
                        {"kind": "pair_pattern", "has": {"field": "key", **key_named(krx)}},
                        {"kind": "object_assignment_pattern", "has": {"field": "left", "kind": "shorthand_property_identifier_pattern", "regex": krx}}],
                "inside": {"matches": pid}}

    def walk(path, node, module, pid):
        u = uid(path)
        kids = [k for k in node if not k.startswith("$")]
        reads = [k for k in kids if node[k].get("$READ")]
        ordinals = {}
        for key, names in grouped("$READ", path, node, reads):
            rrx = alt_rx(names)
            out(key).extend([member_property_first(u, rrx), destructured(pid, rrx)])
            if module is not None and len(path) == 1:
                src = {"matches": f"m:{module}:esm-source"}
                out(key).extend([{"kind": "import_specifier", "has": {"field": "name", "regex": rrx}, "inside": {"stopBy": "end", "kind": "import_statement", "has": {"field": "source", **src}}},
                                 {"kind": "export_specifier", "has": {"field": "name", "regex": rrx}, "inside": {"stopBy": "end", "kind": "export_statement", "has": {"field": "source", **src}}}])
                # ReferenceTracker reports an `export * from` once per member of the module it marks READ, each with
                # its own message: one clause per member, all on the same statement.
                for k in names:
                    ordinal = ordinals[key] = ordinals.get(key, -1) + 1
                    report.setdefault(f"{module} export-all {k}" if export_all is None else export_all(module, k, key, ordinal), []).append(
                        {"kind": "export_statement", "has": {"field": "source", **src}, "not": {"has": {"kind": "export_clause"}}})

        def value_alts(cu, krx):
            alts = [member_property_first(u, krx)] + aliases(cu) + [
                {"kind": "identifier", "resolves": {"binding": {"occurrence": {"any": [
                    {"kind": "shorthand_property_identifier_pattern", "regex": krx, "inside": {"matches": pid}},
                    {"kind": "identifier", "inside": {"kind": "pair_pattern", "field": "value", "has": {"field": "key", **key_named(krx)}, "inside": {"matches": pid}}},
                    {"kind": "identifier", "inside": {"kind": "assignment_pattern", "field": "left", "inside": {"kind": "pair_pattern", "field": "value", "has": {"field": "key", **key_named(krx)}, "inside": {"matches": pid}}}},
                    {"kind": "identifier", "inside": {"kind": "object_assignment_pattern", "has": {"field": "left", "kind": "shorthand_property_identifier_pattern", "regex": krx}, "inside": {"matches": pid}}}]}}}}]
            if module is not None and len(path) == 1:
                src = {"matches": f"m:{module}:esm-source"}
                alts.append({"kind": "identifier", "resolves": {"binding": {"site": {"kind": "import_specifier", "has": {"field": "name", "regex": krx},
                                                                                     "inside": {"stopBy": "end", "kind": "import_statement", "has": {"field": "source", **src}}}}}})
            return alts

        # One utility per parent for the called and constructed members: a callee is resolved once, not per name.
        for flag, kind, field in (("$CALL", "call_expression", "function"), ("$CONSTRUCT", "new_expression", "constructor")):
            groups = grouped(flag, path, node, [k for k in kids if node[k].get(flag)])
            for index, (key, names) in enumerate(groups):
                fu = f"{flag[1:].lower()}:{'.'.join(path)}" + ("" if len(groups) == 1 else f"#{index}")
                utils[fu] = {"any": value_alts(fu, alt_rx(names))}
                rule = {"kind": kind, "has": {"field": field, "matches": fu}}
                if kind == "call_expression":
                    rule = {**rule, **NOT_TAGGED}
                out(key).append(rule)
        for k in kids:
            child = node[k]
            cp = path + [k]
            cu = uid(cp)
            if any(not x.startswith("$") for x in child):
                utils[cu] = {"any": value_alts(cu, f"^{esc(k)}$")}
            cpid = pattern_util(cp, path, k) if any(not x.startswith("$") for x in child) else None
            walk(cp, child, module, cpid)

    for m, node in modules.items():
        current[0] = m
        rx = f"^{esc(m)}$" if m in exact else f"^(?:node:)?{esc(m)}$"
        utils[f"m:{m}:call"] = {"kind": "call_expression", **NOT_TAGGED, "all": [first_arg(rx), {"has": {"field": "function", "any": [{"matches": "require-callee"}, {"matches": "builtin-callee"}]}}]}
        utils[f"m:{m}:esm-source"] = {"kind": "string", "value": {"regex": rx}}
        utils[f"m:{m}:esm-whole"] = {"any": [{"kind": "namespace_import"}, {"kind": "import_clause"}, {"kind": "identifier", "inside": {"kind": "import_clause"}}],
                                     "inside": {"stopBy": "end", "kind": "import_statement", "has": {"field": "source", "matches": f"m:{m}:esm-source"}}}
        esm_ref = {"kind": "identifier", "resolves": {"binding": {"site": {"matches": f"m:{m}:esm-whole"}}}}
        utils[uid([m])] = {"any": [{"matches": f"m:{m}:call"}, esm_ref,
                                   {"kind": "member_expression", "all": [{"has": {"field": "property", "kind": "property_identifier", "regex": "^default$"}}, {"has": {"field": "object", **esm_ref}}]}] + aliases(uid([m]))}
        if node.get("$READ"):
            out(root_key("$READ", [m], node)).extend([{"matches": f"m:{m}:call"}, {"any": [{"kind": "import_statement"}, {"kind": "export_statement"}], "has": {"field": "source", "matches": f"m:{m}:esm-source"}}])
        walk([m], node, m, pattern_util([m], None, None))
    for m, info in (roots or {}).items():
        current[0] = m
        rx = f"^{esc(m)}$"
        utils[f"r:{m}:call"] = {"kind": "call_expression", **NOT_TAGGED, "all": [first_arg(rx), {"has": {"field": "function", "any": [{"matches": "require-callee"}, {"matches": "builtin-callee"}]}}]}
        source = {"kind": "string", "value": {"regex": rx}}
        out(root_key("$READ", [m], {"$READ": info})).extend([{"matches": f"r:{m}:call"}, {"any": [{"kind": "import_statement"}, {"kind": "export_statement"}], "has": {"field": "source", **source}}])
    for g, node in globals_.items():
        current[0] = "global " + g
        gu = uid(["g", g])
        grx = f"^{esc(g)}$"
        gid = {"kind": "identifier", "regex": grx, "resolves": {"global": [g], "directives": "eslint"}}
        utils[gu] = {"any": [gid, member_property_first("global-object", grx)] + aliases(gu)}
        if node.get("$READ"):
            out(root_key("$READ", ["g", g], node)).extend([gid, member_property_first("global-object", grx)])
        if node.get("$CALL"):
            out(root_key("$CALL", ["g", g], node)).append({"kind": "call_expression", **NOT_TAGGED, "has": {"field": "function", "matches": gu}})
        if node.get("$CONSTRUCT"):
            out(root_key("$CONSTRUCT", ["g", g], node)).append({"kind": "new_expression", "has": {"field": "constructor", "matches": gu}})
        walk(["g", g], node, None, pattern_util(["g", g], None, None))
    if meta:
        current[0] = "import.meta"
        mu = uid(["import.meta"])
        utils[mu] = {"any": [{"kind": "meta_property", "regex": "^import\\s*\\.\\s*meta$"}] + aliases(mu)}
        walk(["import.meta"], meta, None, pattern_util(["import.meta"], None, None))
    return utils, report


def semver_key(version):
    return tuple(int(part) for part in version.lstrip("v=").split("."))


def unsupported_builtins_doc(maps, globals_node, name, es=False):
    """n/no-unsupported-features/<name> (node-builtins or es-builtins; default options: no ignores, allowExperimental
    off), checkUnsupportedBuiltins over the rule's trace map: every reference
    ReferenceTracker finds (legacy mode: require, process.getBuiltinModule, import and export, globals, import.meta) to
    a built-in whose `supported` versions do not cover the configured Node range (isInRange: the range is a subset of
    `^v` for each supported version or `>=` the latest), one clause per supported-version list, gated on
    `nodeVersion.notSubsetOf`; a built-in with no supported version is reported everywhere."""
    ranges = {}

    def group(flag, path, info):
        versions = sorted(info["supported"], key=semver_key, reverse=True)
        if not versions:
            return "unsupported"
        key = " || ".join([f"^{v}" for v in versions] + [f">={versions[0]}"])
        ranges[key] = versions
        return key

    # The map lists each module with and without node: (the same members; the module itself is supported from its own
    # versions under each name): one trie for both names, and each name's own READ apart. A module under one name only
    # (node:test) is traced under that name exactly.
    members = lambda v: {k: x for k, x in v.items() if not k.startswith("$")}
    modules, roots, exact = {}, {}, set()
    for m, v in maps["modules"].items():
        bare = m[5:] if m.startswith("node:") else m
        pair = (f"node:{bare}" in maps["modules"]) and (bare in maps["modules"])
        if not pair:
            modules[m] = v
            exact.add(m)
            continue
        assert members(maps["modules"][bare]) == members(maps["modules"][f"node:{bare}"]), m
        modules.setdefault(bare, members(v))
        if v.get("$READ"):
            roots[m] = v["$READ"]
    # ReferenceTracker finds a global's references only where the configuration declares it (globals.node here).
    # es-builtins' globals are ECMAScript's, which ecmaVersion latest declares.
    globals_ = {g: v for g, v in maps["globals"].items() if es or g in globals_node or g == "globalThis"}
    utils, report = tracker(modules, globals_, meta=maps.get("meta"), group=group,
                            export_all=lambda module, member, key, ordinal: f"{key} export-all {ordinal}", exact=exact, roots=roots)

    def declared(alts):
        """The languageOptions of a clause: globals.node's entries for the globals its rule reaches (each clause would
        otherwise repeat all of them)."""
        names, seen, todo = set(), set(), [alts]
        while todo:
            value = todo.pop()
            if isinstance(value, dict):
                if isinstance(value.get("matches"), str) and value["matches"] not in seen:
                    seen.add(value["matches"])
                    todo.append(utils[value["matches"]])
                names.update(value.get("resolves", {}).get("global", []) if isinstance(value.get("resolves"), dict) else [])
                todo.extend(value.values())
            elif isinstance(value, list):
                todo.extend(value)
        names = sorted(name for name in names if name in globals_node and name not in ("require", "module", "exports", "__dirname", "__filename"))
        return {**FILE_LO, **({"globals": {name: "readonly" for name in names}} if names else {})}

    checks = [{"id": "trace-map", "define": {"language": "typescript", "utils": utils}}]
    for key, alts in sorted(report.items(), key=lambda item: item[0]):
        base, _, ordinal = key.partition(" export-all ")
        cid = ("unsupported" if base == "unsupported" else "supported-" + "-".join(v.replace(".", "-") for v in ranges[base])) + (f"-export-all-{ordinal}" if ordinal else "")
        what = "ECMAScript built-in" if es else "Node.js built-in"
        if base == "unsupported":
            message = f"This {what} is still experimental in every Node.js release; do not rely on it."
            ast = {"language": "typescript", "languageOptions": declared(alts), "rule": {"any": alts}}
        else:
            latest, *backported = ranges[base]
            since = latest + (f" (backported: {', '.join('^' + v for v in backported)})" if backported else "")
            message = f"This {what} is not supported until Node.js {since}, and the configured Node range (engines.node) includes earlier versions."
            ast = {"language": "typescript", "languageOptions": declared(alts), "file": {"package": {"nodeVersion": {"notSubsetOf": base}}}, "rule": {"any": alts}}
        checks.append({"id": cid, "forbid": {"ast": ast},
                       "violation": {"anchor": "witness.span", "code": f"n/no-unsupported-features/{name}", "message": message,
                                     "suppress": suppress(f"n/no-unsupported-features/{name}")}})
    return {"format": "rerail.policy/v1", "id": f"n-no-unsupported-features-{name}", "revision": 1, "mode": "steer",
            "description": DESCRIPTIONS[f"n-no-unsupported-features-{name}"], "scope": {"include": INCLUDE, "exclude": []}, "clauses": checks}


# eslint-scope's isStrict at a node (es-syntax's normalizeScope: a class or function's own node reads the scope around
# it): inside a class, or below a "use strict" directive prologue of the program or an enclosing function. A module is
# strict throughout, which the clauses' `when.sourceType` reads instead.
USE_STRICT_PROLOGUE = {"kind": "expression_statement", "has": {"kind": "string", "regex": "^(?:'use strict'|\"use strict\")$"},
                       "not": {"follows": {"stopBy": "end", "not": {"any": [{"kind": "comment"}, {"kind": "expression_statement", "has": {"kind": "string"}}, {"regex": "^\\{$"}]}}}}
STRICT_CODE = {"inside": {"stopBy": "end", "any": [
    {"kind": "class_body"}, {"kind": "class_heritage"},
    {"kind": "program", "has": USE_STRICT_PROLOGUE},
    {"any": [{"kind": k} for k in ("function_declaration", "function_expression", "arrow_function", "method_definition", "generator_function", "generator_function_declaration")],
     "has": {"field": "body", "kind": "statement_block", "has": USE_STRICT_PROLOGUE}}]}}


def es_syntax_doc(features):
    """n/no-unsupported-features/es-syntax (default options: no ignores): each eslint-plugin-es-x rule es-syntax.json lists
    runs where the configured Node range is not a subset of its supported range (`<0`: always); one with a strictMode
    range runs where the range is not within that one, and reports in strict code only where it is not within the
    supported range either. One clause per feature (three for a strictMode one: sloppy and strict scripts, modules)."""
    # Imported here: the feature modules may import this module's helpers (tracker, str_const, ...).
    from node_es_syntax import FEATURES as ES_SYNTAX_FEATURES
    checks = []
    for rule_id, meta in features.items():
        specs = ES_SYNTAX_FEATURES.get(rule_id)
        if specs is None:
            continue
        # A feature is one spec, or a list of them (one clause each: where the rule differs by the file's language).
        specs = specs if isinstance(specs, list) else [specs]
        feature = rule_id.removeprefix("no-")
        supported = meta.get("supported") or "<0"
        message = (f"ECMAScript feature `{feature}` is not supported by any Node.js release yet." if supported == "<0" else
                   f"ECMAScript feature `{feature}` is not supported until Node.js {supported}, and the configured Node range (engines.node) includes earlier versions.")
        for index, spec in enumerate(specs):
            base = {"language": "typescript", "languageOptions": {**FILE_LO, **spec.get("languageOptions", {})}, **({"utils": spec["utils"]} if spec.get("utils") else {})}
            suffix = "" if index == 0 else f"-{index + 1}"

            def clause(cid, shown, rule, when=None):
                file = {**spec.get("file", {}), **({} if shown == "<0" else {"package": {"nodeVersion": {"notSubsetOf": shown}}})}
                text = message if shown == supported else message.replace(f"until Node.js {supported}", f"until Node.js {shown}")
                checks.append({"id": cid, "forbid": {"ast": {**base, **({"file": file} if file else {}), **({"when": when} if when else {}), "rule": rule}},
                               "violation": {"anchor": "witness.span", "code": "n/no-unsupported-features/es-syntax", "message": text,
                                             "suppress": suppress("n/no-unsupported-features/es-syntax")}})

            if "strictMode" not in meta:
                clause(feature + suffix, supported, spec["rule"], spec.get("when"))
                continue
            assert "when" not in spec, f"{rule_id}: a strictMode feature's clauses set their own when"
            script = {"sourceType": ["script", "commonjs"]}
            clause(f"{feature}{suffix}-sloppy", meta["strictMode"], {"all": [spec["rule"], {"not": STRICT_CODE}]}, script)
            clause(f"{feature}{suffix}-strict", supported, {"all": [spec["rule"], STRICT_CODE]}, script)
            clause(f"{feature}{suffix}-module", supported, spec["rule"], {"sourceType": "module"})
    return hoist_common({"format": "rerail.policy/v1", "id": "n-no-unsupported-features-es-syntax", "revision": 1, "mode": "steer",
                         "description": DESCRIPTIONS["n-no-unsupported-features-es-syntax"], "scope": {"include": INCLUDE, "exclude": []}, "clauses": checks})


# n-no-deprecated-api: the message of the clause reporting each root of the trace map (a module, or `global <name>`).
DEPRECATED_API_MESSAGES = {
    "_linklist": "Replace the removed internal _linklist module with your own linked list or an npm package.",
    "_stream_wrap": "Replace the internal _stream_wrap module with the public stream or net APIs.",
    "async_hooks": "Replace async_hooks currentId or triggerId with executionAsyncId() or triggerAsyncId().",
    "buffer": "Replace this Buffer constructor or SlowBuffer with Buffer.from(), Buffer.alloc() or Buffer.allocUnsafeSlow().",
    "constants": "Replace the constants module with the module's own constants, such as os.constants or fs.constants.",
    "crypto": "Replace this deprecated crypto API with a supported one, such as createCipheriv() or randomBytes().",
    "domain": "Replace the domain module with try/catch, promise rejection handling or AsyncLocalStorage.",
    "events": "Call emitter.listenerCount(name) instead of the static listenerCount(emitter, name).",
    "freelist": "Replace the removed freelist module with your own object pool or an npm package.",
    "fs": "Replace this deprecated fs API with a supported one, such as fs.access() or fs.stat() for fs.exists().",
    "http": "Replace http.createClient() with http.request() or http.get().",
    "module": "Replace this deprecated module API with a supported one, such as createRequire() for createRequireFromPath().",
    "net": "Remove this call to the internal net._setSimultaneousAccepts(); Node.js no longer supports it.",
    "os": "Replace os.getNetworkInterfaces() or os.tmpDir() with os.networkInterfaces() or os.tmpdir().",
    "path": "Replace path._makeLong() with path.toNamespacedPath().",
    "process": "Replace this deprecated process API with a supported one, such as the assert module for process.assert().",
    "punycode": "Replace the built-in punycode module with the punycode npm package or url.domainToASCII().",
    "readline": "Replace this internal readline helper with a public API, such as util.stripVTControlCharacters().",
    "repl": "Replace this deprecated repl API with a supported one, such as module.builtinModules for repl.builtinModules.",
    "safe-buffer": "Replace this safe-buffer constructor or SlowBuffer with the built-in Buffer.from() or Buffer.alloc().",
    "sys": "Require util instead of sys, a deprecated alias for it.",
    "timers": "Replace timers.enroll() or timers.unenroll() with setTimeout() or clearTimeout().",
    "tls": "Replace this deprecated tls API with a supported one, such as tls.TLSSocket for createSecurePair().",
    "tty": "Replace tty.setRawMode() with setRawMode() on the TTY stream, such as process.stdin.setRawMode().",
    "url": "Replace url.parse() or url.resolve() with the WHATWG URL API, such as new URL(input, base).",
    "util": "Replace this deprecated util function with its modern equivalent, such as Array.isArray() for util.isArray().",
    "vm": "Replace vm.runInDebugContext() with the inspector module.",
    "zlib": "Construct this zlib class with new, or use its factory such as zlib.createGzip(), instead of calling it bare.",
    "global Buffer": "Replace this Buffer constructor call with Buffer.from(), Buffer.alloc() or Buffer.allocUnsafe().",
    "global COUNTER_NET_SERVER_CONNECTION": "Remove COUNTER_NET_SERVER_CONNECTION, a global Node.js no longer provides; use diagnostics_channel for these metrics.",
    "global COUNTER_NET_SERVER_CONNECTION_CLOSE": "Remove COUNTER_NET_SERVER_CONNECTION_CLOSE, a global Node.js no longer provides; use diagnostics_channel for these metrics.",
    "global COUNTER_HTTP_SERVER_REQUEST": "Remove COUNTER_HTTP_SERVER_REQUEST, a global Node.js no longer provides; use diagnostics_channel for these metrics.",
    "global COUNTER_HTTP_SERVER_RESPONSE": "Remove COUNTER_HTTP_SERVER_RESPONSE, a global Node.js no longer provides; use diagnostics_channel for these metrics.",
    "global COUNTER_HTTP_CLIENT_REQUEST": "Remove COUNTER_HTTP_CLIENT_REQUEST, a global Node.js no longer provides; use diagnostics_channel for these metrics.",
    "global COUNTER_HTTP_CLIENT_RESPONSE": "Remove COUNTER_HTTP_CLIENT_RESPONSE, a global Node.js no longer provides; use diagnostics_channel for these metrics.",
    "global GLOBAL": "Replace GLOBAL with globalThis.",
    "global Intl": "Replace Intl.v8BreakIterator with Intl.Segmenter.",
    "global require": "Remove this use of require.extensions; precompile the files or use a module loader hook instead.",
    "global root": "Replace root with globalThis.",
    "global process": "Replace this deprecated process API with a supported one, such as the assert module for process.assert().",
}


def no_deprecated_api_doc(trace):
    utils, report = tracker(trace["modules"], trace["globals"])
    # `global` is Node's (globals.node) in both module systems; require only CommonJS's, as the file decides.
    lo = {**FILE_LO, "globals": {"Buffer": "readonly", "global": "readonly", "process": "readonly"}}
    checks = [{"id": "trace-map", "define": {"language": "typescript", "utils": utils}}]
    ids = set()
    for root, alts in report.items():
        cid = re.sub(r"[^a-z0-9]+", "-", root.lower()).strip("-")
        assert cid not in ids, f"n-no-deprecated-api: two clauses are {cid}"
        ids.add(cid)
        module, _, member = root.partition(" export-all ")
        message = DEPRECATED_API_MESSAGES[root] if not member else (
            f"Re-export only the names you use from {module}: this export * also re-exports {module}.{member}, which is deprecated.")
        checks.append({"id": cid,
                       "forbid": {"ast": {"language": "typescript", "languageOptions": lo, "rule": {"any": alts}}},
                       "violation": {"anchor": "witness.span", "code": "n/no-deprecated-api", "message": message,
                                    "suppress": suppress("n/no-deprecated-api")}})
    return {"format": "rerail.policy/v1", "id": "n-no-deprecated-api", "revision": 1, "mode": "steer", "description": DESCRIPTIONS["n-no-deprecated-api"],
            "scope": {"include": INCLUDE, "exclude": []}, "clauses": checks}


def node_shebang_rx(crlf=False):
    """The text upstream's getShebangInfo reads as a shebang and isNodeShebang (default executableMap) accepts:
    `#!/usr/bin/env`, then what its loop strips (ENV_FLAGS `-(-.*?\\b|[ivS]+|[Pu](\\s+|=)\\S+)(?=\\s|$)`, ENV_VARS
    `\\w+=("…"|\\w+)`, each after JavaScript whitespace), then `node` before a space or the trimmed end, then the line
    break. Without lookaround: a flag also takes the whitespace its lookahead requires, and an unquoted variable is
    followed by whitespace or a flag, as the greedy strip leaves it. `crlf`: only one whose line ends with CR LF
    (getShebangInfo's `cr`)."""
    line = "\\r\\n\\x{2028}\\x{2029}"
    blank = "\\t\\x0B\\x0C \\x{A0}\\x{1680}\\x{2000}-\\x{200A}\\x{202F}\\x{205F}\\x{3000}\\x{FEFF}"
    ws, nonspace, word = f"[{blank}]", f"[^{blank}{line}]", "[A-Za-z0-9_]"
    flag = f"(?:--(?:[^A-Za-z0-9_{line}]|{word}+[^A-Za-z0-9_{blank}{line}])*{word}+|-[ivS]+|-[Pu](?:{ws}+|=){nonspace}+){ws}"
    quoted = f"{word}+=\"(?:[^\"\\\\{line}]|\\\\[^{line}])*\""
    unquoted = f"{word}+={word}+"
    token = f"(?:{quoted}|(?:{unquoted})?{flag}|{unquoted}{ws})"
    end = "\\r\\n" if crlf else "\\r?\\n"
    return f"\\A#!/usr/bin/env(?:{ws}*{token})*{ws}*node(?: [^{line}]*|{ws}*){end}"


def hashbang_doc():
    # getShebangInfo: `#!` and at least one character at the start of the text, ended by a line break. A bin file with
    # the node shebang is also reported for a byte order mark before it (`unexpectedBOM`) and for a CR before its line
    # feed (`expectedLF`), each once, at the start of the file; one with both gets both.
    shebang = {"kind": "program", "regex": "\\A#![^\\r\\n\\x{2028}\\x{2029}]+\\r?\\n"}
    return policy("n-hashbang", "n/hashbang", DESCRIPTIONS["n-hashbang"], [
        {"id": "needs-no-shebang", "ast": {"file": {"package": {"bin": False}}, "rule": {"kind": "hash_bang_line", "inside": shebang}}, "message": "Remove the shebang line; package.json does not list this file as a bin executable."},
        {"id": "needs-shebang", "anchor": "file.start", "ast": {"file": {"package": {"bin": True}}, "rule": {"kind": "program", "not": {"regex": node_shebang_rx()}}}, "message": "Add #!/usr/bin/env node as the first line; package.json lists this file as a bin executable."},
        {"id": "byte-order-mark", "anchor": "file.start", "ast": {"file": {"package": {"bin": True}, "byteOrderMark": True}, "rule": {"kind": "program", "regex": node_shebang_rx()}}, "message": "Remove the byte order mark before the shebang; a bin executable's first bytes must be #!, or the system cannot run it."},
        {"id": "crlf", "anchor": "file.start", "ast": {"file": {"package": {"bin": True}}, "rule": {"kind": "program", "regex": node_shebang_rx(crlf=True)}}, "message": "End the shebang line with LF, not CRLF; the system reads the carriage return as part of the interpreter's name and cannot run the file."}])


def no_unpublished_bin_doc():
    # Upstream reports the Program of a bin file (isBinFile, as n/hashbang reads `bin`) that get-npmignore.js ignores;
    # the message cannot name the file's path relative to the package, which upstream's does.
    return policy("n-no-unpublished-bin", "n/no-unpublished-bin", DESCRIPTIONS["n-no-unpublished-bin"], [
        {"id": "upstream", "anchor": "file.start", "ast": {"file": {"package": {"bin": True, "published": False}}, "rule": {"kind": "program"}},
         "message": "npm ignores this bin file, so the published package lacks the executable; list it in package.json's files field and keep .npmignore from ignoring it."}])


def no_top_level_await_doc():
    # Upstream counts ESLint's `:function` (FunctionDeclaration, FunctionExpression, ArrowFunctionExpression) around an
    # AwaitExpression, a `for await` and an `await using` declaration; a method's FunctionExpression is its parameters
    # and body, so its key and decorators are outside it. Class fields and static blocks are no functions. It skips a
    # file outside a package and a file npm does not publish (default options: ignoreBin false).
    method = {"kind": "method_definition"}
    function = {"any": [{"kind": k} for k in ["function_declaration", "function_expression", "generator_function_declaration", "generator_function", "arrow_function"]]
                + [{"inside": {**method, "field": "parameters"}}, {"inside": {**method, "field": "body"}}]}
    await_token = {"has": {"regex": "^await$", "stopBy": "neighbor"}}
    return policy("n-no-top-level-await", "n/no-top-level-await", DESCRIPTIONS["n-no-top-level-await"], [
        {"id": "upstream", "ast": {"file": {"package": {"published": True}}, "rule": {
            "any": [{"kind": "await_expression"}, {"kind": "for_in_statement", **await_token}, {"kind": "using_declaration", **await_token}],
            "not": {"inside": {"stopBy": "end", **function}}}},
         "message": "Top-level `await` is forbidden in published modules."}])


# ---- probes ----------------------------------------------------------------------------------------------------------

def probe_docs(builtins, globals_node):
    cjs_names = ["require", "module", "exports", "__dirname", "__filename"]
    not_esm = {"path": {"notRegex": "\\.m[jt]s$"}}
    docs = []
    docs.append(probe("probe-cjs-scope-bindings", "Node fact: in a CommonJS module, require, module, exports, __dirname and __filename are bindings of the module wrapper (sourceType commonjs declares require/module/exports; __dirname/__filename are declared as Node globals). A reference resolves to them unless a parameter or block binding shadows it.", [
        {"id": "reference", "ast": {"languageOptions": {"sourceType": "commonjs", "globals": {"__dirname": "readonly", "__filename": "readonly"}},
                                    "rule": {"any": [{"kind": "identifier"}, {"kind": "shorthand_property_identifier"}], "regex": "^(?:" + "|".join(cjs_names) + ")$", "resolves": {"global": cjs_names}}, "file": not_esm}, "message": "CommonJS-scope binding"}]))
    docs.append(probe("probe-cjs-wrapper-scope", "Node fact: a CommonJS module body runs inside a function wrapper, so a top-level `var process` is module-local and shadows the global process (sourceType commonjs).", [
        {"id": "reference", "ast": {"languageOptions": {"sourceType": "commonjs", "globals": {"process": "readonly"}}, "rule": {"kind": "identifier", "regex": "^process$", "resolves": {"global": ["process"]}}, "file": not_esm}, "message": "global process"}]))
    script = probe("probe-script-global-scope", "Contrast to probe-cjs-wrapper-scope: in a classic script a top-level `var process` is the global variable itself (scriptDeclarations), so its reads are global reads.", [
        {"id": "reference", "ast": {"languageOptions": {"sourceType": "script", "globals": {"process": "readonly"}}, "rule": {"kind": "identifier", "regex": "^process$", "resolves": {"global": ["process"], "scriptDeclarations": True}}}, "message": "global process"}])
    script["scope"]["include"] = ["wrapper/**"]
    docs.append(script)
    node_globals = ["process", "Buffer", "global", "setImmediate", "clearImmediate", "queueMicrotask", "structuredClone"]
    docs.append(probe("probe-node-globals", "Node fact: process, Buffer, global, setImmediate, clearImmediate, queueMicrotask and structuredClone are Node globals (globals 17.13.0 `node`); declared through languageOptions.globals, a reference resolves to them unless shadowed.", [
        {"id": "reference", "ast": {"languageOptions": {"sourceType": "commonjs", "globals": {g: "readonly" for g in node_globals}}, "rule": {"kind": "identifier", "regex": "^(?:" + "|".join(node_globals) + ")$", "resolves": {"global": node_globals}}}, "message": "Node global"}]))
    docs.append(probe("probe-node-globals-undeclared", "The same names without Node's globals (plain ESLint module defaults): every unshadowed use is unresolved, so a pack must contribute them as data.", [
        {"id": "reference", "ast": {"languageOptions": {"sourceType": "module"}, "rule": {"kind": "identifier", "regex": "^(?:" + "|".join(node_globals) + ")$", "not": {"inside": {"kind": "member_expression", "field": "property"}}, "resolves": {"unresolved": True}}}, "message": "undeclared without Node globals"}]))
    nb_rx = "^(?:" + "|".join(re.escape(b).replace("\\/", "/").replace("\\:", ":") for b in builtins) + ")$"
    docs.append(probe("probe-builtin-module-specifier", "Node fact: builtin module names (eslint-plugin-n 18.4.1 NodeBuiltinModules: bare names, `node:` names and node:-only modules such as node:test and node:sqlite) as specifiers of require, process.getBuiltinModule, import/export declarations and import(); a value test, so template literals without substitutions count.", [
        {"id": "require", "ast": {"rule": {"any": [{"kind": "string"}, {"kind": "template_string", "not": {"has": {"kind": "template_substitution"}}}], "value": {"regex": nb_rx}, "nthChild": FIRST,
                                           "inside": {"kind": "arguments", "inside": {"field": "arguments", "kind": "call_expression", "has": {"field": "function", "any": [
                                               {"kind": "identifier", "regex": "^require$"}, {"kind": "import"}, {"kind": "member_expression", "has": {"field": "property", "regex": "^getBuiltinModule$"}}]}}}}}, "message": "builtin module"},
        {"id": "declaration", "ast": {"rule": {"kind": "string", "value": {"regex": nb_rx}, "inside": {"field": "source", "any": [{"kind": "import_statement"}, {"kind": "export_statement"}]}}}, "message": "builtin module"}]))
    esm_globals = {**{g: "readonly" for g in globals_node}, **{g: "off" for g in cjs_names}}
    docs.append(probe("probe-esm-require-unbound", "Node fact: an ES module (selected here by extension, .mjs/.mts) has no require, module, exports, __dirname or __filename (eslint-plugin-n's recommended-module turns them off over globals.node). Selection by the nearest package.json `type` is not expressible today.", [
        {"id": "reference", "ast": {"file": {"path": {"regex": "\\.m[jt]s$"}}, "languageOptions": {"sourceType": "module", "globals": esm_globals},
                                    "rule": {"kind": "identifier", "regex": "^(?:" + "|".join(cjs_names) + ")$", "resolves": {"unresolved": True}}}, "message": "not defined in an ES module"}]))
    return docs


# ---- main ------------------------------------------------------------------------------------------------------------

def settle(relative, doc, shipped, other=None):
    """Carries suppress.biome over from the committed document (under `relative`, else under `other` for a port that
    moves) and sets the revision: the committed one when nothing else changed, one more for a shipped document that
    changed."""
    paths = [os.path.join(REPOSITORY, directory, f"{doc['id']}.json") for directory in (relative, other) if directory]
    path = next((path for path in paths if os.path.exists(path)), None)
    if path is None:
        return
    with open(path) as handle:
        committed = json.load(handle)
    biome = {clause["id"]: clause["violation"]["suppress"]["biome"] for clause in committed["clauses"]
             if "biome" in clause.get("violation", {}).get("suppress", {})}
    for clause in doc["clauses"]:
        if clause["id"] in biome and "suppress" in clause["violation"]:
            clause["violation"]["suppress"]["biome"] = biome[clause["id"]]
    doc["revision"] = committed["revision"]
    if shipped and doc != committed:
        doc["revision"] += 1


def write(root, relative, doc, compact=False, shipped=False, other=None):
    settle(relative, doc, shipped, other)
    path = os.path.join(root, relative, f"{doc['id']}.json")
    os.makedirs(os.path.dirname(path), exist_ok=True)
    text = json.dumps(doc, separators=(",", ":")) if compact else json.dumps(doc, indent=2)
    with open(path, "w") as handle:
        handle.write(text + "\n")
    if other and os.path.exists(os.path.join(root, other, f"{doc['id']}.json")):
        os.remove(os.path.join(root, other, f"{doc['id']}.json"))


def write_port(root, doc, compact=False):
    """Writes a port's original to docs/rule-syntax/packs/node/originals when SHIPPED lists it, else the port to
    packs/node/candidates/rules, each repeated sub-rule written once (`compact_doc`)."""
    doc = compact_doc(doc)
    candidates = os.path.join(PACK, "candidates", "rules")
    if doc["id"] in SHIPPED:
        write(root, ORIGINALS, doc, compact, shipped=True, other=candidates)
    else:
        write(root, candidates, doc, compact, other=ORIGINALS)


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--tools")
    parser.add_argument("--root", default=REPOSITORY)
    parser.add_argument("--es-syntax-out", help="write only n-no-unsupported-features-es-syntax, to this path")
    args = parser.parse_args()
    os.environ["RERAIL_NODE_POLICIES_TOOLS"] = os.path.abspath(args.tools or nearest_tools())
    builtins, globals_node, trace, node_builtins, node_builtin_maps, es_syntax = load_data(tools_dir())
    if args.es_syntax_out:
        with open(args.es_syntax_out, "w") as out:
            json.dump(es_syntax_doc(es_syntax), out)
        return
    for doc in syntax_docs() + prefer_global_docs() + prefer_promises_docs() + [no_path_concat_doc(), prefer_node_protocol_doc(builtins),
                                                                            prefer_import_assert_strict_doc(), prefer_process_get_builtin_module_doc(builtins, node_builtins)] + no_restricted_docs() + resolution_docs():
        write_port(args.root, doc)
    write_port(args.root, no_deprecated_api_doc(trace), compact=True)
    write_port(args.root, unsupported_builtins_doc(node_builtin_maps["node"], globals_node, "node-builtins"), compact=True)
    write_port(args.root, unsupported_builtins_doc(node_builtin_maps["es"], globals_node, "es-builtins", es=True), compact=True)
    write_port(args.root, es_syntax_doc(es_syntax), compact=True)
    write_port(args.root, hashbang_doc())
    write_port(args.root, no_unpublished_bin_doc())
    write_port(args.root, no_top_level_await_doc())
    for doc in probe_docs(builtins, globals_node):
        write(args.root, os.path.join(PACK, "candidates", "probes", "rules"), doc)


if __name__ == "__main__":
    main()
