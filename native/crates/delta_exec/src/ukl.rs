//! The operations' UKL versions (decision 0736; the runner's step 4): each operation's kernels, written in
//! `delta_exec/ukl/<module>.uglykl` over the delta library (`<ukl/delta/*.h>`), checked on a device against its twin
//! and registered there, so a runner on that device runs them (`Runner::on`).
//!
//! A version's source is its module's file after its params' declarations (`ParamsLayout::ukl`). The block layouts
//! its kernels read are the twins' own constants, written into `<ukl/delta/layout.h>` (`layout_h`, generated and held
//! equal by a test), so each layout keeps one definition.

use crate::cache::{CACHE_COMMIT, CACHE_OPEN, CacheKey, ORDER, OpCache};
use crate::contract::push_layer;
use crate::dir::Directory;
use crate::drop::{DROP_PARTS, Parts};
use crate::k0::{DOCS_OF, K0_PASS, NAMED_BLOCKS, ROOM_OF};
use crate::intern::INTERN;
use crate::semi::{CHANGE_ROWS, REPLACE_ROWS, SEMI_CHANGE};
use rerail_blocks::block::kind;
use rerail_blocks::region::pin_block;
use crate::trace::{CONSOLIDATE, MERGE, RollUp, Trace};
use core::mem::offset_of;
use rerail_blocks::gens::BODY_AT;
use rerail_blocks::layer::{ColType, LayerHead, MAX_LAYERS, NONE, RunsHead, Shape, ShapeW};
use rerail_blocks::relation::{ADDED_INDEXES, CONTINUES, DELTA, FAR_BASE, FROZEN, Index, MARK_REACH, Relation};
use rerail_blocks::rows::{ColDir, Rows};
use rerail_blocks::sketch::kept_form;
use crate::op::{Case, Devices, Impl, Kernels, Registry, Runner, Signature, Status, Tiling};
use rerail_delta_twins::Params;
use rerail_delta_twins::cache::{self as cache_twin, CacheP};
use rerail_delta_twins::drop::{self as drop_twin, DropP};
use rerail_delta_twins::k0::{self as k0_twin, DocsOfP, NamedP};
use rerail_delta_twins::semi::{ReplaceP, SemiP};
use rerail_delta_twins::intern as intern_twin;
use rerail_blocks::atoms::AtomsRoot;
use rerail_rr_syntax::tape::Kind;

/// Every backend a UKL version runs on.
const EVERY_BACKEND: Devices = Devices(Devices::CPU.0 | Devices::METAL.0 | Devices::CUDA.0 | Devices::HIP.0 | Devices::OPENCL.0);

/// The tilings a version is checked at: whole, and in tiles run out of order.
const TILINGS: [Tiling; 2] = [Tiling::WHOLE, Tiling { tile: 3, seed: 7 }];

/// One operation's UKL version: its signature, its module's kernels, and the case it is checked on.
struct Ukl {
    sig: &'static Signature,
    module: &'static str,
    cases: &'static [fn(&mut Directory) -> Case],
    /// Its own phases, where they are not its twin's.
    shape: Option<&'static [crate::op::Phase]>,
}

/// The modules' kernels, by name.
const MODULES: &[(&str, &str)] = &[
    ("cache", include_str!("../ukl/cache.uglykl")),
    ("drop", include_str!("../ukl/drop.uglykl")),
    ("semi", include_str!("../ukl/semi.uglykl")),
    ("k0", include_str!("../ukl/k0.uglykl")),
    ("intern", include_str!("../ukl/intern.uglykl")),
    ("trace", include_str!("../ukl/trace.uglykl")),
    ("house", include_str!("../ukl/house.uglykl")),
    // `refs`: no kernel but its header phase, generated (`header_kernels`) over `<ukl/delta/op.h>`.
    ("refs", "#include <ukl/delta/op.h>\n"),
];

/// The operations with a UKL version.
const VERSIONS: &[Ukl] = &[
    Ukl { sig: &CACHE_OPEN, module: "cache", cases: &[cache_open_case], shape: None },
    Ukl { sig: &CACHE_COMMIT, module: "cache", cases: &[cache_commit_case], shape: None },
    Ukl { sig: &ORDER, module: "cache", cases: &[order_case, order_large_case], shape: Some(&crate::cache::ORDER_UKL) },
    Ukl { sig: &DROP_PARTS, module: "drop", cases: &[drop_parts_case, drop_parts_large_case], shape: None },
    Ukl { sig: &SEMI_CHANGE, module: "semi", cases: &[semi_change_case, semi_change_large_case], shape: None },
    Ukl { sig: &CHANGE_ROWS, module: "semi", cases: &[change_rows_case, change_rows_large_case], shape: None },
    Ukl { sig: &REPLACE_ROWS, module: "semi", cases: &[replace_rows_case, replace_rows_large_case], shape: None },
    Ukl { sig: &crate::semi::ANTI_ROWS, module: "semi", cases: &[replace_anti_case], shape: None },
    Ukl { sig: &crate::semi::L9_CHECK, module: "semi", cases: &[l9_beyond_case, l9_within_case], shape: None },
    Ukl { sig: &DOCS_OF, module: "k0", cases: &[docs_of_case, docs_of_large_case], shape: None },
    Ukl { sig: &ROOM_OF, module: "k0", cases: &[room_of_case], shape: None },
    Ukl { sig: &NAMED_BLOCKS, module: "k0", cases: &[named_blocks_case, named_blocks_large_case], shape: None },
    Ukl { sig: &INTERN, module: "intern", cases: &[intern_case, intern_cold_case], shape: Some(&crate::intern::INTERN_UKL) },
    Ukl { sig: &K0_PASS, module: "k0", cases: &[k0_pass_case, k0_refused_case, k0_large_case, k0_refused_large_case], shape: Some(&crate::k0::K0_UKL) },
    Ukl { sig: &CONSOLIDATE, module: "trace", cases: &[consolidate_first_case, consolidate_case, consolidate_one_col_case, consolidate_wide_case, consolidate_large_case], shape: Some(&crate::trace::TRACE_UKL) },
    Ukl { sig: &MERGE, module: "trace", cases: &[merge_case, merge_large_case, merge_gated_case, merge_not_due_case], shape: Some(&crate::trace::TRACE_UKL) },
    Ukl { sig: &crate::refs::REFS, module: "refs", cases: &[refs_case], shape: None },
    Ukl { sig: &crate::intern::NAMES, module: "intern", cases: &[names_case, names_made_case], shape: None },
    Ukl { sig: &crate::house::HOUSE, module: "house", cases: &[house_case, house_large_case], shape: None },
];

/// Module `module`'s source (`text`, its kernels): its operations' params' declarations, then its kernels.
fn module_source(module: &str, text: &str) -> String {
    let mut decls: Vec<String> = Vec::new();
    for p in VERSIONS.iter().filter(|u| u.module == module && u.sig.params.size > 0).map(|u| u.sig.params.ukl()) {
        if !decls.contains(&p) {
            decls.push(p);
        }
    }
    let headers: String = VERSIONS.iter().filter(|u| u.module == module).map(|u| header_kernels(u.sig)).collect();
    format!("{}\n{text}{headers}", decls.join("\n"))
}

/// An operation's header phase as its UKL version runs it (AD-003 A4), generated from its interface's `REFERS` rows:
/// `<name>_header`, one item, each slot's references written from the params by `delta_refer`. Empty for an operation
/// that declares none.
pub fn header_kernels(sig: &Signature) -> String {
    use crate::op::RunsShape;
    if !sig.has_header() {
        return String::new();
    }
    let mut s = format!("\n// {}'s header phase (generated from its REFERS and RUNS rows: `ukl::header_kernels`).\nDELTA_ONE({}_{})\n{{\n    DELTA_ITEM(one);\n", sig.name, sig.name, crate::op::HEADER);
    for r in sig.refers {
        let at = crate::op::refers_at(sig, r);
        s += &format!("    delta_refer(SLOT({}), (UKL_GLOBAL const uint32_t*)(p + {at}u), {}u);\n", r.slot, r.n);
    }
    let begins = crate::op::begins_at(sig);
    for (k, r) in sig.runs.iter().enumerate() {
        s += &format!("    if ((U32(p, {begins}u) >> {k}u) & 1u) {{\n");
        match r.shape {
            RunsShape::Of(f) => {
                let field = sig.params.fields.iter().find(|x| x.name == f).expect("a params field (Registry::declare)");
                let read = if field.c == "uint64_t" { format!("(uint32_t)U64(p, {}u)", field.at) } else { format!("U32(p, {}u)", field.at) };
                s += &format!("        delta_runs_shape_of(SLOT({}), blk(t, {read}));\n", r.slot);
            }
            RunsShape::Like(n) => {
                let (k, f) = crate::op::like_slot(sig, n).expect("a like slot (Registry::declare)");
                let read = if f.c == "uint64_t" { format!("(uint32_t)U64(p, {}u)", f.at) } else { format!("U32(p, {}u)", f.at) };
                s += &format!("        delta_runs_shape_like(SLOT({}), SLOT({k}) + {read});\n", r.slot);
            }
            RunsShape::Fixed(n) => {
                let shape = crate::op::fixed_shape(n).expect("a shape it fixes (Registry::declare)");
                s += &format!("        // {n}'s shape, its words.\n");
                for (w, x) in shape.as_words().iter().enumerate() {
                    s += &format!("        U32(SLOT({}), RUNS_SHAPE_AT + {}u) = 0x{x:08x}u;\n", r.slot, 4 * w);
                }
            }
        }
        s += &format!("        delta_begin_runs(SLOT({0}), desc_row(t, slots[{0}])->len);\n    }}\n", r.slot);
    }
    s + "}\n"
}

/// Each module's name and source as a device runs it (`Impl::Ukl`'s): what a device's programs are compiled from, for
/// a device to write their code ahead of time (the CPU's Rust, `rerail-delta-device`'s tests).
pub fn sources() -> Vec<(&'static str, String)> {
    MODULES.iter().map(|&(module, text)| (module, module_source(module, text))).collect()
}

