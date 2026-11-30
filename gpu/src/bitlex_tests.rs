//! Bitlex's tiers printed as UKL (decision 0726), on the process's device: each pass's kernels compute what the tier's
//! Rust computes, chunk by chunk.

use crate::kernels::{alloc, launch, program, read};
use crate::Pod;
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
    let p1 = tier1_program().unwrap_or_else(|e| panic!("{}: {e}", crate::device::backend()));
    let p2 = tier2_program().unwrap_or_else(|e| panic!("{}: {e}", crate::device::backend()));
    let mut all = files();
    all.push(b"[1, -0, 0.5, 1e9, -12.75E-3, 01, 1., -, 1e, true, false, null, tru, nul, \"\\ud83d\\ude00\", \"\\ud83d\", \"\\ude00\", \"\\u12\", \"\\x\", \"\"]".to_vec());
    all.push(b"{\"k\": 3truex}".to_vec());
    let (mut spans_run, mut records, mut tokens_refused, mut refusals, mut longs) = (0usize, 0usize, 0usize, 0usize, 0usize);
    for (k, f) in all.iter().enumerate().flat_map(|kf| [(kf, 0u8), (kf, 1), (kf, 3)]).map(|(kf, g)| {
        T1_WRITE_G.store(g, std::sync::atomic::Ordering::Relaxed);
        kf
    }) {
        let buf = rerail_json_aot::padded(f);
        let n = f.len();
        let off = if f.starts_with(&[0xef, 0xbb, 0xbf]) { 3 } else { 0 };
        let nw = (n - off).div_ceil(64);
        for blocks in [1usize, 3, 16] {
            let at = |what: &str| format!("{}: file {k}, spans of {blocks}, {}: {what}", crate::device::backend(), t1_kernel(2));
            let lex = Lex::go(&mut q, &mut kept, p1, p2, &buf, n, blocks);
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
            if t1_shape() == 2 {
                // Each lane block's masks and ranks, from the CPU's records and types.
                let (lb, chunk) = (lane_bytes(), crate::device::simd_width() as usize * blocks * 64);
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
            longs += lex.pool_words(32)[24] as usize;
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
    let lex = Lex::go(&mut q, &mut tight, p1, p2, &buf, n, 16);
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
            w.begin(&theirs, &f, rerail_tape_format::newlines::Terminators::Newlines, 0, z, true, nodes);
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
            w.begin(&lang, &f, rerail_tape_format::newlines::Terminators::Newlines, 0, z, true, nodes);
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
            m.begin(&lang, &f, rerail_tape_format::newlines::Terminators::Newlines, 0, false, true, f.len() / 2 + 16);
            let (g0, t) = (crate::device::gpu_seconds_awaited(), std::time::Instant::now());
            let lex = Lex::go(&mut q, &mut kept, p1, p, &buf, n, t1_span());
            let (gl, tl) = (crate::device::gpu_seconds_awaited(), t.elapsed());
            let phs = Phs::lay(&mut kept, &[&lex], size, std::slice::from_mut(&mut m));
            let tp = t.elapsed();
            let mut each = [0f64; Ph::PHASES as usize];
            for phase in 0..Ph::PHASES {
                let g = crate::device::gpu_seconds_awaited();
                phs.launch(&mut q, p, phase);
                q.barrier();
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

/// The program's phases (`<ukl/t2_phases.h>`'s numbers) by the page's names: each name's first and past-last phase.
const PHASE_GROUPS: [(&str, usize, usize); 9] = [("B", 0, 2), ("Part 1", 2, 3), ("Part 2a", 3, 4), ("Part 2b", 4, 5), ("Part 2c", 5, 6), ("F1", 6, 7), ("F2 + Z1", 7, 8), ("Z2", 8, 9), ("16z", 9, 12)];

/// The device's stored shape of tier 1 (`RERAIL_T1_SHAPE`, `<ukl/warp.h>`'s `UKL_T1_SHAPE`): 2 (the default) each lane
/// block's masks and ranks (no COUNT: CARRY, WRITE_G, BASES, then the token pass a thread a lane block), 0 the
/// records' lists.
fn t1_shape() -> u32 {
    std::env::var("RERAIL_T1_SHAPE").ok().and_then(|v| v.parse().ok()).unwrap_or(2)
}
/// The masks' shape's 16-bit words a lane block (`bitlex_lex_rust`'s `w::put_mask`): its records', each type's and
/// its newlines' masks, its first record's and first newline's ranks in its chunk.
const T1_SLOTS: usize = rerail_json_aot::SLOTS;

/// The token-bearing types (`BEARS`) as bits, for the pool's header (word 7's top byte).
fn bears() -> usize {
    rerail_json_aot::BEARS.iter().enumerate().filter(|(_, b)| **b).map(|(t, _)| 1 << t).sum()
}

/// The token pass's program, of tier 1's stored shape (`t1_shape`).
fn tier2_program() -> Result<&'static crate::kernels::Program, String> {
    let sh = t1_shape().to_string();
    // The masks' shape's tokens a type at a time (`RERAIL_T2_BY_TYPE=0`: each record in order).
    let by = std::env::var("RERAIL_T2_BY_TYPE").unwrap_or_else(|_| "1".into());
    crate::kernels::program_with("json_tier2.uglykl", rerail_json_aot::TIER2_UKL, &[("UKL_T1_SHAPE", sh.as_str()), ("UKL_T2_BY_TYPE", by.as_str())])
}

/// Tier 1's program at the lane's width `RERAIL_T1_BITS` (16, 32 or 64 bytes a lane, `<ukl/lane.h>`'s
/// `UKL_LANE_BITS`; 16 where unset).
fn tier1_program() -> Result<&'static crate::kernels::Program, String> {
    let bits = std::env::var("RERAIL_T1_BITS").unwrap_or_else(|_| "16".into());
    // The kernels' occupancy hint (`RERAIL_T1_RESIDENT`: the threads resident on a core) and their spills into shared
    // memory (`RERAIL_T1_SMEM_SPILL`, CUDA's), none by default.
    let resident = std::env::var("RERAIL_T1_RESIDENT").ok();
    let mut defines = vec![("UKL_LANE_BITS", bits.as_str())];
    if let Some(r) = &resident {
        defines.push(("UKL_T1_RESIDENT", r));
    }
    if std::env::var_os("RERAIL_T1_SMEM_SPILL").is_some() {
        defines.push(("UKL_T1_SMEM_SPILL", "1"));
    }
    // WRITE_G's uniform words (`RERAIL_T1_UNI`: 0 registers, 1 the group's block, 2 packed across the lanes) and the
    // recomputable ones recomputed (`RERAIL_T1_RC`).
    let (uni, rc) = (std::env::var("RERAIL_T1_UNI").ok(), std::env::var("RERAIL_T1_RC").ok());
    if let Some(u) = &uni {
        defines.push(("UKL_T1_UNI", u));
    }
    if let Some(r) = &rc {
        defines.push(("UKL_T1_RC", r));
    }
    // WRITE_G's stores off (`RERAIL_T1_WG_WRITE=0`), to measure them.
    let wg = std::env::var("RERAIL_T1_WG_WRITE").ok();
    if let Some(w) = &wg {
        defines.push(("UKL_T1_WG_WRITE", w));
    }
    // The classes a byte a lane, by ballots (`RERAIL_T1_BALLOT`, `<ukl/warp.h>`'s `UKL_L_BALLOT`).
    let bl = std::env::var("RERAIL_T1_BALLOT").ok();
    if let Some(v) = &bl {
        defines.push(("UKL_L_BALLOT", v));
    }
    // The stored data's shape (`RERAIL_T1_SHAPE`, `<ukl/warp.h>`'s `UKL_T1_SHAPE`: 0 the 32-bit lists).
    let sh = std::env::var("RERAIL_T1_SHAPE").ok();
    if let Some(v) = &sh {
        defines.push(("UKL_T1_SHAPE", v));
    }
    // WRITE_G's stores staged and written out together (`RERAIL_T1_STAGE=0`: each lane's in place).
    let st = std::env::var("RERAIL_T1_STAGE").ok();
    if let Some(t) = &st {
        defines.push(("UKL_T1_STAGE", t));
    }
    crate::kernels::program_with("json_tier1.uglykl", rerail_json_aot::TIER1_UKL, &defines)
}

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
    let p1 = tier1_program().unwrap();
    let p2 = tier2_program().unwrap();
    let count: usize = std::env::var("RERAIL_T1_FILES").ok().and_then(|v| v.parse().ok()).unwrap_or(128);
    let fs: Vec<Vec<u8>> = (0..count).map(|k| json_of(2 << 20, 1000 * k)).collect();
    let inputs: Vec<Vec<u8>> = fs.iter().map(|f| rerail_json_aot::padded(f)).collect();
    let total: usize = fs.iter().map(Vec::len).sum();
    let mbs = |secs: f64| total as f64 / secs / 1e6;
    let cores = std::thread::available_parallelism().map_or(8, |n| n.get());
    let kernels: Vec<_> = (0..3).map(t1_kernel).collect();
    let most: Vec<_> = kernels.iter().map(|k| p1.function(k).unwrap().max_threads_per_group()).collect();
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
    let Rounds { wall, up, gpu, phases, all, .. } = device_rounds(&mut q, p1, p2, &mut kept, &fs, &inputs);

    let names = if t1_shape() == 2 { ["CARRY", "WRITE_G", "BASES", "TOKENS", "LONG"] } else { ["CARRY", "COUNT", "WRITE", "TOKENS", "LONG"] };
    eprintln!("  the device's launches apart (shape {}): {} (GPU), {:.2} ms in all", t1_shape(), (0..5).map(|k| format!("{} {:.2} ms", names[k], 1e3 * phases[k])).collect::<Vec<_>>().join(", "), 1e3 * phases.iter().sum::<f64>());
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
        if t1_shape() == 2 {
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
    phases: [f64; 5],
    /// The token pass and the long pass launched at once (no barrier between them): their GPU seconds together.
    both: f64,
    all: Lexes,
}

fn device_rounds(q: &mut crate::device::ComputeQueue, p1: &crate::kernels::Program, p2: &crate::kernels::Program, kept: &mut Kept, fs: &[Vec<u8>], inputs: &[Vec<u8>]) -> Rounds {
    // A first round sizes the rooms (a file past its room runs the batch again with what it says it needs).
    q.set_concurrent(true);
    let mut rooms: Vec<usize> = fs.iter().map(|f| kept.records_room(f.len())).collect();
    let (mut wall, mut up, mut gpu) = (f64::MAX, f64::MAX, f64::MAX);
    let mut phases = [f64::MAX; 5];
    let mut both = f64::MAX;
    let mut round = 0;
    let all = loop {
        let specs: Vec<(&[u8], usize, usize)> = inputs.iter().zip(fs).zip(&rooms).map(|((b, f), &r)| (&b[..], f.len(), r)).collect();
        let (g0, t) = (crate::device::gpu_seconds_awaited(), std::time::Instant::now());
        let all = Lexes::lay(kept, LEX_BATCH, &specs, t1_span());
        let laid = t.elapsed().as_secs_f64();
        // Odd rounds time each launch apart; even ones the token pass and the long pass at once.
        let mut each = [0.0; 5];
        let apart = round % 2 == 1;
        let mut together = f64::MAX;
        for phase in 0..LEX_PHASES as usize {
            let g = crate::device::gpu_seconds_awaited();
            all.launch(q, p1, p2, phase as u32);
            if !apart && phase == LEX_TOKENS as usize {
                continue;
            }
            q.flush().await_().unwrap();
            each[phase] = crate::device::gpu_seconds_awaited() - g;
            if !apart && phase == LEX_TOKENS as usize + 1 {
                together = each[phase];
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
    let p1 = tier1_program().unwrap();
    let p2 = tier2_program().unwrap();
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
        let lex = Lex::go(&mut q, &mut kept, p1, p2, &input, f.len(), t1_span());
        let (refused, count, _) = lex.said();
        assert!(!refused && !typed.lexed.refused && count == typed.lexed.count, "{name}: refused {refused}, {count} records, the CPU's {}", typed.lexed.count);
        let want = middle::tokens(&input, &typed.lexed, &typed.types, &middle::in_order);
        let got = lex.tokens(count, &typed.lexed.starts, &typed.types);
        for (r, w) in want.iter().enumerate() {
            assert_eq!(got[r], [w.end, w.kind, w.nodes, w.last, w.err], "{name}: record {r}'s token");
        }
        let longs = lex.pool_words(32)[24];
        let (fs, inputs) = (vec![f], vec![input]);
        let Rounds { gpu, phases, both, .. } = device_rounds(&mut q, p1, p2, &mut kept, &fs, &inputs);
        let mbs = |secs: f64| fs[0].len() as f64 / secs / 1e6;
        eprintln!(
            "  {name:16} {:6.1} MB, {count:9} records, {longs:5} long: CARRY {:7.2} WRITE_G {:7.2} BASES {:6.2} TOKENS {:8.2} LONG {:8.2} ms, at once {:8.2} ms; GPU {:8.2} ms ({:6.0} MB/s; the token pass {:6.0} MB/s)",
            fs[0].len() as f64 / 1e6,
            1e3 * phases[0],
            1e3 * phases[1],
            1e3 * phases[2],
            1e3 * phases[3],
            1e3 * phases[4],
            1e3 * both,
            1e3 * gpu,
            mbs(gpu),
            mbs(phases[3])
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
    if t1_shape() != 2 {
        return;
    }
    let mut q = crate::device::ComputeQueue::new(&shared.queue);
    let p1 = tier1_program().unwrap();
    let p2 = tier2_program().unwrap();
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
    for (form, big) in [1u32, 2].into_iter().flat_map(|f| [16u32, 40, 128, 600, rerail_json_aot::LONG, 4000].map(|b| (f, b))) {
        T1_LONG_FORM.store(form, std::sync::atomic::Ordering::Relaxed);
        T1_LONG.store(big, std::sync::atomic::Ordering::Relaxed);
        let mut kept = Kept::default();
        for (k, f) in all.iter().enumerate() {
            let buf = rerail_json_aot::padded(f);
            let n = f.len();
            let typed = rerail_json_aot::lex_typed(&buf, n, LEX_BLOCKS);
            let lex = Lex::go(&mut q, &mut kept, p1, p2, &buf, n, t1_span());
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
    T1_LONG.store(0, std::sync::atomic::Ordering::Relaxed);
    T1_LONG_FORM.store(0, std::sync::atomic::Ordering::Relaxed);
    eprintln!("{}: {checked} files' long records the host's ({longs} of them), in both forms", crate::device::backend());
}

/// A JSON file of at least `bytes` bytes: a list of objects (numbers, strings, lists, a nest every 50), its numbers
/// from `seed`.
pub(crate) fn json_of(bytes: usize, seed: usize) -> Vec<u8> {
    let mut f = b"[".to_vec();
    let mut i = 0usize;
    while f.len() < bytes {
        let k = i + seed;
        let nest = if i % 50 == 0 { format!(", \"deep\": [[{{\"x\": [1, [2, {{\"y\": [{k}]}}]]}}]]") } else { String::new() };
        f.extend_from_slice(format!("{}{{\"id\": {k}, \"name\": \"item number {k}\", \"tags\": [\"a\", \"b{}\"], \"v\": {}.25, \"ok\": {}{nest}}}\n", if i == 0 { "" } else { "," }, k % 7, k * 3, k % 2 == 0).as_bytes());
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
                    m.begin(&lang, f, rerail_tape_format::newlines::Terminators::Newlines, 0, false, true, f.len() / 2 + 16);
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
                                w.begin(lang, f, rerail_tape_format::newlines::Terminators::Newlines, 0, true, true, f.len() / 2 + 16);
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
    let encoders: [(&str, Box<dyn Fn(&[u8]) -> Vec<u8>>); 4] = [("the device's greedy parse", Box::new(rerail_tape_format::f16::lz4_greedy)), ("LZ4's fast parse", Box::new(lz4(0))), ("LZ4 HC, level 9", Box::new(lz4(9))), ("LZ4 HC, level 12 (optimal)", Box::new(lz4(12)))];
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
                q.barrier();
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
        q.barrier();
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

/// The programs' threadgroups: `RERAIL_T2_GROUPS` (the timings' knob), else 512 (on the M3 Max, 2 MB of JSON: tier 2's
/// phases 11.6 ms of GPU at 64, 7.4 at 512, 7.9 at 2,048).
fn groups() -> u64 {
    std::env::var("RERAIL_T2_GROUPS").ok().and_then(|v| v.parse().ok()).unwrap_or(512)
}

/// Tier 1 and the token pass on the device from the file's bytes alone (`T1_KERNELS`, `<ukl/lex_run.h>`, then
/// `json_t2_tokens`): its pool (the header's layout, and what the phases said), the source, the records (`starts`),
/// each type's records (`types`, one list after another), each record's token, and the source's length. Every buffer
/// is sized by the length: a file of `n` bytes has at most `n + 1` records.
struct Lex {
    pool: crate::device::Buffer,
    src: crate::device::Buffer,
    starts: crate::device::Buffer,
    types: crate::device::Buffer,
    tokens: crate::device::Buffer,
    /// The tree's arrivals (`ukl_lex_meet`).
    meet: crate::device::Buffer,
    /// Where its parts lie in those buffers, in bytes (a batch's files share them): its source, pool, records, types,
    /// tokens and arrivals.
    at: [u64; 6],
    n: usize,
    chunks: usize,
    /// The records' room.
    records: usize,
    /// Its batch's table of places (`Lexes`'), and its row in it.
    table: crate::device::Buffer,
    row: usize,
}

/// A batch's files' tier 1, in shared buffers (`Lexes::lay`): each file's parts where its row of `table` says
/// (the tier 1 kernels' `files`), launched as one grid of the widest file's chunks by the files.
struct Lexes {
    files: Vec<Lex>,
    table: crate::device::Buffer,
}

/// Tier 1's chunks on the CPU: `LEX_BLOCKS` blocks of 64 bytes.
const LEX_BLOCKS: usize = 256;

/// Tier 1's spans on the device: a thread's blocks of 64 bytes (`T1_SPAN`, or `RERAIL_T1_SPAN`), a SIMD group's spans a
/// chunk.
const T1_SPAN: usize = 2;
fn t1_span() -> usize {
    std::env::var("RERAIL_T1_SPAN").ok().and_then(|v| v.parse().ok()).unwrap_or(T1_SPAN)
}

/// The device's buffers kept from file to file, as the CPU's writer is: each made once and grown (by a quarter more)
/// only when a file needs more room than it has, so a file that fits makes none. A run sets again only the words it
/// reads before it writes them (its counters, arrivals and layout); the rest it writes first.
struct Kept {
    bufs: std::collections::HashMap<&'static str, crate::device::Buffer>,
    /// The buffers made, and their bytes.
    made: usize,
    bytes: usize,
    /// The run's epoch (`ukl_ph_meet`, `ukl_lex_meet`): new each run, never 0 (a new arrivals buffer's words) nor 0xa5a5a5a5.
    epoch: u32,
    /// What files so far took: their bytes and records; the room for a file is twice what they say on average, and a
    /// bit more.
    seen: [f64; 2],
    /// The runs that bailed past a room, and the room each said it needs (records).
    bails: Vec<(&'static str, usize)>,
    /// The long tokens' room a file needed (`<ukl/token.h>`): at least that many a file after.
    longs: usize,
}

impl Default for Kept {
    fn default() -> Kept {
        // Before any file, JSON's average: 0.3 records a byte.
        Kept { bufs: Default::default(), made: 0, bytes: 0, epoch: 0, seen: [1e6, 3e5], bails: Vec::new(), longs: 0 }
    }
}

impl Kept {
    /// Kept buffers whose averages say far too little (a record in 10,000 bytes), so tier 1 bails past its room and
    /// runs again with what it says it needs.
    fn tight() -> Kept {
        let mut k = Kept::default();
        k.seen = [1e6, 100.0];
        k
    }

    /// Buffer `name`, of at least `bytes` bytes.
    fn get(&mut self, name: &'static str, bytes: usize) -> crate::device::Buffer {
        let bytes = bytes.max(64);
        if let Some(b) = self.bufs.get(name)
            && b.length() as usize >= bytes
        {
            return b.clone();
        }
        let size = bytes + bytes / 4;
        let b = alloc::<u8>(size).unwrap();
        // The tests' check that the device writes before it reads: a new buffer's bytes all 0xa5
        // (`RERAIL_T2_POISON`), as the writer's `FRESH`.
        if std::env::var_os("RERAIL_T2_POISON").is_some() {
            // SAFETY: the buffer holds `size` bytes.
            unsafe { std::ptr::write_bytes(b.contents().cast::<u8>(), 0xa5, size) };
        }
        self.made += 1;
        self.bytes += size;
        self.bufs.insert(name, b.clone());
        b
    }

    /// A new run's epoch.
    fn next_epoch(&mut self) -> u32 {
        loop {
            self.epoch = self.epoch.wrapping_add(1);
            if self.epoch != 0 && self.epoch != 0xa5a5_a5a5 {
                return self.epoch;
            }
        }
    }

    /// Arrivals buffer `name` of at least `words` words (only ever epochs: 0 where new, once, as it is made).
    fn meet(&mut self, name: &'static str, words: usize) -> crate::device::Buffer {
        let made = self.made;
        let b = self.get(name, 4 * words);
        if self.made != made {
            // SAFETY: the buffer is new, and holds its length's bytes.
            unsafe { std::ptr::write_bytes(b.contents().cast::<u8>(), 0, b.length() as usize) };
        }
        b
    }

    /// The records' room for a file of `n` bytes: twice the average so far, and a bit.
    fn records_room(&self, n: usize) -> usize {
        (2.0 * n as f64 * self.seen[1] / self.seen[0]) as usize + 1024
    }

    /// The bytes of the buffers held now.
    fn held(&self) -> usize {
        self.bufs.values().map(|b| b.length() as usize).sum()
    }
}

/// A buffer's first `n` words, written in place (the host's view of the device's memory).
fn words_of(b: &crate::device::Buffer, n: usize) -> &mut [u32] {
    assert!(n * 4 <= b.length() as usize);
    // SAFETY: the buffer holds `n` words; no launch runs while the host writes them.
    unsafe { std::slice::from_raw_parts_mut(b.contents().cast::<u32>(), n) }
}

impl Lex {
    /// Tier 1 and the token pass of the file `buf` (`n` bytes, padded), in buffers `kept` holds; the host waits for
    /// them, since tier 2's room is sized by the records they find. Past its records' room it runs again with what
    /// it says it needs.
    fn go(q: &mut crate::device::ComputeQueue, kept: &mut Kept, p1: &crate::kernels::Program, p2: &crate::kernels::Program, buf: &[u8], n: usize, blocks: usize) -> Lex {
        let mut records = kept.records_room(n);
        // The token pass and the long pass at once (no barrier between them); the queue serial again after.
        q.set_concurrent(true);
        loop {
            let mut lex = Lexes::lay(kept, LEX_ALONE, &[(buf, n, records)], blocks);
            for phase in 0..LEX_PHASES {
                lex.launch(q, p1, p2, phase);
                if phase != LEX_TOKENS {
                    q.barrier();
                }
            }
            q.flush().await_().unwrap();
            match lex.files[0].done(kept) {
                Some(need) => records = need,
                None => {
                    q.set_concurrent(false);
                    return lex.files.pop().unwrap();
                }
            }
        }
    }

    /// Its parts' words at byte `at` of `b`: `n` of them.
    fn part(b: &crate::device::Buffer, at: u64, n: usize) -> Vec<u32> {
        assert!(at as usize + 4 * n <= b.length() as usize);
        // SAFETY: the buffer holds `n` words from `at`; no launch runs while the host reads them.
        unsafe { std::slice::from_raw_parts(b.contents().cast::<u8>().add(at as usize).cast::<u32>(), n).to_vec() }
    }

    /// Its pool's first `n` words, records', types' and tokens'.
    fn pool_words(&self, n: usize) -> Vec<u32> {
        Lex::part(&self.pool, self.at[1], n)
    }
    fn starts_words(&self, n: usize) -> Vec<u32> {
        Lex::part(&self.starts, self.at[2], n)
    }
    fn types_words(&self, n: usize) -> Vec<u32> {
        Lex::part(&self.types, self.at[3], n)
    }
    /// Its first `n` records' tokens, each record's start `starts[r]` (`rerail_simd8::token`'s two words, the long
    /// ones after the records' room).
    ///
    /// The masks' shape's tokens are dense: a token a record of a token-bearing type (`BEARS`, `types` each type's
    /// records), in record order; every other record's is none, as a token none unpacks.
    fn tokens(&self, n: usize, starts: &[u32], types: &[Vec<u32>]) -> Vec<[u32; 5]> {
        let w = Lex::part(&self.tokens, self.at[4], n);
        let longs = self.pool_words(32)[24] as usize;
        let long = Lex::part(&self.tokens, self.at[4] + 4 * self.records as u64, rerail_simd8::token::LONG_WORDS * longs);
        // Each long token's own words: its record's start and its token's place, which its word's slot names.
        let lw = rerail_simd8::token::LONG_WORDS;
        let place = |r: usize, k: usize| {
            if w[k] & 15 == rerail_simd8::token::LONG {
                let slot = (w[k] >> 4) as usize;
                assert_eq!((long[lw * slot], long[lw * slot + 1]), (starts[r], k as u32), "long token {slot}: its record's start and its token's place");
            }
        };
        if t1_shape() != 2 {
            return (0..n)
                .map(|r| {
                    place(r, r);
                    rerail_simd8::token::unpack(starts[r], w[r], &long)
                })
                .collect();
        }
        let mut bears = vec![false; n];
        for (_, list) in types.iter().enumerate().filter(|(t, _)| rerail_json_aot::BEARS[*t]) {
            for &r in list {
                bears[r as usize] = true;
            }
        }
        let mut k = 0;
        (0..n)
            .map(|r| {
                if !bears[r] {
                    return rerail_simd8::token::unpack(starts[r], rerail_simd8::token::NO_TOKEN, &long);
                }
                k += 1;
                place(r, k - 1);
                rerail_simd8::token::unpack(starts[r], w[k - 1], &long)
            })
            .collect()
    }

    /// The long records WRITE_G and BASES noted (`<ukl/warp.h>`'s `ukl_g_put_long`, `<ukl/lex_run.h>`'s
    /// `ukl_lex_longs`), by their starts: each one's start and bound, each of its pieces claimed (the long pass's,
    /// `<ukl/long.h>`: a chunk of its bytes a piece).
    fn long_work(&self) -> Vec<(u32, u32)> {
        let lh = self.long_head();
        let (count, off, cb) = (lh[2] as usize, lh[1], lh[6]);
        let w = Lex::part(&self.tokens, self.long_at() + 4 * lh[10] as u64, LONG_WORK_WORDS * count);
        let mut v: Vec<(u32, u32)> = (0..count)
            .map(|k| {
                let (s, e) = (w[4 * k], w[4 * k + 1]);
                let pieces = (e - 1 - off) / cb - (s - off) / cb + 1;
                assert!(w[4 * k + 2] >= pieces, "long record {k} ({s}..{e}): {} of its {pieces} pieces claimed", w[4 * k + 2]);
                (s, e)
            })
            .collect();
        v.sort();
        v
    }

    /// Where its long records' state is (bytes in the block), and its header's words.
    fn long_at(&self) -> u64 {
        let h = self.pool_words(32);
        self.at[4] + 4 * (h[22] as u64 + rerail_simd8::token::LONG_WORDS as u64 * h[25] as u64)
    }
    fn long_head(&self) -> Vec<u32> {
        Lex::part(&self.tokens, self.long_at(), 16)
    }

    /// After its run: `None` where its records fit (the averages updated), else the room it says it needs.
    fn done(&self, kept: &mut Kept) -> Option<usize> {
        let h = self.pool_words(32);
        let need = h[23] as usize;
        if need != 0 {
            kept.bails.push(("tier 1's records", need));
            return Some(need);
        }
        // Past its long tokens' room, its long records' or their pieces': again with room for them all.
        let lh = self.long_head();
        if h[24] > h[25] || lh[2] > lh[4] {
            kept.bails.push(("the long tokens", h[24].max(lh[2]) as usize));
            kept.longs = kept.longs.max(h[24].max(lh[2]) as usize);
            return Some(self.records);
        }
        kept.seen[0] += self.n as f64;
        kept.seen[1] += self.said().1 as f64;
        None
    }

    /// What tier 1 said: whether it refused the file, its records, its typed records.
    fn said(&self) -> (bool, usize, usize) {
        let h = self.pool_words(32);
        (h[8] != 0, h[9] as usize, h[10] as usize)
    }

    /// The token pass's tokens' nodes, summed.
    fn token_nodes(&self) -> usize {
        self.pool_words(32)[20] as usize
    }
}

/// The buffers' names in `Kept`: a file alone's, and a batch's (apart, so a file of the batch run again alone lays
/// its own).
/// A layout's buffers: the block (the files' sources, then their pools, records, types and tokens), the arrivals and
/// the table of places.
const LEX_ALONE: [&str; 3] = ["lex block", "lex meet", "lex files"];
const LEX_BATCH: [&str; 3] = ["batch lex block", "batch lex meet", "batch lex files"];

impl Lexes {
    /// Files `files` (each padded, its length, its records' room) laid out in `kept`'s buffers named `names`, each
    /// part of each file at its own place (256-byte aligned) in the batch's one block: every file's source first (their
    /// offsets bytes', under 4 GiB), then every pool, every file's records, types and tokens (words' offsets, under 16
    /// GiB); the arrivals in their own buffer (only ever epochs). The sources uploaded (the one thing the host sends),
    /// each pool's layout and header, the table of places. Each `Lex`'s parts are the block, at their places.
    fn lay(kept: &mut Kept, names: [&'static str; 3], files: &[(&[u8], usize, usize)], blocks: usize) -> Lexes {
        let (sw, k) = (crate::device::simd_width() as usize, rerail_json_aot::TYPES + 2);
        // The masks' shape numbers a chunk's records, newlines and tokens in 16 bits: a chunk of 64 KB at most.
        assert!(t1_shape() != 2 || 64 * blocks * sw <= 1 << 16, "a chunk of {} bytes: the masks' 16-bit ranks reach 64 KB", 64 * blocks * sw);
        let span = k + 2;
        let up = |x: usize| x.next_multiple_of(256);
        // Each file's chunks, tree nodes and parts' bytes.
        let shapes: Vec<(usize, usize, [usize; 6])> = files
            .iter()
            .map(|&(buf, n, records)| {
                // A span a thread, a SIMD group's spans a chunk.
                let chunks = n.div_ceil(64).div_ceil(blocks).div_ceil(sw).max(1);
                let tn = 2 * chunks + 64;
                // The maps' tree (a word a node), the spans' words, the counts' tree (`K` words a node).
                let pool = 32 + tn + span * sw * chunks + k * tn + 64;
                // The records' list (and its three words after), or the masks' shape's lane blocks' words.
                let lb = lane_bytes();
                let recs = if t1_shape() == 2 { (4 * (records + 3)).max(2 * T1_SLOTS * n.div_ceil(lb)) } else { 4 * (records + 3) };
                // The tokens: a word a record, the long tokens' area (`<ukl/token.h>`), the long records' work, the
                // pieces' map and summaries (`<ukl/lex_pool.h>`).
                let lr = long_room(kept, records);
                let tokens = 4 * records + 4 * rerail_simd8::token::LONG_WORDS * lr + 4 * long_state_words(chunks, lr);
                (chunks, tn, [buf.len(), 4 * pool, recs, 4 * records, tokens, 8 * tn])
            })
            .collect();
        let mut ends = [0usize; 6];
        let at: Vec<[u64; 6]> = shapes
            .iter()
            .map(|(_, _, b)| {
                core::array::from_fn(|k| {
                    let a = ends[k];
                    ends[k] = up(a + b[k]);
                    a as u64
                })
            })
            .collect();
        // The parts' places in the block: each kind's after the kinds before it.
        let mut base = [0usize; 5];
        for k in 1..5 {
            base[k] = up(base[k - 1] + ends[k - 1]);
        }
        let size = base[4] + ends[4];
        assert!(base[1] <= u32::MAX as usize && size / 4 <= u32::MAX as usize, "a batch's block past its offsets' reach ({size} bytes)");
        let at: Vec<[u64; 6]> = at.into_iter().map(|a| core::array::from_fn(|k| a[k] + if k < 5 { base[k] as u64 } else { 0 })).collect();
        let blk = kept.get(names[0], size);
        let (src, pb, starts, types, tokens) = (blk.clone(), blk.clone(), blk.clone(), blk.clone(), blk.clone());
        let meet = kept.meet(names[1], ends[5] / 4);
        let table = kept.get(names[2], 24 * files.len());
        let epoch = kept.next_epoch();
        let rows = words_of(&table, 6 * files.len());
        let mut out = Vec::new();
        for (f, (&(buf, n, records), &(chunks, _, _))) in files.iter().zip(&shapes).enumerate() {
            let a = at[f];
            // SAFETY: the buffer holds the file's padded bytes from its place; no launch runs while the host writes.
            unsafe { std::ptr::copy_nonoverlapping(buf.as_ptr(), src.contents().cast::<u8>().add(a[0] as usize), buf.len()) };
            {
                // The layout, and the header's words the phases count into.
                // SAFETY: the pool holds the file's header at its place; no launch runs.
                let pool = unsafe { std::slice::from_raw_parts_mut(pb.contents().cast::<u8>().add(a[1] as usize).cast::<u32>(), 32) };
                let tn = 2 * chunks + 64;
                let (om, os) = (32, 32 + tn);
                let op = os + span * sw * chunks;
                pool[..6].copy_from_slice(&[chunks as u32, n as u32, blocks as u32, os as u32, om as u32, op as u32]);
                pool[6..32].fill(0);
                // The token pass's reading of the masks' shape: a span's words, a lane block's bytes, its 16-bit words
                // and the types.
                (pool[6], pool[7]) = (span as u32, (lane_bytes() | T1_SLOTS << 8 | rerail_json_aot::TYPES << 16 | bears() << 24) as u32);
                (pool[21], pool[22]) = (epoch, records as u32);
                pool[25] = long_room(kept, records) as u32;
            }
            {
                // The long records' state's header (`<ukl/lex_pool.h>`'s `UKL_LONG_*`), after the long tokens' area.
                let lr = long_room(kept, records);
                let at = a[4] as usize + 4 * (records + rerail_simd8::token::LONG_WORDS * lr);
                // SAFETY: the tokens' part holds the state from its place; no launch runs.
                let h = unsafe { std::slice::from_raw_parts_mut(tokens.contents().cast::<u8>().add(at).cast::<u32>(), 16) };
                let per = sw * blocks * 64 / lane_bytes();
                let off = if n >= 3 && buf.starts_with(&[0xef, 0xbb, 0xbf]) { 3 } else { 0 };
                let work = 16 + 8 * chunks;
                let sums = work + LONG_WORK_WORDS * lr;
                let list = sums + 2 * rerail_json_aot::LONG_SUM_WORDS * chunks;
                h.copy_from_slice(&[long_size(), off, 0, 0, lr as u32, list as u32, (per * lane_bytes()) as u32, long_form(chunks), 0, n as u32, work as u32, 0, sums as u32, rerail_json_aot::LANE_ESCAPED, rerail_json_aot::LANE_INSIDE, 0]);
            }
            // Its row: the source's place in the block in bytes, the rest in words (the arrivals' in theirs).
            rows[6 * f] = a[0] as u32;
            for k in 1..6 {
                rows[6 * f + k] = (a[k] / 4) as u32;
            }
            out.push(Lex { pool: pb.clone(), src: src.clone(), starts: starts.clone(), types: types.clone(), tokens: tokens.clone(), meet: meet.clone(), at: a, n, chunks, records, table: table.clone(), row: f });
        }
        Lexes { files: out, table }
    }

    /// Phase `phase`: tier 1's three (`T1_KERNELS`), each one launch of every file (a thread a span, a SIMD group a
    /// chunk, the grid the widest file's chunks by the files); then the token pass, one launch of every file (a thread a typed record, at
    /// most the widest room's, 64 a group, the grid by the files).
    fn launch(&self, q: &mut crate::device::ComputeQueue, p1: &crate::kernels::Program, p2: &crate::kernels::Program, phase: u32) {
        if phase < 3 {
            let l = &self.files[0];
            let widest = self.files.iter().map(|f| f.chunks).max().unwrap_or(1);
            // The masks' shape: CARRY, WRITE_G, BASES.
            let k = if t1_shape() == 2 { ["json_t1_carry", "json_t1_write_g", "json_t1_bases"][phase as usize] } else { t1_kernel(phase as usize) };
            launch(q, p1.function(k).unwrap())
                .value("args", &T1LArgs { n: l.n as u32, phase })
                .buffer("blk", &l.src)
                .buffer("meet", &l.meet)
                .buffer("files", &self.table)
                .run(&[(widest * crate::device::simd_width() as usize).div_ceil(64) as u64, self.files.len() as u64], &[64, 1])
                .unwrap();
            return;
        }
        let l = &self.files[0];
        if phase == 4 {
            // The long pass (`<ukl/long.h>`): a file's threads claim its long records' pieces, the grid by the files, in
            // each file's form (`long_form`): a thread a chunk (its pieces at most), from `LONG_THREADS` to
            // `LONG_THREADS_MAX`, or a SIMD group a chunk, to `LONG_GROUPS_MAX`; the widest file's.
            let threads = self
                .files
                .iter()
                .map(|f| if long_form(f.chunks) == 0 { f.chunks.clamp(LONG_THREADS, LONG_THREADS_MAX) } else { f.chunks.clamp(1, LONG_GROUPS_MAX) * 32 })
                .max()
                .unwrap_or(LONG_THREADS)
                .next_multiple_of(64);
            let args = T2Args { n: threads as u32, count: threads as u32 };
            launch(q, p2.function("json_t2_long").unwrap())
                .value("args", &args)
                .buffer("src", &l.src)
                .buffer("starts", &l.starts)
                .buffer("lexed", &l.pool)
                .buffer("tokens", &l.tokens)
                .buffer("files", &self.table)
                .run(&[(threads / 64) as u64, self.files.len() as u64], &[64, 1])
                .unwrap();
            return;
        }
        // The token pass of every file: a thread a typed record (at most the widest room's), the grid by the files.
        // (The masks' shape: a thread a lane block.)
        let widest = if t1_shape() == 2 { self.files.iter().map(|f| f.n.div_ceil(lane_bytes())).max().unwrap_or(1) } else { self.files.iter().map(|f| f.records).max().unwrap_or(1) }.next_multiple_of(64);
        let args = T2Args { n: widest as u32, count: widest as u32 };
        launch(q, p2.function("json_t2_tokens").unwrap())
            .value("args", &args)
            .buffer("src", &l.src)
            .buffer("starts", &l.starts)
            .buffer("list", &l.types)
            .buffer("lexed", &l.pool)
            .buffer("tokens", &l.tokens)
            .buffer("files", &self.table)
            .run(&[(widest / 64) as u64, self.files.len() as u64], &[64, 1])
            .unwrap();
    }
}

/// A long record's words in its work (`<ukl/lex_pool.h>`'s `UKL_LONG_WORK_WORDS`): its start, its bound, its pieces
/// claimed, its pieces done.
const LONG_WORK_WORDS: usize = 4;

/// The size past which a record is long (the pool's `UKL_LEX_LONG_L`): the grammar's (`rerail_json_aot::LONG`), a
/// measurement's (`RERAIL_T1_LONG`), or a test's (`T1_LONG`, where not 0).
static T1_LONG: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
fn long_size() -> u32 {
    match T1_LONG.load(std::sync::atomic::Ordering::Relaxed) {
        0 => std::env::var("RERAIL_T1_LONG").ok().and_then(|v| v.parse().ok()).unwrap_or(rerail_json_aot::LONG),
        l => l,
    }
}

/// The long records' state's words (`<ukl/lex_pool.h>`): its header, each chunk's eight, each long record's work, the
/// pieces' summaries (two places a chunk), the shared records' list (a word a record at most).
fn long_state_words(chunks: usize, longs: usize) -> usize {
    16 + 8 * chunks + (LONG_WORK_WORDS + 1) * longs + 2 * rerail_json_aot::LONG_SUM_WORDS * chunks
}

/// A file's room for long tokens (`<ukl/token.h>`): a record in 64 of its room, at least 64, at least what a file
/// needed before.
fn long_room(kept: &Kept, records: usize) -> usize {
    (records / 64).max(64).max(kept.longs)
}

/// A lane's block's bytes (`RERAIL_T1_BITS`, `<ukl/lane.h>`'s `UKL_LANE_BITS`).
fn lane_bytes() -> usize {
    std::env::var("RERAIL_T1_BITS").ok().and_then(|v| v.parse().ok()).unwrap_or(16)
}

/// Tier 1's three phases (its carries, its counts, its writes), the token pass and the long pass.
const LEX_PHASES: u32 = 5;
/// The long pass's threads a file, at least.
const LONG_THREADS: usize = 1024;
/// And at most: past it a thread walks pieces in turn. Each thread reads its piece's bytes as a stream of its own, and
/// too many streams at once starve the memory: one 200 MB number on the GB10, its 51,200 pieces, took the pass 89 ms
/// a thread a piece, 2.6 at 16,384 threads, 3.6 at 8,192, 6.6 at 4,096 (20 MB in 40-byte to 1 MB records alike).
const LONG_THREADS_MAX: usize = 16384;
/// A file of no more chunks than this has its long records' pieces walked a SIMD group a piece, a lane a span of it:
/// fewer pieces than threads, each one's walk the pass's time. The pass at 2 MB on the GB10, a thread a piece against a
/// group: a 1 MB number 0.82 -> 0.09 ms, escapes 0.55 -> 0.11, one string 0.10 -> 0.06 (the M3 alike; the M1 Max
/// 3.2 -> 1.0, 2.2 -> 0.6, loaded); at 20 MB numbers 1.14 -> 0.39; at 60 MB alike; at 200 MB (51,200 chunks) a group's
/// lanes, each walking the automaton from the states the byte before allows, lose (numbers 2.6 -> 3.3 ms).
const LONG_GROUP_CHUNKS: usize = LONG_THREADS_MAX;
/// The groups a file's pass runs at most (measured at 20 and 60 MB).
const LONG_GROUPS_MAX: usize = 2048;

/// A file's long pass's form (`<ukl/lex_pool.h>`'s `UKL_LONG_FORM`): 1 a SIMD group a piece where it has at most
/// `LONG_GROUP_CHUNKS` chunks, else 0 a thread a piece; a test's (`T1_LONG_FORM`: 1 a thread, 2 a group) where set.
static T1_LONG_FORM: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
fn long_form(chunks: usize) -> u32 {
    match T1_LONG_FORM.load(std::sync::atomic::Ordering::Relaxed) {
        1 => 0,
        2 => 1,
        _ => u32::from(chunks <= LONG_GROUP_CHUNKS),
    }
}
/// The token pass's phase: no barrier after it, so the long pass (the next) runs at once with it (their tokens apart).
const LEX_TOKENS: u32 = 3;
/// Tier 1's kernels, a phase each: its WRITE a span a lane (`json_t1_write`), the SIMD group's, a block a lane
/// (`json_t1_write_g`), or a span a lane through its ring (`json_t1_write_l`), by `T1_WRITE_G` (0, 1, 3;
/// `RERAIL_T1_WRITE=g` or `l`).
const T1_KERNELS: [&str; 3] = ["json_t1_carry", "json_t1_count", "json_t1_write"];
static T1_WRITE_G: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(2);
fn t1_kernel(phase: usize) -> &'static str {
    use std::sync::atomic::Ordering::Relaxed;
    if T1_WRITE_G.load(Relaxed) == 2 {
        let w = std::env::var("RERAIL_T1_WRITE").unwrap_or_default();
        T1_WRITE_G.store(if w == "g" { 1 } else if w == "l" { 3 } else { 0 }, Relaxed);
    }
    match (phase, T1_WRITE_G.load(Relaxed)) {
        (2, 1) => "json_t1_write_g",
        (2, 3) => "json_t1_write_l",
        _ => T1_KERNELS[phase],
    }
}

/// The token pass's arguments: the threads, the records' room.
#[repr(C)]
#[derive(Clone, Copy)]
struct T2Args {
    n: u32,
    count: u32,
}
unsafe impl Pod for T2Args {}

#[repr(C)]
#[derive(Clone, Copy)]
struct T1LArgs {
    n: u32,
    phase: u32,
}
unsafe impl Pod for T1LArgs {}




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
const PH_H: usize = 200;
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
            q.barrier();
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
        let rows = words_of(&table, 7 * lexes.len());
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

/// B's walk on its tree (`b_find`, printed), a thread a query: query `j`'s chunk, start depth, opens before it, level,
/// leaves, tree's offset in the pool and opens' offset in the arrays in, the level's kind out (`NONE`: not found).
const B_LEVELS_UKL: &str = r#"
DEFINE_KERNEL2(tier2, json_t2_test_levels,
               ROBUFFER, uint32_t, pool,   "[pool]",
               ROBUFFER, uint32_t, arrays, "[arrays]",
               RWBUFFER, uint32_t, q,      "[7 * n + 1]",
               GID0,     uint32_t, j,      )
{
    if (j >= q[0])
        return;
    UKL_GLOBAL uint32_t* x = q + 1u + 7u * j;
    uint32_t at = json_t2_b_find(pool + x[5], x[4], x[0], x[1], x[2], x[3]);
    x[0] = at == 4294967295u ? 4294967295u : arrays[x[6] + at];
}
"#;

/// The frame walk on Part 1's tree (`f_find`, printed), a thread a query: query `j`'s chunk, level, leaves, the
/// tree's offset in the pool, the sums' and the frames' in the arrays in; the frame's words (`FRAME_W`) and the walk's
/// answer (0: found) out.
const F_LEVELS_UKL: &str = r#"
DEFINE_KERNEL2(tier2, json_t2_test_frames,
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
    words_of(&qb, qs.len()).copy_from_slice(&qs);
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
    words_of(&qb, qs.len()).copy_from_slice(&qs);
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
