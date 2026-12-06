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

/// The Unicode tables (`super::unicode`): Rust's own case maps and properties, read character by character from
/// `char` and `str` (the toolchain's Unicode), rendered as the table file; and `lower` and `convert` held to `str`'s.
mod unicode_tables {
    extern crate std;
    use super::super::{F, Out, call, Arg};
    use alloc::format;
    use alloc::string::String;
    use alloc::vec::Vec;

    fn chars() -> impl Iterator<Item = char> {
        (0..=0x10_FFFFu32).filter_map(char::from_u32)
    }

    /// A case map's run: its first and last characters, its delta and its stride.
    type Run = (u32, u32, i32, u32);
    /// A case map's many-character entry: the character and the up to three it maps to.
    type Multi = (u32, [u32; 3]);

    /// A case map's runs and its many-character entries: a run's characters, `stride` apart from its first, map to
    /// themselves plus `delta`, and the characters it skips map to themselves.
    fn map_of(f: impl Fn(char) -> Vec<char>) -> (Vec<Run>, Vec<Multi>) {
        let (mut runs, mut multi): (Vec<Run>, Vec<Multi>) = (Vec::new(), Vec::new());
        let identity = |x: u32| char::from_u32(x).is_none_or(|c| f(c) == [c]);
        for c in chars() {
            let m = f(c);
            let x = c as u32;
            if m.len() > 1 {
                let mut a = [0; 3];
                for (i, y) in m.iter().enumerate() {
                    a[i] = *y as u32;
                }
                multi.push((x, a));
                continue;
            }
            if m[0] == c {
                continue;
            }
            let delta = (m[0] as i64 - i64::from(x)) as i32;
            if let Some(r) = runs.last_mut()
                && r.2 == delta
            {
                let gap = x - r.1;
                let fits = if r.0 == r.1 { gap == 1 || gap == 2 } else { gap == r.3 };
                if fits && (gap == 1 || identity(x - 1)) {
                    r.3 = gap;
                    r.1 = x;
                    continue;
                }
            }
            runs.push((x, x, delta, 1));
        }
        (runs, multi)
    }

    fn ranges_of(p: impl Fn(char) -> bool) -> Vec<(u32, u32)> {
        let mut r: Vec<(u32, u32)> = Vec::new();
        for c in chars().filter(|&c| p(c)) {
            let x = c as u32;
            match r.last_mut() {
                Some(l) if l.1 + 1 == x || (l.1 + 1..x).all(|y| char::from_u32(y).is_none()) => l.1 = x,
                _ => r.push((x, x)),
            }
        }
        r
    }

    /// Whether `str::to_lowercase` makes the sigma of `s` (its second character) a medial `σ`.
    fn medial(s: &str) -> bool {
        s.to_lowercase().chars().nth(1) == Some('σ')
    }