/// Each operation's UKL version checked on `device` against its twin, at `TILINGS`, and registered as the device's
/// default.
pub(crate) fn register_on(reg: &mut Registry, device: &dyn Kernels) -> Result<(), String> {
    for &(module, text) in MODULES {
        let source: &'static str = Box::leak(module_source(module, text).into_boxed_str());
        for u in VERSIONS.iter().filter(|u| u.module == module) {
            let op = reg.find(u.sig).ok_or_else(|| format!("{}: not declared", u.sig.name))?;
            let twin = reg.reference(op).ok_or_else(|| format!("{}: no twin", u.sig.name))?;
            let name: &'static str = Box::leak(format!("{} ukl", u.sig.name).into_boxed_str());
            let v = crate::op::Version { name, imp: Impl::Ukl { source, entry: u.sig.name }, devices: EVERY_BACKEND, status: Status::Default, shape: u.shape.unwrap_or(twin.shape), ..*twin };
            let mut checked = None;
            for case in u.cases {
                checked = Some(reg.check_on(&v, device, case, &TILINGS)?);
            }
            let checked = checked.ok_or_else(|| format!("{}: no case", u.sig.name))?;
            reg.register(v, checked)?;
        }
    }
    Ok(())
}

/// A block that refers to three others, at their bodies and past them, between two that refer to nothing (`NONE`).
fn refs_case(dir: &mut Directory) -> Case {
    let to: Vec<u32> = (0..3).map(|_| dir.make(kind::FACTS, 8).0).collect(); // copy: not block data (a case's ids)
    let b = dir.make(kind::CONTROL, 8);
    let p = rerail_delta_twins::refs::RefsP::of([(NONE, 0), (to[0], BODY_AT as u32), (to[1], 0), (NONE, 7), (to[2], 4096)]).expect("five pairs");
    Case { slots: vec![b], params: p.to_vec() }
}

/// A runs block of `rows` (`shape`), entered as the host's inputs are (AD-003 C1): a plan of one section, whose block
/// start is the block's, begun by the plan's write.
fn given_runs(cpu: &Runner, dir: &mut Directory, shape: &ShapeW, rows: &[(Vec<i64>, i32)]) -> crate::dir::BlockId {
    let plan = crate::plan::Plan::write(cpu, dir, &[crate::plan::Section { tag: crate::plan::Tag::Given, shape: *shape, rows }]).expect("a case's given rows");
    dir.set_begun(plan.block);
    plan.block
}

/// A parts block listing `keys` (at least one), made by the operation that lists keys (AD-003 C1): a trace of them
/// from ∅, the keys of its rows added (`change_rows`, sealed: sorted, each once).
fn parts_block(cpu: &Runner, dir: &mut Directory, keys: &[i64]) -> Parts {
    let mut t = Trace::new(&Shape::run(vec![ColType::I64], vec![0], None)).expect("a trace").with_roll_up(RollUp::Never);
    let rows: Vec<(Vec<i64>, i32)> = keys.iter().map(|&k| (vec![k], 1)).collect();
    let head = push_layer(cpu, dir, &mut t, &rows).expect("the keys' layer");
    let (runs, parts) = (t.open(dir, keys.len()), Parts::open(dir, keys.len()).expect("a parts block"));
    let a = crate::semi::Side { before: None, after: Some(head), arity: 1, col: 0 };
    crate::semi::select(cpu, dir, &a, None, crate::semi::How { neg: false, parts_sign: 1 }, runs, parts).expect("the keys listed");
    dir.release(runs);
    Parts::bounded(parts, keys.len())
}

/// A case's params' bytes.
fn params<P: Params>(p: P) -> Vec<u8> {
    let mut b = vec![0; P::SIZE];
    p.write(&mut b);
    b
}

/// A cache key's block of no heads (AD-003 B3: a key of its host part alone), frozen.
fn key_block(dir: &mut Directory) -> crate::dir::BlockId {
    let k = dir.make(kind::CONTROL, 8);
    dir.freeze(k).expect("a key block, frozen");
    k
}

/// A cache committed at state `0xd1`, opened for another (`0xd2`): reset to ∅, then marked open.
fn cache_open_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let c = OpCache::new(dir);
    c.open(&cpu, dir, &CacheKey::state(0)).and_then(|_| c.commit(&cpu, dir, &CacheKey::state(0xd1))).expect("a committed cache");
    Case { slots: vec![c.0, key_block(dir)], params: params(CacheP::of(0xd2, &[])) }
}

/// A cache opened by a run, committed at the state it made (`0xd1`).
fn cache_commit_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let c = OpCache::new(dir);
    c.open(&cpu, dir, &CacheKey::state(0)).expect("an open cache");
    Case { slots: vec![c.0, key_block(dir)], params: params(CacheP::of(0xd1, &[])) }
}

/// A layer of 150 rows (three fences) ordered by its second column then its first, into a cache holding another
/// layer's order and too small for this one: it grows, and the order is written once.
fn order_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let mut t = Trace::new(&Shape::run(vec![ColType::I32, ColType::I64], vec![0, 1], Some(0))).expect("a trace").with_roll_up(RollUp::Never);
    let rows: Vec<(Vec<i64>, i32)> = (0..150).map(|i| (vec![i, (i * 37) % 11], 1)).collect();
    let layer = push_layer(&cpu, dir, &mut t, &rows).expect("a layer");
    let c = OpCache(dir.make_capped(kind::CACHE, cache_twin::CACHE_BYTES, cache_twin::ENTRIES_AT + 512, 1 << 20));
    c.open(&cpu, dir, &CacheKey::state(0)).expect("an open cache");
    c.order(&cpu, dir, layer, &[0]).expect("another order");
    Case { slots: vec![layer, c.0], params: params(cache_twin::order_params(layer.0, &[1, 0])) } // host point: launch (its params)
}

/// `order` at scale: a layer of 5000 rows (more than a chunk's merges: two passes), sorted by two columns with ties.
fn order_large_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let mut t = Trace::new(&Shape::run(vec![ColType::I32, ColType::I64], vec![0, 1], Some(0))).expect("a trace").with_roll_up(RollUp::Never);
    let rows: Vec<(Vec<i64>, i32)> = (0..5000).map(|i| (vec![i % 97, i / 97 * 13 + (i * 7919) % 13], 1)).collect();
    let layer = push_layer(&cpu, dir, &mut t, &rows).expect("a layer");
    let c = OpCache(dir.make_capped(kind::CACHE, cache_twin::CACHE_BYTES, cache_twin::ENTRIES_AT + 512, 1 << 20));
    c.open(&cpu, dir, &CacheKey::state(0)).expect("an open cache");
    Case { slots: vec![layer, c.0], params: params(cache_twin::order_params(layer.0, &[1, 0])) } // host point: launch (its params)
}

/// A trace of two layers partitioned on its first column, the second killing a row of the first, its rows in
/// partitions 3 and 1 dropped with sign -1: three rows, partition 1's then 3's, the kill skipped.
fn drop_parts_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let mut t = Trace::new(&Shape::run(vec![ColType::I32, ColType::I64], vec![0, 1], Some(0))).expect("a trace").with_roll_up(RollUp::Never);
    push_layer(&cpu, dir, &mut t, &[(vec![1, 10], 1), (vec![1, 11], 1), (vec![2, 20], 1), (vec![3, 30], 1)]).expect("a layer");
    let head = push_layer(&cpu, dir, &mut t, &[(vec![1, 11], -1), (vec![3, 31], 1), (vec![4, 40], 1)]).expect("a layer");
    let runs = t.open(dir, 16);
    let parts = parts_block(&cpu, dir, &[3, 1]);
    Case { slots: vec![head, parts.id(), runs], params: params(DropP { head: u64::from(head.0), diff: -1 }) }
}

/// `drop_parts` at scale: 150 partitions of two rows over two layers, 100 of them dropped.
fn drop_parts_large_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let mut t = Trace::new(&Shape::run(vec![ColType::I32, ColType::I64], vec![0, 1], Some(0))).expect("a trace").with_roll_up(RollUp::Never);
    push_layer(&cpu, dir, &mut t, &(0..150).flat_map(|d| [(vec![d, 10 * d], 1), (vec![d, 10 * d + 1], 1)]).collect::<Vec<_>>()).expect("a layer");
    let head = push_layer(&cpu, dir, &mut t, &(0..150).step_by(4).flat_map(|d| [(vec![d, 10 * d], -1), (vec![d, 10 * d + 5], 1)]).collect::<Vec<_>>()).expect("a layer");
    let runs = t.open(dir, 400);
    let keys: Vec<i64> = (0..150).filter(|d| d % 3 != 1).take(100).collect();
    let parts = parts_block(&cpu, dir, &keys);
    Case { slots: vec![head, parts.id(), runs], params: params(DropP { head: u64::from(head.0), diff: -1 }) }
}

/// A trace of `(doc, value)` rows partitioned by doc and one of wants `(port, doc)`, three layers each: their heads.
fn semi_traces(cpu: &Runner, dir: &mut Directory) -> (Trace, Vec<crate::dir::BlockId>, Vec<crate::dir::BlockId>) {
    let mut a = Trace::new(&Shape::run(vec![ColType::I32, ColType::I64], vec![0, 1], Some(0))).expect("a trace").with_roll_up(RollUp::Never);
    let mut b = Trace::new(&crate::contract::want_shape()).expect("a trace").with_roll_up(RollUp::Never);
    let r = |d: i64, v: i64| (vec![d, v], 1);
    let k = |d: i64, v: i64| (vec![d, v], -1);
    let al = [
        vec![r(1, 10), r(2, 20), r(3, 30), r(4, 40)],
        // Doc 1 edited, doc 3 gone, doc 5 new.
        vec![k(1, 10), r(1, 11), k(3, 30), r(5, 50)],
        // Doc 2 edited, doc 3 back.
        vec![k(2, 20), r(2, 21), r(3, 31)],
    ];
    let bl = [
        vec![r(0, 1), r(0, 2), r(0, 3)],
        // 2 no longer wanted, 4 and 5 newly.
        vec![k(0, 2), r(0, 4), r(0, 5)],
        // 2 wanted again, 1 not.
        vec![r(0, 2), k(0, 1)],
    ];
    let (mut ah, mut bh) = (vec![], vec![]);
    for (x, y) in al.iter().zip(&bl) {
        ah.push(push_layer(cpu, dir, &mut a, x).expect("a layer"));
        bh.push(push_layer(cpu, dir, &mut b, y).expect("a layer"));
    }
    (a, ah, bh)
}

