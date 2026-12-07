"""Auto-generate per-target libFuzzer dictionaries from lean lexer tables and adversarial tokens."""

import re

from .build import ROOT

# Map dialect labels to the lean crate whose lex.rs defines its keyword/operator tokens.
LEX_CRATES = {
    "c": "c_lean",
    "cpp": "c_lean",
    "csharp": "csharp_lean",
    "go": "go_lean",
    "html": "html_lean",
    "java": "java_lean",
    "javascript": "ecma_lean",
    "typescript": "ecma_lean",
    "tsx": "ecma_lean",
    "kotlin": "kotlin_lean",
    "markdown": "markdown_lean",
    "php": "php_lean",
    "python": "python_lean",
    "rust": "rust_lean",
    "scala": "scala_lean",
    "sql": "sql_lean",
    "swift": "swift_lean",
    "vue": "vue_lean",
}

# Shared adversarial tokens that trigger lexer edge cases, sentinel bugs, and backtracking.
ADVERSARIAL_TOKENS = [
    b"\r",
    b"\r\n",
    b"\x00",
    b"\x0b",
    b"\x0c",
    b"\x1b",
    "\ufeff".encode("utf-8"),  # UTF-8 BOM
    "\u2028".encode("utf-8"),  # Line separator
    "\u2029".encode("utf-8"),  # Paragraph separator
    "\u00a0".encode("utf-8"),  # NBSP
    "\u061c".encode("utf-8"),  # Arabic letter mark (Blade crash)
    b"0x",
    b"0X",
    b"0b",
    b"0o",
    b"1e+",
    b"1.5e-",
    b'"""',
    b"'''",
    b"`",
    b"f'{",
    b"${",
    b"${`",
    b"/*",
    b"*/",
    b"//",
    b"<!--",
    b"-->",
    b"((",
    b"[[",
    b"{{",
    b"<<",
    b">>",
    b">>>",
    b"::",
    b"->",
    b"=>",
    b"<:",
    b"#[",
    b"#]",
    b"...",
    b"?.",
    b"??",
    b"?:",
    b":=",
    b"!=",
    b"<=",
    b">=",
    b"&&",
    b"||",
    b":- ",
]

EXTRA_TOKENS = {
    "rr": [
        b".decl",
        b".violation",
        b".policy",
        b".mode",
        b".scope",
        b".layout",
        b"#include",
        b":-",
        b"=>",
        b"~",
        b"must",
        b"may",
        b"fix",
        b"join",
        b"ordered by",
        b"count",
        b"min",
        b"max",
        b"sum",
    ],
    "blade": [
        b"@php",
        b"@endphp",
        b"@for",
        b"@endfor",
        b"@foreach",
        b"@endforeach",
        b"@if",
        b"@endif",
        b"@aware",
        b"@props",
        b"{{",
        b"}}",
        b"{!!",
        b"!!}",
        b"{{--",
        b"--}}",
    ],
    "php": [
        b"<?php",
        b"<?=",
        b"?>",
        b"endfor;",
        b"endforeach;",
        b"endwhile;",
        b"endif;",
        b"<<<EOF\n",
        b"<<<'EOF'\n",
        b"$x",
        b"${",
        b"`${",
    ],
    "sql": [
        b"BEGIN;",
        b"COMMIT;",
        b"ROLLBACK;",
        b"END;",
        b"SELECT",
        b"FROM",
        b"WHERE",
        b"EXTRACT(",
        b"SUBSTRING(",
        b"EXPLAIN",
        b"$$",
    ],
    "json": [
        b"true",
        b"false",
        b"null",
        b",}",
        b",]",
        b"1e+309",
        b"-0.0",
        b'\\u0000',
        b'\\uD800',
    ],
    "css": [
        b"@media",
        b"@import",
        b"@keyframes",
        b"@supports",
        b"@scope",
        b":::",
        b":not(",
        b":has(",
        b"calc(",
        b"var(--",
    ],
    "uglycl": [
        b"(define (",
        b"(word ",
        b"(room ",
        b"(queue ",
        b"(do ((",
        b"(loop ",
        b"(break)",
        b"(when ",
        b"(unless ",
        b"(if ",
        b"(begin ",
        b"(seed ",
        b"(drain ",
        b"(by-kind ",
        b"(phase ",
        b"(call ",
        b"(at ",
        b"(quotient ",
        b"(min ",
        b"(max ",
        b"(scan ",
        b"(segmented-scan ",
        b"(compact ",
        b"(histogram ",
        b"(radix-sort ",
        b"#:most ",
        b"#:until ",
        b"#:over ",
        b"#:capacity ",
        b"#:from ",
        b"#:count ",
        b"#:kinds ",
        b"#:n ",
        b"#:form ",
        b"#:accumulates ",
        b"...",
        b"; ",
        b"uint32_t",
        b"compacted",
        b"strided",
    ],
    "literal-regex": [
        b"(?:",
        b"(?=",
        b"(?!",
        b"(?<=",
        b"(?<!",
        b"(?i)",
        b"(?s)",
        b"(?m)",
        b"\\w",
        b"\\d",
        b"\\s",
        b"\\b",
        b"\\A",
        b"\\z",
        b"\\p{L}",
        b"{1000}",
        b"{0,999}",
        b"{1,500}",
        b"+?",
        b"*?",
        b"\\1",
        b"[^a-z]",
    ],
}

