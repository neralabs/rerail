//! The tape's reads in UKL (`<ukl/reads/tape.h>`: `clif_tape_*`, each its format's by the view's) read as the tape's
//! reads in Rust (`tape::AnyTape`), in every format a run writes, on the CPU's vector path: interpreted and compiled
//! (AD-011). The delta kernels' `.rerail` reads (`<ukl/delta/rr.h>`) are these.

use rerail_tape_format::tape::Tape;

/// Words a thread writes.
const W: usize = 8;

const KERNEL: &str = r#"
#define CLIF_VIEW_SPACE UKL_GLOBAL
#include <ukl/reads/tape.h>

typedef struct TrArgs {
    uint32_t n;
    uint32_t pad;
} TrArgs;
UKL_REFLECT_STRUCT(TrArgs, n, pad)

UKL_DEFINE_KERNEL(tests, t_tape_reads,
                  ARGS,     TrArgs,   args, ,
                  ROBUFFER, uint8_t,  tape, "[bytes]",
                  ROBUFFER, uint32_t, view, "[35]",
                  RWBUFFER, uint32_t, out,  "[n * 8]",
                  GID0,     uint32_t, i,    )
{
    if (i >= args.n)
        return;
    RWBUFFER(uint32_t) o = out + i * 8u;
    o[0] = clif_tape_number(tape, view, tape, i);
    o[1] = clif_tape_size(tape, view, tape, i);
    o[2] = clif_tape_start(tape, view, tape, i);
    o[3] = clif_tape_end(tape, view, tape, i);
    o[4] = clif_tape_end_of(tape, view, tape, i);
    o[5] = clif_tape_first_child(tape, view, tape, i);
    o[6] = clif_tape_parent(tape, view, tape, i);
    o[7] = clif_tape_number(tape, view, tape, (i * 7u) % args.n);
}
"#;

/// Bytes from `skip` bytes past a cache line, readable through the 8-byte word that holds the last one.
fn padded(b: &[u8], skip: usize) -> Vec<rerail_tape_format::f16::g17::Line> {
    let mut v = vec![rerail_tape_format::f16::g17::Line([0; 64]); (skip + b.len()).div_ceil(64) + 1];
    // SAFETY: the lines are 64 bytes each, as many as `skip` and `b` need and one more.
    unsafe { std::slice::from_raw_parts_mut(v.as_mut_ptr().cast::<u8>().add(skip), b.len()) }.copy_from_slice(b);
    v
}

/// Every format's tape of the auxiliary index's sample (escaped sizes, wide families), its
/// nodes read in UKL through the format's view, each read as Rust's.
#[test]
fn the_tapes_ukl_reads_are_its_rust_reads_in_every_format() {
    use rerail_tape_format::Format;
    use rerail_tape_format::aux_index::sample::Doc;
    let src = super::source("/<kernels>/tape_reads.uglykl", KERNEL, &[]).unwrap_or_else(|e| panic!("{e}"));
    let ctape = super::c_tape(&src).unwrap();
    let p = super::lower::lower(&src, &ctape).unwrap_or_else(|e| panic!("{e}"));
    let k = super::vector::vectorize(&p, p.kernel("t_tape_reads").unwrap()).unwrap_or_else(|e| panic!("{}", e.0));
    let corpus = Doc::fuzz_corpus();
    let using_corpus = corpus.is_some();
    let docs = corpus.unwrap_or_else(|| vec![match std::env::var("RERAIL_FUZZ_TAPE_SEED") {
        Ok(seed) => Doc::generated(seed.parse().expect("numeric tape seed"), 513),
        Err(_) => Doc::new(),
    }]);
    let mut checked = 0;
    for d in &docs {
        checked += d.nodes.len();
        let lang = rerail_tape_format::f16::Lang::new(d.table.clone(), [1, 1, 1], 1).unwrap();
        let number = rerail_tape_format::f16::numbers(&lang, &d.table).unwrap();
        let formats = [Format::F16, Format::F17P, Format::F17_ALL, Format::parse("17l").unwrap(), Format::parse("17b").unwrap()];
        for format in formats {
            let w = rerail_tape_format::f16::write_present(&lang, d.nodes.len(), &d.source, rerail_tape_format::newlines::Terminators::Lf, 0, format, |i| {
                let (code, start, end, subtree_end) = d.nodes[i];
                rerail_tape_format::f16::Node { number: number[code as usize], start, end, subtree_end }
            })
            .unwrap_or_else(|e| panic!("{}: {e}", format.name()));
            let t = w.reader(&lang).unwrap();
            let n = t.len() as u32;
            let none = u32::MAX;
            let mut want = vec![0u32; n as usize * W];
            for i in 0..n as usize {
                let o = &mut want[i * W..][..W];
                o[0] = t.code(i);
                o[1] = (t.subtree_end(i) - i) as u32;
                o[2] = t.start(i) as u32;
                o[3] = t.end(i) as u32;
                o[4] = t.subtree_end(i) as u32;
                o[5] = t.first_child(i).map_or(none, |c| c as u32);
                o[6] = t.parent(i).map_or(none, |p| p as u32);
                o[7] = t.code(i * 7 % n as usize);
            }
            if !using_corpus {
                assert!(want.chunks(W).any(|o| o[1] >= 255), "{}: escaped sizes", format.name());
            }
            let view = rerail_tape_format::f16::view_in_place(w.as_bytes(), &lang).unwrap();
            // SAFETY: the view is plain u32s (`repr(C)`).
            let view_words = unsafe { std::slice::from_raw_parts(std::ptr::from_ref(&view).cast::<u8>(), size_of_val(&view)) };
            // The tape at a cache line, and where a room in a slab may put it: 8 and 24 bytes past one.
            for (skip, exec) in [0, 8, 24].into_iter().flat_map(|s| [(s, super::run::Exec::Interpret), (s, super::run::Exec::Jit)]) {
            let (tb, vb) = (padded(w.as_bytes(), skip), padded(view_words, 0));
            {
                let mut out = vec![0u32; n as usize * W];
                let ptr = |p: *const rerail_tape_format::f16::g17::Line| super::run::Arg::Bytes((p as u64).to_le_bytes().to_vec());
                let args = [
                    super::run::Arg::Bytes([n, 0].iter().flat_map(|x| x.to_le_bytes()).collect()),
                    super::run::Arg::Bytes((tb.as_ptr() as u64 + skip as u64).to_le_bytes().to_vec()),
                    ptr(vb.as_ptr()),
                    super::run::Arg::Bytes((out.as_mut_ptr() as u64).to_le_bytes().to_vec()),
                    super::run::Arg::Bytes(vec![0; 8]),
                    super::run::Arg::Bytes(vec![0; 4]),
                ];
                let launch = super::run::Launch { grid: [n.div_ceil(32), 1, 1], block: [32, 1, 1], local: 0, resident: 1, exec };
                super::run::run(&p, &k, &args, launch).unwrap_or_else(|e| panic!("{}, {exec:?}, at {skip}: {}", format.name(), e.0));
                const NAMES: [&str; W] = ["number", "size", "start", "end", "end of", "first child", "parent", "number of i*7"];
                for i in 0..n as usize {
                    for c in 0..W {
                        assert_eq!(out[i * W + c], want[i * W + c], "{}, {exec:?}, at {skip}: node {i}: {}", format.name(), NAMES[c]);
                    }
                }
            }
            }
        }
    }
    eprintln!("{} trees, {checked} nodes, five layouts, three offsets, interpreted and JIT", docs.len());
}
