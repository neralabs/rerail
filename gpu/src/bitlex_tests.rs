//! Bitlex's tiers printed as UKL (decision 0726), on the process's device: each pass's kernels compute what the tier's
//! Rust computes, chunk by chunk.

use crate::lex::{Kept, LEX_BATCH, Lexer, Lexes, Options, PHASES as LEX_PHASES, TOKENS_PHASE as LEX_TOKENS};
#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
use crate::{Pod, kernels::{alloc, launch, program, read}, lex::Lex};

/// JSON's generated programs and constants (`rerail_json_aot`), for the device's passes (`crate::lex`).
fn json() -> crate::lex::Grammar {
    use rerail_json_aot as j;
    crate::lex::Grammar { name: "json", tier1: j::TIER1_UKL, tier2: j::TIER2_UKL, types: j::TYPES, slots: j::SLOTS, bears: &j::BEARS, long: j::LONG, long_sum_words: j::LONG_SUM_WORDS, lane_escaped: j::LANE_ESCAPED, lane_inside: j::LANE_INSIDE, places: j::middle::STEP_PLACES, reach: j::middle::STEP_REACH_MAX }
}

/// JSON's passes on the device with options `o`.
fn lexer(o: Options) -> Lexer {
    Lexer::new(json(), o).unwrap_or_else(|e| panic!("{}: {e}", crate::device::backend()))
}
#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
use rerail_json_aot::layout::{O_ANTI, O_AT, O_FRAMES, O_OPENS};

/// JSON files for tier 1: lists of objects (several chunks), strings with escapes and multibyte text, a byte-order
/// mark, and the refusals (a control byte in a string, bad UTF-8, a string open at the end).
fn files() -> Vec<Vec<u8>> {
    let mut v: Vec<Vec<u8>> = Vec::new();
    let mut f = b"[".to_vec();
    for i in 0..400 {
        f.extend_from_slice(format!("{}{{\"id\": {i}, \"s\": \"a\\\"b\\\\c é中 {}\", \"v\": [1.5e3, true, null, -7]}}", if i == 0 { "" } else { ",\n" }, "x".repeat(i % 70)).as_bytes());
    }
    f.push(b']');
    v.push(f);
    v.push(b"\xef\xbb\xbf{\"a\": [1, 2, {\"b\": \"\\\\\\\\\\\"\"}]}".to_vec());
    v.push(b"[\"a\x01b\"]".to_vec());
    v.push(b"[\"\xc3\x28\"]".to_vec());
    v.push(b"[\"open".to_vec());
    v.push(b"{}".to_vec());
    v.push(b"[1,\r\n2,\r3,\n\r\n4]\r".to_vec());
    // Long tokens (`<ukl/token.h>`: a string past 64 KB), more than a file's first room for them: run again.
    v.push(format!("[{}]", (0..70).map(|i| format!("\"{}\"", "x".repeat(66_000 + i))).collect::<Vec<_>>().join(",")).into_bytes());
    v.push(format!("[{}]", (0..3000).map(|i| format!("\"{}\"", "\\\\".repeat(i % 5))).collect::<Vec<_>>().join(",")).into_bytes());
    v
}

/// Tier 1 and the token pass on the device from the file's bytes alone (`Lex`: `json_t1_carry`, `json_t1_count` and
/// `json_t1_write`, `json_t1_write_g` or `json_t1_write_l` for the writes, `<ukl/lex_run.h>`, and `json_t2_tokens`) are their Rust's: the refusal, and where the file is not
/// refused the records, each type's records and every record's token (`lex_typed`,
/// `middle::tokens`), for the tier 1 cases and the token errors (numbers, words, surrogate pairs, bad escapes), in
/// spans of 1, 3 and 16 blocks.
#[test]
fn json_tier1_as_ukl_is_its_rust() {
    use rerail_json_aot::middle;
    let Some(shared) = crate::shared::get() else {
        eprintln!("no device: tier 1 as UKL did not run");
        return;
    };
    let mut q = crate::device::ComputeQueue::new(&shared.queue);
    // The device's buffers, kept from file to file.
    let mut kept = Kept::default();
    let mut all = files();
    all.push(b"[1, -0, 0.5, 1e9, -12.75E-3, 01, 1., -, 1e, true, false, null, tru, nul, \"\\ud83d\\ude00\", \"\\ud83d\", \"\\ude00\", \"\\u12\", \"\\x\", \"\"]".to_vec());
    all.push(b"{\"k\": 3truex}".to_vec());
    let (mut spans_run, mut records, mut tokens_refused, mut refusals, mut longs) = (0usize, 0usize, 0usize, 0usize, 0usize);
    // Shape 0's WRITE kernels, each.
    for (k, f, write) in all.iter().enumerate().flat_map(|(k, f)| ["write", "write_g", "write_l"].map(move |w| (k, f, w))) {
        let buf = rerail_json_aot::padded(f);
        let n = f.len();
        let off = if f.starts_with(&[0xef, 0xbb, 0xbf]) { 3 } else { 0 };
        let nw = (n - off).div_ceil(64);
        for blocks in [1usize, 3, 16] {
            let lx = lexer(Options { span: blocks, write, ..Options::from_env() });
            let at = |what: &str| format!("{}: file {k}, spans of {blocks}, {}: {what}", crate::device::backend(), lx.kernel(2));
            let lex = lx.lex(&mut q, &mut kept, &buf, n);
            q.flush().await_().unwrap();
            let typed = rerail_json_aot::lex_typed(&buf, n, blocks);
            let (refused, count, typed_count) = lex.said();
            assert_eq!(refused, typed.lexed.refused, "{}", at("the verdict"));
            spans_run += nw.div_ceil(blocks);
            if refused {
                refusals += 1;
                continue;
            }
            assert_eq!(count, typed.lexed.count, "{}", at("the records"));
            if lx.opts.shape == 2 {
                // Each lane block's masks and ranks, from the CPU's records and types.
                let (lb, chunk) = (lx.opts.lane_bytes, crate::device::simd_width() as usize * blocks * 64);
                let nb = (n - off).div_ceil(lb);
                let mut want = vec![0u16; T1_SLOTS * nb];
                let mut ty = vec![usize::MAX; count];
                for (t, list) in typed.types.iter().enumerate() {
                    for &r in list {
                        ty[r as usize] = t;
                    }
                }
                // A record's chunk: its lane block's (the chunks are `chunk` bytes of lane blocks from the source's start
                // past a byte-order mark); a lane block's rank, its first record's among its chunk's.
                // And its first token's (a record of a token-bearing type's, `BEARS`), from the chunk's first.
                let (mut chunk_first, mut was, mut tok, mut chunk_tok) = (0, usize::MAX, 0usize, 0usize);
                for (r, &s) in typed.lexed.starts[..count].iter().enumerate() {
                    let (q, p) = ((s as usize - off) / lb, (s as usize - off) % lb);
                    if q * lb / chunk != was {
                        (chunk_first, was, chunk_tok) = (r, q * lb / chunk, tok);
                    }
                    if want[T1_SLOTS * q] == 0 {
                        want[T1_SLOTS * q + rerail_json_aot::TYPES + 2] = (r - chunk_first) as u16;
                        want[T1_SLOTS * q + rerail_json_aot::TYPES + 4] = (tok - chunk_tok) as u16;
                    }
                    tok += usize::from(ty[r] != usize::MAX && rerail_json_aot::BEARS[ty[r]]);
                    want[T1_SLOTS * q] |= 1 << p;
                    if ty[r] != usize::MAX {
                        want[T1_SLOTS * q + 1 + ty[r]] |= 1 << p;
                    }
                }
                // Its newlines (each line end's last byte: `\n`, or `\r` not before one) and their ranks in its chunk.
                let (nl, nlr) = (rerail_json_aot::TYPES + 1, rerail_json_aot::TYPES + 3);
                let (mut nl_first, mut nl_seen, mut was) = (0, 0usize, usize::MAX);
                for o in off..n {
                    let end = buf[o] == b'\n' || (buf[o] == b'\r' && (o + 1 >= n || buf[o + 1] != b'\n'));
                    if !end {
                        continue;
                    }
                    let (q, p) = ((o - off) / lb, (o - off) % lb);
                    if q * lb / chunk != was {
                        (nl_first, was) = (nl_seen, q * lb / chunk);
                    }
                    if want[T1_SLOTS * q + nl] == 0 {
                        want[T1_SLOTS * q + nlr] = (nl_seen - nl_first) as u16;
                    }
                    want[T1_SLOTS * q + nl] |= 1 << p;
                    nl_seen += 1;
                }
                let got16: Vec<u16> = lex.starts_words((T1_SLOTS * nb).div_ceil(2)).iter().flat_map(|w| [*w as u16, (*w >> 16) as u16]).collect();
                for q in 0..nb {
                    // (A block with no record: its rank is its chunk's records before it, not checked here.)
                    let (g, w) = (&got16[T1_SLOTS * q..T1_SLOTS * q + nl + 1], &want[T1_SLOTS * q..T1_SLOTS * q + nl + 1]);
                    assert_eq!(g, w, "{}", at(&format!("lane block {q}'s masks")));
                    if want[T1_SLOTS * q] != 0 {
                        assert_eq!(got16[T1_SLOTS * q + rerail_json_aot::TYPES + 2], want[T1_SLOTS * q + rerail_json_aot::TYPES + 2], "{}", at(&format!("lane block {q}'s rank")));
                        assert_eq!(got16[T1_SLOTS * q + rerail_json_aot::TYPES + 4], want[T1_SLOTS * q + rerail_json_aot::TYPES + 4], "{}", at(&format!("lane block {q}'s tokens' rank")));
                    }
                    if want[T1_SLOTS * q + nl] != 0 {
                        assert_eq!(got16[T1_SLOTS * q + nlr], want[T1_SLOTS * q + nlr], "{}", at(&format!("lane block {q}'s newlines' rank")));
                    }
                }
            } else {
                let starts: Vec<u32> = lex.starts_words(count + 3);
                assert!(starts == typed.lexed.starts, "{}", at("the records' starts"));
                let lists: Vec<u32> = lex.types_words(typed_count);
                assert!(lists == typed.types.concat(), "{}", at("each type's records"));
            }
            let want = middle::tokens(&buf, &typed.lexed, &typed.types, &middle::in_order);
            let got = lex.tokens(count, &typed.lexed.starts, &typed.types);
            longs += lex.long_tokens();
            for (r, w) in want.iter().enumerate() {
                assert_eq!(got[r], [w.end, w.kind, w.nodes, w.last, w.err], "{}", at(&format!("record {r}'s token")));
                tokens_refused += usize::from(w.err != middle::NONE);
            }
            records += count;
        }
    }
    assert!(longs >= 70, "the long tokens stored whole ({longs})");
    // A file past its long tokens' room (its records' room tight, so its long tokens' the least) runs again, and its
    // tokens are the CPU's.
    let mut tight = Kept::tight();
    let f = all.iter().find(|f| f.len() > 4_000_000).expect("the long tokens' file");
    let (buf, n) = (rerail_json_aot::padded(f), f.len());
    let lex = lexer(Options { span: 16, ..Options::from_env() }).lex(&mut q, &mut tight, &buf, n);
    assert!(tight.bails.iter().any(|b| b.0 == "the long tokens"), "{}: a file past its long tokens' room ran again: {:?}", crate::device::backend(), tight.bails);
    let typed = rerail_json_aot::lex_typed(&buf, n, 16);
    let want = middle::tokens(&buf, &typed.lexed, &typed.types, &middle::in_order);
    let got = lex.tokens(typed.lexed.count, &typed.lexed.starts, &typed.types);
    assert!(want.iter().zip(&got).all(|(w, g)| *g == [w.end, w.kind, w.nodes, w.last, w.err]), "the long tokens' file's tokens");
    eprintln!("{}: tier 1 and the token pass from the bytes, {spans_run} spans of 1, 3 and 16 blocks ({refusals} runs refused); {records} records, their types and their tokens ({tokens_refused} refused) lex_typed's and tokens'", crate::device::backend());
}

#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
/// Timings of tier 2 as phases on the device against the CPU's tiers, on a synthetic file of about 2 MB (objects with
/// strings, numbers, booleans and arrays, a nest every 50th), warm, the best of 5: tier 1 (`lex`), the token pass,
/// tier 2's serial walk into the writer (`parse_lexed`), its finish, and `z_of`, on the CPU; the device's GPU time
/// (its clock: `gpu_seconds_awaited`) for tier 1 and for tier 2 with 16z, in chunks of 16, 64 and 256 records. Run by name:
/// `--ignored json_tier2_timings`.
#[test]
#[ignore]
fn json_tier2_timings() {
    use rerail_json_aot::middle;
    let Some(shared) = crate::shared::get() else { return };
    let mut q = crate::device::ComputeQueue::new(&shared.queue);
    // The device's buffers, kept from file to file.
    let mut kept = Kept::default();
    let p = tier2_program().unwrap();
    let p1 = tier1_program().unwrap();
    let lang = json_lang();
    let f = json_of(2 << 20, 0);
    let n = f.len();
    let buf = rerail_json_aot::padded(&f);
    let best = |run: &mut dyn FnMut()| {
        let mut b = std::time::Duration::MAX;
        for _ in 0..5 {
            let t = std::time::Instant::now();
            run();
            b = b.min(t.elapsed());
        }
        b
    };
    let lx = rerail_json_aot::lex(&buf, n);
    let t1 = best(&mut || drop(std::hint::black_box(rerail_json_aot::lex(&buf, n))));
    let types = rerail_json_aot::lex_typed(&buf, n, 16).types;
    let tt = best(&mut || drop(std::hint::black_box(middle::tokens(&buf, &lx, &types, &middle::in_order))));
    let mut want = Vec::new();
    let t2 = best(&mut || {
        let mut w = json_writer(&lang, &f);
        rerail_json_aot::parse_lexed(&buf, &lx, &mut w).unwrap();
        std::hint::black_box(&w);
    });
    let mut tf = std::time::Duration::MAX;
    for _ in 0..3 {
        let mut w = json_writer(&lang, &f);
        rerail_json_aot::parse_lexed(&buf, &lx, &mut w).unwrap();
        let t = std::time::Instant::now();
        want = w.finish().unwrap().tape.as_bytes().to_vec();
        tf = tf.min(t.elapsed());
    }
    let want_z = phases_z(&lang, &f).expect("the 16z tape by phases");
    let tz = best(&mut || drop(std::hint::black_box(rerail_tape_format::f16::z_of(&want, &rerail_tape_format::f16::lz4_greedy).unwrap())));
    eprintln!("{}: {n} bytes, {} records, a tape of {} bytes, 16z {} bytes", crate::device::backend(), lx.count, want.len(), want_z.len());
    eprintln!("CPU, one thread: tier 1 {t1:?}, the token pass {tt:?}, tier 2 serial {t2:?}, its finish {tf:?}, z_of {tz:?}");
    // The fair CPU paths, each its writer kept from round to round and its tape given back (`recycle`), as
    // `three_parsers_phase_by_phase` runs them: the lean parser (stage 1 and the walk) giving its events to format
    // 16's writer, and Bitlex's whole CPU path (tier 1, tier 2), each to 16 and to 16z.
    #[cfg(target_arch = "aarch64")]
    {
        use rerail_tape_format::f16::{Lang, Writer};
        use rerail_tape_format::tape::{CodeTable, Entry};
        let kinds = rerail_json_lean::Kinds { document: 1, object: 2, pair: 3, array: 4, string: 5, string_content: 6, escape_sequence: 7, number: 8, true_: 9, false_: 10, null: 11, comment: 12, key_field: 1, value_field: 2 };
        let mut lp = rerail_json_lean::Parser::new();
        let codes = lp.events(&f, &kinds, &mut |_| {}).expect("the lean parser parses it");
        let entry = |&(kind, field, in_value): &(u16, u16, bool)| Entry { kind, field, flags: 0, alias: None, classes: if in_value { vec![13] } else { vec![] } };
        let theirs = Lang::new(CodeTable::new(codes.iter().map(entry).collect()), rerail_json_aot::WIDTHS, 1).expect("the lean parser's language");
        let numbers: Vec<u32> = codes.iter().map(|c| theirs.number(&entry(c)).expect("numbered")).collect();
        let nodes = n / 2 + 16;
        let mut w = Writer::empty();
        let mut sizes = (0usize, 0usize);
        let mut lean = |z: bool| {
            w.begin(&rerail_tape_format::f16::Document::new(&theirs, &f, 0, z, true, nodes), rerail_tape_format::newlines::Terminators::Newlines);
            lp.events(&f, &kinds, &mut |words| {
                for e in words.as_chunks::<3>().0 {
                    let number = numbers[(e[0] >> 8) as usize];
                    match e[0] & 0xff {
                        rerail_simdjson::EV_OPEN => _ = w.open(number, u64::from(e[1])),
                        rerail_simdjson::EV_LEAF => _ = w.leaf(number, u64::from(e[1]), u64::from(e[2])),
                        _ => w.close(u64::from(e[1])),
                    }
                }
                w.commit();
            })
            .expect("parses");
            let t = w.finish().expect("finishes");
            if z { sizes.1 = t.tape.as_bytes().len() } else { sizes.0 = t.tape.as_bytes().len() }
            w.recycle(std::hint::black_box(t).tape);
        };
        let l16 = best(&mut || lean(false));
        let l16z = best(&mut || lean(true));
        let mut w = Writer::empty();
        let mut bitlex = |z: bool| {
            w.begin(&rerail_tape_format::f16::Document::new(&lang, &f, 0, z, true, nodes), rerail_tape_format::newlines::Terminators::Newlines);
            rerail_json_aot::parse(&buf, n, &mut w).expect("parses");
            let t = w.finish().expect("finishes");
            w.recycle(std::hint::black_box(t).tape);
        };
        let b16 = best(&mut || bitlex(false));
        let b16z = best(&mut || bitlex(true));
        eprintln!("CPU, one thread, writer kept: the lean parser to 16 {l16:?} ({} bytes), to 16z {l16z:?} ({} bytes); Bitlex's tiers to 16 {b16:?}, to 16z {b16z:?}", sizes.0, sizes.1);
    }
    // `RERAIL_T2_PHASE_TIMES`: each phase's GPU time, a command buffer a phase (the old program's switch too).
    let timed = std::env::var_os("RERAIL_T2_PHASE_TIMES").is_some();
    for size in [16usize, 64, 256] {
        let (mut lexing, mut chain, mut wall) = (f64::MAX, f64::MAX, std::time::Duration::MAX);
        // Each step's wall, the best round's: tier 1 (the upload, its launches and the wait), tier 2's host part (its
        // rooms laid, the writer's region handed over), tier 2 and 16z (their launches and the wait), the tapes read.
        let mut steps = [std::time::Duration::MAX; 4];
        let mut first = std::time::Duration::ZERO;
        let made = kept.made;
        // The writer kept too, its tape given back each round (`recycle`).
        let mut m = rerail_tape_format::f16::Writer::empty();
        for round in 0..5 {
            m.begin(&rerail_tape_format::f16::Document::new(&lang, &f, 0, false, true, f.len() / 2 + 16), rerail_tape_format::newlines::Terminators::Newlines);
            let (g0, t) = (crate::device::gpu_seconds_awaited(), std::time::Instant::now());
            let lex = Lex::go(&mut q, &mut kept, p1, p, &buf, n, t1_span());
            let (gl, tl) = (crate::device::gpu_seconds_awaited(), t.elapsed());
            let phs = Phs::lay(&mut kept, &[&lex], size, std::slice::from_mut(&mut m));
            let tp = t.elapsed();
            let mut each = [0f64; Ph::PHASES as usize];
            for phase in 0..Ph::PHASES {
                let g = crate::device::gpu_seconds_awaited();
                phs.launch(&mut q, p, phase);
                q.memory_barrier();
                if timed {
                    q.flush().await_().unwrap();
                    each[phase as usize] = crate::device::gpu_seconds_awaited() - g;
                }
            }
            q.flush().await_().unwrap();
            let (g1, tr) = (crate::device::gpu_seconds_awaited(), t.elapsed());
            if timed {
                let groups: Vec<String> = PHASE_GROUPS.iter().map(|&(name, a, b)| format!("{name} {:.2}", each[a..b].iter().sum::<f64>() * 1e3)).collect();
                eprintln!("  round {round}, each phase's GPU ms (a command buffer a phase): {}", groups.join(", "));
            }
            let ph = &phs.files[0];
            assert_eq!(ph.verdict(), (0, 1), "chunks of {size}: the failure and the finish");
            let zb = ph.z();
            let done = ph.tape(&mut m);
            let tz = t.elapsed();
            if round == 0 {
                first = tz;
            }
            wall = wall.min(tz);
            for (k, d) in [tl, tp - tl, tr - tp, tz - tr].into_iter().enumerate() {
                steps[k] = steps[k].min(d);
            }
            assert!(zb == want_z, "chunks of {size}: the 16z tape");
            assert!(done.tape.as_bytes() == &want[..], "chunks of {size}: the tape");
            m.recycle(done.tape);
            (lexing, chain) = (lexing.min(gl - g0), chain.min(g1 - gl));
        }
        eprintln!("{}, {} groups, chunks of {size} records: tier 1 and the token pass {:.2} ms GPU ({} launches), tier 2 to the finished tape and 16z {:.2} ms GPU ({} launches), all {:.2} ms", crate::device::backend(), groups(), lexing * 1e3, LEX_PHASES, chain * 1e3, Ph::PHASES, (lexing + chain) * 1e3);
        eprintln!("  wall: the first round {first:?} (buffers made: {}), the best {wall:?}: tier 1 {:?}, tier 2's host part {:?}, tier 2 and 16z {:?}, the tapes read {:?}; buffers held {} MB", kept.made - made, steps[0], steps[1], steps[2], steps[3], kept.held() >> 20);
    }
}

