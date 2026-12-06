"""Write the fixed short-file, expression-width and expression-depth cases for the parity test."""
import argparse
from pathlib import Path


# Replace the marker with an expression. The host program needs only to parse.
HOSTS = {
    "rr": ("out(@).", "rerail"),
    "python": ("x = @", "py"), "json": ("@", "json"),
    "java": ("class T { int f() { return @; } }", "java"),
    "rust": ("fn f() -> i32 { @ }", "rs"),
    "c": ("int f(void) { return @; }", "c"),
    "cpp": ("int f() { return @; }", "cc"),
    "csharp": ("class T { int F() { return @; } }", "cs"),
    "go": ("package p\nvar x = @", "go"),
    "javascript": ("const x = @;", "js"), "typescript": ("const x = @;", "ts"),
    "tsx": ("const x = <p>{@}</p>;", "tsx"),
    "kotlin": ("val x = @", "kt"), "scala": ("object T { val x = @ }", "scala"),
    "swift": ("let x = @", "swift"), "php": ("<?php $x = @;", "php"),
    "sql": ("SELECT @;", "sql"), "css": ("a { width: calc(@); }", "css"),
    "uglykl": ("int f(void) { return @; }", "uglykl"),
    "uglykl-expanded": ("int f(void) { return @; }", "c"),
    "blade": ("<p>{{ @ }}</p>", "blade.php"),
    "vue": ("<template><div/></template>\n<script>const x = @;</script>", "vue"),
}
OTHER = {
    "html": "html", "markdown": "md", "markdown-inline": "md",
    "regex": "regex", "brace-format": "fmt", "percent-format": "fmt", "eslint-directive": "txt",
}
PRIORITY = ("rr", "python", "json", "java", "rust")
SHORT = {
    "empty": "", "space": " ", "line-feed": "\n", "crlf": "\r\n", "tab": "\t",
    "name": "x", "name-lf": "x\n", "name-space": "x ", "integer": "1", "integer-lf": "1\n",
    "semicolon": ";", "dot": ".", "comment-slashes": "//", "comment-hash": "#",
    "empty-quotes": '""', "empty-array": "[]", "empty-braces": "{}", "empty-parens": "()",
    "pair": "a,b", "tuple": "a,b,", "one-tuple": "x=a,", "assignment": "x=1",
    "keyword": "if", "utf8-name": "é",
}
LOCAL_SHORT = {
    "go": ["package a", "package a\n", "package a ", "package a\nvar x=1", "package a\nvar x=1 ", "package a\nvar x=1\n"],
    # The last three cases vary only the line ending of the saved compiled-rr/recovery-1 fixture.
    "rr": ["a().", "a(0).", ".decl a()", "a(1).\n", ".po.popo\rpo ", ".po.popo\npo ", ".po.popo\r\npo "],
    "python": ["pass", "x=a,b,", "x=a,b,\n", "x = (a,)", "x = a, b"],
    "json": ["-1", "0", "0.0", "true", "null", "false", "[]\n"],
    "rust": ["fn f(){}", "mod x;", "use a;", "struct X;"],
    "java": [";;", "class A{}", "// x", "/* */"],
    "kotlin": ["val x=1", "fun f()=1", "val x=0", "1L"],
    "markdown": ["# a", "a\n-", "> a", "a\n="], "markdown-inline": ["*a*", "[a]", "`a`"],
    "scala": ["-//a\n", "object A", "val x=1"],
    "html": ["<p>", "<p/>", "<p></p>"], "vue": ["<p/>", "<p></p>"],
    "sql": ["select 1", "select 1;"], "php": ["<?php", "<?php 1;"],
}


def file_cases(lang):
    for key, source in SHORT.items():
        yield "short-" + key, source
    for i, source in enumerate(LOCAL_SHORT.get(lang, ())):
        yield f"short-local-{i:02}", source

    if lang in HOSTS:
        host, _ = HOSTS[lang]
        depths = [1, 8, 32, 64, 96, 128, 192]
        if lang in {"java", "rust", "json", "c", "go", "csharp", "kotlin", "php", "scala", "sql", "swift", "javascript", "typescript", "tsx"}:
            depths += [256, 384, 512]
        for n in depths:
            left, right = ("[", "]") if lang == "json" else ("(", ")")
            yield f"nested-{n:04}", host.replace("@", left * n + "1" + right * n)
        for n in [1, 16, 128, 1024, 2048]:
            values = ",".join(["1"] * n)
            if lang == "json":
                text = "[" + values + "]"
            elif lang == "rr":
                text = "out(" + values + ")."
            elif lang == "css":
                text = "a { width: max(" + values + "); }"
            else:
                text = host.replace("@", "g(" + values + ")")
            yield f"wide-{n:04}", text
        if lang != "json":
            for n in [2, 16, 64, 128, 256, 512]:
                yield f"chain-{n:04}", host.replace("@", " + ".join(["1"] * n))
            for levels in [1, 5, 8, 10, 12]:
                expr = "1"
                for _ in range(levels):
                    expr = f"({expr} + {expr})"
                yield f"balanced-{levels:04}", host.replace("@", expr)
    elif lang in {"html", "regex"}:
        left, right = ("<i>", "</i>") if lang == "html" else ("(?:", ")")
        for n in [1, 8, 32, 64, 96, 128, 192]:
            yield f"nested-{n:04}", left * n + "a" + right * n
    for n in [32, 2048, 8192, 16384, 65536]:
        # One token or text node grows. Its syntactic nesting stays constant.
        token = "a" * n
        if lang in HOSTS:
            if lang == "css":
                text = f'a {{ content: "{token}"; }}'
            else:
                text = HOSTS[lang][0].replace("@", '"' + token + '"')
        elif lang == "html":
            text = "<p>" + token + "</p>"
        elif lang == "eslint-directive":
            text = "/* eslint-disable " + token + " */"
        else:
            text = token
        yield f"token-{n:05}", text


def cases(lang):
    for name, text in file_cases(lang):
        yield name, text
        if lang == "go" and not name.startswith("short-"):
            yield name + "-lf", text + "\n"


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("directory", type=Path)
    cli.add_argument("--fuzzer-seeds", choices=["short", "expressions"],
                     help="write additional seeds for the five priority libFuzzer targets")
    args = cli.parse_args()
    langs = {**{k: ext for k, (_, ext) in HOSTS.items()}, **OTHER}
    if args.fuzzer_seeds:
        langs = {k: langs[k] for k in PRIORITY}
    size = 0
    for dialect, extension in langs.items():
        directory = args.directory / dialect
        directory.mkdir(parents=True, exist_ok=False)
        for key, source in cases(dialect):
            data = source.encode()
            if args.fuzzer_seeds == "short" and (not key.startswith("short-") or len(data) > 8):
                continue
            if args.fuzzer_seeds == "expressions" and (key.startswith("short-") or len(data) > 4096):
                continue
            (directory / f"{key}.{extension}").write_bytes(data)
            size += 1
    print(f"{size} cases across {len(langs)} file grammars")


if __name__ == "__main__":
    main()
