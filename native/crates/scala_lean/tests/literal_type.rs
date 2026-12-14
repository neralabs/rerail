//! A literal type where the grammar takes a simple type: a compound type's part (`A with "b"`), a refined type's
//! base, a generic or projected type's (`"a"[T]`, `"a"#T`), a constructor (`new 1`). tree-sitter reads none (its tree
//! has an error), and the parser refuses each: it wrote `literal_type` as a compound type's `extra`, a code its format 16
//! table lacks (found by the `scala` fuzz target).

#[test]
fn a_literal_type_where_a_simple_type_is_taken_is_refused() {
    for src in [
        "object A {\n  f { c}\n  hfinalapi A { self: B\n  with C\n  with \"\"\"\"\"\"\"\"\"\"\"\"\"\"\"}\n}\n",
        "val x: A with \"b\" = y\n",
        "val x: \"a\" with B = y\n",
        "val x: \"a\" { type T } = y\n",
        "val x: \"a\"[T] = y\n",
        "val x: \"a\"#T = y\n",
        "val x = new A with 1\n",
        "val x = new 1\n",
        "class C extends \"a\"\n",
        "given x: 1 with {}\n",
    ] {
        assert!(rerail_scala_lean::tape(src.as_bytes()).is_err(), "{src}");
    }
}

/// Where the grammar takes `literal_type` (a type, an infix type's operand, a given's type) or an annotated one
/// (`"a" @u`, a simple type's place), the parser reads it.
#[test]
fn a_literal_type_where_a_type_is_taken_is_read() {
    for src in [
        "val x: \"a\" = y\n",
        "val x: -1 = y\n",
        "def f(x: 1 | 2): true = y\n",
        "val x: \"a\" @u = y\n",
        "val x: A with \"b\" @u = y\n",
        "given x: 1 = y\n",
    ] {
        assert!(rerail_scala_lean::tape(src.as_bytes()).is_ok(), "{src}");
    }
}