    /// The table file: every table from the toolchain's `char` and `str`.
    fn render() -> String {
        let (lr, lm) = map_of(|c| c.to_lowercase().collect());
        let (ur, um) = map_of(|c| c.to_uppercase().collect());
        // Final_Sigma's two properties, as `str::to_lowercase` reads them: `ΣcB` keeps a medial sigma where `c` is
        // case-ignorable or cased, `Σc` where it is cased and not case-ignorable.
        let p = |c: char| medial(&format!("AΣ{c}B"));
        let q = |c: char| medial(&format!("AΣ{c}"));
        let skip = ranges_of(|c| p(c) && !q(c));
        let cased = ranges_of(q);
        let mut out = format!(
            "//! Rust's case maps and the properties its `str::to_lowercase` reads (Unicode {}.{}.{}), from the toolchain's `char`\n\
             //! and `str` character by character: generated by `functions::tests::unicode_tables::the_tables_are_stds`\n\
             //! (`RERAIL_WRITE_UNICODE=1` writes it again). Never edit it by hand. The UKL's `ukl/delta/unicode.h` is these\n\
             //! tables (`ukl_tests::the_unicode_header_is_the_twins`).\n",
            char::UNICODE_VERSION.0,
            char::UNICODE_VERSION.1,
            char::UNICODE_VERSION.2
        );
        let runs = |out: &mut String, name: &str, doc: &str, v: &[(u32, u32, i32, u32)]| {
            out.push_str(&format!("\n/// {doc}\npub const {name}: [(u32, u32, i32, u32); {}] = [\n", v.len()));
            for ch in v.chunks(6) {
                out.push_str(&format!("    {}\n", ch.iter().map(|r| format!("({:#x}, {:#x}, {}, {}),", r.0, r.1, r.2, r.3)).collect::<Vec<_>>().join(" ")));
            }
            out.push_str("];\n");
        };
        let multi = |out: &mut String, name: &str, doc: &str, v: &[(u32, [u32; 3])]| {
            out.push_str(&format!("\n/// {doc}\npub const {name}: [(u32, [u32; 3]); {}] = [\n", v.len()));
            for ch in v.chunks(4) {
                out.push_str(&format!("    {}\n", ch.iter().map(|m| format!("({:#x}, [{:#x}, {:#x}, {:#x}]),", m.0, m.1[0], m.1[1], m.1[2])).collect::<Vec<_>>().join(" ")));
            }
            out.push_str("];\n");
        };
        let ranges = |out: &mut String, name: &str, doc: &str, v: &[(u32, u32)]| {
            out.push_str(&format!("\n/// {doc}\npub const {name}: [(u32, u32); {}] = [\n", v.len()));
            for ch in v.chunks(8) {
                out.push_str(&format!("    {}\n", ch.iter().map(|r| format!("({:#x}, {:#x}),", r.0, r.1)).collect::<Vec<_>>().join(" ")));
            }
            out.push_str("];\n");
        };
        runs(&mut out, "LOWER_RUNS", "`char::to_lowercase` of the characters it maps to one other: runs `(first, last, delta, stride)`, each `stride`th\n/// character from `first` its own plus `delta`, those between their own.", &lr);
        multi(&mut out, "LOWER_MULTI", "`char::to_lowercase` of the characters it maps to two or three (0 past them), by character.", &lm);
        runs(&mut out, "UPPER_RUNS", "`char::to_uppercase`'s runs, as `LOWER_RUNS`'.", &ur);
        multi(&mut out, "UPPER_MULTI", "`char::to_uppercase` of the characters it maps to two or three, as `LOWER_MULTI`.", &um);
        ranges(&mut out, "LOWERCASE", "`char::is_lowercase`: Unicode's Lowercase, inclusive ranges (surrogates bridged).", &ranges_of(char::is_lowercase));
        ranges(&mut out, "UPPERCASE", "`char::is_uppercase`: Unicode's Uppercase.", &ranges_of(char::is_uppercase));
        ranges(&mut out, "SIGMA_SKIP", "Final_Sigma's Case_Ignorable, as `str::to_lowercase` skips it.", &skip);
        ranges(&mut out, "SIGMA_CASED", "Final_Sigma's Cased, of the characters not in `SIGMA_SKIP` (`str::to_lowercase` reads no other's).", &cased);
        out
    }

    /// The table file is the toolchain's (`render`).
    #[test]
    fn the_tables_are_stds() {
        let want = render();
        if std::env::var_os("RERAIL_WRITE_UNICODE").is_some() {
            std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/src/functions/unicode.rs"), &want).unwrap();
        }
        assert!(include_str!("unicode.rs") == want, "RERAIL_WRITE_UNICODE=1 writes it again");
    }

