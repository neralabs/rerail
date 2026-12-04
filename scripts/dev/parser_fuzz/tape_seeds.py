"""Encode the shapes of independent reference trees as editable inputs to the reader model."""
import ast
import json

from .build import ROOT
from .readers import large_shapes


def operation(kind, children):
    code = sum(kind.encode("utf-8")) % 26 if isinstance(kind, str) else kind % 26
    if children:
        return chr(65 + code) + "".join(children) + ")"
    return chr(97 + code)


def python_shape(node):
    # The fixture stores CPython's ast.dump. Each call in that notation is one AST node.
    def children(arg):
        if isinstance(arg, ast.Call):
            yield python_shape(arg)
        else:
            for child in ast.iter_child_nodes(arg):
                yield from children(child)
    subtrees = [tree for arg in [*node.args, *node.keywords] for tree in children(arg)]
    return operation(node.func.id, subtrees)


def seeds():
    source = "fixtures/python/value/ast-dump/cpython.expected.json"
    cases = json.loads((ROOT / source).read_text())["cases"]
    for index, case in enumerate(cases):
        dump = case.get("dump")
        if dump:
            yield f"{source}#/cases/{index}/dump", python_shape(ast.parse(dump, mode="eval").body).encode()
    source = "fixtures/blade/blade/forte/fixtures.expected.json"
    for index, case in enumerate(json.loads((ROOT / source).read_text())["cases"]):
        nodes = case["tree"]["n"]
        def encode(i):
            children = []
            child = nodes[i][2]
            while child >= 0:
                children.append(encode(child))
                child = nodes[child][4]
            return operation(nodes[i][0], children)
        if nodes:
            yield f"{source}#/cases/{index}/tree/n", encode(0).encode()
    for count in (255, 256, 257, 1023, 1024, 1025, 2049):
        # The implicit root counts as a node. Cover both sides of the existing reader-test boundaries.
        yield f"native/crates/tape_format/src/f16.rs#generated_tapes/{count}-node-flat", b"a" * (count - 1)
    for name, shape in large_shapes().items():
        yield f"scripts/dev/parser_fuzz/readers.py#large_shapes/{name}", shape
