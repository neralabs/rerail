//! `chains`' checks (J1): l0's chains against hand-written ones, each refusal named, and the lowering of real programs.

use super::*;
use crate::contract::push_layer;
use crate::kform::shape;
use crate::tests::Fx;
use crate::trace::Trace;
use rerail_delta_twins::chains::*;

/// The K-form of the documents `docs` (each a module, numbered from 1), read by L1, as eight traces' heads.
fn program(fx: &mut Fx, docs: &[(String, String)]) -> Result<[Option<BlockId>; crate::kform::RELATIONS.len()], String> {
    program_but(fx, docs, |_| false).map(|(heads, _)| heads)
}

/// `program`, each document whose K0 refusal `skip` names left out: the heads, and the documents left out, each with its
/// refusal.
fn program_but(fx: &mut Fx, docs: &[(String, String)], skip: impl Fn(&str) -> bool) -> Result<([Option<BlockId>; crate::kform::RELATIONS.len()], Vec<String>), String> {
    let mut rows: [Vec<Vec<i64>>; crate::kform::RELATIONS.len()] = Default::default();
    let mut left = Vec::new();
    for (k, (path, src)) in docs.iter().enumerate() {
        let d = fx.doc(src, path);
        let got = match fx.rows(&d, k as i64 + 1) {
            Ok(got) => got,
            Err(e) if skip(&e) => {
                left.push(format!("{path}: {e}"));
                continue;
            }
            Err(e) => return Err(format!("{path}: {e}")),
        };
        for (r, got) in got.into_iter().enumerate() {
            rows[r].extend(got);
        }
    }
    let mut heads = [None; crate::kform::RELATIONS.len()];
    for (k, rs) in rows.iter().enumerate() {
        if rs.is_empty() {
            continue;
        }
        let mut t = Trace::new(&shape(k))?;
        let pairs: Vec<(&[i64], i32)> = rs.iter().map(|r| (&r[..], 1)).collect();
        heads[k] = Some(push_layer(&fx.ops, &mut fx.dir, &mut t, &pairs)?);
    }
    Ok((heads, left))
}

/// `chains`' launch over `heads`, its block kept to read.
fn launch(fx: &mut Fx, heads: &[Option<BlockId>; crate::kform::RELATIONS.len()]) -> BlockId {
    let lang = crate::intern::language(&fx.ops, &mut fx.dir).unwrap();
    let ch = fx.dir.make_capped(kind::CONTROL, first_room(), 0, CHAINS_RESERVE);
    let (slots, p, empties) = launch_of(&mut fx.dir, heads, fx.atoms.0, lang, ch);
    // A refused program's launch is over, its block saying why.
    if let Err(e) = fx.ops.run(&fx.dir, &CHAINS, &slots, &p, Tiling::WHOLE) {
        assert!(e.contains("refused its data"), "{e}");
    }
    for e in empties {
        fx.dir.release(e);
    }
    ch
}