    /// `f` of `args`, counted and written: its text.
    fn text(f: F, args: &[Arg<'_>]) -> String {
        let mut n = Out::count();
        call(f, args, &mut n).unwrap();
        let mut buf = alloc::vec![0u8; n.len()];
        call(f, args, &mut Out::into(&mut buf)).unwrap();
        String::from_utf8(buf).unwrap()
    }

    /// `lower` is `str::to_lowercase`, and `convert`'s `upperCase` `str::to_uppercase`, of every character alone and
    /// beside a sigma, either side, and of words with sigmas among case-ignorable marks.
    #[test]
    fn lower_and_upper_are_strs() {
        for c in chars() {
            for s in [format!("{c}"), format!("AΣ{c}"), format!("{c}Σ"), format!("A{c}Σ"), format!("AΣ{c}B")] {
                assert_eq!(text(F::Lower, &[Arg::Text(s.as_bytes())]), s.to_lowercase(), "{s:?}");
            }
            let s = format!("{c}");
            assert_eq!(text(F::Convert, &[Arg::Text(s.as_bytes()), Arg::Text(b"upperCase"), Arg::Text(b"")]), s.to_uppercase(), "{s:?}");
        }
        for s in ["ΣΑΣ", "ὈΔΥΣΣΕΎΣ", "Σ", "AΣ'", "A'Σ", "A\u{300}Σ\u{300}", "ΑΣ.Β", "Σa", "İSTANBUL", "ǅungla", "Straße"] {
            assert_eq!(text(F::Lower, &[Arg::Text(s.as_bytes())]), s.to_lowercase(), "{s:?}");
        }
    }

    /// The main engine's `convert` (`strings::functions::convert`), with `String`s: the twin's is held to it.
    fn convert_ref(s: &str, to: &str, seps: &str) -> String {
        let all = seps.trim().is_empty();
        let named: Vec<&str> = seps.split(',').map(str::trim).collect();
        let on = |name: &str| all || named.contains(&name);
        let sep = |c: char| match c {
            '-' => on("dash"),
            '_' => on("underscore"),
            '.' => on("dot"),
            ' ' => on("space"),
            '/' => on("slash"),
            _ => false,
        };
        let mut words: Vec<String> = Vec::new();
        let mut word = String::new();
        let mut prev_lower = false;
        for c in s.chars() {
            if sep(c) {
                words.push(core::mem::take(&mut word));
                prev_lower = false;
                continue;
            }
            if on("caseChange") && c.is_uppercase() && prev_lower {
                words.push(core::mem::take(&mut word));
            }
            prev_lower = c.is_lowercase() || c.is_ascii_digit();
            word.push(c);
        }
        words.push(word);
        let words: Vec<String> = words.into_iter().filter(|w| !w.is_empty()).collect();
        let cap = |w: &str| {
            let mut c = w.chars();
            c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c.flat_map(char::to_lowercase)).collect())
        };
        match to {
            "lowerCase" => s.to_lowercase(),
            "upperCase" => s.to_uppercase(),
            "capitalize" => {
                let mut c = s.chars();
                c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
            }
            "camelCase" => words.iter().enumerate().map(|(i, w)| if i == 0 { w.to_lowercase() } else { cap(w) }).collect(),
            "pascalCase" => words.iter().map(|w| cap(w)).collect(),
            "snakeCase" => words.iter().map(|w| w.to_lowercase()).collect::<Vec<_>>().join("_"),
            "kebabCase" => words.iter().map(|w| w.to_lowercase()).collect::<Vec<_>>().join("-"),
            _ => String::from(s),
        }
    }

    /// `convert` is the main engine's, every case over every way of naming the separators.
    #[test]
    fn convert_is_the_main_engines() {
        let inputs = ["max-age", "maxAge", "MaxAge", "max_age.v2/x y", "HTTPServer", "already lower", "ΣΑΣ-ΟΔΟΣ", "straße_über", "a1B2c", "", "--", "__a__", "ǅungla-İz", "x.Y-z_W/v u"];
        let tos = ["lowerCase", "upperCase", "capitalize", "camelCase", "pascalCase", "snakeCase", "kebabCase", "plain", ""];
        let seps = ["", "dash", "underscore", "dot", "space", "slash", "caseChange", "dash, caseChange", "dot,slash", " , "];
        for s in inputs {
            for to in tos {
                for sp in seps {
                    let got = text(F::Convert, &[Arg::Text(s.as_bytes()), Arg::Text(to.as_bytes()), Arg::Text(sp.as_bytes())]);
                    assert_eq!(got, convert_ref(s, to, sp), "convert({s:?}, {to:?}, {sp:?})");
                }
            }
        }
    }
}

