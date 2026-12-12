//! The SSA simplified (`simplify`, the design "Structs and a Lean SSA", part 2): no function keeps what a rule folds,
//! the explorer's kernels stay within their sizes, a chunk whose lanes all run has its masks gone, and every kernel's
//! answers are the interpreter's.

use crate::k::M;
use crate::ssa::{Func, O, Shape, Ssa};

/// The explorer's kernels: their sources.
const EXPLORER: [(&str, &str); 10] = [
    ("ballot_compact", include_str!("../examples/explorer/ballot_compact.uglykl")),
    ("block_scan", include_str!("../examples/explorer/block_scan.uglykl")),
    ("cold", include_str!("../examples/explorer/cold.uglykl")),
    ("count_kinds", include_str!("../examples/explorer/count_kinds.uglykl")),
    ("fill", include_str!("../examples/explorer/fill.uglykl")),
    ("follow", include_str!("../examples/explorer/follow.uglykl")),
    ("group_sum", include_str!("../examples/explorer/group_sum.uglykl")),
    ("simd_scan", include_str!("../examples/explorer/simd_scan.uglykl")),
    ("tg_histogram", include_str!("../examples/explorer/tg_histogram.uglykl")),
    ("tile_mma", include_str!("../examples/explorer/tile_mma.uglykl")),
];

/// Each kernel of explorer source `name`'s SSA.
fn ssas(name: &str, text: &str) -> Vec<(String, Ssa)> {
    let main = format!("/<kernels>/{name}.uglykl");
    let p = crate::program(&crate::preprocess().file(&main, text), &main).unwrap_or_else(|e| panic!("{name}: {}", e.0));
    let mut out = Vec::new();
    for (id, f) in p.funcs.iter().enumerate().filter(|(_, f)| f.kernel) {
        let vk = crate::vector::vectorize(&p, id as u32).unwrap_or_else(|e| panic!("{}: {}", f.name, e.0));
        let names = |i: u32| if i == u32::MAX { vk.name.clone() } else { p.funcs[i as usize].name.clone() };
        let ssa = crate::ssa::build(&vk.tape, p.data(), &names, &|i| p.funcs[i as usize].called).unwrap_or_else(|e| panic!("{}: {}", f.name, e.0));
        if let Ok(dir) = std::env::var("RERAIL_UKL_VEC_SSA") {
            std::fs::write(format!("{dir}/{}.ssa", f.name), ssa.listing()).unwrap();
        }
        out.push((f.name.clone(), ssa));
    }
    out
}

/// What a rule would still fold in `f`: each one's description.
fn leftovers(f: &Func) -> Vec<String> {
    let mut out = Vec::new();
    let op = |x: u32| f.inst(x).op;
    let lanes_set = |x: u32| matches!(op(x), O::AllLanes | O::NoLanes);
    let mut preds = vec![0usize; f.blocks.len()];
    for b in 0..f.blocks.len() {
        for s in f.succs(b) {
            preds[s as usize] += 1;
        }
    }
    let only_jumps = |b: usize| f.blocks[b].params.is_empty() && f.blocks[b].insts.len() == 1 && op(f.blocks[b].insts[0]) == O::Jump;
    for (b, blk) in f.blocks.iter().enumerate() {
        for &x in &blk.insts {
            let i = f.inst(x);
            let why = match i.op {
                O::Cast if M(i.b) == i.m => Some("a cast to its operand's type"),
                O::Cast if op(i.a) == O::Cast && crate::simplify::holds(M(i.b), M(f.inst(i.a).b)) => Some("a cast of a lossless cast"),
                O::MAnd | O::MOr if lanes_set(i.a) || lanes_set(i.b) || i.a == i.b => Some("a mask operation of a known mask"),
                // `AllLanes & !m` is `m`'s complement: no rule's.
                O::MAndNot if lanes_set(i.b) || op(i.a) == O::NoLanes || i.a == i.b => Some("a mask operation of a known mask"),
                O::Select if lanes_set(i.a) || i.b == i.c => Some("a select of a known mask"),
                O::Any if lanes_set(i.a) => Some("an Any of a known mask"),
                O::MaskOf if op(i.a) == O::Const => Some("a mask of a constant"),
                O::Br if op(i.a) == O::Const => Some("a branch on a constant"),
                O::Jump if only_jumps(i.a as usize) => Some("a jump to a block that only jumps"),
                O::Jump if preds[i.a as usize] == 1 && i.a != 0 => Some("a jump to a block it alone reaches"),
                _ => None,
            };
            if let Some(why) = why {
                out.push(format!("{}: b{b} v{x}: {why}", f.name));
            }
        }
    }
    out
}