#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
/// The program's phases (`<ukl/t2_phases.h>`'s numbers) by the page's names: each name's first and past-last phase.
const PHASE_GROUPS: [(&str, usize, usize); 9] = [("B", 0, 2), ("Part 1", 2, 3), ("Part 2a", 3, 4), ("Part 2b", 4, 5), ("Part 2c", 5, 6), ("F1", 6, 7), ("F2 + Z1", 7, 8), ("Z2", 8, 9), ("16z", 9, 12)];

/// The masks' shape's 16-bit words a lane block (`bitlex_lex_rust`'s `w::put_mask`): its records', each type's and
/// its newlines' masks, its first record's and first newline's ranks in its chunk.
const T1_SLOTS: usize = rerail_json_aot::SLOTS;

/// Tier 1's warp passes (`stage1_sum_w`, `stage1_from_w`) at each lane's width (`w16`, `w32`, `w64`) with the CPU's
/// warp of one lane are its passes: each chunk's ends and counts, and its records, types, verdict and end,
/// `stage1_sum`'s and `stage1_from`'s. The files cross the lanes' blocks with escapes, strings and UTF-8 sequences (one
/// of them broken: refused).
#[test]
fn json_tier1_warp_of_one_lane_is_its_passes() {
    use rerail_json_aot::{Carries, LANES, SUM_K, TYPES};
    let utf8 = format!("[{}]", (0..200).map(|k| format!("\"{}\u{e9}\u{1d11e}\\\"{}\"", "x".repeat(k % 7), "\u{20ac}".repeat(k % 3))).collect::<Vec<_>>().join(","));
    let mut broken = utf8.clone().into_bytes();
    broken[301] = 0xc3;
    broken[302] = 0x28;
    let files = [json_of(300_000, 7), br#"{"a\\":"x\"y", "b" : [1, 2.5e3, true, null, "\\\\"]}"#.to_vec(), utf8.into_bytes(), broken];
    macro_rules! at {
        ($w:ident) => {
            for (k, f) in files.iter().enumerate() {
                let buf = rerail_json_aot::padded(f);
                let n = f.len();
                for blocks in [1usize, 3, 256] {
                    let chunks = n.div_ceil(64).div_ceil(blocks);
                    for c in 0..chunks {
                        let (from, to) = (c * blocks, c * blocks + blocks);
                        let (mut a, mut b) = ([0usize; LANES * SUM_K], [0usize; LANES * SUM_K]);
                        // SAFETY: a padded source; the warp of one lane its only lane.
                        let (ea, eb) = unsafe { (rerail_json_aot::stage1_sum_best(&buf, n, from, to, &mut a), rerail_json_aot::$w::stage1_sum_w(&buf, n, from, to, 0, &mut b)) };
                        assert!(ea == eb && a == b, "{}: file {k}, blocks {blocks}, chunk {c}: pass 1", stringify!($w));
                        // SAFETY: as pass 1's.
                        let ec = unsafe { rerail_json_aot::$w::stage1_carry_w(&buf, n, from, to, 0) };
                        assert!(ec == ea, "{}: file {k}, blocks {blocks}, chunk {c}: the carries' pass", stringify!($w));
                        for l in 0..LANES {
                            let e = rerail_json_aot::lane_carries(l);
                            let room = 64 * blocks + 64;
                            let (mut sa, mut sb) = (vec![0u32; room], vec![0u32; room]);
                            let (mut ta, mut tb) = (vec![0u32; TYPES * room], vec![0u32; TYPES * room]);
                            let pa: [*mut u32; TYPES] = core::array::from_fn(|t| ta[t * room..].as_mut_ptr());
                            let pb: [*mut u32; TYPES] = core::array::from_fn(|t| tb[t * room..].as_mut_ptr());
                            let (mut ata, mut atb) = ([0usize; TYPES + 2], [0usize; TYPES + 2]);
                            // The tokens: a word no token holds, where the pass writes none.
                            let mut tk = vec![0x5a5a_5a5au32; room];
                            // SAFETY: each list has room for a chunk's records.
                            let (ra, rb): ((bool, Carries), (bool, Carries)) = unsafe {
                                (
                                    rerail_json_aot::stage1_from_best(&buf, n, from, to, e, &mut ata, sa.as_mut_ptr(), pa, true, core::ptr::null_mut(), [0; 4]),
                                    rerail_json_aot::$w::stage1_from_w(&buf, n, from, to, 0, e, &mut atb, sb.as_mut_ptr(), pb, true, core::ptr::null_mut(), [0; 4], tk.as_mut_ptr(), 0),
                                )
                            };
                            assert!(ra == rb && ata == atb && sa == sb && ta == tb, "{}: file {k}, blocks {blocks}, chunk {c}, lane {l}: pass 2", stringify!($w));
                            // Each record no type takes its token none (`Token::NOT`'s words), every typed one's untouched.
                            let typed: std::collections::HashSet<u32> = (0..TYPES).flat_map(|t| tb[t * room..t * room + atb[1 + t]].iter().copied()).collect();
                            for r in 0..atb[0] {
                                let want = if typed.contains(&(r as u32)) { 0x5a5a_5a5a } else { rerail_simd8::token::NO_TOKEN };
                                assert!(tk[r] == want, "{}: file {k}, chunk {c}, lane {l}: record {r}'s token", stringify!($w));
                            }
                        }
                    }
                }
            }
        };
    }
    at!(w16);
    at!(w32);
    at!(w64);
    // The broken file is refused (its chunk's verdict at every width the passes').
    assert!(rerail_json_aot::lex_typed(&rerail_json_aot::padded(&files[3]), files[3].len(), 16).lexed.refused, "the broken UTF-8 refused");
}

/// Tier 1 alone (`T1_KERNELS`) on a batch of files of 2 MB at once
/// (`RERAIL_T1_FILES`, 128 by default), against the CPU's tier 1 (`lex_typed`, chunks of 16 blocks: the records and
/// each type's) on every core, a file a thread at a time. Every file's records and types the CPU's. The device's
/// rooms sized by a first round; then the best of 3 rounds of each: wall (the device's split into the sources'
/// upload and the launches), the device's GPU time, and MB/s. Run by name: `--ignored json_tier1_batch_timings`.
#[test]
#[ignore]
fn json_tier1_batch_timings() {
    let Some(shared) = crate::shared::get() else { return };
    let mut q = crate::device::ComputeQueue::new(&shared.queue);
    let lx = lexer(Options::from_env());
    let count: usize = std::env::var("RERAIL_T1_FILES").ok().and_then(|v| v.parse().ok()).unwrap_or(128);
    let fs: Vec<Vec<u8>> = (0..count).map(|k| json_of(2 << 20, 1000 * k)).collect();
    let inputs: Vec<Vec<u8>> = fs.iter().map(|f| rerail_json_aot::padded(f)).collect();
    let total: usize = fs.iter().map(Vec::len).sum();
    let mbs = |secs: f64| total as f64 / secs / 1e6;
    let cores = std::thread::available_parallelism().map_or(8, |n| n.get());
    let kernels: Vec<_> = (0..3).map(|p| lx.kernel(p).to_string()).collect();
    let most: Vec<_> = kernels.iter().map(|k| lx.tier1().function(k).unwrap().max_threads_per_group()).collect();
    eprintln!("{}: {count} files, {} MB; {kernels:?} at most {most:?} threads a group; the CPU's {cores} threads", crate::device::backend(), total >> 20);

    // The CPU: every core, a file a thread at a time; the first round not counted.
    let mut cpu = f64::MAX;
    for round in 0..4 {
        let next = std::sync::atomic::AtomicUsize::new(0);
        let t = std::time::Instant::now();
        std::thread::scope(|sc| {
            for _ in 0..cores.min(count) {
                let (next, fs, inputs) = (&next, &fs, &inputs);
                sc.spawn(move || {
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if i >= count {
                            break;
                        }
                        std::hint::black_box(rerail_json_aot::lex_typed(&inputs[i], fs[i].len(), LEX_BLOCKS));
                    }
                });
            }
        });
        if round > 0 {
            cpu = cpu.min(t.elapsed().as_secs_f64());
        }
    }

    // The device: one batch, each launch every file's (`device_rounds`).
    let mut kept = Kept::default();
    let Rounds { wall, up, gpu, phases, all, .. } = device_rounds(&mut q, &lx, &mut kept, &fs, &inputs);

    let names = if lx.opts.shape == 2 { ["CARRY", "WRITE_G", "BASES", "TOKENS", "LONG", "B COUNT", "B CHECK", "P1 WALK", "P1 SUM"] } else { ["CARRY", "COUNT", "WRITE", "TOKENS", "LONG", "B COUNT", "B CHECK", "P1 WALK", "P1 SUM"] };
    eprintln!("  the device's launches apart (shape {}): {} (GPU), {:.2} ms in all", lx.opts.shape, (0..LEX_PHASES as usize).map(|k| format!("{} {:.2} ms", names[k], 1e3 * phases[k])).collect::<Vec<_>>().join(", "), 1e3 * phases.iter().sum::<f64>());
    // What WRITE writes: the records, their types' numbers, their tokens' none (4, 4 and 20 bytes each).
    let (rec, typed) = all.files.iter().fold((0usize, 0usize), |(r, t), l| {
        let (_, n, ty) = l.said();
        (r + n, t + ty)
    });
    eprintln!("  {rec} records, {typed} typed: {:.0} MB of records and types, {:.0} MB of tokens", (4 * (rec + typed)) as f64 / 1e6, (8 * rec) as f64 / 1e6);
    // Every file's records and types the CPU's.
    for (i, l) in all.files.iter().enumerate() {
        let want = rerail_json_aot::lex_typed(&inputs[i], fs[i].len(), LEX_BLOCKS);
        let (refused, n, typed) = l.said();
        assert!(!refused && n == want.lexed.count, "file {i}: {n} records, the CPU's {}", want.lexed.count);
        if lx.opts.shape == 2 {
            continue;
        }
        assert!(l.starts_words(n) == want.lexed.starts[..n], "file {i}: the records' starts");
        let types: Vec<u32> = want.types.concat();
        assert!(typed == types.len() && l.types_words(typed) == types, "file {i}: the types' records");
    }
    eprintln!("  the device: wall {:.2} ms ({:.0} MB/s): the sources' upload {:.2} ms, the launches {:.2} ms; GPU {:.2} ms ({:.0} MB/s); buffers held {} MB", 1e3 * wall, mbs(wall), 1e3 * up, 1e3 * (wall - up), 1e3 * gpu, mbs(gpu), kept.bytes >> 20);
    eprintln!("  the CPU's {cores} threads: {:.2} ms ({:.0} MB/s)", 1e3 * cpu, mbs(cpu));
    eprintln!("  every file's records and types the CPU's");
}

/// The device's best of 3 rounds (after one that sizes the rooms) of tier 1 and the token pass over the files `fs`
/// (`inputs` padded) in one batch, each launch every file's and its own command buffer, to time it apart.
struct Rounds {
    wall: f64,
    up: f64,
    gpu: f64,
    /// Each launch's GPU seconds: tier 1's three, the token pass and the long pass.
    phases: [f64; LEX_PHASES as usize],
    /// The token pass and the long pass launched at once (no barrier between them): their GPU seconds together.
    both: f64,
    all: Lexes,
}

fn device_rounds(q: &mut crate::device::ComputeQueue, lx: &Lexer, kept: &mut Kept, fs: &[Vec<u8>], inputs: &[Vec<u8>]) -> Rounds {
    // A first round sizes the rooms (a file past its room runs the batch again with what it says it needs).
    q.set_concurrent(true);
    let mut rooms: Vec<usize> = fs.iter().map(|f| kept.records_room(f.len())).collect();
    let (mut wall, mut up, mut gpu) = (f64::MAX, f64::MAX, f64::MAX);
    let mut phases = [f64::MAX; LEX_PHASES as usize];
    let mut both = f64::MAX;
    let mut round = 0;
    let all = loop {
        let specs: Vec<(&[u8], usize, usize)> = inputs.iter().zip(fs).zip(&rooms).map(|((b, f), &r)| (&b[..], f.len(), r)).collect();
        let (g0, t) = (crate::device::gpu_seconds_awaited(), std::time::Instant::now());
        let all: Lexes = lx.lay(kept, LEX_BATCH, &specs);
        let laid = t.elapsed().as_secs_f64();
        // Odd rounds time each launch apart; even ones the token pass and the long pass at once.
        let mut each = [0.0; LEX_PHASES as usize];
        let apart = round % 2 == 1;
        let mut together = f64::MAX;
        for (phase, slot) in each.iter_mut().enumerate().take(LEX_PHASES as usize) {
            let g = crate::device::gpu_seconds_awaited();
            all.launch(q, lx, phase as u32);
            if !apart && phase == LEX_TOKENS as usize {
                continue;
            }
            q.flush().await_().unwrap();
            *slot = crate::device::gpu_seconds_awaited() - g;
            if !apart && phase == LEX_TOKENS as usize + 1 {
                together = *slot;
            }
        }
        let (w, g) = (t.elapsed().as_secs_f64(), crate::device::gpu_seconds_awaited() - g0);
        let mut again = false;
        for (i, l) in all.files.iter().enumerate() {
            if let Some(need) = l.done(kept) {
                rooms[i] = need;
                again = true;
            }
        }
        if again {
            continue;
        }
        if round > 0 {
            if apart {
                phases = core::array::from_fn(|k| phases[k].min(each[k]));
            } else {
                (wall, up, gpu) = (wall.min(w), up.min(laid), gpu.min(g));
                both = both.min(together);
            }
        }
        round += 1;
        if round == 5 {
            break all;
        }
    };
    q.set_concurrent(false);
    Rounds { wall, up, gpu, phases, both, all }
}

