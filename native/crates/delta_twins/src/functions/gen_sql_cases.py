# The SQLite cases of the function table's tests (sql_cases.rs): SQLite's own answers to the main engine's
# `sqlite_functions_as_sqlite_has_them` and `substr_is_sqlites` calls. Run here: `python3 -I gen_sql_cases.py`.
import sqlite3, json
db = sqlite3.connect(":memory:")
q = lambda sql, *a: db.execute(sql, a).fetchone()[0]
def rs(x):
    o='"'
    for c in x:
        if c=='"': o+='\\"'
        elif c=='\\': o+='\\\\'
        elif ord(c)<0x20 or ord(c)==0x7f: o+='\\u{%x}'%ord(c)
        else: o+=c
    return o+'"'
def lit(v):
    if v is None: return "None"
    if isinstance(v, int): return f"Some(N({v}))"
    return "Some(T(" + rs(v) + "))"
def s_(x): return rs(x)
words = ["", "a", "héllo wörld", "  pad  ", "_lazy_name", "x.y.z", "'quoted'"]
out = []
for s in words:
    for (y, z) in [(1,1),(0,3),(-3,2),(2,-1),(5,100),(-20,4),(3,0),(1,-2)]:
        out.append(f'(F::SqlSubstr, &[t({s_(s)}), n({y}), n({z})], {lit(q("SELECT substr(?1, ?2, ?3)", s, y, z))}),')
        out.append(f'(F::SqlSubstr2, &[t({s_(s)}), n({y})], {lit(q("SELECT substr(?1, ?2)", s, y))}),')
        if s.isascii():
            out.append(f'(F::SqlSubstrBytes, &[t({s_(s)}), n({y}), n({z})], {lit(q("SELECT CAST(substr(CAST(?1 AS BLOB), ?2, ?3) AS TEXT)", s, y, z))}),')
    for sub in ["", "l", "wö", "z", "lazy"]:
        out.append(f'(F::SqlInstr, &[t({s_(s)}), t({s_(sub)})], {lit(q("SELECT instr(?1, ?2)", s, sub))}),')
    for ch in [" ", "'\"", "._"]:
        out.append(f'(F::SqlTrim2, &[t({s_(s)}), t({s_(ch)})], {lit(q("SELECT trim(?1, ?2)", s, ch))}),')
        out.append(f'(F::SqlLtrim2, &[t({s_(s)}), t({s_(ch)})], {lit(q("SELECT ltrim(?1, ?2)", s, ch))}),')
    out.append(f'(F::SqlTrim, &[t({s_(s)})], {lit(q("SELECT trim(?1)", s))}),')
    out.append(f'(F::SqlUpper, &[t({s_(s)})], {lit(q("SELECT upper(?1)", s))}),')
    out.append(f'(F::Strlen, &[t({s_(s)})], {lit(q("SELECT length(?1)", s))}),')
    for p in ["%", "_%", "%lazy%", "X.Y.Z", "h_llo%", ""]:
        out.append(f'(F::SqlLike, &[t({s_(s)}), t({s_(p)})], {lit(q("SELECT ?1 LIKE ?2", s, p))}),')
for s in ["12", " -7x", "+3", "abc", "", "4.5"]:
    out.append(f'(F::SqlCastInt, &[t({s_(s)})], {lit(q("SELECT CAST(?1 AS INTEGER)", s))}),')
for n in [0, 46, 0xe9, 0x1F600]:
    out.append(f'(F::SqlChar, &[n({n})], {lit(q("SELECT char(?1)", n))}),')
for s in ["", "a", "a.b.c", "pkg.mod.name", "é.ü.x"]:
    for i in range(-7, 8):
        for n in range(-7, 8):
            out.append(f'(F::Substr, &[t({s_(s)}), n({i}), n({n})], {lit(q("SELECT substr(?1, ?2 + 1, ?3)", s, i, n))}),')
print(sqlite3.sqlite_version, len(out))
open("sql_cases.rs","w").write("// SQLite " + sqlite3.sqlite_version + "'s answers (Python's sqlite3), written by gen_sql_cases.py (beside it): the main engine's\n// `sqlite_functions_as_sqlite_has_them` and `substr_is_sqlites` cases.\n{\n&[\n" + "\n".join("    " + l for l in out) + "\n]\n}\n")