/// `semi_traces` at scale: 300 documents over three layers of `A` (edited, gone, back, new), and `B`'s wants of them
/// over three layers (dropped, asked again): more rows than a round of the group, keys probed in every layer.
fn semi_large_traces(cpu: &Runner, dir: &mut Directory) -> (Trace, Vec<crate::dir::BlockId>, Vec<crate::dir::BlockId>) {
    let mut a = Trace::new(&Shape::run(vec![ColType::I32, ColType::I64], vec![0, 1], Some(0))).expect("a trace").with_roll_up(RollUp::Never);
    let mut b = Trace::new(&crate::contract::want_shape()).expect("a trace").with_roll_up(RollUp::Never);
    let al: [Vec<(Vec<i64>, i32)>; 3] = [
        (0..300).map(|d| (vec![d, 10 * d], 1)).collect(),
        (0..300).step_by(3).flat_map(|d| [(vec![d, 10 * d], -1), (vec![d, 10 * d + 1], 1)]).chain((0..300).skip(1).step_by(7).filter(|d| d % 3 != 0).map(|d| (vec![d, 10 * d], -1))).chain((300..340).map(|d| (vec![d, 10 * d], 1))).collect(),
        (0..300).skip(1).step_by(14).map(|d| (vec![d, 10 * d + 2], 1)).chain((0..300).skip(2).step_by(5).filter(|d| d % 3 != 0 && (d - 1) % 7 != 0).map(|d| (vec![d, 10 * d], -1))).collect(),
    ];
    let bl: [Vec<(Vec<i64>, i32)>; 3] = [
        (0..320).step_by(2).map(|d| (vec![0, d], 1)).collect(),
        (0..320).step_by(6).map(|d| (vec![0, d], -1)).chain((1..340).step_by(4).map(|d| (vec![0, d], 1))).collect(),
        (0..320).step_by(12).map(|d| (vec![0, d], 1)).chain((1..340).step_by(8).map(|d| (vec![0, d], -1))).collect(),
    ];
    let (mut ah, mut bh) = (vec![], vec![]);
    for (x, y) in al.iter().zip(&bl) {
        ah.push(push_layer(cpu, dir, &mut a, x).expect("a layer"));
        bh.push(push_layer(cpu, dir, &mut b, y).expect("a layer"));
    }
    (a, ah, bh)
}

fn semi_change_large_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let (a, ah, bh) = semi_large_traces(&cpu, dir);
    let asks = Trace::new(&crate::contract::asks_shape()).expect("a trace");
    let (rows, parts, keys) = (a.open(dir, 1024), Parts::open(dir, 1024).expect("a parts block"), asks.open(dir, 1024));
    Case { slots: vec![ah[2], bh[2], rows, parts, keys], params: semi_p(&ah, Some(&bh)) }
}

fn change_rows_large_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let (a, ah, _) = semi_large_traces(&cpu, dir);
    let (rows, parts) = (a.open(dir, 1024), Parts::open(dir, 1024).expect("a parts block"));
    Case { slots: vec![ah[2], rows, parts], params: semi_p(&ah, None) }
}

/// `replace_rows` at scale: a state of 200 keys over two layers, given 150 rows (as they are, changed, new).
fn replace_rows_large_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let mut t = Trace::new(&Shape::run(vec![ColType::I32, ColType::I64, ColType::I64], vec![0, 1, 2], Some(0))).expect("a trace").with_roll_up(RollUp::Never);
    push_layer(&cpu, dir, &mut t, &(0..200).map(|k| (vec![k, 10 * k, 100 * k], 1)).collect::<Vec<_>>()).expect("a layer");
    let head = push_layer(&cpu, dir, &mut t, &(0..200).step_by(5).flat_map(|k| [(vec![k, 10 * k, 100 * k], -1), (vec![k, 10 * k + 1, 100 * k], 1)]).collect::<Vec<_>>()).expect("a layer");
    let rows: Vec<(Vec<i64>, i32)> = (0..250).step_by(2).take(150).map(|k| (if k % 3 == 0 { vec![k, 10 * k, 100 * k] } else { vec![k, 10 * k + 3, 100 * k] }, 1)).collect();
    let given = given_runs(&cpu, dir, t.shape(), &rows);
    let runs = t.open(dir, 512);
    Case { slots: vec![head, given, runs], params: params(ReplaceP { head: u64::from(head.0), given_at: 0, arity: 3, key: 1, whole: 0, anti: 0 }) }
}

/// `replace_rows`' anti step (AD-003 B4's `forget_dead`): a state of 300 rows over two layers (some killed), its
/// third column a block id of 40, against the live ones (ascending, gaps among them, one at each end, one past them).
fn replace_anti_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let mut t = Trace::new(&Shape::run(vec![ColType::I32, ColType::I64, ColType::I64], vec![0, 1, 2], Some(0))).expect("a trace").with_roll_up(RollUp::Never);
    push_layer(&cpu, dir, &mut t, &(0..300).map(|k| (vec![k, 10 * k, k % 40], 1)).collect::<Vec<_>>()).expect("a layer");
    let head = push_layer(&cpu, dir, &mut t, &(0..300).step_by(7).map(|k| (vec![k, 10 * k, k % 40], -1)).collect::<Vec<_>>()).expect("a layer");
    let live: Vec<(Vec<i64>, i32)> = (0..41).filter(|b| b % 3 != 1).map(|b| (vec![b], 1)).collect();
    let shape = Shape::run(vec![ColType::I64], vec![0], None).encode().expect("a shape");
    let plan = crate::plan::Plan::write(&cpu, dir, &[crate::plan::Section { tag: crate::plan::Tag::Live, shape, rows: &live }]).expect("a plan");
    let (pb, at) = plan.at(crate::plan::Tag::Live).expect("its section");
    let runs = t.open(dir, 512);
    Case { slots: vec![head, pb, runs], params: params(ReplaceP { head: u64::from(head.0), given_at: at as u64, arity: 3, key: 0, whole: 0, anti: 3 }) }
}

/// L9's check (AD-003 C2): an output's change over two layers (partition 1 edited, partition `last` added) against
/// `semi_traces`' `A` (its documents 1, 2, 3 and 5 changed) and its wants (column 1: the documents whose demand moved).
fn l9_launch(dir: &mut Directory, last: i64) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let (_, ah, bh) = semi_traces(&cpu, dir);
    let mut o = Trace::new(&two_cols()).expect("a trace").with_roll_up(RollUp::Never);
    let o0 = push_layer(&cpu, dir, &mut o, &[(vec![1, 5], 1), (vec![2, 6], 1), (vec![7, 7], 1)]).expect("a layer");
    let o1 = push_layer(&cpu, dir, &mut o, &[(vec![1, 5], -1), (vec![1, 8], 1), (vec![last, 9], 1)]).expect("a layer");
    let sides = [[o0.0, o1.0, 0, 2], [ah[0].0, ah[2].0, 0, 2], [bh[0].0, bh[2].0, 1, 2]];
    let key = dir.make(kind::CONTROL, 8);
    let refs: Vec<(crate::dir::BlockId, usize)> = [o1, ah[0], ah[2], bh[0], bh[2]].iter().map(|&h| (h, BODY_AT)).collect();
    cpu.refer(dir, key, &refs).expect("the heads referred to");
    dir.freeze(key).expect("a key block, frozen");
    let control = dir.make(kind::CONTROL, rerail_delta_twins::semi::L9_BYTES);
    Case { slots: vec![control, key, o0], params: params(rerail_delta_twins::semi::L9P::of(&sides)) }
}

/// A partition (9) no input's change nor the demand's names: beyond.
fn l9_beyond_case(dir: &mut Directory) -> Case {
    l9_launch(dir, 9)
}

/// Every partition named (2, by `A`'s change): within.
fn l9_within_case(dir: &mut Directory) -> Case {
    l9_launch(dir, 2)
}

/// `semi_change`'s params: `A` and `B` each from their first layer's state to their last's.
fn semi_p(ah: &[crate::dir::BlockId], bh: Option<&[crate::dir::BlockId]>) -> Vec<u8> {
    let h = |b: crate::dir::BlockId| u64::from(b.0);
    let none = rerail_delta_twins::semi::NONE;
    params(SemiP {
        a_before: h(ah[0]),
        a_after: h(ah[2]),
        b_before: bh.map_or(none, |b| h(b[0])),
        b_after: bh.map_or(none, |b| h(b[2])),
        a_arity: 2,
        b_arity: bh.map_or(0, |_| 2),
        a_col: 0,
        b_col: bh.map_or(0, |_| 1),
        neg: 0,
        parts_sign: -1,
    })
}

/// `A ⋉ B` between their first and last states: rows gone and added, a kept row whose doc came to be wanted (4)
/// added; the docs of the rows gone; the wants' change (4, 5 held, 1 not).
fn semi_change_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let (a, ah, bh) = semi_traces(&cpu, dir);
    let asks = Trace::new(&crate::contract::asks_shape()).expect("a trace");
    let (rows, parts, keys) = (a.open(dir, 64), Parts::open(dir, 16).expect("a parts block"), asks.open(dir, 16));
    Case { slots: vec![ah[2], bh[2], rows, parts, keys], params: semi_p(&ah, Some(&bh)) }
}

/// `A`'s change alone between its first and last states.
fn change_rows_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let (a, ah, _) = semi_traces(&cpu, dir);
    let (rows, parts) = (a.open(dir, 64), Parts::open(dir, 16).expect("a parts block"));
    Case { slots: vec![ah[2], rows, parts], params: semi_p(&ah, None) }
}

/// A state of two keys' rows given three: one as it is (nothing), one changed (its old row goes, it comes), one new.
fn replace_rows_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let mut t = Trace::new(&Shape::run(vec![ColType::I32, ColType::I64, ColType::I64], vec![0, 1, 2], Some(0))).expect("a trace").with_roll_up(RollUp::Never);
    let head = push_layer(&cpu, dir, &mut t, &[(vec![1, 10, 100], 1), (vec![2, 20, 200], 1)]).expect("a layer");
    let given = given_runs(&cpu, dir, t.shape(), &[(vec![1, 10, 100], 1), (vec![2, 21, 200], 1), (vec![3, 30, 300], 1)]);
    let runs = t.open(dir, 8);
    Case { slots: vec![head, given, runs], params: params(ReplaceP { head: u64::from(head.0), given_at: 0, arity: 3, key: 1, whole: 0, anti: 0 }) }
}

/// A document's rows for the K0 cases: its module, then its source's, tape's and symbols' blob names, four words
/// each (`(d, 1, 0, 0)`, `(d, 2, 0, 0)`, `(d, 3, 0, 0)`).
const DOC_ROW: crate::k0::RowCols = crate::k0::RowCols { module: 0, source: 1, tape: 5, syms: 9 };

fn doc_row(d: i64) -> Vec<i64> {
    let mut r = vec![d];
    for k in 1..=3 {
        r.extend([d, k, 0, 0]);
    }
    r
}