/// The token pass's pathological inputs, each about `RERAIL_PATH_MB` MB (2 where unset; `RERAIL_PATH_CASES` a
/// comma-separated list of the cases' names, every case where unset): one string, strings of 1 MB, strings of escapes
/// and of `\u` escapes, one number, numbers of 1 MB, an object of 1 MB keys and values, deep nests, white space,
/// and the batch's ordinary JSON beside them. Each case's records and tokens the CPU's first; then its tier 1 and
/// token pass timed apart (`device_rounds`), MB/s by its GPU time. Run by name, a size at a time from small: a walk
/// of one long token is one thread's.
#[test]
#[ignore]
fn json_tier1_pathological() {
    use rerail_json_aot::middle;
    let Some(shared) = crate::shared::get() else { return };
    let mut q = crate::device::ComputeQueue::new(&shared.queue);
    let lx = lexer(Options::from_env());
    let mb: usize = std::env::var("RERAIL_PATH_MB").ok().and_then(|v| v.parse().ok()).unwrap_or(2);
    let want_cases: Option<Vec<String>> = std::env::var("RERAIL_PATH_CASES").ok().map(|v| v.split(',').map(str::to_string).collect());
    let n = mb << 20;
    // `count` items `item(k)` joined by `sep` between `open` and `close`, as many as reach `n` bytes.
    let fill = |open: &str, close: &str, sep: &str, item: &dyn Fn(usize) -> String| {
        let mut f = open.as_bytes().to_vec();
        let mut k = 0;
        while f.len() < n {
            if k > 0 {
                f.extend_from_slice(sep.as_bytes());
            }
            f.extend_from_slice(item(k).as_bytes());
            k += 1;
        }
        f.extend_from_slice(close.as_bytes());
        f
    };
    let letters = |len: usize, seed: usize| (0..len).map(|i| (b'a' + ((i * 7 + seed) % 26) as u8) as char).collect::<String>();
    let digits = |len: usize| (0..len).map(|i| (b'0' + (i % 10) as u8) as char).collect::<String>();
    let mib = 1 << 20;
    let cases: Vec<(&str, Vec<u8>)> = vec![
        ("ordinary", json_of(n, 0)),
        ("one_string", format!("\"{}\"", letters(n, 0)).into_bytes()),
        ("strings_1mb", fill("[", "]", ",", &|k| format!("\"{}\"", letters(mib, k)))),
        ("strings_64kb", fill("[", "]", ",", &|k| format!("\"{}\"", letters(64 << 10, k)))),
        ("strings_4kb", fill("[", "]", ",", &|k| format!("\"{}\"", letters(4 << 10, k)))),
        ("strings_512b", fill("[", "]", ",", &|k| format!("\"{}\"", letters(512, k)))),
        ("strings_128b", fill("[", "]", ",", &|k| format!("\"{}\"", letters(128, k)))),
        ("escapes_1mb", fill("[", "]", ",", &|k| format!("\"{}\"", "ab\\n".repeat((mib / 4) + k % 2)))),
        ("unicode_1mb", fill("[", "]", ",", &|_| format!("\"{}\"", "\\u00e9x".repeat(mib / 7)))),
        ("one_number", format!("-1.{}e+5", digits(n)).into_bytes()),
        ("numbers_1mb", fill("[", "]", ",", &|_| format!("1{}.5", digits(mib)))),
        ("keys_values_1mb", fill("{", "}", ",", &|k| format!("\"{}\": \"{}\"", letters(mib, k), letters(mib, k + 1)))),
        ("deep_nest", format!("{}1{}", "[".repeat(n / 2), "]".repeat(n / 2)).into_bytes()),
        ("white_space", format!("{}1{}", " ".repeat(n / 2), "\n".repeat(n / 2)).into_bytes()),
        ("short_strings", fill("[", "]", ",", &|k| format!("\"{}\"", letters(1 + k % 8, k)))),
    ];
    eprintln!("{}: the pathological cases, about {mb} MB each", crate::device::backend());
    for (name, f) in cases {
        if want_cases.as_ref().is_some_and(|w| !w.iter().any(|c| c == name)) {
            continue;
        }
        let input = rerail_json_aot::padded(&f);
        // Its records and tokens the CPU's.
        let mut kept = Kept::default();
        let typed = rerail_json_aot::lex_typed(&input, f.len(), LEX_BLOCKS);
        let lex = lx.lex(&mut q, &mut kept, &input, f.len());
        let (refused, count, _) = lex.said();
        assert!(!refused && !typed.lexed.refused && count == typed.lexed.count, "{name}: refused {refused}, {count} records, the CPU's {}", typed.lexed.count);
        let want = middle::tokens(&input, &typed.lexed, &typed.types, &middle::in_order);
        let got = lex.tokens(count, &typed.lexed.starts, &typed.types);
        for (r, w) in want.iter().enumerate() {
            assert_eq!(got[r], [w.end, w.kind, w.nodes, w.last, w.err], "{name}: record {r}'s token");
        }
        let longs = lex.long_tokens();
        // Tier 2's refusal and Part 1's file total (its nodes), read before the timed rounds lay their own runs.
        let places = rerail_json_aot::middle::STEP_PLACES;
        let t2_refused = lex.b_refusal().is_some() || lex.p1_err(crate::device::simd_width() as usize, places).is_some();
        let nodes = lex.p1_sum(count.div_ceil(lx.opts.run).div_ceil(crate::device::simd_width() as usize).max(1), places)[1] as usize;
        let (fs, inputs) = (vec![f], vec![input]);
        let Rounds { gpu, phases, both, .. } = device_rounds(&mut q, &lx, &mut kept, &fs, &inputs);
        let mbs = |secs: f64| fs[0].len() as f64 / secs / 1e6;
        eprintln!(
            "  {name:16} {:6.1} MB, {count:9} records, {longs:5} long: CARRY {:7.2} WRITE_G {:7.2} BASES {:6.2} TOKENS {:8.2} LONG {:8.2} ms, at once {:8.2} ms; B {:6.2} {:6.2} ms; P1 {:6.2} {:6.2} ms; GPU {:8.2} ms ({:6.0} MB/s; the token pass {:6.0} MB/s)",
            fs[0].len() as f64 / 1e6,
            1e3 * phases[0],
            1e3 * phases[1],
            1e3 * phases[2],
            1e3 * phases[3],
            1e3 * phases[4],
            1e3 * both,
            1e3 * phases[5],
            1e3 * phases[6],
            1e3 * phases[7],
            1e3 * phases[8],
            1e3 * gpu,
            mbs(gpu),
            mbs(phases[3])
        );
        // The rest of tier 2 to the finished tape, then 16z, on the device: the blocks made, Part 2b and 2c, F1,
        // F2 + Z1, Z2, ZKEY, ZSTORE, ZPLACE; each phase's GPU time (a command buffer a phase), the best of three
        // rounds. The tape is the serial walk's.
        if t2_refused {
            eprintln!("  {name:16} tier 2 refused it");
            continue;
        }
        let lang = json_lang();
        let structural = std::env::var_os("RERAIL_P2_STRUCT").is_some();
        let mut best = [f64::MAX; 10];
        let (mut sizes, mut checked) = ((0usize, 0usize), false);
        // The scratch's room for side entries: a guess, then a run's count where it ran past it; the faults' room a
        // guess, then one a node where the finish found it short (F2's failures 4 and 5).
        let (mut room, mut faults, mut rounds, mut memory) = (nodes / 128 + 1024, nodes / 1024 + 64, 0, (0usize, 0usize, 0usize));
        while rounds < 3 {
            let mut mw = json_device_writer(&lang, &fs[0]);
            mw.reserve_middle(nodes.max(1), (1024 + 1) * 3 + 1, room, faults);
            mw.final_as_written();
            mw.reserve_device_finish(nodes.max(1), room, faults);
            let len = mw.device_region_len();
            let wt = kept.get("Part 2's region", len);
            // SAFETY: the buffer holds `len` bytes; no launch runs while the host writes it.
            mw.device_region_into(unsafe { std::slice::from_raw_parts_mut(wt.contents().cast::<u8>(), len) });
            let blocks = nodes.div_ceil(1024).max(1) as u32;
            let kb = rerail_tape_format::writer16::kept_bytes(blocks, room as u32);
            let aux = kept.get("Part 2's scratch", kb);
            // SAFETY: the buffer holds `kb` bytes; no launch runs while the host writes it.
            unsafe { rerail_tape_format::writer16::kept_init(aux.contents().cast::<u8>(), blocks, room as u32) };
            let rows = kept.get("Part 2's row", 12);
            // SAFETY: no launch runs on these buffers while the test writes or reads them, and no other slice of them is live.
            unsafe { crate::lex::words_of(&rows, 3).copy_from_slice(&[0, 0, nodes as u32]) };
            let fin = lx.fin_lay(&mut kept, nodes.div_ceil(1024), len);
            let mut times = [0f64; 10];
            for (k, b) in times.iter_mut().enumerate() {
                let g = crate::device::gpu_seconds_awaited();
                match k {
                    0 => lx.fin(&mut q, &mut kept, &lex, &wt, &fin, 0),
                    // Part 2b in structural form in place of its walk (decision 0726 §48): `RERAIL_P2_STRUCT=1`.
                    1 if std::env::var_os("RERAIL_P2_CHUNK").is_some() => {
                        lx.part2_chunk(&mut q, &mut kept, &lex, &wt, &aux, &rows, count, fs[0].len(), room);
                    }
                    1 if structural => {
                        lx.part2_struct(&mut q, &mut kept, &lex, &wt, &aux, &rows, count, fs[0].len(), nodes, room);
                    }
                    1..=3 => lx.part2_phase(&mut q, &mut kept, &lex, &wt, &aux, &rows, nodes, room, k as u32 - 1),
                    _ => lx.fin(&mut q, &mut kept, &lex, &wt, &fin, k as u32 - 3),
                }
                q.flush().await_().unwrap_or_else(|e| panic!("{name}: phase {k} of the rest of tier 2 and 16z ({nodes} nodes): {e}"));
                *b = crate::device::gpu_seconds_awaited() - g;
            }
            // SAFETY: the launches are done.
            let count = unsafe { rerail_tape_format::writer16::kept_count(aux.contents().cast::<u8>()) } as usize;
            if count > room {
                room = count;
                continue;
            }
            rounds += 1;
            memory = (len, kb, count);
            for (b, t) in best.iter_mut().zip(times) {
                *b = b.min(t);
            }
            let (failed, done, end) = fin.verdict();
            if (failed == 4 || failed == 5) && faults < nodes.max(1) {
                faults = nodes.max(1);
                continue;
            }
            assert_eq!((failed, done), (0, 1), "{name}: the finish's failure, and whether the tape finished");
            if !checked {
                // SAFETY: as above; the launches are done.
                mw.from_device_region(unsafe { std::slice::from_raw_parts(wt.contents().cast::<u8>(), len) });
                let got = mw.finished_on_device().unwrap_or_else(|e| panic!("{name}: the tape's finish: {e:?}")).tape.as_bytes().to_vec();
                let mut sw_ = json_writer(&lang, &fs[0]);
                rerail_json_aot::parse_lexed(&inputs[0], &typed.lexed, &mut sw_).expect("the serial walk");
                let want = sw_.finish().expect("the serial tape").tape.as_bytes().to_vec();
                assert!(got == want, "{name}: the device's tape ({} bytes) is not the serial one ({} bytes)", got.len(), want.len());
                (sizes, checked) = ((got.len(), end as usize), true);
            }
        }
        let tier2: f64 = best[..7].iter().sum();
        let z: f64 = best[7..].iter().sum();
        eprintln!(
            "  {name:16} {nodes:9} nodes: MAKE {:6.2} Part 2b {:7.2} Part 2c {:6.2} + {:6.2} F1 {:6.2} F2 {:6.2} Z2 {:6.2} ms; 16z: ZKEY {:7.2} ZSTORE {:6.2} ZPLACE {:7.2} ms; the tape (the serial one, {} bytes) {:8.2} ms GPU from the bytes ({:6.0} MB/s), 16z ({} bytes) {:8.2} ms more; the writer's region {} MB, Part 2's scratch {} MB ({} side entries)",
            1e3 * best[0],
            1e3 * best[1],
            1e3 * best[2],
            1e3 * best[3],
            1e3 * best[4],
            1e3 * best[5],
            1e3 * best[6],
            1e3 * best[7],
            1e3 * best[8],
            1e3 * best[9],
            sizes.0,
            1e3 * (gpu + tier2),
            mbs(gpu + tier2),
            sizes.1,
            1e3 * z,
            memory.0 >> 20,
            memory.1 >> 20,
            memory.2
        );
    }
}

/// The long records WRITE_G and BASES find (`ukl_g_put_long`, `ukl_lex_longs`) are the host's from the CPU's records:
/// each record whose next record starts more than `L` bytes after it (or the file's end, where none follows), at `L`
/// of 16 (most strings), 40, 600 (between a step's bytes and two steps'), the grammar's and 4000; in the test files, files of long strings, numbers, keys and white space,
/// and files whose long records cross chunks. Every record's token is the CPU's: the long pass walks the long ones.
#[test]
fn json_tier1_long_records() {
    let Some(shared) = crate::shared::get() else { return };
    if Options::from_env().shape != 2 {
        return;
    }
    let mut q = crate::device::ComputeQueue::new(&shared.queue);
    let mut all = files();
    all.push(format!("[\"{}\", 1, \"{}\"]", "a".repeat(9000), "b\\n".repeat(700)).into_bytes());
    all.push(format!("{{\"{}\": 12{}5, \"k\": [{}]}}", "k".repeat(3000), "0".repeat(5000), "7, ".repeat(900)).into_bytes());
    all.push(format!("[1{}, true{}]", " ".repeat(2000), "\n".repeat(5000)).into_bytes());
    all.push(format!("{}[\"{}\"]", '\u{feff}', "x".repeat(20000)).into_bytes());
    // Records of more than a block of pieces (`<ukl/long.h>`'s `UKL_LONG_BLOCK`: the blocks merged in turn), well
    // formed and refused far from their start: a bad escape, a number into a letter, a lone surrogate's half, a
    // string and a number of 300 KB.
    let digits: String = (0..300_000).map(|i| (b'0' + (i % 10) as u8) as char).collect();
    all.push(format!("[\"{}\\q{}\"]", "a".repeat(300_000), "b".repeat(9000)).into_bytes());
    all.push(format!("[-1.{digits}x5, 2]").into_bytes());
    all.push(format!("[\"{}\\ud800{}\"]", "a".repeat(280_001), "c".repeat(30_000)).into_bytes());
    all.push(format!("[\"{}\", {digits}e+7]", "\\n\\u00e9".repeat(30_000)).into_bytes());
    // Records of 130 bytes, at a size of 128: a step's first lane with records ends the one before the step and has its
    // own long record too (WRITE_G kept one of them).
    all.push(format!("[{}]", vec![format!("\"{}\"", "s".repeat(128)); 300].join(",")).into_bytes());
    // A piece's state where it starts (`<ukl/long.h>`'s `ukl_long_region_at`, the check's states from the byte
    // before): runs of escaped escapes across lanes' spans and chunks, at both parities, ending in an escaped closer
    // and a bad escape; numbers whose `.`, `e` and sign fall at a span's (128 bytes) or a chunk's (4096) first byte.
    all.push(format!("[\"{}\"]", "\\\\".repeat(5000)).into_bytes());
    all.push(format!("[\"a{}\"]", "\\\\".repeat(5000)).into_bytes());
    all.push(format!("[\"{}\\\"{}\"]", "\\\\".repeat(2100), "z".repeat(3000)).into_bytes());
    all.push(format!("[\"{}\\q\"]", "\\\\".repeat(4000)).into_bytes());
    for k in 0..6 {
        all.push(format!("[1{}.{}e-{}]", "2".repeat(125 + k), "3".repeat(256 - 2 * k), "4".repeat(200)).into_bytes());
    }
    all.push(format!("[1{}.5e+3]", "2".repeat(4094)).into_bytes());
    all.push(format!("[1.{}e+3]", "2".repeat(4093)).into_bytes());
    all.push(format!("[1.{}e+3x]", "2".repeat(4093)).into_bytes());
    let (mut checked, mut longs) = (0, 0);
    // Each form: a thread a piece, a SIMD group a piece.
    for (form, big) in [false, true].into_iter().flat_map(|f| [16u32, 40, 128, 600, rerail_json_aot::LONG, 4000].map(|b| (f, b))) {
        let lx = lexer(Options { long: Some(big), group: Some(form), ..Options::from_env() });
        let form = if form { "a group a piece" } else { "a thread a piece" };
        // New rooms, so a first run comes up short of its long rooms: its buffers poisoned with all ones, so that a
        // phase after the token pass that read a token it did not write would follow a long token's slot far past
        // the block (the GB10 and the CPU device fault), not read a token that happens to fit.
        let mut kept = Kept::default();
        kept.poison = Some(0xff);
        for (k, f) in all.iter().enumerate() {
            let buf = rerail_json_aot::padded(f);
            let n = f.len();
            let typed = rerail_json_aot::lex_typed(&buf, n, LEX_BLOCKS);
            let lex = lx.lex(&mut q, &mut kept, &buf, n);
            if typed.lexed.refused {
                continue;
            }
            let count = typed.lexed.count;
            let starts = &typed.lexed.starts;
            let want: Vec<(u32, u32)> = (0..count)
                .map(|r| (starts[r], if r + 1 < count { starts[r + 1] } else { n as u32 }))
                .filter(|&(s, e)| e - s > big)
                .collect();
            // Their tokens the long pass's, the others the token pass's: all the CPU's.
            let want_t = rerail_json_aot::middle::tokens(&buf, &typed.lexed, &typed.types, &rerail_json_aot::middle::in_order);
            let got_t = lex.tokens(count, starts, &typed.types);
            for (r, w) in want_t.iter().enumerate() {
                assert_eq!(got_t[r], [w.end, w.kind, w.nodes, w.last, w.err], "{}: form {form}, L {big}, file {k}: record {r}'s token (at {})", crate::device::backend(), starts[r]);
            }
            let got = lex.long_work();
            assert_eq!(got, want, "{}: form {form}, L {big}, file {k}: the long records", crate::device::backend());
            checked += 1;
            longs += want.len();
        }
    }
    eprintln!("{}: {checked} files' long records the host's ({longs} of them), in both forms", crate::device::backend());
}

/// B's walk on the device (`<ukl/brackets.h>`'s `ukl_b_find`), a thread a query: query `j`'s span and level in, the
/// kind of the open of that level at the span's start out (all ones: none).
const B_LEVELS_UKL: &str = r#"
UKL_DEFINE_KERNEL(tier2, json_t2_test_levels,
               RWBUFFER, uint32_t, blk,   "[n]",
               ROBUFFER, uint32_t, files, "[6]",
               RWBUFFER, uint32_t, q,     "[3 * n + 1]",
               GID0,     uint32_t, j,     )
{
    if (j >= q[0])
        return;
    UklB r;
    ukl_b_file(&r, blk, blk, files);
    UKL_GLOBAL uint32_t* x = q + 1u + 3u * j;
    uint32_t at = ukl_b_open(&r, x[0], (int32_t)ukl_b_span(&r, x[0])[0], (int32_t)x[1]);
    x[2] = at == UKL_B_NONE ? UKL_B_NONE : (uint32_t)ukl_b_kinds(&r)[at];
}
"#;