/// A chain as text: `head wave[ term t]: step; step -> head(..)`, each step its operator, its relation and its columns
/// (a variable bound `v@f.c`, at the frame column `f`'s row and column `c`, or `v@doc`; read `v`; tested against its
/// own row `=v`; a constant; `_`; the empty text `""`; a function's value bound `v@f.value`), its side in the
/// cross-file wave and the frame column it adds (`+f`). A function's step is `map`, its call's name and the function
/// it runs by (`+/sub`: `+` read backwards). A match's is `rows`, `/whole` or `/all` (and `not`), each value it binds
/// `v@f.valueJ`, its `J`-th of its row's.
fn render(fx: &Fx, ch: &[u8], x: usize) -> String {
    let w: Vec<u32> = chain_words_at(ch, chain_at(ch, x)).collect();
    let name = |s: u32| fx.atoms.name(&fx.dir, i64::from(s));
    let cross = w[5] != 0;
    let mut out = format!("{} {}", name(w[2]), ["single", "cross", "recheck"][w[5] as usize]);
    if w[4] != NONE32 {
        out += &format!(" term {}", w[4]);
    }
    out += ":";
    let mut s = CHAIN_WORDS;
    for p in 0..=w[6] as usize {
        let (op, rel, arity, wh, adds) = (w[s], w[s + 1], w[s + 2] as usize, w[s + 3], w[s + 6]);
        let cols: Vec<String> = (0..arity)
            .map(|c| {
                let e = s + STEP_WORDS + COL_WORDS * c;
                let val = i64::from(w[e + 2]) | i64::from(w[e + 3]) << 32;
                let l = w[e + 1];
                match w[e] {
                    TAG_BIND if loc_src(l) == SRC_DOC => format!("{}@doc", name(val as u32)),
                    TAG_BIND if loc_src(l) == SRC_VALUE && op == OP_ROWS => format!("{}@{}.value{}", name(val as u32), loc_fcol(l), loc_col(l)),
                    TAG_BIND if loc_src(l) == SRC_VALUE => format!("{}@{}.value", name(val as u32), loc_fcol(l)),
                    TAG_EMPTY => "\"\"".into(),
                    TAG_BIND => format!("{}@{}.{}", name(val as u32), loc_fcol(l), loc_col(l)),
                    TAG_READ => name(val as u32),
                    TAG_SAME => format!("={}", name(val as u32)),
                    TAG_SYM => format!("{:?}", name(val as u32)),
                    TAG_NUM => val.to_string(),
                    TAG_WILD => "_".into(),
                    t => format!("?{t}"),
                }
            })
            .collect();
        let opn = ["", "source", "join", "semi", "anti", "filter", "head", "given", "check", "map", "rows"];
        if p == w[6] as usize && op == OP_CHECK {
            out += " -> check";
            break;
        }
        if p == w[6] as usize {
            out += &format!(" -> {}({}){}", name(rel), cols.join(", "), if wh & COUNTED != 0 { " counted" } else { "" });
            break;
        }
        let via = if op == OP_ROWS {
            format!("{}{}", if wh & WH_ALL != 0 { "/all" } else { "/whole" }, if wh >> 16 & 1 != 0 { " not" } else { "" })
        } else if op == OP_MAP { format!("/{}", rerail_delta_twins::functions::F::of(wh & 0xFF).map_or("?", |f| f.sig().name)) } else { String::new() };
        out += &format!("{} {} {}{via}({})", if p == 0 { "" } else { ";" }, opn[op as usize], name(rel), cols.join(", "));
        if cross && op != OP_FILTER && op != OP_MAP && op != OP_ROWS {
            out += [" after", " before", " change", " signed", " kept"][(wh >> 8 & 0xFF) as usize];
        }
        if adds != NONE32 {
            out += &format!(" +{adds}");
        }
        s += STEP_WORDS + COL_WORDS * arity;
    }
    out
}

/// Every chain of a block, as text, sorted.
fn rendered(fx: &Fx, ch: BlockId) -> Vec<String> {
    let l = fx.dir.read("t", &[ch]).unwrap();
    let b = l.block(0);
    let mut all: Vec<String> = (0..answer(b).chains as usize).map(|x| render(fx, b, x)).collect();
    all.sort();
    all
}

