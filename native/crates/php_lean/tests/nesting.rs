//! Nested text read once a level, and closing brackets with none open refused, not counted below
//! zero.

use rerail_php_lean::{Refusal, Tape, tape, tape_text};
use std::time::{Duration, Instant};

/// `src` read in far less time than a reading exponential in its nesting takes.
fn read_quickly(src: &str) -> Result<Tape, Refusal> {
    let t = Instant::now();
    let r = tape(src.as_bytes());
    assert!(t.elapsed() < Duration::from_secs(2), "{:?} for {} bytes", t.elapsed(), src.len());
    r
}

fn count(tape: &Tape, kind: &str) -> usize {
    tape_text(tape).lines().filter(|l| l.trim_start().split(' ').next() == Some(kind)).count()
}

/// `` `${`${$a}`}` ``: each `${…}` holds the next shell command, whose kind keeps the `{` out of
/// the tape; it is read once.
#[test]
fn nested_shell_commands_in_interpolations_are_read_once() {
    let mut s = String::from("$a");
    for _ in 0..40 {
        s = format!("`${{{s}}}`");
    }
    let tape = read_quickly(&format!("<?php\n$b = {s};\n")).unwrap();
    assert_eq!(count(&tape, "shell_command_expression"), 40);
    // Unclosed, as in a cut file: refused.
    assert!(read_quickly(&format!("<?php\n$b = {};\n", "`${".repeat(40))).is_err());
}

/// `"x{$a->b("x{$a->b(0)}")}"`: each `{$…}` holds a call, whose kind keeps the `{` out (past the
/// string's start).
#[test]
fn nested_braced_interpolations_are_read_once() {
    let mut s = String::from("0");
    for _ in 0..40 {
        s = format!("\"x{{$a->b({s})}}\"");
    }
    let tape = read_quickly(&format!("<?php\n$b = {s};\n")).unwrap();
    assert_eq!(count(&tape, "encapsed_string"), 40);
}

/// `list($a, 0 => list($a, 0 => …))`: an item after a variable's `,` is read once, the `,` stored
/// or not by its first node.
#[test]
fn nested_list_items_are_read_once() {
    let mut s = String::from("list($a)");
    for _ in 0..40 {
        s = format!("list($a, 0 => {s})");
    }
    let _ = read_quickly(&format!("<?php\n{s} = $b;\n"));
}

/// A `foreach` head whose `as` side closes a bracket it did not open.
#[test]
fn a_stray_closer_in_a_foreach_head_is_refused() {
    for src in ["<?php foreach ($a as ]) {}", "<?php foreach ($a as }) {}", "<?php foreach ($a as $k]) {}"] {
        assert!(tape(src.as_bytes()).is_err(), "{src}");
    }
}