/// The serial bracket walk over a file's records (`starts`, `n` bytes), by the grammar's table (`BRACKET`): the stack
/// of open levels' kinds at each of `spans` spans' starts (`run` records a span), each span's first record and its own
/// word's kinds (its anti-opens', then its opens': the closers it cannot match in
/// itself, the opens it leaves open), and the first byte a bracket refuses the file at: a closer of another kind than the open it meets,
/// one with none open, an open past `depth` levels, or the end with a level open.
type SerialBrackets = (Vec<Vec<u8>>, Vec<(usize, Vec<u8>, Vec<u8>)>, Option<u32>);

fn brackets_serial(src: &[u8], starts: &[u32], n: usize, run: usize, spans: usize, depth: usize) -> SerialBrackets {
    let code = |r: usize| rerail_json_aot::BRACKET[src[starts[r] as usize] as usize];
    let (mut stack, mut at, mut words, mut bad) = (Vec::new(), Vec::new(), vec![(0, Vec::new(), Vec::new()); spans], None);
    let mut r = 0;
    for (s, word) in words.iter_mut().enumerate().take(spans) {
        let hi = ((s + 1) * run).min(starts.len());
        at.push(stack.clone());
        word.0 = r;
        let mut own: Vec<u8> = Vec::new();
        while r < hi {
            let (c, pos) = (code(r), starts[r]);
            r += 1;
            if c == 0 {
                continue;
            }
            let kind = (c - 1) >> 1;
            if (c - 1) & 1 == 1 {
                if stack.len() + 1 > depth {
                    bad = bad.or(Some(pos));
                }
                stack.push(kind);
                own.push(kind);
                continue;
            }
            match stack.pop() {
                Some(k) if k != kind => bad = bad.or(Some(pos)),
                None => bad = bad.or(Some(pos)),
                _ => {}
            }
            if own.pop().is_none() {
                word.1.push(kind);
            }
        }
        word.2 = own;
    }
    if !stack.is_empty() {
        bad = bad.or(Some(n as u32));
    }
    (at, words, bad)
}

/// B on the device (`<ukl/brackets.h>`): each span's start depth, every level open at its start (by the walk on B's
/// tree, `ukl_b_open`) and the kinds every span pushed are the serial walk's, up to the file's first refusal; and the
/// refusal is the serial one's byte. Spans of 32, 3 and 7 records (tier 1's of 2, 1 and 16 blocks), the test files,
/// nested files, mismatched, unclosed and over-closed brackets, nests past the levels' bound and across many spans.
#[test]
fn json_tier2_brackets() {
    let Some(shared) = crate::shared::get() else { return };
    if Options::from_env().shape != 2 {
        return;
    }
    let mut q = crate::device::ComputeQueue::new(&shared.queue);
    let sw = crate::device::simd_width() as usize;
    let depth = rerail_json_aot::middle::STEP_DEPTH;
    let mut all = files();
    all.extend(nested());
    all.push(b"[1, {\"a\": 2]}".to_vec());
    all.push(b"[1]]".to_vec());
    all.push(b"[[1]".to_vec());
    all.push(b"]".to_vec());
    all.push(format!("{}1{}", "[".repeat(depth), "]".repeat(depth)).into_bytes());
    all.push(format!("{}1{}", "[".repeat(depth + 1), "]".repeat(depth + 1)).into_bytes());
    all.push(format!("{}{}", "[{\"k\": ".repeat(300), "}]".repeat(300)).into_bytes());
    all.push(format!("{}1{}", "[".repeat(900), "]".repeat(899)).into_bytes());
    all.push(format!("{}1{}}}{}", "[".repeat(700), "]".repeat(400), "]".repeat(299)).into_bytes());
    all.push(json_of(300_000, 3));
    let (mut runs, mut levels, mut refused) = (0, 0usize, 0);
    for (blocks, run) in [(2usize, 32usize), (1, 3), (16, 7)] {
        let lx = lexer(Options { span: blocks, run, ..Options::from_env() });
        // The queries' kernel laid out as the lexer's: its spans' records.
        let o = Options::from_env();
        let defs = [("UKL_T1_SHAPE", o.shape.to_string()), ("UKL_LANE_BITS", o.lane_bytes.to_string()), ("UKL_B_RUN", format!("{run}u"))];
        let defs: Vec<(&str, &str)> = defs.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let p = crate::kernels::program_with(&format!("json_tier2_b_levels_{run}.uglykl"), &format!("{}{}", rerail_json_aot::TIER2_UKL, B_LEVELS_UKL), &defs).unwrap_or_else(|e| panic!("{}: {e}", crate::device::backend()));
        let mut kept = Kept::default();
        for (k, f) in all.iter().enumerate() {
            let at = |what: &str| format!("{}: file {k} ({} bytes: {:?}), spans of {run} records: {what}", crate::device::backend(), f.len(), String::from_utf8_lossy(&f[..f.len().min(60)]));
            let (buf, n) = (rerail_json_aot::padded(f), f.len());
            let typed = rerail_json_aot::lex_typed(&buf, n, LEX_BLOCKS);
            let lex = lx.lex(&mut q, &mut kept, &buf, n);
            if typed.lexed.refused {
                continue;
            }
            let count = typed.lexed.count;
            let spans = count.div_ceil(run).div_ceil(sw).max(1) * sw;
            let (stacks, words, bad) = brackets_serial(&buf, &typed.lexed.starts[..count], n, run, spans, depth);
            assert_eq!(lex.b_refusal(), bad, "{}", at("the refusal"));
            refused += usize::from(bad.is_some());
            // The kinds pushed: from each span's first record's place, its anti-opens', then its opens'.
            let kinds = lex.b_kinds(sw, typed.lexed.count);
            for (s, (r0, anti, opens)) in words.iter().enumerate() {
                if anti.len() + opens.len() > 0 {
                    assert!(kinds[*r0..*r0 + anti.len()] == anti[..], "{}", at(&format!("span {s}'s anti-opens' kinds")));
                    assert!(kinds[*r0 + anti.len()..*r0 + anti.len() + opens.len()] == opens[..], "{}", at(&format!("span {s}'s opens' kinds")));
                }
            }
            // Each span's start depth and its levels, up to the refusal.
            let mut qs = vec![0u32];
            let mut want = Vec::new();
            for (s, st) in stacks.iter().enumerate() {
                if bad.is_some_and(|b| s * run >= count || b < typed.lexed.starts[s * run]) {
                    break;
                }
                assert_eq!(lex.b_span(s)[0] as usize, st.len(), "{}", at(&format!("span {s}'s start depth")));
                for (l, &kind) in st.iter().enumerate() {
                    if want.len() < 1 << 20 {
                        qs.extend_from_slice(&[s as u32, l as u32 + 1, 0]);
                        want.push(u32::from(kind));
                    }
                }
            }
            runs += 1;
            if want.is_empty() {
                continue;
            }
            qs[0] = want.len() as u32;
            let qb = kept.get("B's queries", 4 * qs.len());
            // SAFETY: no launch runs on these buffers while the host reads or writes them here.
            unsafe { crate::lex::words_of(&qb, qs.len()) }.copy_from_slice(&qs);
            let rows = kept.get("B's row", 24);
            // SAFETY: no launch runs on these buffers while the host reads or writes them here.
            unsafe { crate::lex::words_of(&rows, 6) }.copy_from_slice(&unsafe { crate::lex::words_of(&lex.table, 6 * (lex.row + 1)) }[6 * lex.row..]);
            crate::kernels::launch(&q, p.function("json_t2_test_levels").unwrap()).buffer("blk", &lex.src).buffer("files", &rows).buffer("q", &qb).run(&[want.len().div_ceil(64) as u64], &[64]).unwrap();
            q.flush().await_().unwrap();
            // SAFETY: no launch runs on these buffers while the host reads or writes them here.
            let got = unsafe { crate::lex::words_of(&qb, qs.len()) };
            for (j, &w) in want.iter().enumerate() {
                assert_eq!(got[3 + 3 * j], w, "{}", at(&format!("span {}'s level {}", got[1 + 3 * j], got[2 + 3 * j])));
            }
            levels += want.len();
        }
    }
    eprintln!("{}: B on {runs} runs: every span's start depth and kinds pushed, {levels} levels by the walk on its tree, the serial walk's; {refused} refusals at its bytes", crate::device::backend());
}

/// What Part 1's lanes count (`<ukl/part1.h>`'s `UklP1`), the serial walk's: its nodes, the last one's start, the frame
/// summary (the writer's frame depth, its low point, the children started at it and the last of them).
#[derive(Clone, Copy, Debug)]
struct P1Count {
    nodes: u32,
    last_start: u32,
    fd: i32,
    fm: i32,
    fn_: u32,
    flast: u32,
}

impl P1Count {
    fn child(&mut self, start: u64) {
        if self.fd == self.fm {
            self.fn_ += 1;
            self.flast = self.nodes;
        }
        self.nodes += 1;
        self.last_start = start as u32;
    }
}

impl rerail_json_aot::middle::Out for P1Count {
    /// Part 1's count writes no tape: the walk's own numbers (as `tier2::Count`).
    fn number(&self, number: u32) -> u32 {
        number
    }
    unsafe fn open(&mut self, _number: u32, start: u64) {
        self.child(start);
        self.fd += 1;
    }
    unsafe fn leaf(&mut self, _number: u32, start: u64, _end: u64) {
        self.child(start);
    }
    unsafe fn leaf_in(&mut self, _number: u32, _child: u32, start: u64, cs: u64, _ce: u64, _end: u64) {
        self.child(start);
        self.nodes += 1;
        self.last_start = cs as u32;
    }
    unsafe fn close(&mut self, _end: u64) {
        self.fd -= 1;
        if self.fd < self.fm {
            (self.fm, self.fn_, self.flast) = (self.fd, 0, u32::MAX);
        }
    }
}

/// The serial walk of the file (`run_step` from its start), stopped before each span's first record (`run` records a
/// span) and at the file's end: at each, its place (`places` refused, `places + 1` ended) and what it counted, and the
/// byte refused at; `spans + 1` of them.
fn part1_serial(src: &[u8], lexed: &rerail_json_aot::Lexed, run: usize, spans: usize, places: u32) -> Vec<([u32; 7], u32)> {
    use rerail_json_aot::middle::{Entry, STEP_DEPTH, Stop, run_step};
    let starts = &lexed.starts[..lexed.count];
    let mut d = P1Count { nodes: 0, last_start: u32::MAX, fd: 0, fm: 0, fn_: 0, flast: u32::MAX };
    let mut ret = [0u8; STEP_DEPTH];
    let (mut en, mut place, mut err) = (Entry::default(), 0u32, u32::MAX);
    let mut out = Vec::new();
    for s in 0..=spans {
        let stop = if s == spans { lexed.count } else { (s * run).min(starts.len()) };
        if place < places {
            // SAFETY: the file is padded (`padded`); the walk's levels' places are `ret`'s.
            match unsafe { run_step(src, lexed, &mut d, en, &mut ret, 0, stop) } {
                Stop::At(e) => (en, place) = (e, u32::from(e.st)),
                Stop::Read(_) => panic!("the serial walk closed a level it does not know"),
                Stop::Done(Ok(())) => place = places + 1,
                Stop::Done(Err(x)) => (place, err) = (places, x),
            }
        }
        out.push(([place, d.nodes, d.fd as u32, d.fm as u32, d.fn_, d.flast, d.last_start], err));
    }
    out
}

/// The writer's frames as the serial walk keeps them (`P1Count`'s counts beside them): each open node's frame (its node,
/// its children so far, its last child, its start) and the run it was opened in.
struct P2aFrames {
    c: P1Count,
    open: Vec<([u32; 4], usize)>,
    run: usize,
}

impl P2aFrames {
    fn child(&mut self, start: u64) {
        if let Some((f, _)) = self.open.last_mut() {
            f[1] += 1;
            f[2] = self.c.nodes;
        }
        self.c.child(start);
    }
}

impl rerail_json_aot::middle::Out for P2aFrames {
    /// Part 2a's frames write no tape: the walk's own numbers (as `tier2::Count`).
    fn number(&self, number: u32) -> u32 {
        number
    }
    unsafe fn open(&mut self, _number: u32, start: u64) {
        let node = self.c.nodes;
        self.child(start);
        self.c.fd += 1;
        self.open.push(([node, 0, u32::MAX, start as u32], self.run));
    }
    unsafe fn leaf(&mut self, _number: u32, start: u64, _end: u64) {
        self.child(start);
    }
    unsafe fn leaf_in(&mut self, _number: u32, _child: u32, start: u64, cs: u64, _ce: u64, _end: u64) {
        self.child(start);
        self.c.nodes += 1;
        self.c.last_start = cs as u32;
    }
    unsafe fn close(&mut self, end: u64) {
        self.open.pop();
        // SAFETY: P1Count's close reads nothing.
        unsafe { rerail_json_aot::middle::Out::close(&mut self.c, end) };
    }
}

/// Part 2a's frames, the serial walk's: at each span's end (`run` records a span, `spans` of them), the frames it opened
/// and leaves open, outermost first, as they are there; the file's in span order. And the frames open at each span's
/// start, outermost first, as they are there (to the file's end). `None` where the walk refuses.
#[allow(clippy::type_complexity)]
fn part2a_serial(src: &[u8], lexed: &rerail_json_aot::Lexed, run: usize, spans: usize) -> Option<(Vec<[u32; 4]>, Vec<Vec<[u32; 4]>>)> {
    use rerail_json_aot::middle::{Entry, STEP_DEPTH, Stop, run_step};
    let mut d = P2aFrames { c: P1Count { nodes: 0, last_start: u32::MAX, fd: 0, fm: 0, fn_: 0, flast: u32::MAX }, open: Vec::new(), run: 0 };
    let mut ret = [0u8; STEP_DEPTH];
    let mut en = Entry::default();
    let (mut out, mut at) = (Vec::new(), Vec::new());
    for s in 0..spans {
        let stop = ((s + 1) * run).min(lexed.count);
        d.run = s;
        at.push(d.open.iter().map(|(f, _)| *f).collect());
        // SAFETY: the file is padded (`padded`); the walk's levels' places are `ret`'s.
        match unsafe { run_step(src, lexed, &mut d, en, &mut ret, 0, stop) } {
            Stop::At(e) => en = e,
            Stop::Read(_) => panic!("the serial walk closed a level it does not know"),
            Stop::Done(Ok(())) => {
                out.extend(d.open.iter().filter(|(_, r)| *r == s).map(|(f, _)| *f));
                return Some((out, at));
            }
            Stop::Done(Err(_)) => return None,
        }
        out.extend(d.open.iter().filter(|(_, r)| *r == s).map(|(f, _)| *f));
    }
    Some((out, at))
}

/// The frame walk (`ukl_p1_frame_at`) a thread a query: query `j`'s span and level in, the frame out (its node, its
/// children so far, its last child, its start).
const F_WALK_UKL: &str = r#"
UKL_DEFINE_KERNEL(tier2, json_t2_test_frame_walk,
               RWBUFFER, uint32_t, blk,   "[n]",
               ROBUFFER, uint32_t, files, "[6]",
               RWBUFFER, uint32_t, q,     "[6 * n + 1]",
               GID0,     uint32_t, j,     )
{
#if UKL_T1_SHAPE == 2
    if (j >= q[0])
        return;
    UklB r;
    ukl_b_file(&r, blk, blk, files);
    UKL_GLOBAL uint32_t* x = q + 1u + 6u * j;
    uint32_t f[4];
    ukl_p1_frame_at(&r, x[0], x[1], f);
    for (uint32_t k = 0u; k < 4u; k++)
        x[2u + k] = f[k];
#endif
}
"#;

/// One step of the table (`STEP_TABLE`, read off `run_step` by the generator) from `place` at record `i`, the walk at
/// `depth` with the levels' kinds `kinds` (the text's): the next place (`places` refused, `places + 1` ended), the
/// counts as `P1Count`'s, and the kind it opens or the level it closes (in `kinds`).
fn table_step(src: &[u8], lexed: &rerail_json_aot::Lexed, place: u32, i: usize, kinds: &mut Vec<u8>, d: &mut P1Count, places: u32) -> u32 {
    use rerail_json_aot::middle::*;
    let (starts, count) = (&lexed.starts, lexed.count);
    let class = |r: usize| STEP_CLASS[src[starts[r] as usize] as usize] as usize;
    let next_class = if i + 1 < count { class(i + 1) } else { STEP_CLASS[src[lexed.len] as usize] as usize };
    let w = STEP_TABLE[(place as usize * STEP_CLASSES + class(i)) * STEP_CLASSES + next_class];
    let c = (w >> 6) & 15;
    let next = w & 63;
    if next == places {
        return places;
    }
    let depth = kinds.len() - 1;
    if (c & STEP_CHECK_DEPTH_MAX != 0 && depth == STEP_DEPTH)
        || (c & STEP_CHECK_DEPTH_POS != 0 && depth == 0)
        || (c & STEP_CHECK_END != 0 && i + 1 != count)
        || (c & STEP_CHECK_LAST != 0 && class(count - 1) as u32 != (w >> 10) & 63)
    {
        return places;
    }
    for o in (0..4).map(|k| (w >> (16 + 4 * k)) & 15).take_while(|&o| o != 0) {
        // SAFETY: P1Count's calls read nothing.
        unsafe {
            match o {
                STEP_OP_CHILD => d.child(starts[i] as u64),
                STEP_OP_CHILD_PREV => d.child(starts[i - 1] as u64),
                STEP_OP_OPEN => rerail_json_aot::middle::Out::open(d, 0, starts[i] as u64),
                STEP_OP_CLOSE => rerail_json_aot::middle::Out::close(d, 0),
                STEP_OP_TOKEN => {
                    let t = token_at(src, lexed, i);
                    if t.kind == NONE || t.err != NONE {
                        return places;
                    }
                    if t.nodes > 0 {
                        d.child(starts[i] as u64);
                        d.nodes += t.nodes - 1;
                        d.last_start = t.last;
                    }
                }
                _ => unreachable!(),
            }
        }
    }
    // A level opened (the text's: an opener not of an empty pair), its kind its opener's bracket's (B's kinds).
    let (code, ncode) = (rerail_json_aot::BRACKET[src[starts[i] as usize] as usize], if i + 1 < count { rerail_json_aot::BRACKET[src[starts[i + 1] as usize] as usize] } else { 0 });
    if code != 0 && (code - 1) & 1 == 1 && ncode + 1 != code {
        kinds.push((code - 1) >> 1);
    }
    if next == STEP_POP {
        kinds.pop();
        return STEP_CONT[*kinds.last().unwrap() as usize] as u32;
    }
    next
}