/// A trace of document rows (`doc_row`'s thirteen columns).
fn doc_trace() -> Trace {
    Trace::new(&Shape::run(vec![ColType::I64; 13], (0..13).collect(), None)).expect("a trace").with_roll_up(RollUp::Never)
}

/// The blobs' rows: every blob of documents 1, 2 and 4, document 3's source alone.
fn blob_rows(cpu: &Runner, dir: &mut Directory) -> crate::dir::BlockId {
    let mut t = Trace::new(&crate::files::blobs_shape()).expect("a trace");
    let mut rows = vec![];
    for (d, kinds) in [(1, 1..=3), (2, 1..=3), (3, 1..=1), (4, 1..=3)] {
        for k in kinds {
            rows.push((vec![d, k, 0, 0, 100 + 10 * d + k, 8 * k, 64 + d], 1));
        }
    }
    push_layer(cpu, dir, &mut t, &rows).expect("the blobs' rows")
}


/// The blobs' rows of documents `1..=n`: every blob, but a document divisible by 7 has its source alone.
fn blob_rows_of(cpu: &Runner, dir: &mut Directory, n: i64) -> crate::dir::BlockId {
    let mut t = Trace::new(&crate::files::blobs_shape()).expect("a trace");
    let rows: Vec<_> = (1..=n).flat_map(|d| (1..=if d % 7 == 0 { 1 } else { 3 }).map(move |k| (vec![d, k, 0, 0, 100 + 10 * d + k, 8 * k, 64 + d], 1))).collect();
    push_layer(cpu, dir, &mut t, &rows).expect("the blobs' rows")
}

/// `docs_of` at scale: 200 documents selected (a few retracted, those divisible by 7 missing their tape).
fn docs_of_large_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let blobs = blob_rows_of(&cpu, dir, 200);
    let sel: Vec<(Vec<i64>, i32)> = (1..=200).map(|d| (doc_row(d), if d % 11 == 0 { -1 } else { 1 })).collect();
    let rows = given_runs(&cpu, dir, doc_trace().shape(), &sel);
    // Its words are `docs_of`'s (AD-003 A4).
    let (docs, list) = (dir.make(kind::CONTROL, k0_twin::docs_bytes(200)), Parts::open(dir, 600).expect("a parts block")); // host point: launch (a slot's reservation: the host reserves, the operation writes, AD-003 A4)
    let c = DOC_ROW;
    let p = DocsOfP { blobs: u64::from(blobs.0), module: c.module as u32, source: c.source as u32, tape: c.tape as u32, syms: c.syms as u32 };
    Case { slots: vec![rows, blobs, docs, list], params: params(p) }
}

/// `named_blocks` at scale: a set of 200 documents over two layers (every ninth gone), some missing their tape.
fn named_blocks_large_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let blobs = blob_rows_of(&cpu, dir, 200);
    let mut t = doc_trace();
    push_layer(&cpu, dir, &mut t, &(1..=180).map(|d| (doc_row(d), 1)).collect::<Vec<_>>()).expect("a layer");
    let set = push_layer(&cpu, dir, &mut t, &(1..=180).step_by(9).map(|d| (doc_row(d), -1)).chain((181..=200).map(|d| (doc_row(d), 1))).collect::<Vec<_>>()).expect("a layer");
    let (blocks, missing) = (Parts::open(dir, 600).expect("a parts block"), Parts::open(dir, 200).expect("a parts block"));
    let c = DOC_ROW;
    let p = NamedP { set: u64::from(set.0), blobs: u64::from(blobs.0), arity: 13, module: c.module as u32, source: c.source as u32, tape: c.tape as u32, syms: c.syms as u32, pad: 0 };
    Case { slots: vec![set, blobs, blocks, missing], params: params(p) }
}

/// A selection reading documents 1, 2 and 3 (3's tape in no blobs' row: missing) and retracting 4: the docs of 1 and
/// 2, and the blocks they name.
fn docs_of_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let blobs = blob_rows(&cpu, dir);
    let rows = given_runs(&cpu, dir, doc_trace().shape(), &[(doc_row(1), 1), (doc_row(2), 1), (doc_row(3), 1), (doc_row(4), -1)]);
    // Its words are `docs_of`'s (AD-003 A4).
    let (docs, list) = (dir.make(kind::CONTROL, k0_twin::docs_bytes(4)), Parts::open(dir, 12).expect("a parts block")); // host point: launch (a slot's reservation: the host reserves, the operation writes, AD-003 A4)
    let c = DOC_ROW;
    let p = DocsOfP { blobs: u64::from(blobs.0), module: c.module as u32, source: c.source as u32, tape: c.tape as u32, syms: c.syms as u32 };
    Case { slots: vec![rows, blobs, docs, list], params: params(p) }
}

/// Two documents interned in turn into one atoms block, the second's launch the case: names the first made (found),
/// new ones (made in node order), an operator, strings with escapes (a surrogate pair; one read as written), a comment.
fn intern_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let mut blobs = crate::files::BlobRows::new();
    let atoms = crate::sym::Atoms::new(dir);
    let doc = |dir: &mut Directory, blobs: &mut crate::files::BlobRows, src: &str| {
        let ids = crate::files::doc_of(&cpu, dir, blobs, src).expect("a document");
        let place = |id| blobs.place_now(dir, id).unwrap().expect("a blob housed");
        (place(&ids.source), place(&ids.tape))
    };
    let (s, t) = doc(dir, &mut blobs, "p(x) :- e(x, \"s\").\n");
    crate::intern::intern(&cpu, dir, &mut blobs, atoms, s, t, "a.rerail", "a").expect("the first interned");
    let (s, t) = doc(dir, &mut blobs, "// a comment\nq(y, \"t\\u{e9}\\n\\ud83d\\ude00\", \"\\q\") :- p(y), e(y, \"s\"), y != 3.\n");
    let (_, slots, p, _) = crate::intern::launch(&cpu, dir, atoms, s, t, "b.rerail", "b").expect("the second's launch");
    Case { slots: slots.to_vec(), params: p.to_vec() }
}

/// `intern` cold: the language's names first, then a document of many rules whose names repeat within a round of
/// the scan and across rounds, some only once.
fn intern_cold_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let mut blobs = crate::files::BlobRows::new();
    let atoms = crate::sym::Atoms::new(dir);
    let src: String = (0..60).map(|k| format!("r{}(x, y) :- e{}(x, \"s{}\"), y != {k}, w{k}(y).\n", k % 7, k % 3, k % 5)).collect();
    let ids = crate::files::doc_of(&cpu, dir, &mut blobs, &src).expect("a document");
    let place = |id| blobs.place_now(dir, id).unwrap().expect("a blob housed");
    let (s, t) = (place(&ids.source), place(&ids.tape));
    let (_, slots, p, _) = crate::intern::launch(&cpu, dir, atoms, s, t, "c.rerail", "c").expect("the launch");
    Case { slots: slots.to_vec(), params: p.to_vec() }
}

/// Documents of `srcs`, parsed and interned, document `k` of module `module(k)`: their docs block written by
/// `docs_of` from a selection of their rows (AD-003 C1: the operation makes it), the blocks it names bound.
fn k0_docs(cpu: &Runner, dir: &mut Directory, atoms: crate::sym::Atoms, srcs: &[&str], module: impl Fn(usize) -> i64) -> crate::k0::DocsIn {
    let mut blobs = crate::files::BlobRows::new();
    let mut sel: Vec<(Vec<i64>, i32)> = Vec::new();
    for (k, src) in srcs.iter().enumerate() {
        let ids = crate::files::doc_of(cpu, dir, &mut blobs, src).expect("a document");
        let place = |dir: &mut Directory, blobs: &mut crate::files::BlobRows, id| blobs.place_now(dir, id).unwrap().expect("a blob housed");
        let (s, t) = (place(dir, &mut blobs, &ids.source), place(dir, &mut blobs, &ids.tape));
        let path = format!("m{k}.rerail");
        let syms = crate::intern::intern(cpu, dir, &mut blobs, atoms, s, t, &path, &path[..2]).expect("interned");
        let row: Vec<i64> = std::iter::once(module(k)).chain(ids.source.words()).chain(ids.tape.words()).chain(syms.words()).collect();
        sel.push((row, 1));
    }
    blobs.commit(cpu, dir).expect("the blobs' rows");
    let rows = given_runs(cpu, dir, doc_trace().shape(), &sel);
    crate::k0::DocsIn::of_rows(cpu, dir, rows, srcs.len(), DOC_ROW, blobs.head()).expect("the docs")
}

/// Documents `srcs` read, interned and listed for `k0_pass` (module `k + 1` each), its launch over them with control
/// at room for two statements (`count` grows it) and a cache holding their sizes from a pass of its own (AD-003 C1:
/// the operation writes them), the first document's let go.
fn k0_launch(dir: &mut Directory, srcs: &[&str]) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let atoms = crate::sym::Atoms::new(dir);
    let d = k0_docs(&cpu, dir, atoms, srcs, |k| k as i64 + 1);
    let cache = OpCache::new(dir);
    cache.begin(&cpu, dir, &CacheKey::state(0)).expect("an open cache");
    {
        // The cache's sizes, kept by a first pass (a refused one keeps none).
        let none = parts_block(&cpu, dir, &[i64::MAX]);
        let runs: Vec<crate::dir::BlockId> = (0..k0_twin::R).map(|k| Trace::new(&crate::kform::shape(k)).expect("a trace").open(dir, 4096)).collect();
        let _ = crate::k0::k0_pass(&cpu, dir, atoms.0, &d, &none, 1, &runs, Some(cache.0));
    }
    let control = dir.make_capped(kind::CONTROL, k0_twin::control_bytes(2), 0, 1 << 20); // host point: launch (a slot's reservation: the host reserves, the operation writes, AD-003 A4)
    {
        let b = dir.block(control).expect("just made");
        k0_twin::init_control(pin_block(&b, "control", true).expect("a write pin").bytes_mut().expect("a write pin"));
    }
    let gone = parts_block(&cpu, dir, &[1]);
    let mut slots = vec![control; k0_twin::LANG + 1];
    (slots[k0_twin::DOCS], slots[k0_twin::ATOMS], slots[k0_twin::GONE]) = (d.first, atoms.0, gone.id());
    for k in 0..k0_twin::R {
        slots[k0_twin::RUNS + k] = Trace::new(&crate::kform::shape(k)).expect("a trace").open(dir, 64);
    }
    (slots[k0_twin::CACHE], slots[k0_twin::LANG]) = (cache.0, crate::intern::language(&Runner::new().expect("the CPU's runner"), dir).expect("the language"));
    Case { slots, params: params(rerail_delta_twins::k0::K0P { docs: u64::from(d.first.0), diff: -1 }) }
}

