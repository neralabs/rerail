//! Blanks before a block quote's continuation `>`: counted as tree-sitter-md's scanner counts them
//! (in a byte, wrapping), not overflowing.

/// More than 255 columns of blanks before `>` or text in an open block quote, read (or refused)
/// without an arithmetic overflow, which a debug build panics at.
#[test]
fn long_blank_runs_in_a_block_quote_do_not_overflow() {
    for blanks in [" ".repeat(300), "\t".repeat(80), " ".repeat(1000)] {
        for src in [format!("> a\n{blanks}> b\n"), format!("> a\n{blanks}b\n"), format!("> > a\n{blanks}> > b\n")] {
            let _ = rerail_markdown_lean::tape(src.as_bytes());
        }
    }
}