/// JSON's tier 2, as the lexer compiles it (its defines, `Lexer::tier_defines`), is OpenCL C 1.2 at each SIMD group's
/// width: the library's OpenCL gate (decision 0440 §3.5, `rerail-ukl`'s `every_library_header_is_opencl_c_1_2`) for the
/// headers whose includer is a grammar's printed tier 2 (`rerail-ukl`'s `TIER2_TEMPLATES`).
#[test]
fn json_tier2_is_opencl_c_1_2() {
    use rerail_ukl::{Backend, Preprocess};
    let [_, defines] = Lexer::tier_defines(&Options::default());
    for width in ["32u", "8u", "1u"] {
        let main = "/mem/json_tier2.cl";
        let mut p = Preprocess::new(Backend::OpenCl).define("UKL_SIMD_WIDTH", Some(width));
        for (k, v) in &defines {
            p = p.define(k, Some(v));
        }
        let src = p.file(main, json().tier2).run(main).unwrap_or_else(|e| panic!("{e}"));
        let Some(checked) = rerail_ukl::check::opencl_c_1_2(&format!("JSON's tier 2 at width {width}"), &src) else {
            eprintln!("no clang here: JSON's tier 2 preprocessed for OpenCL, not compiled");
            return;
        };
        checked.unwrap_or_else(|e| panic!("not OpenCL C 1.2: {e}"));
    }
}

/// The table (`STEP_TABLE`) is `run_step`: from every place at every record of every file, the levels below being the
/// text's, one step of each gives the same place, nodes, frame summary and last start; and the table's walk from the
/// file's start is the serial walk.
#[test]
fn json_step_table_is_run_step() {
    use rerail_json_aot::middle::{Entry, STEP_CONT, STEP_DEPTH, STEP_PLACES, Stop, run_step};
    let places = STEP_PLACES as u32;
    let mut all = files();
    all.extend(nested());
    for f in ["[1, 2, 3]", "{\"a\": [], \"b\": {}, \"c\": [[]], \"d\": [{}]}", "[1, 2,]", "[1 2]", "{}", "[]", "1", "\"s\"", "{\"a\" 1}", "[}", "{]", "[[]", "[]]"] {
        all.push(f.as_bytes().to_vec());
    }
    all.push(json_of(30_000, 3));
    let (mut steps, mut files_n, mut reached) = (0usize, 0, 0usize);
    for f in &all {
        let (buf, n) = (rerail_json_aot::padded(f), f.len());
        let typed = rerail_json_aot::lex_typed(&buf, n, LEX_BLOCKS);
        if typed.lexed.refused {
            continue;
        }
        let lexed = &typed.lexed;
        files_n += 1;
        // The serial walk a record at a time, its levels' kinds kept (the text's), the table's beside it.
        let mut real = P1Count { nodes: 0, last_start: u32::MAX, fd: 0, fm: 0, fn_: 0, flast: u32::MAX };
        let mut tab = P1Count { ..real };
        let (mut en, mut ret, mut place, mut tplace) = (Entry::default(), [0u8; STEP_DEPTH], 0u32, 0u32);
        let root = STEP_CONT.len() as u8 - 1;
        let mut kinds = vec![root];
        for i in 0..lexed.count {
            if place >= places {
                break;
            }
            // From every place, one step, at the walk's depth with its levels.
            for p in 0..places {
                let mut d = P1Count { nodes: 0, last_start: u32::MAX, fd: 0, fm: 0, fn_: 0, flast: u32::MAX };
                let mut r2 = ret;
                let e2 = Entry { st: p as u8, ..en };
                // SAFETY: the file is padded.
                let want = match unsafe { run_step(&buf, lexed, &mut d, e2, &mut r2, en.depth, i + 1) } {
                    Stop::At(e) => u32::from(e.st),
                    Stop::Read(e) => STEP_CONT[kinds[e.depth] as usize] as u32,
                    Stop::Done(Ok(())) => places + 1,
                    Stop::Done(Err(_)) => places,
                };
                let mut k2 = kinds.clone();
                let mut t = P1Count { nodes: 0, last_start: u32::MAX, fd: 0, fm: 0, fn_: 0, flast: u32::MAX };
                let got = table_step(&buf, lexed, p, i, &mut k2, &mut t, places);
                let what = format!("{:?} record {i} ({:?}), from place {p}", String::from_utf8_lossy(&f[..f.len().min(40)]), buf[lexed.starts[i] as usize] as char);
                assert_eq!(got, want, "{what}: the next place");
                if want < places {
                    assert_eq!([t.nodes, t.last_start, t.fd as u32, t.fm as u32, t.fn_, t.flast], [d.nodes, d.last_start, d.fd as u32, d.fm as u32, d.fn_, d.flast], "{what}: nodes, last start, frame summary");
                }
                steps += 1;
            }
            // SAFETY: as above.
            match unsafe { run_step(&buf, lexed, &mut real, en, &mut ret, 0, i + 1) } {
                Stop::At(e) => (en, place) = (e, u32::from(e.st)),
                Stop::Read(_) => panic!("the serial walk closed a level it does not know"),
                Stop::Done(Ok(())) => place = places + 1,
                Stop::Done(Err(_)) => place = places,
            }
            tplace = table_step(&buf, lexed, tplace, i, &mut kinds, &mut tab, places);
            assert_eq!(tplace, place, "record {i}: the table's walk from the start");
            // The place before the next record is one of this column's (`STEP_REACH`): a run walks from those alone.
            if place < places && i + 1 < lexed.count {
                use rerail_json_aot::middle::{STEP_CLASS, STEP_CLASSES, STEP_CONT, STEP_REACH};
                let class = |r: usize| STEP_CLASS[buf[lexed.starts[r] as usize] as usize] as usize;
                let r = STEP_REACH[class(i) * STEP_CLASSES + class(i + 1)];
                let cont = u32::from(STEP_CONT[*kinds.last().unwrap() as usize]);
                assert!(r & (1 << place) != 0 || (r >> 31 != 0 && place == cont), "record {i}: place {place} not among its column's ({r:#x})");
                reached += 1;
            }
            if place < places {
                assert_eq!(kinds.len() - 1, en.depth, "record {i}: the levels");
                assert_eq!([tab.nodes, tab.last_start, tab.fd as u32, tab.fm as u32, tab.fn_], [real.nodes, real.last_start, real.fd as u32, real.fm as u32, real.fn_], "record {i}: the walk's counts");
            }
        }
    }
    eprintln!("the step table is run_step: {steps} steps from every place, {files_n} files; {reached} places among their columns'");
}

/// Part 1 (`<ukl/part1_run.h>`): every span walked from every place, a lane each, composed in its chunk and through the
/// chunks' tree: each span's place and each chunk's sum (its place, the nodes before it, the frame summary, the last
/// node's start) are the serial walk's there, and the file's after its last chunk; where the file is refused, the byte
/// is the serial walk's. Spans of 32, 3 and 7 records.
#[test]
fn json_tier2_part1() {
    let Some(shared) = crate::shared::get() else { return };
    if Options::from_env().shape != 2 {
        return;
    }
    let mut q = crate::device::ComputeQueue::new(&shared.queue);
    let sw = crate::device::simd_width() as usize;
    let places = rerail_json_aot::middle::STEP_PLACES as u32;
    let depth = rerail_json_aot::middle::STEP_DEPTH;
    // The small cases first: a failure's first file is then the smallest.
    let mut all = vec![
        b"[1, 2, 3]".to_vec(),
        b"{\"a\": [], \"b\": {}, \"c\": [[]], \"d\": [{}]}".to_vec(),
        b"[1, 2,]".to_vec(),
        b"[1 2]".to_vec(),
    ];
    all.extend(files());
    all.extend(nested());
    all.push(format!("{}{}", "[{\"k\": ".repeat(300), "}]".repeat(300)).into_bytes());
    all.push(format!("{}1{}", "[".repeat(depth), "]".repeat(depth)).into_bytes());
    all.push(format!("[{}]", vec!["[]"; 2000].join(", ")).into_bytes());
    all.push(format!("[{}]", vec!["{}"; 2000].join(",")).into_bytes());
    all.push(json_of(300_000, 3));
    let (mut runs, mut spans_seen, mut refused, mut frames, mut reruns, mut walked, mut tapes, mut ztapes) = (0, 0usize, 0, 0usize, 0usize, 0usize, 0usize, 0usize);
    let lang = json_lang();
    for (blocks, run) in [(2usize, 32usize), (1, 3), (16, 7)] {
        let lx = lexer(Options { span: blocks, run, ..Options::from_env() });
        // The frame walk's queries' kernel, laid out as the lexer's.
        let o = Options::from_env();
        let defs = [("UKL_T1_SHAPE", o.shape.to_string()), ("UKL_LANE_BITS", o.lane_bytes.to_string()), ("UKL_B_RUN", format!("{run}u"))];
        let defs: Vec<(&str, &str)> = defs.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let fw = crate::kernels::program_with(&format!("json_tier2_frame_walk_{run}.uglykl"), &format!("{}{}", rerail_json_aot::TIER2_UKL, F_WALK_UKL), &defs).unwrap_or_else(|e| panic!("{}: {e}", crate::device::backend()));
        let mut kept = Kept::default();
        for (k, f) in all.iter().enumerate() {
            let at = |what: &str| format!("{}: file {k} ({} bytes: {:?}), spans of {run} records: {what}", crate::device::backend(), f.len(), String::from_utf8_lossy(&f[..f.len().min(60)]));
            let (buf, n) = (rerail_json_aot::padded(f), f.len());
            let typed = rerail_json_aot::lex_typed(&buf, n, LEX_BLOCKS);
            let lex = lx.lex(&mut q, &mut kept, &buf, n);
            if typed.lexed.refused || lex.b_refusal().is_some() {
                continue;
            }
            let chunks = typed.lexed.count.div_ceil(run).div_ceil(sw).max(1);
            let spans = chunks * sw;
            let serial = part1_serial(&buf, &typed.lexed, run, spans, places);
            let total = serial[spans];
            let got = lex.p1_places(spans, places as usize);
            for s in 0..spans {
                assert_eq!(got[s], serial[s].0[0], "{}", at(&format!("span {s}'s place")));
            }
            let check = |c: usize, want: &([u32; 7], u32)| {
                let x = lex.p1_sum(c, places as usize);
                assert_eq!(x[..7], want.0[..], "{}", at(&format!("the sum before chunk {c} (place, nodes, frame depth, low point, children, last child, last start)")));
            };
            for c in 0..chunks {
                check(c, &serial[c * sw]);
            }
            check(chunks, &total);
            if total.0[0] == places {
                assert_eq!(lex.p1_err(sw, places as usize), Some(total.1), "{}", at("the byte refused at"));
            }
            if total.0[0] != places {
                // The blocks made, Part 2b and 2c (each span's rows written once from its place, its side entries placed),
                // then F and Z: the tape finished on the device, the serial tape byte for byte; then 16z, the CPU's
                // phases' 16z with the device's encoder.
                let mut sw_ = json_writer(&lang, f);
                let want = rerail_json_aot::parse_lexed(&buf, &rerail_json_aot::lex(&buf, n), &mut sw_).ok().map(|()| sw_.finish().expect("the serial tape").tape.as_bytes().to_vec());
                let want = want.expect("the serial walk refused where Part 1 did not");
                let (nodes, last) = (total.0[1] as usize, total.0[6]);
                // The scratch's room: every entry a node can make (four lists), so no run goes again (the 200 MB files'
                // test runs past its room and again).
                let room = 4 * nodes + 64;
                let mut mw = json_device_writer(&lang, f);
                mw.reserve_middle(nodes.max(1), (1024 + 1) * 3 + 1, room, nodes.max(1));
                mw.final_as_written();
                mw.reserve_device_finish(nodes.max(1), room, nodes.max(1));
                let len = mw.device_region_len();
                let wt = kept.get("Part 2's region", len);
                // SAFETY: the buffer holds `len` bytes; no launch runs while the host writes it.
                mw.device_region_into(unsafe { std::slice::from_raw_parts_mut(wt.contents().cast::<u8>(), len) });
                let blocks = nodes.div_ceil(1024).max(1) as u32;
                let kb = rerail_tape_format::writer16::kept_bytes(blocks, room as u32);
                let aux = kept.get("Part 2's scratch", kb);
                // SAFETY: the buffer holds `kb` bytes; no launch runs while the host writes it.
                unsafe { rerail_tape_format::writer16::kept_init(aux.contents().cast::<u8>(), blocks, room as u32) };
                let rows = kept.get("Part 2's row", 12);
                // SAFETY: no launch runs on these buffers while the test writes or reads them, and no other slice of them is live.
                unsafe { crate::lex::words_of(&rows, 3).copy_from_slice(&[0, 0, nodes as u32]) };
                let fin = lx.fin_lay(&mut kept, nodes.div_ceil(1024), len);
                lx.fin(&mut q, &mut kept, &lex, &wt, &fin, 0);
                lx.part2(&mut q, &mut kept, &lex, &wt, &aux, &rows, nodes, room);
                for phase in 1..crate::lex::FIN_ZKEY {
                    lx.fin(&mut q, &mut kept, &lex, &wt, &fin, phase);
                }
                q.flush().await_().unwrap();
                // Part 2a: the frames each span opens and leaves open, in span order, the serial walk's (pushed by Part
                // 2b's walk).
                let (fwant, opens) = part2a_serial(&buf, &typed.lexed, run, spans).expect("the serial walk refused where Part 1 did not");
                let [froom, need] = lex.p1_frames_head();
                assert!(need <= froom, "{}", at("Part 2a's frames past their room after the run"));
                let got = lex.p1_frames();
                for (k, (g, w)) in got.iter().zip(&fwant).enumerate() {
                    assert_eq!(g, w, "{}", at(&format!("frame {k} of {} (node, children, last child, start); got {:?}, want {:?}", fwant.len(), &got[k.saturating_sub(2)..(k + 3).min(got.len())], &fwant[k.saturating_sub(2)..(k + 3).min(fwant.len())])));
                }
                assert_eq!(need as usize, fwant.len(), "{}", at("the frames Part 2a pushed (their count)"));
                frames += fwant.len();
                // The frame walk: every frame open at every span's start, the serial walk's.
                let mut qs = vec![0u32];
                let mut wanted = Vec::new();
                for (s, st) in opens.iter().enumerate() {
                    assert_eq!(lex.p1_run(s, places as usize)[0] as usize, st.len(), "{}", at(&format!("span {s}'s start depth (Part 2a's)")));
                    for (l, f) in st.iter().enumerate() {
                        if wanted.len() < 1 << 20 {
                            qs.extend_from_slice(&[s as u32, l as u32, 0, 0, 0, 0]);
                            wanted.push(*f);
                        }
                    }
                }
                if !wanted.is_empty() {
                    qs[0] = wanted.len() as u32;
                    let qb = kept.get("the frame walk's queries", 4 * qs.len());
                    // SAFETY: no launch runs on these buffers while the test writes or reads them, and no other slice of them is live.
                    unsafe { crate::lex::words_of(&qb, qs.len()).copy_from_slice(&qs) };
                    let frow = kept.get("the frame walk's row", 24);
                    // SAFETY: no launch runs on these buffers while the test writes or reads them, and no other slice of them is live.
                    unsafe { crate::lex::words_of(&frow, 6).copy_from_slice(&crate::lex::words_of(&lex.table, 6 * (lex.row + 1))[6 * lex.row..]) };
                    crate::kernels::launch(&q, fw.function("json_t2_test_frame_walk").unwrap()).buffer("blk", &lex.src).buffer("files", &frow).buffer("q", &qb).run(&[wanted.len().div_ceil(64) as u64], &[64]).unwrap();
                    q.flush().await_().unwrap();
                    // SAFETY: no launch runs on these buffers while the test writes or reads them, and no other slice of them is live.
                    let got = unsafe { crate::lex::words_of(&qb, qs.len()) };
                    for (j, w) in wanted.iter().enumerate() {
                        assert_eq!(got[3 + 6 * j..7 + 6 * j], w[..], "{}", at(&format!("span {}'s frame {} by the frame walk (node, children, last child, start)", got[1 + 6 * j], got[2 + 6 * j])));
                    }
                    walked += wanted.len();
                }
                let (failed, done, _) = fin.verdict();
                assert_eq!((failed, done), (0, 1), "{}", at("the finish's failure, and whether the tape finished"));
                // SAFETY: as above; the launches are done.
                mw.from_device_region(unsafe { std::slice::from_raw_parts(wt.contents().cast::<u8>(), len) });
                let got = mw.finished_on_device().unwrap_or_else(|e| panic!("{}", at(&format!("the tape's finish: {e:?}")))).tape.as_bytes().to_vec();
                if got != want {
                    let d = got.iter().zip(&want).position(|(a, b)| a != b).unwrap_or(got.len().min(want.len()));
                    let diffs: Vec<(usize, u8, u8)> = got.iter().zip(&want).enumerate().filter(|(_, (a, b))| a != b).map(|(k, (a, b))| (k, *a, *b)).take(40).collect();
                    eprintln!("Part 2's differences (byte, got, want): {diffs:?}");
                    // The first node whose code, start, end, parent or subtree differs, as the tapes read.
                    {
                        use rerail_tape_format::tape::Tape;
                        let (tg, tw) = (rerail_tape_format::f16::Tape16::from_bytes(rerail_tape_format::Vector::from(&got[..])), rerail_tape_format::f16::Tape16::from_bytes(rerail_tape_format::Vector::from(&want[..])));
                        if let (Ok(tg), Ok(tw)) = (tg, tw)
                            && let (Ok(g), Ok(w)) = (tg.reader(&lang), tw.reader(&lang))
                        {
                            fn node<T: Tape>(t: &T, i: usize) -> (u32, u64, u64, Option<usize>, usize) {  (t.code(i), t.start(i), t.end(i), t.parent(i), t.subtree_end(i)) }
                            let first = (0..g.len().min(w.len())).find(|&i| node(&g, i) != node(&w, i));
                            if w.len() < 64 {
                                for i in 0..g.len().max(w.len()) {
                                    eprintln!("  {i}: got {:?} want {:?}", (i < g.len()).then(|| node(&g, i)), (i < w.len()).then(|| node(&w, i)));
                                }
                            }
                            if let Some(i) = first {
                                eprintln!("node {i} of {} (code, start, end, parent, subtree end): got {:?}, want {:?}; before: {:?}", w.len(), node(&g, i), node(&w, i), (i.saturating_sub(3)..i).map(|k| node(&w, k)).collect::<Vec<_>>());
                            }
                        }
                    }
                    let words = |t: &[u8]| t[..120.min(t.len())].chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap_or([0; 8]))).collect::<Vec<_>>();
                    panic!("{}", at(&format!("Part 2's tape ({} bytes) differs from the serial one ({} bytes) first at byte {d}: {:?} against {:?}; heads {:?} against {:?}", got.len(), want.len(), &got[d.saturating_sub(8)..(d + 40).min(got.len())], &want[d.saturating_sub(8)..(d + 40).min(want.len())], words(&got), words(&want))));
                }
                tapes += 1;
                for phase in crate::lex::FIN_ZKEY..crate::lex::FIN_ZKEY + 3 {
                    lx.fin(&mut q, &mut kept, &lex, &wt, &fin, phase);
                }
                q.flush().await_().unwrap();
                let (failed, _, end) = fin.verdict();
                assert_eq!(failed, 0, "{}", at("16z's failure"));
                let zgot = fin.z_bytes(end as usize);
                // The CPU's: the same blocks written from the middle (the host's made, Part 2's rows) in a 16z writer,
                // finished by phases with the device's encoder.
                let mut zw = rerail_tape_format::f16::Writer::new(&lang, f, rerail_tape_format::newlines::Terminators::Newlines, 0, true, true, 0);
                zw.reserve_middle(nodes.max(1), (1024 + 1) * 3 + 1, room, nodes.max(1));
                zw.make_blocks(nodes).unwrap_or_else(|e| panic!("{}", at(&e)));
                let zlen = zw.device_region_len();
                let zt = kept.get("16z's writer's region", zlen);
                // SAFETY: the buffer holds `zlen` bytes; no launch runs while the host writes it.
                zw.device_region_into(unsafe { std::slice::from_raw_parts_mut(zt.contents().cast::<u8>(), zlen) });
                // SAFETY: as above.
                unsafe { rerail_tape_format::writer16::kept_init(aux.contents().cast::<u8>(), blocks, room as u32) };
                lx.part2(&mut q, &mut kept, &lex, &zt, &aux, &rows, nodes, room);
                q.flush().await_().unwrap();
                // SAFETY: as above; the launches are done.
                zw.from_device_region(unsafe { std::slice::from_raw_parts(zt.contents().cast::<u8>(), zlen) });
                zw.end_middle(nodes, u64::from(last));
                let zwant = zw.finish_by_phases_with(&rerail_tape_format::phases::in_order, Some(&rerail_tape_format::f16::lz4_greedy)).unwrap_or_else(|e| panic!("{}", at(&format!("the CPU's 16z by phases: {e}")))).tape.as_bytes().to_vec();
                if zgot != zwant {
                    let d = zgot.iter().zip(&zwant).position(|(a, b)| a != b).unwrap_or(zgot.len().min(zwant.len()));
                    panic!("{}", at(&format!("16z's tape ({} bytes) differs from the CPU phases' ({} bytes) first at byte {d}", zgot.len(), zwant.len())));
                }
                ztapes += 1;
            }
            refused += usize::from(total.0[0] == places);
            runs += 1;
            spans_seen += spans;
        }
        reruns += kept.bails.iter().filter(|(what, _)| *what == "Part 2a's frames").count();
    }
    eprintln!("{}: Part 1 on {runs} runs: {spans_seen} spans' places, each chunk's sum and the file's the serial walk's; {refused} refused, at its byte; Part 2a's {frames} frames pushed, the serial walk's ({reruns} runs again past their room); {walked} frames at spans' starts by the frame walk, the serial walk's; {tapes} tapes by Part 2 and the finish, the serial tape byte for byte; {ztapes} 16z tapes, the CPU phases' with the device's encoder", crate::device::backend());
}

