//! Stage 1 from the middle (`lex_chunked`): a file lexed in chunks, each from every entry state at once, then joined,
//! is the serial lexer's (`lex`), record for record. Tier 2 from the middle (`middle`, decision 0726): each chunk's
//! state at its start, from its summaries composed, is the serial walk's there.

use crate::{lex, lex_chunked, padded};

/// The files: the cases below, and `RERAIL_JSON_CORPUS`'s `.json` files where it is set.
fn files() -> Vec<Vec<u8>> {
    let mut out: Vec<Vec<u8>> = [
        &b"{\"a\": [1, 2.5e3, -0, true, null], \"b\": \"x\\\"y\\\\\", \"c\": {\"d\": \"\\u00e9\"}}\n"[..],
        b"[\"a long string with \\\"quotes\\\" and , commas [ ] { } inside it\", 1, 2, 3]",
        b"",
        b"\"",
        b"\"open",
        b"\"\x01\"",
        b"\xef\xbb\xbf{\"bom\": 1}",
        b"[\"\xc3\xa9\", \"\xc3\"]",
    ]
    .iter()
    .map(|s| s.to_vec())
    .collect();
    // Runs of backslashes and quotes across block edges, at every offset.
    for at in 0..70 {
        for k in 1..6 {
            let mut f = vec![b' '; at];
            f.insert(0, b'"');
            f.extend(std::iter::repeat_n(b'\\', k));
            f.extend_from_slice(b"\"\", 1, \"x\"");
            out.push(f);
        }
    }
    // A UTF-8 sequence cut by a block edge, at every offset.
    for at in 55..70 {
        let mut f = b"[\"".to_vec();
        f.extend(std::iter::repeat_n(b'a', at));
        f.extend_from_slice("é€😀\"]".as_bytes());
        out.push(f.clone());
        f.truncate(at + 3);
        f.extend_from_slice(b"\"]");
        out.push(f);
    }
    out.extend(page_cases());
    if let Some(dir) = std::env::var_os("RERAIL_JSON_CORPUS") {
        let mut paths: Vec<_> = std::fs::read_dir(dir).expect("the corpus").filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
        paths.sort();
        out.extend(paths.iter().filter_map(|p| std::fs::read(p).ok()));
    }
    out
}

/// The design page's case: a 3 KB array of numbers, and the same bytes as one string.
fn page_cases() -> [Vec<u8>; 2] {
    let mut numbers = String::new();
    let mut i = 0;
    while numbers.len() < 3_000 {
        numbers.push_str(&format!("{i}, "));
        i += 7;
    }
    [format!("[{numbers}0]\n").into_bytes(), format!("[\"{numbers}0\"]\n").into_bytes()]
}

#[test]
fn chunked_is_the_serial_lexer() {
    let files = files();
    for (k, f) in files.iter().enumerate() {
        let buf = padded(f);
        let want = lex(&buf, f.len());
        for blocks in [1, 2, 3, 16] {
            let got = lex_chunked(&buf, f.len(), blocks);
            assert_eq!(got.refused, want.refused, "file {k}, chunks of {blocks} blocks: refused");
            assert_eq!(got.count, want.count, "file {k}, chunks of {blocks} blocks: the count");
            assert!(got.starts == want.starts, "file {k}, chunks of {blocks} blocks: the records");
        }
    }
    eprintln!("{} files, each in chunks of 1, 2, 3 and 16 blocks: the serial lexer's records", files.len());
}

/// Pass 1's superposition: from every entry lane, each chunk's end and counts are pass 2's from that entry; and the
/// sums' merge is associative, its unit both sides' identity (on random sums of a file's chunks).
#[test]
fn every_entrys_sum_is_pass_2s_from_it() {
    let files = files();
    let mut checked = 0;
    let none = [core::ptr::null_mut::<u32>(); crate::TYPES];
    let rec = |buf: &[u8], n: usize, q: usize, blocks: usize| -> Vec<crate::Rec> {
        let mut cnt = [0usize; crate::LANES * crate::SUM_K];
        let ends = crate::stage1_sum_best(buf, n, q, q + blocks, &mut cnt);
        let mut r: Vec<crate::Rec> = ends.iter().map(|&e| crate::lane_of(e) as crate::Rec).collect();
        r.extend(cnt.iter().map(|&x| x as crate::Rec));
        r
    };
    let merge = |a: &[crate::Rec], b: &[crate::Rec]| -> Vec<crate::Rec> {
        let mut o = vec![0; crate::SUM_W];
        // SAFETY: `o` has `SUM_W` words, apart from `a` and `b`.
        unsafe { crate::sum_merge(a, b, o.as_mut_ptr()) };
        o
    };
    let mut unit = vec![0; crate::SUM_W];
    // SAFETY: `unit` has `SUM_W` words.
    unsafe { crate::sum_unit(unit.as_mut_ptr()) };
    for (k, f) in files.iter().enumerate() {
        let buf = padded(f);
        let n = f.len();
        let off = if buf.starts_with(&[0xef, 0xbb, 0xbf]) { 3 } else { 0 };
        let nw = (n - off).div_ceil(64);
        for blocks in [1, 2, 3, 16] {
            let mut sums = Vec::new();
            for q in (0..nw).step_by(blocks) {
                let mut cnt = [0usize; crate::LANES * crate::SUM_K];
                let ends = crate::stage1_sum_best(&buf, n, q, q + blocks, &mut cnt);
                for l in 0..crate::LANES {
                    let mut at = [0usize; crate::TYPES + 2];
                    let (_, end) = crate::stage1_from_best(&buf, n, q, q + blocks, crate::lane_carries(l), &mut at, core::ptr::null_mut(), none, false, core::ptr::null_mut(), [0; 4]);
                    assert_eq!(ends[l], end, "file {k}, chunks of {blocks}, block {q}, entry {l}: the end");
                    assert_eq!(&cnt[l * crate::SUM_K..(l + 1) * crate::SUM_K], &at[..], "file {k}, chunks of {blocks}, block {q}, entry {l}: the counts");
                    checked += 1;
                }
                sums.push(rec(&buf, n, q, blocks));
            }
            for (i, a) in sums.iter().enumerate() {
                let (b, c) = (&sums[(i * 7 + 3) % sums.len()], &sums[(i * 13 + 5) % sums.len()]);
                assert_eq!(merge(&merge(a, b), c), merge(a, &merge(b, c)), "file {k}: associative");
                assert_eq!(merge(&unit, a), *a, "file {k}: the unit on the left");
                assert_eq!(merge(a, &unit), *a, "file {k}: the unit on the right");
            }
        }
    }
    eprintln!("{} files in chunks of 1, 2, 3 and 16 blocks: {checked} chunks' entries, each one's end and counts pass 2's from it; the merge associative", files.len());
}

