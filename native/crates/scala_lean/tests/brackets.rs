//! An argument that is a `*` alone: the vararg look-ahead reads no token before the argument.

/// Each text read (or refused) without an arithmetic overflow, which a debug build panics at.
#[test]
fn a_star_alone_as_an_argument_is_read_without_overflow() {
    for src in ["f(*)\n", "f(*, a)\n", "f(a, *)\n", "f(*)", "f(* )\n"] {
        let _ = rerail_scala_lean::tape(src.as_bytes());
    }
}