BYTE_LITERAL_RE = re.compile(r'b"((?:[^"\\]|\\.)+)"')
STR_LITERAL_RE = re.compile(r'"([A-Za-z_@.#$:?<>=!~%^&*+/|-]{1,24})"')


def _extract_lex_tokens(crate_name):
    tokens = []
    lex_path = ROOT / "native/crates" / crate_name / "src/lex.rs"
    if not lex_path.is_file():
        return tokens
    text = lex_path.read_text(encoding="utf-8", errors="ignore")
    for m in BYTE_LITERAL_RE.finditer(text):
        raw = m.group(1)
        if "\\" in raw:
            continue
        data = raw.encode("ascii", errors="ignore")
        if 1 <= len(data) <= 32:
            tokens.append(data)
    return tokens


def _extract_rr_tokens():
    tokens = []
    p = ROOT / "native/crates/rr_syntax/src/syntax.rs"
    if p.is_file():
        text = p.read_text(encoding="utf-8", errors="ignore")
        for m in STR_LITERAL_RE.finditer(text[:4000]):
            tokens.append(m.group(1).encode("ascii"))
    return tokens


def format_dict_line(token: bytes) -> str:
    escaped = []
    for b in token:
        if b == 0x22:  # "
            escaped.append('\\"')
        elif b == 0x5C:  # \
            escaped.append("\\\\")
        elif 0x20 <= b <= 0x7E:
            escaped.append(chr(b))
        else:
            escaped.append(f"\\x{b:02x}")
    return '"' + "".join(escaped) + '"\n'


def build_dictionary(target: str) -> str | None:
    """Return libFuzzer dictionary text for `target`, or None for binary recipe/tape targets."""
    if target == "tape" or target.startswith("tree-") or target.startswith("reader-"):
        return None
    if target.startswith("mapped-"):
        return (
            '"RRT1"\n"RR17"\n"RRTZ"\n"RAX1"\n"RRPOUT01"\n"RRPROG01"\n"RRBITS01"\n"rrlrun01"\n'
            '"RUN0"\n"LAY0"\n"RRBLOCK1"\n'
            '"\\x00\\x00\\x00\\x00"\n"\\xff\\xff\\xff\\xff"\n"\\xfe\\xfe\\xfe\\xfe"\n'
            '"\\x20\\x00\\x00\\x00"\n"\\xff\\xff\\xff\\x7f"\n"\\x00\\x00\\x00\\x80"\n'
        )
    base_dialect = target
    if target.startswith(("fragment-", "aot-")):
        base_dialect = target.split("-", 1)[1]
    tokens = list(ADVERSARIAL_TOKENS)
    if crate := LEX_CRATES.get(base_dialect):
        tokens.extend(_extract_lex_tokens(crate))
    if base_dialect == "rr":
        tokens.extend(_extract_rr_tokens())
    tokens.extend(EXTRA_TOKENS.get(target, ()))
    tokens.extend(EXTRA_TOKENS.get(base_dialect, ()))

    seen = set()
    lines = []
    for tok in tokens:
        if not tok or len(tok) > 64 or tok in seen:
            continue
        seen.add(tok)
        lines.append(format_dict_line(tok))
    return "".join(lines) if lines else None
