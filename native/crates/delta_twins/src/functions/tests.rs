//! The function table's cases: the main engine's tests' (`strings::functions`, `strings/tests.rs`), copied in. Each
//! call is counted, then written into the room its count gave, and the two lengths must agree.

use super::*;
use alloc::string::String;
use alloc::vec;

/// A case's expected value.
#[derive(Clone, Debug, PartialEq, Eq)]
enum V {
    N(i64),
    T(String),
}
use V::N;

#[allow(non_snake_case)]
fn T(s: &str) -> V {
    V::T(s.into())
}

fn t(s: &'static str) -> Arg<'static> {
    Arg::Text(s.as_bytes())
}

fn n(v: i64) -> Arg<'static> {
    Arg::Number(v)
}

/// `f` of `args`: counted, written, and the count the length written.
fn ev(f: F, args: &[Arg<'_>]) -> Option<V> {
    let mut c = Out::count();
    let counted = call(f, args, &mut c)?;
    match counted {
        Value::Number(v) => Some(N(v)),
        Value::Text => {
            let mut buf = vec![0u8; c.len()];
            let mut w = Out::into(&mut buf);
            assert_eq!(call(f, args, &mut w), Some(Value::Text), "{f:?}: written as counted");
            assert_eq!(w.len(), c.len(), "{f:?} {args:?}: the length written is the count");
            // Compared as it is made: its own text matches, the text one byte longer, or with its last byte changed,
            // does not.
            let mut eq = Out::compare(&buf);
            call(f, args, &mut eq);
            assert!(eq.matches(), "{f:?} {args:?}: a text compared with itself");
            let mut longer = buf.clone();
            longer.push(b'x');
            let mut ne = Out::compare(&longer);
            call(f, args, &mut ne);
            assert!(!ne.matches(), "{f:?} {args:?}: a text compared with a longer one");
            if let Some(last) = buf.len().checked_sub(1) {
                let mut other = buf.clone();
                other[last] ^= 1;
                let mut ne = Out::compare(&other);
                call(f, args, &mut ne);
                assert!(!ne.matches(), "{f:?} {args:?}: a text compared with one its last byte changed");
            }
            Some(V::T(String::from_utf8(buf).expect("a text is UTF-8")))
        }
    }
}

fn check(cases: &[(F, &[Arg<'static>], Option<V>)]) {
    for (f, args, want) in cases {
        assert_eq!(ev(*f, args), *want, "{f:?}{args:?}");
    }
}

/// The table: every function by its place, its name unique; each found by its own name and arity.
#[test]
fn every_function_is_found_by_its_name() {
    for (i, f) in F::ALL.iter().enumerate() {
        assert_eq!(*f as usize, i);
        assert_eq!(F::of(i as u32), Some(*f));
        assert_eq!(by_name(f.sig().name.as_bytes(), f.sig().args.len()).map(|(g, _)| g), Some(*f), "{}", f.sig().name);
        assert_eq!(FUNCTIONS.iter().filter(|g| g.name == f.sig().name).count(), 1);
    }
    for (name, arity, f) in [("+", 2, F::Add), ("%", 2, F::Mod), ("add", 2, F::Add), ("strlen", 1, F::Strlen), ("substr", 3, F::Substr), ("trim", 2, F::SqlTrim2), ("length", 1, F::Strlen)] {
        assert_eq!(by_name(name.as_bytes(), arity), Some((f, false)), "{name}");
    }
    assert_eq!(by_name(b"like", 2), Some((F::SqlLike, true)), "`@like(pattern, x)`, SQL's order");
    for (name, arity) in [("git_commit", 1), ("rr_node_text", 1), ("rr_admit_pairs", 4), ("add", 3), ("nothing", 1)] {
        assert_eq!(by_name(name.as_bytes(), arity), None, "{name}/{arity}: not a function here");
    }
}

/// Integer arithmetic: no value on overflow or for a zero divisor; division truncates.
#[test]
fn arithmetic_has_no_value_past_its_range() {
    check(&[
        (F::Add, &[n(2), n(3)], Some(N(5))),
        (F::Add, &[n(i64::MAX), n(1)], None),
        (F::Sub, &[n(2), n(3)], Some(N(-1))),
        (F::Sub, &[n(i64::MIN), n(1)], None),
        (F::Mul, &[n(-4), n(3)], Some(N(-12))),
        (F::Mul, &[n(i64::MAX), n(2)], None),
        (F::Div, &[n(-7), n(2)], Some(N(-3))),
        (F::Div, &[n(7), n(0)], None),
        (F::Div, &[n(i64::MIN), n(-1)], None),
        (F::Mod, &[n(-7), n(2)], Some(N(-1))),
        (F::Mod, &[n(7), n(0)], None),
        (F::Max, &[n(-7), n(2)], Some(N(2))),
        (F::Min, &[n(-7), n(2)], Some(N(-7))),
        (F::FlatBin, &[t("+"), n(1), n(2)], Some(N(3))),
        (F::FlatBin, &[t("*"), n(1 << 40), n(2)], Some(N(1 << 62))),
        (F::FlatBin, &[t("/"), n(1), n(2)], Some(N(1 << 62))),
        (F::FlatBin, &[t("-"), n(1 << 62), n(2)], Some(N(1 << 62))),
        (F::Add, &[t("1"), n(2)], None),
    ]);
}

/// `@place`, `@place_path` and `@place_line` as the main engine's `a_place_is_native_and_encoded_as_sql_encodes_it`
/// gives them: `-2 - (path << 32 | line)`, `unset` (-1) for a line outside `0 .. 2^32`.
#[test]
fn a_place_is_encoded_as_sql_encodes_it() {
    for (p, l) in [(0i64, 0i64), (5, 7), (123_456, (1 << 32) - 1), (9, -1), (9, 1 << 32)] {
        let sql = if (0..1 << 32).contains(&l) { -2 - (p * (1 << 32) + l) } else { -1 };
        assert_eq!(ev(F::Place, &[n(p), n(l)]), Some(N(sql)), "@place({p}, {l})");
        if sql != -1 {
            assert_eq!(ev(F::PlacePath, &[n(sql)]), Some(N(p)));
            assert_eq!(ev(F::PlaceLine, &[n(sql)]), Some(N(l)));
        }
    }
}

/// `core.rerail`'s text functors give the values its comments give as examples (`text_functors_follow_core_rr`).
#[test]
fn text_functors_follow_core_rr() {
    check(&[
        (F::PkgUp, &[t("a.b.c"), n(1)], Some(T("a.b"))),
        (F::PkgUp, &[t("a.b.c"), n(0)], Some(T("a.b.c"))),
        (F::PkgUp, &[t("a"), n(5)], Some(T(""))),
        (F::PkgUp, &[t(""), n(1)], Some(T(""))),
        (F::Join, &[t("src/a"), t("../c")], Some(T("src/c"))),
        (F::Join, &[t("src/a"), t("./b/../c.ts")], Some(T("src/a/c.ts"))),
        (F::Join, &[t("x/../y"), t("z")], Some(T("x/../y/z"))),
        (F::Join, &[t("a"), t("../../b")], Some(T("b"))),
        (F::Join, &[t("a"), t("/b/./c")], Some(T("b/c"))),
        (F::Join, &[t(""), t("..")], Some(T(""))),
        (F::GlobSub, &[t("@/*"), t("src/*"), t("@/lib/x")], Some(T("src/lib/x"))),
        (F::GlobSub, &[t("@/*"), t("src/*"), t("lib/x")], Some(T(""))),
        (F::GlobSub, &[t("a"), t("b"), t("a")], Some(T("b"))),
        (F::Slice, &[t("_name"), n(1), n(5)], Some(T("name"))),
        (F::Slice, &[t("_name"), n(-4), n(5)], Some(T("name"))),
        (F::Slice, &[t("_näme"), n(2), n(1)], Some(T(""))),
        (F::JsonStr, &[t("a\"b\u{e9}\u{1f600}\u{1}\n")], Some(T("\"a\\\"b\u{e9}\u{1f600}\\u0001\\n\""))),
        (F::Qname, &[t("m"), t("f")], Some(T("m#f"))),
        (F::Head, &[t("a.b.c")], Some(T("a"))),
        (F::Dir, &[t("a/b/c")], Some(T("a/b"))),
        (F::Dir, &[t("c")], Some(T(""))),
        (F::StrConcat, &[t("ab"), t("cd")], Some(T("abcd"))),
        (F::StrBetween, &[t("abcd"), t("a"), t("d")], Some(T("bc"))),
        (F::StrBetween, &[t("abcd"), t("x"), t("d")], None),
        (F::StrCmp, &[t("a"), t("b")], Some(N(-1))),
        (F::StrCmp, &[t("b"), t("b")], Some(N(0))),
        (F::ToString, &[n(-42)], Some(T("-42"))),
        (F::ZeroPad, &[n(7), n(3)], Some(T("007"))),
        (F::ZeroPad, &[n(-7), n(3)], Some(T("-07"))),
        (F::ZeroPad, &[n(1234), n(2)], Some(T("1234"))),
        (F::AsciiLower, &[t("AbÉ")], Some(T("abÉ"))),
        (F::SqlReplace, &[t("a.b.c"), t("."), t("::")], Some(T("a::b::c"))),
        (F::SqlReplace, &[t("abc"), t(""), t("x")], Some(T("abc"))),
        (F::PackageOf, &[t("p.q")], Some(T("p.q"))),
    ]);
}

/// `@shell_unquote` undoes a POSIX shell word's quoting (`a_shell_word_is_unquoted_as_a_shell_reads_it`).
#[test]
fn a_shell_word_is_unquoted_as_a_shell_reads_it() {
    check(&[
        (F::ShellUnquote, &[t("-DNAME=\"a b\"")], Some(T("-DNAME=a b"))),
        (F::ShellUnquote, &[t("'-DX=\"q\"'")], Some(T("-DX=\"q\""))),
        (F::ShellUnquote, &[t("-I\\ dir")], Some(T("-I dir"))),
        (F::ShellUnquote, &[t("\"a\\\"b\\$c\\x\"")], Some(T("a\"b$c\\x"))),
        (F::ShellUnquote, &[t("a'b'\"c\"d")], Some(T("abcd"))),
        (F::ShellUnquote, &[t("plain")], Some(T("plain"))),
    ]);
}

/// Soufflé's `to_number`: C's `strtoll`, none without digits or out of range.
#[test]
fn to_number_is_soufflés() {
    check(&[
        (F::ToNumber, &[t(" 12px")], Some(N(12))),
        (F::ToNumber, &[t("0x1F")], Some(N(31))),
        (F::ToNumber, &[t("-0x10")], Some(N(-16))),
        (F::ToNumber, &[t("0b101")], Some(N(5))),
        (F::ToNumber, &[t("-0b101")], Some(N(-5))),
        (F::ToNumber, &[t("0b")], None),
        (F::ToNumber, &[t("a")], None),
        (F::ToNumber, &[t("")], None),
        (F::ToNumber, &[t("99999999999999999999")], None),
        (F::ToNumber, &[t("+7")], Some(N(7))),
    ]);
}

/// Floats as keys that order as the floats do, and back.
#[test]
fn floats_are_keys_that_order_as_floats_do() {
    let k = |s: &'static str| match ev(F::ToFloat, &[t(s)]) {
        Some(N(v)) => v,
        other => panic!("{s}: {other:?}"),
    };
    let ks = [k("-1e9"), k("-2.5"), k("-0.0"), k("0"), k(" 1.5 "), k("3"), k("inf")];
    assert!(ks.windows(2).all(|w| w[0] <= w[1]), "{ks:?}");
    assert_eq!(k("-0.0"), k("0"), "-0.0 is 0.0");
    assert_eq!(ev(F::ToFloat, &[t("x")]), None);
    assert_eq!(ev(F::ToFloat, &[t("NaN")]), None);
    assert_eq!(ev(F::FloatAdd, &[n(k("1.5")), n(k("2.25"))]), Some(N(k("3.75"))));
    assert_eq!(ev(F::FloatDiv, &[n(k("1")), n(k("4"))]), Some(N(k("0.25"))));
    assert_eq!(ev(F::FloatDiv, &[n(k("0")), n(k("0"))]), None, "NaN has no value");
    assert_eq!(ev(F::FloatStr, &[n(k("0.25"))]), Some(T("0.25")));
    assert_eq!(ev(F::FloatStr, &[n(k("3"))]), Some(T("3")));
}

/// SHA-256's test vectors (FIPS 180-4's examples).
#[test]
fn sha256_is_fips_180_4s() {
    check(&[
        (F::Sha256, &[t("")], Some(T("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"))),
        (F::Sha256, &[t("abc")], Some(T("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"))),
        (F::Sha256, &[t("abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq")], Some(T("248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"))),
    ]);
}

/// SQLite's string functions as SQLite has them (`sqlite_functions_as_sqlite_has_them`, `substr_is_sqlites`): its
/// answers, written down once.
#[test]
fn sqlite_functions_as_sqlite_has_them() {
    let cases: &[(F, &[Arg<'static>], Option<V>)] = include!("sql_cases.rs");
    check(cases);
}

/// The inverse readings give what the forward reading gives: `via`'s value put back gives the result.
#[test]
fn an_inverse_reading_gives_the_forward_rows() {
    let pairs: &[(F, [Arg<'static>; 2])] = &[(F::Add, [n(3), n(-9)]), (F::Sub, [n(3), n(-9)]), (F::StrConcat, [t("ab"), t("cd")]), (F::StrConcat, [t(""), t("x")])];
    for (f, args) in pairs {
        let r = ev(*f, args).expect("a value");
        let ra = match &r {
            N(v) => Arg::Number(*v),
            V::T(s) => Arg::Text(alloc::boxed::Box::leak(s.clone().into_boxed_str()).as_bytes()),
        };
        for inv in inverses(*f) {
            let src = |s: Src| match s {
                Src::Result => ra,
                Src::Arg(i) => args[i as usize],
                Src::Empty => t(""),
            };
            let a: alloc::vec::Vec<Arg<'_>> = inv.via.sig().args.iter().enumerate().map(|(i, _)| src(inv.args[i])).collect();
            let got = ev(inv.via, &a).expect("the inverse has a value");
            let want = match args[inv.binds as usize] {
                Arg::Number(v) => N(v),
                Arg::Text(b) => V::T(String::from_utf8(b.to_vec()).unwrap()),
            };
            assert_eq!(got, want, "{f:?}{args:?} read by {inv:?}");
        }
    }
}

/// A name's words give back its function, arity and swap, and its function's inverse readings, each a word of its own.
#[test]
fn a_names_words_carry_its_function_and_inverses() {
    assert_eq!(names().count(), NAMES);
    for (name, arity, f, swap) in names() {
        let w = name_words(arity, f, swap);
        assert_eq!(of_word(w[0]), Some((arity, f, swap)), "{name}");
        assert!(inverses(f).len() <= INVERSES, "{name}: more inverse readings than a name has words for");
        for (x, i) in inverses(f).iter().enumerate() {
            let iw = w[1 + x];
            assert_ne!(iw, 0);
            assert_eq!((iw & 0xF, iw >> 4 & 0xF, iw >> 8 & 0xFF, iw >> 16 & 0xF), (u32::from(i.bound), u32::from(i.binds), i.via as u32, i.via.sig().args.len() as u32));
            for (a, s) in i.args.iter().enumerate() {
                assert_eq!(iw >> (20 + 4 * a) & 0xF, src_code(*s));
            }
        }
        assert!(w[1 + inverses(f).len()..].iter().all(|&v| v == 0));
    }
}

/// A call runs forwards once its arguments are bound, by an inverse once its result and the inverse's arguments are,
/// and not at all with an argument `_`.
#[test]
fn a_call_runs_by_the_pattern_its_bound_places_give() {
    assert_eq!(pattern(F::Add, 0b11, false, false), Some(Pattern::Forward));
    assert_eq!(pattern(F::Add, 0b11, false, true), Some(Pattern::Forward));
    assert_eq!(pattern(F::Add, 0b01, false, false), None, "the result unbound: no inverse");
    assert_eq!(pattern(F::Add, 0b01, false, true), Some(Pattern::Inverse(inverses(F::Add)[0])));
    assert_eq!(pattern(F::Add, 0b10, false, true), Some(Pattern::Inverse(inverses(F::Add)[1])));
    assert_eq!(pattern(F::Add, 0b00, false, true), None, "two arguments free");
    assert_eq!(pattern(F::Add, 0b01, true, true), None, "an argument `_`");
    assert_eq!(pattern(F::Mul, 0b01, false, true), None, "`@mul` has no inverse");
    assert_eq!(pattern(F::StrConcat, 0b10, false, true), Some(Pattern::Inverse(inverses(F::StrConcat)[1])));
    assert_eq!(entries(F::Add), 3);
    assert_eq!(entries(F::StrConcat), 4, "`str_between` reads three");
}
