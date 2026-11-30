//! The lexer of strata (`rerail_python_aot::strata`, decisions 0698 and 0732), written by the Bitlex compiler from the
//! grammar: each stratum against what it is made of, on the chunked tests' cases and the corpus.

use crate::chunked_tests::{corpus, files};
use rerail_python_aot::{padded, strata};

/// Where stratum 1 of each text is not its bytes' classes and escapes.
fn classes_differ(texts: &[String]) -> Vec<String> {
    texts.iter().enumerate().filter_map(|(i, t)| strata::classes_differ(&padded(t.as_bytes()), t.len()).map(|w| format!("text {i}: {w}"))).collect()
}

#[test]
fn stratum_1_is_the_classes() {
    let bad = classes_differ(&files());
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
#[ignore = "the corpus: RERAIL_PYTHON_CORPUS"]
fn corpus_stratum_1_is_the_classes() {
    let bad = classes_differ(&corpus());
    assert!(bad.is_empty(), "{}", bad[..bad.len().min(20)].join("\n"));
}

/// Where stratum 2 of a text (its regions' masks) is not the reference evaluator's (`bitlex::eval`): the first mask
/// and byte that differ. None where the evaluator refuses the text.
fn regions_differ(stmts: &[::bitlex::syntax::Stmt], text: &str) -> Option<String> {
    let tables = std::collections::HashMap::new();
    let ev = ::bitlex::eval::Ev::run(stmts, text.as_bytes(), &tables).ok()?;
    let buf = padded(text.as_bytes());
    let b = strata::classes(&buf, text.len());
    let (ra, (rb, by_b)) = (strata::regions(text.len(), &b), strata::regions_b(text.len(), &b));
    B_BLOCKS.fetch_add(by_b, std::sync::atomic::Ordering::Relaxed);
    ALL_BLOCKS.fetch_add(strata::text(&b).len(), std::sync::atomic::Ordering::Relaxed);
    for (variant, r) in [("A", &ra), ("B", &rb)] {
        if let Some(w) = masks_differ(&ev, text, r) {
            return Some(format!("variant {variant}: {w}"));
        }
    }
    None
}

/// The blocks variant B read, of all.
static B_BLOCKS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static ALL_BLOCKS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The first of stratum 2's masks `r` that is not the evaluator's `ev`, and its byte.
fn masks_differ(ev: &::bitlex::eval::Output, text: &str, r: &[strata::R]) -> Option<String> {
    let mut names: Vec<String> = strata::KIND_NAMES.iter().flat_map(|k| [format!("o_{k}"), format!("f_{k}")]).collect();
    names.extend(["hidden", "i_deep", "i_d0", "i_d1"].map(String::from));
    for name in &names {
        let Some(want) = ev.vars.get(name).and_then(|v| match v {
            ::bitlex::eval::Val::M(m) => Some(m),
            _ => None,
        }) else {
            return Some(format!("the evaluator has no `{name}`"));
        };
        let have = strata::region_mask(r, name).unwrap_or_else(|| panic!("stratum 2 has no `{name}`"));
        for (q, (&h, &w)) in have.iter().zip(&want.w).enumerate() {
            if h != w {
                let i = 64 * q + (h ^ w).trailing_zeros() as usize;
                return Some(format!("`{name}` at byte {i} ({:?}): stratum 2 {}, the evaluator {}", String::from_utf8_lossy(&text.as_bytes()[i.saturating_sub(10)..(i + 10).min(text.len())]), h >> (i % 64) & 1, w >> (i % 64) & 1));
            }
        }
    }
    None
}

/// Where stratum 2 of each text the evaluator reads is not its regions; the texts it reads are most of them.
fn all_regions_differ(texts: &[String]) -> Vec<String> {
    let stmts = ::bitlex::syntax::parse(crate::GRAMMAR).expect("the grammar");
    let tables = std::collections::HashMap::new();
    let read = texts.iter().filter(|t| ::bitlex::eval::Ev::run(&stmts, t.as_bytes(), &tables).is_ok()).count();
    eprintln!("the evaluator reads {read} of {} texts", texts.len());
    assert!(2 * read > texts.len(), "the evaluator reads {read} of {} texts", texts.len());
    let bad = texts.iter().enumerate().filter_map(|(i, t)| regions_differ(&stmts, t).map(|w| format!("text {i}: {w}"))).collect();
    eprintln!("variant B read {} of {} blocks", B_BLOCKS.load(std::sync::atomic::Ordering::Relaxed), ALL_BLOCKS.load(std::sync::atomic::Ordering::Relaxed));
    bad
}

#[test]
fn stratum_2_is_the_evaluators_regions() {
    let bad = all_regions_differ(&files());
    assert!(bad.is_empty(), "{}", bad[..bad.len().min(20)].join("\n"));
}

#[test]
#[ignore = "the corpus: RERAIL_PYTHON_CORPUS"]
fn corpus_stratum_2_is_the_evaluators_regions() {
    let bad = all_regions_differ(&corpus());
    assert!(bad.is_empty(), "{} files differ:\n{}", bad.len(), bad[..bad.len().min(20)].join("\n"));
}

/// Where stratum 3 of a text (each count's `.eq(0)`, and whether one passes its bound) is not the reference
/// evaluator's. Past a count's bound the file is refused: its zeros are not compared.
fn counts_differ(stmts: &[::bitlex::syntax::Stmt], text: &str) -> Option<String> {
    let tables = std::collections::HashMap::new();
    let ev = ::bitlex::eval::Ev::run(stmts, text.as_bytes(), &tables).ok()?;
    let buf = padded(text.as_bytes());
    let b = strata::classes(&buf, text.len());
    let r = strata::regions(text.len(), &b);
    let (c, over) = strata::counts(text.len(), &b, &r);
    let Some(::bitlex::eval::Val::C(depth)) = ev.vars.get("depth") else { return Some("the evaluator has no `depth`".into()) };
    let want_over = depth.iter().any(|&d| d > 31);
    if over != want_over {
        return Some(format!("past the bound: stratum 3 {over}, the evaluator {want_over}"));
    }
    if over {
        return None;
    }
    for (i, &d) in depth.iter().enumerate() {
        if (strata::text(&c)[i / 64].depth0 >> (i % 64) & 1 == 1) != (d == 0) {
            return Some(format!("`depth.eq(0)` at byte {i} ({:?}): the evaluator's depth {d}", String::from_utf8_lossy(&text.as_bytes()[i.saturating_sub(10)..(i + 10).min(text.len())])));
        }
    }
    None
}

fn all_counts_differ(texts: &[String]) -> Vec<String> {
    let stmts = ::bitlex::syntax::parse(crate::GRAMMAR).expect("the grammar");
    texts.iter().enumerate().filter_map(|(i, t)| counts_differ(&stmts, t).map(|w| format!("text {i}: {w}"))).collect()
}

#[test]
fn stratum_3_is_the_evaluators_counts() {
    let mut texts = files();
    // Past the bound, a close with none open, and a block of brackets alone.
    texts.push(format!("x = {}{}\n", "(".repeat(32), ")".repeat(32)));
    texts.push(format!("x = {}{}\n", "(".repeat(31), ")".repeat(31)));
    texts.push(")) x = (1)\n] y = [2]\n".to_owned());
    texts.push(format!("{}\n", "([{}])".repeat(40)));
    let bad = all_counts_differ(&texts);
    assert!(bad.is_empty(), "{}", bad[..bad.len().min(20)].join("\n"));
}

#[test]
#[ignore = "the corpus: RERAIL_PYTHON_CORPUS"]
fn corpus_stratum_3_is_the_evaluators_counts() {
    let bad = all_counts_differ(&corpus());
    assert!(bad.is_empty(), "{} files differ:\n{}", bad.len(), bad[..bad.len().min(20)].join("\n"));
}

/// Where a text's strata from carries are not the serial strata's: stratum 1 from each block's carries read from the
/// bytes below it (`s1_at`), variant B over each range of blocks from the serial carries into its first, and each
/// count's runs composed over each range applied to the serial count before it.
fn carries_differ(text: &str) -> Option<String> {
    let (buf, n) = (padded(text.as_bytes()), text.len());
    let b = strata::classes(&buf, n);
    let nb = strata::text(&b).len();
    // Stratum 1's carries, at every block.
    let mut c = strata::S1::default();
    for q in 0..nb {
        if strata::s1_at(&buf, q) != c {
            return Some(format!("s1_at({q})"));
        }
        let mut one = [strata::B::default()];
        strata::classes_into(&buf, n, q, &mut c, &mut one);
    }
    // The counts' runs: each prefix of blocks composed, applied from 0, is the count after it.
    let r = strata::regions(n, &b);
    let (cs, over) = strata::counts(n, &b, &r);
    let runs = strata::runs(n, &b, &r);
    if over {
        return None;
    }
    RUN_TEXTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut acc = strata::Run::NONE;
    for (q, (run, c)) in runs.iter().zip(strata::text(&cs)).enumerate() {
        acc = acc.then(run[0]);
        let (after, _) = acc.apply(0);
        let last = (64 * q + 63).min(n - 1);
        let zero = c.depth0 >> (last % 64) & 1 == 1;
        if (after == 0) != zero {
            return Some(format!("the count's runs after block {q}: {after}, the serial count's zero {zero}"));
        }
    }
    // Variant B: where it reads the whole text in one range, it is variant A; split in two at each block, the second
    // range from the carries out of the first, it is the one range.
    let mut k = strata::RB::default();
    let mut whole = vec![strata::R::default(); nb];
    if !strata::regions_b_in(n, &b, 0, nb, &mut k, &mut whole) {
        return None;
    }
    SPLIT_TEXTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let same = |x: &[strata::R], y: &[strata::R]| x.iter().zip(y).all(|(p, q)| p.o == q.o && p.f == q.f && p.hidden == q.hidden && p.deep == q.deep);
    if k == strata::RB::default() && !same(&whole, strata::text(&r)) {
        return Some("variant B in one range is not variant A".into());
    }
    for s in 1..nb {
        let mut k = strata::RB::default();
        let mut two = vec![strata::R::default(); nb];
        let (lo, hi) = two.split_at_mut(s);
        if !strata::regions_b_in(n, &b, 0, s, &mut k, lo) || !strata::regions_b_in(n, &b, s, nb, &mut k, hi) || !same(&two, &whole) {
            return Some(format!("variant B split at block {s}"));
        }
    }
    None
}

/// The texts whose counts' runs, and whose variant B in ranges, were checked.
static RUN_TEXTS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static SPLIT_TEXTS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[test]
fn the_strata_run_from_their_carries() {
    let mut texts = files();
    texts.push(format!("x = {}{}\n", "(".repeat(31), ")".repeat(31)));
    texts.push(")) x = (1)\n] y = [2]\n".to_owned());
    texts.push(format!("a = '{}\\\\\\\\\\\\\\'b'\n", "\\\\".repeat(40)));
    // Texts B reads whole, of several blocks: plain strings, a triple over lines, a comment with a quote, an empty
    // f-string, cut at every offset.
    for at in 0..140 {
        let pad = " ".repeat(at);
        texts.push(format!("a = 'x{pad}' + \"y\" # c '{pad}\nb = \"\"\"t{pad}\n'''\"\"\" + f'{pad}'\n"));
    }
    let bad: Vec<String> = texts.iter().enumerate().filter_map(|(i, t)| carries_differ(t).map(|w| format!("text {i}: {w}"))).collect();
    let (runs, splits) = (RUN_TEXTS.load(std::sync::atomic::Ordering::Relaxed), SPLIT_TEXTS.load(std::sync::atomic::Ordering::Relaxed));
    eprintln!("{} texts: the counts' runs of {runs}, variant B in ranges of {splits}", texts.len());
    assert!(2 * runs > texts.len() && splits >= 140, "too few texts checked: runs {runs}, B in ranges {splits}");
    assert!(bad.is_empty(), "{}", bad[..bad.len().min(20)].join("\n"));
}

/// Where the strata's tokens (stratum 5, before a keyword names them) are not the reference evaluator's: the first
/// that differs. None where the evaluator refuses the text, or a count passes its bound.
fn tokens_differ(stmts: &[::bitlex::syntax::Stmt], keyworded: &[String], text: &str) -> Option<String> {
    let tables = std::collections::HashMap::new();
    let ev = ::bitlex::eval::Ev::run(stmts, text.as_bytes(), &tables).ok()?;
    let (buf, n) = (padded(text.as_bytes()), text.len());
    let b = strata::classes(&buf, n);
    let r = strata::regions(n, &b);
    let (c, over) = strata::counts(n, &b, &r);
    if over {
        return None;
    }
    let f = strata::carried(n, &b, &r, &c);
    let (got, _) = strata::tokens(n, &b, &r, &c, &f);
    let want: Vec<&::bitlex::eval::Token> = ev.tokens.iter().filter(|t| !t.mark).collect();
    TOKENS_SEEN.fetch_add(want.len(), std::sync::atomic::Ordering::Relaxed);
    for (j, w) in want.iter().enumerate() {
        let Some(&strata::Tok { kind, start: s, end: e, .. }) = got.get(j) else { return Some(format!("token {j} ({} at {}): none", w.kind, w.start)) };
        if (s, e) != (w.start, w.end) || (kind != w.kind && !keyworded.iter().any(|k| k == kind)) {
            let at = &text.as_bytes()[w.start.min(s)..w.end.max(e).min(n)];
            return Some(format!("token {j}: {kind} {s}..{e}, the evaluator's {} {}..{} ({:?})", w.kind, w.start, w.end, String::from_utf8_lossy(at)));
        }
    }
    (got.len() != want.len()).then(|| format!("{} tokens, the evaluator's {}", got.len(), want.len()))
}

/// The texts whose tokens were compared, and their tokens.
static TOKENS_SEEN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static TOKEN_TEXTS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn tokens_bad(texts: &[String]) -> Vec<String> {
    let stmts = ::bitlex::syntax::parse(crate::GRAMMAR).expect("the grammar");
    let keyworded: Vec<String> = stmts.iter().filter_map(|s| if let ::bitlex::syntax::Stmt::Keywords { kind, .. } = s { Some(kind.clone()) } else { None }).collect();
    texts
        .iter()
        .enumerate()
        .filter_map(|(i, t)| {
            let tables = std::collections::HashMap::new();
            if ::bitlex::eval::Ev::run(&stmts, t.as_bytes(), &tables).is_ok() {
                TOKEN_TEXTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            tokens_differ(&stmts, &keyworded, t).map(|w| format!("text {i}: {w}"))
        })
        .collect()
}

#[test]
fn stratum_5_is_the_evaluators_tokens() {
    let texts = files();
    let bad = tokens_bad(&texts);
    let read = TOKEN_TEXTS.load(std::sync::atomic::Ordering::Relaxed);
    eprintln!("{} tokens compared on {read} of {} texts; {} differ", TOKENS_SEEN.load(std::sync::atomic::Ordering::Relaxed), texts.len(), bad.len());
    assert!(2 * read > texts.len(), "the evaluator read too few texts: {read}");
    assert!(bad.is_empty(), "{}", bad[..bad.len().min(20)].join("\n"));
}

#[test]
#[ignore = "the corpus: RERAIL_PYTHON_CORPUS"]
fn corpus_stratum_5_is_the_evaluators_tokens() {
    let texts = corpus();
    let bad = tokens_bad(&texts);
    eprintln!("{} tokens compared on {} of {} texts; {} differ", TOKENS_SEEN.load(std::sync::atomic::Ordering::Relaxed), TOKEN_TEXTS.load(std::sync::atomic::Ordering::Relaxed), texts.len(), bad.len());
    assert!(bad.is_empty(), "{}", bad[..bad.len().min(20)].join("\n"));
}

/// Where the strata's records are not tier 1's token loop's (`rerail_python_aot::lex`): whether it refuses the text,
/// and where it does not, each record's bytes and code (its kind, its word, its marks), and each extra's.
fn records_differ(text: &str) -> Option<String> {
    let (buf, n) = (padded(text.as_bytes()), text.len());
    let want = rerail_python_aot::lex(&buf, n);
    let b = strata::classes(&buf, n);
    let r = strata::regions(n, &b);
    let (c, over) = strata::counts(n, &b, &r);
    let f = strata::carried(n, &b, &r, &c);
    let (ts, both) = strata::tokens(n, &b, &r, &c, &f);
    let got = strata::records(&buf, &strata::M::new(n, &b, &r, &c, &f, &[]), &ts, over || both);
    if got.refused != want.refused {
        return Some(format!("refused {}, the loop {}", got.refused, want.refused));
    }
    if want.refused {
        return None;
    }
    RECORD_TEXTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    for (what, g, w) in [("record", &got.recs, &want.recs), ("extra", &got.extras, &want.extras)] {
        for (j, x) in w.iter().enumerate() {
            let at = |r: &rerail_python_aot::Rec| format!("{}..={} {:#x} ({:?})", r.start, r.last, r.code, String::from_utf8_lossy(&text.as_bytes()[r.start as usize..=(r.last as usize).min(n - 1)]));
            let Some(y) = g.get(j) else { return Some(format!("{what} {j}: none, the loop's {}", at(x))) };
            if (y.start, y.last, y.code) != (x.start, x.last, x.code) {
                return Some(format!("{what} {j}: {}, the loop's {}", at(y), at(x)));
            }
        }
        if g.len() != w.len() {
            return Some(format!("{} {what}s, the loop's {}", g.len(), w.len()));
        }
    }
    if (&got.levels, &got.xlevels) != (&want.levels, &want.xlevels) {
        return Some("the levels".to_owned());
    }
    None
}

/// The texts whose records were compared.
static RECORD_TEXTS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[test]
fn stratum_5_is_the_loops_records() {
    let texts = files();
    let bad: Vec<String> = texts.iter().enumerate().filter_map(|(i, t)| records_differ(t).map(|w| format!("text {i}: {w}"))).collect();
    let read = RECORD_TEXTS.load(std::sync::atomic::Ordering::Relaxed);
    eprintln!("records compared on {read} of {} texts; {} differ", texts.len(), bad.len());
    assert!(2 * read > texts.len(), "the loop read too few texts: {read}");
    assert!(bad.is_empty(), "{}", bad[..bad.len().min(20)].join("\n"));
}

#[test]
#[ignore = "the corpus: RERAIL_PYTHON_CORPUS"]
fn corpus_stratum_5_is_the_loops_records() {
    let texts = corpus();
    let bad: Vec<String> = texts.iter().enumerate().filter_map(|(i, t)| records_differ(t).map(|w| format!("text {i}: {w}"))).collect();
    eprintln!("records compared on {} of {} texts; {} differ", RECORD_TEXTS.load(std::sync::atomic::Ordering::Relaxed), texts.len(), bad.len());
    assert!(bad.is_empty(), "{}", bad[..bad.len().min(20)].join("\n"));
}

/// Where the strata by chunks of `blocks` blocks (`lex_chunked`) are not tier 1's token loop: whether it refuses the
/// text, and where it does not, every record and extra. Also how many chunks stratum 2's maps read.
fn chunked_differs(text: &str, blocks: usize) -> (Option<String>, strata::Counts) {
    let (buf, n) = (padded(text.as_bytes()), text.len());
    let want = rerail_python_aot::lex(&buf, n);
    let (got, counts) = strata::lex_chunked(&buf, n, blocks);
    let by_chunks = counts;
    assert_eq!(counts.chunks, n.div_ceil(64).div_ceil(blocks), "the chunks counted");
    assert_eq!(counts.why.iter().sum::<usize>(), counts.waits, "each wait has its cause");
    assert_eq!(counts.why[0], 0, "no wait without a cause");
    // At chunks of 2 blocks, each stage's stop runs, and the counts are stratum 2's alone.
    if blocks == 2 {
        for stage in [strata::Stage::Classes, strata::Stage::Regions, strata::Stage::Counts, strata::Stage::Carried, strata::Stage::Starts, strata::Stage::Layout] {
            let (_, c) = strata::lex_chunked_to(&buf, n, blocks, stage);
            let want = if stage == strata::Stage::Classes { strata::Counts { chunks: counts.chunks, ..Default::default() } } else { counts };
            assert_eq!(c, want, "the counts stopped after {stage:?}");
        }
    }
    if got.refused != want.refused {
        return (Some(format!("refused {}, the loop {}", got.refused, want.refused)), by_chunks);
    }
    if want.refused {
        return (None, by_chunks);
    }
    let same = |x: &[rerail_python_aot::Rec], y: &[rerail_python_aot::Rec]| x.len() == y.len() && x.iter().zip(y).all(|(a, b)| (a.start, a.last, a.code) == (b.start, b.last, b.code));
    let w = if !same(&got.recs, &want.recs) {
        Some(format!("records: {} of {}", got.recs.len(), want.recs.len()))
    } else if !same(&got.extras, &want.extras) {
        Some("extras".to_owned())
    } else if got.levels != want.levels {
        Some(format!("the records' levels: {}", levels_at(text, &got.recs, &got.levels, &want.levels)))
    } else if got.xlevels != want.xlevels {
        Some(format!("the extras' levels: {}", levels_at(text, &got.extras, &got.xlevels, &want.xlevels)))
    } else {
        None
    };
    (w, by_chunks)
}

/// The first record whose level by chunks (`got`) is not `lex`'s (`want`), and its line.
fn levels_at(text: &str, recs: &[rerail_python_aot::Rec], got: &[u8], want: &[u8]) -> String {
    let Some(j) = (0..got.len().max(want.len())).find(|&j| got.get(j) != want.get(j)) else { return "none".into() };
    let s = recs.get(j).map_or(text.len(), |r| r.start as usize);
    let line = text[..s].rsplit('\n').next().unwrap_or("").to_owned() + text[s..].split('\n').next().unwrap_or("");
    format!("{j} ({line:?}): {:?}, lex's {:?}", got.get(j), want.get(j))
}

fn chunked_bad(texts: &[String]) -> (Vec<String>, [usize; 4], [usize; 4]) {
    let (mut by, mut all) = ([0usize; 4], [0usize; 4]);
    let mut why = [[0usize; strata::WHYS]; 4];
    let mut bad = Vec::new();
    for (i, t) in texts.iter().enumerate() {
        for (j, blocks) in [1, 2, 16, 256].into_iter().enumerate() {
            let (w, c) = chunked_differs(t, blocks);
            by[j] += c.by_maps;
            for (w, c) in why[j].iter_mut().zip(c.why) {
                *w += c;
            }
            all[j] += t.len().div_ceil(64).div_ceil(blocks);
            if let Some(w) = w {
                bad.push(format!("text {i}, chunks of {blocks}: {w}"));
            }
        }
    }
    eprintln!("the waits by cause (none, quotes, a guess, an interpolation left to A, the end, no lane) at 1, 2, 16, 256 blocks: {why:?}");
    (bad, by, all)
}

#[test]
fn the_strata_by_chunks_are_the_loop() {
    let texts = files();
    let (bad, by, all) = chunked_bad(&texts);
    eprintln!("{} texts; stratum 2's maps read {by:?} of {all:?} chunks of 1, 2, 16, 256 blocks", texts.len());
    assert!(bad.is_empty(), "{}", bad[..bad.len().min(20)].join("\n"));
    // A text of many waves that B reads whole: every chunk by its map, the lanes' tracks met.
    let long = "x = 'a' + \"b\"  # c\ny = '''t\n'''\n".repeat(5000);
    let (buf, n) = (padded(long.as_bytes()), long.len());
    let (got, counts) = strata::lex_chunked(&buf, n, 16);
    let want = rerail_python_aot::lex(&buf, n);
    assert!(!want.refused && !got.refused && got.recs.len() == want.recs.len(), "the long text");
    assert!(counts.chunks > 4 * strata::IN_FLIGHT && counts.by_maps == counts.chunks && counts.waits == 0, "the long text's chunks: {counts:?}");
    eprintln!("the long text: {counts:?}");
    // Every lane at a chunk's first block, few tracks after it (each lane alone: `LANES` a block).
    assert!(counts.track_runs < (strata::LANES + 8 * 16) * counts.chunks, "the tracks meet: {counts:?}");
    // The cases are short, most of one chunk and many of f-strings B leaves to variant A: the bound at one block a chunk.
    assert!(2 * by[0] > all[0], "too few chunks read by maps: {by:?} of {all:?}");
}

#[test]
#[ignore = "the corpus: RERAIL_PYTHON_CORPUS"]
fn corpus_the_strata_by_chunks_are_the_loop() {
    let texts = corpus();
    let (bad, by, all) = chunked_bad(&texts);
    eprintln!("{} texts; stratum 2's maps read {by:?} of {all:?} chunks of 1, 2, 16, 256 blocks", texts.len());
    assert!(bad.is_empty(), "{}", bad[..bad.len().min(20)].join("\n"));
    // B reads the interpolations: 99% of every chunk size's chunks by maps.
    assert!(by.iter().zip(&all).all(|(b, a)| 100 * b >= 99 * a), "too few chunks read by maps: {by:?} of {all:?}");
}

/// Where tier 1's levels (`Lexed::levels`) are not the lean lexer's layout (`rerail_python_lean::layout`): before each
/// grammar token where any open or close, the levels opened (an INDENT) and those closed (a DEDENT each), and those
/// closed at the file's end. `None` where either refuses the text.
fn layout_differs(text: &str) -> Option<String> {
    let (buf, n) = (padded(text.as_bytes()), text.len());
    let lx = rerail_python_aot::lex(&buf, n);
    let Ok(want) = rerail_python_lean::layout(text.as_bytes()) else { return None };
    if lx.refused {
        return None;
    }
    LAYOUT_TEXTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut before = 0u32;
    let mut got: Vec<(u32, u32, u32)> = lx
        .recs
        .iter()
        .zip(&lx.levels)
        .map(|(r, &l)| {
            let l = u32::from(l);
            let at = (r.start, l.saturating_sub(before), before.saturating_sub(l));
            before = l;
            at
        })
        .collect();
    got.push((n as u32, 0, before));
    // The tokens split apart (a string's parts are the lean lexer's tokens): the layout only, where it opens or closes.
    let moves = |v: Vec<(u32, u32, u32)>| v.into_iter().filter(|t| t.1 + t.2 > 0).collect::<Vec<_>>();
    let (got, want) = (moves(got), moves(want));
    LAYOUT_TOKENS.fetch_add(got.len(), std::sync::atomic::Ordering::Relaxed);
    let j = (0..got.len().max(want.len())).find(|&j| got.get(j) != want.get(j))?;
    let s = got.get(j).or(want.get(j)).map_or(n, |t| (t.0 as usize).min(n));
    let line = text[..s].rsplit('\n').next().unwrap_or("").to_owned() + text[s..].split('\n').next().unwrap_or("");
    Some(format!("layout {j} ({line:?}): at, opened and closed {:?}, the lean lexer's {:?}", got.get(j), want.get(j)))
}

/// The texts whose layout was compared, and the places it opens or closes.
static LAYOUT_TEXTS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static LAYOUT_TOKENS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[test]
fn the_levels_are_the_lean_lexers_layout() {
    let texts = files();
    let bad: Vec<String> = texts.iter().enumerate().filter_map(|(i, t)| layout_differs(t).map(|w| format!("text {i}: {w}"))).collect();
    let read = LAYOUT_TEXTS.load(std::sync::atomic::Ordering::Relaxed);
    eprintln!("the layout compared on {read} of {} texts, {} places it opens or closes; {} differ", texts.len(), LAYOUT_TOKENS.load(std::sync::atomic::Ordering::Relaxed), bad.len());
    assert!(2 * read > texts.len(), "too few texts compared: {read}");
    assert!(bad.is_empty(), "{}", bad[..bad.len().min(20)].join("\n"));
}

#[test]
#[ignore = "the corpus: RERAIL_PYTHON_CORPUS"]
fn corpus_the_levels_are_the_lean_lexers_layout() {
    let texts = corpus();
    let bad: Vec<String> = texts.iter().enumerate().filter_map(|(i, t)| layout_differs(t).map(|w| format!("text {i}: {w}"))).collect();
    eprintln!("the layout compared on {} of {} texts, {} places it opens or closes; {} differ", LAYOUT_TEXTS.load(std::sync::atomic::Ordering::Relaxed), texts.len(), LAYOUT_TOKENS.load(std::sync::atomic::Ordering::Relaxed), bad.len());
    assert!(bad.is_empty(), "{}", bad[..bad.len().min(20)].join("\n"));
}

/// Item 112: a string in an interpolation's code, its brackets, a conversion and a format spec read by B's layers
/// (`b_segments`), over a text of many chunks: the records the loop's at every chunk size, and B's map read for every
/// chunk but those entered in the code with a string of the code open (`WHY_LANE`: B has a lane for the code, none
/// for its strings, each of which costs every chunk's first block).
#[test]
fn b_reads_strings_in_an_interpolations_code() {
    let text = "x = f\"{d['k']} {y!r:>8} {g('a', [1, {2: 3}])}\" + f'{z!s}'\n".repeat(3000);
    let (buf, n) = (padded(text.as_bytes()), text.len());
    let want = rerail_python_aot::lex(&buf, n);
    assert!(!want.refused, "the loop refuses the text");
    for blocks in [1, 2, 16] {
        let (got, counts) = strata::lex_chunked(&buf, n, blocks);
        assert!(!got.refused && got.recs.len() == want.recs.len() && got.recs.iter().zip(&want.recs).all(|(a, b)| (a.start, a.last, a.code) == (b.start, b.last, b.code)), "chunks of {blocks}: the records");
        assert!(counts.by_maps + counts.waits == counts.chunks && counts.waits == counts.why[usize::from(strata::WHY_LANE)], "chunks of {blocks}: {counts:?}");
        // Each line's interpolations hold strings: 14% of the chunks start in one at every chunk size.
        assert!(5 * counts.waits < counts.chunks, "chunks of {blocks}: too few by maps: {counts:?}");
    }
}

/// Item 126: each token's kind from its first byte (`FIRST_KIND`) and its word from one load (`word_at`), on a text of
/// every kind of token: names, keywords and soft keywords, each operator and delimiter, numbers of every base and
/// form, strings of every prefix. The records (kinds, words, marks) the loop's, at once and by chunks.
#[test]
fn every_tokens_kind_and_word() {
    let text = "import a.b as c\nfrom . import (d, e)\nasync def f(x: int = 0x1F, *a, y=0b101, **k) -> None:\n    \
        global g\n    nonlocal h\n    return await x @ y // 0o17 % 1e-5 ** 2j + .5 - 3.\n\
        class C(B, metaclass=M): pass\n\
        match p:\n    case [1, *r] | {'k': v} if v >= 2: ...\n    case _: del q\n\
        type T = list[int]\nx = lambda u, /, w: u if w else not u\n\
        y = [i for i in range(10) if i != 3 and i <= 4 or i is None]\n\
        z = {1: 2} | {3} & {4} ^ {5}; z <<= 1; z >>= 2; z |= 3; z &= 4; z ^= 5; z //= 6; z **= 7; z @= m; z %= 8\n\
        w = (b'b', rb'r', Rb'R', u'u', r'r', f'f{z}', fr'{z}', 'a' 'b', \"\"\"t\"\"\", ~1, -1, +1) if (n := 1) < 2 > 0 == 1 else []\n\
        try:\n    raise E from e\nexcept* E as e:\n    assert False, True\nfinally:\n    yield from w\n\
        with open(p) as fh, q: break\nwhile 1: continue\nfor a, b in c: x[1:2:3] = y.z\n\
        @dec\ndef g(): print(..., end='')\n";
    let (buf, n) = (padded(text.as_bytes()), text.len());
    let want = rerail_python_aot::lex(&buf, n);
    assert!(!want.refused, "the loop refuses the text");
    assert_eq!(records_differ(text), None, "the strata's records");
    for blocks in [1, 2] {
        assert_eq!(chunked_differs(text, blocks).0, None, "chunks of {blocks}");
    }
    // The text's tokens: 11 kinds and 80 words.
    let kinds: std::collections::BTreeSet<u32> = want.recs.iter().map(|r| r.code & 0xff).collect();
    let words: std::collections::BTreeSet<u32> = want.recs.iter().map(|r| r.code >> 8 & 0xff).collect();
    eprintln!("{} records, {} kinds, {} words", want.recs.len(), kinds.len(), words.len());
    assert!(kinds.len() >= 11 && words.len() >= 80, "too few kinds or words: {kinds:?}, {} words", words.len());
}

/// Item 112's measures (0732): at one block a chunk, the serial reading's lane into each block, the chunks entered
/// with none (in a template's code with one of its strings open), how they run on, how long those strings stay open,
/// and the chunks a map from the block before could leave with none.
#[test]
#[ignore = "the corpus: RERAIL_PYTHON_CORPUS"]
fn corpus_measure_code_open_entries() {
    let why_lane = strata::WRONG + u16::from(strata::WHY_LANE);
    let (mut blocks, mut none, mut runs, mut longest, mut code, mut exits_none, mut exits_none_code, mut tracks) = (0usize, 0usize, 0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
    let mut by_lv = [0usize; 8];
    let mut run_len = std::collections::BTreeMap::<usize, usize>::new();
    let (mut templ, mut templ_blocks) = (0usize, 0usize);
    let (mut distinct, mut dyn_lanes) = (std::collections::BTreeMap::<usize, usize>::new(), 0usize);
    for t in corpus() {
        let (buf, n) = (padded(t.as_bytes()), t.len());
        let b = strata::classes(&buf, n);
        let nb = strata::text(&b).len();
        let mut k = strata::RB::default();
        let mut one = [strata::R::default()];
        let (mut run, mut prev_none_exit) = (0usize, false);
        for q in 0..nb {
            blocks += 1;
            let (map, tr) = strata::summary(n, &b, q, q + 1);
            tracks += tr;
            if prev_none_exit {
                exits_none += 1;
            }
            let lane = strata::rb_lane(&k);
            if k.m == 1 {
                code += 1;
            }
            match lane {
                None => {
                    none += 1;
                    run += 1;
                    by_lv[usize::from(k.lv).min(7)] += 1;
                }
                Some(_) if run > 0 => {
                    *run_len.entry(run).or_default() += 1;
                    runs += 1;
                    longest = longest.max(run);
                    run = 0;
                }
                Some(_) => {}
            }
            // Whether this block's map leaves any lane with none: the next chunk could be entered so; and the states it
            // leaves them in, each distinct one a lane the next chunk would need.
            prev_none_exit = map.contains(&why_lane);
            let mut exits: Vec<strata::RB> = Vec::new();
            for l in (0..strata::LANES).filter(|&l| map[l] == why_lane) {
                let mut e = strata::lane_rb(l);
                let mut one = [strata::R::default()];
                if strata::regions_b_in(n, &b, q, q + 1, &mut e, &mut one) && !exits.contains(&e) {
                    exits.push(e);
                }
            }
            *distinct.entry(exits.len()).or_default() += 1;
            // The template lanes (code, a tail, a format spec) the map leaves lanes in, distinct: those a chunk after
            // it would need if they were made on demand.
            let mut tl: Vec<u16> = map.iter().copied().filter(|&x| x < strata::WRONG && { let r = strata::lane_rb(usize::from(x)); r.m + r.tail != 0 }).collect();
            tl.sort_unstable();
            tl.dedup();
            templ += tl.len();
            templ_blocks += usize::from(!tl.is_empty());
            dyn_lanes += exits.len();
            if prev_none_exit && (0..strata::LANES).any(|l| map[l] == why_lane && strata::lane_rb(l).m == 1) {
                exits_none_code += 1;
            }
            if !strata::regions_b_in(n, &b, q, q + 1, &mut k, &mut one) {
                // B's reading wrong here: variant A's; the rest of the text is not this measure's.
                break;
            }
        }
        if run > 0 {
            *run_len.entry(run).or_default() += 1;
            runs += 1;
            longest = longest.max(run);
        }
    }
    eprintln!("blocks {blocks}; entered in an interpolation's code {code}; with no lane {none} (by level {by_lv:?}), in {runs} runs, the longest {longest}, by length {run_len:?}");
    eprintln!("blocks whose block before's map leaves some lane with none {exits_none} (of them from a code lane {exits_none_code}); tracks run {tracks}, {:.1} a block", tracks as f64 / blocks as f64);
    eprintln!("the distinct states a block's map leaves lanes in with none: {dyn_lanes} in all, {:.3} a block, blocks by how many {distinct:?}", dyn_lanes as f64 / blocks as f64);
    eprintln!("the template lanes a block's map leaves lanes in: {templ} in all, {:.2} a block, in {templ_blocks} blocks", templ as f64 / blocks as f64);
}