mod nfkc_tables {
    extern crate std;
    use super::super::{Arg, F, Out, call};
    use alloc::collections::BTreeMap;
    use alloc::format;
    use alloc::string::String;
    use alloc::vec::Vec;
    use unicode_normalization::UnicodeNormalization;
    use unicode_normalization::char as un;

    fn chars() -> impl Iterator<Item = char> {
        (0..=0x10_FFFFu32).filter_map(char::from_u32)
    }

    fn hangul(c: char) -> bool {
        (0xAC00..0xAC00 + 11172).contains(&(c as u32))
    }

    /// The decompositions, their characters, the classes' runs and the composites (`tables`).
    type Tables = (Vec<(u32, u32, u32)>, Vec<u32>, Vec<(u32, u32, u32)>, Vec<(u32, u32, u32)>);

    /// The tables, from the crate: each character's full compatibility decomposition (Hangul's syllables by
    /// arithmetic), the classes' runs, and every primary composite, by its two characters. A composite of `x` and `y`
    /// has as its canonical decomposition `x`'s then `y`'s: each character's split in two, each half any character
    /// with it as its decomposition.
    fn tables() -> Tables {
        let (mut decomp, mut chars_of) = (Vec::new(), Vec::new());
        let mut canon: BTreeMap<Vec<char>, Vec<char>> = BTreeMap::new();
        for c in chars() {
            let mut v = Vec::new();
            un::decompose_canonical(c, |d| v.push(d));
            canon.entry(v).or_default().push(c);
            if hangul(c) {
                continue;
            }
            let mut v = Vec::new();
            un::decompose_compatible(c, |d| v.push(d as u32));
            if v != [c as u32] {
                decomp.push((c as u32, chars_of.len() as u32, v.len() as u32));
                chars_of.extend(v);
            }
        }
        let mut class: Vec<(u32, u32, u32)> = Vec::new();
        for c in chars() {
            let (x, q) = (c as u32, u32::from(un::canonical_combining_class(c)));
            if q == 0 {
                continue;
            }
            match class.last_mut() {
                Some(r) if r.1 + 1 == x && r.2 == q => r.1 = x,
                _ => class.push((x, x, q)),
            }
        }
        let mut compose = Vec::new();
        for (d, cs) in &canon {
            for &c in cs.iter().filter(|&&c| !hangul(c)) {
                for k in 1..d.len() {
                    let (Some(xs), Some(ys)) = (canon.get(&d[..k]), canon.get(&d[k..])) else { continue };
                    for &x in xs {
                        for &y in ys {
                            if un::compose(x, y) == Some(c) {
                                compose.push((x as u32, y as u32, c as u32));
                            }
                        }
                    }
                }
            }
        }
        compose.sort_unstable();
        compose.dedup();
        (decomp, chars_of, class, compose)
    }