/// Three documents of every K0 form: rules and facts, atoms, negations, comparisons, and
/// terms of each kind (strings with escapes, numbers to an i64's end, wildcards), a comment among them.
fn k0_pass_case(dir: &mut Directory) -> Case {
    k0_launch(dir, &[
        "e(1, 2).\np(x) :- e(x, _), !q(x).\n",
        "// a comment\nq(y, \"t\\u{e9}\") :- e(y, 0), y != 9223372036854775807, r(\"a\\\"b\").\nr(\"s\").\n",
        "g(z) :- e(z, _).\nf(a, b) :- e(a, b), a != b.\n",
    ])
}

/// A run with a document past K0 between two that are: refused, the first refusal by document and node order named.
fn k0_refused_case(dir: &mut Directory) -> Case {
    k0_launch(dir, &["e(1, 2).\n", "p(x) :- e(x, _).\nn(c) :- c = count : { e(_, _) }.\n", "q(1).\n"])
}

/// Documents of many statements (more than a round of the scan's group in one): every K0 form, repeated.
fn k0_large_case(dir: &mut Directory) -> Case {
    let doc = |n: usize, k: usize| (0..n).map(|i| format!("p{}(x, y) :- e{}(x, _), !q(x), y != {i}, r(\"s{k}\").\n", i % 9, i % 4)).collect::<String>();
    let (a, b) = (doc(150, 0), doc(70, 1));
    k0_launch(dir, &[&a, "e(1, 2).\n", &b])
}

/// Refusals in two documents, the later one's first in the run's order: the first by document and node order named.
fn k0_refused_large_case(dir: &mut Directory) -> Case {
    let mut a: String = (0..100).map(|i| format!("p(x) :- e(x, {i}).\n")).collect();
    a.push_str("n(c) :- c = count : { e(_, _) }.\n");
    a.extend((0..30).map(|i| format!("q(x) :- e(x, {i}).\n")));
    k0_launch(dir, &["e(1, 2).\n", &a, "m(c) :- c = count : { e(_, _) }.\n"])
}

/// `consolidate`'s launch over the run of `pairs` on `t`, as `Trace::commit` makes it: the runs (the case's given
/// pairs, a plan block's, AD-003 C1), the new layer's block over the head, control, and the scratch slot.
fn consolidate_launch(dir: &mut Directory, t: &Trace, pairs: &[(Vec<i64>, i32)]) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let runs = given_runs(&cpu, dir, t.shape(), pairs);
    let n = pairs.len();
    let out = dir.make_placed(t.shape().placement, kind::FACTS, rerail_delta_twins::trace::out_bytes(n), rerail_blocks::layer::layer_room(t.shape(), n)).expect("a layer's block"); // host point: launch (a slot's reservation: the host reserves, the operation writes, AD-003 A4)
    if let Some(h) = t.head() {
        dir.refer(out, h, BODY_AT).expect("the layer below referred to");
    }
    let ctl = dir.make(kind::CONTROL, rerail_delta_twins::trace::CONTROL_BYTES);
    let scratch = crate::trace::scratch_slot(dir, n);
    let below = t.head().map_or(NONE, |h| h.0);
    Case { slots: vec![runs, out, ctl, scratch], params: params(rerail_delta_twins::trace::ConsolidateP { below, below_at: BODY_AT as u32 }) }
}

/// A trace of `(part, value)` rows partitioned on its first column, its layers `layers` committed on the CPU.
fn trace_of(dir: &mut Directory, shape: Shape, layers: &[Vec<(Vec<i64>, i32)>]) -> Trace {
    let cpu = Runner::new().expect("the CPU's runner");
    let mut t = Trace::new(&shape).expect("a trace").with_roll_up(RollUp::Never);
    for l in layers {
        push_layer(&cpu, dir, &mut t, l).expect("a layer");
    }
    t
}

fn two_cols() -> Shape {
    Shape::run(vec![ColType::I32, ColType::I64], vec![0, 1], Some(0))
}

/// A trace's first layer: rows of seven partitions, some pushed twice, some added and taken in the run (summing to
/// none), their values labels, then past labels (each column's sketch through its few values, a label set and rank
/// counts).
fn consolidate_first_case(dir: &mut Directory) -> Case {
    let t = trace_of(dir, two_cols(), &[]);
    let mut pairs: Vec<(Vec<i64>, i32)> = (0..300).map(|i| (vec![i % 7, if i < 200 { i * 1_000_003 } else { -i * 77 }], 1)).collect();
    pairs.extend((0..20).map(|i| (vec![3, 5_000_000_000 + i], 1)));
    pairs.extend((0..20).map(|i| (vec![3, 5_000_000_000 + i], -1)));
    consolidate_launch(dir, &t, &pairs)
}

/// A layer over two below: it kills rows of both (its kills by partition, ascending), adds rows of its own, and
/// leaves one partition alone; its sketches continue the layer below's.
fn consolidate_case(dir: &mut Directory) -> Case {
    let first: Vec<(Vec<i64>, i32)> = (0..90).map(|i| (vec![i % 5, i], 1)).collect();
    let second: Vec<(Vec<i64>, i32)> = (0..30).map(|i| (vec![i % 5, i], -1)).chain((100..140).map(|i| (vec![i % 5, i], 1))).collect();
    let t = trace_of(dir, two_cols(), &[first, second]);
    let pairs: Vec<(Vec<i64>, i32)> = [(1, 31), (1, 101), (2, 47), (2, 107), (4, 34)].iter().map(|&(p, v)| (vec![p, v], -1)).chain((200..260).map(|i| (vec![i % 4, i], 1))).collect();
    consolidate_launch(dir, &t, &pairs)
}

/// A layer of thousands of rows over a layer below, the run's pairs in no order: its sorts take more than one merge
/// pass, its ranges more than one chunk of rows, its kills (half the rows below, in three partitions) a sort of
/// their own.
fn consolidate_large_case(dir: &mut Directory) -> Case {
    let first: Vec<(Vec<i64>, i32)> = (0..3000).map(|i| (vec![i % 3, i * 11], 1)).collect();
    let t = trace_of(dir, two_cols(), &[first]);
    let n = 3500i64;
    // Pair `k` of the run, scrambled: kills of every other row below, then rows added (some pushed and taken again).
    let pair = |k: i64| -> (Vec<i64>, i32) { if k < 1500 { (vec![(2 * k) % 3, 2 * k * 11], -1) } else { (vec![k % 3, 100_000 + k * 7], 1) } };
    let mut pairs: Vec<(Vec<i64>, i32)> = (0..n).map(|i| pair(i * 1_201 % n)).collect();
    pairs.extend((0..40).map(|i| (vec![1, 9_000_000 + i], 1)).chain((0..40).map(|i| (vec![1, 9_000_000 + i], -1))));
    consolidate_launch(dir, &t, &pairs)
}

/// A trace of one column, no partition: its row index is its sorted column.
fn consolidate_one_col_case(dir: &mut Directory) -> Case {
    let shape = Shape::run(vec![ColType::I64], vec![0], None);
    let t = trace_of(dir, shape, &[(0..50).map(|i| (vec![3 * i], 1)).collect()]);
    let pairs: Vec<(Vec<i64>, i32)> = (0..10).map(|i| (vec![6 * i], -1)).chain((0..25).map(|i| (vec![3 * i + 1], 1))).collect();
    consolidate_launch(dir, &t, &pairs)
}

/// A trace of twelve columns (past `MAX_KEY`: no row index) with a `Hash` index on its second, as the tape port's: a
/// layer over two below killing rows of both, found through that index.
fn consolidate_wide_case(dir: &mut Directory) -> Case {
    let mut shape = Shape::run([ColType::I32, ColType::I32].into_iter().chain(std::iter::repeat_n(ColType::I64, 10)).collect(), (0..12).collect(), Some(0));
    shape.indexes = vec![rerail_blocks::layer::IndexSpec::Hash(vec![1])];
    // Row `i`: its document, its path (shared with others: one key of the index many rows), its values its own.
    let row = |i: i64| -> Vec<i64> { [i % 4, i % 9].into_iter().chain((0..10).map(|c| i * 31 + c)).collect() };
    let first: Vec<(Vec<i64>, i32)> = (0..40).map(|i| (row(i), 1)).collect();
    let second: Vec<(Vec<i64>, i32)> = (0..8).map(|i| (row(i), -1)).chain((40..60).map(|i| (row(i), 1))).collect();
    let t = trace_of(dir, shape, &[first, second]);
    let pairs: Vec<(Vec<i64>, i32)> = [10, 11, 45, 50].iter().map(|&i| (row(i), -1)).chain((60..70).map(|i| (row(i), 1))).collect();
    consolidate_launch(dir, &t, &pairs)
}

/// The newest two layers of three merged over the first: rows added and killed among them cancel, a row killed below
/// stays killed.
fn merge_case(dir: &mut Directory) -> Case {
    let first: Vec<(Vec<i64>, i32)> = (0..60).map(|i| (vec![i % 3, i], 1)).collect();
    let second: Vec<(Vec<i64>, i32)> = (0..10).map(|i| (vec![i % 3, i], -1)).chain((100..130).map(|i| (vec![i % 3, i], 1))).collect();
    let third: Vec<(Vec<i64>, i32)> = (100..110).map(|i| (vec![i % 3, i], -1)).chain((10..15).map(|i| (vec![i % 3, i], -1))).chain((200..205).map(|i| (vec![i % 3, i], 1))).collect();
    merge_launch(dir, &[first, second, third])
}

/// The newest two layers of three merged, thousands of rows and kills among them: its sorts take more than one merge
/// pass.
fn merge_large_case(dir: &mut Directory) -> Case {
    let first: Vec<(Vec<i64>, i32)> = (0..2000).map(|i| (vec![i % 3, i], 1)).collect();
    let second: Vec<(Vec<i64>, i32)> = (0..2000).filter(|i| i % 4 == 1).map(|i| (vec![i % 3, i], -1)).chain((5000..7000).map(|i| (vec![i % 3, i], 1))).collect();
    let third: Vec<(Vec<i64>, i32)> = (5000..7000).filter(|i| i % 3 == 0).map(|i| (vec![i % 3, i], -1)).chain((0..2000).filter(|i| i % 4 == 2).map(|i| (vec![i % 3, i], -1))).chain((9000..10500).map(|i| (vec![i % 3, i], 1))).collect();
    merge_launch(dir, &[first, second, third])
}

