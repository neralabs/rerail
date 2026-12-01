"""Checks that packs/javascript/rules/lib/unicorn-prefer-node-protocol.modules.rerail lists exactly the modules the
regex of the policy JSON, the original originals/unicorn-prefer-node-protocol.json, names.
    python3 docs/rule-syntax/packs/javascript/check-unicorn-prefer-node-protocol.py"""
import os, re, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
gen = __import__("gen-unicorn-prefer-node-protocol")

table = re.findall(r'bare_builtin\("([^"]+)"\)\.', open(gen.OUT).read())
want = gen.names()
if sorted(table) != want:
    sys.exit(f"differs: table only {sorted(set(table) - set(want))}, JSON only {sorted(set(want) - set(table))}")
print(f"ok: {len(table)} modules")