    /// The table file.
    fn render() -> String {
        let (decomp, chars_of, class, compose) = tables();
        let v = unicode_normalization::UNICODE_VERSION;
        let mut out = format!(
            "//! NFKC's tables (Unicode {}.{}.{}), from `unicode-normalization` (=0.1.26, the main engine's `nfkc`) character\n\
             //! by character: generated by `functions::tests::nfkc_tables::the_tables_are_the_crates` (`RERAIL_WRITE_UNICODE=1`\n\
             //! writes it again). Never edit it by hand. The UKL's `ukl/delta/unicode.h` holds these tables too\n\
             //! (`ukl_tests::the_unicode_header_is_the_twins`).\n",
            v.0, v.1, v.2
        );
        let triples = |out: &mut String, name: &str, doc: &str, v: &[(u32, u32, u32)]| {
            out.push_str(&format!("\n/// {doc}\npub const {name}: [(u32, u32, u32); {}] = [\n", v.len()));
            for ch in v.chunks(6) {
                out.push_str(&format!("    {}\n", ch.iter().map(|r| format!("({:#x}, {:#x}, {:#x}),", r.0, r.1, r.2)).collect::<Vec<_>>().join(" ")));
            }
            out.push_str("];\n");
        };
        triples(&mut out, "DECOMP", "Each character's full compatibility decomposition but Hangul's syllables', where it is not itself, by character:\n/// `(c, at, len)`, its characters `CHARS[at..at + len]`.", &decomp);
        out.push_str(&format!("\n/// `DECOMP`'s characters.\npub const CHARS: [u32; {}] = [\n", chars_of.len()));
        for ch in chars_of.chunks(12) {
            out.push_str(&format!("    {}\n", ch.iter().map(|c| format!("{c:#x},")).collect::<Vec<_>>().join(" ")));
        }
        out.push_str("];\n");
        triples(&mut out, "CLASS", "The canonical combining classes but 0: runs `(first, last, class)`.", &class);
        triples(&mut out, "COMPOSE", "The primary composites but Hangul's syllables: `(first, second, composite)`, by `(first, second)`.", &compose);
        out
    }

    /// The table file is the crate's (`render`).
    #[test]
    fn the_tables_are_the_crates() {
        let want = render();
        if std::env::var_os("RERAIL_WRITE_UNICODE").is_some() {
            std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/src/functions/nfkc.rs"), &want).unwrap();
        }
        assert!(include_str!("nfkc.rs") == want, "RERAIL_WRITE_UNICODE=1 writes it again");
    }

    /// `nfkc` of `s`, counted and written.
    fn nfkc(s: &str) -> String {
        let mut n = Out::count();
        call(F::Nfkc, &[Arg::Text(s.as_bytes())], &mut n).unwrap();
        let mut buf = alloc::vec![0u8; n.len()];
        call(F::Nfkc, &[Arg::Text(s.as_bytes())], &mut Out::into(&mut buf)).unwrap();
        String::from_utf8(buf).unwrap()
    }

    /// `nfkc` is the crate's `nfkc`: of every character alone, after a starter and before one; and of strings drawn
    /// from the characters it moves or composes (marks of every class, composites' halves, Hangul's jamo, characters
    /// with long decompositions), up to eight long.
    #[test]
    fn nfkc_is_the_crates() {
        for c in chars() {
            for s in [format!("{c}"), format!("a{c}"), format!("{c}b"), format!("e\u{301}{c}\u{323}")] {
                assert_eq!(nfkc(&s), s.nfkc().collect::<String>(), "{s:?} ({:x})", c as u32);
            }
        }
        let (_, _, class, compose) = tables();
        let mut pool: Vec<char> = class.iter().flat_map(|r| [r.0, r.1]).chain(compose.iter().flat_map(|e| [e.0, e.1, e.2])).filter_map(char::from_u32).collect();
        pool.extend(['\u{1100}', '\u{1161}', '\u{11A8}', '\u{AC00}', '\u{AC01}', '\u{FDFA}', '\u{FB01}', '\u{FF76}', '\u{FF9E}', '\u{3300}', 'a', ' ']);
        pool.sort_unstable();
        pool.dedup();
        let mut x = 0x9E37_79B9_7F4A_7C15u64;
        let mut next = |n: usize| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x % n as u64) as usize
        };
        for _ in 0..200_000 {
            let n = 1 + next(8);
            let s: String = (0..n).map(|_| pool[next(pool.len())]).collect();
            assert_eq!(nfkc(&s), s.nfkc().collect::<String>(), "{s:?} {:x?}", s.chars().map(|c| c as u32).collect::<Vec<_>>());
        }
    }
}