/// The newest two of `layers` merged over the first: the merge's room the pairs the host pushed into them (its own
/// record, AD-003 C1: no layer read).
fn merge_launch(dir: &mut Directory, layers: &[Vec<(Vec<i64>, i32)>]) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let mut t = Trace::new(&two_cols()).expect("a trace").with_roll_up(RollUp::Never);
    let first = push_layer(&cpu, dir, &mut t, &layers[0]).expect("a layer");
    push_layer(&cpu, dir, &mut t, &layers[1]).expect("a layer");
    let head = push_layer(&cpu, dir, &mut t, &layers[2]).expect("a layer");
    let rows = layers[1].len() + layers[2].len();
    let out = dir.make_placed(t.shape().placement, kind::FACTS, rerail_delta_twins::trace::out_bytes(rows), rerail_blocks::layer::layer_room(t.shape(), rows)).expect("a layer's block"); // host point: launch (a slot's reservation: the host reserves, the operation writes, AD-003 A4)
    dir.refer(out, first, BODY_AT).expect("the layer below referred to");
    let scratch = crate::trace::scratch_slot(dir, rows);
    let control = dir.make(kind::CONTROL, rerail_delta_twins::trace::CONTROL_BYTES);
    Case { slots: vec![head, out, scratch, control], params: params(rerail_delta_twins::trace::MergeP { head: head.0, count: 2, below: first.0, below_at: BODY_AT as u32, gate: 0 }) }
}

/// A commit's gated merge (AD-003 B2): the newest layer of three committed by `consolidate` over two, its control's
/// due words the range it found (`due`), so the merge reads them where the commit left them.
fn gated_launch(dir: &mut Directory, due: bool) -> Case {
    // Geometric: each layer at most half the one below, then a layer big enough to be due over both (or not).
    let first: Vec<(Vec<i64>, i32)> = (0..200).map(|i| (vec![i % 3, i], 1)).collect();
    let second: Vec<(Vec<i64>, i32)> = (300..330).map(|i| (vec![i % 3, i], 1)).collect();
    let n = if due { 60 } else { 4 };
    let third: Vec<(Vec<i64>, i32)> = (300..310).map(|i| (vec![i % 3, i], -1)).chain((400..400 + n).map(|i| (vec![i % 3, i], 1))).collect();
    let mut t = trace_of(dir, two_cols(), &[first, second]);
    let ops = crate::op::Runner::new().expect("the engine's operations");
    let below = t.head().expect("a head");
    let runs = given_runs(&ops, dir, t.shape(), &third);
    let made = dir.make_placed(t.shape().placement, kind::FACTS, rerail_delta_twins::trace::out_bytes(third.len()), rerail_blocks::layer::layer_room(t.shape(), third.len())).expect("a layer's block"); // host point: launch (a slot's reservation: the host reserves, the operation writes, AD-003 A4)
    dir.refer(made, below, BODY_AT).expect("the head referred to");
    let control = dir.make(kind::CONTROL, rerail_delta_twins::trace::CONTROL_BYTES);
    let scratch = crate::trace::scratch_slot(dir, third.len());
    let p = params(rerail_delta_twins::trace::ConsolidateP { below: below.0, below_at: BODY_AT as u32 });
    ops.run(dir, &CONSOLIDATE, &[runs, made, control, scratch], &p, crate::op::Tiling::WHOLE).expect("the commit");
    dir.freeze(made).expect("frozen");
    let rows = 30 + third.len();
    let out = dir.make_placed(t.shape().placement, kind::FACTS, rerail_delta_twins::trace::out_bytes(rows), rerail_blocks::layer::layer_room(t.shape(), rows)).expect("a layer's block"); // host point: launch (a slot's reservation: the host reserves, the operation writes, AD-003 A4)
    let scratch = crate::trace::scratch_slot(dir, rows);
    t.clear(dir);
    Case { slots: vec![made, out, scratch, control], params: params(rerail_delta_twins::trace::MergeP { head: made.0, count: 0, below: NONE, below_at: BODY_AT as u32, gate: 1 }) }
}

/// `house` over `texts` (each a blob, laid in one frozen block, the case's input bytes), the blobs' rows holding
/// `known`'s already, and the rows' open runs holding `open`'s (housed earlier in the run): each made by a `house` of
/// its own (AD-003 C1: the operation names and writes them).
fn house_launch(dir: &mut Directory, texts: &[Vec<u8>], known: &[u8], open: &[u8]) -> Case {
    use rerail_delta_twins::house as twin;
    let ops = Runner::new().expect("the engine's operations");
    // Each blob at its place, 8-aligned, written into the block as the case's input (the host originates it).
    let all: Vec<&[u8]> = texts.iter().map(Vec::as_slice).chain([known, open]).collect();
    let mut places = Vec::new();
    let mut end = 0;
    for t in &all {
        places.push((BODY_AT + end, t.len()));
        end = (end + t.len()).next_multiple_of(8);
    }
    let b = ops
        .input(dir, kind::TAPE, end.max(8), |bytes| {
            for (t, &(at, len)) in all.iter().zip(&places) {
                bytes[at..at + len].copy_from_slice(t); // copy: not block data (a case's input bytes, the host's own) host point: launch (the case's inputs)
            }
        })
        .expect("the blobs' bytes");
    dir.freeze(b).expect("frozen");
    let n = texts.len();
    let place = |k: usize| crate::files::Placed { block: b, at: places[k].0, len: places[k].1 };
    let shape = crate::files::blobs_shape().encode().expect("a shape");
    // The blobs' rows: `known`'s, housed and committed.
    let mut t = Trace::new(&crate::files::blobs_shape()).expect("a trace").with_roll_up(RollUp::Never);
    let first = crate::trace::open_runs(dir, &shape, 2);
    crate::house::launch(&ops, dir, &[place(n)], None, first).expect("the known blob housed");
    let head = t.commit(&ops, dir, first, crate::op::Tiling::WHOLE).expect("the blobs' rows").expect("a head");
    // The rows' open runs: `open`'s, housed earlier in the run.
    let runs = crate::trace::open_runs(dir, &shape, 2 * n + 2);
    crate::house::launch(&ops, dir, &[place(n + 1)], Some(head), runs).expect("the open blob housed");
    let rows: Vec<(Vec<i64>, i32)> = (0..n).map(|k| (vec![i64::from(b.0), places[k].0 as i64, places[k].1 as i64], 1)).collect();
    let plan = crate::plan::Plan::write(&ops, dir, &[crate::plan::Section { tag: crate::plan::Tag::Places, shape: crate::house::places_shape().encode().expect("a shape"), rows: &rows }]).expect("a plan");
    let (pb, at) = plan.at(crate::plan::Tag::Places).expect("its section");
    let names = dir.make(kind::CONTROL, twin::names_bytes(n)); // host point: launch (a slot's reservation: the host reserves, the operation writes, AD-003 A4)
    let far = places[..n].iter().map(|p| p.0).max().unwrap_or(BODY_AT);
    dir.refer(names, b, far).expect("the blobs' block");
    let p = crate::house::HouseP::of(at as u64, head.0, &[(b.0, far as u32)]).expect("one block");
    Case { slots: vec![pb, head, runs, names], params: p.to_vec() }
}

/// `names` over an atoms block holding some names already (made by a launch of its own): `names` found and not.
fn names_launch(dir: &mut Directory, make: bool) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let atoms = crate::sym::Atoms::new(dir);
    crate::intern::symbols(&cpu, dir, atoms, &["a.rerail", "module", "\u{e9}t\u{e9}", "x"], true).expect("names made");
    let names = ["x", "b.rerail", "a.rerail", "", "\u{e9}t\u{e9}", "b.rerail", "a name past eight bytes", "z"];
    let (plan, p) = crate::intern::names_plan(&cpu, dir, &names, make).expect("the names' plan");
    let answer = dir.make(kind::CONTROL, rerail_delta_twins::intern::names_answer_bytes(names.len())); // host point: launch (a slot's reservation: the host reserves, the operation writes, AD-003 A4)
    Case { slots: vec![plan.block, atoms.0, answer], params: p.to_vec() }
}

/// Names found and not, none made.
fn names_case(dir: &mut Directory) -> Case {
    names_launch(dir, false)
}

/// Names found and made, in order (a repeated new one made once).
fn names_made_case(dir: &mut Directory) -> Case {
    names_launch(dir, true)
}

/// Blobs new, known (in the rows), housed earlier in the run (in the open runs), repeated in the launch, and empty;
/// their lengths about a SHA-256 block's padding.
fn house_case(dir: &mut Directory) -> Case {
    let texts: Vec<Vec<u8>> = vec![b"abc".to_vec(), b"known".to_vec(), b"open".to_vec(), vec![b'a'; 55], vec![b'a'; 56], vec![b'a'; 64], b"abc".to_vec(), Vec::new()];
    house_launch(dir, &texts, b"known", b"open")
}

/// Many blobs, some long (several blocks of SHA-256), some repeated: the probe's rounds over a group.
fn house_large_case(dir: &mut Directory) -> Case {
    let texts: Vec<Vec<u8>> = (0..300).map(|i: usize| (0..(i * 37) % 700).map(|k| (k * 31 + i % 50) as u8).collect()).collect();
    house_launch(dir, &texts, &texts[7], &texts[11])
}

/// A gated merge with two layers below the commit's due: merged, its layer referring to the one below them.
fn merge_gated_case(dir: &mut Directory) -> Case {
    gated_launch(dir, true)
}

/// A gated merge with none due: no item runs.
fn merge_not_due_case(dir: &mut Directory) -> Case {
    gated_launch(dir, false)
}