/// A random order of `n` chunks at each ask (Fisher and Yates' shuffle, xorshift's numbers from `seed`): every pass, and
/// each round of every scan, runs its chunks in a new one.
fn shuffled(seed: u64) -> impl Fn(usize) -> Vec<usize> {
    let state = std::cell::Cell::new(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    move |n| {
        let mut v: Vec<usize> = (0..n).collect();
        for i in (1..n).rev() {
            let mut x = state.get();
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            state.set(x);
            v.swap(i, (x % (i as u64 + 1)) as usize);
        }
        v
    }
}

/// Pass 2 run twice (count, then write): the records are the serial lexer's, and each type's are the records split by
/// their first byte (a string's quote, a punctuation byte, else a word), each a record's number in order.
#[test]
fn typed_records_are_the_records_split_by_type() {
    let files = files();
    let ty = |name: &str| crate::TYPE_NAMES.iter().position(|t| *t == name).unwrap_or_else(|| panic!("a type {name}"));
    let (quote, punct, word) = (ty("\""), ty("punctuation"), ty("number"));
    let mut records = 0;
    for (k, f) in files.iter().enumerate() {
        let buf = padded(f);
        let want = lex(&buf, f.len());
        for blocks in [1, 2, 3, 16] {
            // Every pass's chunks and every scan round's in a random order, a seed a file and size.
            let order = shuffled((k * 31 + blocks) as u64);
            let got = crate::lex_typed_in(&buf, f.len(), blocks, &order);
            assert_eq!(got.lexed.refused, want.refused, "file {k}, chunks of {blocks} blocks: refused");
            if want.refused {
                continue;
            }
            assert!(got.lexed.starts == want.starts, "file {k}, chunks of {blocks} blocks: the records");
            let mut split: Vec<Vec<u32>> = vec![Vec::new(); crate::TYPES];
            for r in 0..want.count {
                let t = match buf[want.starts[r] as usize] {
                    b'"' => quote,
                    b'{' | b'}' | b'[' | b']' | b',' | b':' => punct,
                    _ => word,
                };
                split[t].push(r as u32);
            }
            assert!(got.types == split, "file {k}, chunks of {blocks} blocks: the records of each type");
            records += want.count;
        }
    }
    eprintln!("{} files in chunks of 1, 2, 3 and 16 blocks ({records} records): each type's records the records split by type", files.len());
}

/// In the string, a chunk's lanes split by `in_string` never meet: both run to the chunk's end, and the join takes the
/// one the chunk before ends in.
#[test]
fn the_page_cases_join_to_the_serial_lexer() {
    for f in page_cases() {
        let buf = padded(&f);
        let (want, got) = (lex(&buf, f.len()), lex_chunked(&buf, f.len(), 16));
        assert!(got.starts == want.starts && got.refused == want.refused);
    }
}

#[test]
#[ignore = "a report: the serial lexer against the chunked one, GB/s, over RERAIL_JSON_CORPUS (or the cases)"]
fn report_chunked_speed() {
    let files = files();
    let bufs: Vec<(Vec<u8>, usize)> = files.iter().map(|f| (padded(f), f.len())).collect();
    let bytes: usize = bufs.iter().map(|b| b.1).sum();
    let time = |f: &dyn Fn(&[u8], usize) -> usize| {
        let mut best = f64::MAX;
        for _ in 0..5 {
            let t = std::time::Instant::now();
            let mut c = 0;
            for (b, n) in &bufs {
                c += f(b, *n);
            }
            std::hint::black_box(c);
            best = best.min(t.elapsed().as_secs_f64());
        }
        best
    };
    let serial = time(&|b, n| lex(b, n).count);
    eprintln!("{} files, {:.1} MB; serial {:.2} GB/s", bufs.len(), bytes as f64 / 1e6, bytes as f64 / serial / 1e9);
    for blocks in [16, 64, 256, 1 << 30] {
        let chunked = time(&|b, n| lex_chunked(b, n, blocks).count);
        eprintln!("  chunks of {blocks} blocks ({} KB), {} lanes: {:.2} GB/s, {:.2}x the serial time", blocks * 64 / 1024, crate::LANES, bytes as f64 / chunked / 1e9, chunked / serial);
        let off = |b: &[u8]| if b.starts_with(&[0xef, 0xbb, 0xbf]) { 3 } else { 0 };
        let ends = time(&|b, n| (0..(n - off(b)).div_ceil(64)).step_by(blocks).map(|q| crate::stage1_sum_best(b, n, q, q + blocks, &mut [0; crate::LANES * crate::SUM_K])[0].m_in_string as usize).sum());
        // Each chunk's true entry (pass 1 and its prefix sum), made before pass 2 is timed from it.
        let entries_of = |b: &[u8], n: usize| -> Vec<crate::Carries> {
            let mut cnt = [0usize; crate::LANES * crate::SUM_K];
            let mut pre = vec![0; crate::SUM_W];
            // SAFETY: `pre` has `SUM_W` words.
            unsafe { crate::sum_unit(pre.as_mut_ptr()) };
            (0..(n - off(b)).div_ceil(64)).step_by(blocks).map(|q| {
                let e = crate::lane_carries(pre[0] as usize);
                let ends = crate::stage1_sum_best(b, n, q, q + blocks, &mut cnt);
                let mut r: Vec<crate::Rec> = ends.iter().map(|&e| crate::lane_of(e) as crate::Rec).collect();
                r.extend(cnt.iter().map(|&x| x as crate::Rec));
                let mut o = vec![0; crate::SUM_W];
                // SAFETY: `o` has `SUM_W` words, apart from the two.
                unsafe { crate::sum_merge(&pre, &r, o.as_mut_ptr()) };
                pre = o;
                e
            }).collect()
        };
        let entries: Vec<Vec<crate::Carries>> = bufs.iter().map(|(b, n)| entries_of(b, *n)).collect();
        let scan = time(&|b, n| entries_of(b, n).len()) - ends;
        let from = {
            let mut best = f64::MAX;
            for _ in 0..5 {
                let t = std::time::Instant::now();
                for ((b, n), e) in bufs.iter().zip(&entries) {
                    let mut s: Vec<u32> = Vec::with_capacity(n + 67);
                    let mut t: Vec<Vec<u32>> = (0..crate::TYPES).map(|_| Vec::with_capacity(n + 67)).collect();
                    let ptrs: [*mut u32; crate::TYPES] = core::array::from_fn(|k| t[k].as_mut_ptr());
                    let mut at = [0usize; crate::TYPES + 2];
                    for (c, q) in (0..(n - off(b)).div_ceil(64)).step_by(blocks).enumerate() {
                        _ = crate::stage1_from_best(b, *n, q, q + blocks, e[c], &mut at, s.as_mut_ptr(), ptrs, true, core::ptr::null_mut(), [0; 4]);
                    }
                    std::hint::black_box(at[0]);
                }
                best = best.min(t.elapsed().as_secs_f64());
            }
            best
        };
        eprintln!("    pass 1 (every entry's end and counts) alone {:.2}x the serial time ({:.2} GB/s), its prefix sum {:.3}x, pass 2 from the true entries {:.2}x", ends / serial, bytes as f64 / ends / 1e9, scan.max(0.0) / serial, from / serial);
    }
}

/// Trees whose levels cross chunks: lists of objects and of arrays, deep nests, empty levels, and the refusals tier 2
/// makes of a level's closer, a separator and a value.
fn trees() -> Vec<Vec<u8>> {
    let mut out: Vec<String> = [
        r#"{"a":{"b":[{"c":1},{"d":[2,3]}]},"e":[],"f":{},"g":[{},[],{"h":[[]]}]}"#,
        r#"[[1,[2,[3,[4,{"k":[5,6]}]]]],7,{"x":{"y":{"z":"w"}}},8]"#,
        r#"{"a": [1, 2}"#,
        r#"[1, 2}"#,
        r#"{"a": 1]"#,
        r#"[1,]"#,
        r#"{"a" 1}"#,
        r#"[1]]"#,
        r#"[[1], 2"#,
        r#"{"a": 1,}"#,
        r#"[1 2]"#,
        r#"{"a":[{"b":1},{"b":2}],"c":[[1,2],[3,4]]}"#,
        r#""just a string""#,
        r#"[{"a":1},{"a":2},3]"#,
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let deep = |n: usize| "[".repeat(n) + "1" + &",2]".repeat(n);
    out.push(deep(40));
    // Around the deepest the walk opens (`DEPTH`): refused past it.
    out.push(deep(1023));
    out.push(deep(1025));
    out.push(format!("{{\"k\":{}}}", deep(30)));
    // An array of records, and an object of arrays, long enough for many chunks.
    let rows: Vec<String> = (0..60).map(|i| format!(r#"{{"id":{i},"tags":["a","b"],"m":{{"x":[{i},{{}}],"y":null}}}}"#)).collect();
    out.push(format!("[{}]", rows.join(",")));
    let cols: Vec<String> = (0..40).map(|i| format!(r#""c{i}":[{},[{i}],{{"n":true}}]"#, i * 3)).collect();
    out.push(format!("{{{}}}", cols.join(",")));
    out.into_iter().map(String::into_bytes).collect()
}

#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
/// A walk that writes nothing: the serial walk's places, its oracle.
struct Nothing;

#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
impl crate::middle::Out for Nothing {
    unsafe fn open(&mut self, _: u32, _: u64) {}
    unsafe fn leaf(&mut self, _: u32, _: u64, _: u64) {}
    unsafe fn leaf_in(&mut self, _: u32, _: u32, _: u64, _: u64, _: u64, _: u64) {}
    unsafe fn close(&mut self, _: u64) {}
}

#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
/// The serial walk a record at a time (`run_step` from the root, its levels its own): its place at each record, up
/// to its end or refusal.
fn serial_places(buf: &[u8], lx: &crate::tier1::Lexed) -> Vec<u8> {
    let mut ret = [0u8; crate::middle::STEP_DEPTH];
    let mut en = crate::middle::Entry::default();
    let mut out = Vec::new();
    loop {
        out.push(en.st);
        // SAFETY: the walk holds its levels from the root.
        match unsafe { crate::middle::run_step(buf, lx, &mut Nothing, en, &mut ret, 0, en.i + 1) } {
            crate::middle::Stop::At(x) => en = x,
            _ => return out,
        }
    }
}

/// Tier 2 as phases (decision 0726): at chunks of 1, 2, 3 and 16 records and in order and two random orders, each
/// chunk's place at its start (P4's sum) is the serial walk's at that record, every verdict the serial walk's (a
/// refusal at its byte), and every tape, in 16 and in 16z, the serial tape byte for byte, made wholly by phases: its
/// records and its newline index by the lexer's (`lex_count`, `Counted::write`), its rows (`parse_phases`), and its
/// blocks, its 16z pieces and its tail (`finish_by_phases`).
#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
#[test]
fn tier2_by_phases_is_the_serial_tape() {
    let all: Vec<Vec<u8>> = files().into_iter().chain(trees()).collect();
    let entries = crate::ENTRIES.iter().map(|&(kind, field, classes)| rerail_tape_format::tape::Entry { kind, field, flags: 0, alias: None, classes: classes.to_vec() }).collect();
    let lang = rerail_tape_format::f16::Lang::new(rerail_tape_format::tape::CodeTable::new(entries), crate::WIDTHS, 1).expect("a language");
    let writer = |f: &[u8], z: bool| rerail_tape_format::f16::Writer::new(&lang, f, rerail_tape_format::newlines::Terminators::Newlines, 0, z, true, f.len() / 2 + 16);
    let (mut tapes, mut refused, mut places) = (0, 0, 0);
    for (k, f) in all.iter().enumerate() {
        let buf = padded(f);
        let lx = lex(&buf, f.len());
        let types = crate::lex_typed(&buf, f.len(), 16).types;
        // The serial tapes, 16 and 16z.
        let wants: Vec<Option<Vec<u8>>> = [false, true]
            .map(|z| {
                let mut w = writer(f, z);
                crate::parse_lexed(&buf, &lx, &mut w).ok().map(|()| w.finish().expect("the serial tape").tape.as_bytes().to_vec())
            })
            .to_vec();
        let parsed = crate::parse_lexed(&buf, &lx, &mut writer(f, false));
        let serial = if lx.refused || lx.count == 0 { Vec::new() } else { serial_places(&buf, &lx) };
        for size in [1, 2, 3, 16] {
            for seed in [0u64, 1, 2] {
                let random = shuffled((k * 31 + size) as u64 * 3 + seed);
                let order: crate::middle::Order<'_> = if seed == 0 { &crate::middle::in_order } else { &random };
                if !serial.is_empty() {
                    let toks = crate::middle::tokens(&buf, &lx, &types, order);
                    let ph = crate::middle::Phases::run(&buf, &lx, &toks, size, order);
                    let last = ph.refused.unwrap_or((lx.count + 1).div_ceil(size));
                    for c in 0..last {
                        let r = c * size;
                        if r < serial.len() {
                            assert_eq!(ph.place(c), usize::from(serial[r]), "file {k}, chunks of {size}, order {seed}: chunk {c}'s place");
                            places += 1;
                        }
                    }
                }
                for (z, want) in [false, true].into_iter().zip(&wants) {
                    let mut m = rerail_tape_format::f16::Writer::empty();
                    let doc = rerail_tape_format::f16::Document { lang: &lang, source: f, tag: 0, z, blocks: true, nodes: f.len() / 2 + 16 };
                    // L1 and L2, then L3 into the tape's line index: the lexer's newlines, at their ranks.
                    let counted = crate::lex_count(&buf, f.len(), size, order);
                    let mut typed = None;
                    m.begin_with(&doc, |out| typed = Some(counted.write(Some(out), order)));
                    let typed = typed.expect("lexed");
                    assert!(typed.lexed.starts == lx.starts && typed.types == types, "file {k}: the lexer's records by phases");
                    let got = crate::middle::parse_phases(&buf, &typed.lexed, &typed.types, &mut m, size, order);
                    assert_eq!(got, parsed, "file {k} ({:?}), chunks of {size}, order {seed}: the verdict", String::from_utf8_lossy(&f[..f.len().min(60)]));
                    match want {
                        Some(want) => {
                            let have = m.finish_by_phases(order).expect("the tape by phases").tape.as_bytes().to_vec();
                            assert!(have == *want, "file {k}, 16z {z}, chunks of {size}, order {seed}: the tape by phases differs at byte {:?} of {}", have.iter().zip(want).position(|(a, b)| a != b), want.len());
                            tapes += 1;
                        }
                        None => refused += 1,
                    }
                }
            }
        }
    }
    eprintln!("{tapes} tapes by phases, each the serial tape byte for byte; {refused} refusals, each at the serial byte; {places} chunks' places, each the serial walk's");
}

/// A walk's calls of its `Out`, in order.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ev {
    Open(u32, u64),
    Leaf(u32, u64, u64),
    LeafIn(u32, u32, u64, u64, u64, u64),
    Close(u64),
}

#[derive(Default)]
struct Calls(Vec<Ev>);

impl crate::middle::Out for Calls {
    /// The walk's own numbers, as it calls them (pass 1's count's, `tier2::Count`): the serial walk's are compared.
    fn number(&self, number: u32) -> u32 {
        number
    }
    unsafe fn open(&mut self, n: u32, start: u64) {
        self.0.push(Ev::Open(n, start));
    }
    unsafe fn leaf(&mut self, n: u32, start: u64, end: u64) {
        self.0.push(Ev::Leaf(n, start, end));
    }
    unsafe fn leaf_in(&mut self, n: u32, c: u32, start: u64, cs: u64, ce: u64, end: u64) {
        self.0.push(Ev::LeafIn(n, c, start, cs, ce, end));
    }
    unsafe fn close(&mut self, end: u64) {
        self.0.push(Ev::Close(end));
    }
}

/// The step's table alone (decision 0726, Part 2b by a prefix sum): from the serial walk's place at each record, each
/// record's entry by its class and the next one's gives the walk's calls, in order: their node numbers, starts and
/// ends (`STEP_ARGS`, `STEP_TOKEN_CODES`, a token's from the token pass's answer), the last token's end each step
/// leaves (`STEP_E`), and the file's end (`STEP_END`). A token of more nodes than a node and its content (a string
/// with escapes) is its first node, its nodes' count and its end.
#[test]
fn the_table_gives_the_serial_walks_calls() {
    use crate::middle::*;
    let mut all: Vec<Vec<u8>> = files().into_iter().chain(trees()).collect();
    all.push(br#"{"a\nb": "x\"y", "c": ["\u0041", "", "\\", "ab\tcd"], "\"": {}}"#.to_vec());
    let cc = STEP_CLASSES * STEP_CLASSES;
    let (mut files_seen, mut calls, mut rare) = (0usize, 0usize, 0usize);
    for (k, f) in all.iter().enumerate() {
        let buf = padded(f);
        let lx = lex(&buf, f.len());
        if lx.refused || lx.count == 0 {
            continue;
        }
        // The serial walk: its place at each record and past the last, its calls.
        let mut ret = [0u8; STEP_DEPTH];
        let mut en = Entry::default();
        let mut serial = Calls::default();
        let mut places = Vec::new();
        let refused;
        loop {
            places.push(en.st);
            // SAFETY: the walk holds its levels from the root.
            match unsafe { run_step(&buf, &lx, &mut serial, en, &mut ret, 0, en.i + 1) } {
                Stop::At(x) => en = x,
                Stop::Done(r) => {
                    refused = r.is_err();
                    break;
                }
                Stop::Read(_) => unreachable!("the walk holds its levels"),
            }
        }
        if refused {
            continue;
        }
        assert!(places.len() == lx.count + 1 || places.len() == lx.count, "file {k}: a place at each record");
        // The table's.
        let start = |i: usize| u64::from(lx.starts[i]);
        let class = |i: usize| usize::from(STEP_CLASS[usize::from(buf[lx.starts[i] as usize])]);
        let mut got: Vec<(Ev, u32)> = Vec::new();
        let mut e = 0u64;
        let mut ended = false;
        for (i, &place) in places.iter().enumerate().take(lx.count + 1) {
            if ended {
                break;
            }
            let p = usize::from(place);
            let (w, a) = if i == lx.count {
                (STEP_END[p], [STEP_END_ARGS[2 * p], STEP_END_ARGS[2 * p + 1]])
            } else {
                let x = p * cc + class(i) * STEP_CLASSES + class(i + 1);
                (STEP_TABLE[x], [STEP_ARGS[2 * x], STEP_ARGS[2 * x + 1]])
            };
            assert!((w & 63) as usize != STEP_PLACES, "file {k}: record {i}'s entry refused");
            ended = (w & 63) as usize == STEP_PLACES + 1;
            let tok = if i < lx.count { token_at(&buf, &lx, i) } else { Token::NOT };
            let mut e_now = e;
            for (o, op) in (0..4).map(|o| (o, (w >> (16 + 4 * o)) & 15)).take_while(|&(_, op)| op != 0) {
                let arg = (a[o / 2] >> (16 * (o % 2))) & 0xffff;
                let ev = match op {
                    STEP_OP_CHILD => Ev::Leaf(arg, start(i), start(i) + 1),
                    STEP_OP_CHILD_PREV => Ev::Leaf(arg, start(i - 1), start(i) + 1),
                    STEP_OP_OPEN => Ev::Open(arg, start(i)),
                    STEP_OP_CLOSE => Ev::Close(match arg {
                        STEP_END_E => e_now,
                        STEP_END_TOKEN => u64::from(tok.end),
                        STEP_END_RECORD => start(i) + 1,
                        STEP_END_FILE => f.len() as u64,
                        _ => panic!("file {k}: a close's end {arg}"),
                    }),
                    STEP_OP_TOKEN => {
                        assert!(tok.err == NONE && tok.kind != NONE, "file {k}: record {i}'s token");
                        let (code, s, end) = (STEP_TOKEN_CODES[(arg + tok.kind) as usize], start(i), u64::from(tok.end));
                        e_now = end;
                        match tok.nodes {
                            1 => Ev::Leaf(code, s, end),
                            2 if buf[s as usize + 1] != b'\\' => Ev::LeafIn(code, STEP_TOKEN_CHILD, s, s + 1, end - 1, end),
                            n => {
                                assert!(n > 2 || buf[s as usize + 1] == b'\\', "file {k}: record {i}'s token {tok:?}");
                                // Its first node, then its nodes' count by the next calls' nesting.
                                got.push((Ev::Open(code, s), n));
                                Ev::Close(end)
                            }
                        }
                    }
                    _ => panic!("file {k}: op {op}"),
                };
                got.push((ev, 0));
            }
            if i < lx.count {
                let x = p * cc + class(i) * STEP_CLASSES + class(i + 1);
                e = match STEP_E[x] {
                    STEP_E_KEEP => e,
                    STEP_E_TOKEN => u64::from(tok.end),
                    STEP_E_RECORD => start(i) + 1,
                    v => panic!("file {k}: a step's last end {v}"),
                };
            }
        }
        assert!(ended, "file {k}: the table's walk ends");
        // The serial calls, a token of more nodes its first node, its count and its close; a node and its one content
        // child read past the first block (an open, the content's leaf, the close) the same nodes as `leaf_in`.
        let mut calls_in = Vec::with_capacity(serial.0.len());
        let mut x = 0;
        while x < serial.0.len() {
            if let [Ev::Open(c, s), Ev::Leaf(STEP_TOKEN_CHILD, cs, ce), Ev::Close(e)] = serial.0[x..serial.0.len().min(x + 3)]
                && cs == s + 1
                && e == ce + 1
            {
                calls_in.push(Ev::LeafIn(c, STEP_TOKEN_CHILD, s, cs, ce, e));
                x += 3;
                continue;
            }
            calls_in.push(serial.0[x]);
            x += 1;
        }
        let mut want = calls_in.iter().copied();
        let mut j = 0;
        while j < got.len() {
            let (ev, n) = &got[j];
            let w = want.next();
            assert_eq!(Some(*ev), w, "file {k} (the table's, the serial walk's) ({:?}): call {j}", String::from_utf8_lossy(&f[..f.len().min(80)]));
            if *n > 0 {
                let (mut depth, mut nodes) = (0i32, 1u32);
                for w in want.by_ref() {
                    match w {
                        Ev::Open(..) => {
                            depth += 1;
                            nodes += 1;
                        }
                        Ev::Leaf(..) => nodes += 1,
                        Ev::LeafIn(..) => nodes += 2,
                        Ev::Close(end) if depth == 0 => {
                            assert_eq!(Ev::Close(end), got[j + 1].0, "file {k}: a token's end");
                            break;
                        }
                        Ev::Close(_) => depth -= 1,
                    }
                }
                assert_eq!(nodes, *n, "file {k}: a token's nodes");
                rare += 1;
                j += 1;
            }
            j += 1;
        }
        // The close after a token of more nodes was compared with the token's.
        let skipped = got.iter().filter(|(_, n)| *n > 0).count();
        assert_eq!(want.next(), None, "file {k}: the serial walk's calls past the table's");
        calls += got.len() - skipped;
        files_seen += 1;
    }
    assert!(files_seen > 10 && rare > 0, "{files_seen} files, {rare} tokens of more nodes");
    eprintln!("{files_seen} files: {calls} calls by the step's table alone, each the serial walk's; {rare} tokens of more nodes by their first node, count and end");
}

/// The serial walk with the writer's frames: each node's frame while it is open (its node, its children so far, its
/// last child, its start), as the writer's cursor keeps them; the nodes and the last node's start.
#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
#[derive(Default)]
struct Mirror {
    n: u32,
    last_start: Option<u64>,
    frames: Vec<crate::middle::Frame>,
}

#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
impl Mirror {
    /// A node of the innermost frame: its child.
    fn child(&mut self) {
        let n = self.n;
        if let Some(f) = self.frames.last_mut() {
            f.kids += 1;
            f.last = n;
        }
    }
}

#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
impl crate::middle::Out for Mirror {
    unsafe fn open(&mut self, _: u32, start: u64) {
        self.child();
        self.frames.push(crate::middle::Frame { node: self.n, kids: 0, last: crate::middle::NONE, start });
        self.n += 1;
        self.last_start = Some(start);
    }
    unsafe fn leaf(&mut self, _: u32, start: u64, _: u64) {
        self.child();
        self.n += 1;
        self.last_start = Some(start);
    }
    unsafe fn leaf_in(&mut self, _: u32, _: u32, _: u64, cs: u64, _: u64, _: u64) {
        self.child();
        self.n += 2;
        self.last_start = Some(cs);
    }
    unsafe fn close(&mut self, _: u64) {
        self.frames.pop();
    }
}

/// The serial walk's state at each record, up to its end or refusal: its place, the last token's end, the nodes, the
/// last node's start and the writer's frames open there.
#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
fn serial_states(buf: &[u8], lx: &crate::tier1::Lexed) -> Vec<(u8, usize, u32, Option<u64>, Vec<crate::middle::Frame>)> {
    let mut ret = [0u8; crate::middle::STEP_DEPTH];
    let mut en = crate::middle::Entry::default();
    let mut d = Mirror::default();
    let mut out = Vec::new();
    loop {
        out.push((en.st, en.e, d.n, d.last_start, d.frames.clone()));
        // SAFETY: the walk holds its levels from the root.
        match unsafe { crate::middle::run_step(buf, lx, &mut d, en, &mut ret, 0, en.i + 1) } {
            crate::middle::Stop::At(x) => en = x,
            _ => return out,
        }
    }
}

/// Part 1 and Part 2a (decision 0726's four functions, version 4, step 2): at chunks of 1, 2, 3 and 16 records, in
/// order and at random, each live chunk's sum on Part 1's tree (its place, its first node, its frame depth, its last
/// node's start, its last token's end) and its frames by the frame walk on Part 2a's pushes (`f_find`) are the serial
/// walk's at its first record, and a chunk is refused only where the serial walk stops in it or before.
#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
#[test]
fn part1_gives_each_chunk_its_state() {
    use crate::middle::phases::{LANE_W, L_E, L_NET, L_NODES, L_START};
    let all: Vec<Vec<u8>> = files().into_iter().chain(trees()).collect();
    let (mut chunks, mut frames, mut refusals) = (0usize, 0usize, 0usize);
    for (k, f) in all.iter().enumerate() {
        let buf = padded(f);
        let lx = lex(&buf, f.len());
        if lx.refused || lx.count == 0 {
            continue;
        }
        let types = crate::lex_typed(&buf, f.len(), 16).types;
        let serial = serial_states(&buf, &lx);
        for size in [1, 2, 3, 16] {
            for seed in [0u64, 1] {
                let random = shuffled((k * 13 + size) as u64 * 5 + seed);
                let order: crate::middle::Order<'_> = if seed == 0 { &crate::middle::in_order } else { &random };
                let toks = crate::middle::tokens(&buf, &lx, &types, order);
                let ph = crate::middle::Phases::run(&buf, &lx, &toks, size, order);
                if let Some(c) = ph.refused {
                    assert!(c * size < serial.len(), "file {k}, chunks of {size}: chunk {c} refused past the serial walk's end");
                    refusals += 1;
                    continue;
                }
                for c in 0..ph.chunks() {
                    if ph.place(c) >= crate::middle::STEP_PLACES {
                        continue;
                    }
                    let what = |w: &str| format!("file {k}, chunks of {size}, order {seed}: chunk {c}'s {w}");
                    let (st, e, n, last_start, open) = serial.get(c * size).unwrap_or_else(|| panic!("{}", what("record past the serial walk's end")));
                    let at = &ph.at[LANE_W * c..LANE_W * (c + 1)];
                    assert_eq!(ph.place(c), usize::from(*st), "{}", what("place"));
                    assert_eq!(at[L_NODES], *n, "{}", what("first node"));
                    assert_eq!((at[L_NET] - (1 << 30)) as usize, open.len(), "{}", what("frame depth"));
                    assert_eq!((at[L_START] != u32::MAX).then_some(u64::from(at[L_START])), *last_start, "{}", what("last node's start"));
                    assert_eq!(if at[L_E] != u32::MAX { at[L_E] as usize } else { 0 }, *e, "{}", what("last token's end"));
                    let want: Vec<_> = ph.frame_levels(c).map(|l| open[l as usize - 1]).collect();
                    assert_eq!(ph.frames_at(c), want, "{}", what("frames"));
                    frames += want.len();
                    chunks += 1;
                }
            }
        }
    }
    eprintln!("{} files, chunks of 1, 2, 3 and 16 records, in order and at random: {chunks} chunks' place, first node, frame depth, last start, last token's end and {frames} frames by Part 1 and Part 2a the serial walk's; {refusals} refusals", all.len());
}

/// The device program's trees and arrays (`<ukl/t2_phases.h>`'s `UKL_T2_T*` and `UKL_T2_O_*`) are the layout's
/// (`t2_layout`'s `T_*` and `O_*`), name for name and number for number, and the layout's words lie in order.
#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
#[test]
fn the_device_programs_numbers_are_the_layouts() {
    use crate::layout::*;
    let header = include_str!("../../ukl/lib/ukl/t2_phases.h");
    let defined = |name: &str| -> Option<u32> {
        header.lines().find_map(|l| l.strip_prefix(&format!("#define {name} "))).map(|v| v.trim().trim_end_matches('u').parse().expect("a number"))
    };
    let trees = [("PART1", T_PART1), ("B", T_B), ("Z3", T_Z3), ("BR", T_BR)];
    assert_eq!(trees.len() as u32, LAY_NT);
    for (n, t) in trees {
        assert_eq!(defined(&format!("UKL_T2_T{n}")), Some(t), "tree {n}");
    }
    let arrays = [
        ("AT", O_AT), ("ANTI", O_ANTI), ("OPENS", O_OPENS), ("FRAMES", O_FRAMES), ("KEPT", O_KEPT), ("ZR", O_ZR), ("ZL", O_ZL), ("ZKEY", O_ZKEY), ("ZTABLE", O_ZTABLE),
        ("ZREP", O_ZREP), ("ZSTORED", O_ZSTORED), ("ZKIND", O_ZKIND),
    ];
    assert_eq!(arrays.len() as u32, LAY_NA);
    for (n, x) in arrays {
        assert_eq!(defined(&format!("UKL_T2_O_{n}")), Some(x), "array {n}");
    }
    assert_eq!(defined("UKL_T2_Z_SLOTS"), Some(Z_SLOTS), "16z's table's slots a block");
    assert_eq!((LAY_ROOM, LAY_ARRAYS, LAY_AROOM, LAY_MS, LAY_WIDTHS), (LAY_TREES + 2 * LAY_NT, LAY_TREES + 2 * LAY_NT + 1, LAY_TREES + 2 * LAY_NT + 1 + LAY_NA, LAY_TREES + 2 * LAY_NT + 2 + LAY_NA, LAY_TREES + 2 * LAY_NT + 3 + LAY_NA));
    for (size, recs, most) in [(1, 1, 1), (16, 1000, 3), (64, 123_456, 200)] {
        let at = |k: u32| t2_layout(size, recs, most, k);
        assert!((LAY_TREES..LAY_ROOM).all(|k| at(k) < at(k + 1)), "the trees in order");
        assert!((LAY_ARRAYS..LAY_AROOM).all(|k| at(k) <= at(k + 1)), "the arrays in order");
        assert_eq!(at(LAY_ARRAYS + O_KEPT) % 2, 0, "the kept entries at even words");
    }
    // A block's kept entries: a u64 a row of each side list (the writer's `kept_at`).
    assert_eq!(KEPT_WORDS as usize, 2 * rerail_tape_format::writer16::KEPT_LISTS * rerail_tape_format::writer16::Z as usize);
}

/// Every phase's merge is associative, on random triples (and its unit an identity).
#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
#[test]
fn tier2_phase_merges_are_associative() {
    use crate::middle::phases::{LANE_W, L_END, L_E, L_FO, L_LAST, L_LOW, L_N, L_NET, L_NODES, L_START, lane_cat, lane_unit, part1_merge, part1_unit, STEP_ENDS, STEP_REFUSED};
    use crate::middle::STEP_PLACES;
    const D0: u32 = 1 << 30;
    let mut x = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = |m: u64| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x % m
    };
    for _ in 0..10_000 {
        // Part 1's lanes and its record of a lane a place: each lane's end refused, past the file's end or a place.
        let mut lane = || {
            let mut l = [0u32; LANE_W];
            let net = next(7) as u32 + D0 - 3;
            let low = net.min(D0) - next(3) as u32;
            l[L_END] = match next(10) {
                0 => u32::from(STEP_REFUSED),
                1 => u32::from(STEP_ENDS),
                _ => next(STEP_PLACES as u64) as u32,
            };
            l[L_NODES] = next(9) as u32;
            l[L_NET] = net;
            l[L_LOW] = low;
            l[L_N] = next(4) as u32;
            l[L_LAST] = if l[L_N] == 0 { u32::MAX } else { next(u64::from(l[L_NODES]) + 1) as u32 };
            l[L_FO] = net - low;
            l[L_START] = if next(2) == 0 { u32::MAX } else { next(100) as u32 };
            l[L_E] = if next(2) == 0 { u32::MAX } else { next(100) as u32 };
            l
        };
        let cat = |a: [u32; LANE_W], b: [u32; LANE_W]| {
            let mut o = [0u32; LANE_W];
            lane_cat(a, b, &mut o);
            o
        };
        let unit_at = |p: u32| {
            let mut u = [0u32; LANE_W];
            lane_unit(&mut u, p);
            u
        };
        let (x, y, z) = (lane(), lane(), lane());
        assert_eq!(cat(cat(x, y), z), cat(x, cat(y, z)), "{x:?} {y:?} {z:?}");
        assert_eq!(cat(unit_at(0), x), x);
        assert_eq!(cat(x, unit_at(x[L_END] % STEP_PLACES as u32)), x);
        let mut rec = || -> Vec<u32> { (0..STEP_PLACES).flat_map(|_| lane()).collect() };
        let (ra, rb, rc) = (rec(), rec(), rec());
        let merge = |a: &[u32], b: &[u32]| {
            let mut o = vec![0u32; LANE_W * STEP_PLACES];
            unsafe { part1_merge(a, b, o.as_mut_ptr()) };
            o
        };
        assert_eq!(merge(&merge(&ra, &rb), &rc), merge(&ra, &merge(&rb, &rc)));
        let mut unit = vec![0u32; LANE_W * STEP_PLACES];
        unsafe { part1_unit(unit.as_mut_ptr()) };
        assert_eq!(merge(&unit, &ra), ra);
        assert_eq!(merge(&ra, &unit), ra);
    }
}

/// The lexer's newlines (L2 counts them, L3 puts them at their ranks) make the tape's line index, byte for byte the
/// index of a scan of the source: `\n`, `\r\n` and a lone `\r` at every place about the blocks' and chunks' ends, in
/// chunks of 1 to 3 blocks, in order and at random.
#[test]
fn the_lexers_newlines_are_the_line_index() {
    let mut checked = 0;
    for len in [1usize, 63, 64, 65, 127, 128, 129, 200, 400] {
        for (k, ends) in [&b"\n"[..], b"\r\n", b"\r", b"\n\r"].iter().enumerate() {
            for at in (0..len).step_by(7).chain([len.saturating_sub(1), len.saturating_sub(2)]) {
                // An array of numbers, the terminator in the white space at `at` and every 61 bytes.
                let mut f = b"[".to_vec();
                while f.len() < len {
                    if f.len() % 61 == at % 61 {
                        f.extend_from_slice(ends);
                    } else {
                        f.extend_from_slice(b"1,");
                    }
                }
                f.extend_from_slice(b"1]");
                let want = rerail_tape_format::newlines::index(&f, rerail_tape_format::newlines::Terminators::Newlines);
                let buf = padded(&f);
                for blocks in [1usize, 2, 3] {
                    for seed in 0..2u64 {
                        let random = shuffled(seed + k as u64);
                        let order: crate::tier1::Order<'_> = if seed == 0 { &crate::tier1::in_order } else { &random };
                        let mut got = rerail_tape_format::Vector::new();
                        let typed = crate::lex_count(&buf, f.len(), blocks, order).write(Some(&mut got), order);
                        assert!(got[..] == want[..], "{len} bytes, {ends:?} at {at}, chunks of {blocks}: the index differs");
                        assert_eq!(typed.lexed.starts, lex(&buf, f.len()).starts);
                        checked += 1;
                    }
                }
            }
        }
    }
    eprintln!("{checked} line indexes from the lexer, each the scan's");
}

/// B, the brackets (decision 0726's four functions, version 4): its merge is associative on random triples; at
/// chunks of 1, 2, 3 and 16 records and at random cuts, in order and in random orders, each chunk's levels at its
/// start, read by `b_find` on B's tree from the kinds the chunks pushed, are the serial walk's stack, and the first
/// refusal (`b_run`'s within a chunk, `b_check`'s across) is the serial walk's first closer without its open.
#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
#[test]
fn brackets_give_each_chunk_the_serial_stack() {
    use crate::middle::phases::{B_W, b_check, b_find, b_merge, b_run, b_unit, b_write, tree_of};
    type R = [u32; B_W];
    let merge = |a: &R, b: &R| {
        let mut o = [0u32; B_W];
        unsafe { b_merge(a, b, o.as_mut_ptr()) };
        o
    };
    let unit = {
        let mut u = [0u32; B_W];
        unsafe { b_unit(u.as_mut_ptr()) };
        u
    };
    // The merge, associative.
    let mut x = 0x2545_f491_4f6c_dd1du64;
    let mut next = |m: u64| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x % m) as u32
    };
    for _ in 0..10_000 {
        let mut r = || {
            let bad = if next(4) == 0 { next(1000) } else { u32::MAX };
            let (a, o) = (next(6), next(6));
            [a, o, a + next(3), o + next(3), bad]
        };
        let (a, b, c) = (r(), r(), r());
        assert_eq!(merge(&merge(&a, &b), &c), merge(&a, &merge(&b, &c)), "{a:?} {b:?} {c:?}");
        assert_eq!(merge(&unit, &a), a);
        assert_eq!(merge(&a, &unit), a);
    }
    let cases: [&[u8]; 8] = [b"[1, 2}", b"{\"a\": [1]]", b"]", b"[[[{]]]", b"[[[[[[[[[[1]]]]]]]]]]", b"[{\"a\": [{}, [[], {}]]}, [1, {\"b\": [2]}]]", b"}{", b"[1, [2, [3, [4]]], {\"x\": {\"y\": {}}}] ]"];
    let all: Vec<Vec<u8>> = files().into_iter().chain(trees()).chain(cases.iter().map(|c| c.to_vec())).collect();
    let (mut levels, mut refusals, mut chunks) = (0usize, 0usize, 0usize);
    for (k, f) in all.iter().enumerate() {
        let buf = padded(f);
        let lx = lex(&buf, f.len());
        if lx.refused {
            continue;
        }
        let (n, st) = (lx.count, &lx.starts[..]);
        let kind = |r: usize| crate::middle::phases::b_kind(&buf, st, n, r);
        let opens_at = |r: usize| buf[st[r] as usize] == b'[' || buf[st[r] as usize] == b'{';
        // The serial walk's stack at each record, and its first closer without its open.
        let (mut stack, mut at, mut first) = (Vec::new(), Vec::with_capacity(n + 1), None);
        for r in 0..n {
            at.push(stack.clone());
            let kd = kind(r);
            if kd == u32::MAX || first.is_some() {
                continue;
            }
            if opens_at(r) {
                stack.push(kd);
            } else if stack.pop() != Some(kd) {
                first = Some(r as u32);
            }
        }
        at.push(stack.clone());
        let mut cuts: Vec<Vec<(usize, usize)>> = [1usize, 2, 3, 16].iter().map(|&s| (0..n.div_ceil(s).max(1)).map(|c| (c * s, ((c + 1) * s).min(n))).collect()).collect();
        let mut a = 0;
        let mut rand = Vec::new();
        while a < n || rand.is_empty() {
            let b = (a + 1 + next(20) as usize).min(n);
            rand.push((a, b));
            a = b;
        }
        cuts.push(rand);
        for (ci, cut) in cuts.iter().enumerate() {
            for seed in [0u64, 1] {
                let random = shuffled((k * 7 + ci) as u64 * 5 + seed);
                let order: crate::middle::Order<'_> = if seed == 0 { &crate::middle::in_order } else { &random };
                let outs: Vec<R> = cut
                    .iter()
                    .map(|&(a, b)| {
                        let mut o = [0u32; B_W];
                        unsafe { b_run(&buf, st, n, a, b, o.as_mut_ptr()) };
                        o
                    })
                    .collect();
                let sums = crate::middle::prefix(&outs, unit, order, merge);
                let total = merge(sums.last().unwrap(), outs.last().unwrap());
                let (mut anti, mut opens) = (vec![u32::MAX; total[2] as usize], vec![u32::MAX; total[3] as usize]);
                for c in order(cut.len()) {
                    unsafe { b_write(&buf, st, n, cut[c].0, cut[c].1, &sums[c], &outs[c], anti.as_mut_ptr(), opens.as_mut_ptr()) };
                }
                let words: Vec<u32> = outs.iter().flatten().copied().collect();
                let nodes = tree_of(&words, B_W, |a, b, o| unsafe { b_merge(a, b, o.as_mut_ptr()) });
                let mut refused = total[4];
                for c in 0..cut.len() {
                    let r = b_check(&buf, st, n, cut[c].0, cut[c].1, &sums[c], &outs[c], &nodes, cut.len(), c, &opens);
                    refused = refused.min(r);
                }
                let want = first.unwrap_or(u32::MAX);
                assert_eq!(refused, want, "file {k}, cut {ci}, order {seed}: the first refusal");
                refusals += usize::from(want != u32::MAX);
                // Each chunk's levels at its start, up to the refusal.
                for c in 0..cut.len() {
                    let a = cut[c].0;
                    if a as u32 > want || (a as u32 == want && want != u32::MAX) {
                        break;
                    }
                    let (dc, noc) = (sums[c][1], sums[c][3]);
                    assert_eq!((sums[c][0], dc as usize), (0, at[a].len()), "file {k}, cut {ci}, order {seed}: chunk {c}'s start depth");
                    for l in 1..=dc {
                        let p = b_find(&nodes, cut.len(), c, dc, noc, l);
                        assert!(p != u32::MAX, "file {k}, cut {ci}: chunk {c}'s level {l} found");
                        assert_eq!(opens[p as usize], at[a][l as usize - 1], "file {k}, cut {ci}, order {seed}: chunk {c}'s level {l}");
                        levels += 1;
                    }
                    chunks += 1;
                }
            }
        }
    }
    eprintln!("{} files, chunks of 1, 2, 3 and 16 records and random cuts, in order and at random: {chunks} chunks' {levels} levels the serial stack's, {refusals} refusals the serial ones; the merge associative", all.len());
}
