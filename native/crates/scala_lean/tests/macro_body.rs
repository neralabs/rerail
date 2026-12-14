//! A macro body whose call or type arguments are left open: the refusal in them leaves no frame for
//! the mark over the macro body to drop (found by the `scala` fuzz target).

/// Each text read (or refused) without the tape writer's frame check, which a debug build panics at.
#[test]
fn a_macro_body_whose_arguments_stay_open_is_refused_without_a_frame_left() {
    for src in ["macro f(\n", "def i = macro M.B(j\n", "def i = macro f[\n"] {
        let _ = rerail_scala_lean::tape(src.as_bytes());
    }
}