/// A cache holding the sizes of documents 1 to 20 (kept by a pass of `k0_pass` over them, AD-003 C1), found by its
/// index; 5 and 7 gone, 1 and 3 read: the room 5's and 7's kept rows take, and 1's and 3's nodes.
fn room_of_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let atoms = crate::sym::Atoms::new(dir);
    let srcs: Vec<String> = (1..=20).map(|d| (0..d % 4 + 1).map(|i| format!("p{d}(x) :- e(x, {i}).\n")).collect()).collect();
    let srcs: Vec<&str> = srcs.iter().map(String::as_str).collect();
    let all = k0_docs(&cpu, dir, atoms, &srcs, |k| k as i64 + 1);
    let c = OpCache::new(dir);
    c.begin(&cpu, dir, &CacheKey::state(0)).expect("an open cache");
    let none = parts_block(&cpu, dir, &[i64::MAX]);
    let runs: Vec<crate::dir::BlockId> = (0..k0_twin::R).map(|k| Trace::new(&crate::kform::shape(k)).expect("a trace").open(dir, 4096)).collect();
    crate::k0::k0_pass(&cpu, dir, atoms.0, &all, &none, 1, &runs, Some(c.0)).expect("the sizes kept");
    c.commit(&cpu, dir, &CacheKey::state(0xd1)).expect("a committed cache");
    let gone = parts_block(&cpu, dir, &[5, 7]);
    let docs = k0_docs(&cpu, dir, atoms, &["e(1, 2).\np(x) :- e(x, _).\n", "q(\"s\").\n"], |k| [1, 3][k]);
    let room = dir.make(kind::CONTROL, 8 * k0_twin::R);
    Case { slots: vec![c.0, gone.id(), docs.first, room], params: vec![] }
}

/// A document set of 1, 2, 3 and 4, 2 gone since: the blocks of 1's and 4's blobs and 3's source; 3 missing its tape.
fn named_blocks_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let blobs = blob_rows(&cpu, dir);
    let mut t = doc_trace();
    push_layer(&cpu, dir, &mut t, &[(doc_row(1), 1), (doc_row(2), 1), (doc_row(3), 1)]).expect("a layer");
    let set = push_layer(&cpu, dir, &mut t, &[(doc_row(2), -1), (doc_row(4), 1)]).expect("a layer");
    let (blocks, missing) = (Parts::open(dir, 12).expect("a parts block"), Parts::open(dir, 4).expect("a parts block"));
    let c = DOC_ROW;
    let p = NamedP { set: u64::from(set.0), blobs: u64::from(blobs.0), arity: 13, module: c.module as u32, source: c.source as u32, tape: c.tape as u32, syms: c.syms as u32, pad: 0 };
    Case { slots: vec![set, blobs, blocks, missing], params: params(p) }
}