/// Each curve constant is what its definition makes it: d × 121666 = -121665, 2d, sqrt(-1)² = -1, the base point's
/// y × 5 = 4 and x even and on the curve (-x² + y² = 1 + dx²y²), and ℓ's bytes.
#[test]
fn ed_constants() {
    let small = |v: i64| -> Gf { core::array::from_fn(|i| if i == 0 { v } else { 0 }) };
    let eq = |a: &Gf, b: &Gf| gf_pack(a) == gf_pack(b);
    assert!(eq(&gf_mul(&ED_D, &small(121666)), &gf_sub(&GF0, &small(121665))));
    assert!(eq(&ED_D2, &gf_add(&ED_D, &ED_D)));
    assert!(eq(&gf_mul(&ED_I, &ED_I), &gf_sub(&GF0, &GF1)));
    assert!(eq(&gf_mul(&ED_BY, &small(5)), &small(4)));
    assert_eq!(gf_pack(&ED_BX)[0] & 1, 0);
    let (xx, yy) = (gf_mul(&ED_BX, &ED_BX), gf_mul(&ED_BY, &ED_BY));
    assert!(eq(&gf_sub(&yy, &xx), &gf_add(&GF1, &gf_mul(&ED_D, &gf_mul(&xx, &yy)))));
    let l: [u8; 32] = core::array::from_fn(|i| ED_L[i] as u8);
    let mut wide = [0u8; 64];
    wide[..32].copy_from_slice(&l);
    assert_eq!(sc_reduce(&wide), [0u8; 32], "ℓ mod ℓ");
}