#[test]
fn simplified_functions_keep_nothing_a_rule_folds() {
    let mut bad = Vec::new();
    for (name, text) in EXPLORER {
        for (k, ssa) in ssas(name, text) {
            for f in ssa.funcs.iter().chain(std::iter::once(&ssa.full)) {
                bad.extend(leftovers(f).into_iter().map(|l| format!("{k}: {l}")));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The values and blocks of each explorer kernel's function, and of its all-lanes function, at most (as simplified
/// on 2026-12-01; built literally they were 75 values in 19 blocks for `fill`, 1810 in 535 for `tile_mma`).
const SIZES: [(&str, [usize; 4]); 10] = [
    ("ballot_compact", [116, 27, 112, 27]),
    ("block_scan", [143, 40, 127, 31]),
    ("cold", [84, 21, 87, 23]),
    ("count_kinds", [56, 12, 67, 14]),
    ("fill", [54, 12, 61, 14]),
    ("follow", [459, 101, 850, 192]),
    ("group_sum", [111, 26, 109, 26]),
    ("simd_scan", [109, 29, 99, 24]),
    ("tg_histogram", [114, 28, 114, 28]),
    ("tile_mma", [1372, 430, 1256, 356]),
];

#[test]
fn explorer_kernels_ssa_within_their_sizes() {
    let mut bad = Vec::new();
    let mut table = String::new();
    for (name, text) in EXPLORER {
        let limit = SIZES.iter().find(|(n, _)| *n == name).expect("a size").1;
        let size = ssas(name, text).iter().fold([0usize; 4], |s, (_, ssa)| {
            let f = &ssa.funcs[0];
            [s[0] + f.insts.len(), s[1] + f.blocks.len(), s[2] + ssa.full.insts.len(), s[3] + ssa.full.blocks.len()]
        });
        table += &format!("    (\"{name}\", {size:?}),\n");
        if size.iter().zip(&limit).any(|(s, l)| s > l) {
            bad.push(format!("{name}: {size:?} past {limit:?}"));
        }
    }
    assert!(bad.is_empty(), "{}\nnow:\n{table}", bad.join("\n"));
}

#[test]
fn fills_chunk_of_all_lanes_stores_with_no_mask() {
    let (_, ssa) = ssas("fill", EXPLORER[4].1).remove(0);
    let f = &ssa.full;
    let listing = ssa.listing();
    if let Ok(dir) = std::env::var("RERAIL_UKL_VEC_SSA") {
        std::fs::write(format!("{dir}/fill.ssa"), &listing).unwrap();
    }
    let ops: Vec<O> = f.insts.iter().map(|i| i.op).collect();
    let stores: Vec<_> = f.insts.iter().filter(|i| i.op == O::Store).collect();
    // The general path's store, and the version's where every lane is in bounds.
    assert_eq!(stores.len(), 2, "{listing}");
    assert!(stores.iter().any(|s| f.inst(s.c).op == O::AllLanes), "a store under every lane:\n{listing}");
    for o in [O::Select, O::MOr] {
        assert!(!ops.contains(&o), "{o:?} in the all-lanes function:\n{listing}");
    }
    // One test of the chunk's lanes (the version's), one branch on it, and the general path's.
    assert!(ops.iter().filter(|&&o| o == O::Any).count() <= 2, "{listing}");
    assert!(f.insts.iter().all(|i| i.op != O::Cast || i.shape != Shape::Lanes || i.m != M::B), "no bool cast in lanes:\n{listing}");
}

/// A kernel's `if` on the thread's id against a bound, every lane in, none, and some (a group of 64 at widths 1 to
/// 32: chunks of each kind), against the interpreter: the versioned all-lanes function's answers.
#[test]
fn bounds_versions_answer_as_the_interpreter() {
    for k in [0u32, 5, 13, 32, 40, 64] {
        let got = crate::tests::ran(&format!("    if (lid < {k}u) out[lid] = lid * 3u + 1u;"));
        let want: Vec<u32> = (0..64).map(|i| if i < k { i * 3 + 1 } else { 0 }).collect();
        assert_eq!(got, want, "if lid < {k}");
        let got = crate::tests::ran(&format!("    if (lid >= {k}u) return;\n    out[lid] = lid + 7u;\n    if (lid & 1u) out[lid] += 2u;"));
        let want: Vec<u32> = (0..64).map(|i| if i >= k { 0 } else { i + 7 + if i & 1 == 1 { 2 } else { 0 } }).collect();
        assert_eq!(got, want, "if lid >= {k} return");
        let got = crate::tests::ran(&format!("    uint32_t x = lid;\n    if (lid < {k}u) {{ x = x * 5u; out[lid] = x; }} else {{ out[lid] = x + 100u; }}"));
        let want: Vec<u32> = (0..64).map(|i| if i < k { i * 5 } else { i + 100 }).collect();
        assert_eq!(got, want, "if lid < {k} else");
    }
}

/// The versioned function of a kernel guarded by its bound is the all-lanes copy's: a branch on the chunk's lanes
/// before the general path's.
#[test]
fn a_bound_guard_is_versioned_for_the_chunk() {
    let (p, k) = crate::tests::kernel_of("    if (lid < 40u) out[lid] = lid * 3u + 1u;");
    let ssa = crate::tests::ssa_of(&p, &k);
    let f = &ssa.full;
    let listing = ssa.listing();
    let all_stores = f.insts.iter().filter(|i| i.op == O::Store && f.inst(i.c).op == O::AllLanes).count();
    assert_eq!(all_stores, 1, "the copy's store, under every lane:\n{listing}");
    // The general function keeps its masks: its entry's lanes are not known.
    assert!(ssa.funcs[0].insts.iter().any(|i| i.op == O::Entry), "{listing}");
}

/// LICM (`simplify::hoist`) hoists pure loop-invariant arithmetic out of a natural loop into its
/// preheader and preserves exact JIT parity with the interpreter at all widths.
#[test]
fn licm_hoists_invariant_address_and_arith_out_of_loop() {
    let body = "    uint32_t acc = 0u;\n    uint32_t base = lid * 3u + 1u;\n    for (uint32_t i = 0u; i < 8u; i++) {\n        uint32_t inv = (base * 7u) ^ 0x5au;\n        acc += inv + i;\n    }\n    out[lid] = acc;";
    let (p, k) = crate::tests::kernel_of(body);
    let mut ssa = crate::tests::ssa_of(&p, &k);
    let hoisted = crate::simplify::hoist(&mut ssa.full);
    assert!(hoisted, "expected loop-invariant `(base * 7) ^ 0x5a` to hoist:\n{}", ssa.listing());
    let got = crate::tests::ran(body);
    let want: Vec<u32> = (0..64u32)
        .map(|i| {
            let base = 3 * i + 1;
            let inv = base.wrapping_mul(7) ^ 0x5a;
            (0..8u32).fold(0u32, |a, k| a.wrapping_add(inv.wrapping_add(k)))
        })
        .collect();
    assert_eq!(got, want);
}

/// Intra-block frame store-to-load forwarding (`simplify::forward_frame`) preserves exact parity
/// with the interpreter for local structs/arrays (including aliased and overwritten fields).
#[test]
fn frame_store_to_load_forwarding_preserves_semantics() {
    let body = "    uint32_t arr[4];\n    arr[0] = lid + 1u;\n    arr[1] = lid * 3u;\n    uint32_t a = arr[0] + arr[1];\n    arr[0] = a ^ 0xffu;\n    uint32_t b = arr[0] + arr[1];\n    out[lid] = a + b;";
    let got = crate::tests::ran(body);
    let want: Vec<u32> = (0..64u32)
        .map(|i| {
            let a = (i + 1).wrapping_add(i * 3);
            let b = (a ^ 0xff).wrapping_add(i * 3);
            a.wrapping_add(b)
        })
        .collect();
    assert_eq!(got, want);
}