/// The block layouts the kernels read, by name: the twins' own constants.
pub fn layout() -> Vec<(&'static str, usize)> {
    use rerail_rr_syntax::tape_format::f16::head as f16_head;
    vec![
        ("BODY_AT", BODY_AT),
        ("REFS_AT", rerail_blocks::gens::REFS_AT),
        ("REFS_MAGIC", rerail_blocks::gens::REFS_MAGIC as usize),
        ("MAX_REFS", rerail_blocks::gens::MAX_REFS),
        ("MAX_SLOTS", rerail_delta_twins::MAX_SLOTS),
        ("CACHE_BYTES", cache_twin::CACHE_BYTES),
        ("CACHE_STATE_AT", cache_twin::STATE_AT),
        ("CACHE_OPEN_AT", cache_twin::OPEN_AT),
        ("CACHE_HELD_AT", cache_twin::HELD_AT),
        ("CACHE_USED_AT", cache_twin::USED_AT),
        ("CACHE_INDEX_AT", cache_twin::INDEX_AT),
        ("CACHE_FILLED_AT", cache_twin::FILLED_AT),
        ("CACHE_FREE_AT", cache_twin::FREE_AT),
        // `rerail_delta_core::runs`, `::layer`, `::relation` and `::trace`.
        ("NONE", NONE as usize),
        ("MAX_LAYERS", MAX_LAYERS),
        ("SHAPE_ARITY_AT", offset_of!(ShapeW, arity)),
        ("SHAPE_PARTITION_AT", offset_of!(ShapeW, partition)),
        ("SHAPE_ORDER_AT", offset_of!(ShapeW, order)),
        ("RUNS_CAP_AT", BODY_AT + offset_of!(RunsHead, cap)),
        ("RUNS_MAGIC_AT", BODY_AT + offset_of!(RunsHead, magic)),
        ("RUNS_MAGIC", rerail_blocks::layer::RUNS_MAGIC as usize),
        ("RUNS_HEAD_BYTES", size_of::<RunsHead>()),
        ("RUNS_CLAIMED_AT", BODY_AT + offset_of!(RunsHead, claimed)),
        ("RUNS_NEEDED_AT", BODY_AT + offset_of!(RunsHead, needed)),
        ("RUNS_TYPES_AT", BODY_AT + offset_of!(RunsHead, shape) + offset_of!(ShapeW, types)),
        ("RUNS_COL_AT", BODY_AT + offset_of!(RunsHead, col_at)),
        ("RUNS_DIFF_AT", BODY_AT + offset_of!(RunsHead, diff_at)),
        ("LAYER_ROWS_AT", BODY_AT + offset_of!(LayerHead, rows)),
        ("LAYER_PARTS_AT", BODY_AT + offset_of!(LayerHead, parts)),
        ("LAYER_GONE_AT", BODY_AT + offset_of!(LayerHead, gone)),
        ("LAYER_SHAPE_AT", BODY_AT + offset_of!(LayerHead, shape)),
        ("REL_FLAGS_AT", offset_of!(Relation, flags)),
        ("REL_BASE_ROWS_AT", offset_of!(Relation, base_rows)),
        ("REL_BASE_BLOCK_AT", offset_of!(Relation, base_block)),
        ("REL_FAR_BASE", FAR_BASE as usize),
        // A relation as its writer lays it out (`<ukl/delta/relw.h>`): its descriptor, its rows' and columns'
        // directories, its index entries, and the flags it is frozen with.
        ("REL_ARITY_AT", offset_of!(Relation, arity)),
        ("REL_LIVE_AT", offset_of!(Relation, live)),
        ("REL_OKEY_AT", offset_of!(Relation, okey)),
        ("REL_NOKEY_AT", offset_of!(Relation, nokey)),
        ("REL_NINDEX_AT", offset_of!(Relation, nindex)),
        ("REL_ROWS_AT", offset_of!(Relation, rows)),
        ("REL_KILLED_AT", offset_of!(Relation, killed)),
        ("REL_INDEXES_AT", offset_of!(Relation, indexes)),
        ("REL_STATS_AT", offset_of!(Relation, stats)),
        ("REL_BASE_OFF_AT", offset_of!(Relation, base_off)),
        ("REL_SKETCHES_AT", offset_of!(Relation, sketches)),
        ("REL_DIRS_AT", Relation::DIRS_AT),
        ("REL_FROZEN", FROZEN as usize),
        ("REL_DELTA", DELTA as usize),
        ("REL_CONTINUES", CONTINUES as usize),
        ("REL_ADDED_INDEXES", ADDED_INDEXES),
        ("ROWS_LEN_AT", offset_of!(Rows, len)),
        ("ROWS_RESERVED_AT", offset_of!(Rows, reserved)),
        ("ROWS_MIN_LOG_AT", offset_of!(Rows, min_log)),
        ("ROWS_NCHUNKS_AT", offset_of!(Rows, nchunks)),
        ("ROWS_NCOLS_AT", offset_of!(Rows, ncols)),
        ("ROWS_COLS_AT", offset_of!(Rows, cols)),
        ("ROWS_MIN_LOG", rerail_blocks::rows::MIN_LOG as usize),
        ("ROWS_I32", rerail_blocks::rows::I32 as usize),
        ("ROWS_SIGNED", rerail_blocks::rows::SIGNED as u32 as usize),
        ("COLDIR_BYTES", size_of::<ColDir>()),
        ("COLDIR_WIDTH_AT", offset_of!(ColDir, width)),
        ("COLDIR_RUNS_AT", offset_of!(ColDir, runs)),
        ("COLDIR_CHUNK_AT", offset_of!(ColDir, chunk)),
        ("INDEX_BYTES", size_of::<Index>()),
        ("INDEX_NCOLS_AT", offset_of!(Index, ncols)),
        ("INDEX_ORDERED_AT", offset_of!(Index, ordered)),
        ("INDEX_KEY_AT", offset_of!(Index, key)),
        ("INDEX_MASK_AT", offset_of!(Index, mask)),
        ("INDEX_OFFS_AT", offset_of!(Index, offs)),
        ("INDEX_ROWS_AT", offset_of!(Index, rows)),
        ("INDEX_MARKS_AT", offset_of!(Index, marks)),
        ("INDEX_MARK_SAME", rerail_blocks::relation::MARK_SAME as usize),
        ("INDEX_MARK_REACH", MARK_REACH),
        ("KEY_SEED", rerail_blocks::SEED as usize),
        ("BLOCK_PAGE", rerail_blocks::block::PAGE),
        ("MAX_COLS", rerail_blocks::layer::MAX_COLS),
        ("MAX_KEY", rerail_blocks::layer::MAX_KEY),
        ("MAX_IX", rerail_blocks::layer::MAX_IX),
        // A layer's header, its shape, and a run's (`rerail_delta_core::layer`, `::runs`).
        ("LAYER_LEN_AT", BODY_AT + offset_of!(LayerHead, len)),
        ("LAYER_MAGIC_AT", BODY_AT + offset_of!(LayerHead, magic)),
        ("LAYER_STATE_AT", BODY_AT + offset_of!(LayerHead, state)),
        ("LAYER_ADDED_AT", BODY_AT + offset_of!(LayerHead, added)),
        ("LAYER_NGONE_AT", BODY_AT + offset_of!(LayerHead, ngone)),
        ("LAYER_NPARTS_AT", BODY_AT + offset_of!(LayerHead, nparts)),
        ("LAYER_DIGEST_AT", BODY_AT + offset_of!(LayerHead, digest)),
        ("LAYER_STATE_DIGEST_AT", BODY_AT + offset_of!(LayerHead, state_digest)),
        ("LAYER_BODY", rerail_blocks::layer::LAYER_BODY),
        ("LAYER_MAGIC", rerail_blocks::layer::LAYER_MAGIC as usize),
        ("LAYER_OPEN", rerail_blocks::layer::OPEN as usize),
        ("LAYER_COMMITTED", rerail_blocks::layer::COMMITTED as usize),
        ("ENC_OPEN", rerail_blocks::layer::ENC_OPEN as usize),
        ("SHAPE_BYTES", size_of::<ShapeW>()),
        ("SHAPE_LEVELS_AT", offset_of!(ShapeW, levels)),
        ("SHAPE_ENCODING_AT", offset_of!(ShapeW, encoding)),
        ("SHAPE_NIDX_AT", offset_of!(ShapeW, nidx)),
        ("SHAPE_TYPES_AT", offset_of!(ShapeW, types)),
        ("SHAPE_INDEXES_AT", offset_of!(ShapeW, indexes)),
        ("SHAPE_INDEX_BYTES", size_of::<rerail_blocks::layer::IndexW>()),
        ("IX_HASH", rerail_blocks::layer::IX_HASH as usize),
        ("RUNS_SHAPE_AT", BODY_AT + offset_of!(RunsHead, shape)),
        // `rerail_delta_twins::trace`'s control, and a column's sketch (`rerail_delta_core::sketch`'s kept form).
        ("TRACE_CONTROL_BYTES", rerail_delta_twins::trace::CONTROL_BYTES),
        ("TRACE_PAIRS_AT", rerail_delta_twins::trace::PAIRS_AT),
        ("TRACE_REFUSED_SUM", rerail_delta_twins::trace::REFUSED_SUM as usize),
        ("TRACE_REFUSED_GONE", rerail_delta_twins::trace::REFUSED_GONE as usize),
        ("TRACE_REFUSED_ADDED", rerail_delta_twins::trace::REFUSED_ADDED as usize),
        ("TRACE_REFUSED_OUTGREW", rerail_delta_twins::trace::REFUSED_OUTGREW as usize),
        ("TRACE_DUE_BELOW_AT", rerail_delta_twins::trace::DUE_BELOW_AT),
        ("TRACE_HEAD_AT", rerail_delta_twins::trace::HEAD_AT),
        ("TRACE_HEAD_BELOW", rerail_delta_twins::trace::HEAD_BELOW as usize),
        ("TRACE_HEAD_MADE", rerail_delta_twins::trace::HEAD_MADE as usize),
        ("TRACE_HEAD_MERGED", rerail_delta_twins::trace::HEAD_MERGED as usize),
        ("SKETCH_FEW", kept_form::FEW),
        ("SKETCH_REGISTERS", kept_form::REGISTERS),
        ("SKETCH_BUCKETS", kept_form::BUCKETS),
        ("SKETCH_RANKS", kept_form::RANKS),
        ("SKETCH_DENSE_WIDTH", kept_form::DENSE_WIDTH),
        ("SKETCH_SPARSE_LIMIT", kept_form::SPARSE_LIMIT),
        ("SKETCH_SPARSE_SLOTS", kept_form::SPARSE_SLOTS),
        ("SKETCH_SPARSE_FIRST", kept_form::SPARSE_FIRST),
        ("SKETCH_FORMAT", usize::from(kept_form::SKETCH_FORMAT)),
        ("SKETCH_LABEL_LIMIT", kept_form::LABEL_LIMIT as usize),
        ("SKETCH_WORK", rerail_blocks::sketch::WORK_BYTES.next_multiple_of(64)),
        // `rerail_delta_twins::drop`'s parts block.
        ("PARTS_N_AT", drop_twin::N_AT),
        ("PARTS_AT", drop_twin::PARTS_AT),
        // `rerail_delta_twins::cache`'s entries.
        ("CACHE_ENTRIES_AT", cache_twin::ENTRIES_AT),
        ("CACHE_ENTRY_BYTES", cache_twin::ENTRY_BYTES),
        ("CACHE_INDEX_COLS", cache_twin::INDEX_COLS as usize),
        ("CACHE_INDEX_LEAST", cache_twin::INDEX_LEAST),
        ("FENCE", cache_twin::FENCE),
        // `rerail_delta_twins::k0`'s docs block and the relations a pass writes.
        ("DOCS_LEN_AT", k0_twin::DOCS_LEN_AT),
        ("DOCS_N_AT", k0_twin::DOCS_N_AT),
        ("DOCS_MISSING_AT", k0_twin::DOCS_MISSING_AT),
        ("DOCS_NODES_AT", k0_twin::DOCS_NODES_AT),
        ("DOCS_AT", k0_twin::DOCS_AT),
        ("DOC_WORDS", k0_twin::DOC_WORDS),
        ("K0_RELATIONS", k0_twin::R),
        // An atoms block's root (`rerail_blocks::atoms`), at the block header's root word.
        ("ATOMS_ROOT_WORD", offset_of!(rerail_blocks::block::Header, root)),
        ("ATOMS_FIRST_AT", offset_of!(AtomsRoot, first)),
        ("ATOMS_CAP_AT", offset_of!(AtomsRoot, cap)),
        ("ATOMS_BYTES_CAP_AT", offset_of!(AtomsRoot, bytes_cap)),
        ("ATOMS_COUNT_AT", offset_of!(AtomsRoot, count)),
        ("ATOMS_BYTES_LEN_AT", offset_of!(AtomsRoot, bytes_len)),
        ("ATOMS_MASK_AT", offset_of!(AtomsRoot, mask)),
        ("ATOMS_PLACED_AT", offset_of!(AtomsRoot, placed)),
        ("ATOMS_ENDS_AT", offset_of!(AtomsRoot, ends)),
        ("ATOMS_HASHES_AT", offset_of!(AtomsRoot, hashes)),
        ("ATOMS_TABLE_AT", offset_of!(AtomsRoot, table)),
        ("ATOMS_STRINGS_AT", offset_of!(AtomsRoot, strings)),
        // `rerail_delta_twins::intern`'s symbols block and the language's table, and the kinds it reads names by.
        ("GIVEN_PATH_LEN_AT", intern_twin::GIVEN_PATH_LEN_AT),
        ("GIVEN_MODULE_LEN_AT", intern_twin::GIVEN_MODULE_LEN_AT),
        ("GIVEN_AT", intern_twin::GIVEN_AT),
        ("TAPE_NEWLINES_AT", f16_head::NEWLINES),
        ("TAPE_SOURCE_LEN_AT", f16_head::SOURCE_LEN),
        ("TAPE_NODES_AT", f16_head::NODES),
        ("TAPE_CW_AT", f16_head::CW),
        ("TAPE_VW_AT", f16_head::VW),
        ("TAPE_WIDTHS_AT", f16_head::WIDTHS),
        ("TAPE_STRIDE_AT", f16_head::STRIDE),
        ("TAPE_BLOCKS_AT", f16_head::BLOCKS),
        ("TAPE_TAIL_AT", f16_head::TAIL),
        ("RR_CUT", rerail_rr_syntax::tape::lang().device().0 as usize),
        ("RR_PER", rerail_rr_syntax::tape::lang().device().1 as usize),
        ("SYMS_PATH_SYM_AT", intern_twin::PATH_SYM_AT),
        ("SYMS_MODULE_SYM_AT", intern_twin::MODULE_SYM_AT),
        ("SYMS_NODES_AT", intern_twin::NODES_AT),
        ("SYM_NEW", intern_twin::NEW as usize),
        ("SYM_FIND", intern_twin::FIND as usize),
        ("LANG_CODES_N_AT", intern_twin::LANG_CODES_N_AT),
        ("LANG_NAMES_N_AT", intern_twin::LANG_NAMES_N_AT),
        ("LANG_CODES_AT", intern_twin::LANG_CODES_AT),
        ("LANG_EXTRA", intern_twin::LANG_EXTRA as usize),
        ("KIND_IDENTIFIER", Kind::Identifier as usize),
        ("KIND_VARIABLE", Kind::Variable as usize),
        ("KIND_STRING", Kind::String as usize),
        ("FIRST_ANONYMOUS", rerail_rr_syntax::tape::FIRST_ANONYMOUS as usize),
        ("VIEW_WORDS", intern_twin::VIEW_WORDS),
        ("LANG_FIELD", intern_twin::LANG_FIELD as usize),
        ("KIND_NUMBER", Kind::Number as usize),
        ("KIND_WILDCARD", Kind::Wildcard as usize),
        ("KIND_CLAUSE", Kind::Clause as usize),
        ("KIND_CONJUNCTION", Kind::Conjunction as usize),
        ("KIND_ATOM", Kind::Atom as usize),
        ("KIND_NEGATION", Kind::Negation as usize),
        ("KIND_COMPARISON", Kind::Comparison as usize),
        ("FIELD_RELATION", field("relation")),
        ("FIELD_HEAD", field("head")),
        ("FIELD_MODAL", field("modal")),
        ("FIELD_EDIT", field("edit")),
        ("FIELD_ARGUMENTS", field("arguments")),
        ("FIELD_BODY", field("body")),
        ("FIELD_OPERAND", field("operand")),
        ("FIELD_OPERATOR", field("operator")),
        ("FIELD_LEFT", field("left")),
        ("FIELD_RIGHT", field("right")),
        // `rerail_delta_twins::k0`'s slots and control.
        ("K0_DOCS", k0_twin::DOCS),
        ("K0_ATOMS", k0_twin::ATOMS),
        ("K0_CONTROL", k0_twin::CONTROL),
        ("K0_GONE", k0_twin::GONE),
        ("K0_RUNS", k0_twin::RUNS),
        ("K0_CACHE", k0_twin::CACHE),
        ("K0_LANG", k0_twin::LANG),
        ("K0_REFUSED_NODE_AT", k0_twin::REFUSED_NODE),
        ("K0_REFUSED_WHY_AT", k0_twin::REFUSED_WHY),
        ("K0_REFUSED_DOC_AT", k0_twin::REFUSED_DOC),
        ("K0_PLACED_AT", k0_twin::PLACED),
        ("K0_REFUSED_MODULE_AT", k0_twin::REFUSED_MODULE),
        ("K0_ENDS_AT", k0_twin::ENDS),
        ("K0_PLACES_AT", k0_twin::PLACES),
        ("K0_UNCLAIMED", k0_twin::UNCLAIMED as usize),
        ("CACHE_DEAD", cache_twin::DEAD as usize),
    ]
}

/// The `.rerail` field named `f`'s number.
fn field(f: &str) -> usize {
    rerail_rr_syntax::tape::FIELD_NAMES.iter().position(|n| *n == f).expect("an rr field")
}

/// `<ukl/delta/layout.h>`'s text: `layout`'s constants.
pub fn layout_h() -> String {
    let mut s = String::from(
        "// Generated by native/crates/delta_exec/src/ukl.rs (`layout_h`); do not edit. The block layouts the delta operations'\n\
         // kernels read, each the twins' own constant (decision 0736). `RERAIL_WRITE_LAYOUT=1 cargo test -p rerail-delta-exec\n\
         // --lib ukl::tests::the_layout_header_is_the_twins` writes it again.\n#pragma once\n",
    );
    for (name, v) in layout() {
        s += &format!("#define {name} {v}u\n");
    }
    // The signed ones, as their bits: `k0`'s no document.
    s += &format!("#define NO_DOC ((int64_t){:#x}ull)\n", k0_twin::NO_DOC as u64);
    s
}

#[cfg(test)]
#[path = "ukl_tests.rs"]
mod tests;