/// The regex functions (R13 T10), each the main engine's (`strings::functions`, regex 1.13.1) over the construct
/// patterns and the corpus's, on the compile's texts: `rx`, `irx`, `count_matches`, `rx_extract` of each group and one
/// past, `rx_group` of each name and one none has, and `rx_replace`/`replace_all` with replacements reading every kind
/// of `$` reference. A pattern regex refuses: no value, but `rx`'s 0. Each text is counted, then written.
#[test]
fn the_regex_functions_are_regexs() {
    use super::rx_compile::tests::{compiled_as, construct_patterns, TEXTS};
    let mut pats = construct_patterns();
    pats.extend(super::rx::tests::corpus_patterns());
    let texts: alloc::vec::Vec<&str> = TEXTS.iter().copied().chain(["a1b22c333", "aaaa", "x"]).collect();
    let work = core::cell::Cell::new(0);
    let (mut ran, mut bad) = (0usize, alloc::vec::Vec::new());
    for pat in &pats {
        let re = regex::Regex::new(pat);
        let rei = regex::RegexBuilder::new(pat).case_insensitive(true).build();
        // regex's size limit alone: the one difference allowed (§4).
        if matches!(re, Err(regex::Error::CompiledTooBig(_))) || matches!(rei, Err(regex::Error::CompiledTooBig(_))) {
            continue;
        }
        let (p, pi) = (compiled_as(pat, 0), compiled_as(pat, super::rx_compile::C_FOLD));
        let words = |p: &Option<alloc::vec::Vec<u8>>| p.as_ref().map_or(0, |p| super::rx::scratch_words(p));
        let mut sc = vec![0x5A5A_5A5Au32; words(&p).max(words(&pi))];
        let mut run = |f: F, args: &[Arg<'_>], prog: Option<&[u8]>| -> Option<V> {
            let mut c = Out::count();
            let mut rx = Rx { prog, sc: &mut sc, work: &work };
            match call_rx(f, args, &mut rx, &mut c)? {
                Value::Number(v) => Some(N(v)),
                Value::Text => {
                    let mut buf = vec![0u8; c.len()];
                    let mut rx = Rx { prog, sc: &mut sc, work: &work };
                    assert_eq!(call_rx(f, args, &mut rx, &mut Out::into(&mut buf)), Some(Value::Text));
                    Some(V::T(String::from_utf8(buf).expect("UTF-8")))
                }
            }
        };
        let names: alloc::vec::Vec<String> = re.as_ref().map_or(alloc::vec::Vec::new(), |r| r.capture_names().flatten().map(String::from).collect());
        let groups = re.as_ref().map_or(1, |r| r.captures_len());
        let mut reps: alloc::vec::Vec<String> = ["", "X", "$0", "<$1>", "${1}x", "$$", "$", "$9", "${", "$+1", "${+1}", "$1a", "${}", "a$", "$ $"].iter().map(|s| String::from(*s)).collect();
        for n in &names {
            reps.push(alloc::format!("[${n}|${{{n}}}]"));
        }
        for &x in &texts {
            let mut check = |what: String, got: Option<V>, want: Option<V>| {
                if got != want {
                    bad.push(alloc::format!("{pat:?} over {x:?}, {what}: {got:?}, regex {want:?}"));
                }
            };
            check("rx".into(), run(F::Rx, &[t2(x), t2(pat)], p.as_deref()), Some(N(re.as_ref().map_or(0, |r| i64::from(r.is_match(x))))));
            check("irx".into(), run(F::Irx, &[t2(x), t2(pat)], pi.as_deref()), Some(N(rei.as_ref().map_or(0, |r| i64::from(r.is_match(x))))));
            check("count_matches".into(), run(F::CountMatches, &[t2(pat), t2(x)], p.as_deref()), re.as_ref().ok().map(|r| N(r.find_iter(x).count() as i64)));
            for g in 0..=groups as i64 {
                let want = re.as_ref().ok().and_then(|r| r.captures(x)?.get(g as usize).map(|m| T(m.as_str())));
                check(alloc::format!("rx_extract {g}"), run(F::RxExtract, &[t2(x), t2(pat), n(g)], p.as_deref()), want);
            }
            for name in names.iter().map(String::as_str).chain(["nope"]) {
                let want = re.as_ref().ok().and_then(|r| r.captures(x)?.name(name).map(|m| T(m.as_str())));
                check(alloc::format!("rx_group {name}"), run(F::RxGroup, &[t2(x), t2(pat), t2(name)], p.as_deref()), want);
            }
            for rep in &reps {
                let want = re.as_ref().ok().map(|r| T(&r.replace_all(x, rep.as_str())));
                check(alloc::format!("replace_all {rep:?}"), run(F::ReplaceAll, &[t2(x), t2(pat), t2(rep)], p.as_deref()), want.clone());
                check(alloc::format!("rx_replace {rep:?}"), run(F::RxReplace, &[t2(x), t2(pat), t2(rep)], p.as_deref()), want);
            }
        }
        ran += usize::from(re.is_ok());
    }
    assert!(ran > 2000, "{ran} patterns regex accepts");
    assert!(bad.is_empty(), "{} differ:\n{}", bad.len(), bad.iter().take(40).cloned().collect::<alloc::vec::Vec<_>>().join("\n"));
}