/// A JSON file of at least `bytes` bytes: a list of objects (numbers, strings, lists, a nest every 50), its numbers
/// from `seed`.
pub(crate) fn json_of(bytes: usize, seed: usize) -> Vec<u8> {
    let mut f = b"[".to_vec();
    let mut i = 0usize;
    while f.len() < bytes {
        let k = i + seed;
        let nest = if i.is_multiple_of(50) { format!(", \"deep\": [[{{\"x\": [1, [2, {{\"y\": [{k}]}}]]}}]]") } else { String::new() };
        f.extend_from_slice(format!("{}{{\"id\": {k}, \"name\": \"item number {k}\", \"tags\": [\"a\", \"b{}\"], \"v\": {}.25, \"ok\": {}{nest}}}\n", if i == 0 { "" } else { "," }, k % 7, k * 3, k.is_multiple_of(2)).as_bytes());
        i += 1;
    }
    f.push(b']');
    f
}

#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
/// Batches of files on the device at once (`batch`), from the bytes to 16z, against Bitlex's CPU path to 16z on
/// every core (a file a thread at a time, each thread its writer kept): 1 to 16 files of 2 MB, 32 to 256 of 64 KB.
/// Each the best of 3 rounds: wall, the device's GPU time, and MB/s. Run by name: `--ignored json_batch_timings`.
#[test]
#[ignore]
fn json_batch_timings() {
    use rerail_tape_format::f16::Writer;
    let Some(shared) = crate::shared::get() else { return };
    let mut q = crate::device::ComputeQueue::new(&shared.queue);
    let p = tier2_program().unwrap();
    let p1 = tier1_program().unwrap();
    let lang = json_lang();
    let cores = std::thread::available_parallelism().map_or(8, |n| n.get());
    eprintln!("{}, {} groups; the CPU's {cores} threads", crate::device::backend(), groups());
    // Each kernel's most threads a group (Metal's: below 1,024, its registers bound how many a core holds).
    for (prog, name) in [(p1, "json_t1_carry"), (p1, "json_t1_count"), (p1, "json_t1_write"), (p1, "json_t1_write_g"), (p1, "json_t1_write_l"), (p, "json_t2_tokens"), (p, "json_t2_phases"), (p, "json_t2_zphases")] {
        let f = prog.function(name).unwrap();
        eprintln!("  {name}: at most {:?} threads a group, {} bytes of threadgroup memory", f.max_threads_per_group(), f.threadgroup_bytes());
    }
    for (bytes, counts) in [(2usize << 20, &[1usize, 2, 4, 8, 16][..]), (64 << 10, &[32, 128, 256][..])] {
        let most = *counts.last().unwrap();
        let fs: Vec<Vec<u8>> = (0..most).map(|k| json_of(bytes, 1000 * k)).collect();
        let inputs: Vec<(Vec<u8>, usize)> = fs.iter().map(|f| (rerail_json_aot::padded(f), f.len())).collect();
        let want_z: Vec<Vec<u8>> = fs.iter().map(|f| phases_z(&lang, f).expect("the 16z tape by phases")).collect();
        let mut kept: Vec<Kept> = (0..most).map(|_| Kept::default()).collect();
        let mut ms: Vec<Writer> = (0..most).map(|_| Writer::empty()).collect();
        let mut cpu_writers: Vec<Writer> = (0..cores).map(|_| Writer::empty()).collect();
        // `RERAIL_BATCH=COUNT,KB`: that batch alone (a trace's).
        let only: Option<(usize, usize)> = std::env::var("RERAIL_BATCH").ok().and_then(|v| v.split_once(',').map(|(c, k)| (c.parse().unwrap(), k.parse().unwrap())));
        for &count in counts {
            if only.is_some_and(|(c, k)| c != count || k != bytes >> 10) {
                continue;
            }
            let total: usize = fs[..count].iter().map(Vec::len).sum();
            let (mut wall, mut gpu) = (std::time::Duration::MAX, f64::MAX);
            for _ in 0..3 {
                for (m, f) in ms.iter_mut().zip(&fs[..count]) {
                    m.begin(&rerail_tape_format::f16::Document::new(&lang, f, 0, false, true, f.len() / 2 + 16), rerail_tape_format::newlines::Terminators::Newlines);
                }
                let (g0, t) = (crate::device::gpu_seconds_awaited(), std::time::Instant::now());
                let (out, launches) = batch(&mut q, &mut kept[..count], p1, p, &inputs[..count], 16, &mut ms[..count]);
                (wall, gpu) = (wall.min(t.elapsed()), gpu.min(crate::device::gpu_seconds_awaited() - g0));
                assert_eq!(launches, LEX_PHASES + Ph::PHASES, "{count} files of {bytes}: the launches");
                for (i, (_, z)) in out.iter().enumerate() {
                    assert!(z == &want_z[i], "{count} files of {bytes}: file {i}'s 16z");
                }
            }
            // The CPU: every core, a file a thread at a time, each thread its writer kept from round to round (the
            // first round grows them, and is not counted).
            let mut cpu = std::time::Duration::MAX;
            for round in 0..4 {
                let next = std::sync::atomic::AtomicUsize::new(0);
                let t = std::time::Instant::now();
                std::thread::scope(|sc| {
                    for w in cpu_writers.iter_mut().take(cores.min(count)) {
                        let (next, fs, inputs, lang) = (&next, &fs, &inputs, &lang);
                        sc.spawn(move || {
                            loop {
                                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                                if i >= count {
                                    break;
                                }
                                let f = &fs[i];
                                w.begin(&rerail_tape_format::f16::Document::new(lang, f, 0, true, true, f.len() / 2 + 16), rerail_tape_format::newlines::Terminators::Newlines);
                                rerail_json_aot::parse(&inputs[i].0, f.len(), w).unwrap();
                                let done = w.finish().unwrap();
                                w.recycle(std::hint::black_box(done).tape);
                            }
                        });
                    }
                });
                if round > 0 {
                    cpu = cpu.min(t.elapsed());
                }
            }
            let mbs = |d: std::time::Duration| total as f64 / d.as_secs_f64() / 1e6;
            let held: usize = kept[..count].iter().map(Kept::held).sum();
            eprintln!("  {count:>4} files of {:>4} KB: the device {wall:>10.2?} wall ({:>7.0} MB/s), {:>6.2} ms GPU ({:>7.0} MB/s); the CPU's {} threads {cpu:>10.2?} ({:>6.0} MB/s); device buffers held {} MB", bytes >> 10, mbs(wall), gpu * 1e3, total as f64 / gpu / 1e6, cores.min(count), mbs(cpu), held >> 20);
        }
    }
}