/// l0's twenty-one rules lowered: each reader rule one single-file chain on its document's tape, `k_order` (which reads
/// `boot`, a trace) a cold chain and a term each for `boot` and `doc`. Written by hand from the rules.
#[test]
fn l0s_chains_are_the_hand_written_ones() {
    let mut fx = Fx::new();
    let heads = program(&mut fx, &[("bootstrap-l0.rerail".into(), crate::L0.into())]).unwrap();
    let ch = launch(&mut fx, &heads);
    let clause = r#"source kind(d@doc, c@0.1, "clause") +0"#;
    let body = r#"join field(d, c, "body", b@1.3) +1; join child(d, b, l@2.2, k@2.3) +2"#;
    let not_call = r#"anti kind(d, r, "functor_call"); anti kind(d, r, "binary_expression")"#;
    let eq = r#"semi kind(d, l, "comparison"); join field(d, l, "operator", o@3.3) +3; semi text(d, o, "="); join field(d, l, "right", r@4.3) +4"#;
    let mut want: Vec<String> = [
        format!(r#"k_rule single: {clause}; join field(d, c, "head", hd@1.3) +1; join field(d, hd, "relation", n@2.3) +2; join text(d, n, h@2.2) -> k_rule(d, c, h)"#),
        format!(r#"k_arg single: {clause}; join field(d, c, "head", hd@1.3) +1; join field(d, hd, "arguments", l@2.3) +2; join child(d, l, a@3.2, i@3.3) +3 -> k_arg(d, c, -1, -1, i, a)"#),
        format!(r#"k_step single: {clause}; {body}; semi kind(d, l, "atom"); join field(d, l, "relation", n@3.3) +3; join text(d, n, r@3.2) -> k_step(d, c, k, -1, "atom", r)"#),
        format!(r#"k_arg single: {clause}; {body}; semi kind(d, l, "atom"); join field(d, l, "arguments", al@3.3) +3; join child(d, al, a@4.2, i@4.3) +4 -> k_arg(d, c, k, -1, i, a)"#),
        format!(r#"k_step single: {clause}; {body}; semi kind(d, l, "negation"); join field(d, l, "operand", o@3.3) +3; join field(d, o, "relation", n@4.3) +4; join text(d, n, r@4.2) -> k_step(d, c, k, -1, "not", r)"#),
        format!(r#"k_arg single: {clause}; {body}; semi kind(d, l, "negation"); join field(d, l, "operand", o@3.3) +3; join field(d, o, "arguments", al@4.3) +4; join child(d, al, a@5.2, i@5.3) +5 -> k_arg(d, c, k, -1, i, a)"#),
        // A comparison, but one whose right side is a call: two negated views, after the node they test.
        format!(r#"k_step single: {clause}; {body}; semi kind(d, l, "comparison"); join field(d, l, "operator", o@3.3) +3; join text(d, o, op@3.2); join field(d, l, "right", r@4.3) +4; {not_call} -> k_step(d, c, k, -1, "cmp", op)"#),
        format!(r#"k_arg single: {clause}; {body}; semi kind(d, l, "comparison"); join field(d, l, "left", a@3.3) +3; join field(d, l, "right", r@4.3) +4; {not_call} -> k_arg(d, c, k, -1, 0, a)"#),
        format!(r#"k_arg single: {clause}; {body}; semi kind(d, l, "comparison"); join field(d, l, "right", a@3.3) +3; anti kind(d, a, "functor_call"); anti kind(d, a, "binary_expression") -> k_arg(d, c, k, -1, 1, a)"#),
        // A function's call (`v = @f(a, …)`): its step named by the function, its arguments, its result argument −1.
        format!(r#"k_step single: {clause}; {body}; {eq}; semi kind(d, r, "functor_call"); join field(d, r, "function", n@5.3) +5; join text(d, n, f@5.2) -> k_step(d, c, k, -1, "fn", f)"#),
        format!(r#"k_arg single: {clause}; {body}; {eq}; semi kind(d, r, "functor_call"); join field(d, r, "arguments", al@5.3) +5; join child(d, al, a@6.2, i@6.3) +6 -> k_arg(d, c, k, -1, i, a)"#),
        format!(r#"k_arg single: {clause}; {body}; {eq}; semi kind(d, r, "functor_call"); join field(d, l, "left", v@5.3) +5 -> k_arg(d, c, k, -1, -1, v)"#),
        // An operation (`v = a + b`): its step named by the operator, `a` and `b` its arguments, its result −1.
        format!(r#"k_step single: {clause}; {body}; {eq}; semi kind(d, r, "binary_expression"); join field(d, r, "operator", bo@5.3) +5; join text(d, bo, op@5.2) -> k_step(d, c, k, -1, "fn", op)"#),
        format!(r#"k_arg single: {clause}; {body}; {eq}; semi kind(d, r, "binary_expression"); join field(d, r, "left", a@5.3) +5 -> k_arg(d, c, k, -1, 0, a)"#),
        format!(r#"k_arg single: {clause}; {body}; {eq}; semi kind(d, r, "binary_expression"); join field(d, r, "right", a@5.3) +5 -> k_arg(d, c, k, -1, 1, a)"#),
        format!(r#"k_arg single: {clause}; {body}; {eq}; semi kind(d, r, "binary_expression"); join field(d, l, "left", v@5.3) +5 -> k_arg(d, c, k, -1, -1, v)"#),
        r#"k_var single: source kind(d@doc, t@0.1, "variable") +0; join text(d, t, v@0.2) -> k_var(d, t, v)"#.into(),
        r#"k_str single: source kind(d@doc, t@0.1, "string") +0; join value(d, t, s@0.2) -> k_str(d, t, s)"#.into(),
        r#"k_num single: source kind(d@doc, t@0.1, "number") +0; join value(d, t, n@0.2) -> k_num(d, t, n)"#.into(),
        r#"k_wild single: source kind(d@doc, t@0.1, "wildcard") +0 -> k_wild(d, t)"#.into(),
        // `k_order` projects `p` away: a counted head. A term's steps before its source in key order read the rows
        // kept, those after it the side of its tuple's sign.
        "k_order cross: source boot(p@0.0, k@0.1) after +0; join doc(d@1.0, p, _) after +1 -> k_order(d, k) counted".into(),
        "k_order cross term 0: source boot(p@0.0, k@0.1) change +0; join doc(d@1.0, p, _) signed +1 -> k_order(d, k) counted".into(),
        "k_order cross term 1: source doc(d@0.0, p@0.1, _) change +0; join boot(p, k@1.1) kept +1 -> k_order(d, k) counted".into(),
        "k_order recheck: given k_order(d@0.0, k@0.1) before +0; join boot(p@1.0, k) after +1; semi doc(d, p, _) after -> check".into(),
    ]
    .into_iter()
    .collect();
    want.sort();
    assert_eq!(rendered(&fx, ch), want);
    let l = fx.dir.read("t", &[ch]).unwrap();
    let b = l.block(0);
    assert_eq!(answer(b), Answer { chains: 24, longest: 10, patterns: 1, refused: 0, first: None, single: 20, unported: 0, maps: 0 });
    let boot = fx.s("boot") as u32;
    let mut ps: Vec<_> = patterns(b).collect();
    ps.sort();
    assert_eq!(ps, vec![(boot, 2, 0b01)], "boot by its path, from doc's term (the counted head has no recheck to probe it by its stratum)");
    let lists = |at: usize| rerail_delta_twins::chains::list(b, at).count();
    assert_eq!([CH_SINGLE_AT, CH_COLD_AT, CH_TERMS_AT, CH_RECHECKS_AT].map(lists), [20, 1, 2, 0], "the chains' lists: a counted head's recheck chain listed in none");
}

/// Each refusal named on its rule, the rules beside them lowered; the first by module and rule is the answer's.
#[test]
fn each_refusal_names_its_rule() {
    let mut fx = Fx::new();
    let long: Vec<String> = (0..MAX_STEPS + 1).map(|_| "e(x)".into()).collect();
    let wide: Vec<String> = (0..MAX_ARITY + 1).map(|i| format!("y{i}")).collect();
    let src = [
        "ok(x) :- e(x), !q(x).".to_string(),
        "p(x) :- e(y), !q(x).".into(),
        "p(x) :- e(x), x < y.".into(),
        "p(x) :- e(x), x != _.".into(),
        "p(x, z) :- e(x).".into(),
        "p(n) :- kind(d, n, \"atom\"), e(n).".into(),
        format!("p(x) :- {}.", long.join(", ")),
        format!("p(y0) :- w({}).", wide.join(", ")),
        "p(v) :- e(x), v = @nothing(x).".into(),
        "p(v) :- e(x), v = y + 1.".into(),
        "ok(v) :- e(x), v = x + 1.".into(),
    ]
    .join("\n");
    let heads = program(&mut fx, &[("m.rerail".into(), src)]).unwrap();
    let ch = launch(&mut fx, &heads);
    let l = fx.dir.read("t", &[ch]).unwrap();
    let b = l.block(0);
    let whys: Vec<u32> = (0..word::<u32>(b, CH_RULES_AT) as usize).map(|i| item(b, i).2).collect();
    assert_eq!(whys, vec![0, WHY_NOT_UNBOUND, WHY_CMP_UNBOUND, WHY_CMP_UNBOUND, WHY_HEAD_UNBOUND, WHY_CROSS_VIEW, WHY_TOO_LONG, WHY_TOO_WIDE, WHY_FN_UNKNOWN, WHY_FN_UNBOUND, 0], "a rule an item, in node order");
    let a = answer(b);
    assert_eq!((a.refused, a.first.map(|f| f.2)), (9, Some(WHY[WHY_NOT_UNBOUND as usize])));
    // Through the host's call: refused, the first named, and nothing kept.
    drop(l);
    let e = chains(&fx.ops, &mut fx.dir, &heads, fx.atoms.0).err().expect("refused");
    assert!(e.contains("a negation of a variable no earlier step binds") && e.contains("9 rules refused"), "{e}");
}

/// A function's call lowered (R13): a map step once its arguments are bound, binding its result a frame column of its
/// own; a test where its result is bound already or a constant; by an inverse where its result and the other
/// arguments are bound (`x = y + 1` binds `y` as `x - 1`, `@str_concat` read by `str_between`); `@like` with its
/// arguments in SQL's order; never before its arguments are bound.
#[test]
fn calls_lower_to_map_steps() {
    let mut fx = Fx::new();
    let src = [
        "h(x, v) :- e(x), v = x + 1.",
        "t(x) :- e(x), 3 = x * 2.",
        "i(y) :- e(x), x = y + 1, f(y).",
        "s(a) :- g(t, b), t = @str_concat(a, b).",
        "l(x) :- g(x, p), _ = @like(p, x).",
    ]
    .join("\n");
    let heads = program(&mut fx, &[("m.rerail".into(), src)]).unwrap();
    let ch = launch(&mut fx, &heads);
    let want = [
        r#"h cross term 0: source e(x@0.0) change +0; map +/rr_add(x, 1, v@1.value) +1 -> h(x, v)"#,
        r#"h cross: source e(x@0.0) after +0; map +/rr_add(x, 1, v@1.value) +1 -> h(x, v)"#,
        r#"h recheck: given h(x@0.0, v@0.1) before +0; semi e(x) after; map +/rr_add(x, 1, v) -> check"#,
        r#"i cross term 0: source e(x@0.0) change +0; map +/rr_sub(x, 1, y@1.value) +1; semi f(y) signed -> i(y) counted"#,
        r#"i cross term 2: source f(y@0.0) change +0; map +/rr_add(y, 1, x@1.value) +1; semi e(x) kept -> i(y) counted"#,
        r#"i cross: source e(x@0.0) after +0; map +/rr_sub(x, 1, y@1.value) +1; semi f(y) after -> i(y) counted"#,
        r#"i recheck: given i(y@0.0) before +0; map +/rr_add(y, 1, x@1.value) +1; semi e(x) after; semi f(y) after -> check"#,
        r#"l cross term 0: source g(x@0.0, p@0.1) change +0; map like/sql_like(x, p, _) -> l(x) counted"#,
        r#"l cross: source g(x@0.0, p@0.1) after +0; map like/sql_like(x, p, _) -> l(x) counted"#,
        r#"l recheck: given l(x@0.0) before +0; join g(x, p@1.1) after +1; map like/sql_like(x, p, _) -> check"#,
        r#"s cross term 0: source g(t@0.0, b@0.1) change +0; map str_concat/str_between(t, "", b, a@1.value) +1 -> s(a) counted"#,
        r#"s cross: source g(t@0.0, b@0.1) after +0; map str_concat/str_between(t, "", b, a@1.value) +1 -> s(a) counted"#,
        r#"s recheck: given s(a@0.0) before +0; join g(t@1.0, b@1.1) after +1; map str_concat/str_concat(a, b, t) -> check"#,
        r#"t cross term 0: source e(x@0.0) change +0; map */rr_mul(x, 2, 3) -> t(x)"#,
        r#"t cross: source e(x@0.0) after +0; map */rr_mul(x, 2, 3) -> t(x)"#,
        r#"t recheck: given t(x@0.0) before +0; semi e(x) after; map */rr_mul(x, 2, 3) -> check"#,
    ];
    assert_eq!(rendered(&fx, ch), want);
    let l = fx.dir.read("t", &[ch]).unwrap();
    assert_eq!(answer(l.block(0)).refused, 0);
}

/// A match lowered (R13 T10, the page §7 A): a `rows` step once its pattern and text are bound, `/whole` for `match`
/// and `/all` for `match_all`; binding each of its groups (and `match_all`'s ordinal, start and end) a value of its row,
/// a frame column of its own; a test where it binds nothing, or negated; never before its pattern and text are bound.
#[test]
fn matches_lower_to_rows_steps() {
    let mut fx = Fx::new();
    let src = [
        r#"m(s, a) :- t(s), match("(?P<a>[a-z]+)=", s)."#,
        r#"n(s) :- t(s), !match("x+", s)."#,
        r#"o(s, k, w) :- t(s), match_all("[a-z]+", s, k, _, _), u(k, w)."#,
        r#"q(s, a, b) :- t(s), match_all("(?P<a>.)(?P<b>.)", s)."#,
        r#"r(s) :- t(s), u(_, a), match("(?P<a>[a-z]+)", s)."#,
        r#"v(s, p) :- t(s), w(p), match(p, s)."#,
    ]
    .join("\n");
    let heads = program(&mut fx, &[("m.rerail".into(), src)]).unwrap();
    let ch = launch(&mut fx, &heads);
    let got = rendered(&fx, ch);
    let want = [
        r#"m cross term 0: source t(s@0.0) change +0; rows match/whole("(?P<a>[a-z]+)=", s, a@1.value0) +1 -> m(s, a)"#,
        r#"m cross: source t(s@0.0) after +0; rows match/whole("(?P<a>[a-z]+)=", s, a@1.value0) +1 -> m(s, a)"#,
        r#"m recheck: given m(s@0.0, a@0.1) before +0; semi t(s) after; rows match/whole("(?P<a>[a-z]+)=", s, a) -> check"#,
        r#"n cross term 0: source t(s@0.0) change +0; rows match/whole not("x+", s) -> n(s)"#,
        r#"n cross: source t(s@0.0) after +0; rows match/whole not("x+", s) -> n(s)"#,
        r#"n recheck: given n(s@0.0) before +0; semi t(s) after; rows match/whole not("x+", s) -> check"#,
        r#"o cross term 0: source t(s@0.0) change +0; rows match_all/all("[a-z]+", s, k@1.value0, _, _) +1; join u(k, w@2.1) signed +2 -> o(s, k, w)"#,
        r#"o cross term 2: source u(k@0.0, w@0.1) change +0; join t(s@1.0) kept +1; rows match_all/all("[a-z]+", s, k, _, _) -> o(s, k, w)"#,
        r#"o cross: source t(s@0.0) after +0; rows match_all/all("[a-z]+", s, k@1.value0, _, _) +1; join u(k, w@2.1) after +2 -> o(s, k, w)"#,
        r#"o recheck: given o(s@0.0, k@0.1, w@0.2) before +0; semi t(s) after; rows match_all/all("[a-z]+", s, k, _, _); semi u(k, w) after -> check"#,
        r#"q cross term 0: source t(s@0.0) change +0; rows match_all/all("(?P<a>.)(?P<b>.)", s, _, _, _, a@1.value0, b@1.value1) +1 -> q(s, a, b) counted"#,
        r#"q cross: source t(s@0.0) after +0; rows match_all/all("(?P<a>.)(?P<b>.)", s, _, _, _, a@1.value0, b@1.value1) +1 -> q(s, a, b) counted"#,
        r#"q recheck: given q(s@0.0, a@0.1, b@0.2) before +0; semi t(s) after; rows match_all/all("(?P<a>.)(?P<b>.)", s, _, _, _, a, b) -> check"#,
        r#"r cross term 0: source t(s@0.0) change +0; join u(_, a@1.1) signed +1; rows match/whole("(?P<a>[a-z]+)", s, a) -> r(s) counted"#,
        r#"r cross term 1: source u(_, a@0.1) change +0; join t(s@1.0) kept +1; rows match/whole("(?P<a>[a-z]+)", s, a) -> r(s) counted"#,
        r#"r cross: source t(s@0.0) after +0; join u(_, a@1.1) after +1; rows match/whole("(?P<a>[a-z]+)", s, a) -> r(s) counted"#,
        r#"r recheck: given r(s@0.0) before +0; semi t(s) after; join u(_, a@1.1) after +1; rows match/whole("(?P<a>[a-z]+)", s, a) -> check"#,
        r#"v cross term 0: source t(s@0.0) change +0; join w(p@1.0) signed +1; rows match/whole(p, s) -> v(s, p)"#,
        r#"v cross term 1: source w(p@0.0) change +0; join t(s@1.0) kept +1; rows match/whole(p, s) -> v(s, p)"#,
        r#"v cross: source t(s@0.0) after +0; join w(p@1.0) after +1; rows match/whole(p, s) -> v(s, p)"#,
        r#"v recheck: given v(s@0.0, p@0.1) before +0; semi t(s) after; semi w(p) after; rows match/whole(p, s) -> check"#,
    ];
    assert_eq!(got, want);
    let l = fx.dir.read("t", &[ch]).unwrap();
    assert_eq!(answer(l.block(0)).refused, 0);
}

/// Real programs: the data layer's lint programs, lowered to Datalog by the engine that runs them today, that are K0
/// once their declarations are left out (18 files, 1328 statements; up to 57 steps and 32 variables a rule). Each rule
/// either lowers or is refused for a reason that is its own: they read the engine's views of global node ids
/// (`node(d, n, ..)` beside relations of nodes), which a cross-file rule may not, and nothing else refuses them. K0
/// would refuse a document whole for a `match` over a node, a read of the tape (R15's, the R13 page §7); since 0724
/// step 2 and 0729 the programs match over texts only (matches typed of their own), so none is.
#[test]
fn real_programs_lower_or_name_their_refusals() {
    let mut fx = Fx::new();
    let docs = real_programs();
    assert_eq!(docs.len(), 18);
    let r15 = rerail_delta_twins::k0::WHY.iter().find(|w| w.contains("R15")).expect("K0's R15 refusal");
    let (heads, left) = program_but(&mut fx, &docs, |e| e.ends_with(r15)).unwrap();
    let names: Vec<&str> = left.iter().map(|l| l.split(':').next().unwrap()).collect();
    assert!(names.is_empty(), "{left:?}");
    let ch = launch(&mut fx, &heads);
    let l = fx.dir.read("t", &[ch]).unwrap();
    let b = l.block(0);
    let rules = word::<u32>(b, CH_RULES_AT) as usize;
    let mut by_why = [0usize; WHY.len()];
    for i in 0..rules {
        by_why[item(b, i).2 as usize] += 1;
    }
    let a = answer(b);
    eprintln!("real programs: {rules} rules, {} chains, longest {}, {} patterns; refused by reason {by_why:?}", a.chains, a.longest, a.patterns);
    assert_eq!(by_why[0] + by_why[WHY_CROSS_VIEW as usize], rules, "lowered, or refused for stepping on node views across files: {by_why:?}");
    assert!(by_why[0] > 0 && a.longest as usize <= MAX_STEPS);
    // Every lowered chain's steps bind before they read: each read column's frame column was added before it.
    for x in 0..a.chains as usize {
        let w: Vec<u32> = chain_words_at(b, chain_at(b, x)).collect();
        let (mut s, mut width) = (CHAIN_WORDS, 0u32);
        for _ in 0..=w[6] {
            let arity = w[s + 2] as usize;
            for c in 0..arity {
                let e = s + STEP_WORDS + COL_WORDS * c;
                let f = loc_fcol(w[e + 1]);
                if matches!(w[e], TAG_READ | TAG_SAME) && f != FCOL_NONE {
                    assert!(f < width || (w[e] == TAG_SAME && f == width), "chain {x}: a read through frame column {f} of {width}");
                }
            }
            if w[s + 6] != NONE32 {
                assert_eq!(w[s + 6], width);
                width += 1;
            }
            s += STEP_WORDS + COL_WORDS * arity;
        }
        assert_eq!(width, w[7]);
    }
}

/// The data layer's lint programs whose statements are all K0 once their declarations (`.`-lines and `#`-lines) are
/// left out: no aggregate, disjunction, functor (`@concat`) or arithmetic.
pub(crate) fn real_programs() -> Vec<(String, String)> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../packs/data-layer/upstream/lint/publish/authored/packs/data-layer/candidates/datalog");
    [
        "authored/data-layer-async-executor",
        "authored/data-layer-dynamic-module-loading",
        "authored/data-layer-executor-publication-repairs",
        "authored/data-layer-rust-sql-grammar-boundary",
        "data-layer-async-executor",
        "data-layer-classvar-check",
        "data-layer-conn-or-txn-union",
        "data-layer-dynamic-module-loading",
        "data-layer-forwardref",
        "data-layer-grammar-callable-constructors",
        "data-layer-grammar-mutation-invalidation",
        "data-layer-no-api-root-imports",
        "data-layer-raw-execute-regression",
        "data-layer-render-fstrings",
        "data-layer-revision-ancestry-invariants",
        "data-layer-rust-sql-grammar-boundary",
        "data-layer-schema-architecture",
        "data-layer-serverplan-bypass",
    ]
    .iter()
    .map(|f| {
        let text = std::fs::read_to_string(format!("{dir}/{f}.rerail")).unwrap_or_else(|e| panic!("{f}: {e}"));
        let kept: String = text.lines().filter(|l| !l.trim_start().starts_with(['.', '#'])).map(|l| format!("{l}\n")).collect();
        (format!("{}.rerail", f.replace('/', "-")), kept)
    })
    .collect()
}

/// An order drawn for a chain moves its joins and nothing else (the *Priced Chain Orders* page, P1): a term's source
/// stays first and each step reads the side its place in key order gives, whatever the order. Over a body whose term
/// order differs from its key order, some drawn order moves a join.
#[test]
fn a_drawn_order_moves_joins_and_keeps_each_steps_side() {
    let src = "r(x, w) :- e(x, y), h(x, y, w), f(x, w).\n";
    let keyed = {
        let mut fx = Fx::new();
        let heads = program(&mut fx, &[("drawn.rerail".into(), src.into())]).unwrap();
        let ch = launch(&mut fx, &heads);
        rendered(&fx, ch)
    };
    let side = |chain: &str, rel: &str| chain.split(';').find(|s| s.contains(&format!(" {rel}("))).map(|s| [" after", " change", " signed", " kept"].into_iter().find(|w| s.contains(w)).unwrap_or("").to_string());
    let mut moved = 0;
    for seed in 1..=12u64 {
        let drawn = crate::chains::with_drawn_orders(seed, || {
            let mut fx = Fx::new();
            let heads = program(&mut fx, &[("drawn.rerail".into(), src.into())]).unwrap();
            // Through `chains`, whose `plan_order` draws each line's order.
            let ch = crate::chains::chains(&fx.ops, &mut fx.dir, &heads, fx.atoms.0).unwrap().block;
            rendered(&fx, ch)
        });
        moved += usize::from(drawn != keyed);
        for (a, b) in keyed.iter().zip(&drawn) {
            let head = |c: &str| c.split(':').next().unwrap().to_string();
            assert_eq!(head(a), head(b), "seed {seed}: the same chains");
            for rel in ["e", "h", "f"] {
                assert_eq!(side(a, rel), side(b, rel), "seed {seed}: {rel}'s side in {a} against {b}");
            }
            if a.contains(" term ") {
                assert_eq!(a.split(':').nth(1).unwrap().split(';').next().unwrap().split('(').next(), b.split(':').nth(1).unwrap().split(';').next().unwrap().split('(').next(), "seed {seed}: a term's source first");
            }
        }
    }
    assert!(moved > 0, "no drawn order moved a join");
}