/// `match`'s meaning (a whole-text match, `^(?:re)$`, its named groups) and `match_all`'s walk (each match, its
/// ordinal, its start and end in Unicode scalars, its named groups): `rr::lower`'s `@rx_group(s, "^(?:re)$", g)` and
/// `native::match_all::occurrences`, regex 1.13.1's, over the same patterns and texts.
#[test]
fn match_and_match_all_are_the_main_engines() {
    use super::rx::{group_span, named, named_count, next_match, scalars, search, Walk};
    use super::rx_compile::tests::{compiled_as, construct_patterns, TEXTS};
    let mut pats = construct_patterns();
    pats.extend(super::rx::tests::corpus_patterns());
    let texts: alloc::vec::Vec<&str> = TEXTS.iter().copied().chain(["a1b22c333", "aaaa", "x", "é"]).collect();
    let work = core::cell::Cell::new(0);
    let mut bad = alloc::vec::Vec::new();
    for pat in &pats {
        let Ok(re) = regex::Regex::new(pat) else { continue };
        let names: alloc::vec::Vec<&str> = re.capture_names().flatten().collect();
        if let (Some(p), Ok(whole)) = (compiled_as(pat, super::rx_compile::C_WHOLE), regex::Regex::new(&alloc::format!("^(?:{pat})$"))) {
            let mut sc = vec![0x5A5A_5A5Au32; super::rx::scratch_words(&p)];
            assert_eq!(named_count(&p) as usize, names.len());
            for &x in &texts {
                let hit = search(&p, x.as_bytes(), 0, true, &mut sc, &work);
                // A search that finds nothing leaves its slots as they were: read only on a match.
                let got: alloc::vec::Vec<Option<&str>> = if hit { (0..names.len() as u32).map(|k| group_span(&p, &sc, named(&p, k).unwrap()).map(|(a, b)| &x[a..b])).collect() } else { alloc::vec::Vec::new() };
                let caps = whole.captures(x);
                let want: alloc::vec::Vec<Option<&str>> = names.iter().map(|g| caps.as_ref().and_then(|c| c.name(g)).map(|m| m.as_str())).collect();
                if hit != caps.is_some() || (hit && got != want) {
                    bad.push(alloc::format!("match {pat:?} over {x:?}: {hit} {got:?}, regex {} {want:?}", caps.is_some()));
                }
            }
        }
        let Some(p) = compiled_as(pat, 0) else { continue };
        let mut sc = vec![0x5A5A_5A5Au32; super::rx::scratch_words(&p)];
        for &x in &texts {
            let (mut w, mut got) = (Walk::NEW, alloc::vec::Vec::new());
            let (mut ordinal, mut byte, mut chars) = (0i64, 0usize, 0i64);
            while next_match(&p, x.as_bytes(), &mut w, &mut sc, &work) {
                let (a, b) = group_span(&p, &sc, 0).unwrap();
                let start = chars + i64::from(scalars(x.as_bytes(), byte, a));
                let end = start + i64::from(scalars(x.as_bytes(), a, b));
                (byte, chars) = (b, end);
                let row: Option<alloc::vec::Vec<&str>> = (0..names.len() as u32).map(|k| group_span(&p, &sc, named(&p, k).unwrap()).map(|(a, b)| &x[a..b])).collect();
                if let Some(row) = row {
                    got.push((row, [ordinal, start, end]));
                }
                ordinal += 1;
            }
            let mut want = alloc::vec::Vec::new();
            let (mut byte, mut chars) = (0, 0);
            for (ordinal, caps) in re.captures_iter(x).enumerate() {
                let m = caps.get(0).unwrap();
                let start = chars + x[byte..m.start()].chars().count();
                let end = start + m.as_str().chars().count();
                (byte, chars) = (m.end(), end);
                let row: Option<alloc::vec::Vec<&str>> = names.iter().map(|g| caps.name(g).map(|m| m.as_str())).collect();
                if let Some(row) = row {
                    want.push((row, [ordinal as i64, start as i64, end as i64]));
                }
            }
            if got != want {
                bad.push(alloc::format!("match_all {pat:?} over {x:?}: {got:?}, regex {want:?}"));
            }
        }
    }
    assert!(bad.is_empty(), "{} differ:\n{}", bad.len(), bad.iter().take(40).cloned().collect::<alloc::vec::Vec<_>>().join("\n"));
}

fn t2(s: &str) -> Arg<'_> {
    Arg::Text(s.as_bytes())
}