/// What finding better LZ4 matches would give 16z (the question of a suffix array or the matrix units finding them on
/// the device): the 2 MB file's tape stored as 16z with the device's greedy parse (`lz4_greedy`), LZ4's fast parse,
/// and LZ4's HC parse at levels 9 and 12 (12 the optimal parse: the most any match finder could give), each piece
/// stored as the encoder gives it where that saves a tenth. Its bytes and the CPU's time. Run by name: `--ignored
/// json_16z_match_finders`.
#[test]
#[ignore]
fn json_16z_match_finders() {
    let lang = json_lang();
    let f = json_of(2 << 20, 0);
    let mut w = json_writer(&lang, &f);
    rerail_json_aot::parse(&rerail_json_aot::padded(&f), f.len(), &mut w).unwrap();
    let t = w.finish().unwrap().tape.as_bytes().to_vec();
    let lz4 = |level: i32| {
        move |s: &[u8]| -> Vec<u8> {
            let cap = unsafe { lz4_sys::LZ4_compressBound(s.len() as i32) } as usize;
            let mut out = vec![0u8; cap];
            // SAFETY: `out` holds the bound's bytes.
            let n = unsafe {
                if level == 0 {
                    lz4_sys::LZ4_compress_default(s.as_ptr().cast(), out.as_mut_ptr().cast(), s.len() as i32, cap as i32)
                } else {
                    lz4_sys::LZ4_compress_HC(s.as_ptr().cast(), out.as_mut_ptr().cast(), s.len() as i32, cap as i32, level)
                }
            };
            out.truncate(n as usize);
            out
        }
    };
    eprintln!("a tape of {} bytes ({} bytes of JSON) as 16z:", t.len(), f.len());
    type Encoder = (&'static str, Box<dyn Fn(&[u8]) -> Vec<u8>>);
    let encoders: [Encoder; 4] = [("the device's greedy parse", Box::new(rerail_tape_format::f16::lz4_greedy)), ("LZ4's fast parse", Box::new(lz4(0))), ("LZ4 HC, level 9", Box::new(lz4(9))), ("LZ4 HC, level 12 (optimal)", Box::new(lz4(12)))];
    for (name, e) in &encoders {
        let t0 = std::time::Instant::now();
        let z = rerail_tape_format::f16::z_of(&t, e.as_ref()).unwrap();
        eprintln!("  {name:<28} {:>8} bytes ({:.1}% of the tape), {:?}", z.len(), 100.0 * z.len() as f64 / t.len() as f64, t0.elapsed());
    }
    // For reference: the whole tape as one LZ4 stream (matches across the pieces; no piece read on its own).
    for (name, level) in [("one stream, LZ4's fast parse", 0), ("one stream, LZ4 HC level 12", 12)] {
        let z = lz4(level)(&t);
        eprintln!("  {name:<28} {:>8} bytes ({:.1}% of the tape)", z.len(), 100.0 * z.len() as f64 / t.len() as f64);
    }
}

#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
/// Each of tier 2's kernels compiled cold, its time: the program's text salted in its code (a comment's salt finds the
/// device's cache), each kernel's pipeline made by `function`. Run by name: `--ignored json_tier2_compile_times`.
#[test]
#[ignore]
fn json_tier2_compile_times() {
    if crate::shared::get().is_none() {
        return;
    }
    let salt = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos() as u32 | 0x8000_0000;
    let text = rerail_json_aot::TIER2_UKL.replace("    r.phase = args.phase;\n", &format!("    r.phase = args.phase == {salt}u ? 0u : args.phase;\n"));
    assert_ne!(text, rerail_json_aot::TIER2_UKL);
    let t = std::time::Instant::now();
    let p = program("json_tier2_salted.uglykl", Box::leak(text.into_boxed_str())).unwrap();
    eprintln!("{}: the library {:?}", crate::device::backend(), t.elapsed());
    let mut total = std::time::Duration::ZERO;
    for name in ["json_t2_tokens", "json_t2_phases", "json_t2_zphases"] {
        let t = std::time::Instant::now();
        p.function(name).unwrap();
        total += t.elapsed();
        eprintln!("{}: {name} {:?}", crate::device::backend(), t.elapsed());
    }
    eprintln!("{}: every kernel {total:?}", crate::device::backend());
}

/// JSON's language for format 16 writers.
pub(crate) fn json_lang() -> rerail_tape_format::f16::Lang {
    let entries = rerail_json_aot::ENTRIES.iter().map(|&(kind, field, classes)| rerail_tape_format::tape::Entry { kind, field, flags: 0, alias: None, classes: classes.to_vec() }).collect();
    rerail_tape_format::f16::Lang::new(rerail_tape_format::tape::CodeTable::new(entries), rerail_json_aot::WIDTHS, 1).expect("a language")
}

/// A format 16 writer of `f`'s tape, its blocks' presence kept.
pub(crate) fn json_writer(lang: &rerail_tape_format::f16::Lang, f: &[u8]) -> rerail_tape_format::f16::Writer {
    rerail_tape_format::f16::Writer::new(lang, f, rerail_tape_format::newlines::Terminators::Newlines, 0, false, true, f.len() / 2 + 16)
}

/// A format 16 writer for the device's run from the middle: no size hint, its room the run's (`reserve_middle`,
/// `reserve_device_finish`), laid once.
fn json_device_writer(lang: &rerail_tape_format::f16::Lang, f: &[u8]) -> rerail_tape_format::f16::Writer {
    rerail_tape_format::f16::Writer::new(lang, f, rerail_tape_format::newlines::Terminators::Newlines, 0, false, true, 0)
}

#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
/// Files' chains from the bytes on the device at once (`files`, each padded, and its length), each phase one launch
/// of every file (its grid by the files), a barrier between phases; each file its own writer (begun), its rooms from
/// its averages (`kept`, a slot a file), the batch's buffers the first slot's. Tier 1 and the token pass of every
/// file, then a wait (tier 2's rooms are sized by their records); a file past tier 1's room runs the batch again with
/// what it needs (every file in the one set of buffers). Then tier 2 as phases and 16z of every file. Each file's run
/// and 16z bytes, and the launches.
#[allow(clippy::too_many_arguments)]
fn batch(q: &mut crate::device::ComputeQueue, kept: &mut [Kept], p1: &crate::kernels::Program, p: &crate::kernels::Program, files: &[(Vec<u8>, usize)], size: usize, ms: &mut [rerail_tape_format::f16::Writer]) -> (Vec<(Ph, Vec<u8>)>, u32) {
    q.set_concurrent(true);
    let mut rooms: Vec<usize> = files.iter().zip(kept.iter()).map(|((_, n), k)| k.records_room(*n)).collect();
    let mut launches = 0;
    let all = loop {
        let specs: Vec<(&[u8], usize, usize)> = files.iter().zip(&rooms).map(|((buf, n), &r)| (&buf[..], *n, r)).collect();
        let all = Lexes::lay(&mut kept[0], LEX_BATCH, &specs, t1_span());
        for phase in 0..LEX_PHASES {
            all.launch(q, p1, p, phase);
            launches += 1;
            if phase != LEX_TOKENS {
                q.memory_barrier();
            }
        }
        q.flush().await_().unwrap();
        let mut again = false;
        for (i, k) in kept.iter_mut().enumerate() {
            if let Some(need) = all.files[i].done(k) {
                rooms[i] = need;
                again = true;
            }
        }
        if !again {
            break all;
        }
    };
    let lexes: Vec<&Lex> = all.files.iter().collect();
    let phs = Phs::lay(&mut kept[0], &lexes, size, ms);
    for phase in 0..Ph::PHASES {
        phs.launch(q, p, phase);
        launches += 1;
        q.memory_barrier();
    }
    q.flush().await_().unwrap();
    q.set_concurrent(false);
    let out = phs
        .files
        .into_iter()
        .enumerate()
        .map(|(i, ph)| {
            assert_eq!(ph.verdict(), (0, 1), "{}: file {i}: the failure and the finish", crate::device::backend());
            let z = ph.z();
            (ph, z)
        })
        .collect();
    (out, launches)
}

#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
/// A batch of files (`batch`) on the device at once gives each file its own tape and 16z, the serial walk's and the
/// CPU phases' (with the device's encoder) byte for byte: every test file at once, then again (the kept buffers holding
/// the last batch's bytes).
#[test]
fn json_batch_gives_each_files_tape() {
    let Some(shared) = crate::shared::get() else {
        eprintln!("no device: the batch did not run");
        return;
    };
    let mut q = crate::device::ComputeQueue::new(&shared.queue);
    let p = tier2_program().unwrap_or_else(|e| panic!("{}: {e}", crate::device::backend()));
    let p1 = tier1_program().unwrap_or_else(|e| panic!("{}: {e}", crate::device::backend()));
    let lang = json_lang();
    let mut all: Vec<Vec<u8>> = files();
    all.extend(nested());
    // The files whose chunks the phases take (none refused at its place), each its serial tape and its 16z.
    let (mut wants, mut inputs, mut kept_files) = (Vec::new(), Vec::new(), Vec::new());
    for f in &all {
        let buf = rerail_json_aot::padded(f);
        let mut w = json_writer(&lang, f);
        if rerail_json_aot::parse(&buf, f.len(), &mut w).is_err() {
            continue;
        }
        let lx = rerail_json_aot::lex(&buf, f.len());
        let typed = rerail_json_aot::lex_typed(&buf, f.len(), LEX_BLOCKS);
        let toks = rerail_json_aot::middle::tokens(&buf, &typed.lexed, &typed.types, &rerail_json_aot::middle::in_order);
        if rerail_json_aot::middle::Phases::run(&buf, &lx, &toks, 16, &rerail_json_aot::middle::in_order).refused.is_some() {
            continue;
        }
        let want = w.finish().expect("the serial tape").tape.as_bytes().to_vec();
        wants.push((want, phases_z(&lang, f).expect("the 16z tape by phases")));
        inputs.push((buf, f.len()));
        kept_files.push(f.clone());
    }
    let mut kept: Vec<Kept> = (0..inputs.len()).map(|_| Kept::default()).collect();
    for round in 0..2 {
        let mut ms: Vec<_> = kept_files.iter().map(|f| json_writer(&lang, f)).collect();
        let (out, launches) = batch(&mut q, &mut kept, p1, p, &inputs, 16, &mut ms);
        assert_eq!(launches, LEX_PHASES + Ph::PHASES, "{}: round {round}: the launches", crate::device::backend());
        for (i, ((ph, z), m)) in out.iter().zip(ms.iter_mut()).enumerate() {
            assert!(z == &wants[i].1, "{}: round {round}, file {i}: the 16z tape", crate::device::backend());
            assert!(ph.tape(m).tape.as_bytes() == &wants[i].0[..], "{}: round {round}, file {i}: the tape", crate::device::backend());
        }
    }
    eprintln!("{}: {} files at once, twice: each file's tape and 16z its own", crate::device::backend(), inputs.len());
}

#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
/// The launches are a fixed count, whatever the file (decision 0726's four functions, version 4, step 5): the
/// smallest file (`[]`, one leaf) and the largest of the tests (2 MB), each alone and the two at once, from the bytes
/// to 16z, each in `LEX_PHASES + Ph::PHASES` launches (tier 1's three, the token pass and the long pass, tier 2's twelve), each file's
/// tape and 16z its own.
#[test]
fn json_launches_are_fixed() {
    let Some(shared) = crate::shared::get() else {
        eprintln!("no device: the launches did not run");
        return;
    };
    let mut q = crate::device::ComputeQueue::new(&shared.queue);
    let p = tier2_program().unwrap_or_else(|e| panic!("{}: {e}", crate::device::backend()));
    let p1 = tier1_program().unwrap_or_else(|e| panic!("{}: {e}", crate::device::backend()));
    let lang = json_lang();
    let (small, large) = (b"[]".to_vec(), json_of(2 << 20, 0));
    let want: Vec<(Vec<u8>, Vec<u8>)> = [&small, &large]
        .iter()
        .map(|f| {
            let mut w = json_writer(&lang, f);
            rerail_json_aot::parse(&rerail_json_aot::padded(f), f.len(), &mut w).expect("parses");
            (w.finish().expect("the serial tape").tape.as_bytes().to_vec(), phases_z(&lang, f).expect("the 16z tape by phases"))
        })
        .collect();
    let mut kept = vec![Kept::default(), Kept::default()];
    for which in [&[0usize][..], &[1], &[0, 1]] {
        let inputs: Vec<(Vec<u8>, usize)> = which.iter().map(|&i| [&small, &large][i]).map(|f| (rerail_json_aot::padded(f), f.len())).collect();
        let mut ms: Vec<_> = which.iter().map(|&i| json_writer(&lang, [&small, &large][i])).collect();
        let (out, launches) = batch(&mut q, &mut kept[..which.len()], p1, p, &inputs, 16, &mut ms);
        assert_eq!(launches, LEX_PHASES + Ph::PHASES, "{}: files {which:?}: the launches", crate::device::backend());
        for ((ph, z), (m, &i)) in out.iter().zip(ms.iter_mut().zip(which)) {
            assert!(z == &want[i].1, "{}: files {which:?}: file {i}'s 16z", crate::device::backend());
            assert!(ph.tape(m).tape.as_bytes() == &want[i].0[..], "{}: files {which:?}: file {i}'s tape", crate::device::backend());
        }
    }
    eprintln!("{}: the smallest file (2 bytes) and the largest ({} bytes), alone and at once: {} launches each", crate::device::backend(), large.len(), LEX_PHASES + Ph::PHASES);
}

#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
/// The programs' threadgroups: `RERAIL_T2_GROUPS` (the timings' knob), else 512 (on the M3 Max, 2 MB of JSON: tier 2's
/// phases 11.6 ms of GPU at 64, 7.4 at 512, 7.9 at 2,048).
fn groups() -> u64 {
    std::env::var("RERAIL_T2_GROUPS").ok().and_then(|v| v.parse().ok()).unwrap_or(512)
}

/// Tier 1's chunks on the CPU: `LEX_BLOCKS` blocks of 64 bytes.
const LEX_BLOCKS: usize = 256;





/// Nested JSON for pass 1: levels closed far below a chunk's entry, objects in arrays in objects, and closers that
/// do not match their openers (a broken word).
fn nested() -> Vec<Vec<u8>> {
    let mut v = Vec::new();
    let mut f = String::new();
    for i in 0..60 {
        f.push_str(if i % 2 == 0 { "[" } else { "{\"k\": " });
    }
    f.push('1');
    for i in (0..60).rev() {
        f.push_str(if i % 2 == 0 { ", 2]" } else { "}" });
    }
    v.push(f.into_bytes());
    v.push(b"{\"a\": [1, {\"b\": [2, 3, {\"c\": {}}], \"d\": []}, [[[\"x\"]]]], \"e\": {\"f\": [null, true]}}".to_vec());
    v.push(b"[{\"a\": [1, 2}, 3]".to_vec());
    v.push(b"{\"a\": {\"b\": [1, 2]]}".to_vec());
    v.push(format!("[{}]", (0..200).map(|i| format!("{{\"x\": [{}]}}", "[1, 2], ".repeat(i % 4) + "0")).collect::<Vec<_>>().join(", ")).into_bytes());
    v
}

#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
#[repr(C)]
#[derive(Clone, Copy)]
struct T2PArgs {
    phase: u32,
    pad: u32,
}
#[cfg(any())]
unsafe impl Pod for T2PArgs {}

/// The runner's header and the program's (`<ukl/phases_run.h>`, `<ukl/t2_phases.h>`).
#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
const PH_H: usize = 200;
#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
const T2_H: usize = PH_H + 80;


#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
/// `file`'s 16z by the CPU's phases (`parse_phases`, then `finish_by_phases_with`) with the device's encoder
/// (`lz4_greedy`), where it parses: what the device's 16z by phases is.
fn phases_z(lang: &rerail_tape_format::f16::Lang, file: &[u8]) -> Option<Vec<u8>> {
    use rerail_json_aot::middle;
    let buf = rerail_json_aot::padded(file);
    let order: middle::Order<'_> = &middle::in_order;
    let mut zw = rerail_tape_format::f16::Writer::empty();
    let doc = rerail_tape_format::f16::Document { lang, source: file, tag: 0, z: true, blocks: true, nodes: file.len() / 2 + 16 };
    let counted = rerail_json_aot::lex_count(&buf, file.len(), 64, order);
    let mut typed = None;
    zw.begin_with(&doc, |out| typed = Some(counted.write(Some(out), order)));
    let typed = typed.expect("lexed");
    middle::parse_phases(&buf, &typed.lexed, &typed.types, &mut zw, 64, order).ok()?;
    Some(zw.finish_by_phases_with(&rerail_tape_format::phases::in_order, Some(&rerail_tape_format::f16::lz4_greedy)).expect("the 16z tape by phases").tape.as_bytes().to_vec())
}

#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
/// A file's tier 2 as phases on the device (`<ukl/t2_phases.h>`: `json_t2_phases`, and `json_t2_zphases` for 16z's
/// phases of group items), its parts in its batch's buffers (`Phs`), from tier 1's records and the token pass's
/// answers: its rooms from the records' bound, the writer's region handed over, the tape finished there and stored as
/// 16z.
struct Ph {
    pb: crate::device::Buffer,
    ab: crate::device::Buffer,
    tb: crate::device::Buffer,
    zb: crate::device::Buffer,
    /// Its parts' places in the batch's buffers, in bytes: its pool, arrivals, arrays, levels, region, frames, 16z.
    off: [u64; 7],
    room: usize,
    aroom: usize,
    region: usize,
    zroom: usize,
    /// The layout's inputs (`t2_layout`): the records a chunk, the records' room, the blocks' room.
    lay: [u32; 3],
}

#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
/// A batch's files' tier 2 (`Phs::lay`): each file's parts where its row of `table` says (the kernels' `files`), its
/// tier 1's where its row of tier 1's table says, the same row; each phase launched once for every file, the grid the
/// widest file's items by the files.
struct Phs {
    files: Vec<Ph>,
    table: crate::device::Buffer,
    /// Tier 1's buffers and table (every file's in the same ones).
    lex: [crate::device::Buffer; 5],
    meet: crate::device::Buffer,
    rb: crate::device::Buffer,
    fb: crate::device::Buffer,
    /// The groups a file of the lane phases and of the group phases (the widest file's items).
    groups: [u64; 2],
}

#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
impl Ph {
    /// The program's phases (`UKL_T2_PHASES`), and those of group items (16z's three).
    const PHASES: u32 = 12;
    const GROUP: [u32; 3] = [9, 10, 11];

    /// Laid, every phase launched, a barrier between each, and waited for: a batch of one.
    fn go(q: &mut crate::device::ComputeQueue, kept: &mut Kept, p: &crate::kernels::Program, lex: &Lex, size: usize, mw: &mut rerail_tape_format::f16::Writer) -> Ph {
        let phs = Phs::lay(kept, &[lex], size, std::slice::from_mut(mw));
        for phase in 0..Ph::PHASES {
            phs.launch(q, p, phase);
            q.memory_barrier();
        }
        q.flush().await_().unwrap();
        phs.files.into_iter().next().expect("the file")
    }

    /// Array `x`'s offset in the arrays (`t2_layout`'s, `<ukl/t2_phases.h>`'s `ukl_t2_at`).
    fn at(&self, x: u32) -> usize {
        rerail_json_aot::layout::t2_layout(self.lay[0], self.lay[1], self.lay[2], rerail_json_aot::layout::LAY_ARRAYS + x) as usize
    }

    /// Its pool's first `n` words, its arrays', its region's bytes and its 16z's.
    fn pool(&self, n: usize) -> Vec<u32> {
        Lex::part(&self.pb, self.off[0], n)
    }
    fn arrays(&self, n: usize) -> Vec<u32> {
        Lex::part(&self.ab, self.off[2], n)
    }
    fn bytes(b: &crate::device::Buffer, at: u64, n: usize) -> Vec<u8> {
        assert!(at as usize + n <= b.length() as usize);
        // SAFETY: the buffer holds `n` bytes from `at`; no launch runs while the host reads them.
        unsafe { std::slice::from_raw_parts(b.contents().cast::<u8>().add(at as usize), n).to_vec() }
    }

    /// The pool's header: the failure (0 none) and whether the tape finished.
    fn verdict(&self) -> (u32, u32) {
        let m = self.pool(T2_H);
        (m[2], m[PH_H + 66])
    }

    /// The finished tape, taken by the writer that handed its region over.
    fn tape(&self, mw: &mut rerail_tape_format::f16::Writer) -> rerail_tape_format::f16::Finished {
        mw.from_device_region(&Ph::bytes(&self.tb, self.off[4], self.region));
        mw.finished_on_device().expect("the tape finished on the device")
    }

    /// The 16z tape.
    fn z(&self) -> Vec<u8> {
        let end = self.pool(T2_H)[PH_H + 62] as usize;
        assert!(end > 0 && end <= self.zroom, "{}: 16z's end {end} in its room of {}", crate::device::backend(), self.zroom);
        Ph::bytes(&self.zb, self.off[6], end)
    }
}

#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
impl Phs {
    /// The rooms of each of `lexes`' files (one batch's, in its rows' order) in chunks of `size` records, from its
    /// records' bound, at its own places (256-byte aligned) in `kept`'s buffers; each writer of `ms` (begun) hands its
    /// region over; each pool's header set; the table of places.
    fn lay(kept: &mut Kept, lexes: &[&Lex], size: usize, ms: &mut [rerail_tape_format::f16::Writer]) -> Phs {
        use rerail_json_aot::layout::{LAY_AROOM, LAY_MS, LAY_NT, LAY_ROOM, t2_layout};
        assert!(lexes.iter().enumerate().all(|(f, l)| l.row == f && l.src.contents() == lexes[0].src.contents()), "one batch's files, in its rows' order");
        let up = |x: usize| x.next_multiple_of(256);
        struct Shape {
            lay: [u32; 3],
            room: usize,
            aroom: usize,
            ms: usize,
            region: usize,
            zroom: usize,
            bytes: [usize; 7],
            items: [usize; 2],
        }
        let shapes: Vec<Shape> = lexes
            .iter()
            .zip(ms.iter_mut())
            .map(|(lex, mw)| {
                let count = lex.said().1;
                let chunks = (lex.records + 1).div_ceil(size);
                let most = 1 + count + lex.token_nodes();
                let most_blocks = most.div_ceil(1024).max(1);
                // The layout the phases compute (`t2_layout`), from the records' room and the blocks'.
                let lay = [size as u32, lex.records as u32, most_blocks as u32];
                let at = |k: u32| t2_layout(lay[0], lay[1], lay[2], k) as usize;
                let (room, aroom, ms) = (at(LAY_ROOM), at(LAY_AROOM), at(LAY_MS));
                // The writer's region, with room for the nodes the records and their tokens can make.
                mw.reserve_run(most, (1024 + 1) * 3 + 1);
                mw.final_as_written();
                mw.reserve_device_finish(most);
                let region = mw.device_region_len();
                let zroom = region + 9 * 4 * most_blocks + 256;
                let bytes = [4 * room, 4 * LAY_NT as usize * ms, 4 * aroom, 1024 * chunks, region, 4 * 25 * (lex.records + 1 + chunks), zroom];
                Shape { lay, room, aroom, ms, region, zroom, bytes, items: [chunks.max(4 * most_blocks), 4 * most_blocks + 64] }
            })
            .collect();
        let mut ends = [0usize; 7];
        let offs: Vec<[u64; 7]> = shapes
            .iter()
            .map(|sh| {
                core::array::from_fn(|k| {
                    let a = ends[k];
                    ends[k] = up(a + sh.bytes[k]);
                    a as u64
                })
            })
            .collect();
        let names = ["phases pool", "phases meet", "phases arrays", "phases rets", "phases region", "phases frames", "phases z"];
        let pb = kept.get(names[0], ends[0]);
        let meet = kept.meet(names[1], ends[1] / 4);
        let (ab, rb, tb, fb, zb) = (kept.get(names[2], ends[2]), kept.get(names[3], ends[3]), kept.get(names[4], ends[4]), kept.get(names[5], ends[5]), kept.get(names[6], ends[6]));
        let table = kept.get("phases files", 28 * lexes.len());
        // SAFETY: no launch runs on these buffers while the host reads or writes them here.
        let rows = unsafe { words_of(&table, 7 * lexes.len()) };
        let mut files = Vec::new();
        for (f, ((sh, off), mw)) in shapes.iter().zip(&offs).zip(ms.iter_mut()).enumerate() {
            // SAFETY: the buffer holds the region from its place; no launch runs while the host writes it.
            mw.device_region_into(unsafe { std::slice::from_raw_parts_mut(tb.contents().cast::<u8>().add(off[4] as usize), sh.region) });
            let epoch = kept.next_epoch();
            // SAFETY: the pool holds the file's header at its place; no launch runs.
            let h = unsafe { std::slice::from_raw_parts_mut(pb.contents().cast::<u8>().add(off[0] as usize).cast::<u32>(), T2_H) };
            h.fill(0);
            (h[0], h[1]) = (epoch, sh.ms as u32);
            (h[PH_H], h[PH_H + 3], h[PH_H + 28], h[PH_H + 50]) = (sh.lay[0], sh.lay[1], sh.lay[2], sh.zroom as u32);
            // None refused at its place, none stopped.
            (h[PH_H + 18], h[PH_H + 68]) = (u32::MAX, u32::MAX);
            // Its row: the places in words, but the levels', the region's and 16z's in bytes.
            for k in 0..7 {
                rows[7 * f + k] = if matches!(k, 3 | 4 | 6) { off[k] as u32 } else { (off[k] / 4) as u32 };
            }
            files.push(Ph { pb: pb.clone(), ab: ab.clone(), tb: tb.clone(), zb: zb.clone(), off: *off, room: sh.room, aroom: sh.aroom, region: sh.region, zroom: sh.zroom, lay: sh.lay });
        }
        let widest = |k: usize| shapes.iter().map(|sh| sh.items[k]).max().unwrap_or(1);
        let l = lexes[0];
        Phs {
            files,
            table,
            lex: [l.src.clone(), l.starts.clone(), l.pool.clone(), l.tokens.clone(), l.table.clone()],
            meet,
            rb,
            fb,
            groups: [groups().min(widest(0).div_ceil(64) as u64).max(1), groups().min(widest(1) as u64).max(1)],
        }
    }

    /// Phase `phase`'s launch, every file's at once (the grid's rows the files).
    fn launch(&self, q: &mut crate::device::ComputeQueue, p: &crate::kernels::Program, phase: u32) {
        let args = T2PArgs { phase, pad: 0 };
        let (f, [src, starts, lexed, toks, lexfiles]) = (&self.files[0], &self.lex);
        let nf = self.files.len() as u64;
        if Ph::GROUP.contains(&phase) {
            launch(q, p.function("json_t2_zphases").unwrap())
                .value("args", &args)
                .buffer("src", src)
                .buffer("starts", starts)
                .buffer("lexed", lexed)
                .buffer("pool", &f.pb)
                .buffer("meet", &self.meet)
                .buffer("arrays", &f.ab)
                .buffer("t", &f.tb)
                .buffer("z", &f.zb)
                .buffer("lexfiles", lexfiles)
                .buffer("files", &self.table)
                .run(&[self.groups[1], nf], &[crate::device::simd_width() as u64, 1])
                .unwrap();
        } else {
            launch(q, p.function("json_t2_phases").unwrap())
                .value("args", &args)
                .buffer("src", src)
                .buffer("starts", starts)
                .buffer("lexed", lexed)
                .buffer("pool", &f.pb)
                .buffer("meet", &self.meet)
                .buffer("arrays", &f.ab)
                .buffer("toks", toks)
                .buffer("rets", &self.rb)
                .buffer("t", &f.tb)
                .buffer("f2", &self.fb)
                .buffer("lexfiles", lexfiles)
                .buffer("files", &self.table)
                .run(&[self.groups[0], nf], &[64, 1])
                .unwrap();
        }
    }
}

#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
/// The frame walk on Part 1's tree (`f_find`, printed), a thread a query: query `j`'s chunk, level, leaves, the
/// tree's offset in the pool, the sums' and the frames' in the arrays in; the frame's words (`FRAME_W`) and the walk's
/// answer (0: found) out.
const F_LEVELS_UKL: &str = r#"
UKL_DEFINE_KERNEL(tier2, json_t2_test_frames,
               ROBUFFER, uint32_t, pool,   "[pool]",
               ROBUFFER, uint32_t, arrays, "[arrays]",
               RWBUFFER, uint32_t, q,      "[8 * n + 1]",
               GID0,     uint32_t, j,      )
{
    if (j >= q[0])
        return;
    UKL_GLOBAL uint32_t* x = q + 1u + 8u * j;
    uint32_t c = x[0], l = x[1], leaves = x[2], to = x[3], oa = x[4], of = x[5];
    x[5] = json_t2_f_find(pool + to, leaves, arrays + oa, arrays + of, c, l, x);
}
"#;

#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
/// The frame walk on the device for the CPU's phases `ph` (`rc` chunks) as the device ran them (`dev`): every live
/// chunk's frames at its start, the CPU's walk's (`Phases::frames_at`). The frames checked.
fn f_on_the_device(q: &mut crate::device::ComputeQueue, kept: &mut Kept, ph: &rerail_json_aot::middle::Phases, rc: usize, dev: &Ph, at: &dyn Fn(&str) -> String) -> usize {
    use rerail_json_aot::layout::{LAY_TREES, T_PART1, t2_layout};
    use rerail_json_aot::middle;
    let to = t2_layout(dev.lay[0], dev.lay[1], dev.lay[2], LAY_TREES + 2 * T_PART1);
    let (mut qs, mut want) = (vec![0u32], Vec::new());
    for c in 0..rc {
        if ph.place(c) >= middle::STEP_PLACES {
            continue;
        }
        for (l, f) in ph.frame_levels(c).zip(ph.frames_at(c)) {
            if want.len() >= 1 << 20 {
                break;
            }
            qs.extend_from_slice(&[c as u32, l, rc as u32, to, dev.at(O_AT) as u32, dev.at(O_FRAMES) as u32, 0, 0]);
            want.push((c, l, [f.node, f.kids, f.last, f.start as u32, (f.start >> 32) as u32, 0]));
        }
    }
    if want.is_empty() {
        return 0;
    }
    qs[0] = want.len() as u32;
    let p = program("json_tier2_frames.uglykl", &format!("{}{}", rerail_json_aot::TIER2_UKL, F_LEVELS_UKL)).unwrap_or_else(|e| panic!("{}: {e}", crate::device::backend()));
    let qb = kept.get("the frame walk's queries", 4 * qs.len());
    // SAFETY: no launch runs on these buffers while the host reads or writes them here.
    unsafe { words_of(&qb, qs.len()) }.copy_from_slice(&qs);
    launch(q, p.function("json_t2_test_frames").unwrap())
        .buffer_at("pool", &dev.pb, dev.off[0])
        .buffer_at("arrays", &dev.ab, dev.off[2])
        .buffer("q", &qb)
        .run(&[want.len().div_ceil(64) as u64], &[64])
        .unwrap();
    q.flush().await_().unwrap();
    let got: Vec<u32> = read::<u32>(&qb, qs.len());
    for (j, (c, l, w)) in want.iter().enumerate() {
        assert_eq!(&got[1 + 8 * j..7 + 8 * j], &w[..], "{}", at(&format!("chunk {c}'s frame {l} by the frame walk on the device")));
    }
    want.len()
}

#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
/// B on the device for a file in chunks of `size` (its pool `m`, its arrays `arr`): its tree's nodes and its pushed
/// kinds are the CPU's phases' (`ph`), and the walk on the device gives every chunk's every level the CPU's walk does.
/// The levels checked.
fn b_on_the_device(q: &mut crate::device::ComputeQueue, kept: &mut Kept, ph: &rerail_json_aot::middle::Phases, dev: &Ph, m: &[u32], arr: &[u32], at: &dyn Fn(&str) -> String) -> usize {
    use rerail_json_aot::middle::phases::{B_W, b_find, b_merge};
    let (sums, outs) = (&ph.b_sums, &ph.b_outs);
    let mut total = [0u32; B_W];
    // SAFETY: `B_W` words each.
    unsafe { b_merge(sums.last().unwrap(), outs.last().unwrap(), total.as_mut_ptr()) };
    let (nodes, anti, opens) = (&ph.b_nodes, &ph.anti, &ph.opens);
    let lay = |k: u32| rerail_json_aot::layout::t2_layout(dev.lay[0], dev.lay[1], dev.lay[2], k) as usize;
    let to = lay(rerail_json_aot::layout::LAY_TREES + 2 * rerail_json_aot::layout::T_BR);
    assert!(m[to..to + nodes.len()] == nodes[..], "{}", at("B's tree"));
    let (oa, oo) = (dev.at(O_ANTI), dev.at(O_OPENS));
    assert!(arr[oa..oa + anti.len()] == anti[..], "{}", at("B's anti-opens' kinds"));
    assert!(arr[oo..oo + opens.len()] == opens[..], "{}", at("B's opens' kinds"));
    let size = dev.lay[0] as usize;
    // Every chunk's every level at its start, by the walk on the device, up to a refusal.
    let mut qs = vec![0u32];
    let mut want = Vec::new();
    for c in 0..outs.len() {
        if total[4] != u32::MAX && (c * size) as u32 >= total[4] || sums[c][0] != 0 {
            break;
        }
        let (dc, noc) = (sums[c][1], sums[c][3]);
        for l in 1..=dc {
            if want.len() >= 1 << 20 {
                break;
            }
            qs.extend_from_slice(&[c as u32, dc, noc, l, outs.len() as u32, to as u32, oo as u32]);
            let p = b_find(nodes, outs.len(), c, dc, noc, l);
            want.push(if p == u32::MAX { p } else { opens[p as usize] });
        }
    }
    if want.is_empty() {
        return 0;
    }
    qs[0] = want.len() as u32;
    let p = program("json_tier2_levels.uglykl", &format!("{}{}", rerail_json_aot::TIER2_UKL, B_LEVELS_UKL)).unwrap_or_else(|e| panic!("{}: {e}", crate::device::backend()));
    let qb = kept.get("B's queries", 4 * qs.len());
    // SAFETY: no launch runs on these buffers while the host reads or writes them here.
    unsafe { words_of(&qb, qs.len()) }.copy_from_slice(&qs);
    launch(q, p.function("json_t2_test_levels").unwrap())
        .buffer_at("pool", &dev.pb, dev.off[0])
        .buffer_at("arrays", &dev.ab, dev.off[2])
        .buffer("q", &qb)
        .run(&[want.len().div_ceil(64) as u64], &[64])
        .unwrap();
    q.flush().await_().unwrap();
    let got: Vec<u32> = read::<u32>(&qb, qs.len());
    for (j, &w) in want.iter().enumerate() {
        assert_eq!(got[1 + 7 * j], w, "{}", at(&format!("query {j}: chunk {}'s level {}", qs[1 + 7 * j], qs[4 + 7 * j])));
    }
    want.len()
}

#[cfg(any())] // tier 2 as phases: its code removed until the compiler generates it
/// Tier 2 as phases on the device (`json_t2_phases`, `<ukl/t2_phases.h>`) from tier 1's records on the device, for
/// the files, the nested trees and a file of like pieces, in chunks of 1, 7 and 64 records: B's tree and pushes, Part
/// 1's tree, each chunk's sum and the frames pushed (Part 2a) are the CPU phases' (`Phases::run`) word for word, the
/// walks on their trees on the device the CPU's; the refusals are the CPU's; the rows written once (Part 2b) and the
/// side lists placed (Part 2c) finish into the serial walk's tape byte for byte, and its 16z is the CPU phases' with
/// the device's encoder.
#[test]
fn json_tier2_phases_are_the_cpus() {
    use rerail_json_aot::middle;
    let Some(shared) = crate::shared::get() else {
        eprintln!("no device: tier 2 as phases did not run");
        return;
    };
    let mut q = crate::device::ComputeQueue::new(&shared.queue);
    // Its averages far too small: tier 1 runs past its room, and again with what it says it needs.
    let mut kept = Kept::tight();
    let p1 = tier1_program().unwrap_or_else(|e| panic!("{}: {e}", crate::device::backend()));
    let p2 = tier2_program().unwrap_or_else(|e| panic!("{}: {e}", crate::device::backend()));
    let (mut runs, mut refusals, mut tapes, mut bytes, mut zbytes, mut repeats) = (0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
    let (mut brackets, mut frames) = (0usize, 0usize);
    let lang = json_lang();
    // And an array of one value 30,000 times: its blocks' pieces repeat (16z's repeats).
    let alike = {
        let mut v = b"[".to_vec();
        v.extend(std::iter::repeat_n(&b"7,"[..], 30_000).flatten());
        v.extend_from_slice(b"7]");
        v
    };
    for (k, file) in files().into_iter().chain(nested()).chain([alike]).enumerate() {
        let buf = rerail_json_aot::padded(&file);
        let n = file.len();
        let lex = Lex::go(&mut q, &mut kept, p1, p2, &buf, n, t1_span());
        let (refused, count, _) = lex.said();
        if refused {
            continue;
        }
        let typed = rerail_json_aot::lex_typed(&buf, n, LEX_BLOCKS);
        let toks = middle::tokens(&buf, &typed.lexed, &typed.types, &middle::in_order);
        // The serial walk's finished tape, where it parses.
        let lx = rerail_json_aot::lex(&buf, n);
        let mut sw = json_writer(&lang, &file);
        let want = rerail_json_aot::parse_lexed(&buf, &lx, &mut sw).ok().map(|()| sw.finish().expect("the serial tape").tape.as_bytes().to_vec());
        // And its 16z by the CPU's phases with the device's encoder.
        let want_z = phases_z(&lang, &file);
        for size in [1usize, 7, 64] {
            let at = |what: &str| format!("{}: file {k}, chunks of {size}: {what}", crate::device::backend());
            let mut mw = json_writer(&lang, &file);
            let dev = Ph::go(&mut q, &mut kept, p2, &lex, size, &mut mw);
            let (room, aroom, region, zroom) = (dev.room, dev.aroom, dev.region, dev.zroom);
            let lay = |k: u32| rerail_json_aot::layout::t2_layout(dev.lay[0], dev.lay[1], dev.lay[2], k) as usize;
            let m: Vec<u32> = dev.pool(room);
            let arr: Vec<u32> = dev.arrays(aroom);
            let ph = middle::Phases::run(&buf, &typed.lexed, &toks, size, &middle::in_order);
            // B: its tree and its pushes the CPU's, word for word; the walk on the device the CPU's walk.
            brackets += b_on_the_device(&mut q, &mut kept, &ph, &dev, &m, &arr, &at);
            // Part 1 and Part 2a: Part 1's tree, each chunk's sum and the frames pushed the CPU's, word for word, and the
            // first chunk refused; the frame walk on the device the CPU's.
            let rc = (count + 1).div_ceil(size);
            let tp = lay(rerail_json_aot::layout::LAY_TREES + 2 * rerail_json_aot::layout::T_PART1);
            if let Some(x) = (0..ph.part1.len()).find(|&x| m[tp + x] != ph.part1[x]) {
                panic!("{}", at(&format!("Part 1's tree's word {x} of {}: {}, the CPU's {}", ph.part1.len(), m[tp + x], ph.part1[x])));
            }
            let oat = dev.at(O_AT);
            assert!(arr[oat..oat + ph.at.len()] == ph.at[..], "{}", at("each chunk's sum (Part 2a's)"));
            let refused_at = m[PH_H + 18];
            assert_eq!(refused_at, ph.refused.map_or(u32::MAX, |c| c as u32), "{}", at("the chunk refused"));
            if ph.refused.is_none() {
                let of = dev.at(O_FRAMES);
                assert!(arr[of..of + ph.frames.len()] == ph.frames[..], "{}", at("the frames pushed (Part 2a's)"));
                frames += f_on_the_device(&mut q, &mut kept, &ph, rc, &dev, &at);
            }
            if ph.refused.is_some() {
                refusals += 1;
                runs += 1;
                continue;
            }
            // Part 2b, Part 2c and F: the tape finished on the device, the serial walk's byte for byte.
            assert_eq!((m[2], m[PH_H + 66]), (0, 1), "{}", at(&format!("the failure and the finish (the first chunk stopped: {})", m[PH_H + 68])));
            mw.from_device_region(&Ph::bytes(&dev.tb, dev.off[4], region));
            let have = mw.finished_on_device().expect("the tape finished on the device").tape.as_bytes().to_vec();
            let want = want.as_ref().expect("the serial walk parses what the phases do");
            assert!(have == *want, "{}", at(&format!("the tape differs at byte {:?} of {} ({} bytes)", have.iter().zip(want).position(|(a, b)| a != b), want.len(), have.len())));
            tapes += 1;
            bytes += have.len();
            // Z: 16z by phases on the device, the CPU phases' with the device's encoder.
            let zend = m[PH_H + 62] as usize;
            assert!(zend > 0 && zend <= zroom, "{}", at(&format!("16z's end {zend} in its room of {zroom}")));
            let z = Ph::bytes(&dev.zb, dev.off[6], zend);
            let want_z = want_z.as_ref().expect("the 16z tape by phases");
            let fields = |t: &[u8]| (0..7).map(|k| u32::from_le_bytes(t[88 + 4 * k..92 + 4 * k].try_into().unwrap()) as usize).collect::<Vec<_>>();
            let kinds = |t: &[u8]| {
                let f = fields(t);
                let ks = &t[f[5]..f[6].min(t.len())];
                (0..3).map(|k| ks.iter().filter(|&&x| x == k).count()).collect::<Vec<_>>()
            };
            assert!(z == *want_z, "{}", at(&format!("the 16z tape differs at byte {:?} of {} ({} bytes): fields {:?} against {:?}, kinds {:?} against {:?}", z.iter().zip(want_z).position(|(a, b)| a != b), want_z.len(), z.len(), fields(&z), fields(want_z), kinds(&z), kinds(want_z))));
            zbytes += z.len();
            repeats += kinds(&z)[2];
            runs += 1;
        }
    }
    assert!(repeats > 0, "{}: no piece repeated", crate::device::backend());
    assert!(kept.bails.iter().any(|b| b.0 == "tier 1's records"), "{}: tier 1 never ran past its room: {:?}", crate::device::backend(), kept.bails);
    eprintln!("{}: B's tree and pushes the CPU's, {brackets} chunks' levels by the walk on the device the CPU's walk's", crate::device::backend());
    eprintln!("{}: Part 1's tree, each chunk's sum and the frames pushed the CPU's, {frames} chunks' frames by the frame walk on the device the CPU's", crate::device::backend());
    eprintln!("{}: tier 2 as phases on the device, B, Part 1, Part 2a, the rows once (Part 2b) and the side lists placed (Part 2c): {runs} runs ({refusals} refused at a chunk's place, the CPU's); {tapes} tapes finished on the device, the serial walk's, {bytes} bytes; stored as 16z by phases, the CPU phases' with the device's encoder, {zbytes} bytes, {repeats} pieces repeats", crate::device::backend());
}
