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
use rerail_blocks::gens::{BODY_AT, set_word};
use rerail_blocks::col::IntCol;
use rerail_blocks::layer::{ColType, LayerHead, MAX_LAYERS, NONE, RunsHead, Shape, ShapeW};
use rerail_blocks::packed::{PCol, PIndex, Packed};
use rerail_blocks::ranged::{Columns, RangedCol};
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
use rerail_delta_twins::chains as ch_twin;
use rerail_delta_twins::wave as wave_twin;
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
    ("chains", include_str!("../ukl/chains.uglykl")),
    ("wave", include_str!("../ukl/wave.uglykl")),
    ("program", include_str!("../ukl/program.uglykl")),
    // `refs`: no kernel but its header phase, generated (`header_kernels`) over `<ukl/delta/op.h>`.
    ("refs", "#include <ukl/delta/op.h>\n"),
];

/// The operations with a UKL version.
const VERSIONS: &[Ukl] = &[
    Ukl { sig: &CACHE_OPEN, module: "cache", cases: &[cache_open_case], shape: None },
    Ukl { sig: &CACHE_COMMIT, module: "cache", cases: &[cache_commit_case], shape: None },
    Ukl { sig: &ORDER, module: "cache", cases: &[order_case, order_large_case], shape: Some(&crate::cache::ORDER_UKL) },
    Ukl { sig: &DROP_PARTS, module: "drop", cases: &[drop_parts_case, drop_parts_large_case, drop_parts_deltas_case], shape: None },
    Ukl { sig: &SEMI_CHANGE, module: "semi", cases: &[semi_change_case, semi_change_large_case, semi_change_deltas_case, semi_change_orders_case, semi_change_packed_case, semi_change_ranged_case, semi_change_dict_case], shape: None },
    Ukl { sig: &CHANGE_ROWS, module: "semi", cases: &[change_rows_case, change_rows_large_case, change_rows_deltas_case], shape: None },
    Ukl { sig: &REPLACE_ROWS, module: "semi", cases: &[replace_rows_case, replace_rows_large_case], shape: None },
    Ukl { sig: &crate::semi::ANTI_ROWS, module: "semi", cases: &[replace_anti_case], shape: None },
    Ukl { sig: &DOCS_OF, module: "k0", cases: &[docs_of_case, docs_of_large_case], shape: None },
    Ukl { sig: &ROOM_OF, module: "k0", cases: &[room_of_case], shape: None },
    Ukl { sig: &NAMED_BLOCKS, module: "k0", cases: &[named_blocks_case, named_blocks_large_case], shape: None },
    Ukl { sig: &INTERN, module: "intern", cases: &[intern_case, intern_cold_case], shape: Some(&crate::intern::INTERN_UKL) },
    Ukl { sig: &K0_PASS, module: "k0", cases: &[k0_pass_case, k0_fn_case, k0_four_case, k0_agg_case, k0_refused_case, k0_agg_refused_case, k0_shape_refused_case, k0_large_case, k0_refused_large_case], shape: Some(&crate::k0::K0_UKL) },
    Ukl { sig: &CONSOLIDATE, module: "trace", cases: &[consolidate_first_case, consolidate_case, consolidate_one_col_case, consolidate_wide_case, consolidate_large_case, consolidate_orders_case, consolidate_levels_case, consolidate_levels_refused_case, consolidate_packed_case, consolidate_dict_case, consolidate_ranged_case, consolidate_patterns_case, consolidate_range_patterns_case, consolidate_indexes_refused_case], shape: Some(&crate::trace::TRACE_UKL) },
    Ukl { sig: &MERGE, module: "trace", cases: &[merge_case, merge_large_case, merge_delta_case, merge_deltas_case, merge_orders_case, merge_packed_case, merge_dict_case, merge_ranged_case, merge_patterns_case, merge_range_patterns_case], shape: Some(&crate::trace::TRACE_UKL) },
    Ukl { sig: &crate::refs::REFS, module: "refs", cases: &[refs_case], shape: None },
    Ukl { sig: &crate::house::HOUSE, module: "house", cases: &[house_case, house_large_case], shape: None },
    Ukl { sig: &crate::chains::CHAINS, module: "chains", cases: &[chains_l0_case, chains_refused_case, chains_calls_case, chains_real_case, chains_recursive_case, chains_negrec_case, chains_range_case, chains_aggs_case, chains_ranks_case], shape: None },
    Ukl { sig: &crate::chains::PLAN_ORDER, module: "chains", cases: &[plan_two_case, plan_removal_case, plan_skewed_case, plan_hinted_case, plan_drawn_case, plan_observed_case, plan_listed_case, plan_search_case, plan_cmp_case, plan_call_case, plan_cross_case, plan_wider_case, plan_range_case, plan_agg_case, plan_rank_form_case, plan_range_form_case], shape: None },
    Ukl { sig: &crate::chains::PLAN_LINES, module: "chains", cases: &[lines_init_case, lines_fresh_case, lines_ran_case, lines_closure_case, lines_doubled_case, lines_range_case, lines_agg_case], shape: None },
    Ukl { sig: &crate::wave::SEED, module: "wave", cases: &[wave_seed_l0, wave_seed_five, wave_seed_two, wave_seed_order, wave_seed_fix, wave_seed_remove, wave_seed_square, wave_seed_agg, wave_seed_build, wave_seed_rederive, wave_seed_saggs, wave_seed_rank_body, wave_seed_ranks, wave_seed_sranks], shape: None },
    Ukl { sig: &crate::wave::SOURCE, module: "wave", cases: &[wave_source_l0, wave_source_five, wave_source_two, wave_source_order, wave_source_neg, wave_source_fix, wave_source_remove, wave_source_readd, wave_source_rise, wave_source_agg, wave_source_contexts, wave_source_bodies, wave_source_rederive, wave_source_scontexts, wave_source_sbodies, wave_source_rank_body, wave_source_ranks, wave_source_sranks], shape: None },
    Ukl { sig: &crate::wave::JOIN, module: "wave", cases: &[wave_join_l0, wave_join_five, wave_join_two, wave_join_order, wave_join_fix, wave_join_remove, wave_join_readd, wave_join_rise, wave_join_square, wave_join_mutual, wave_join_square_gone, wave_join_heavy, wave_join_cross, wave_join_range, wave_join_range_turned, wave_join_agg, wave_join_rederive, wave_join_sbodies, wave_join_saggs], shape: None },
    Ukl { sig: &crate::wave::SEMI, module: "wave", cases: &[wave_semi_l0, wave_semi_five, wave_semi_two, wave_semi_neg, wave_semi_agg, wave_semi_agg_recheck, wave_semi_ranks, wave_semi_sranks], shape: None },
    Ukl { sig: &crate::wave::FILTER, module: "wave", cases: &[wave_filter_l0, wave_filter_five, wave_filter_two, wave_filter_order, wave_filter_fix, wave_filter_sbodies], shape: None },
    Ukl { sig: &crate::wave::MAP, module: "wave", cases: &[wave_map_l0, wave_map_calls, wave_map_calls_recheck], shape: None },
    Ukl { sig: &crate::intern::INTERN_MADE, module: "intern", cases: &[intern_made_l0, intern_made_calls], shape: None },
    Ukl { sig: &crate::wave::HEAD, module: "wave", cases: &[wave_head_l0, wave_head_five, wave_head_two, wave_head_order, wave_head_neg, wave_head_fix1, wave_head_fix2, wave_head_remove, wave_head_check, wave_head_readd, wave_head_square1, wave_head_square2, wave_head_mutual, wave_head_square_gone, wave_head_agg, wave_head_groups, wave_head_build, wave_head_window, wave_head_window_rederive, wave_head_rederive, wave_head_scontexts, wave_head_sbodies, wave_head_saggs, wave_head_rank_body, wave_head_ranks, wave_head_sranks], shape: None },
    Ukl { sig: &crate::wave::RETRACT, module: "wave", cases: &[wave_retract_two, wave_retract_neg, wave_retract_remove, wave_retract_readd, wave_retract_rise], shape: None },
    Ukl { sig: &crate::program::GATE, module: "program", cases: &[uglycl_gate_case, uglycl_gate_refused_case], shape: None },
    Ukl { sig: &crate::wave::GATE, module: "wave", cases: &[wave_gate_fix1, wave_gate_fix2, wave_gate_remove_terms, wave_gate_recheck, wave_gate_remove, wave_gate_readd, wave_gate_square2], shape: None },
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
            RunsShape::Rel(k) => {
                let (rels, g, k) = crate::op::rel_slot(sig, k).expect("a rel slot (Registry::declare)");
                let (outs, place, bytes) = (rerail_delta_twins::wave::OUTS, rerail_delta_twins::wave::RL_SHAPES_AT, size_of::<rerail_blocks::layer::ShapeW>());
                s += &format!("        // Output {k} of the group: the shape the relations block binds for it.\n");
                s += &format!("        uint32_t shape_at = U32(SLOT({rels}), {place}u) + {bytes}u * (U32(p, {}u) * {outs}u + {k}u);\n", g.at);
                s += &format!("        for (uint32_t w = 0u; w < {}u; w++) U32(SLOT({}), RUNS_SHAPE_AT + 4u * w) = U32(SLOT({rels}), shape_at + 4u * w);\n", bytes / 4, r.slot);
            }
            RunsShape::Fixed(n) => {
                let shape = crate::op::fixed_shape(n).expect("a shape it fixes (Registry::declare)");
                s += &format!("        // {n}'s shape, its words.\n");
                for (w, x) in shape.as_words().iter().enumerate() {
                    s += &format!("        U32(SLOT({}), RUNS_SHAPE_AT + {}u) = 0x{x:08x}u;\n", r.slot, 4 * w);
                }
            }
        }
        s += &format!("        delta_begin_runs(SLOT({0}), desc_row(t.tab, slots[{0}])->len);\n    }}\n", r.slot);
    }
    s += "}\n";
    if sig.runs.is_empty() {
        return s;
    }
    // The clear phase (`op::CLEAR`): each begun runs block's index whose memory may hold earlier bytes (the begins'
    // second word), a word an item: as many items as the largest index's words, each clearing its word in every
    // index that has it.
    let (name, clear) = (sig.name, crate::op::CLEAR);
    let words = |k: usize, slot: usize| format!("(((U32(p, {}u) >> {k}u) & 1u) != 0u ? delta_runs_index_words(SLOT({slot})) : 0u)", begins + 4);
    s += &format!("\n// {name}'s clear phase (generated from its RUNS rows: `ukl::header_kernels`).\nDELTA_COUNT({name}_{clear}_items) {{\n    uint32_t n = 0u;\n");
    for (k, r) in sig.runs.iter().enumerate() {
        s += &format!("    uint32_t n{k} = {};\n    if (n{k} > n) n = n{k};\n", words(k, r.slot));
    }
    s += &format!("    return n;\n}}\nDELTA_LANES({name}_{clear})\n{{\n    DELTA_ITEM(w);\n");
    for (k, r) in sig.runs.iter().enumerate() {
        s += &format!("    if (w < {}) U32(SLOT({1}), U32(SLOT({1}), RUNS_KEYS_AT) + 4u * w) = 0u;\n", words(k, r.slot), r.slot);
    }
    s += "}\n";
    // The index phase (`<ukl/delta/runs.h>`'s `runs_index_take`): where groups do not share plain data within a
    // dispatch, the device runs it after each of the operation's dispatches (`INDEX`), a place an item, over the places
    // its runs blocks claimed since the last.
    let index = crate::op::INDEX;
    s += &format!("\n#if !UKL_SHARE\n// {name}'s index phase (generated from its RUNS rows: `ukl::header_kernels`).\nDELTA_COUNT({name}_{index}_items) {{\n    uint32_t n = 0u;\n");
    for (k, r) in sig.runs.iter().enumerate() {
        s += &format!("    uint32_t n{k} = runs_index_take(SLOT({}));\n    if (n{k} > n) n = n{k};\n", r.slot);
    }
    s += &format!("    return n;\n}}\nDELTA_LANES({name}_{index})\n{{\n    DELTA_ITEM(w);\n");
    for r in sig.runs {
        s += &format!("    runs_index_item(SLOT({}), w);\n", r.slot);
    }
    s + "}\n#endif\n"
}

/// Each module's name and source as a device runs it (`Impl::Ukl`'s): what a device's programs are compiled from, for
/// a device to write their code ahead of time (the CPU's Rust, `rerail-delta-device`'s tests).
pub fn sources() -> Vec<(&'static str, String)> {
    MODULES.iter().map(|&(module, text)| (module, module_source(module, text))).collect()
}

/// What every version's source starts with, after the backend and the descriptor table's reads: a kernel's phase
/// argument (its index, and whether an item is a threadgroup's: `<ukl/delta/op.h>`'s count kernels size the dispatch).
pub const PRELUDE: &str = r#"
typedef struct PhaseP { uint32_t k; uint32_t group; uint32_t w; uint32_t ns; uint32_t ps; uint32_t pad; } PhaseP;
UKL_REFLECT_STRUCT(PhaseP, k, group, w, ns, ps, pad)
typedef struct BatchP { uint32_t w; uint32_t ns; uint32_t launch; uint32_t map_at; } BatchP;
UKL_REFLECT_STRUCT(BatchP, w, ns, launch, map_at)
typedef struct GuardP { uint32_t ctl; uint32_t n; uint32_t negated; uint32_t w; uint32_t w0; uint32_t w1; uint32_t w2; uint32_t w3; uint32_t w4; uint32_t w5; uint32_t w6; uint32_t w7; } GuardP;
UKL_REFLECT_STRUCT(GuardP, ctl, n, negated, w, w0, w1, w2, w3, w4, w5, w6, w7)
"#;

/// A GPU's group, the library's own (`<ukl/delta/op.h>`'s `DELTA_TG`): 64.
pub const GPU_GROUP: u32 = 64;

/// The program of a version's `source` as a device of `group` threads a group runs it: the backend, the descriptor
/// table's reads, `PRELUDE`, then the source; the group's threads defined where they are not the library's own (64).
/// The text is the program's whole: its headers are included, never copied in, so a header's edit changes no text.
pub fn program_text(source: &str, group: u32) -> String {
    // A CPU group is one SIMD group: its width the group's.
    let tg = if group == GPU_GROUP { String::new() } else { format!("#define DELTA_TG {group}u\n#define UKL_SIMD_WIDTH {group}u\n") };
    format!("{tg}#include <ukl/backend.h>\n{}{PRELUDE}{source}", rerail_blocks::gens::DESC_READS)
}

/// The device tests' sample `square`'s UKL version: `square_map_items`, the input's count; `square_map`, an item's
/// square, read and written through the device table where the blocks lie. `power` 3 is a broken one, the cube.
pub fn square_ukl(power: u32) -> &'static str {
    let (n_at, vals_at) = (BODY_AT + 8, BODY_AT + 16);
    let v = if power == 3 { "v * v * v" } else { "v * v" };
    Box::leak(
        format!(
            r#"
#include <ukl/delta/op.h>
DELTA_COUNT(square_map_items) {{ return (uint32_t)U64(SLOT(0), {n_at}u); }}
DELTA_LANES(square_map)
{{
    DELTA_ITEM(k);
    Blk src = SLOT(0), o = SLOT(1);
    uint64_t n = U64(src, {n_at}u);
    U64(o, {BODY_AT}u) = 16u + 8u * n;
    U64(o, {n_at}u) = n;
    int64_t v = ((CLIF_BLOCK_SPACE const int64_t*)(src + {vals_at}u))[k];
    ((CLIF_BLOCK_SPACE int64_t*)(o + {vals_at}u))[k] = {v};
}}
"#
        )
        .into_boxed_str(),
    )
}

/// The CPU's targets (decisions 0747, 0753): each one's name (`ukl-delta-rust`'s), its module in rerail-ukl-rust,
/// and its group (one SIMD group: NEON's two registers, AVX2's ymm, AVX-512's zmm, wasm SIMD128's two v128s).
pub const CPU_TARGETS: [(&str, &str, u32); 5] = [
    ("neon", "delta", 8),
    ("sve2", "delta_sve2", 8),
    ("avx2", "delta_avx2", 8),
    ("avx512", "delta_avx512", 16),
    ("wasm", "delta_wasm", 8),
];

/// The CPU device's programs for groups of `group`: each operation module's source, then the tests' samples (`square`,
/// `cube`), each as `program_text` makes it. What rerail-ukl-rust's files are the Rust of (`ukl-sources`).
pub fn cpu_programs(group: u32) -> Vec<(String, String)> {
    let mut s: Vec<(String, String)> = sources().into_iter().map(|(m, t)| (m.to_string(), t)).collect();
    s.extend([("square".to_string(), square_ukl(2).to_string()), ("cube".to_string(), square_ukl(3).to_string())]);
    s.into_iter().map(|(m, t)| (m, program_text(&t, group))).collect()
}

/// The modules' assembled UKL sources, built once per process.
fn static_sources() -> &'static std::collections::HashMap<&'static str, &'static str> {
    static SOURCES: std::sync::OnceLock<std::collections::HashMap<&'static str, &'static str>> = std::sync::OnceLock::new();
    SOURCES.get_or_init(|| MODULES.iter().map(|&(m, text)| (m, &*Box::leak(module_source(m, text).into_boxed_str()))).collect())
}

/// Module `module`'s assembled UKL source, built once per process.
fn static_module_source(module: &str) -> &'static str {
    static_sources()[module]
}

/// The module whose assembled source `source` is (the one every operation of it is given): a device's program is the
/// module's, compiled once for all its operations.
pub fn module_of(source: &str) -> Option<&'static str> {
    static_sources().iter().find(|(_, s)| std::ptr::eq(s.as_ptr(), source.as_ptr())).map(|(m, _)| *m)
}

/// Operation `sig_name`'s UKL version name, built once per process.
fn static_version_name(sig_name: &str) -> &'static str {
    use std::collections::HashMap;
    use std::sync::OnceLock;
    static NAMES: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    let map = NAMES.get_or_init(|| {
        VERSIONS
            .iter()
            .map(|u| (u.sig.name, &*Box::leak(format!("{} ukl", u.sig.name).into_boxed_str())))
            .collect()
    });
    map[sig_name]
}

/// Device configuration and operation key for per-process twin-check caching.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct CheckedKey {
    devices: u32,
    domain: u32,
    in_memory: bool,
    budget: Option<u64>,
    op_id: crate::op::OpId,
    op: &'static str,
}

fn checked_cache() -> &'static std::sync::Mutex<std::collections::HashMap<CheckedKey, crate::op::Checked>> {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<HashMap<CheckedKey, crate::op::Checked>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn register_one_on(reg: &mut Registry, device: &dyn Kernels, u: &Ukl) -> Result<(), String> {
    let source = static_module_source(u.module);
    let op = reg.find(u.sig).ok_or_else(|| format!("{}: not declared", u.sig.name))?;
    let twin = reg.reference(op).ok_or_else(|| format!("{}: no twin", u.sig.name))?;
    let name = static_version_name(u.sig.name);
    let v = crate::op::Version { name, imp: Impl::Ukl { source, entry: u.sig.name }, devices: EVERY_BACKEND, status: Status::Default, shape: u.shape.unwrap_or(twin.shape), ..twin.clone() };
    let key = CheckedKey { devices: device.devices().0, domain: device.domain(), in_memory: device.memory().is_some(), budget: device.budget(), op_id: op, op: u.sig.name };
    let mut cache = checked_cache().lock().unwrap_or_else(|e| e.into_inner());
    let checked = match cache.get(&key).copied() {
        Some(c) if c.matches(op, name) => c,
        _ => {
            let mut checked = None;
            for case in u.cases {
                checked = Some(reg.check_on(&v, device, case, &TILINGS)?);
            }
            let checked = checked.ok_or_else(|| format!("{}: no case", u.sig.name))?;
            cache.insert(key, checked);
            checked
        }
    };
    drop(cache);
    reg.register(v, checked)
}

/// Registers only `uglycl_gate`'s UKL version on `device` (for `Runner::empty_on`, which lets non-delta callers use
/// UglyCL programs without paying to register/check all experimental delta operations).
pub(crate) fn register_gate_on(reg: &mut Registry, device: &dyn Kernels) -> Result<(), String> {
    let u = VERSIONS.iter().find(|u| u.sig.name == crate::program::GATE.name).ok_or("uglycl_gate: no UKL version")?;
    register_one_on(reg, device, u)
}

/// Each operation's UKL version checked on `device` against its twin, at `TILINGS`, and registered as the device's
/// default. Each operation is checked once per process per device configuration.
pub(crate) fn register_on(reg: &mut Registry, device: &dyn Kernels) -> Result<(), String> {
    for &(module, _) in MODULES {
        for u in VERSIONS.iter().filter(|u| u.module == module) {
            register_one_on(reg, device, u)?;
        }
    }
    Ok(())
}

/// Operation `op`'s UKL version checked alone on `device` against its twin, each case at each tiling apart: each
/// (case, tiling) and its verdict (a repro of one kernel, without the rest of the registry's checks).
#[cfg(any(test, feature = "test-hooks"))]
pub fn check_alone(device: &dyn Kernels, op: &str) -> Vec<(usize, Tiling, Result<(), String>)> {
    let cpu = Runner::new().expect("the CPU's runner");
    let reg = cpu.registry();
    let u = VERSIONS.iter().find(|u| u.sig.name == op).unwrap_or_else(|| panic!("{op}: no UKL version"));
    let source = static_module_source(u.module);
    let id = reg.find(u.sig).expect("declared");
    let twin = reg.reference(id).expect("a twin");
    let v = crate::op::Version { name: "ukl", imp: Impl::Ukl { source, entry: u.sig.name }, devices: EVERY_BACKEND, status: Status::Default, shape: u.shape.unwrap_or(twin.shape), ..twin.clone() };
    let mut out = Vec::new();
    for (k, case) in u.cases.iter().enumerate() {
        for &t in TILINGS.iter() {
            out.push((k, t, reg.check_on(&v, device, case, &[t]).map(|_| ())));
        }
    }
    out
}

/// A block that refers to three others, at their bodies and past them, between two that refer to nothing (`NONE`).
fn refs_case(dir: &mut Directory) -> Case {
    let to: Vec<u32> = (0..3).map(|_| dir.make(kind::FACTS, 8).0).collect();
    let b = dir.make(kind::CONTROL, 8);
    let p = rerail_delta_twins::refs::RefsP::of([(NONE, 0), (to[0], BODY_AT as u32), (to[1], 0), (NONE, 7), (to[2], 4096)]).expect("five pairs");
    Case { slots: vec![b], params: p.to_vec() }
}

/// A runs block of `rows` (`shape`), the case's input written into it directly.
fn given_runs(dir: &mut Directory, shape: &ShapeW, rows: &[(Vec<i64>, i32)]) -> crate::dir::BlockId {
    let runs = crate::trace::open_runs(dir, shape, rows.len().max(1));
    let pin = dir.runs_pin(runs, shape, "a case's rows").expect("a write pin");
    let w = rerail_blocks::layer::RunsW::new(&pin);
    for (r, d) in rows {
        w.push(r, *d).expect("room for the case's rows");
    }
    runs
}

/// A case's params' bytes.
fn params<P: Params>(p: P) -> Vec<u8> {
    let mut b = vec![0; P::SIZE];
    p.write(&mut b);
    b
}

/// A cache committed at state `0xd1`, opened for another (`0xd2`): reset to ∅, then marked open.
fn cache_open_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let c = OpCache::new(dir);
    c.open(&cpu, dir, &CacheKey::state(0)).and_then(|_| c.commit(&cpu, dir, &CacheKey::state(0xd1))).expect("a committed cache");
    Case { slots: vec![c.0], params: params(CacheP { state: 0xd2 }) }
}

/// A cache opened by a run, committed at the state it made (`0xd1`).
fn cache_commit_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let c = OpCache::new(dir);
    c.open(&cpu, dir, &CacheKey::state(0)).expect("an open cache");
    Case { slots: vec![c.0], params: params(CacheP { state: 0xd1 }) }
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
    Case { slots: vec![layer, c.0], params: params(cache_twin::order_params(layer.0, &[1, 0])) }
}

/// `order` at scale: a layer of 5000 rows (more than a chunk's merges: two passes), sorted by two columns with ties.
fn order_large_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let mut t = Trace::new(&Shape::run(vec![ColType::I32, ColType::I64], vec![0, 1], Some(0))).expect("a trace").with_roll_up(RollUp::Never);
    let rows: Vec<(Vec<i64>, i32)> = (0..5000).map(|i| (vec![i % 97, i / 97 * 13 + (i * 7919) % 13], 1)).collect();
    let layer = push_layer(&cpu, dir, &mut t, &rows).expect("a layer");
    let c = OpCache(dir.make_capped(kind::CACHE, cache_twin::CACHE_BYTES, cache_twin::ENTRIES_AT + 512, 1 << 20));
    c.open(&cpu, dir, &CacheKey::state(0)).expect("an open cache");
    Case { slots: vec![layer, c.0], params: params(cache_twin::order_params(layer.0, &[1, 0])) }
}

/// A trace of two layers partitioned on its first column, the second killing a row of the first, its rows in
/// partitions 3 and 1 dropped with sign -1: three rows, partition 1's then 3's, the kill skipped.
fn drop_parts_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let mut t = Trace::new(&Shape::run(vec![ColType::I32, ColType::I64], vec![0, 1], Some(0))).expect("a trace").with_roll_up(RollUp::Never);
    push_layer(&cpu, dir, &mut t, &[(vec![1, 10], 1), (vec![1, 11], 1), (vec![2, 20], 1), (vec![3, 30], 1)]).expect("a layer");
    let head = push_layer(&cpu, dir, &mut t, &[(vec![1, 11], -1), (vec![3, 31], 1), (vec![4, 40], 1)]).expect("a layer");
    let runs = t.open(dir, 16);
    let parts = Parts::write(dir, 2, |put| [3, 1].into_iter().for_each(put)).expect("a parts block");
    Case { slots: vec![head, parts.id(), runs], params: params(DropP { head: u64::from(head.0), diff: -1 }) }
}

/// `drop_parts` at scale: 150 partitions of two rows over two layers, 100 of them dropped.
fn drop_parts_large_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let mut t = Trace::new(&Shape::run(vec![ColType::I32, ColType::I64], vec![0, 1], Some(0))).expect("a trace").with_roll_up(RollUp::Never);
    push_layer(&cpu, dir, &mut t, &(0..150).flat_map(|d| [(vec![d, 10 * d], 1), (vec![d, 10 * d + 1], 1)]).collect::<Vec<_>>()).expect("a layer");
    let head = push_layer(&cpu, dir, &mut t, &(0..150).step_by(4).flat_map(|d| [(vec![d, 10 * d], -1), (vec![d, 10 * d + 5], 1)]).collect::<Vec<_>>()).expect("a layer");
    let runs = t.open(dir, 400);
    let parts = Parts::write(dir, 100, |put| (0..150).filter(|d| d % 3 != 1).take(100).for_each(put)).expect("a parts block");
    Case { slots: vec![head, parts.id(), runs], params: params(DropP { head: u64::from(head.0), diff: -1 }) }
}

/// A delta on a trace (AD-004): `rows` in a runs block that refers to `below` and is frozen.
fn given_delta(cpu: &Runner, dir: &mut Directory, shape: &ShapeW, below: crate::dir::BlockId, rows: &[(Vec<i64>, i32)]) -> crate::dir::BlockId {
    let d = given_runs(dir, shape, rows);
    cpu.refer(dir, d, &[(below, BODY_AT)]).expect("a reference to the member below");
    dir.freeze(d).expect("a delta written");
    d
}

/// `drop_parts_case`'s two layers, then two deltas on them (AD-004): the first kills a layer's row (1, 10), adds rows,
/// and holds two values whose pairs cancel (one held below: no kill); the second kills the first's row (3, 32) and
/// adds (1, 10) back. Partitions 3 and 1 dropped: four rows.
fn drop_parts_deltas_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let mut t = Trace::new(&Shape::run(vec![ColType::I32, ColType::I64], vec![0, 1], Some(0))).expect("a trace").with_roll_up(RollUp::Never);
    push_layer(&cpu, dir, &mut t, &[(vec![1, 10], 1), (vec![1, 11], 1), (vec![2, 20], 1), (vec![3, 30], 1)]).expect("a layer");
    let l = push_layer(&cpu, dir, &mut t, &[(vec![1, 11], -1), (vec![3, 31], 1), (vec![4, 40], 1)]).expect("a layer");
    let shape = *t.shape();
    let d1 = given_delta(&cpu, dir, &shape, l, &[(vec![1, 10], -1), (vec![3, 32], 1), (vec![2, 21], 1), (vec![5, 50], 1), (vec![3, 30], -1), (vec![5, 50], -1), (vec![3, 30], 1)]);
    let head = given_delta(&cpu, dir, &shape, d1, &[(vec![3, 32], -1), (vec![1, 12], 1), (vec![1, 10], 1)]);
    let runs = t.open(dir, 16);
    let parts = Parts::write(dir, 2, |put| [3, 1].into_iter().for_each(put)).expect("a parts block");
    Case { slots: vec![head, parts.id(), runs], params: params(DropP { head: u64::from(head.0), diff: -1 }) }
}

/// A trace of `(doc, value)` rows partitioned by doc and one of wants `(port, doc)`, three layers each: their heads.
fn semi_traces(cpu: &Runner, dir: &mut Directory) -> (Trace, Vec<crate::dir::BlockId>, Vec<crate::dir::BlockId>) {
    semi_traces_of(cpu, dir, 3)
}

/// `semi_traces`, its states from `layers` on deltas (AD-004).
fn semi_traces_of(cpu: &Runner, dir: &mut Directory, layers: usize) -> (Trace, Vec<crate::dir::BlockId>, Vec<crate::dir::BlockId>) {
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
    let (mut ah, mut bh): (Vec<crate::dir::BlockId>, Vec<crate::dir::BlockId>) = (vec![], vec![]);
    for (k, (x, y)) in al.iter().zip(&bl).enumerate() {
        if k < layers {
            ah.push(push_layer(cpu, dir, &mut a, x).expect("a layer"));
            bh.push(push_layer(cpu, dir, &mut b, y).expect("a layer"));
        } else {
            let (sa, sb) = (*a.shape(), *b.shape());
            ah.push(given_delta(cpu, dir, &sa, *ah.last().expect("a layer below"), x));
            bh.push(given_delta(cpu, dir, &sb, *bh.last().expect("a layer below"), y));
        }
    }
    (a, ah, bh)
}

/// `semi_change_case` over deltas (AD-004): `A`'s and `B`'s last two states deltas on their first layer, so each
/// change's candidates are delta pairs, and the rows the deltas kill found by a probe of the state below.
fn semi_change_deltas_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let (a, ah, bh) = semi_traces_of(&cpu, dir, 1);
    let asks = Trace::new(&crate::contract::asks_shape()).expect("a trace");
    let (rows, parts, keys) = (a.open(dir, 64), Parts::open(dir, 16).expect("a parts block"), asks.open(dir, 16));
    Case { slots: vec![ah[2], bh[2], rows, parts, keys], params: semi_p(&ah, Some(&bh)) }
}

/// `change_rows_case` over deltas (AD-004).
fn change_rows_deltas_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let (a, ah, _) = semi_traces_of(&cpu, dir, 1);
    let (rows, parts) = (a.open(dir, 64), Parts::open(dir, 16).expect("a parts block"));
    Case { slots: vec![ah[2], rows, parts], params: semi_p(&ah, None) }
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
    let given = given_runs(dir, t.shape(), &rows);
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

/// `semi_change`'s params: `A` and `B` each from their first layer's state to their last's.
fn semi_p(ah: &[crate::dir::BlockId], bh: Option<&[crate::dir::BlockId]>) -> Vec<u8> {
    semi_p_of(ah, bh, 2, 0)
}

/// `semi_p` of an `A` of `a_arity` columns, keyed by its column `a_col`.
fn semi_p_of(ah: &[crate::dir::BlockId], bh: Option<&[crate::dir::BlockId]>, a_arity: u32, a_col: u32) -> Vec<u8> {
    let h = |b: crate::dir::BlockId| u64::from(b.0);
    let none = rerail_delta_twins::semi::NONE;
    params(SemiP {
        a_before: h(ah[0]),
        a_after: h(ah[2]),
        b_before: bh.map_or(none, |b| h(b[0])),
        b_after: bh.map_or(none, |b| h(b[2])),
        a_arity,
        b_arity: bh.map_or(0, |_| 2),
        a_col,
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

/// `A ⋉ B` where `B`'s probe column is served by an order alone (AD-005): `B` partitioned by its first column, an
/// `Order` on its second (its runs crossing fences) and a Bloom filter on it, probed by `A`'s first, some of `A`'s keys
/// in no layer of `B` (each filter rules them out); each over three layers.
fn semi_change_orders_case(dir: &mut Directory) -> Case {
    use rerail_blocks::layer::IndexSpec;
    let cpu = Runner::new().expect("the CPU's runner");
    let mut a = Trace::new(&Shape::run(vec![ColType::I32, ColType::I64], vec![0, 1], Some(0))).expect("a trace").with_roll_up(RollUp::Never);
    let mut bs = Shape::run(vec![ColType::I32, ColType::I32], vec![0, 1], Some(0));
    bs.indexes = vec![IndexSpec::Order { key: vec![1], fences: true, prints: true }, IndexSpec::Bloom(vec![1])];
    let mut b = Trace::new(&bs).expect("a trace").with_roll_up(RollUp::Never);
    let al: [Vec<(Vec<i64>, i32)>; 3] = [
        (0..120).map(|d| (vec![d, d * 10], 1)).collect(),
        (0..20).map(|d| (vec![d * 5, d * 50], -1)).chain((120..150).map(|d| (vec![d, d * 10], 1))).collect(),
        (121..126).map(|d| (vec![d, d * 10], -1)).chain((31..35).map(|d| (vec![d, d * 10 + 1], 1))).chain((300..330).map(|d| (vec![d, d], 1))).collect(),
    ];
    // B's keys: each of 0..150 held by three partitions (450 rows, a key's three ids next to each other in the order),
    // then some taken from one partition and others added.
    let bl: [Vec<(Vec<i64>, i32)>; 3] = [
        (0..450).map(|i| (vec![i / 150, i % 150], 1)).collect(),
        (0..40).map(|k| (vec![0, k], -1)).chain((150..200).map(|k| (vec![k % 3, k], 1))).collect(),
        (60..90).map(|k| (vec![1, k], -1)).chain((200..210).map(|k| (vec![1, k], 1))).collect(),
    ];
    let (mut ah, mut bh) = (vec![], vec![]);
    for (x, y) in al.iter().zip(&bl) {
        ah.push(push_layer(&cpu, dir, &mut a, x).expect("a layer"));
        bh.push(push_layer(&cpu, dir, &mut b, y).expect("a layer"));
    }
    let asks = Trace::new(&crate::contract::asks_shape()).expect("a trace");
    let (rows, parts, keys) = (a.open(dir, 512), Parts::open(dir, 256).expect("a parts block"), asks.open(dir, 256));
    Case { slots: vec![ah[2], bh[2], rows, parts, keys], params: semi_p(&ah, Some(&bh)) }
}

/// `A ⋉ B` over encoded layers (AD-005 step 4), each over three layers: `A`'s rows, written out whole, read from its
/// encoded form, its columns shaped for the forms a packed column takes: node ids (`doc << 32 | slot << 18 | index`,
/// documents out of order: split, their high parts runs in the order), the key, a few values spread wide (a
/// dictionary's), and ids next to the first column's (relative to it), unpartitioned (a partition holds 32 bits); `B` probed by its second column through a
/// permutation index (Packed, Dict) or its rows (Ranged), some of `A`'s keys in no layer of `B`.
fn semi_change_encoded(dir: &mut Directory, encoding: rerail_blocks::layer::Encoding) -> Case {
    use rerail_blocks::layer::{Encoding, IndexSpec};
    let cpu = Runner::new().expect("the CPU's runner");
    let id = |d: i64| (d * 7 % 2) << 32 | (d % 7) << 18 | (d * 13 % 101);
    let row = |d: i64, v: i64| vec![v, d, (d % 4) * 1_000_000_007_000, v + d % 3];
    let mut as_ = Shape::run(vec![ColType::I64, ColType::I32, ColType::I64, ColType::I64], vec![0, 1, 2, 3], None);
    as_.encoding = encoding;
    let mut a = Trace::new(&as_).expect("a trace").with_roll_up(RollUp::Never);
    let mut bs = Shape::run(vec![ColType::I32, ColType::I32], vec![0, 1], Some(0));
    bs.encoding = encoding;
    if encoding != Encoding::Ranged {
        bs.indexes = vec![IndexSpec::Perm(vec![1])];
    }
    let mut b = Trace::new(&bs).expect("a trace").with_roll_up(RollUp::Never);
    let al: [Vec<(Vec<i64>, i32)>; 3] = [
        (0..300).map(|d| (row(d, id(d)), 1)).collect(),
        (0..20).map(|d| (row(d * 5, id(d * 5)), -1)).chain((300..330).map(|d| (row(d, id(d)), 1))).collect(),
        (121..126).map(|d| (row(d, id(d)), -1)).chain((31..35).map(|d| (row(d, id(d) + 1), 1))).chain((400..700).map(|d| (row(d, id(d)), 1))).collect(),
    ];
    let bl: [Vec<(Vec<i64>, i32)>; 3] = [
        (0..450).map(|i| (vec![i / 150, i % 150], 1)).collect(),
        (0..40).map(|k| (vec![0, k], -1)).chain((150..200).map(|k| (vec![k % 3, k], 1))).collect(),
        (60..90).map(|k| (vec![1, k], -1)).chain((200..210).map(|k| (vec![1, k], 1))).collect(),
    ];
    let (mut ah, mut bh) = (vec![], vec![]);
    for (x, y) in al.iter().zip(&bl) {
        ah.push(push_layer(&cpu, dir, &mut a, x).expect("a layer"));
        bh.push(push_layer(&cpu, dir, &mut b, y).expect("a layer"));
    }
    let asks = Trace::new(&crate::contract::asks_shape()).expect("a trace");
    let (rows, parts, keys) = (a.open(dir, 512), Parts::open(dir, 256).expect("a parts block"), asks.open(dir, 256));
    Case { slots: vec![ah[2], bh[2], rows, parts, keys], params: semi_p_of(&ah, Some(&bh), 4, 1) }
}

fn semi_change_packed_case(dir: &mut Directory) -> Case {
    semi_change_encoded(dir, rerail_blocks::layer::Encoding::Packed)
}

fn semi_change_ranged_case(dir: &mut Directory) -> Case {
    semi_change_encoded(dir, rerail_blocks::layer::Encoding::Ranged)
}

fn semi_change_dict_case(dir: &mut Directory) -> Case {
    semi_change_encoded(dir, rerail_blocks::layer::Encoding::Dict)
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
    let given = given_runs(dir, t.shape(), &[(vec![1, 10, 100], 1), (vec![2, 21, 200], 1), (vec![3, 30, 300], 1)]);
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
    let rows = given_runs(dir, doc_trace().shape(), &sel);
    // Its words are `docs_of`'s (AD-003 A4).
    let docs = dir.make(kind::CONTROL, k0_twin::docs_bytes(200));
    let c = DOC_ROW;
    let p = DocsOfP { blobs: u64::from(blobs.0), module: c.module as u32, source: c.source as u32, tape: c.tape as u32, syms: c.syms as u32 };
    Case { slots: vec![rows, blobs, docs], params: params(p) }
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
/// 2, and where their blobs lie.
fn docs_of_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let blobs = blob_rows(&cpu, dir);
    let rows = given_runs(dir, doc_trace().shape(), &[(doc_row(1), 1), (doc_row(2), 1), (doc_row(3), 1), (doc_row(4), -1)]);
    // Its words are `docs_of`'s (AD-003 A4).
    let docs = dir.make(kind::CONTROL, k0_twin::docs_bytes(4));
    let c = DOC_ROW;
    let p = DocsOfP { blobs: u64::from(blobs.0), module: c.module as u32, source: c.source as u32, tape: c.tape as u32, syms: c.syms as u32 };
    Case { slots: vec![rows, blobs, docs], params: params(p) }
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

/// Documents of `srcs`, parsed and interned, document `k` of module `module(k)`: a docs block over them, bound.
fn k0_docs(cpu: &Runner, dir: &mut Directory, atoms: crate::sym::Atoms, srcs: &[&str], module: impl Fn(usize) -> i64) -> crate::k0::DocsIn {
    let mut blobs = crate::files::BlobRows::new();
    let mut docs = Vec::new();
    for (k, src) in srcs.iter().enumerate() {
        let ids = crate::files::doc_of(cpu, dir, &mut blobs, src).expect("a document");
        let place = |dir: &Directory, blobs: &crate::files::BlobRows, id| blobs.place_now(dir, id).unwrap().expect("a blob housed");
        let (s, t) = (place(dir, &blobs, &ids.source), place(dir, &blobs, &ids.tape));
        let path = format!("m{k}.rerail");
        let syms = crate::intern::intern(cpu, dir, &mut blobs, atoms, s, t, &path, &path[..2]).expect("interned");
        docs.push(crate::k0::K0Doc { module: module(k), src: s, tape: t, syms: place(dir, &blobs, &syms).block });
    }
    crate::k0::DocsIn::of(cpu, dir, &docs).expect("the docs")
}

/// Documents `srcs` read, interned and listed for `k0_pass` (module `k + 1` each), its launch over them with control
/// at room for two statements (`count` grows it) and a cache holding document 2's sizes and a gone document's.
fn k0_launch(dir: &mut Directory, srcs: &[&str]) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let atoms = crate::sym::Atoms::new(dir);
    let d = k0_docs(&cpu, dir, atoms, srcs, |k| k as i64 + 1);
    let control = dir.make_capped(kind::CONTROL, k0_twin::control_bytes(2), 0, 1 << 20);
    {
        let b = dir.block(control).expect("just made");
        k0_twin::init_control(pin_block(&b, "control", true).expect("a write pin").bytes_mut().expect("a write pin"));
    }
    let cache = OpCache::new(dir);
    {
        let b = dir.block(cache.0).expect("just made");
        let mut w = pin_block(&b, "the cache", true).expect("a write pin");
        let bytes = w.bytes_mut().expect("a write pin");
        for w in [cache_twin::USED_AT, cache_twin::INDEX_AT, cache_twin::FILLED_AT, cache_twin::FREE_AT] {
            set_word::<u64>(bytes, w, 0);
        }
        for d in [2u32, 9] {
            cache_twin::append_sizes(bytes, d, &[1; k0_twin::R]);
        }
    }
    let gone = Parts::write(dir, 1, |put| put(9)).expect("the gone");
    let mut slots = vec![control; k0_twin::LANG + 1];
    (slots[k0_twin::DOCS], slots[k0_twin::ATOMS], slots[k0_twin::GONE]) = (d.first, atoms.0, gone.id());
    for k in 0..k0_twin::R {
        slots[k0_twin::RUNS + k] = Trace::new(&crate::kform::shape(k)).expect("a trace").open(dir, 64);
    }
    (slots[k0_twin::CACHE], slots[k0_twin::LANG]) = (cache.0, crate::intern::language(&Runner::new().expect("the CPU's runner"), dir).expect("the language"));
    Case { slots, params: params(rerail_delta_twins::k0::K0P { docs: u64::from(d.first.0), diff: -1 }) }
}

/// Three documents of every K0 form: rules and facts, atoms, negations, comparisons, and
/// terms of each kind (strings with escapes, numbers to an i64's end, wildcards), a comment among them; join shape
/// hints, one after another (each its rule's above).
fn k0_pass_case(dir: &mut Directory) -> Case {
    k0_launch(dir, &[
        "e(1, 2).\np(x) :- e(x, _), !q(x).\n",
        "// a comment\nq(y, \"t\\u{e9}\") :- e(y, 0), y != 9223372036854775807, r(\"a\\\"b\").\nr(\"s\").\n",
        "g(z) :- e(z, _).\n.shape e bound z\nf(a, b) :- e(a, b), a != b.\n.shape e after g\n.shape e bound a, b\n",
    ])
}

/// Four documents, two of them appended to the cache past a let-go entry: each entry at the length the cache's walk
/// steps by (its sizes rounded to 8 bytes).
fn k0_four_case(dir: &mut Directory) -> Case {
    k0_launch(dir, &["e(1, 2).\n", "p(x) :- e(x, _).\n", "q(x) :- e(x, _).\n", "r(x) :- e(x, _).\n"])
}

/// Functions' calls (`v = @f(…)`, `w = x * 2`), read as `fn` steps beside a comparison, and one with no argument.
fn k0_fn_case(dir: &mut Directory) -> Case {
    k0_launch(dir, &["e(1, 2).\n", "h(v, w) :- e(x, y), v = @add(x, \"k\"), w = x * 2, v < w.\nk(t) :- e(t, _), t = @now().\n"])
}

/// A join shape hint that is neither `B after A` nor `B bound x, …`, in a run of documents that are K0: refused, named.
fn k0_shape_refused_case(dir: &mut Directory) -> Case {
    k0_launch(dir, &["e(1, 2).\n", "p(x) :- e(x, _).\n.shape e near x\n", "q(y) :- e(y, _).\n.shape e bound y\n"])
}

/// A run with a document past K0 between two that are: refused, the first refusal by document and node order named.
fn k0_refused_case(dir: &mut Directory) -> Case {
    k0_launch(dir, &["e(1, 2).\n", "p(x) :- e(x, _).\nn(c) :- c = count : { e(x, _), 0 = count : { e(_, x) } }.\n", "q(1).\n"])
}

/// Aggregates (§11): on either side of `=`, an implied `count`, a value, and a body of each literal's kind keyed under
/// its step, beside a comparison and a call.
fn k0_agg_case(dir: &mut Directory) -> Case {
    k0_launch(dir, &[
        "e(1, 2).\n",
        "n(x, c) :- e(x, _), c = count : { f(x, y), y > 2, !g(y) }.\nm(x) :- e(x, _), min y : { f(x, y), z = y + 1, w = @add(z, 1) } = 3, x < 4.\n",
        "k(x, s) :- e(x, _), s = sum y : { f(x, y) }.\n",
    ])
}

/// An aggregate compared by `>`: refused, named (the twin's reason 20), after a document of aggregates K0 reads.
fn k0_agg_refused_case(dir: &mut Directory) -> Case {
    k0_launch(dir, &["n(x, c) :- e(x, _), c = count : { f(x, _) }.\n", "p(x) :- e(x, _), count : { f(x, _) } > 1.\n"])
}

/// Documents of many statements (more than a round of the scan's group in one): every K0 form, repeated.
fn k0_large_case(dir: &mut Directory) -> Case {
    let doc = |n: usize, k: usize| {
        (0..n)
            .map(|i| {
                let hints = if i % 10 == 0 { format!(".shape e{} bound x\n.shape r after e{}\n", i % 4, i % 4) } else { String::new() };
                format!("p{}(x, y) :- e{}(x, _), !q(x), y != {i}, r(\"s{k}\").\n{hints}", i % 9, i % 4)
            })
            .collect::<String>()
    };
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

/// The K-form of the documents `docs` (each `(path, source)` a module, numbered from 1): each interned into one atoms
/// block and read by L1, its rows pushed as the K-form relations' traces; with each document as `k0_pass` reads it.
struct Kform {
    heads: [Option<crate::dir::BlockId>; crate::kform::RELATIONS.len()],
    atoms: crate::dir::BlockId,
    lang: crate::dir::BlockId,
    docs: Vec<crate::k0::K0Doc>,
}

fn kform_of(dir: &mut Directory, docs: &[(&str, &str)]) -> Kform {
    let cpu = Runner::new().expect("the CPU's runner");
    let mut blobs = crate::files::BlobRows::new();
    let atoms = crate::sym::Atoms::new(dir);
    let mut rows: [Vec<Vec<i64>>; crate::kform::RELATIONS.len()] = Default::default();
    let mut read = Vec::new();
    for (k, &(path, src)) in docs.iter().enumerate() {
        let ids = crate::files::doc_of(&cpu, dir, &mut blobs, src).expect("a document");
        let (s, t) = (blobs.place_now(dir, &ids.source).unwrap().expect("housed"), blobs.place_now(dir, &ids.tape).unwrap().expect("housed"));
        let module = path.strip_suffix(".rerail").unwrap_or(path);
        let syms = crate::intern::intern(&cpu, dir, &mut blobs, atoms, s, t, path, module).expect("interned");
        blobs.commit(&cpu, dir).expect("the symbols' blob committed");
        let d = k as i64 + 1;
        let y = blobs.place_now(dir, &syms).unwrap().expect("housed");
        read.push(crate::k0::K0Doc { module: d, src: s, tape: t, syms: y.block });
        let mut tape = Trace::new(&crate::l1::tape_shape()).expect("the tape's trace").with_roll_up(RollUp::Never);
        let head = push_layer(&cpu, dir, &mut tape, &[(crate::l1::tape_row(d, d, 0, &ids, &syms), 1)]).expect("the tape's row");
        let g = crate::contract::Global { block: atoms.0, count: u64::from(atoms.count(dir)) };
        let mut cx = crate::contract::Cx { ops: &cpu, dir, blobs: &blobs };
        for (r, got) in crate::contract::apply(&crate::l1::L1, &mut cx, &[(&tape, Some(head))], &[g]).expect("L1's K-form").into_iter().enumerate() {
            rows[r].extend(got);
        }
    }
    let mut heads = [None; crate::kform::RELATIONS.len()];
    for (k, rs) in rows.iter().enumerate().filter(|(_, rs)| !rs.is_empty()) {
        let mut t = Trace::new(&crate::kform::shape(k)).expect("a K-form trace");
        let pairs: Vec<(&[i64], i32)> = rs.iter().map(|r| (&r[..], 1)).collect();
        heads[k] = Some(push_layer(&cpu, dir, &mut t, &pairs).expect("a K-form layer"));
    }
    let lang = crate::intern::language(&cpu, dir).expect("the language's table");
    Kform { heads, atoms: atoms.0, lang, docs: read }
}

/// `chains`' launch over the K-form of the documents `docs`.
fn chains_launch(dir: &mut Directory, docs: &[(&str, &str)]) -> Case {
    let k = kform_of(dir, docs);
    let ch = dir.make_capped(kind::CONTROL, crate::chains::first_room(), 0, crate::chains::CHAINS_RESERVE);
    let (slots, p, _) = crate::chains::launch_of(dir, &k.heads, k.atoms, k.lang, ch);
    Case { slots, params: p.to_vec() }
}

/// l0: every rule single-file, one chain each.
fn chains_l0_case(dir: &mut Directory) -> Case {
    chains_launch(dir, &[("bootstrap-l0.rerail", crate::L0)])
}

/// Aggregates (R14, S3), each rule's parts lowered into chains of their own: `count`, `sum` and `min` over a body that
/// binds its shared variable, and a `count` whose body tests one its context binds; single-file rules' (a document's
/// clauses' children counted, a child's rank among its siblings); and a rule refused for each of R14's reasons (an
/// operator no aggregate has, a shared variable no context binds, a body over its own head).
fn chains_aggs_case(dir: &mut Directory) -> Case {
    chains_launch(dir, &[
        ("a.rerail", "c(x, n) :- p(x), n = count : { q(x, y) }.\ns(x, t) :- p(x), t = sum y : { q(x, y) }.\nm(x, v) :- p(x), v = min y : { q(x, y) }.\nr(g, j, n) :- k(g, j), n = count : { k(g, i), i < j }.\n"),
        ("b.rerail", "f(x, n) :- p(x), n = product y : { q(x, y) }.\nu(z, n) :- n = count : { q(x, _), x < z }.\nw(x, n) :- p(x), n = count : { w(x, _) }.\na(d, n, c) :- kind(d, n, \"clause\"), c = count : { child(d, n, _, k) }.\nr(d, n, c) :- child(d, p, i, n), c = count : { child(d, p, j, _), j < i }.\n"),
    ])
}

/// Ranks (R14, S5): a body with a `_` (its rank chain's `K` a column of the `_`'s), each order's comparison either way,
/// a rank whose `X'` is not empty (`h`, bound by the context beside `j`), and a single-file rank; a `count` that is no
/// rank (its comparison's other side a constant) beside them.
fn chains_ranks_case(dir: &mut Directory) -> Case {
    chains_launch(dir, &[
        ("a.rerail", "r(g, j, n) :- k(g, j), n = count : { e(g, i, _), i < j }.\ns(g, j, n) :- k(g, j), n = count : { e(g, i, _), j >= i }.\nt(g, h, j, n) :- k(g, j), q(g, h), n = count : { e(g, i, h), j > i }.\nu(g, j, n) :- k(g, j), n = count : { e(g, i, _), i <= 3 }.\n"),
        ("b.rerail", "v(d, n, c) :- child(d, p, i, n), c = count : { child(d, p, _, y), i <= y }.\n"),
    ])
}

/// Rules refused for each reason a walk finds, between rules that lower (`y`'s aggregate among them, R14), single-file and
/// across files.
fn chains_refused_case(dir: &mut Directory) -> Case {
    chains_launch(dir, &[
        ("a.rerail", "p(d, x) :- kind(d, x, \"atom\"), field(d, x, \"head\", h).\nr(x) :- q(x), !s(x, y).\nt(x) :- q(x), x < y.\n"),
        ("b.rerail", "u(x, y) :- q(x).\nv(n) :- doc(d, _, _), kind(d, n, \"clause\"), q(n).\nw(x) :- q(x), s(x, y), x != y, !t(y).\nz(v) :- q(x), v = x + 1.\ny(c) :- q(x), c = count : { s(x, _) }.\n"),
    ])
}

/// Functions' calls (R13): a map forwards, a test of a bound or constant result, two inverse readings (`+` and
/// `@str_concat`), `@like`'s swapped arguments, a single-file call on a view's text, and the refusals of an unknown
/// function and of a call bound too late.
fn chains_calls_case(dir: &mut Directory) -> Case {
    chains_launch(dir, &[
        ("a.rerail", "h(x, v) :- e(x), v = x + 1.
t(x) :- e(x), 3 = x * 2.
i(y) :- e(x), x = y + 1, f(y).
s(a) :- g(t, b), t = @str_concat(a, b).
l(x) :- g(x, p), _ = @like(p, x).
"),
        ("b.rerail", "n(d, x, w) :- kind(d, x, \"atom\"), text(d, x, t), w = @strlen(t).
u(v) :- e(x), v = @nothing(x).
b(v) :- v = x + 1, e(x).
"),
    ])
}

/// Recursive parts: a linear closure (`s`), and a mutual recursion (`q` and `r`) whose terms over each other are its
/// round chains, listed first among the terms.
fn chains_recursive_case(dir: &mut Directory) -> Case {
    chains_launch(dir, &[(
        "a.rerail",
        "q(x, y) :- e(x, y).\nr(x, z) :- q(x, y), f(y, z).\nq(x, z) :- r(x, y), e(y, z).\ns(x, z) :- s(x, y), e(y, z).\ns(x, y) :- f(x, y).\nt(x) :- s(x, _), q(x, _).\n",
    )])
}

/// Recursion through negation (R11): `q`'s recursive rule negates `q`, and `r` negates `s`, whose rule reads `r`;
/// both refused by name. `q`'s base rule negates `p`, a stratum below it: not refused.
fn chains_negrec_case(dir: &mut Directory) -> Case {
    chains_launch(dir, &[(
        "a.rerail",
        "p(x) :- g(x).\nq(x, y) :- e(x, y), !p(y).\nq(x, z) :- q(x, y), e(y, z), !q(z, x).\nr(x, y) :- e(x, y), !s(x, y).\ns(x, y) :- r(x, y), f(x, y).\n",
    )])
}

/// Reads a data-layer datalog candidate from the staged `publish/` overlay when present, else the pulled pack test data.
/// When the disabled data-layer pack test data (`packs/data-layer/DISABLED.md`) is absent, falls back to a built-in
/// multi-rule K0 corpus of comparable shape (>32 rules across the two files, mixing cross-file node views and chains).
pub(crate) fn data_layer_datalog(name: &str) -> String {
    let base = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR")).join("../../../packs/data-layer/upstream/lint");
    let rel = format!("authored/packs/data-layer/candidates/datalog/{name}.rerail");
    let staged = base.join("publish").join(&rel);
    let path = if staged.is_file() { staged } else { base.join(&rel) };
    if let Ok(text) = std::fs::read_to_string(&path) {
        return text.lines().filter(|l| !l.trim_start().starts_with(['.', '#'])).map(|l| format!("{l}\n")).collect();
    }
    use std::fmt::Write as _;
    match name {
        "data-layer-classvar-check" => {
            let mut s = String::new();
            for i in 0..12 {
                let _ = writeln!(s, "cv_cross_{i}(d, n) :- node(d, n, \"identifier\", _, _), cv_ref_{i}(n, x), cv_ok(x).");
            }
            for i in 0..8 {
                let _ = writeln!(s, "cv_chain_{i}(x, z) :- cv_a_{i}(x, y), cv_b_{i}(y, z), !cv_skip(x).");
            }
            s
        }
        "data-layer-forwardref" => {
            let mut s = String::new();
            for i in 0..12 {
                let _ = writeln!(s, "fr_cross_{i}(d, n) :- node(d, n, \"type\", _, _), fr_ref_{i}(n, x), fr_ok(x).");
            }
            for i in 0..8 {
                let _ = writeln!(s, "fr_chain_{i}(x, z) :- fr_a_{i}(x, y), fr_b_{i}(y, z), !fr_skip(x).");
            }
            s
        }
        _ => panic!("{}: data-layer pack test data is absent (packs/data-layer/DISABLED.md)", path.display()),
    }
}

/// Two of the data layer's lint programs (more rules than a group of lanes): most of their rules refused for stepping
/// on node views across files, the rest lowered into chains of terms.
fn chains_real_case(dir: &mut Directory) -> Case {
    let (a, b) = (data_layer_datalog("data-layer-classvar-check"), data_layer_datalog("data-layer-forwardref"));
    chains_launch(dir, &[("data-layer-classvar-check.rerail", &a), ("data-layer-forwardref.rerail", &b)])
}

/// Range probes (R14), for `chains`' marks: a join a comparison right after it ranges; one whose comparison is the second
/// filter after it (its key `x`, its range its first column); a source of no key a comparison ranges; and a read of a
/// rule's own recursive part a comparison reads, marked own and not ranged.
const RANGES: &str = "q(x, y, z) :- g(x, y), e(x, z), z < y.\n\
r(x, y, z) :- g(x, y), f(z, x, w), w != 3, y >= z.\n\
s(x) :- e(x, y), y > 4.\n\
t(x, y) :- e(x, y).\n\
t(x, z) :- e(x, y), t(y, z), z > x.\n";

/// `chains` over `RANGES`.
fn chains_range_case(dir: &mut Directory) -> Case {
    chains_launch(dir, &[("range.rerail", RANGES)])
}

/// Three rules over the views beside l0's, for the operators l0's rules leave idle: a filter, a negation, two semis.
const PROBE: &str = "k_var(d, n, t) :- kind(d, n, \"variable\"), text(d, n, t), t != 0.\n\
k_wild(d, n) :- kind(d, n, \"wildcard\"), !kind(d, n, \"string\").\n\
k_num(d, p, i) :- child(d, p, i, n), kind(d, n, \"variable\"), kind(d, p, \"atom\").\n";

/// Single-file rules with calls (R13): a number bound, a text made, a number tested and a text tested.
const CALLS_PROBE: &str = "k_num(d, n, l) :- kind(d, n, \"variable\"), text(d, n, t), l = @strlen(t).\n\
k_str(d, n, u) :- kind(d, n, \"variable\"), text(d, n, t), u = @sql_upper(t).\n\
k_var(d, n, t) :- kind(d, n, \"identifier\"), text(d, n, t), 3 = @strlen(t).\n\
k_wild(d, n) :- kind(d, n, \"variable\"), text(d, n, t), \"X\" = @sql_upper(t).\n";

/// A launch of the single-file wave's operation `sig` where it has work: P2 (the chains l0's K-form lowers into) and
/// `PROBE`'s rules run over the documents `docs`, its launches before it run on the CPU; the first of `sig`'s launches
/// whose input frame holds a tuple of its (the seed's: the first launch).
fn wave_launch(dir: &mut Directory, sig: &'static Signature, docs: &[(&str, &str)]) -> Case {
    wave_launch_of(dir, sig, docs, PROBE)
}

/// `wave_launch` with the probe rules `probe` beside l0's.
fn wave_launch_of(dir: &mut Directory, sig: &'static Signature, docs: &[(&str, &str)], probe: &str) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let p2 = kform_of(dir, &[("bootstrap-l0.rerail", crate::L0), ("probe.rerail", probe)]);
    let ch = crate::chains::chains(&cpu, dir, &p2.heads, p2.atoms).expect("P2's chains");
    let read = kform_of(dir, docs);
    let d = crate::k0::DocsIn::of(&cpu, dir, &read.docs).expect("the docs block");
    let s = crate::wave::Scratch::new(dir);
    let runs: Vec<crate::dir::BlockId> = (0..8).map(|k| Trace::new(&crate::kform::shape(k)).expect("a K-form trace").open(dir, 4096)).collect();
    let shapes: Vec<_> = (0..8).map(|k| crate::kform::shape(k).encode().expect("a K-form shape")).collect();
    let rels = crate::wave::rels_block(dir, &[], &shapes, crate::wave::Select::ALL).expect("the relations block");
    let program = crate::wave::program(ch.answer.longest, 1, None, crate::wave::Pass::Single, ch.answer.maps != 0, ch.answer.derives != 0).expect("the wave's program");
    let named = s.named(&ch, d.first, read.lang, rels, &runs);
    let named: Vec<(&str, crate::dir::BlockId)> = named.iter().map(|(n, b)| (n.as_str(), *b)).collect();
    let mut stop = work_due(sig, ch.block);
    match crate::program::run_until(&cpu, dir, &program, &named, &[], &mut stop) {
        Ok(Some((_, slots, params))) => Case { slots, params },
        Ok(None) => panic!("{}: no launch of the wave has work for it", sig.name),
        Err(e) => panic!("{}: the wave before its case: {e}", sig.name),
    }
}

/// Whether a single-file wave's launch of `sig` has work, the chain block `chains` its (`run_until`'s stop): a frame
/// operator's input frame holds a tuple whose step at its position is the operator's (the head's, a chain's end); the
/// seed's first launch; `intern_made`'s with a text due.
fn work_due(sig: &'static Signature, chains: crate::dir::BlockId) -> impl FnMut(&Directory, &'static Signature, &[crate::dir::BlockId], &[u8]) -> bool {
    use rerail_delta_twins::wave as wt;
    let kernel = [(&crate::wave::SOURCE, wt::K_SOURCE), (&crate::wave::JOIN, wt::K_JOIN), (&crate::wave::SEMI, wt::K_SEMI), (&crate::wave::FILTER, wt::K_FILTER), (&crate::wave::MAP, wt::K_MAP), (&crate::wave::HEAD, wt::K_HEAD)].into_iter().find(|(x, _)| core::ptr::eq(*x, sig)).map(|(_, k)| k);
    move |dir: &Directory, l: &'static Signature, slots: &[crate::dir::BlockId], params: &[u8]| -> bool {
        if !core::ptr::eq(l, sig) {
            return false;
        }
        if core::ptr::eq(sig, &crate::intern::INTERN_MADE) {
            return made_due(dir, slots);
        }
        let Some(k) = kernel else { return true };
        let p = <wt::WaveP as rerail_delta_twins::Params>::read(params).p;
        let r = dir.read("a frame", &[chains, slots[1]]).expect("the frame");
        let (chb, fin) = (r.block(0), r.block(1));
        (0..wt::frame_len(fin)).any(|i| wt::step_of(chb, wt::tuple(fin, i)[wt::T_CHAIN], p).is_some_and(|st| if k == wt::K_HEAD { wt::is_end(&st) } else { wt::owner(&st) == k }))
    }
}

/// Single-file rules' aggregates (R14, S4d), K-form relations their heads (the document their first column, their
/// partition): over each clause's children (`child(d, p, n, x)`: the child's node `n`, its place `x`), a `count`, a
/// `sum` of places, a `min` and a `max` of nodes; and each child's rank among its clause's (a context) beside a `count`
/// whose groups are mostly empty (a node past 10: the empty cell's 0), two aggregates of one rule (the rank in its rank
/// form, S5); and each clause's children (`k_arg`), the plain rows a test aggregates to check them, each with its sum of
/// its clause's places below its own (a context's range, joined: no rank, so the bodies' pass keeps a join).
pub const SINGLE_AGGS: &str = "k_num(d, p, c) :- kind(d, p, \"clause\"), c = count : { child(d, p, n, _) }.\n\
    k_str(d, p, t) :- kind(d, p, \"clause\"), t = sum x : { child(d, p, _, x) }.\n\
    k_var(d, p, m) :- kind(d, p, \"clause\"), m = min n : { child(d, p, n, _) }.\n\
    k_rule(d, p, m) :- kind(d, p, \"clause\"), m = max n : { child(d, p, n, _) }.\n\
    k_step(d, p, n, x, r, e) :- kind(d, p, \"clause\"), child(d, p, n, x), r = count : { child(d, p, _, y), y < x }, e = count : { child(d, p, m, _), m > 10 }.\n\
    k_arg(d, p, n, x, s, 0) :- kind(d, p, \"clause\"), child(d, p, n, x), s = sum y : { child(d, p, _, y), y < x }.\n";

/// A launch of the single-file wave's operation `sig` where it has work in the pass of part `part` (R14, S4d: the
/// aggregates' contexts', their bodies' or the rules' own, `chains::PART_*`): `SINGLE_AGGS`' chains over two documents,
/// the passes before it run on the CPU (their scratch traces kept, read by the case).
fn single_aggs_launch(dir: &mut Directory, sig: &'static Signature, part: u32) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let p = kform_of(dir, &[("aggs.rerail", SINGLE_AGGS)]);
    let ch = crate::chains::chains(&cpu, dir, &p.heads, p.atoms).expect("the rules' chains");
    let read = kform_of(dir, &[("m1.rerail", "a(x) :- b(x), c(x, y), d(y).\ne(x, z) :- f(x), g(z).\n"), ("m2.rerail", "h(x) :- i(x).\n")]);
    let d = crate::k0::DocsIn::of(&cpu, dir, &read.docs).expect("the docs block");
    let runs: [crate::dir::BlockId; crate::kform::RELATIONS.len()] = core::array::from_fn(|k| Trace::new(&crate::kform::shape(k)).expect("a K-form trace").open(dir, 4096));
    let mut stop = work_due(sig, ch.block);
    let mut stopped = None;
    let mut run = |ops: &Runner, dir: &mut Directory, program: &crate::program::Program, named: &[(&str, crate::dir::BlockId)], select: crate::wave::Select| -> Result<bool, String> {
        if select.part != part {
            return crate::program::run(ops, dir, program, named, &[]).map(|_| false);
        }
        let s = crate::program::run_until(ops, dir, program, named, &[], &mut stop)?.unwrap_or_else(|| panic!("{}: no launch of the pass has work for it", sig.name));
        stopped = Some(s);
        Ok(true)
    };
    let ran = crate::wave::single_file_with(&cpu, dir, &ch, d.first, read.lang, &runs, &mut run);
    assert_eq!(ran, Ok(true), "{}: the pass stopped at the case", sig.name);
    let (_, slots, params) = stopped.expect("the case's launch");
    Case { slots, params }
}

macro_rules! single_aggs_cases {
    ($($name:ident, $part:ident, $sig:path;)*) => {$(
        /// The operation's launch with work in a single-file aggregates' pass (R14, S4d).
        fn $name(dir: &mut Directory) -> Case {
            single_aggs_launch(dir, &$sig, rerail_delta_twins::chains::$part)
        }
    )*};
}
single_aggs_cases! {
    wave_seed_saggs, PART_BODY, crate::wave::SEED;
    wave_source_scontexts, PART_CONTEXT, crate::wave::SOURCE;
    wave_head_scontexts, PART_CONTEXT, crate::wave::HEAD;
    wave_source_sbodies, PART_BODY, crate::wave::SOURCE;
    wave_join_sbodies, PART_BODY, crate::wave::JOIN;
    wave_filter_sbodies, PART_BODY, crate::wave::FILTER;
    wave_head_sbodies, PART_BODY, crate::wave::HEAD;
    wave_join_saggs, PART_RULE, crate::wave::JOIN;
    wave_head_saggs, PART_RULE, crate::wave::HEAD;
    wave_seed_sranks, PART_RANK, crate::wave::SEED;
    wave_source_sranks, PART_RANK, crate::wave::SOURCE;
    wave_semi_sranks, PART_RANK, crate::wave::SEMI;
    wave_head_sranks, PART_RANK, crate::wave::HEAD;
}

/// `plan_order`'s launch over a wave's bound relations `x` (their K-form's chains, their relations block, a memo made
/// for them), each line priced; with a test's `seed`, an order drawn for each.
fn plan_launch(dir: &mut Directory, x: Cross, seed: u64) -> Case {
    let rels = crate::wave::rels_block(dir, &x.binds, &x.shapes, crate::wave::Select::ALL).expect("the relations block");
    plan_launch_over(dir, &x, rels, seed, false)
}

/// `plan_order`'s launch over `x`'s chains and memo and the relations block `rels`: every line, or those listed due.
fn plan_launch_over(dir: &mut Directory, x: &Cross, rels: crate::dir::BlockId, seed: u64, listed: bool) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let lang = crate::intern::language(&cpu, dir).expect("the language's table");
    let scratch = crate::chains::scratch_of(dir, &x.chains);
    let (mut slots, _, _) = crate::chains::launch_of(dir, &x.chains.kform, x.chains.atoms, lang, x.chains.block);
    slots.extend([rels, x.chains.memo, scratch]);
    Case { slots, params: crate::chains::plan_params(&x.chains, seed, listed).to_vec() }
}

/// `plan_lines`' launch over `x`'s chains and memo and the relations block `rels` (`init`: the memo's entries made).
fn lines_launch_over(dir: &mut Directory, x: &Cross, rels: crate::dir::BlockId, init: bool) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let lang = crate::intern::language(&cpu, dir).expect("the language's table");
    let (mut slots, _, _) = crate::chains::launch_of(dir, &x.chains.kform, x.chains.atoms, lang, x.chains.block);
    slots.extend([rels, x.chains.memo]);
    Case { slots, params: crate::chains::lines_params(&x.chains, init).to_vec() }
}

/// `x`'s cross-file wave run whole on the CPU, its frame operators counting each line's steps into its memo: the
/// relations block it bound.
fn waved(dir: &mut Directory, x: &Cross) -> crate::dir::BlockId {
    use rerail_delta_twins::wave as wt;
    let cpu = Runner::new().expect("the CPU's runner");
    let lang = crate::intern::language(&cpu, dir).expect("the language's table");
    let rels = crate::wave::rels_block(dir, &x.binds, &x.shapes, x.select).expect("the relations block");
    let docs = crate::k0::empty_docs(dir).expect("an empty docs block");
    let s = crate::wave::Scratch::new(dir);
    let spare: Vec<_> = (x.runs.len()..wt::OUTS).map(|_| dir.make(kind::FACTS, 8)).collect();
    let program = crate::wave::program(x.chains.answer.longest, 1, x.fix, crate::wave::Pass::Delta, x.chains.answer.maps != 0, x.chains.answer.derives != 0).expect("the wave's program");
    let all: Vec<crate::dir::BlockId> = x.runs.iter().chain(&spare).copied().collect();
    let named = s.named(&x.chains, docs, lang, rels, &all);
    let named: Vec<(&str, crate::dir::BlockId)> = named.iter().map(|(n, b)| (n.as_str(), *b)).collect();
    let mut never = |_: &Directory, _: &'static Signature, _: &[crate::dir::BlockId], _: &[u8]| false;
    crate::program::run_until(&cpu, dir, &program, &named, &[], &mut never).expect("the cross-file wave");
    rels
}

/// The memo's entries made (`init`).
fn lines_init_case(dir: &mut Directory) -> Case {
    let x = skewed_rules(dir);
    let rels = crate::wave::rels_block(dir, &x.binds, &x.shapes, crate::wave::Select::ALL).expect("the relations block");
    lines_launch_over(dir, &x, rels, true)
}

/// No line has run: each not yet planned whose change has rows is due (0123 §9).
fn lines_fresh_case(dir: &mut Directory) -> Case {
    let x = two_rules(dir);
    let rels = crate::wave::rels_block(dir, &x.binds, &x.shapes, crate::wave::Select::ALL).expect("the relations block");
    lines_launch_over(dir, &x, rels, false)
}

/// The skewed rule's lines after a wave: each step's counts folded into its observed fan-out, its work and its first
/// step's bindings.
fn lines_ran_case(dir: &mut Directory) -> Case {
    let x = skewed_rules(dir);
    let rels = waved(dir, &x);
    lines_launch_over(dir, &x, rels, false)
}

/// The range rule's lines after a wave: the ranged join's fan-out observed as a range's (`OBS_RANGED`).
fn lines_range_case(dir: &mut Directory) -> Case {
    let x = range_rules(dir);
    let rels = waved(dir, &x);
    lines_launch_over(dir, &x, rels, false)
}

/// A closure's lines after a wave over its rounds, planned in key order first: each judged by its work and growth.
fn lines_closure_case(dir: &mut Directory) -> Case {
    let x = removal_on(dir, &[[0, 1], [1, 2], [2, 3], [4, 3]], &[[0, 2, 2], [1, 3, 2], [0, 3, 3]], 0, 0, 0);
    let cpu = Runner::new().expect("the CPU's runner");
    let rels = crate::wave::rels_block(dir, &x.binds, &x.shapes, crate::wave::Select::ALL).expect("the relations block");
    crate::chains::plan_order(&cpu, dir, &x.chains, rels, 0, false).expect("key order priced");
    let rels = waved(dir, &x);
    lines_launch_over(dir, &x, rels, false)
}

/// `p(x, y, z) :- a(x), b(x, y), c(x, z)` priced over `b` of 4 rows, its lines judged over `b` of 10: `a`'s and `c`'s
/// terms (they join `b`, doubled) due to be priced again, `b`'s (`a` and `c` did not grow) not.
fn lines_doubled_case(dir: &mut Directory) -> Case {
    let x = doubled_rule(dir, 3);
    let rels = crate::wave::rels_block(dir, &x.1.binds, &x.1.shapes, crate::wave::Select::ALL).expect("the relations block");
    lines_launch_over(dir, &x.0, rels, false)
}

/// `p(x, y, z) :- a(x), b(x, y), c(x, z)` over `b` of 4 rows (3, and its edit's), planned; and the same rule over `b`
/// of `per` rows a key of three keys and its edit's row.
fn doubled_rule(dir: &mut Directory, per: i64) -> (Cross, Cross) {
    let a: Vec<Vec<i64>> = (1..=3).map(|x| vec![x]).collect();
    let c: Vec<Vec<i64>> = (1..=3).map(|x| vec![x, 7]).collect();
    let small: Vec<Vec<i64>> = (1..=3).map(|x| vec![x, 0]).collect();
    let grown: Vec<Vec<i64>> = (1..=3).flat_map(|x| (0..per).map(move |y| vec![x, y])).collect();
    let src = "p(x, y, z) :- a(x), b(x, y), c(x, z).\n";
    let ins = |b: &Vec<Vec<i64>>| vec![("a", a.clone(), vec![(vec![4], 1)]), ("b", b.clone(), vec![(vec![4, 0], 1)]), ("c", c.clone(), vec![(vec![4, 7], 1)])];
    let x = rule_over(dir, src, &ins(&small), 3);
    let cpu = Runner::new().expect("the CPU's runner");
    let rels = crate::wave::rels_block(dir, &x.binds, &x.shapes, crate::wave::Select::ALL).expect("the relations block");
    crate::chains::plan_order(&cpu, dir, &x.chains, rels, 0, false).expect("planned");
    let g = rule_over(dir, src, &ins(&grown), 3);
    (x, g)
}

/// Every line priced with the fan-outs it observed in a wave (`plan_lines` having folded them).
fn plan_observed_case(dir: &mut Directory) -> Case {
    let x = skewed_rules(dir);
    let rels = waved(dir, &x);
    let cpu = Runner::new().expect("the CPU's runner");
    crate::chains::plan_lines(&cpu, dir, &x.chains, rels, false).expect("the measures folded");
    plan_launch_over(dir, &x, rels, 0, false)
}

/// The lines `plan_lines` listed due, each in its mode.
fn plan_listed_case(dir: &mut Directory) -> Case {
    let x = two_rules(dir);
    let rels = crate::wave::rels_block(dir, &x.binds, &x.shapes, crate::wave::Select::ALL).expect("the relations block");
    let cpu = Runner::new().expect("the CPU's runner");
    crate::chains::plan_lines(&cpu, dir, &x.chains, rels, false).expect("the lines listed");
    plan_launch_over(dir, &x, rels, 0, true)
}

/// A line whose greedy order is priced at a search's work: searched (a DP over its three joins' subsets).
fn plan_search_case(dir: &mut Directory) -> Case {
    let x = fanned_rules(dir);
    plan_launch(dir, x, 0)
}

/// Five rules over `edge` and `label`, each line priced over their states (both sides changed).
fn plan_two_case(dir: &mut Directory) -> Case {
    let x = two_rules(dir);
    plan_launch(dir, x, 0)
}

/// A rank's lines (R14, S5) over `b` and its context `C`, each `groups` groups of `keys` keys: its range form's cold body
/// chain and its rank chain priced, and its form chosen in `patterns` (`AR_FORM`).
fn rank_plan(dir: &mut Directory, groups: i64, keys: i64) -> Case {
    use rerail_delta_twins::chains as ct;
    let p = kform_of(dir, &[("rank.rerail", "r(x, j, n) :- b(x, j), n = count : { b(x, i), i < j }.\n")]);
    let cpu = Runner::new().expect("the CPU's runner");
    let chains = crate::chains::chains(&cpu, dir, &p.heads, p.atoms).expect("the rules' chains");
    let rows: Vec<Vec<i64>> = (0..groups).flat_map(|g| (0..keys).map(move |k| vec![g, k])).collect();
    let b = crate::sym::Atoms(p.atoms).find(dir, "b").expect("a relation's name") as u32;
    let (rb, _) = two_states(dir, &pair_shape(), &rows, &[] as &[(Vec<i64>, i32)]);
    let (rc, _) = two_states(dir, &pair_shape(), &rows, &[] as &[(Vec<i64>, i32)]);
    let binds = vec![
        crate::wave::Bind { sym: b, arity: 2, before: None, after: rb, out: None, docs: None, counts: None },
        crate::wave::Bind { sym: ct::agg_rel(0, 0, ct::AGG_C), arity: 2, before: None, after: rc, out: None, docs: None, counts: None },
    ];
    let select = crate::wave::Select { stratum: None, part: ct::PART_BODY };
    plan_launch(dir, Cross { chains, binds, shapes: Vec::new(), runs: Vec::new(), fix: None, round: 0, mode: None, phase: None, select }, 0)
}

/// One group of 60 keys: the rank form.
fn plan_rank_form_case(dir: &mut Directory) -> Case {
    rank_plan(dir, 1, 60)
}

/// 60 groups of one key: the range form.
fn plan_range_form_case(dir: &mut Directory) -> Case {
    rank_plan(dir, 60, 1)
}

/// A closure's lines over a levelled `reach`: its term over `reach`, its term over `edge`, its removal check.
fn plan_removal_case(dir: &mut Directory) -> Case {
    let x = removal_on(dir, &[[0, 1], [1, 2], [2, 3], [4, 3]], &[[0, 2, 2], [1, 3, 2], [0, 3, 3]], 0, 0, 0);
    plan_launch(dir, x, 0)
}

/// `p(x, y, z) :- a(x), b(x, y), c(x, z).`, each `x` a hundred rows of `b` and one of `c`: `a`'s term priced cheaper
/// with `c` before `b` (`skewed_rules`).
fn plan_skewed_case(dir: &mut Directory) -> Case {
    let x = skewed_rules(dir);
    plan_launch(dir, x, 0)
}

/// `plan_skewed_case`'s rule with `.shape c bound y` (P8): `c` waits for `b`, so `a`'s term keeps `b` before `c`.
fn plan_hinted_case(dir: &mut Directory) -> Case {
    let x = skewed_rules_of(dir, ".shape c bound y\n");
    plan_launch(dir, x, 0)
}

/// Every line in an order drawn for it (a test's seed).
fn plan_drawn_case(dir: &mut Directory) -> Case {
    let x = two_rules(dir);
    plan_launch(dir, x, 0x5eed)
}

/// A rule with a comparison, priced (P9: a comparison reads no relation).
fn plan_cmp_case(dir: &mut Directory) -> Case {
    let a: Vec<Vec<i64>> = (1..=3).map(|x| vec![x]).collect();
    let b: Vec<Vec<i64>> = (1..=3).flat_map(|x| (0..5).map(move |y| vec![x, y])).collect();
    let x = rule_over(dir, "p(x, y) :- a(x), b(x, y), y > 3.\n", &[("a", a, vec![(vec![4], 1)]), ("b", b, vec![(vec![4, 4], 1)])], 2);
    plan_launch(dir, x, 0)
}

/// A range probe priced (R14): `g`'s term probes `e` by `x`, its comparison `z < y` the range of `z` it seeks.
fn plan_range_case(dir: &mut Directory) -> Case {
    let x = range_rules(dir);
    plan_launch(dir, x, 0)
}

/// `a`'s term choosing `b` by `x` over key order's cross product of `c`, priced cheaper (P9: fewer cross products first).
fn plan_cross_case(dir: &mut Directory) -> Case {
    let a: Vec<Vec<i64>> = (1..=3).map(|x| vec![x]).collect();
    let b: Vec<Vec<i64>> = (1..=3).flat_map(|x| (0..20).chain([50]).map(move |y| vec![x, y])).collect();
    let x = rule_over(dir, "p(x) :- a(x), c(y), b(x, y).\n", &[("a", a, vec![(vec![4], 1)]), ("c", vec![vec![50]], vec![(vec![51], 1)]), ("b", b, vec![(vec![4, 50], 1)])], 1);
    plan_launch(dir, x, 0)
}

/// A negation's flip planned to join `e` by the flipped `z`, then `a` by `y`: key order joins `a` whole and tests `e`,
/// so the planned chain is a frame column wider, and the widest frame with it (P9).
fn plan_wider_case(dir: &mut Directory) -> Case {
    let a: Vec<Vec<i64>> = (1..=4).flat_map(|x| (1..=4).map(move |y| vec![x, y])).collect();
    let e: Vec<Vec<i64>> = (1..=4).map(|y| vec![y, y + 10]).collect();
    let x = rule_over(dir, "p(x, z) :- a(x, y), e(y, z), !g(z).\n", &[("a", a, vec![(vec![5, 1], 1)]), ("e", e, vec![(vec![5, 15], 1)]), ("g", vec![vec![99]], vec![(vec![11], 1)])], 2);
    plan_launch(dir, x, 0)
}

/// A rule with a function's call, priced (R13: a call reads no relation, and is placed as soon as its pattern's places
/// are bound): `a`'s term maps `y` from `x` before it probes `b` by it; `b`'s term reads `x` back by the inverse
/// (`y - 1`) before it tests `a`.
fn plan_call_case(dir: &mut Directory) -> Case {
    let a: Vec<Vec<i64>> = (1..=3).map(|x| vec![x]).collect();
    let b: Vec<Vec<i64>> = (1..=20).flat_map(|y| (0..3).map(move |z| vec![y, z])).collect();
    let x = rule_over(dir, "p(x, z) :- a(x), b(y, z), y = x + 1.\n", &[("a", a, vec![(vec![4], 1)]), ("b", b, vec![(vec![5, 7], 1)])], 2);
    plan_launch(dir, x, 0)
}

/// Two rules with aggregates, priced (R14): `a`'s `count` over `b`, its `G` probed by `x` once `a` binds it (a test);
/// and a `count` whose body tests `j`, its context `b(x, j)`. Each body's chains are lines of their own.
fn agg_rules(dir: &mut Directory) -> Cross {
    let a: Vec<Vec<i64>> = (1..=3).map(|x| vec![x]).collect();
    let b: Vec<Vec<i64>> = (1..=3).flat_map(|x| (0..4).map(move |y| vec![x, y])).collect();
    rule_over(dir, "p(x, n) :- a(x), n = count : { b(x, y) }.\np(x, n) :- b(x, j), n = count : { b(x, i), i < j }.\n", &[("a", a, vec![(vec![4], 1)]), ("b", b, vec![(vec![4, 1], 1)])], 2)
}

/// `agg_rules`' lines priced.
fn plan_agg_case(dir: &mut Directory) -> Case {
    let x = agg_rules(dir);
    plan_launch(dir, x, 0)
}

/// `agg_rules`' lines before any has run: each part's due as its change has rows.
fn lines_agg_case(dir: &mut Directory) -> Case {
    let x = agg_rules(dir);
    let rels = crate::wave::rels_block(dir, &x.binds, &x.shapes, crate::wave::Select::ALL).expect("the relations block");
    lines_launch_over(dir, &x, rels, false)
}

/// An input relation of a test's rule: its name, its rows and its edit.
type Input<'a> = (&'a str, Vec<Vec<i64>>, Vec<(Vec<i64>, i32)>);

/// A rule over input relations `ins`, its output `p` of `arity`: its chains and the wave binding them.
fn rule_over(dir: &mut Directory, src: &str, ins: &[Input<'_>], arity: usize) -> Cross {
    let p = kform_of(dir, &[("rule.rerail", src)]);
    let cpu = Runner::new().expect("the CPU's runner");
    let chains = crate::chains::chains(&cpu, dir, &p.heads, p.atoms).expect("the rules' chains");
    let sym = |dir: &Directory, s: &str| crate::sym::Atoms(p.atoms).find(dir, s).expect("a relation's name") as u32;
    let mut binds = Vec::new();
    for (name, rows, edit) in ins {
        let shape = if rows.first().map_or(edit[0].0.len(), Vec::len) == 1 { cols_shape(1) } else { pair_shape() };
        let (before, after) = two_states(dir, &shape, rows, edit);
        binds.push(crate::wave::Bind { sym: sym(dir, name), arity: shape.columns.len(), before, after, out: None, docs: None, counts: None });
    }
    binds.push(crate::wave::Bind { sym: sym(dir, "p"), arity, before: None, after: None, out: Some(0), docs: None, counts: None });
    let shapes = [cols_shape(arity)];
    let runs = shapes.iter().map(|s| Trace::new(s).expect("a trace").open(dir, 256)).collect();
    Cross { chains, binds, shapes: shapes.iter().map(|s| s.encode().expect("a shape")).collect(), runs, fix: None, round: 0, mode: None, phase: None, select: crate::wave::Select::ALL }
}

/// A rule over input relations `ins` of two columns or more (each `(name, its rows, its edit)`), traces indexed by their
/// canonical order alone, its output `p` of `arity`: its chains and the wave binding them, and each input's trace by its
/// symbol.
#[cfg(test)]
fn bare_rule_over(dir: &mut Directory, src: &str, ins: &[Input<'_>], arity: usize) -> (Cross, Vec<(u32, Trace)>) {
    let p = kform_of(dir, &[("rule.rerail", src)]);
    let cpu = Runner::new().expect("the CPU's runner");
    let chains = crate::chains::chains(&cpu, dir, &p.heads, p.atoms).expect("the rules' chains");
    let sym = |dir: &Directory, s: &str| crate::sym::Atoms(p.atoms).find(dir, s).expect("a relation's name") as u32;
    let mut binds = Vec::new();
    let mut traces = Vec::new();
    for (name, rows, edit) in ins {
        let w = rows.first().map_or(edit[0].0.len(), Vec::len);
        let shape = Shape::run(vec![ColType::I64; w], (0..w as u16).collect(), None);
        let mut t = Trace::new(&shape).expect("a trace").with_roll_up(RollUp::Never);
        let pairs: Vec<(&[i64], i32)> = rows.iter().map(|r| (&r[..], 1)).collect();
        let before = crate::contract::push_layer(&cpu, dir, &mut t, &pairs).expect("the before state");
        let after = crate::contract::push_layer(&cpu, dir, &mut t, edit).expect("the after state");
        let s = sym(dir, name);
        binds.push(crate::wave::Bind { sym: s, arity: w, before: Some(before), after: Some(after), out: None, docs: None, counts: None });
        traces.push((s, t));
    }
    binds.push(crate::wave::Bind { sym: sym(dir, "p"), arity, before: None, after: None, out: Some(0), docs: None, counts: None });
    let shapes = [cols_shape(arity)];
    let runs = shapes.iter().map(|s| Trace::new(s).expect("a trace").open(dir, 256)).collect();
    (Cross { chains, binds, shapes: shapes.iter().map(|s| s.encode().expect("a shape")).collect(), runs, fix: None, round: 0, mode: None, phase: None, select: crate::wave::Select::ALL }, traces)
}

/// `p(x, y, z, w) :- a(x), b(x, y), c(x, z), d(x, w).` over `a` of three values, `b` a hundred rows a value, `c` one,
/// `d` ten, and an edit adding `a(4)` and a row of each at 4: `a`'s term priced past a search's work.
fn fanned_rules(dir: &mut Directory) -> Cross {
    let p = kform_of(dir, &[("fan.rerail", "p(x, y, z, w) :- a(x), b(x, y), c(x, z), d(x, w).\n")]);
    let cpu = Runner::new().expect("the CPU's runner");
    let chains = crate::chains::chains(&cpu, dir, &p.heads, p.atoms).expect("the rules' chains");
    let sym = |dir: &Directory, s: &str| crate::sym::Atoms(p.atoms).find(dir, s).expect("a relation's name") as u32;
    let per = |n: i64| -> Vec<Vec<i64>> { (1..=3).flat_map(|x| (0..n).map(move |y| vec![x, y])).collect() };
    let a: Vec<Vec<i64>> = (1..=3).map(|x| vec![x]).collect();
    let ea = two_states(dir, &cols_shape(1), &a, &[(vec![4], 1)]);
    let eb = two_states(dir, &pair_shape(), &per(100), &[(vec![4, 0], 1)]);
    let ec = two_states(dir, &pair_shape(), &per(1), &[(vec![4, 0], 1)]);
    let ed = two_states(dir, &pair_shape(), &per(10), &[(vec![4, 0], 1)]);
    let input = |sym: u32, arity: usize, (before, after): (Option<crate::dir::BlockId>, Option<crate::dir::BlockId>)| crate::wave::Bind { sym, arity, before, after, out: None, docs: None, counts: None };
    let binds = vec![
        input(sym(dir, "a"), 1, ea),
        input(sym(dir, "b"), 2, eb),
        input(sym(dir, "c"), 2, ec),
        input(sym(dir, "d"), 2, ed),
        crate::wave::Bind { sym: sym(dir, "p"), arity: 4, before: None, after: None, out: Some(0), docs: None, counts: None },
    ];
    let shapes = [cols_shape(4)];
    let runs = shapes.iter().map(|s| Trace::new(s).expect("a trace").open(dir, 256)).collect();
    Cross { chains, binds, shapes: shapes.iter().map(|s| s.encode().expect("a shape")).collect(), runs, fix: None, round: 0, mode: None, phase: None, select: crate::wave::Select::ALL }
}

/// A range probe (R14): `q(x, y, z) :- g(x, y), e(x, z), z < y.` over `e(1, _)` a hundred rows, an edit adding
/// `g(1, 5)`: its term probes `e` by `x` and seeks `z` below 5 in `e`'s canonical order, five rows of the hundred.
fn range_rules(dir: &mut Directory) -> Cross {
    ranged_over(dir, "q(x, y, z) :- g(x, y), e(x, z), z < y.\n", |x, z| vec![x, z])
}

/// The comparison turned and the range's column before the key's: `q(x, y, z) :- g(x, y), e(z, x), y >= z.` `e` is probed
/// by its second column (its hashed index, no order of it leading with that column then the first), each row then tested
/// against the range.
fn range_turned_rules(dir: &mut Directory) -> Cross {
    ranged_over(dir, "q(x, y, z) :- g(x, y), e(z, x), y >= z.\n", |x, z| vec![z, x])
}

/// Rule `src` of `g` and `e` (two columns each), its output `q` of three: `e` a hundred rows of `x` 1 (`row(x, z)`, `z`
/// from 0) and one of 2, `g` one row, an edit adding `g(1, 5)`.
fn ranged_over(dir: &mut Directory, src: &str, row: impl Fn(i64, i64) -> Vec<i64>) -> Cross {
    let p = kform_of(dir, &[("range.rerail", src)]);
    let cpu = Runner::new().expect("the CPU's runner");
    let chains = crate::chains::chains(&cpu, dir, &p.heads, p.atoms).expect("the rules' chains");
    let sym = |dir: &Directory, s: &str| crate::sym::Atoms(p.atoms).find(dir, s).expect("a relation's name") as u32;
    let e: Vec<Vec<i64>> = (0..100).map(|z| row(1, z)).chain([row(2, 3)]).collect();
    let eg = two_states(dir, &pair_shape(), &[vec![2, 9]], &[(vec![1, 5], 1)]);
    let ee = two_states(dir, &pair_shape(), &e, &[(row(9, 9), 1)]);
    let input = |sym: u32, (before, after): (Option<crate::dir::BlockId>, Option<crate::dir::BlockId>)| crate::wave::Bind { sym, arity: 2, before, after, out: None, docs: None, counts: None };
    let binds = vec![
        input(sym(dir, "g"), eg),
        input(sym(dir, "e"), ee),
        crate::wave::Bind { sym: sym(dir, "q"), arity: 3, before: None, after: None, out: Some(0), docs: None, counts: None },
    ];
    let shapes = [cols_shape(3)];
    let runs = shapes.iter().map(|s| Trace::new(s).expect("a trace").open(dir, 256)).collect();
    Cross { chains, binds, shapes: shapes.iter().map(|s| s.encode().expect("a shape")).collect(), runs, fix: None, round: 0, mode: None, phase: None, select: crate::wave::Select::ALL }
}

/// A heavy key (the *Priced Chain Orders* page, §5a): `q(x, y) :- g(x), e(x, y), f(x, y).` over `e(1, _)` a hundred rows
/// and `f(1, _)` three; an edit adding `g(1)`, whose term's join of `e` is grouped with `f`, which proposes.
fn heavy_rules(dir: &mut Directory) -> Cross {
    let p = kform_of(dir, &[("heavy.rerail", "q(x, y) :- g(x), e(x, y), f(x, y).\n")]);
    let cpu = Runner::new().expect("the CPU's runner");
    let chains = crate::chains::chains(&cpu, dir, &p.heads, p.atoms).expect("the rules' chains");
    let sym = |dir: &Directory, s: &str| crate::sym::Atoms(p.atoms).find(dir, s).expect("a relation's name") as u32;
    let e: Vec<Vec<i64>> = (0..100).map(|y| vec![1, y]).chain([vec![2, 3]]).collect();
    let f: Vec<Vec<i64>> = vec![vec![1, 3], vec![1, 9], vec![1, 200], vec![2, 3]];
    let eg = two_states(dir, &cols_shape(1), &[vec![2]], &[(vec![1], 1)]);
    let ee = two_states(dir, &pair_shape(), &e, &[(vec![9, 9], 1)]);
    let ef = two_states(dir, &pair_shape(), &f, &[(vec![9, 8], 1)]);
    let input = |sym: u32, arity: usize, (before, after): (Option<crate::dir::BlockId>, Option<crate::dir::BlockId>)| crate::wave::Bind { sym, arity, before, after, out: None, docs: None, counts: None };
    let binds = vec![
        input(sym(dir, "g"), 1, eg),
        input(sym(dir, "e"), 2, ee),
        input(sym(dir, "f"), 2, ef),
        crate::wave::Bind { sym: sym(dir, "q"), arity: 2, before: None, after: None, out: Some(0), docs: None, counts: None },
    ];
    let shapes = [cols_shape(2)];
    let runs = shapes.iter().map(|s| Trace::new(s).expect("a trace").open(dir, 256)).collect();
    Cross { chains, binds, shapes: shapes.iter().map(|s| s.encode().expect("a shape")).collect(), runs, fix: None, round: 0, mode: None, phase: None, select: crate::wave::Select::ALL }
}

/// `q(x, y) :- g(x), g(y).` over `g` of four rows, an edit adding `g(5)`: from either term's change, the other `g` is
/// joined by no key, its whole side read (the run's rows read by no key, `wave::CD_SCANNED_AT`; C8's no growth).
fn cross_rules(dir: &mut Directory) -> Cross {
    let p = kform_of(dir, &[("cross.rerail", "q(x, y) :- g(x), g(y).\n")]);
    let cpu = Runner::new().expect("the CPU's runner");
    let chains = crate::chains::chains(&cpu, dir, &p.heads, p.atoms).expect("the rules' chains");
    let sym = |dir: &Directory, s: &str| crate::sym::Atoms(p.atoms).find(dir, s).expect("a relation's name") as u32;
    let g = two_states(dir, &cols_shape(1), &[vec![1], vec![2], vec![3], vec![4]], &[(vec![5], 1)]);
    let binds = vec![
        crate::wave::Bind { sym: sym(dir, "g"), arity: 1, before: g.0, after: g.1, out: None, docs: None, counts: None },
        crate::wave::Bind { sym: sym(dir, "q"), arity: 2, before: None, after: None, out: Some(0), docs: None, counts: None },
    ];
    let shapes = [cols_shape(2)];
    let runs = shapes.iter().map(|s| Trace::new(s).expect("a trace").open(dir, 256)).collect();
    Cross { chains, binds, shapes: shapes.iter().map(|s| s.encode().expect("a shape")).collect(), runs, fix: None, round: 0, mode: None, phase: None, select: crate::wave::Select::ALL }
}

/// `p(x, y, z) :- a(x), b(x, y), c(x, z).` over `a` of three values, `b` a hundred rows a value, `c` one; an edit
/// adding `a(4)`, `b(4, 0)` and `c(4, 7)`.
fn skewed_rules(dir: &mut Directory) -> Cross {
    skewed_rules_of(dir, "")
}

/// `skewed_rules` with `hints` (each a `.shape` line) after the rule.
fn skewed_rules_of(dir: &mut Directory, hints: &str) -> Cross {
    let text = format!("p(x, y, z) :- a(x), b(x, y), c(x, z).\n{hints}");
    let p = kform_of(dir, &[("skew.rerail", &text)]);
    let cpu = Runner::new().expect("the CPU's runner");
    let chains = crate::chains::chains(&cpu, dir, &p.heads, p.atoms).expect("the rules' chains");
    let sym = |dir: &Directory, s: &str| crate::sym::Atoms(p.atoms).find(dir, s).expect("a relation's name") as u32;
    let a: Vec<Vec<i64>> = (1..=3).map(|x| vec![x]).collect();
    let b: Vec<Vec<i64>> = (1..=3).flat_map(|x| (0..100).map(move |y| vec![x, y])).collect();
    let c: Vec<Vec<i64>> = (1..=3).map(|x| vec![x, 7]).collect();
    let ea = two_states(dir, &cols_shape(1), &a, &[(vec![4], 1)]);
    let eb = two_states(dir, &pair_shape(), &b, &[(vec![4, 0], 1)]);
    let ec = two_states(dir, &pair_shape(), &c, &[(vec![4, 7], 1)]);
    let input = |sym: u32, arity: usize, (before, after): (Option<crate::dir::BlockId>, Option<crate::dir::BlockId>)| crate::wave::Bind { sym, arity, before, after, out: None, docs: None, counts: None };
    let binds = vec![
        input(sym(dir, "a"), 1, ea),
        input(sym(dir, "b"), 2, eb),
        input(sym(dir, "c"), 2, ec),
        crate::wave::Bind { sym: sym(dir, "p"), arity: 3, before: None, after: None, out: Some(0), docs: None, counts: None },
    ];
    let shapes = [cols_shape(3)];
    let runs = shapes.iter().map(|s| Trace::new(s).expect("a trace").open(dir, 256)).collect();
    Cross { chains, binds, shapes: shapes.iter().map(|s| s.encode().expect("a shape")).collect(), runs, fix: None, round: 0, mode: None, phase: None, select: crate::wave::Select::ALL }
}

/// A cross-file wave's launches over its bound relations, run on the CPU up to the first of `sig`'s with work: a
/// delta's (its terms, its candidates rechecked, retracted). With a recursive component (`fix`, its group), its rounds
/// too, the case a launch at round `round` or past it.
struct Cross {
    chains: crate::chains::Chains,
    binds: Vec<crate::wave::Bind>,
    shapes: Vec<ShapeW>,
    runs: Vec<crate::dir::BlockId>,
    fix: Option<u32>,
    round: u32,
    /// The case's launch's mode and Δfix's phase as it starts (none: any).
    mode: Option<u32>,
    phase: Option<u32>,
    /// The chains the wave runs (R14, S4: a stratum's part).
    select: crate::wave::Select,
}

fn cross_launch(dir: &mut Directory, sig: &'static Signature, x: Cross) -> Case {
    cross_launch_in(dir, sig, x, crate::wave::Pass::Delta)
}

/// `cross_launch` in the wave's program of pass `pass` (a cold run's ranks', S5: `Pass::Cold`, `Pass::Ranks`).
fn cross_launch_in(dir: &mut Directory, sig: &'static Signature, x: Cross, pass: crate::wave::Pass) -> Case {
    use rerail_delta_twins::wave as wt;
    let cpu = Runner::new().expect("the CPU's runner");
    let lang = crate::intern::language(&cpu, dir).expect("the language's table");
    let rels = crate::wave::rels_block(dir, &x.binds, &x.shapes, x.select).expect("the relations block");
    let docs = crate::k0::empty_docs(dir).expect("an empty docs block");
    let s = crate::wave::Scratch::new(dir);
    let cands = s.cands;
    let spare: Vec<_> = (x.runs.len()..wt::OUTS).map(|_| dir.make(kind::FACTS, 8)).collect();
    let program = crate::wave::program(x.chains.answer.longest, 1, x.fix, pass, x.chains.answer.maps != 0, x.chains.answer.derives != 0).expect("the wave's program");
    let all: Vec<crate::dir::BlockId> = x.runs.iter().chain(&spare).copied().collect();
    let mut named = s.named(&x.chains, docs, lang, rels, &all);
    // A delta that keeps windows (R14, S4c): its rebuild's relations; its cache the scratch's (never held: the rebuild
    // makes the windows first).
    if x.chains.answer.derives != 0 {
        named.push(("rels0".to_string(), crate::wave::before_rels(dir, &x.binds, &x.shapes, x.select).expect("the rebuild's relations")));
    }
    let named: Vec<(&str, crate::dir::BlockId)> = named.iter().map(|(n, b)| (n.as_str(), *b)).collect();
    let chains = x.chains.block;
    let mut stop = |dir: &Directory, l: &'static Signature, slots: &[crate::dir::BlockId], params: &[u8]| -> bool {
        if !core::ptr::eq(l, sig) {
            return false;
        }
        if core::ptr::eq(sig, &crate::intern::INTERN_MADE) {
            return made_due(dir, slots);
        }
        let (mode, p) = if core::ptr::eq(l, &crate::wave::GATE) {
            (<wt::WaveGateP as rerail_delta_twins::Params>::read(params).mode, 0)
        } else {
            let w = <wt::WaveP as rerail_delta_twins::Params>::read(params);
            (w.mode, w.p)
        };
        let r = dir.read("a launch's reads", &[chains, slots[1], cands]).expect("its blocks");
        let (chb, f, cd) = (r.block(0), r.block(1), r.block(2));
        let k = [(&crate::wave::SOURCE, wt::K_SOURCE), (&crate::wave::JOIN, wt::K_JOIN), (&crate::wave::SEMI, wt::K_SEMI), (&crate::wave::FILTER, wt::K_FILTER), (&crate::wave::MAP, wt::K_MAP), (&crate::wave::HEAD, wt::K_HEAD)].into_iter().find(|(s, _)| core::ptr::eq(*s, sig)).map(|(_, k)| k);
        // A seed's first launch; a frame operator's or a head's first with a tuple of its (a head's: in a recheck,
        // its checks too); a retract's first with a candidate no recheck derived.
        let round = rerail_blocks::gens::word::<u32>(cd, wt::CD_ROUND_AT) >= x.round
            && x.mode.is_none_or(|m| mode == m)
            && x.phase.is_none_or(|ph| rerail_blocks::gens::word::<u32>(cd, wt::CD_PHASE_AT) == ph);
        round
            && match k {
                None if core::ptr::eq(sig, &crate::wave::RETRACT) => (0..wt::cands_len(cd)).any(|c| wt::cand(cd, c, 2) == 0),
                None => true,
                Some(k) => (0..wt::frame_len(f)).any(|i| wt::step_of(chb, wt::tuple(f, i)[wt::T_CHAIN], p).is_some_and(|st| if k == wt::K_HEAD { wt::is_end(&st) } else { wt::owner(&st) == k })),
            }
    };
    match crate::program::run_until(&cpu, dir, &program, &named, &[], &mut stop) {
        Ok(Some((_, slots, params))) => Case { slots, params },
        Ok(None) => panic!("{}: no launch of the cross-file wave has work for it", sig.name),
        Err(e) => panic!("{}: the cross-file wave before its case: {e}", sig.name),
    }
}

/// Whether an `intern_made` launch over `slots` has a text to intern: a value room entry past those done that is a text.
fn made_due(dir: &Directory, slots: &[crate::dir::BlockId]) -> bool {
    use rerail_delta_twins::wave as wt;
    let r = dir.read("a value room", &[slots[rerail_delta_twins::intern::MADE_VALS]]).expect("the room");
    let vals = r.block(0);
    let (done, n) = (rerail_blocks::gens::word::<u32>(vals, wt::VL_DONE_AT), rerail_blocks::gens::word::<u32>(vals, wt::VL_N_AT));
    (done..n).any(|x| rerail_blocks::gens::word::<u32>(vals, wt::vl_at(x as usize) + 8) != rerail_delta_twins::chains::NONE32)
}

/// Cross-file rules with calls (R13) over an edit of `edge` and `label` (texts): a number bound, a number tested, a
/// text made, a text tested against a symbol, a text read backwards (`str_concat`'s inverse, its part made). `twice`
/// has a second derivation through `pick` (neither projects: no counts): removing `pick(1, 2)` leaves a candidate
/// `twice(1, 2)` whose recheck finds `edge(1, 2)` and tests `2 = 1 * 2` in its map.
fn calls_rules(dir: &mut Directory) -> Cross {
    let p = kform_of(
        dir,
        &[(
            "calls.rerail",
            "next(x, z, y) :- edge(x, z), y = z + 1.\n\
             twice(x, y) :- edge(x, y), y = x * 2.\n\
             twice(x, y) :- pick(x, y), y = x * 2.\n\
             shown(x, y, t) :- edge(x, y), t = @to_string(y).\n\
             upper(x, t) :- label(x, t), \"AB\" = @sql_upper(t).\n\
             upper(x, \"ab\") :- label(x, \"xb\").\n\
             pre(x, t, a) :- label(x, t), t = @str_concat(a, \"b\").\n",
        )],
    );
    let cpu = Runner::new().expect("the CPU's runner");
    let chains = crate::chains::chains(&cpu, dir, &p.heads, p.atoms).expect("the rules' chains");
    let sym = |dir: &Directory, s: &str| crate::sym::Atoms(p.atoms).find(dir, s).expect("a name") as u32;
    let (ab, b, up, xb) = (i64::from(sym(dir, "ab")), i64::from(sym(dir, "b")), i64::from(sym(dir, "AB")), i64::from(sym(dir, "xb")));
    let edge: Vec<Vec<i64>> = [[1, 2], [2, 4], [3, 5], [4, 8]].iter().map(|r| r.to_vec()).collect();
    let label: Vec<Vec<i64>> = vec![vec![1, ab], vec![2, b], vec![3, up], vec![4, xb]];
    let e = two_states(dir, &pair_shape(), &edge, &[(vec![2, 4], -1), (vec![5, 10], 1), (vec![6, 7], 1)]);
    let l = two_states(dir, &pair_shape(), &label, &[(vec![1, ab], -1), (vec![5, xb], 1), (vec![6, up], 1)]);
    let pick: Vec<Vec<i64>> = vec![vec![1, 2], vec![3, 6]];
    let k = two_states(dir, &pair_shape(), &pick, &[(vec![1, 2], -1)]);
    let next: Vec<Vec<i64>> = edge.iter().map(|r| vec![r[0], r[1], r[1] + 1]).collect();
    let mut twice: Vec<Vec<i64>> = edge.iter().chain(&pick).filter(|r| r[1] == 2 * r[0]).cloned().collect();
    twice.sort();
    twice.dedup();
    let (next_b, _) = two_states(dir, &cols_shape(3), &next, &[] as &[(Vec<i64>, i32)]);
    let (twice_b, _) = two_states(dir, &pair_shape(), &twice, &[] as &[(Vec<i64>, i32)]);
    let out = |sym: u32, arity: usize, before, k: usize| crate::wave::Bind { sym, arity, before, after: None, out: Some(k), docs: None, counts: None };
    let binds = vec![
        crate::wave::Bind { sym: sym(dir, "edge"), arity: 2, before: e.0, after: e.1, out: None, docs: None, counts: None },
        crate::wave::Bind { sym: sym(dir, "label"), arity: 2, before: l.0, after: l.1, out: None, docs: None, counts: None },
        crate::wave::Bind { sym: sym(dir, "pick"), arity: 2, before: k.0, after: k.1, out: None, docs: None, counts: None },
        out(sym(dir, "next"), 3, next_b, 0),
        out(sym(dir, "twice"), 2, twice_b, 1),
        out(sym(dir, "shown"), 3, None, 2),
        out(sym(dir, "upper"), 2, None, 3),
        out(sym(dir, "pre"), 3, None, 4),
    ];
    let shapes: Vec<Shape> = vec![cols_shape(3), pair_shape(), cols_shape(3), pair_shape(), cols_shape(3)];
    let runs = shapes.iter().map(|s| Trace::new(s).expect("a trace").open(dir, 256)).collect();
    Cross { chains, binds, shapes: shapes.iter().map(|s| s.encode().expect("a shape")).collect(), runs, fix: None, round: 0, mode: None, phase: None, select: crate::wave::Select::ALL }
}

/// `calls_rules`' delta in its recheck: a call's bound result tested.
fn calls_recheck(dir: &mut Directory) -> Cross {
    Cross { mode: Some(rerail_delta_twins::wave::MODE_RECHECK), ..calls_rules(dir) }
}

/// `map`'s launch with work: single-file calls over l0's tape; a cross-file delta's terms; its recheck.
fn wave_map_l0(dir: &mut Directory) -> Case {
    wave_launch_of(dir, &crate::wave::MAP, &[("bootstrap-l0.rerail", crate::L0)], CALLS_PROBE)
}
fn wave_map_calls(dir: &mut Directory) -> Case {
    let x = calls_rules(dir);
    cross_launch(dir, &crate::wave::MAP, x)
}
fn wave_map_calls_recheck(dir: &mut Directory) -> Case {
    let x = calls_recheck(dir);
    cross_launch(dir, &crate::wave::MAP, x)
}
/// `intern_made`'s first launch with a text to intern: single-file over l0's tape; a cross-file delta's.
fn intern_made_l0(dir: &mut Directory) -> Case {
    wave_launch_of(dir, &crate::intern::INTERN_MADE, &[("bootstrap-l0.rerail", crate::L0)], CALLS_PROBE)
}
fn intern_made_calls(dir: &mut Directory) -> Case {
    let x = calls_rules(dir);
    cross_launch(dir, &crate::intern::INTERN_MADE, x)
}

/// A trace of `shape` with a layer of `rows` (+1), then one of `edit`: its two heads.
fn two_states(dir: &mut Directory, shape: &Shape, rows: &[Vec<i64>], edit: &[(Vec<i64>, i32)]) -> (Option<crate::dir::BlockId>, Option<crate::dir::BlockId>) {
    let cpu = Runner::new().expect("the CPU's runner");
    let mut t = Trace::new(shape).expect("a trace").with_roll_up(RollUp::Never);
    let pairs: Vec<(&[i64], i32)> = rows.iter().map(|r| (&r[..], 1)).collect();
    let b = push_layer(&cpu, dir, &mut t, &pairs).expect("the before state");
    let a = push_layer(&cpu, dir, &mut t, edit).expect("the after state");
    (Some(b), Some(a))
}

/// A two-column relation's shape, indexed on each column.
fn pair_shape() -> Shape {
    let mut s = Shape::run(vec![ColType::I64, ColType::I64], vec![0, 1], None);
    s.indexes = vec![rerail_blocks::layer::IndexSpec::Hash(vec![0]), rerail_blocks::layer::IndexSpec::Hash(vec![1])];
    s
}

/// A counted head's counts of its rows `derived` (a row once a derivation): each row and its count.
fn counts_of(derived: impl Iterator<Item = Vec<i64>>) -> Vec<Vec<i64>> {
    let mut n = std::collections::BTreeMap::<Vec<i64>, i64>::new();
    for r in derived {
        *n.entry(r).or_default() += 1;
    }
    n.into_iter().map(|(mut r, c)| {
        r.push(c);
        r
    }).collect()
}

/// A relation of `n` 64-bit columns, sorted by them all, indexed on its first two.
fn cols_shape(n: usize) -> Shape {
    let mut s = Shape::run(vec![ColType::I64; n], (0..n as u16).collect(), None);
    s.indexes = (0..n.min(2)).map(|c| rerail_blocks::layer::IndexSpec::Hash(vec![c as u16])).collect();
    s
}

/// Four cross-file rules over an edit of `edge` and `label` that gains rows and loses some: a self-join, a join with a
/// filter and a source of `_` (counted heads: `y` or `_` projected away), whose counts change, leave 0 and reach it;
/// a join keeping every variable (a set head), whose lost rows a recheck does not derive again; and a cross product
/// (`label(y, t)` after `edge(x, 2)`: a join with no key, its probe walking every row; a set head).
fn two_rules(dir: &mut Directory) -> Cross {
    let p = kform_of(dir, &[("two.rerail", "two(x, z) :- edge(x, y), edge(y, z).\ntagged(x, t) :- edge(x, y), label(y, t), t != 3.\nlink(x, y, t) :- edge(x, y), label(y, t).\nstarts(x) :- edge(x, _).\npairs(x, y, t) :- edge(x, 2), label(y, t).\n")]);
    let cpu = Runner::new().expect("the CPU's runner");
    let chains = crate::chains::chains(&cpu, dir, &p.heads, p.atoms).expect("the rules' chains");
    let sym = |dir: &Directory, s: &str| crate::sym::Atoms(p.atoms).find(dir, s).expect("a relation's name") as u32;
    let edge: Vec<Vec<i64>> = [[0, 1], [1, 2], [1, 3], [3, 2], [2, 2]].iter().map(|r| r.to_vec()).collect();
    let label: Vec<Vec<i64>> = [[1, 4], [2, 3], [2, 5]].iter().map(|r| r.to_vec()).collect();
    let two_n = counts_of(edge.iter().flat_map(|a| edge.iter().filter(move |b| b[0] == a[1]).map(move |b| vec![a[0], b[1]])));
    let tagged_n = counts_of(edge.iter().flat_map(|a| label.iter().filter(move |b| b[0] == a[1] && b[1] != 3).map(move |b| vec![a[0], b[1]])));
    let rows = |n: &[Vec<i64>]| n.iter().map(|r| r[..r.len() - 1].to_vec()).collect::<Vec<_>>();
    let (two, tagged) = (rows(&two_n), rows(&tagged_n));
    let link: Vec<Vec<i64>> = edge.iter().flat_map(|a| label.iter().filter(move |b| b[0] == a[1]).map(move |b| vec![a[0], a[1], b[1]])).collect();
    let starts_n = counts_of(edge.iter().map(|a| vec![a[0]]));
    let starts = rows(&starts_n);
    let pairs: Vec<Vec<i64>> = edge.iter().filter(|a| a[1] == 2).flat_map(|a| label.iter().map(move |b| vec![a[0], b[0], b[1]])).collect();
    let e = two_states(dir, &pair_shape(), &edge, &[(vec![1, 2], -1), (vec![3, 2], -1), (vec![1, 4], 1), (vec![4, 2], 1), (vec![0, 3], 1)]);
    let l = two_states(dir, &pair_shape(), &label, &[(vec![2, 5], -1), (vec![1, 6], 1)]);
    let (two_b, _) = two_states(dir, &pair_shape(), &two, &[] as &[(Vec<i64>, i32)]);
    let (tagged_b, _) = two_states(dir, &pair_shape(), &tagged, &[] as &[(Vec<i64>, i32)]);
    let (link_b, _) = two_states(dir, &cols_shape(3), &link, &[] as &[(Vec<i64>, i32)]);
    let (starts_b, _) = two_states(dir, &cols_shape(1), &starts, &[] as &[(Vec<i64>, i32)]);
    let (two_nb, _) = two_states(dir, &cols_shape(3), &two_n, &[] as &[(Vec<i64>, i32)]);
    let (tagged_nb, _) = two_states(dir, &cols_shape(3), &tagged_n, &[] as &[(Vec<i64>, i32)]);
    let (starts_nb, _) = two_states(dir, &cols_shape(2), &starts_n, &[] as &[(Vec<i64>, i32)]);
    let (pairs_b, _) = two_states(dir, &cols_shape(3), &pairs, &[] as &[(Vec<i64>, i32)]);
    let out = |sym: u32, arity: usize, before, k: usize, counts: Option<usize>| crate::wave::Bind { sym, arity, before, after: None, out: Some(k), docs: None, counts };
    let binds = vec![
        crate::wave::Bind { sym: sym(dir, "edge"), arity: 2, before: e.0, after: e.1, out: None, docs: None, counts: None },
        crate::wave::Bind { sym: sym(dir, "label"), arity: 2, before: l.0, after: l.1, out: None, docs: None, counts: None },
        out(sym(dir, "two"), 2, two_b, 0, Some(6)),
        out(sym(dir, "tagged"), 2, tagged_b, 1, Some(7)),
        out(sym(dir, "link"), 3, link_b, 2, None),
        out(sym(dir, "starts"), 1, starts_b, 3, Some(8)),
        out(u32::MAX - 1, 3, two_nb, 4, None),
        out(u32::MAX - 1, 3, tagged_nb, 5, None),
        out(u32::MAX - 1, 2, starts_nb, 6, None),
        out(sym(dir, "pairs"), 3, pairs_b, 7, None),
    ];
    let shapes: Vec<Shape> = vec![pair_shape(), pair_shape(), cols_shape(3), cols_shape(1), cols_shape(3), cols_shape(3), cols_shape(2), cols_shape(3)];
    let runs = shapes.iter().map(|s| Trace::new(s).expect("a trace").open(dir, 256)).collect();
    Cross { chains, binds, shapes: shapes.iter().map(|s| s.encode().expect("a shape")).collect(), runs, fix: None, round: 0, mode: None, phase: None, select: crate::wave::Select::ALL }
}

/// Two rules with negations over an edit of `edge` and `label` whose negations' matches come and go: a key's labels
/// all gone (`2`), a key labelled anew (`3`), a reverse edge come (`(2, 1)`) and gone (`(2, 2)` against itself).
fn neg_rules(dir: &mut Directory) -> Cross {
    let p = kform_of(dir, &[("neg.rerail", "lone(x, y) :- edge(x, y), !label(y, _).\nbare(x) :- edge(x, y), !label(y, 3), !edge(y, x).\n")]);
    let cpu = Runner::new().expect("the CPU's runner");
    let chains = crate::chains::chains(&cpu, dir, &p.heads, p.atoms).expect("the rules' chains");
    let sym = |dir: &Directory, s: &str| crate::sym::Atoms(p.atoms).find(dir, s).expect("a relation's name") as u32;
    let edge: Vec<Vec<i64>> = [[0, 1], [1, 2], [1, 3], [3, 2], [2, 2]].iter().map(|r| r.to_vec()).collect();
    let label: Vec<Vec<i64>> = [[1, 4], [2, 3], [2, 5]].iter().map(|r| r.to_vec()).collect();
    let lone: Vec<Vec<i64>> = edge.iter().filter(|a| !label.iter().any(|l| l[0] == a[1])).cloned().collect();
    let bare_n = counts_of(edge.iter().filter(|a| !label.contains(&vec![a[1], 3]) && !edge.contains(&vec![a[1], a[0]])).map(|a| vec![a[0]]));
    let bare: Vec<Vec<i64>> = bare_n.iter().map(|r| vec![r[0]]).collect();
    let e = two_states(dir, &pair_shape(), &edge, &[(vec![2, 2], -1), (vec![2, 1], 1)]);
    let l = two_states(dir, &pair_shape(), &label, &[(vec![2, 3], -1), (vec![2, 5], -1), (vec![3, 1], 1)]);
    let (lone_b, _) = two_states(dir, &pair_shape(), &lone, &[] as &[(Vec<i64>, i32)]);
    let (bare_b, _) = two_states(dir, &cols_shape(1), &bare, &[] as &[(Vec<i64>, i32)]);
    let (bare_nb, _) = two_states(dir, &pair_shape(), &bare_n, &[] as &[(Vec<i64>, i32)]);
    let out = |sym: u32, arity: usize, before, k: usize, counts: Option<usize>| crate::wave::Bind { sym, arity, before, after: None, out: Some(k), docs: None, counts };
    let binds = vec![
        crate::wave::Bind { sym: sym(dir, "edge"), arity: 2, before: e.0, after: e.1, out: None, docs: None, counts: None },
        crate::wave::Bind { sym: sym(dir, "label"), arity: 2, before: l.0, after: l.1, out: None, docs: None, counts: None },
        out(sym(dir, "lone"), 2, lone_b, 0, None),
        out(sym(dir, "bare"), 1, bare_b, 1, Some(4)),
        out(u32::MAX - 1, 2, bare_nb, 2, None),
    ];
    let shapes: Vec<Shape> = vec![pair_shape(), cols_shape(1), pair_shape()];
    let runs = shapes.iter().map(|s| Trace::new(s).expect("a trace").open(dir, 256)).collect();
    Cross { chains, binds, shapes: shapes.iter().map(|s| s.encode().expect("a shape")).collect(), runs, fix: None, round: 0, mode: None, phase: None, select: crate::wave::Select::ALL }
}

/// l0's `k_order(d, k) :- boot(p, k), doc(d, p, _)` over an edit of `boot` and of the document set (three files, one
/// edited, one gone): the document set's rows read through the blobs' rows.
fn order_rules(dir: &mut Directory) -> Cross {
    let cpu = Runner::new().expect("the CPU's runner");
    let mut blobs = crate::files::BlobRows::new();
    let atoms = crate::sym::Atoms::new(dir);
    let files = [("a.rerail", "a(1).\n"), ("b.rerail", "b(2).\n"), ("c.rerail", "c(3).\n"), ("b.rerail", "b(2).\nb(4).\n")];
    let mut rows = Vec::new();
    for (k, &(path, src)) in files.iter().enumerate() {
        let ids = crate::files::doc_of(&cpu, dir, &mut blobs, src).expect("a document");
        let (s, t) = (blobs.place_now(dir, &ids.source).unwrap().expect("housed"), blobs.place_now(dir, &ids.tape).unwrap().expect("housed"));
        let syms = crate::intern::intern(&cpu, dir, &mut blobs, atoms, s, t, path, path.strip_suffix(".rerail").unwrap_or(path)).expect("interned");
        blobs.commit(&cpu, dir).expect("the symbols' blob committed");
        let d = if k == 3 { 2 } else { k as i64 + 1 };
        rows.push(crate::l1::tape_row(d, atoms.find(dir, path).expect("a path's symbol"), 0, &ids, &syms).to_vec());
    }
    // l0's chains, its K-form read with the same atoms.
    let mut krows: [Vec<Vec<i64>>; crate::kform::RELATIONS.len()] = Default::default();
    {
        let ids = crate::files::doc_of(&cpu, dir, &mut blobs, crate::L0).expect("l0");
        let (s, t) = (blobs.place_now(dir, &ids.source).unwrap().expect("housed"), blobs.place_now(dir, &ids.tape).unwrap().expect("housed"));
        let syms = crate::intern::intern(&cpu, dir, &mut blobs, atoms, s, t, "bootstrap-l0.rerail", "bootstrap-l0").expect("interned");
        blobs.commit(&cpu, dir).expect("the symbols' blob committed");
        let mut tape = Trace::new(&crate::l1::tape_shape()).expect("the tape's trace").with_roll_up(RollUp::Never);
        let head = push_layer(&cpu, dir, &mut tape, &[(crate::l1::tape_row(9, 9, 0, &ids, &syms), 1)]).expect("the tape's row");
        let g = crate::contract::Global { block: atoms.0, count: u64::from(atoms.count(dir)) };
        let mut cx = crate::contract::Cx { ops: &cpu, dir, blobs: &blobs };
        for (r, got) in crate::contract::apply(&crate::l1::L1, &mut cx, &[(&tape, Some(head))], &[g]).expect("L1's K-form").into_iter().enumerate() {
            krows[r].extend(got);
        }
    }
    let mut heads = [None; crate::kform::RELATIONS.len()];
    for (k, rs) in krows.iter().enumerate().filter(|(_, rs)| !rs.is_empty()) {
        let mut t = Trace::new(&crate::kform::shape(k)).expect("a K-form trace");
        let pairs: Vec<(&[i64], i32)> = rs.iter().map(|r| (&r[..], 1)).collect();
        heads[k] = Some(push_layer(&cpu, dir, &mut t, &pairs).expect("a K-form layer"));
    }
    let chains = crate::chains::chains(&cpu, dir, &heads, atoms.0).expect("l0's chains");
    let path = |dir: &Directory, p: &str| atoms.find(dir, p).expect("a path's symbol");
    let boot_shape = {
        let mut s = Shape::run(vec![ColType::I32, ColType::I32], vec![0, 1], None);
        s.indexes = vec![rerail_blocks::layer::IndexSpec::Hash(vec![0]), rerail_blocks::layer::IndexSpec::Hash(vec![1])];
        s
    };
    let boot: Vec<Vec<i64>> = vec![vec![path(dir, "a.rerail"), 0], vec![path(dir, "b.rerail"), 1], vec![path(dir, "c.rerail"), 2]];
    let b = two_states(dir, &boot_shape, &boot, &[(vec![path(dir, "a.rerail"), 0], -1), (vec![path(dir, "a.rerail"), 5], 1)]);
    let d = two_states(dir, &crate::l1::tape_shape(), &rows[..3], &[(rows[1].clone(), -1), (rows[3].clone(), 1), (rows[2].clone(), -1)]);
    let order = vec![vec![1, 0], vec![2, 1], vec![3, 2]];
    let (order_b, _) = two_states(dir, &crate::kform::shape(7), &order, &[] as &[(Vec<i64>, i32)]);
    let counts_shape = {
        let mut s = crate::kform::shape(7);
        s.columns.push(ColType::I64);
        s.order.push(2);
        s
    };
    let order_n: Vec<Vec<i64>> = order.iter().map(|r| vec![r[0], r[1], 1]).collect();
    let (order_nb, _) = two_states(dir, &counts_shape, &order_n, &[] as &[(Vec<i64>, i32)]);
    let sym = |dir: &Directory, s: &str| atoms.find(dir, s).expect("a relation's name") as u32;
    let binds = vec![
        crate::wave::Bind { sym: sym(dir, "boot"), arity: 2, before: b.0, after: b.1, out: None, docs: None, counts: None },
        crate::wave::Bind { sym: sym(dir, "doc"), arity: crate::l1::TAPE_ARITY, before: d.0, after: d.1, out: None, docs: blobs.head(), counts: None },
        crate::wave::Bind { sym: sym(dir, "k_order"), arity: 2, before: order_b, after: None, out: Some(0), docs: None, counts: Some(3) },
        crate::wave::Bind { sym: u32::MAX - 1, arity: 3, before: order_nb, after: None, out: Some(1), docs: None, counts: None },
    ];
    let runs = vec![Trace::new(&crate::kform::shape(7)).expect("a trace").open(dir, 256), Trace::new(&counts_shape).expect("a trace").open(dir, 256)];
    Cross { chains, binds, shapes: vec![crate::kform::shape(7).encode().expect("a shape"), counts_shape.encode().expect("a shape")], runs, fix: None, round: 0, mode: None, phase: None, select: crate::wave::Select::ALL }
}

/// A closure (Δfix's adds) over an edit that adds two edges to a path, its rounds' launches from round `round`: the path
/// `0 → 1 → 2 → 3` closed (each row its cold level, its path's length), then `3 → 4` and `4 → 5` added.
fn closure_at(dir: &mut Directory, round: u32) -> Cross {
    let p = kform_of(dir, &[("reach.rerail", "reach(x, y) :- edge(x, y).\nreach(x, z) :- reach(x, y), edge(y, z).\n")]);
    let cpu = Runner::new().expect("the CPU's runner");
    let chains = crate::chains::chains(&cpu, dir, &p.heads, p.atoms).expect("the rules' chains");
    let sym = |dir: &Directory, s: &str| crate::sym::Atoms(p.atoms).find(dir, s).expect("a relation's name") as u32;
    let edge: Vec<Vec<i64>> = [[0, 1], [1, 2], [2, 3]].iter().map(|r| r.to_vec()).collect();
    let reach: Vec<Vec<i64>> = [[0, 1, 1], [1, 2, 1], [2, 3, 1], [0, 2, 2], [1, 3, 2], [0, 3, 3]].iter().map(|r| r.to_vec()).collect();
    let levelled = {
        let mut s = Shape::run(vec![ColType::I64, ColType::I64, ColType::I32], vec![0, 1, 2], None);
        s.levels = true;
        s.indexes = vec![rerail_blocks::layer::IndexSpec::Hash(vec![0]), rerail_blocks::layer::IndexSpec::Hash(vec![1])];
        s
    };
    let e = two_states(dir, &pair_shape(), &edge, &[(vec![3, 4], 1), (vec![4, 5], 1)]);
    let (reach_b, _) = two_states(dir, &levelled, &reach, &[] as &[(Vec<i64>, i32)]);
    let binds = vec![
        crate::wave::Bind { sym: sym(dir, "edge"), arity: 2, before: e.0, after: e.1, out: None, docs: None, counts: None },
        crate::wave::Bind { sym: sym(dir, "reach"), arity: 3, before: reach_b, after: None, out: Some(0), docs: None, counts: None },
    ];
    let runs = vec![Trace::new(&levelled).expect("a trace").open(dir, 256)];
    Cross { chains, binds, shapes: vec![levelled.encode().expect("a shape")], runs, fix: Some(0), round, mode: None, phase: None, select: crate::wave::Select::ALL }
}

/// A closure (Δfix's removal, 0364) over an edit that removes an edge, its launches of mode `mode` in phase `phase`
/// from round `round`: the edges `0 → 1 → 2 → 3`, `0 → 4 → 3`, `6 → 4` and `6 → 7 → 3` closed (each row its cold level),
/// then `4 → 3` removed. `reach(4, 3)` goes (round 2, level 1); `reach(6, 3)` (level 2) is kept, through 7;
/// `reach(0, 3)` (level 2, through 4) is derived at level 3 alone, through `reach(0, 2)`, a row at its level that is no
/// candidate: it rises (round 3).
fn removal_at(dir: &mut Directory, mode: u32, phase: u32) -> Cross {
    removal_on(dir, &RISE_EDGE, &RISE_ABOVE, mode, phase, 1)
}

/// `removal_at`'s edges, and its closure's rows past them.
const RISE_EDGE: [[i64; 2]; 8] = [[0, 1], [1, 2], [2, 3], [0, 4], [4, 3], [6, 4], [6, 7], [7, 3]];
const RISE_ABOVE: [[i64; 3]; 4] = [[0, 2, 2], [1, 3, 2], [0, 3, 2], [6, 3, 2]];

/// `removal_at`'s closure with `2 → 3` through 5 (`2 → 5 → 3`): `reach(0, 3)`'s other derivation is at level 4, through
/// `reach(0, 5)`, so it goes for now in the removal and comes back in the adds' first round.
fn back_at(dir: &mut Directory, mode: u32, phase: u32) -> Cross {
    let edge = [[0, 1], [1, 2], [2, 5], [5, 3], [0, 4], [4, 3], [6, 4], [6, 7], [7, 3]];
    removal_on(dir, &edge, &[[0, 2, 2], [1, 5, 2], [2, 3, 2], [0, 3, 2], [6, 3, 2], [0, 5, 3], [1, 3, 3]], mode, phase, 1)
}

/// The closure `reach` over `edge`'s rows (each a `reach` row at level 1) and `above` (`reach`'s rows past them, each
/// its cold level), then `4 → 3` removed: its launches of mode `mode` in phase `phase` from round `round`.
fn removal_on(dir: &mut Directory, edge: &[[i64; 2]], above: &[[i64; 3]], mode: u32, phase: u32, round: u32) -> Cross {
    let p = kform_of(dir, &[("reach.rerail", "reach(x, y) :- edge(x, y).\nreach(x, z) :- reach(x, y), edge(y, z).\n")]);
    let cpu = Runner::new().expect("the CPU's runner");
    let chains = crate::chains::chains(&cpu, dir, &p.heads, p.atoms).expect("the rules' chains");
    let sym = |dir: &Directory, s: &str| crate::sym::Atoms(p.atoms).find(dir, s).expect("a relation's name") as u32;
    let reach: Vec<Vec<i64>> = edge.iter().map(|e| vec![e[0], e[1], 1]).chain(above.iter().map(|r| r.to_vec())).collect();
    let edge: Vec<Vec<i64>> = edge.iter().map(|r| r.to_vec()).collect();
    let levelled = {
        let mut s = Shape::run(vec![ColType::I64, ColType::I64, ColType::I32], vec![0, 1, 2], None);
        s.levels = true;
        s.indexes = vec![rerail_blocks::layer::IndexSpec::Hash(vec![0]), rerail_blocks::layer::IndexSpec::Hash(vec![1])];
        s
    };
    let e = two_states(dir, &pair_shape(), &edge, &[(vec![4, 3], -1)]);
    let (reach_b, _) = two_states(dir, &levelled, &reach, &[] as &[(Vec<i64>, i32)]);
    let binds = vec![
        crate::wave::Bind { sym: sym(dir, "edge"), arity: 2, before: e.0, after: e.1, out: None, docs: None, counts: None },
        crate::wave::Bind { sym: sym(dir, "reach"), arity: 3, before: reach_b, after: None, out: Some(0), docs: None, counts: None },
    ];
    let runs = vec![Trace::new(&levelled).expect("a trace").open(dir, 256)];
    Cross { chains, binds, shapes: vec![levelled.encode().expect("a shape")], runs, fix: Some(0), round, mode: Some(mode), phase: Some(phase), select: crate::wave::Select::ALL }
}

/// A levelled relation of two 64-bit columns, its level the third, indexed on each column.
fn levelled_pair() -> Shape {
    let mut s = Shape::run(vec![ColType::I64, ColType::I64, ColType::I32], vec![0, 1, 2], None);
    s.levels = true;
    s.indexes = vec![rerail_blocks::layer::IndexSpec::Hash(vec![0]), rerail_blocks::layer::IndexSpec::Hash(vec![1])];
    s
}

/// A non-linear closure (R10: its body reads the component twice) over an edit that adds two edges to a path, its
/// rounds' launches from round `round`: the path `0 → 1 → 2 → 3` closed (each row its cold level, one more than its
/// halves'), then `3 → 4` and `4 → 5` added. A round's join reads the run's rows by their pattern's index.
fn square_at(dir: &mut Directory, round: u32) -> Cross {
    let p = kform_of(dir, &[("square.rerail", "q(x, y) :- e(x, y).\nq(x, z) :- q(x, y), q(y, z).\n")]);
    let cpu = Runner::new().expect("the CPU's runner");
    let chains = crate::chains::chains(&cpu, dir, &p.heads, p.atoms).expect("the rules' chains");
    let sym = |dir: &Directory, s: &str| crate::sym::Atoms(p.atoms).find(dir, s).expect("a relation's name") as u32;
    let edge: Vec<Vec<i64>> = [[0, 1], [1, 2], [2, 3]].iter().map(|r| r.to_vec()).collect();
    let q: Vec<Vec<i64>> = [[0, 1, 1], [1, 2, 1], [2, 3, 1], [0, 2, 2], [1, 3, 2], [0, 3, 3]].iter().map(|r| r.to_vec()).collect();
    let e = two_states(dir, &pair_shape(), &edge, &[(vec![3, 4], 1), (vec![4, 5], 1)]);
    let (q_b, _) = two_states(dir, &levelled_pair(), &q, &[] as &[(Vec<i64>, i32)]);
    let binds = vec![
        crate::wave::Bind { sym: sym(dir, "e"), arity: 2, before: e.0, after: e.1, out: None, docs: None, counts: None },
        crate::wave::Bind { sym: sym(dir, "q"), arity: 3, before: q_b, after: None, out: Some(0), docs: None, counts: None },
    ];
    let runs = vec![Trace::new(&levelled_pair()).expect("a trace").open(dir, 256)];
    Cross { chains, binds, shapes: vec![levelled_pair().encode().expect("a shape")], runs, fix: Some(0), round, mode: None, phase: None, select: crate::wave::Select::ALL }
}

/// A non-linear closure's removal (R10): the path `0 → 1 → 2 → 3` closed, then `0 → 1` and `1 → 2` removed. Both go
/// in one round (level 1), and its terms lose `q(0, 2)` through the pair: the term whose source is `q(0, 1)` reads
/// `q(1, 2)`, gone in the same round, at its before state.
fn square_gone(dir: &mut Directory) -> Cross {
    let p = kform_of(dir, &[("square.rerail", "q(x, y) :- e(x, y).\nq(x, z) :- q(x, y), q(y, z).\n")]);
    let cpu = Runner::new().expect("the CPU's runner");
    let chains = crate::chains::chains(&cpu, dir, &p.heads, p.atoms).expect("the rules' chains");
    let sym = |dir: &Directory, s: &str| crate::sym::Atoms(p.atoms).find(dir, s).expect("a relation's name") as u32;
    let edge: Vec<Vec<i64>> = [[0, 1], [1, 2], [2, 3]].iter().map(|r| r.to_vec()).collect();
    let q: Vec<Vec<i64>> = [[0, 1, 1], [1, 2, 1], [2, 3, 1], [0, 2, 2], [1, 3, 2], [0, 3, 3]].iter().map(|r| r.to_vec()).collect();
    let e = two_states(dir, &pair_shape(), &edge, &[(vec![0, 1], -1), (vec![1, 2], -1)]);
    let (q_b, _) = two_states(dir, &levelled_pair(), &q, &[] as &[(Vec<i64>, i32)]);
    let binds = vec![
        crate::wave::Bind { sym: sym(dir, "e"), arity: 2, before: e.0, after: e.1, out: None, docs: None, counts: None },
        crate::wave::Bind { sym: sym(dir, "q"), arity: 3, before: q_b, after: None, out: Some(0), docs: None, counts: None },
    ];
    let runs = vec![Trace::new(&levelled_pair()).expect("a trace").open(dir, 256)];
    let (mode, phase) = (rerail_delta_twins::wave::MODE_TERMS, rerail_delta_twins::wave::PH_REMOVE);
    Cross { chains, binds, shapes: vec![levelled_pair().encode().expect("a shape")], runs, fix: Some(0), round: 2, mode: Some(mode), phase: Some(phase), select: crate::wave::Select::ALL }
}

/// Mutual recursion (R10: `q` reads `r`, `r` reads `q`, one component of two outputs) over an edit that adds `f(3, 4)`
/// and `e(4, 5)`: `e` `0 → 1`, `2 → 3` and `f` `1 → 2` closed (each row its cold level), its rounds' launches from
/// round `round`.
fn mutual_at(dir: &mut Directory, round: u32) -> Cross {
    let p = kform_of(dir, &[("mutual.rerail", "q(x, y) :- e(x, y).\nr(x, z) :- q(x, y), f(y, z).\nq(x, z) :- r(x, y), e(y, z).\n")]);
    let cpu = Runner::new().expect("the CPU's runner");
    let chains = crate::chains::chains(&cpu, dir, &p.heads, p.atoms).expect("the rules' chains");
    let sym = |dir: &Directory, s: &str| crate::sym::Atoms(p.atoms).find(dir, s).expect("a relation's name") as u32;
    let e_rows: Vec<Vec<i64>> = [[0, 1], [2, 3]].iter().map(|r| r.to_vec()).collect();
    let f_rows: Vec<Vec<i64>> = vec![vec![1, 2]];
    let q: Vec<Vec<i64>> = [[0, 1, 1], [2, 3, 1], [0, 3, 3]].iter().map(|r| r.to_vec()).collect();
    let r: Vec<Vec<i64>> = vec![vec![0, 2, 2]];
    let e = two_states(dir, &pair_shape(), &e_rows, &[(vec![4, 5], 1)]);
    let f = two_states(dir, &pair_shape(), &f_rows, &[(vec![3, 4], 1)]);
    let (q_b, _) = two_states(dir, &levelled_pair(), &q, &[] as &[(Vec<i64>, i32)]);
    let (r_b, _) = two_states(dir, &levelled_pair(), &r, &[] as &[(Vec<i64>, i32)]);
    let binds = vec![
        crate::wave::Bind { sym: sym(dir, "e"), arity: 2, before: e.0, after: e.1, out: None, docs: None, counts: None },
        crate::wave::Bind { sym: sym(dir, "f"), arity: 2, before: f.0, after: f.1, out: None, docs: None, counts: None },
        crate::wave::Bind { sym: sym(dir, "q"), arity: 3, before: q_b, after: None, out: Some(0), docs: None, counts: None },
        crate::wave::Bind { sym: sym(dir, "r"), arity: 3, before: r_b, after: None, out: Some(1), docs: None, counts: None },
    ];
    let runs = (0..2).map(|_| Trace::new(&levelled_pair()).expect("a trace").open(dir, 256)).collect();
    Cross { chains, binds, shapes: (0..2).map(|_| levelled_pair().encode().expect("a shape")).collect(), runs, fix: Some(0), round, mode: None, phase: None, select: crate::wave::Select::ALL }
}

fn square_r1(dir: &mut Directory) -> Cross {
    square_at(dir, 1)
}

fn square_r2(dir: &mut Directory) -> Cross {
    square_at(dir, 2)
}

fn mutual_r2(dir: &mut Directory) -> Cross {
    mutual_at(dir, 2)
}

fn removal_terms(dir: &mut Directory) -> Cross {
    removal_at(dir, rerail_delta_twins::wave::MODE_TERMS, rerail_delta_twins::wave::PH_REMOVE)
}

fn removal_check(dir: &mut Directory) -> Cross {
    removal_at(dir, rerail_delta_twins::wave::MODE_LEVEL, rerail_delta_twins::wave::PH_REMOVE)
}

fn readd_check(dir: &mut Directory) -> Cross {
    back_at(dir, rerail_delta_twins::wave::MODE_LEVEL, rerail_delta_twins::wave::PH_READD)
}

fn readd_terms(dir: &mut Directory) -> Cross {
    back_at(dir, rerail_delta_twins::wave::MODE_TERMS, rerail_delta_twins::wave::PH_READD)
}

/// `removal_at`'s round 3, where `reach(0, 3)` rises: its check (reading `reach(0, 2)`, at the level and no candidate),
/// and its terms (their source the round's −1s alone).
fn rise_check(dir: &mut Directory) -> Cross {
    removal_on(dir, &RISE_EDGE, &RISE_ABOVE, rerail_delta_twins::wave::MODE_LEVEL, rerail_delta_twins::wave::PH_REMOVE, 3)
}

fn rise_terms(dir: &mut Directory) -> Cross {
    removal_on(dir, &RISE_EDGE, &RISE_ABOVE, rerail_delta_twins::wave::MODE_TERMS, rerail_delta_twins::wave::PH_REMOVE, 3)
}

fn removal_recheck(dir: &mut Directory) -> Cross {
    removal_at(dir, rerail_delta_twins::wave::MODE_RECHECK, rerail_delta_twins::wave::PH_REMOVE)
}

fn closure_r1(dir: &mut Directory) -> Cross {
    closure_at(dir, 1)
}

fn closure_r2(dir: &mut Directory) -> Cross {
    closure_at(dir, 2)
}

macro_rules! cross_cases {
    ($($name:ident, $rules:ident, $sig:path;)*) => {$(
        /// The operation's launch with work, in a delta of `$rules`' rules.
        fn $name(dir: &mut Directory) -> Case {
            let x = $rules(dir);
            cross_launch(dir, &$sig, x)
        }
    )*};
}
// `k_order` is a counted head: its delta has no recheck, so no `semi` and no `retract` (the four rules' `link` and
// `starts` have both).
cross_cases! {
    wave_seed_two, two_rules, crate::wave::SEED;
    wave_seed_order, order_rules, crate::wave::SEED;
    wave_source_two, two_rules, crate::wave::SOURCE;
    wave_source_order, order_rules, crate::wave::SOURCE;
    wave_join_two, two_rules, crate::wave::JOIN;
    wave_join_order, order_rules, crate::wave::JOIN;
    wave_join_heavy, heavy_rules, crate::wave::JOIN;
    wave_join_cross, cross_rules, crate::wave::JOIN;
    wave_join_range, range_rules, crate::wave::JOIN;
    wave_join_range_turned, range_turned_rules, crate::wave::JOIN;
    wave_semi_two, two_rules, crate::wave::SEMI;
    wave_filter_two, two_rules, crate::wave::FILTER;
    wave_filter_order, order_rules, crate::wave::FILTER;
    wave_head_two, two_rules, crate::wave::HEAD;
    wave_head_order, order_rules, crate::wave::HEAD;
    wave_retract_two, two_rules, crate::wave::RETRACT;
    wave_source_neg, neg_rules, crate::wave::SOURCE;
    wave_semi_neg, neg_rules, crate::wave::SEMI;
    wave_head_neg, neg_rules, crate::wave::HEAD;
    wave_retract_neg, neg_rules, crate::wave::RETRACT;
    wave_seed_fix, closure_r2, crate::wave::SEED;
    wave_source_fix, closure_r2, crate::wave::SOURCE;
    wave_join_fix, closure_r2, crate::wave::JOIN;
    wave_filter_fix, closure_r2, crate::wave::FILTER;
    wave_head_fix1, closure_r1, crate::wave::HEAD;
    wave_head_fix2, closure_r2, crate::wave::HEAD;
    wave_gate_fix1, closure_r1, crate::wave::GATE;
    wave_gate_fix2, closure_r2, crate::wave::GATE;
    wave_head_remove, removal_terms, crate::wave::HEAD;
    wave_gate_remove_terms, removal_terms, crate::wave::GATE;
    wave_gate_recheck, removal_recheck, crate::wave::GATE;
    wave_gate_remove, removal_check, crate::wave::GATE;
    wave_seed_remove, removal_check, crate::wave::SEED;
    wave_source_remove, removal_check, crate::wave::SOURCE;
    wave_join_remove, removal_check, crate::wave::JOIN;
    wave_head_check, removal_check, crate::wave::HEAD;
    wave_retract_remove, removal_check, crate::wave::RETRACT;
    wave_gate_readd, readd_check, crate::wave::GATE;
    wave_join_readd, readd_check, crate::wave::JOIN;
    wave_head_readd, readd_check, crate::wave::HEAD;
    wave_retract_readd, readd_check, crate::wave::RETRACT;
    wave_source_readd, readd_terms, crate::wave::SOURCE;
    wave_join_rise, rise_check, crate::wave::JOIN;
    wave_retract_rise, rise_check, crate::wave::RETRACT;
    wave_source_rise, rise_terms, crate::wave::SOURCE;
    wave_head_square1, square_r1, crate::wave::HEAD;
    wave_gate_square2, square_r2, crate::wave::GATE;
    wave_seed_square, square_r2, crate::wave::SEED;
    wave_join_square, square_r2, crate::wave::JOIN;
    wave_head_square2, square_r2, crate::wave::HEAD;
    wave_join_mutual, mutual_r2, crate::wave::JOIN;
    wave_head_mutual, mutual_r2, crate::wave::HEAD;
    wave_join_square_gone, square_gone, crate::wave::JOIN;
    wave_head_square_gone, square_gone, crate::wave::HEAD;
    wave_seed_agg, agg_own, crate::wave::SEED;
    wave_source_agg, agg_own, crate::wave::SOURCE;
    wave_join_agg, agg_own, crate::wave::JOIN;
    wave_semi_agg, agg_own, crate::wave::SEMI;
    wave_semi_agg_recheck, agg_own_recheck, crate::wave::SEMI;
    wave_head_agg, agg_own, crate::wave::HEAD;
    wave_source_contexts, agg_contexts, crate::wave::SOURCE;
    wave_source_bodies, agg_bodies, crate::wave::SOURCE;
    wave_head_groups, group_rules, crate::wave::HEAD;
    wave_seed_build, window_build, crate::wave::SEED;
    wave_head_build, window_build, crate::wave::HEAD;
    wave_head_window, window_terms, crate::wave::HEAD;
    wave_head_window_rederive, window_lost, crate::wave::HEAD;
    wave_seed_rederive, window_rederive, crate::wave::SEED;
    wave_source_rederive, window_rederive, crate::wave::SOURCE;
    wave_join_rederive, window_rederive, crate::wave::JOIN;
    wave_head_rederive, window_rederive, crate::wave::HEAD;
}

/// A rank (R14, S5) in its rank form, a cold run's two passes: `r(g, j, n) :- k(g, j), n = count : { e(g, i, _), i <
/// j }`. Its rank chain's (`part` PART_BODY, `Pass::Cold`): `e` in, `K(g, i, _)` out (the `_` a column of its own, so
/// `e`'s two rows that differ there are two). Its count chain's (PART_RANK, `Pass::Ranks`): `C(g, j)` and `K`'s folded
/// layer in (group 1's keys tied at 1, group 2's one key, group 3 none), `G(g, j, n)` out (a context row whose count
/// is 0, none).
fn rank_rules(dir: &mut Directory, part: u32) -> Cross {
    use rerail_delta_twins::chains as ct;
    let p = kform_of(dir, &[("rank.rerail", "r(g, j, n) :- k(g, j), n = count : { e(g, i, _), i < j }.\n")]);
    let cpu = Runner::new().expect("the CPU's runner");
    let chains = crate::chains::chains(&cpu, dir, &p.heads, p.atoms).expect("the rules' chains");
    let e_rows: Vec<Vec<i64>> = [[1, 1, 0], [1, 1, 1], [1, 3, 0], [1, 5, 2], [2, 2, 0]].iter().map(|r| r.to_vec()).collect();
    let (c, kr, g) = (ct::agg_rel(0, 0, ct::AGG_C), ct::agg_rel(0, 0, ct::AGG_K), ct::agg_rel(0, 0, ct::AGG_G));
    let three = crate::wave::scratch_shape(3);
    let binds = if part == ct::PART_BODY {
        let e = crate::sym::Atoms(p.atoms).find(dir, "e").expect("a relation's name") as u32;
        let (rows, _) = two_states(dir, &three, &e_rows, &[] as &[(Vec<i64>, i32)]);
        vec![
            crate::wave::Bind { sym: e, arity: 3, before: None, after: rows, out: None, docs: None, counts: None },
            crate::wave::Bind { sym: kr, arity: 3, before: None, after: None, out: Some(0), docs: None, counts: None },
        ]
    } else {
        let ctx: Vec<Vec<i64>> = [[1, 0], [1, 1], [1, 2], [1, 4], [1, 6], [2, 2], [2, 3], [3, 1]].iter().map(|r| r.to_vec()).collect();
        let (crows, _) = two_states(dir, &crate::wave::scratch_shape(2), &ctx, &[] as &[(Vec<i64>, i32)]);
        let (krows, _) = two_states(dir, &three, &e_rows, &[] as &[(Vec<i64>, i32)]);
        vec![
            crate::wave::Bind { sym: c, arity: 2, before: None, after: crows, out: None, docs: None, counts: None },
            crate::wave::Bind { sym: kr, arity: 3, before: None, after: krows, out: None, docs: None, counts: None },
            crate::wave::Bind { sym: g, arity: 3, before: None, after: None, out: Some(0), docs: None, counts: None },
        ]
    };
    let runs = vec![Trace::new(&three).expect("a trace").open(dir, 256)];
    let select = crate::wave::Select { stratum: None, part };
    Cross { chains, binds, shapes: vec![three.encode().expect("a shape")], runs, fix: None, round: 0, mode: None, phase: None, select }
}

macro_rules! rank_cases {
    ($($name:ident, $part:ident, $pass:ident, $sig:path;)*) => {$(
        /// The operation's launch in a cold run's pass of a rank's rank form (R14, S5).
        fn $name(dir: &mut Directory) -> Case {
            let x = rank_rules(dir, rerail_delta_twins::chains::$part);
            cross_launch_in(dir, &$sig, x, crate::wave::Pass::$pass)
        }
    )*};
}
rank_cases! {
    wave_seed_rank_body, PART_BODY, Cold, crate::wave::SEED;
    wave_source_rank_body, PART_BODY, Cold, crate::wave::SOURCE;
    wave_head_rank_body, PART_BODY, Cold, crate::wave::HEAD;
    wave_seed_ranks, PART_RANK, Ranks, crate::wave::SEED;
    wave_source_ranks, PART_RANK, Ranks, crate::wave::SOURCE;
    wave_semi_ranks, PART_RANK, Ranks, crate::wave::SEMI;
    wave_head_ranks, PART_RANK, Ranks, crate::wave::HEAD;
}

/// A `min` and a `max` over `b`, their bodies' stage (R14, S4c), each window's room 2: `b` before holds group 1's
/// values 5 to 8 (two past each window), group 2's 1 and 2 and group 3's 4; `edit` its change. The `G`s bound as
/// outputs, their before states each group's extreme; the pass of mode `mode` the case's.
fn window_rules(dir: &mut Directory, edit: &[(Vec<i64>, i32)], mode: u32) -> Cross {
    let p = kform_of(dir, &[("window.rerail", "p(x, m) :- a(x), m = min y : { b(x, y) }.\nq(x, t) :- a(x), t = max y : { b(x, y) }.\n")]);
    let cpu = Runner::new().expect("the CPU's runner");
    let chains = crate::chains::chains(&cpu, dir, &p.heads, p.atoms).expect("the rules' chains");
    {
        use rerail_delta_twins::chains as ct;
        let b = dir.block(chains.block).expect("the chain block");
        let mut w = rerail_blocks::region::pin_block(&b, "the chain block", true).expect("a write pin");
        let bytes = w.bytes_mut().expect("a write pin");
        for item in 0..2 {
            ct::set_agg_word(bytes, item, 0, ct::AR_CAP0, 2);
        }
    }
    let sym = |dir: &Directory, s: &str| crate::sym::Atoms(p.atoms).find(dir, s).expect("a relation's name") as u32;
    let b = two_states(dir, &pair_shape(), &[vec![1, 5], vec![1, 6], vec![1, 7], vec![1, 8], vec![2, 1], vec![2, 2], vec![3, 4]], edit);
    let (g0, _) = two_states(dir, &pair_shape(), &[vec![1, 5], vec![2, 1], vec![3, 4]], &[] as &[(Vec<i64>, i32)]);
    let (g1, _) = two_states(dir, &pair_shape(), &[vec![1, 8], vec![2, 2], vec![3, 4]], &[] as &[(Vec<i64>, i32)]);
    let agg = |item: usize| rerail_delta_twins::chains::agg_rel(item, 0, rerail_delta_twins::chains::AGG_G);
    let binds = vec![
        crate::wave::Bind { sym: sym(dir, "b"), arity: 2, before: b.0, after: b.1, out: None, docs: None, counts: None },
        crate::wave::Bind { sym: agg(0), arity: 2, before: g0, after: None, out: Some(0), docs: None, counts: None },
        crate::wave::Bind { sym: agg(1), arity: 2, before: g1, after: None, out: Some(1), docs: None, counts: None },
    ];
    let shapes = [pair_shape(), pair_shape()];
    let runs = shapes.iter().map(|s| Trace::new(s).expect("a trace").open(dir, 256)).collect();
    let select = crate::wave::Select { stratum: None, part: rerail_delta_twins::chains::PART_BODY };
    Cross { chains, binds, shapes: shapes.iter().map(|s| s.encode().expect("a shape")).collect(), runs, fix: None, round: 0, mode: Some(mode), phase: None, select }
}

/// `window_rules`' edit: group 1's extreme (`min`'s) taken away and a value past both windows added, group 3 emptied,
/// group 2 given a new extreme (`min`'s; past `max`'s window), group 4 started.
const WINDOW_EDIT: [(i64, i64, i32); 5] = [(1, 5, -1), (3, 4, -1), (2, 0, 1), (1, 9, 1), (4, 3, 1)];

fn window_edit(e: &[(i64, i64, i32)]) -> Vec<(Vec<i64>, i32)> {
    e.iter().map(|&(x, y, s)| (vec![x, y], s)).collect()
}

/// The rebuild (`MODE_BUILD`): the windows made from the before states in the cache, no row written.
fn window_build(dir: &mut Directory) -> Cross {
    window_rules(dir, &window_edit(&WINDOW_EDIT), rerail_delta_twins::wave::MODE_BUILD)
}

/// The delta's terms over the windows the rebuild made.
fn window_terms(dir: &mut Directory) -> Cross {
    window_rules(dir, &window_edit(&WINDOW_EDIT), rerail_delta_twins::wave::MODE_TERMS)
}

/// Group 1's `min` window emptied with two values past it (its 5 and 6 taken away): its terms make it a rederive
/// candidate; `max`'s loses two values past its window.
fn window_lost(dir: &mut Directory) -> Cross {
    window_rules(dir, &window_edit(&[(1, 5, -1), (1, 6, -1)]), rerail_delta_twins::wave::MODE_TERMS)
}

/// `window_lost`'s rederive pass: the seeded body chain given group 1's `G` row before, its group built again at room 4.
fn window_rederive(dir: &mut Directory) -> Cross {
    window_rules(dir, &window_edit(&[(1, 5, -1), (1, 6, -1)]), rerail_delta_twins::wave::MODE_REDERIVE)
}

/// A `count` and a `sum` over `b`, their bodies' stage (R14, S4: `group`), both `G`s bound as outputs. `b`'s edit
/// empties group 2, starts group 4, moves group 1, and empties group 3, whose `sum` was 0 with a row (no row of its
/// `G`) and whose `count` was 1.
fn group_rules(dir: &mut Directory) -> Cross {
    let p = kform_of(dir, &[("group.rerail", "p(x, n) :- a(x), n = count : { b(x, y) }.\nq(x, t) :- a(x), t = sum y : { b(x, y) }.\n")]);
    let cpu = Runner::new().expect("the CPU's runner");
    let chains = crate::chains::chains(&cpu, dir, &p.heads, p.atoms).expect("the rules' chains");
    let sym = |dir: &Directory, s: &str| crate::sym::Atoms(p.atoms).find(dir, s).expect("a relation's name") as u32;
    let b = two_states(dir, &pair_shape(), &[vec![1, 1], vec![1, 2], vec![2, 3], vec![3, 0]], &[(vec![2, 3], -1), (vec![4, 5], 1), (vec![1, 4], 1), (vec![3, 0], -1)]);
    let (g0, _) = two_states(dir, &pair_shape(), &[vec![1, 2], vec![2, 1], vec![3, 1]], &[] as &[(Vec<i64>, i32)]);
    let (g1, _) = two_states(dir, &pair_shape(), &[vec![1, 3], vec![2, 3]], &[] as &[(Vec<i64>, i32)]);
    let agg = |item: usize| rerail_delta_twins::chains::agg_rel(item, 0, rerail_delta_twins::chains::AGG_G);
    let binds = vec![
        crate::wave::Bind { sym: sym(dir, "b"), arity: 2, before: b.0, after: b.1, out: None, docs: None, counts: None },
        crate::wave::Bind { sym: agg(0), arity: 2, before: g0, after: None, out: Some(0), docs: None, counts: None },
        crate::wave::Bind { sym: agg(1), arity: 2, before: g1, after: None, out: Some(1), docs: None, counts: None },
    ];
    let shapes = [pair_shape(), pair_shape()];
    let runs = shapes.iter().map(|s| Trace::new(s).expect("a trace").open(dir, 256)).collect();
    let select = crate::wave::Select { stratum: None, part: rerail_delta_twins::chains::PART_BODY };
    Cross { chains, binds, shapes: shapes.iter().map(|s| s.encode().expect("a shape")).collect(), runs, fix: None, round: 0, mode: None, phase: None, select }
}

/// `p(x, n) :- a(x), n = count : { b(x, y) }.`'s own stage (R14, S4): `a` and its `count`'s `G` bound, `p` out. `a`
/// gains 4 (a key `G` has no row of: its empty cell) and loses 3; `G`'s group 1 empties (its empty cell's change
/// appears beside its row's), group 2 fills (its empty cell's goes), group 3's value changes (no empty cell). `p`'s
/// before state is its rows over the before states, `(2, 0)` among them (the empty cell's), so its recheck tests it.
fn agg_own(dir: &mut Directory) -> Cross {
    let p = kform_of(dir, &[("agg.rerail", "p(x, n) :- a(x), n = count : { b(x, y) }.\n")]);
    let cpu = Runner::new().expect("the CPU's runner");
    let chains = crate::chains::chains(&cpu, dir, &p.heads, p.atoms).expect("the rules' chains");
    let sym = |dir: &Directory, s: &str| crate::sym::Atoms(p.atoms).find(dir, s).expect("a relation's name") as u32;
    let ea = two_states(dir, &cols_shape(1), &[vec![1], vec![2], vec![3]], &[(vec![4], 1), (vec![3], -1)]);
    let eg = two_states(dir, &pair_shape(), &[vec![1, 2], vec![3, 1]], &[(vec![1, 2], -1), (vec![2, 5], 1), (vec![3, 1], -1), (vec![3, 4], 1)]);
    let (p_before, _) = two_states(dir, &cols_shape(2), &[vec![1, 2], vec![2, 0], vec![3, 1]], &[] as &[(Vec<i64>, i32)]);
    let g = rerail_delta_twins::chains::agg_rel(0, 0, rerail_delta_twins::chains::AGG_G);
    let input = |sym: u32, arity: usize, (before, after): (Option<crate::dir::BlockId>, Option<crate::dir::BlockId>)| crate::wave::Bind { sym, arity, before, after, out: None, docs: None, counts: None };
    let binds = vec![input(sym(dir, "a"), 1, ea), input(g, 2, eg), crate::wave::Bind { sym: sym(dir, "p"), arity: 2, before: p_before, after: None, out: Some(0), docs: None, counts: None }];
    let shapes = [cols_shape(2)];
    let runs = shapes.iter().map(|s| Trace::new(s).expect("a trace").open(dir, 256)).collect();
    Cross { chains, binds, shapes: shapes.iter().map(|s| s.encode().expect("a shape")).collect(), runs, fix: None, round: 0, mode: None, phase: None, select: crate::wave::Select::ALL }
}

/// `agg_own`'s delta in its recheck: a gone row of `p` tested against `G` with its empty cell.
fn agg_own_recheck(dir: &mut Directory) -> Cross {
    Cross { mode: Some(rerail_delta_twins::wave::MODE_RECHECK), ..agg_own(dir) }
}

/// `agg_rules`' contexts' stage (R14, S4): the context's chains alone, of all the rules' chains seeded.
fn agg_contexts(dir: &mut Directory) -> Cross {
    Cross { select: crate::wave::Select { stratum: None, part: rerail_delta_twins::chains::PART_CONTEXT }, ..agg_rules(dir) }
}

/// `agg_rules`' bodies' stage (R14, S4): the bodies' chains alone.
fn agg_bodies(dir: &mut Directory) -> Cross {
    Cross { select: crate::wave::Select { stratum: None, part: rerail_delta_twins::chains::PART_BODY }, ..agg_rules(dir) }
}

/// A five-line `.rerail` file: facts, a rule, a negation, a comparison and a string.
const FIVE_LINES: &str = "e(1, 2).\ne(2, 3).\np(x, z) :- e(x, y), e(y, z).\nq(x) :- e(x, _), !p(x, _).\nr(x) :- e(x, y), x < y, s(\"a\").\n";

macro_rules! wave_cases {
    ($($l0:ident, $five:ident, $sig:path;)*) => {$(
        /// The operation's launch with work, over l0's tape.
        fn $l0(dir: &mut Directory) -> Case {
            wave_launch(dir, &$sig, &[("bootstrap-l0.rerail", crate::L0)])
        }
        /// The operation's launch with work, over a five-line file.
        fn $five(dir: &mut Directory) -> Case {
            wave_launch(dir, &$sig, &[("five.rerail", FIVE_LINES)])
        }
    )*};
}
wave_cases! {
    wave_seed_l0, wave_seed_five, crate::wave::SEED;
    wave_source_l0, wave_source_five, crate::wave::SOURCE;
    wave_join_l0, wave_join_five, crate::wave::JOIN;
    wave_semi_l0, wave_semi_five, crate::wave::SEMI;
    wave_filter_l0, wave_filter_five, crate::wave::FILTER;
    wave_head_l0, wave_head_five, crate::wave::HEAD;
}

/// `consolidate`'s launch over the run of `pairs` on `t`, as `Trace::commit` makes it: the runs, the new layer's block
/// over the head, control, and the scratch slot.
fn consolidate_launch(dir: &mut Directory, t: &Trace, pairs: &[(Vec<i64>, i32)]) -> Case {
    let pat = dir.make(kind::CONTROL, 8);
    consolidate_launch_with(dir, t, pairs, (pat, 0))
}

/// A patterns' table as a chain block holds it (`CH_PCAP_AT`, `CH_PTABLE_AT`, its entries; the words a fold's `spec`
/// reads), its entries relation `sym`'s bound columns `masks` of arity 3, and relation `sym + 1`'s second column (a
/// pattern no fold of `sym` reads), past an empty entry.
fn patterns_block(dir: &mut Directory, sym: u32, masks: &[u32]) -> crate::dir::BlockId {
    let words: Vec<u32> = masks.iter().map(|&m| 3 | m << 16).collect();
    patterns_block_of(dir, sym, &words)
}

/// `patterns_block` of whole pattern words (an arity, a range's column plus one a byte up, the bound columns two bytes
/// up: `chains::patterns`).
fn patterns_block_of(dir: &mut Directory, sym: u32, words: &[u32]) -> crate::dir::BlockId {
    use rerail_delta_twins::chains::{CH_PCAP_AT, CH_PTABLE_AT};
    let (pcap, ptable) = (8usize, rerail_delta_twins::chains::CH_LSYMS_AT);
    let id = dir.make(kind::CONTROL, ptable + 8 * pcap - BODY_AT);
    let b = dir.block(id).expect("just made");
    let mut w = pin_block(&b, "a patterns' table", true).expect("a write pin");
    let bytes = w.bytes_mut().expect("a write pin");
    set_word::<u32>(bytes, CH_PCAP_AT, pcap as u32);
    set_word::<u32>(bytes, CH_PTABLE_AT, ptable as u32);
    let mut entries: Vec<(u32, u32)> = vec![(0, 0), (sym + 1, 3 | 2 << 16)];
    entries.extend(words.iter().map(|&w| (sym, w)));
    entries.resize(pcap, (0, 0));
    for (e, (r, am)) in entries.into_iter().enumerate() {
        set_word::<u32>(bytes, ptable + 8 * e, r);
        set_word::<u32>(bytes, ptable + 8 * e + 4, am);
    }
    id
}

/// `orders_shape`'s relation in a patterns' table: its second and third columns (an order [1, 2]), its third (an
/// order [2]), its second (led by [1, 2]: none) and its first (led by the canonical order: none). The shape's own
/// orders replaced by these, its hashed index and filter kept.
const ORDERS_SYM: u32 = 41;
const ORDERS_MASKS: [u32; 4] = [0b010, 0b110, 0b001, 0b100];

/// A layer of `orders_shape` over two, its sorted orders the patterns' table's (the *Priced Chain Orders* page, §5).
fn consolidate_patterns_case(dir: &mut Directory) -> Case {
    let t = trace_of(dir, orders_shape(), &order_layers());
    let pairs: Vec<(Vec<i64>, i32)> = (0..30).map(|i| (order_row(i * 7 + 3), -1)).chain((500..700).map(|i| (order_row(i), 1))).collect();
    let pat = patterns_block(dir, ORDERS_SYM, &ORDERS_MASKS);
    consolidate_launch_with(dir, &t, &pairs, (pat, ORDERS_SYM))
}

/// `orders_shape`'s relation's range probes in a patterns' table (R14), each key its bound columns then its range's:
/// [2, 1], [1, 2], [2] and [0, 1] (led by the canonical order: none).
const RANGE_PATTERNS: [u32; 4] = [3 | 2 << 8 | 0b100 << 16, 3 | 3 << 8 | 0b010 << 16, 3 | 3 << 8, 3 | 2 << 8 | 0b001 << 16];

/// A layer of `orders_shape` over two, its sorted orders a table's range probes'.
fn consolidate_range_patterns_case(dir: &mut Directory) -> Case {
    let t = trace_of(dir, orders_shape(), &order_layers());
    let pairs: Vec<(Vec<i64>, i32)> = (0..30).map(|i| (order_row(i * 7 + 3), -1)).chain((500..700).map(|i| (order_row(i), 1))).collect();
    let pat = patterns_block_of(dir, ORDERS_SYM, &RANGE_PATTERNS);
    consolidate_launch_with(dir, &t, &pairs, (pat, ORDERS_SYM))
}

/// A table asking three sorted orders beside the hashed index and filter: past `MAX_IX`, refused (`REFUSED_INDEXES`).
fn consolidate_indexes_refused_case(dir: &mut Directory) -> Case {
    let t = trace_of(dir, orders_shape(), &order_layers());
    let pairs: Vec<(Vec<i64>, i32)> = (500..520).map(|i| (order_row(i), 1)).collect();
    let pat = patterns_block(dir, ORDERS_SYM, &[0b110, 0b101, 0b100]);
    consolidate_launch_with(dir, &t, &pairs, (pat, ORDERS_SYM))
}

/// `consolidate_launch` with the patterns' table slot `pat` and its relation.
fn consolidate_launch_with(dir: &mut Directory, t: &Trace, pairs: &[(Vec<i64>, i32)], (pat, sym): (crate::dir::BlockId, u32)) -> Case {
    let runs = given_runs(dir, t.shape(), pairs);
    let n = pairs.len();
    let out = dir.make_placed(t.shape().placement, kind::FACTS, rerail_delta_twins::trace::out_bytes(n), rerail_blocks::layer::layer_room(t.shape(), n)).expect("a layer's block");
    if let Some(h) = t.head() {
        dir.refer(out, h, BODY_AT).expect("the layer below referred to");
    }
    let ctl = dir.make(kind::CONTROL, rerail_delta_twins::trace::CONTROL_BYTES);
    let scratch = crate::trace::scratch_slot(dir, n);
    let below = t.head().map_or(NONE, |h| h.0);
    Case { slots: vec![runs, out, ctl, scratch, pat], params: params(rerail_delta_twins::trace::ConsolidateP { below, below_at: BODY_AT as u32, sym }) }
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

/// A shape of two orders beside a hashed index and a Bloom filter (AD-005): one order by its second column with fences
/// and prints (its keys' rows crossing fences), one by its third and second with prints alone; the filter on its
/// second and third (a key's digest); its rows (`order_row`) over two layers.
fn orders_shape() -> Shape {
    use rerail_blocks::layer::IndexSpec;
    let mut s = Shape::run(vec![ColType::I32, ColType::I64, ColType::I32], vec![0, 1, 2], Some(0));
    s.indexes = vec![IndexSpec::Order { key: vec![1], fences: true, prints: true }, IndexSpec::Order { key: vec![2, 1], fences: false, prints: true }, IndexSpec::Hash(vec![2]), IndexSpec::Bloom(vec![1, 2])];
    s
}

/// Row `i` of `orders_shape`: five partitions, a value three rows share, one of eleven.
fn order_row(i: i64) -> Vec<i64> {
    vec![i % 5, i / 3, i % 11]
}

/// `orders_shape`'s layers: 400 rows, then 50 of them killed and 100 added.
fn order_layers() -> [Vec<(Vec<i64>, i32)>; 2] {
    let first = (0..400).map(|i| (order_row(i), 1)).collect();
    let second = (0..50).map(|i| (order_row(i * 7), -1)).chain((400..500).map(|i| (order_row(i), 1))).collect();
    [first, second]
}

/// A layer of `orders_shape` over two: its orders written as the twin's, their ids, fences and prints.
fn consolidate_orders_case(dir: &mut Directory) -> Case {
    let t = trace_of(dir, orders_shape(), &order_layers());
    let pairs: Vec<(Vec<i64>, i32)> = (0..30).map(|i| (order_row(i * 7 + 3), -1)).chain((500..700).map(|i| (order_row(i), 1))).collect();
    consolidate_launch(dir, &t, &pairs)
}

/// A shape of levels (0364): a partition, a key, its level (the last column, last in the order).
fn levels_shape() -> Shape {
    let mut s = Shape::run(vec![ColType::I32, ColType::I64, ColType::I32], vec![0, 1, 2], Some(0));
    s.levels = true;
    s
}

/// `levels_shape`'s layers: 300 keys at level 0, then 100 of them rewritten to level 2 (a kill and an add each).
fn level_layers() -> [Vec<(Vec<i64>, i32)>; 2] {
    let first = (0..300).map(|k| (vec![k % 5, k, 0], 1)).collect();
    let second = (0..100).flat_map(|k| [(vec![k % 5, k, 0], -1), (vec![k % 5, k, 2], 1)]).collect();
    [first, second]
}

/// Rewrites and new keys, each leaving its key at one level: taken, as the twin takes them.
fn consolidate_levels_case(dir: &mut Directory) -> Case {
    let t = trace_of(dir, levels_shape(), &level_layers());
    let pairs: Vec<(Vec<i64>, i32)> = (100..160)
        .flat_map(|k| [(vec![k % 5, k, 0], -1), (vec![k % 5, k, 1], 1)])
        .chain((0..30).flat_map(|k| [(vec![k % 5, k, 2], -1), (vec![k % 5, k, 3], 1)]))
        .chain((900..940).map(|k| (vec![k % 5, k, 1], 1)))
        .collect();
    consolidate_launch(dir, &t, &pairs)
}

/// Among rewrites, a second level of a live key (the old one not killed), and two levels of a new key in one run:
/// refused (`REFUSED_LEVELS`).
fn consolidate_levels_refused_case(dir: &mut Directory) -> Case {
    let t = trace_of(dir, levels_shape(), &level_layers());
    let pairs: Vec<(Vec<i64>, i32)> = (100..160)
        .flat_map(|k| [(vec![k % 5, k, 0], -1), (vec![k % 5, k, 1], 1)])
        .chain([(vec![1, 201, 4], 1), (vec![2, 900, 1], 1), (vec![2, 900, 3], 1)])
        .collect();
    consolidate_launch(dir, &t, &pairs)
}

/// An encoded layer's shape (AD-005 step 4), its columns shaped for the forms a column takes, its rows in their
/// order: node ids (`d / 3 << 32 | slot << 18 | index`: split), their positions (on a line), a few values spread wide
/// (a dictionary's), ids beside the first column's (relative to it), long runs, and narrow groups of a wide range;
/// unpartitioned (a partition holds 32 bits). An order and a hashed index; a Packed or Dict layer's permutations on
/// the wide values and the runs beside them (a Ranged layer takes none).
fn encoded_shape(encoding: rerail_blocks::layer::Encoding) -> Shape {
    use rerail_blocks::layer::{Encoding, IndexSpec};
    let mut s = Shape::run(vec![ColType::I64, ColType::I32, ColType::I64, ColType::I64, ColType::I32, ColType::I64], (0..6).collect(), None);
    s.encoding = encoding;
    s.indexes = vec![IndexSpec::Order { key: vec![2], fences: true, prints: false }, IndexSpec::Hash(vec![3])];
    if encoding != Encoding::Ranged {
        s.indexes.extend([IndexSpec::Perm(vec![2]), IndexSpec::Perm(vec![4])]);
    }
    s
}

fn encoded_row(d: i64) -> Vec<i64> {
    let id = (d / 3) << 32 | (d % 3) << 18 | (d % 50);
    vec![id, d, (d % 4) * 1_000_000_007_000, id + d % 3, d / 700, (d / 1000) * 1_000_000_000_000 + d % 7]
}

/// `encoded_shape`'s layers: 2,000 rows; a tenth of them killed and 4,500 added; then some of each killed and 4,500
/// more added (a ranged layer's more than one range).
fn encoded_layers() -> [Vec<(Vec<i64>, i32)>; 3] {
    let r = |d: i64, s: i32| (encoded_row(d), s);
    let first = (0..2000).map(|d| r(d, 1)).collect();
    let second = (0..2000).filter(|d| d % 10 == 0).map(|d| r(d, -1)).chain((2000..6500).map(|d| r(d, 1))).collect();
    let third = (2000..2100).map(|d| r(d, -1)).chain((0..2000).filter(|d| d % 10 == 5).map(|d| r(d, -1))).chain((6500..11000).map(|d| r(d, 1))).collect();
    [first, second, third]
}

/// A layer of `encoding` over two: its encoded form written as the twin's, its columns', ranges' and permutations'.
fn consolidate_encoded(dir: &mut Directory, encoding: rerail_blocks::layer::Encoding) -> Case {
    let [first, second, third] = encoded_layers();
    let t = trace_of(dir, encoded_shape(encoding), &[first, second]);
    consolidate_launch(dir, &t, &third)
}

fn consolidate_packed_case(dir: &mut Directory) -> Case {
    consolidate_encoded(dir, rerail_blocks::layer::Encoding::Packed)
}

fn consolidate_dict_case(dir: &mut Directory) -> Case {
    consolidate_encoded(dir, rerail_blocks::layer::Encoding::Dict)
}

fn consolidate_ranged_case(dir: &mut Directory) -> Case {
    consolidate_encoded(dir, rerail_blocks::layer::Encoding::Ranged)
}

fn merge_packed_case(dir: &mut Directory) -> Case {
    merge_launch_shaped(dir, encoded_shape(rerail_blocks::layer::Encoding::Packed), &encoded_layers(), 0)
}

fn merge_dict_case(dir: &mut Directory) -> Case {
    merge_launch_shaped(dir, encoded_shape(rerail_blocks::layer::Encoding::Dict), &encoded_layers(), 0)
}

fn merge_ranged_case(dir: &mut Directory) -> Case {
    merge_launch_shaped(dir, encoded_shape(rerail_blocks::layer::Encoding::Ranged), &encoded_layers(), 0)
}

/// `orders_shape`'s second layer and a third merged over its first.
fn merge_orders_case(dir: &mut Directory) -> Case {
    let [first, second] = order_layers();
    let third: Vec<(Vec<i64>, i32)> = (400..430).map(|i| (order_row(i), -1)).chain((600..650).map(|i| (order_row(i), 1))).collect();
    merge_launch_shaped(dir, orders_shape(), &[first, second, third], 0)
}

/// The newest two layers of three merged over the first: rows added and killed among them cancel, a row killed below
/// stays killed.
fn merge_case(dir: &mut Directory) -> Case {
    let first: Vec<(Vec<i64>, i32)> = (0..60).map(|i| (vec![i % 3, i], 1)).collect();
    let second: Vec<(Vec<i64>, i32)> = (0..10).map(|i| (vec![i % 3, i], -1)).chain((100..130).map(|i| (vec![i % 3, i], 1))).collect();
    let third: Vec<(Vec<i64>, i32)> = (100..110).map(|i| (vec![i % 3, i], -1)).chain((10..15).map(|i| (vec![i % 3, i], -1))).chain((200..205).map(|i| (vec![i % 3, i], 1))).collect();
    merge_launch(dir, &[first, second, third])
}

/// `merge_case`'s pairs, the newest a delta (AD-004) holding a value whose pairs cancel: a layer and a delta folded.
fn merge_delta_case(dir: &mut Directory) -> Case {
    let first: Vec<(Vec<i64>, i32)> = (0..60).map(|i| (vec![i % 3, i], 1)).collect();
    let second: Vec<(Vec<i64>, i32)> = (0..10).map(|i| (vec![i % 3, i], -1)).chain((100..130).map(|i| (vec![i % 3, i], 1))).collect();
    let third: Vec<(Vec<i64>, i32)> =
        (100..110).map(|i| (vec![i % 3, i], -1)).chain((10..15).map(|i| (vec![i % 3, i], -1))).chain((200..205).map(|i| (vec![i % 3, i], 1))).chain([(vec![2, 20], -1), (vec![2, 20], 1), (vec![0, 300], 1), (vec![0, 300], -1)]).collect();
    merge_launch_of(dir, &[first, second, third], 1)
}

/// `merge_delta_case`'s pairs, both newest members deltas: two deltas folded over the first layer, the second
/// killing rows of the first delta and of the layer, and adding back a row the first delta killed.
fn merge_deltas_case(dir: &mut Directory) -> Case {
    let first: Vec<(Vec<i64>, i32)> = (0..60).map(|i| (vec![i % 3, i], 1)).collect();
    let second: Vec<(Vec<i64>, i32)> = (0..10).map(|i| (vec![i % 3, i], -1)).chain((100..130).map(|i| (vec![i % 3, i], 1))).collect();
    let third: Vec<(Vec<i64>, i32)> =
        (100..110).map(|i| (vec![i % 3, i], -1)).chain((10..15).map(|i| (vec![i % 3, i], -1))).chain([(vec![1, 4], 1), (vec![2, 20], -1), (vec![2, 20], 1)]).collect();
    merge_launch_of(dir, &[first, second, third], 2)
}

/// The newest two layers of three merged, thousands of rows and kills among them: its sorts take more than one merge
/// pass.
fn merge_large_case(dir: &mut Directory) -> Case {
    let first: Vec<(Vec<i64>, i32)> = (0..2000).map(|i| (vec![i % 3, i], 1)).collect();
    let second: Vec<(Vec<i64>, i32)> = (0..2000).filter(|i| i % 4 == 1).map(|i| (vec![i % 3, i], -1)).chain((5000..7000).map(|i| (vec![i % 3, i], 1))).collect();
    let third: Vec<(Vec<i64>, i32)> = (5000..7000).filter(|i| i % 3 == 0).map(|i| (vec![i % 3, i], -1)).chain((0..2000).filter(|i| i % 4 == 2).map(|i| (vec![i % 3, i], -1))).chain((9000..10500).map(|i| (vec![i % 3, i], 1))).collect();
    merge_launch(dir, &[first, second, third])
}

/// The newest two of `layers` merged over the first: the merge's room the pairs the host pushed into them.
fn merge_launch(dir: &mut Directory, layers: &[Vec<(Vec<i64>, i32)>]) -> Case {
    merge_launch_of(dir, layers, 0)
}

/// `merge_launch`, its newest `deltas` members deltas (AD-004): a fold of them, and of the layers above the first.
fn merge_launch_of(dir: &mut Directory, layers: &[Vec<(Vec<i64>, i32)>], deltas: usize) -> Case {
    merge_launch_shaped(dir, two_cols(), layers, deltas)
}

/// `merge_launch_of` a trace of `shape`.
fn merge_launch_shaped(dir: &mut Directory, shape: Shape, layers: &[Vec<(Vec<i64>, i32)>], deltas: usize) -> Case {
    let pat = dir.make(kind::CONTROL, 8);
    merge_launch_with(dir, shape, layers, deltas, (pat, 0))
}

/// `merge_orders_case`'s layers, the merged layer's sorted orders the patterns' table's (§5: a whole fold builds them).
fn merge_patterns_case(dir: &mut Directory) -> Case {
    let [first, second] = order_layers();
    let third: Vec<(Vec<i64>, i32)> = (400..430).map(|i| (order_row(i), -1)).chain((600..650).map(|i| (order_row(i), 1))).collect();
    let pat = patterns_block(dir, ORDERS_SYM, &ORDERS_MASKS);
    merge_launch_with(dir, orders_shape(), &[first, second, third], 0, (pat, ORDERS_SYM))
}

/// Three layers of `orders_shape` merged, their sorted orders a table's range probes'.
fn merge_range_patterns_case(dir: &mut Directory) -> Case {
    let [first, second] = order_layers();
    let third: Vec<(Vec<i64>, i32)> = (400..430).map(|i| (order_row(i), -1)).chain((600..650).map(|i| (order_row(i), 1))).collect();
    let pat = patterns_block_of(dir, ORDERS_SYM, &RANGE_PATTERNS);
    merge_launch_with(dir, orders_shape(), &[first, second, third], 0, (pat, ORDERS_SYM))
}

/// `merge_launch_shaped` with the patterns' table slot `pat` and its relation.
fn merge_launch_with(dir: &mut Directory, shape: Shape, layers: &[Vec<(Vec<i64>, i32)>], deltas: usize, (pat, sym): (crate::dir::BlockId, u32)) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let mut t = Trace::new(&shape).expect("a trace").with_roll_up(RollUp::Never);
    let first = push_layer(&cpu, dir, &mut t, &layers[0]).expect("a layer");
    let mut head = first;
    for (k, pairs) in layers[1..3].iter().enumerate() {
        head = if k + deltas >= 2 {
            let shape = *t.shape();
            given_delta(&cpu, dir, &shape, head, pairs)
        } else {
            push_layer(&cpu, dir, &mut t, pairs).expect("a layer")
        };
    }
    let rows = layers[1].len() + layers[2].len();
    let out = dir.make_placed(t.shape().placement, kind::FACTS, rerail_delta_twins::trace::out_bytes(rows), rerail_blocks::layer::layer_room(t.shape(), rows)).expect("a layer's block");
    dir.refer(out, first, BODY_AT).expect("the layer below referred to");
    let scratch = crate::trace::scratch_slot(dir, rows);
    Case { slots: vec![head, out, scratch, pat], params: params(rerail_delta_twins::trace::MergeP { head: head.0, count: 2, below: first.0, below_at: BODY_AT as u32, sym }) }
}

/// `house` over `texts` (each a blob, laid in one frozen block), the blobs' rows holding `known`'s already, and the
/// rows' open runs holding `open`'s (housed earlier in the run).
fn house_launch(dir: &mut Directory, texts: &[Vec<u8>], known: &[u8], open: &[u8]) -> Case {
    use rerail_delta_twins::house as twin;
    // Each blob at its place, 8-aligned, written into the block as the case's input (the host originates it).
    let all: Vec<&[u8]> = texts.iter().map(Vec::as_slice).chain([known, open]).collect();
    let mut places = Vec::new();
    let mut end = 0;
    for t in &all {
        places.push((BODY_AT + end, t.len()));
        end = (end + t.len()).next_multiple_of(8);
    }
    let b = dir.make(kind::TAPE, end.max(8));
    {
        let blk = dir.block(b).expect("just made");
        let mut w = pin_block(&blk, "the blobs' bytes", true).expect("a write pin");
        let bytes = w.bytes_mut().expect("a write pin");
        for (t, &(at, len)) in all.iter().zip(&places) {
            bytes[at..at + len].copy_from_slice(t);
        }
    }
    dir.freeze(b).expect("frozen");
    let row = |k: usize, bytes: &[u8]| -> Vec<i64> {
        let w = twin::words(&twin::sha256(bytes));
        vec![w[0], w[1], w[2], w[3], i64::from(b.0), places[k].0 as i64, places[k].1 as i64]
    };
    let n = texts.len();
    let t = trace_of(dir, crate::files::blobs_shape(), &[vec![(row(n, known), 1)]]);
    let head = t.head().expect("a head");
    let runs = crate::trace::open_runs(dir, t.shape(), 2 * n + 2);
    {
        let pin = dir.runs_pin(runs, t.shape(), "the open runs").expect("a write pin");
        rerail_blocks::layer::RunsW::new(&pin).push(&row(n + 1, open), 1).expect("room");
    }
    let ops = Runner::new().expect("the engine's operations");
    let rows: Vec<(Vec<i64>, i32)> = (0..n).map(|k| (vec![i64::from(b.0), places[k].0 as i64, places[k].1 as i64], 1)).collect();
    let plan = crate::plan::Plan::write(&ops, dir, &[crate::plan::Section { tag: crate::plan::Tag::Places, shape: crate::house::places_shape().encode().expect("a shape"), rows: &rows }]).expect("a plan");
    let (pb, at) = plan.at(crate::plan::Tag::Places).expect("its section");
    let names = dir.make(kind::CONTROL, twin::names_bytes(n));
    let far = places[..n].iter().map(|p| p.0).max().unwrap_or(BODY_AT);
    dir.refer(names, b, far).expect("the blobs' block");
    let p = crate::house::HouseP::of(at as u64, head.0, &[(b.0, far as u32)]).expect("one block");
    Case { slots: vec![pb, head, runs, names], params: p.to_vec() }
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

/// A cache holding the sizes of documents 1 to 20, found by its index; 5 and 7 gone, 1 and 3 read: the room 5's and
/// 7's kept rows take, and 1's and 3's nodes.
/// `uglycl_gate`'s blocks: a run's control words (`ctl`) and a gate's code, each a block's body.
fn gate_blocks(dir: &mut Directory, ctl: &[u32], code: &[u32]) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let words = |w: &[u32]| {
        let w = w.to_vec();
        move |b: &mut [u8]| {
            for (i, v) in w.iter().enumerate() {
                b[BODY_AT + 4 * i..BODY_AT + 4 * i + 4].copy_from_slice(&v.to_le_bytes());
            }
        }
    };
    let c = cpu.input(dir, kind::CONTROL, 4 * ctl.len(), words(ctl)).expect("the control block");
    let k = cpu.input(dir, kind::CONTROL, 4 * code.len(), words(code)).expect("the code block");
    let mut p = [0u8; <rerail_delta_twins::uglycl::GateP as rerail_delta_twins::Params>::SIZE];
    rerail_delta_twins::Params::write(&rerail_delta_twins::uglycl::GateP { code: code.len() as u32, words: ctl.len() as u32 }, &mut p);
    Case { slots: vec![c, k], params: p.to_vec() }
}

/// A gate's code: a loop's guard (word 3: word 0 below word 1 and word 2 not 0), and word 4 their sum.
fn uglycl_gate_case(dir: &mut Directory) -> Case {
    use rerail_uglycl::gate::{ADD, AND, CONST, LOAD, LT, NE, STORE};
    let code = [LOAD, 0, LOAD, 1, LT, LOAD, 2, CONST, 0, NE, AND, STORE, 3, LOAD, 0, LOAD, 1, ADD, STORE, 4];
    gate_blocks(dir, &[7, 9, 1, 0, 0, 5], &code)
}

/// Code that is no gate's: a word past the run's, after a word it wrote (kept).
fn uglycl_gate_refused_case(dir: &mut Directory) -> Case {
    use rerail_uglycl::gate::{CONST, STORE};
    gate_blocks(dir, &[1, 2, 3], &[CONST, 8, STORE, 1, CONST, 9, STORE, 7])
}

fn room_of_case(dir: &mut Directory) -> Case {
    let cpu = Runner::new().expect("the CPU's runner");
    let c = OpCache(dir.make(kind::CACHE, cache_twin::CACHE_BYTES + 4096));
    c.open(&cpu, dir, &CacheKey::state(0)).and_then(|_| c.commit(&cpu, dir, &CacheKey::state(0xd1))).expect("a committed cache");
    {
        let b = dir.block(c.0).expect("just made");
        let mut w = pin_block(&b, "the cache", true).expect("a write pin");
        let bytes = w.bytes_mut().expect("a write pin");
        // Twenty documents' sizes: the index made again at the ninth and the seventeenth.
        for d in 1u32..=20 {
            cache_twin::append_sizes(bytes, d, &core::array::from_fn::<u32, { k0_twin::R }, _>(|r| d * 10 + r as u32));
        }
        set_word::<u64>(bytes, BODY_AT, (cache_twin::CACHE_BYTES + cache_twin::used(bytes)) as u64);
    }
    let gone = Parts::write(dir, 2, |put| [5, 7].into_iter().for_each(put)).expect("a parts block");
    let atoms = crate::sym::Atoms::new(dir);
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
    use rerail_rr_syntax::tape_format::{f16, reads::f17};
    use rerail_rr_syntax::tape::{FIELD_NAMES, KIND_NAMES};
    // The chain block's language symbols are found by the language's names, kinds then fields, each list's code 0 (and
    // only it) unnamed (`chains.uglykl`'s `names`).
    assert!(KIND_NAMES[0].is_empty() && FIELD_NAMES[0].is_empty() && KIND_NAMES[1..].iter().chain(&FIELD_NAMES[1..]).all(|n| !n.is_empty()), "only code 0 unnamed");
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
        ("RUNS_SLOT_AT", BODY_AT + offset_of!(RunsHead, slot_at)),
        ("RUNS_KEYS_AT", BODY_AT + offset_of!(RunsHead, keys_at)),
        ("RUNS_NETS_AT", BODY_AT + offset_of!(RunsHead, nets_at)),
        ("RUNS_MASK_AT", BODY_AT + offset_of!(RunsHead, mask)),
        ("RUNS_DIGEST_LO_AT", BODY_AT + offset_of!(RunsHead, digest_lo)),
        ("RUNS_DIGEST_HI_AT", BODY_AT + offset_of!(RunsHead, digest_hi)),
        ("RUNS_CHANGED_AT", BODY_AT + offset_of!(RunsHead, changed)),
        ("RUNS_KIX_AT", BODY_AT + offset_of!(RunsHead, kix_at)),
        ("RUNS_BOUNDS_AT", BODY_AT + offset_of!(RunsHead, bounds)),
        ("RUNS_INDEXED_AT", BODY_AT + offset_of!(RunsHead, indexed)),
        ("RUNS_INDEX_FROM_AT", BODY_AT + offset_of!(RunsHead, index_from)),
        ("SHAPE_INDEX_NCOLS_AT", offset_of!(rerail_blocks::layer::IndexW, ncols)),
        ("SHAPE_INDEX_COLS_AT", offset_of!(rerail_blocks::layer::IndexW, cols)),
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
        ("INDEX_FENCES_AT", offset_of!(Index, fences)),
        ("INDEX_PRINTS_AT", offset_of!(Index, prints)),
        // A sorted order's entry (`Relation::try_add_order`), its fences' spacing and its prints' hash.
        ("INDEX_ORDER", rerail_blocks::relation::ORDER as usize),
        ("INDEX_ORDER_ROWS", rerail_blocks::relation::ORDER_ROWS as usize),
        ("ORDER_FENCE", rerail_blocks::order::FENCE),
        ("ORDER_PRINT_SEED", rerail_blocks::order::PRINT_SEED as usize),
        ("ORDER_PRINT_MUL", rerail_blocks::order::PRINT_MUL as usize),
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
        // A layer's encoded rows (AD-005 step 4): its form at `LayerHead::enc` of its block (`OwnRows::of`), a packed
        // one (`rerail_delta_core::packed`, Packed and Dict) or ranged (`::ranged`), its columns' `IntCol`s (`::col`).
        ("ENC_PACKED", rerail_blocks::layer::ENC_PACKED as usize),
        ("ENC_RANGED", rerail_blocks::layer::ENC_RANGED as usize),
        ("ENC_DICT", rerail_blocks::layer::ENC_DICT as usize),
        ("LAYER_ENC_AT", BODY_AT + offset_of!(LayerHead, enc)),
        ("IX_PERM", rerail_blocks::layer::IX_PERM as usize),
        ("COL_CONST", rerail_blocks::col::CONST as usize),
        ("COL_PACK", rerail_blocks::col::PACK as usize),
        ("COL_RUNS", rerail_blocks::col::RUNS as usize),
        ("COL_LINE", rerail_blocks::col::LINE as usize),
        ("COL_GROUPS", rerail_blocks::col::GROUPS as usize),
        ("COL_DICT", rerail_blocks::col::DICT as usize),
        ("COL_GROUP_LOG", rerail_blocks::col::GROUP_LOG as usize),
        ("COL_WIDTH_BITS", rerail_blocks::col::WIDTH_BITS as usize),
        ("IC_TAG_AT", offset_of!(IntCol, tag)),
        ("IC_BITS_AT", offset_of!(IntCol, bits)),
        ("IC_N_AT", offset_of!(IntCol, n)),
        ("IC_RBITS_AT", offset_of!(IntCol, rbits)),
        ("IC_NRUNS_AT", offset_of!(IntCol, nruns)),
        ("IC_BASE_AT", offset_of!(IntCol, base)),
        ("IC_SLOPE_AT", offset_of!(IntCol, slope)),
        ("IC_RMIN_AT", offset_of!(IntCol, rmin)),
        ("IC_DATA_AT", offset_of!(IntCol, data)),
        ("IC_RUNS_AT", offset_of!(IntCol, runs)),
        ("IC_BYTES", size_of::<IntCol>()),
        // A span's unit is its item's alignment (`flat::Rel`): a span of `IntCol`s, `PCol`s, `PIndex`es counts in
        // 8 bytes, of `RangedCol`s in 4.
        ("IC_ALIGN", align_of::<IntCol>()),
        ("PCOL_ALIGN", align_of::<PCol>()),
        ("PIX_ALIGN", align_of::<PIndex>()),
        ("RCOL_ALIGN", align_of::<RangedCol>()),
        ("PCOL_SPLIT_AT", offset_of!(PCol, split)),
        ("PCOL_REL_AT", offset_of!(PCol, rel)),
        ("PCOL_HI_AT", offset_of!(PCol, hi)),
        ("PCOL_LO_AT", offset_of!(PCol, lo)),
        ("PCOL_BYTES", size_of::<PCol>()),
        ("PACKED_ARITY_AT", offset_of!(Packed, arity)),
        ("PACKED_N_AT", offset_of!(Packed, n)),
        ("PACKED_NOKEY_AT", offset_of!(Packed, nokey)),
        ("PACKED_OKEY_AT", offset_of!(Packed, okey)),
        ("PACKED_BYTES", size_of::<Packed>()),
        ("PACKED_ALIGN", align_of::<Packed>()),
        ("ID_SPLIT", rerail_blocks::packed::ID_SPLIT as usize),
        ("PACKED_NINDEX_AT", offset_of!(Packed, nindex)),
        ("PACKED_COLS_AT", offset_of!(Packed, cols)),
        ("PACKED_INDEXES_AT", offset_of!(Packed, indexes)),
        ("PIX_COL_AT", offset_of!(PIndex, col)),
        ("PIX_KEYS_AT", offset_of!(PIndex, keys)),
        ("PIX_STARTS_AT", offset_of!(PIndex, starts)),
        ("PIX_PERM_AT", offset_of!(PIndex, perm)),
        ("PIX_BYTES", size_of::<PIndex>()),
        ("RANGED_ARITY_AT", offset_of!(Columns, arity)),
        ("RANGED_N_AT", offset_of!(Columns, n)),
        ("RANGED_BYTES", size_of::<Columns>()),
        ("RANGED_ALIGN", align_of::<Columns>()),
        ("RCOL_N_AT", offset_of!(RangedCol, n)),
        ("RANGED_COLS_AT", offset_of!(Columns, cols)),
        ("RCOL_SPLIT_AT", offset_of!(RangedCol, split)),
        ("RCOL_PARTS_AT", offset_of!(RangedCol, parts)),
        ("RCOL_RANGES_AT", offset_of!(RangedCol, ranges)),
        ("RCOL_BYTES", size_of::<RangedCol>()),
        ("RANGE_BITS", rerail_blocks::ranged::RANGE_BITS as usize),
        ("SHAPE_BYTES", size_of::<ShapeW>()),
        ("SHAPE_LEVELS_AT", offset_of!(ShapeW, levels)),
        ("SHAPE_ENCODING_AT", offset_of!(ShapeW, encoding)),
        ("SHAPE_NIDX_AT", offset_of!(ShapeW, nidx)),
        ("SHAPE_TYPES_AT", offset_of!(ShapeW, types)),
        ("SHAPE_INDEXES_AT", offset_of!(ShapeW, indexes)),
        ("SHAPE_INDEX_BYTES", size_of::<rerail_blocks::layer::IndexW>()),
        ("IX_HASH", rerail_blocks::layer::IX_HASH as usize),
        ("IX_ORDER", rerail_blocks::layer::IX_ORDER as usize),
        ("IX_FENCES", rerail_blocks::layer::IX_FENCES as usize),
        ("IX_PRINTS", rerail_blocks::layer::IX_PRINTS as usize),
        ("IX_BLOOM", rerail_blocks::layer::IX_BLOOM as usize),
        // A layer's Bloom filters (`LayerHead::blooms`, `blocks::bloom`): each one's descriptor's offset.
        ("LAYER_BLOOMS_AT", BODY_AT + offset_of!(LayerHead, blooms)),
        ("BLOOM_DESC_BYTES", rerail_blocks::bloom::DESC_BYTES),
        ("RUNS_SHAPE_AT", BODY_AT + offset_of!(RunsHead, shape)),
        // `rerail_delta_twins::trace`'s control, and a column's sketch (`rerail_delta_core::sketch`'s kept form).
        ("TRACE_CONTROL_BYTES", rerail_delta_twins::trace::CONTROL_BYTES),
        ("TRACE_PAIRS_AT", rerail_delta_twins::trace::PAIRS_AT),
        ("TRACE_REFUSED_SUM", rerail_delta_twins::trace::REFUSED_SUM as usize),
        ("TRACE_REFUSED_GONE", rerail_delta_twins::trace::REFUSED_GONE as usize),
        ("TRACE_REFUSED_ADDED", rerail_delta_twins::trace::REFUSED_ADDED as usize),
        ("TRACE_REFUSED_LEVELS", rerail_delta_twins::trace::REFUSED_LEVELS as usize),
        ("TRACE_REFUSED_OUTGREW", rerail_delta_twins::trace::REFUSED_OUTGREW as usize),
        ("TRACE_REFUSED_INDEXES", rerail_delta_twins::trace::REFUSED_INDEXES as usize),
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
        // Its distinct values' integer estimate (`sketch::estimate_of`).
        ("SKETCH_HLL_UNIT", kept_form::HLL_UNIT as usize),
        ("SKETCH_HLL_A", kept_form::HLL_A as usize),
        ("SKETCH_HLL_M_LN2", kept_form::HLL_M_LN2 as usize),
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
        // Format 17's header (`g17::Head17`): its magic's two words, its regions' starts, its groups' nodes and their
        // dividing magic (AD-011).
        ("TAPE17_MAGIC_LO", u32::from_le_bytes(f16::MAGIC17[..4].try_into().unwrap()) as usize),
        ("TAPE17_MAGIC_HI", u32::from_le_bytes(f16::MAGIC17[4..].try_into().unwrap()) as usize),
        ("TAPE17_GROUPS_AT", f16::g17::GROUPS_AT),
        ("TAPE17_FORMAT", f16::g17::FORMAT as usize),
        ("TAPE17_GROUP", f17::GROUP as usize),
        ("TAPE17_GROUP_NO_PLACES", f17::GROUP_NO_PLACES as usize),
        ("TAPE17_GROUP_MAGIC", f17::magic(f17::GROUP) as usize),
        ("TAPE17_GROUP_NO_PLACES_MAGIC", f17::magic(f17::GROUP_NO_PLACES) as usize),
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
        ("KIND_FUNCTOR_CALL", Kind::FunctorCall as usize),
        ("KIND_BINARY_EXPRESSION", Kind::BinaryExpression as usize),
        ("KIND_AGGREGATE", Kind::Aggregate as usize),
        ("KIND_COUNT", Kind::Count as usize),
        ("KIND_SETTING", Kind::Setting as usize),
        ("FIELD_NAME", field("name")),
        ("FIELD_ARGUMENT", field("argument")),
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
        ("FIELD_FUNCTION", field("function")),
        ("FIELD_VALUE", field("value")),
        ("FIELD_KEY", field("key")),
        ("FIELD_SEPARATOR", field("separator")),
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
        // `rerail_delta_twins::chains`' chain block: its header, its items, a chain's words, its codes and slots.
        ("CH_NAMES_AT", ch_twin::CH_NAMES_AT),
        ("CH_RULES_AT", ch_twin::CH_RULES_AT),
        ("CH_CHAINS_AT", ch_twin::CH_CHAINS_AT),
        ("CH_LONGEST_AT", ch_twin::CH_LONGEST_AT),
        ("CH_REFUSED_AT", ch_twin::CH_REFUSED_AT),
        ("CH_WHY_AT", ch_twin::CH_WHY_AT),
        ("CH_MODULE_AT", ch_twin::CH_MODULE_AT),
        ("CH_RULE_AT", ch_twin::CH_RULE_AT),
        ("CH_PATTERNS_AT", ch_twin::CH_PATTERNS_AT),
        ("CH_PCAP_AT", ch_twin::CH_PCAP_AT),
        ("CH_PTABLE_AT", ch_twin::CH_PTABLE_AT),
        ("CH_DIR_AT", ch_twin::CH_DIR_AT),
        ("CH_END_AT", ch_twin::CH_END_AT),
        ("CH_ITEMS_AT", ch_twin::CH_ITEMS_AT),
        ("CH_ITEM_BYTES", ch_twin::ITEM_BYTES),
        ("CH_CHAIN_WORDS", ch_twin::CHAIN_WORDS),
        ("CH_STEP_WORDS", ch_twin::STEP_WORDS),
        ("CH_COL_WORDS", ch_twin::COL_WORDS),
        ("CH_MAX_STEPS", ch_twin::MAX_STEPS),
        ("CH_MAX_ARITY", ch_twin::MAX_ARITY),
        ("CH_NAMES", ch_twin::NAMES),
        ("CH_N_NOT", ch_twin::N_NOT),
        ("CH_N_CMP", ch_twin::N_CMP),
        ("CH_N_FN", ch_twin::N_FN),
        ("CH_N_AGG", ch_twin::N_AGG),
        ("CH_N_ATOM", ch_twin::N_ATOM),
        ("CH_N_COUNT", ch_twin::N_COUNT),
        ("CH_AGG_OPS", ch_twin::AGG_OPS.len()),
        ("CH_AGG_COUNT", ch_twin::AGG_COUNT as usize),
        ("CH_AGG_SUM", ch_twin::AGG_SUM as usize),
        ("CH_AGG_MIN", ch_twin::AGG_MIN as usize),
        ("CH_AGG_MAX", ch_twin::AGG_MAX as usize),
        ("CH_AGG_REL", ch_twin::AGG_REL as usize),
        ("CH_AGG_G", ch_twin::AGG_G as usize),
        ("CH_AGG_M", ch_twin::AGG_M as usize),
        ("CH_AGG_C", ch_twin::AGG_C as usize),
        ("CH_AGG_K", ch_twin::AGG_K as usize),
        ("CH_AGG_PARTS", ch_twin::AGG_PARTS as usize),
        ("CH_MAX_AGGS", ch_twin::MAX_AGGS),
        ("CH_AGG_BYTES", ch_twin::AGG_BYTES),
        ("CH_AR_K", ch_twin::AR_K),
        ("CH_AR_OP", ch_twin::AR_OP),
        ("CH_AR_A", ch_twin::AR_A),
        ("CH_AR_NX", ch_twin::AR_NX),
        ("CH_AR_CMASK", ch_twin::AR_CMASK),
        ("CH_AR_TMASK", ch_twin::AR_TMASK),
        ("CH_AR_STEPS", ch_twin::AR_STEPS),
        ("CH_AR_CCHAINS", ch_twin::AR_CCHAINS),
        ("CH_AR_BCHAINS", ch_twin::AR_BCHAINS),
        ("CH_AR_X", ch_twin::AR_X),
        ("CH_AR_CAP0", ch_twin::AR_CAP0),
        ("CH_AGG_CAP0", ch_twin::AGG_CAP0 as usize),
        ("CH_ITEM_AGGS", ch_twin::ITEM_AGGS),
        ("CH_ITEM_RECORD", ch_twin::ITEM_RECORD),
        ("CH_ITEM_AGG_REC", ch_twin::ITEM_AGG_REC as usize),
        ("CH_AGGS_AT", ch_twin::CH_AGGS_AT),
        ("CH_ALIST_AT", ch_twin::CH_ALIST_AT),
        ("CH_SAGGS_AT", ch_twin::CH_SAGGS_AT),
        ("CH_SALIST_AT", ch_twin::CH_SALIST_AT),
        ("CH_DERIVES_AT", ch_twin::CH_DERIVES_AT),
        ("CH_DLIST_AT", ch_twin::CH_DLIST_AT),
        ("CH_ADESC_AT", ch_twin::CH_ADESC_AT),
        ("CH_NAGGS_AT", ch_twin::CH_NAGGS_AT),
        ("CH_PART_RULE", ch_twin::PART_RULE as usize),
        ("CH_PART_CONTEXT", ch_twin::PART_CONTEXT as usize),
        ("CH_PART_BODY", ch_twin::PART_BODY as usize),
        ("CH_WAVE_CONTEXT", ch_twin::WAVE_CONTEXT as usize),
        ("CH_WAVE_BODY", ch_twin::WAVE_BODY as usize),
        ("CH_WAVE_REDERIVE", ch_twin::WAVE_REDERIVE as usize),
        ("CH_WAVE_SINGLE_CONTEXT", ch_twin::WAVE_SINGLE_CONTEXT as usize),
        ("CH_WAVE_SINGLE_BODY", ch_twin::WAVE_SINGLE_BODY as usize),
        ("CH_WAVE_RANK_BODY", ch_twin::WAVE_RANK_BODY as usize),
        ("CH_WAVE_RANK", ch_twin::WAVE_RANK as usize),
        ("CH_WAVE_SINGLE_RANK_BODY", ch_twin::WAVE_SINGLE_RANK_BODY as usize),
        ("CH_WAVE_SINGLE_RANK", ch_twin::WAVE_SINGLE_RANK as usize),
        ("CH_PART_RANK", ch_twin::PART_RANK as usize),
        ("CH_AR_RANK", ch_twin::AR_RANK),
        ("CH_RK_CODE_MASK", ch_twin::RK_CODE_MASK as usize),
        ("CH_RK_FIRST", ch_twin::RK_FIRST as usize),
        ("CH_RK_STEP_SHIFT", ch_twin::RK_STEP_SHIFT as usize),
        ("CH_RK_STEP_MASK", ch_twin::RK_STEP_MASK as usize),
        ("CH_RK_J_SHIFT", ch_twin::RK_J_SHIFT as usize),
        ("CH_RK_J_MASK", ch_twin::RK_J_MASK as usize),
        ("CH_AR_FORM", ch_twin::AR_FORM),
        ("CH_FORM_RANK", ch_twin::FORM_RANK as usize),
        ("CH_RK_ARITY_SHIFT", ch_twin::RK_ARITY_SHIFT as usize),
        ("CH_RK_ARITY_MASK", ch_twin::RK_ARITY_MASK as usize),
        ("CH_OP_COUNT", ch_twin::OP_COUNT as usize),
        ("CH_SRC_COUNT", ch_twin::SRC_COUNT as usize),
        ("CH_WH_COUNT_SHIFT", ch_twin::WH_COUNT_SHIFT as usize),
        ("CH_WH_COUNT_MASK", ch_twin::WH_COUNT_MASK as usize),
        ("CH_HEAD_AGG_SHIFT", ch_twin::HEAD_AGG_SHIFT as usize),
        ("CH_HEAD_AGG_MASK", ch_twin::HEAD_AGG_MASK as usize),
        ("CH_WH_EMPTY", ch_twin::WH_EMPTY as usize),
        ("CH_N_EQ", ch_twin::N_EQ),
        ("CH_N_AFTER", ch_twin::N_AFTER),
        ("CH_N_BOUND", ch_twin::N_BOUND),
        ("CH_VIEWS", ch_twin::VIEWS),
        ("CH_VIEW_DOC", ch_twin::VIEW_DOC as usize),
        ("CH_OP_SOURCE", ch_twin::OP_SOURCE as usize),
        ("CH_OP_JOIN", ch_twin::OP_JOIN as usize),
        ("CH_WH_GROUP_SHIFT", ch_twin::WH_GROUP_SHIFT as usize),
        ("CH_WH_GROUP_MASK", ch_twin::WH_GROUP_MASK as usize),
        ("CH_WH_RANGE_SHIFT", ch_twin::WH_RANGE_SHIFT as usize),
        ("CH_WH_RANGE_MASK", ch_twin::WH_RANGE_MASK as usize),
        ("CH_WH_OWN", ch_twin::WH_OWN as usize),
        ("CH_OP_SEMI", ch_twin::OP_SEMI as usize),
        ("CH_OP_ANTI", ch_twin::OP_ANTI as usize),
        ("CH_OP_FILTER", ch_twin::OP_FILTER as usize),
        ("CH_OP_HEAD", ch_twin::OP_HEAD as usize),
        ("CH_OP_GIVEN", ch_twin::OP_GIVEN as usize),
        ("CH_OP_CHECK", ch_twin::OP_CHECK as usize),
        ("CH_OP_MAP", ch_twin::OP_MAP as usize),
        ("CH_MAPS_AT", ch_twin::CH_MAPS_AT),
        ("CH_WAVE_SINGLE", ch_twin::WAVE_SINGLE as usize),
        ("CH_WAVE_CROSS", ch_twin::WAVE_CROSS as usize),
        ("CH_WAVE_RECHECK", ch_twin::WAVE_RECHECK as usize),
        ("CH_TAG_BIND", ch_twin::TAG_BIND as usize),
        ("CH_TAG_READ", ch_twin::TAG_READ as usize),
        ("CH_TAG_SAME", ch_twin::TAG_SAME as usize),
        ("CH_TAG_SYM", ch_twin::TAG_SYM as usize),
        ("CH_TAG_NUM", ch_twin::TAG_NUM as usize),
        ("CH_TAG_WILD", ch_twin::TAG_WILD as usize),
        ("CH_TAG_EMPTY", ch_twin::TAG_EMPTY as usize),
        ("CH_SRC_VALUE", ch_twin::SRC_VALUE as usize),
        ("CH_SRC_TRACE", ch_twin::SRC_TRACE as usize),
        ("CH_SRC_DOC", ch_twin::SRC_DOC as usize),
        ("CH_FCOL_NONE", ch_twin::FCOL_NONE as usize),
        ("CH_WHERE_TRACE", ch_twin::WHERE_TRACE as usize),
        ("CH_ITEM_PROJECTS", ch_twin::ITEM_PROJECTS as usize),
        ("CH_ITEM_RECURSIVE", ch_twin::ITEM_RECURSIVE as usize),
        ("CH_ITEM_MARK", ch_twin::ITEM_MARK as usize),
        ("CH_ITEM_NEG", ch_twin::ITEM_NEG as usize),
        ("CH_SIDE_AFTER", ch_twin::SIDE_AFTER as usize),
        ("CH_SIDE_BEFORE", ch_twin::SIDE_BEFORE as usize),
        ("CH_SIDE_CHANGE", ch_twin::SIDE_CHANGE as usize),
        ("CH_SIDE_SIGNED", ch_twin::SIDE_SIGNED as usize),
        ("CH_SIDE_KEPT", ch_twin::SIDE_KEPT as usize),
        ("CH_COUNTED", ch_twin::COUNTED as usize),
        ("CH_WHY_TOO_LONG", ch_twin::WHY_TOO_LONG as usize),
        ("CH_WHY_TOO_WIDE", ch_twin::WHY_TOO_WIDE as usize),
        ("CH_WHY_CROSS_VIEW", ch_twin::WHY_CROSS_VIEW as usize),
        ("CH_WHY_NOT_UNBOUND", ch_twin::WHY_NOT_UNBOUND as usize),
        ("CH_WHY_CMP_UNBOUND", ch_twin::WHY_CMP_UNBOUND as usize),
        ("CH_WHY_HEAD_UNBOUND", ch_twin::WHY_HEAD_UNBOUND as usize),
        ("CH_WHY_BAD_OP", ch_twin::WHY_BAD_OP as usize),
        ("CH_WHY_BAD_TERM", ch_twin::WHY_BAD_TERM as usize),
        ("CH_WHY_NEG_RECURSIVE", ch_twin::WHY_NEG_RECURSIVE as usize),
        ("CH_WHY_AGG_RECURSIVE", ch_twin::WHY_AGG_RECURSIVE as usize),
        ("CH_WHY_AGG_FORM", ch_twin::WHY_AGG_FORM as usize),
        ("CH_WHY_AGG_UNBOUND", ch_twin::WHY_AGG_UNBOUND as usize),
        ("CH_WHY_FN_UNKNOWN", ch_twin::WHY_FN_UNKNOWN as usize),
        ("CH_WHY_FN_UNBOUND", ch_twin::WHY_FN_UNBOUND as usize),
        ("CH_WIDEST_AT", ch_twin::CH_WIDEST_AT),
        ("CH_SINGLE_AT", ch_twin::CH_SINGLE_AT),
        ("CH_SLIST_AT", ch_twin::CH_SLIST_AT),
        ("CH_UNPORTED_AT", ch_twin::CH_UNPORTED_AT),
        ("CH_COLD_AT", ch_twin::CH_COLD_AT),
        ("CH_CLIST_AT", ch_twin::CH_CLIST_AT),
        ("CH_TERMS_AT", ch_twin::CH_TERMS_AT),
        ("CH_TLIST_AT", ch_twin::CH_TLIST_AT),
        ("CH_RECHECKS_AT", ch_twin::CH_RECHECKS_AT),
        ("CH_RLIST_AT", ch_twin::CH_RLIST_AT),
        ("CH_ROUNDS_AT", ch_twin::CH_ROUNDS_AT),
        ("CH_LSYMS_AT", ch_twin::CH_LSYMS_AT),
        ("CH_FNS_AT", ch_twin::CH_FNS_AT),
        ("CH_FN_BYTES", ch_twin::CH_FN_BYTES),
        ("CH_FN_NAMES", rerail_delta_twins::functions::NAMES),
        ("CH_FN_WORDS", rerail_delta_twins::functions::NAME_WORDS),
        ("CH_KINDS", ch_twin::KINDS),
        ("CH_FIELDS", ch_twin::FIELDS),
        ("CH_N_KFORM", ch_twin::N_KFORM),
        ("CH_KFORM", ch_twin::KFORM),
        ("CH_SLOT_ATOMS", ch_twin::ATOMS),
        ("CH_SLOT_LANG", ch_twin::LANG),
        ("CH_SLOT_BLOCK", ch_twin::CHAIN_BLOCK),
        // `plan_order`'s slots past `chains`' own, its memo's entries and their states and bases.
        ("PO_SLOT_RELS", ch_twin::RELS),
        ("PO_SLOT_MEMO", ch_twin::MEMO),
        ("PO_MEMO_AT", ch_twin::MEMO_AT),
        ("PO_MEMO_ENTRY", ch_twin::MEMO_ENTRY),
        ("PO_ME_PRICE", ch_twin::ME_PRICE),
        ("PO_ME_KEY_PRICE", ch_twin::ME_KEY_PRICE),
        ("PO_ME_STATE", ch_twin::ME_STATE),
        ("PO_ME_JOINS", ch_twin::ME_JOINS),
        ("PO_ME_ORDER", ch_twin::ME_ORDER),
        ("PO_ME_BASIS", ch_twin::ME_BASIS),
        ("PO_ME_ROWS", ch_twin::ME_ROWS),
        ("PO_ME_BINDS", ch_twin::ME_BINDS),
        ("PO_PLANNED_NONE", ch_twin::PLANNED_NONE as usize),
        ("PO_PLANNED_KEY", ch_twin::PLANNED_KEY as usize),
        ("PO_PLANNED_PRICED", ch_twin::PLANNED_PRICED as usize),
        ("PO_PLANNED_UNPRICED", ch_twin::PLANNED_UNPRICED as usize),
        ("PO_PLANNED_DRAWN", ch_twin::PLANNED_DRAWN as usize),
        ("PO_PLANNED_SEARCHED", ch_twin::PLANNED_SEARCHED as usize),
        ("PO_SLOT_SCRATCH", ch_twin::SCRATCH),
        ("PO_ME_RAN", ch_twin::ME_RAN),
        ("PO_ME_DUE", ch_twin::ME_DUE),
        ("PO_ME_FIRST", ch_twin::ME_FIRST),
        ("PO_ME_SEEN", ch_twin::ME_SEEN),
        ("PO_ME_FOUND", ch_twin::ME_FOUND),
        ("PO_ME_OBS", ch_twin::ME_OBS),
        ("PO_ME_OBS_MASK", ch_twin::ME_OBS_MASK),
        ("PO_ME_KEYS", ch_twin::ME_KEYS),
        ("PO_ARG_CELLS", ch_twin::ARG_CELLS),
        ("PO_ARGS_NONE", ch_twin::ARGS_NONE as usize),
        ("PO_ME_AR", ch_twin::ME_AR),
        ("PO_ME_AT", ch_twin::ME_AT),
        ("PO_ME_TAG", ch_twin::ME_TAG),
        ("PO_ME_VAL", ch_twin::ME_VAL),
        ("CH_ARG_NONE", ch_twin::ARG_NONE as usize),
        ("CH_KEPT_AR", ch_twin::KEPT_AR),
        ("CH_KEPT_AT", ch_twin::KEPT_AT),
        ("CH_KEPT_TAG", ch_twin::KEPT_TAG),
        ("CH_KEPT_VAL", ch_twin::KEPT_VAL),
        ("CH_KEPT_HAR", ch_twin::KEPT_HAR),
        ("CH_KEPT_HTAG", ch_twin::KEPT_HTAG),
        ("CH_KEPT_HVAL", ch_twin::KEPT_HVAL),
        ("CH_KEPT_KIND", ch_twin::KEPT_KIND),
        ("CH_KEPT_REL", ch_twin::KEPT_REL),
        ("CH_KEPT_DER", ch_twin::KEPT_DER),
        ("CH_KEPT_BYTES", ch_twin::KEPT_BYTES),
        ("PO_MH_DUE_AT", ch_twin::MH_DUE_AT),
        ("PO_MH_FOLDS_AT", ch_twin::MH_FOLDS_AT),
        ("PO_MH_CHAINS_AT", ch_twin::MH_CHAINS_AT),
        ("PO_DUE_NONE", ch_twin::DUE_NONE as usize),
        ("PO_DUE_GREEDY", ch_twin::DUE_GREEDY as usize),
        ("PO_DUE_SEARCH", ch_twin::DUE_SEARCH as usize),
        ("PO_NO_OBS", ch_twin::NO_OBS as usize),
        ("PO_OBS_RANGED", ch_twin::OBS_RANGED as usize),
        ("PO_SEARCH_WORK", ch_twin::SEARCH_WORK as usize),
        ("PO_MISPRICED", ch_twin::MISPRICED as usize),
        ("PO_DP_JOINS", ch_twin::DP_JOINS),
        ("PO_DP_SUBSET", ch_twin::DP_SUBSET),
        ("PO_DP_BACK_AT", ch_twin::DP_BACK_AT),
        ("PO_DP_BYTES", ch_twin::DP_BYTES),
        ("PO_DP_JX_AT", ch_twin::DP_JX_AT),
        ("PO_DP_NONE", ch_twin::DP_NONE as usize),
        ("PO_BASIS_OBSERVED", ch_twin::BASIS_OBSERVED as usize),
        ("PO_BASIS_POSTINGS", ch_twin::BASIS_POSTINGS as usize),
        ("PO_BASIS_SQ", ch_twin::BASIS_SQ as usize),
        ("PO_BASIS_CROSS", ch_twin::BASIS_CROSS as usize),
        ("PO_BASIS_NO_STATS", ch_twin::BASIS_NO_STATS as usize),
        ("PO_BASIS_CMP", ch_twin::BASIS_CMP as usize),
        ("PO_BASIS_TEST", ch_twin::BASIS_TEST as usize),
        ("PO_Q", ch_twin::Q as usize),
        // `rerail_delta_twins::wave`'s frames, tuples, set and slots.
        ("FR_N_AT", wave_twin::FR_N_AT),
        ("FR_STRIDE_AT", wave_twin::FR_STRIDE_AT),
        ("FR_TUPLES_AT", wave_twin::FR_TUPLES_AT),
        ("T_CHAIN", wave_twin::T_CHAIN),
        ("T_DOC", wave_twin::T_DOC),
        ("T_SIGN", wave_twin::T_SIGN),
        ("T_TAG", wave_twin::T_TAG),
        ("T_COLS", wave_twin::T_COLS),
        ("TAG_SHIFT", wave_twin::TAG_SHIFT as usize),
        ("TAG_MASK", wave_twin::TAG_MASK as usize),
        ("UNPLACED", wave_twin::UNPLACED as usize),
        ("NOROW", wave_twin::NOROW as usize),
        ("SET_CAP_AT", wave_twin::SET_CAP_AT),
        ("SET_TABLE_AT", wave_twin::SET_TABLE_AT),
        ("SET_WIDTH_AT", wave_twin::SET_WIDTH_AT),
        ("SET_WORDS", wave_twin::SET_WORDS),
        ("SET_CLAIM", wave_twin::SET_CLAIM),
        ("SET_SUM", wave_twin::SET_SUM),
        ("SET_C0", wave_twin::SET_C0),
        ("SET_CPLACE", wave_twin::SET_CPLACE),
        ("SET_LEVEL", wave_twin::SET_LEVEL),
        ("SET_GCAP_AT", wave_twin::SET_GCAP_AT),
        ("GR_HAS", wave_twin::GR_HAS),
        ("GR_S0", wave_twin::GR_S0),
        ("GR_CAP", wave_twin::GR_CAP),
        ("GR_FAR0", wave_twin::GR_FAR0),
        ("GR_G0", wave_twin::GR_G0),
        ("GR_NE", wave_twin::GR_NE),
        ("GR_S1", wave_twin::GR_S1),
        ("GR_G1", wave_twin::GR_G1),
        ("GR_FATE", wave_twin::GR_FATE),
        ("GR_GP", wave_twin::GR_GP),
        ("GR_CAND", wave_twin::GR_CAND),
        ("GR_SLOTS", wave_twin::GR_SLOTS),
        ("HAS_REC", wave_twin::HAS_REC as usize),
        ("HAS_G0", wave_twin::HAS_G0 as usize),
        ("FATE_KEEP", wave_twin::FATE_KEEP as usize),
        ("FATE_GONE", wave_twin::FATE_GONE as usize),
        ("FATE_REDERIVE", wave_twin::FATE_REDERIVE as usize),
        ("VR_LINK", wave_twin::VR_LINK),
        ("VR_GROUP", wave_twin::VR_GROUP),
        ("VR_SLOTS", wave_twin::VR_SLOTS),
        ("WN_W", rerail_delta_twins::window::W),
        ("WN_NX", rerail_delta_twins::window::WN_NX),
        ("WN_GCAP", rerail_delta_twins::window::WN_GCAP),
        ("WN_GFILL", rerail_delta_twins::window::WN_GFILL),
        ("WN_GLIVE", rerail_delta_twins::window::WN_GLIVE),
        ("WN_VCAP", rerail_delta_twins::window::WN_VCAP),
        ("WN_VFILL", rerail_delta_twins::window::WN_VFILL),
        ("WN_VLIVE", rerail_delta_twins::window::WN_VLIVE),
        ("WN_GT", rerail_delta_twins::window::WN_GT),
        ("WN_VT", rerail_delta_twins::window::WN_VT),
        ("WN_ARENA", rerail_delta_twins::window::WN_ARENA),
        ("WN_ROOM", rerail_delta_twins::window::WN_ROOM),
        ("WN_BUMP", rerail_delta_twins::window::WN_BUMP),
        ("WN_LIVE", rerail_delta_twins::window::WN_LIVE),
        ("WN_BYTES", rerail_delta_twins::window::WN_BYTES),
        ("WN_EMPTY", rerail_delta_twins::window::EMPTY as usize),
        ("WN_LIVE_E", rerail_delta_twins::window::LIVE as usize),
        ("WN_GONE", rerail_delta_twins::window::GONE as usize),
        ("GE_W", rerail_delta_twins::window::GE_W),
        ("GE_N", rerail_delta_twins::window::GE_N),
        ("GE_CAP", rerail_delta_twins::window::GE_CAP),
        ("GE_HEAP", rerail_delta_twins::window::GE_HEAP),
        ("GE_ROOM", rerail_delta_twins::window::GE_ROOM),
        ("GE_LEN", rerail_delta_twins::window::GE_LEN),
        ("GE_FLAGS", rerail_delta_twins::window::GE_FLAGS),
        ("GE_G", rerail_delta_twins::window::GE_G),
        ("GE_FAR", rerail_delta_twins::window::GE_FAR),
        ("GE_TAIL", rerail_delta_twins::window::GE_TAIL),
        ("GF_G", rerail_delta_twins::window::GF_G as usize),
        ("HEAP_ROOM", rerail_delta_twins::window::HEAP_ROOM as usize),
        ("LEVEL_TOP", wave_twin::LEVEL_TOP as usize),
        ("MAP_AT", wave_twin::MAP_AT),
        ("MAP_SHIFT", wave_twin::MAP_SHIFT as usize),
        ("MAP_CAND", wave_twin::MAP_CAND as usize),
        ("MAP_PLACE", wave_twin::MAP_PLACE as usize),
        ("MAP_CAP_AT", wave_twin::MAP_CAP_AT),
        ("PX_MAX", wave_twin::PX_MAX),
        ("PX_WORDS", wave_twin::PX_WORDS),
        ("PX_K", wave_twin::PX_K),
        ("PX_MASK", wave_twin::PX_MASK),
        ("PX_NB", wave_twin::PX_NB),
        ("PX_BUCKETS", wave_twin::PX_BUCKETS),
        ("PX_NEXT", wave_twin::PX_NEXT),
        ("RUN_ROW", wave_twin::RUN_ROW as usize),
        ("EMPTY_ROW", wave_twin::EMPTY_ROW as usize),
        ("EMPTY_NONE", wave_twin::EMPTY_NONE as usize),
        ("WHY_FIX_PATTERNS", wave_twin::WHY_FIX_PATTERNS as usize),
        ("S_CHAIN", wave_twin::S_CHAIN),
        ("S_DOCS", wave_twin::S_DOCS),
        ("S_OUT", wave_twin::S_OUT),
        ("S_CANDS", wave_twin::S_CANDS),
        ("S_ENDS", wave_twin::S_ENDS),
        ("F_CHAIN", wave_twin::F_CHAIN),
        ("F_IN", wave_twin::F_IN),
        ("F_DOCS", wave_twin::F_DOCS),
        ("F_LANG", wave_twin::F_LANG),
        ("F_OUT", wave_twin::F_OUT),
        ("F_RELS", wave_twin::F_RELS),
        ("F_CANDS", wave_twin::F_CANDS),
        ("F_ENDS", wave_twin::F_ENDS),
        ("F_RUNS", wave_twin::F_RUNS),
        ("F_MAP", wave_twin::F_MAP),
        ("F_MEMO", wave_twin::F_MEMO),
        ("H_CHAIN", wave_twin::H_CHAIN),
        ("H_IN", wave_twin::H_IN),
        ("H_DOCS", wave_twin::H_DOCS),
        ("H_LANG", wave_twin::H_LANG),
        ("H_SET", wave_twin::H_SET),
        ("H_RUNS", wave_twin::H_RUNS),
        ("H_RELS", wave_twin::H_RELS),
        ("H_CANDS", wave_twin::H_CANDS),
        ("H_MAP", wave_twin::H_MAP),
        ("H_VALS", wave_twin::H_VALS),
        ("H_CACHE", wave_twin::H_CACHE),
        ("F_VALS", wave_twin::F_VALS),
        ("F_TEXTS", wave_twin::F_TEXTS),
        ("F_ATOMS", wave_twin::F_ATOMS),
        ("S_VALS", wave_twin::S_VALS),
        ("S_TEXTS", wave_twin::S_TEXTS),
        ("S_CACHE", wave_twin::S_CACHE),
        ("VL_N_AT", wave_twin::VL_N_AT),
        ("VL_DONE_AT", wave_twin::VL_DONE_AT),
        ("VL_AT", wave_twin::VL_AT),
        ("VL_WORDS", wave_twin::VL_WORDS),
        ("VT_N_AT", wave_twin::VT_N_AT),
        ("VT_AT", wave_twin::VT_AT),
        ("MADE_VALS", intern_twin::MADE_VALS),
        ("MADE_TEXTS", intern_twin::MADE_TEXTS),
        ("MADE_ATOMS", intern_twin::MADE_ATOMS),
        ("G_RELS", wave_twin::G_RELS),
        ("G_CANDS", wave_twin::G_CANDS),
        ("G_RUNS", wave_twin::G_RUNS),
        ("G_PICK", wave_twin::G_PICK),
        ("G_MORE", wave_twin::G_MORE),
        ("G_CTL", rerail_delta_twins::uglycl::G_CTL),
        ("G_CODE", rerail_delta_twins::uglycl::G_CODE),
        ("MAX_ROUNDS", wave_twin::MAX_ROUNDS as usize),
        ("S_PICK", wave_twin::S_PICK),
        ("PK_N_AT", wave_twin::PK_N_AT),
        ("PK_AT", wave_twin::PK_AT),
        ("R_RELS", wave_twin::R_RELS),
        ("R_CANDS", wave_twin::R_CANDS),
        ("R_RUNS", wave_twin::R_RUNS),
        ("R_MAP", wave_twin::R_MAP),
        ("MODE_SINGLE", wave_twin::MODE_SINGLE as usize),
        ("MODE_COLD", wave_twin::MODE_COLD as usize),
        ("MODE_TERMS", wave_twin::MODE_TERMS as usize),
        ("MODE_RECHECK", wave_twin::MODE_RECHECK as usize),
        ("MODE_LEVEL", wave_twin::MODE_LEVEL as usize),
        ("MODE_REDERIVE", wave_twin::MODE_REDERIVE as usize),
        ("MODE_BUILD", wave_twin::MODE_BUILD as usize),
        ("OUTS", wave_twin::OUTS),
        ("RL_N_AT", wave_twin::RL_N_AT),
        ("RL_SHAPES_AT", wave_twin::RL_SHAPES_AT),
        ("RL_STRATUM_AT", wave_twin::RL_STRATUM_AT),
        ("RL_PART_AT", wave_twin::RL_PART_AT),
        ("RL_AT", wave_twin::RL_AT),
        ("RL_WORDS", wave_twin::RL_WORDS),
        ("RL_SYM", wave_twin::RL_SYM),
        ("RL_ARITY", wave_twin::RL_ARITY),
        ("RL_BEFORE", wave_twin::RL_BEFORE),
        ("RL_AFTER", wave_twin::RL_AFTER),
        ("RL_OUT", wave_twin::RL_OUT),
        ("RL_KIND", wave_twin::RL_KIND),
        ("RL_BLOBS", wave_twin::RL_BLOBS),
        ("RL_COUNTS", wave_twin::RL_COUNTS),
        ("KIND_TRACE", wave_twin::KIND_TRACE as usize),
        ("KIND_DOCS", wave_twin::KIND_DOCS as usize),
        ("DOC_PATH_COL", wave_twin::DOC_PATH_COL),
        ("DOC_SYMS_COL", wave_twin::DOC_SYMS_COL),
        ("SHAPE_BYTES", wave_twin::SHAPE_BYTES),
        ("CD_N_AT", wave_twin::CD_N_AT),
        ("CD_WHY_AT", wave_twin::CD_WHY_AT),
        ("CD_READ_AT", wave_twin::CD_READ_AT),
        ("CD_PROBES_AT", wave_twin::CD_PROBES_AT),
        ("CD_WRITTEN_AT", wave_twin::CD_WRITTEN_AT),
        ("CD_SCANNED_AT", wave_twin::CD_SCANNED_AT),
        ("CD_ROUND_AT", wave_twin::CD_ROUND_AT),
        ("CD_DONE_AT", wave_twin::CD_DONE_AT),
        ("CD_MAPCAP_AT", wave_twin::CD_MAPCAP_AT),
        ("CD_PHASE_AT", wave_twin::CD_PHASE_AT),
        ("CD_LEVEL_AT", wave_twin::CD_LEVEL_AT),
        ("CD_LOWEST_AT", wave_twin::CD_LOWEST_AT),
        ("PH_ADDS", wave_twin::PH_ADDS as usize),
        ("PH_REMOVE", wave_twin::PH_REMOVE as usize),
        ("PH_READD", wave_twin::PH_READD as usize),
        ("CD_FIX_AT", wave_twin::CD_FIX_AT),
        ("FIX_DONE", wave_twin::FIX_DONE as usize),
        ("FIX_STOP", wave_twin::FIX_STOP as usize),
        ("CD_UP_AT", wave_twin::CD_UP_AT),
        ("CD_AT", wave_twin::CD_AT),
        ("CD_WORDS", wave_twin::CD_WORDS),
        ("CW_REL", wave_twin::CW_REL),
        ("CW_ROW", wave_twin::CW_ROW),
        ("CW_DERIVED", wave_twin::CW_DERIVED),
        ("CW_PLACE", wave_twin::CW_PLACE),
        ("CW_LEVEL", wave_twin::CW_LEVEL),
        ("CW_STATE", wave_twin::CW_STATE),
        ("CW_UP", wave_twin::CW_UP),
        ("CS_NONE", wave_twin::CS_NONE as usize),
        ("CS_PENDING", wave_twin::CS_PENDING as usize),
        ("CS_KEPT", wave_twin::CS_KEPT as usize),
        ("CS_GONE", wave_twin::CS_GONE as usize),
        ("CS_READDED", wave_twin::CS_READDED as usize),
        ("CS_GOING", wave_twin::CS_GOING as usize),
        ("CS_COMING", wave_twin::CS_COMING as usize),
        ("CS_RISING", wave_twin::CS_RISING as usize),
        ("CS_REDERIVE", wave_twin::CS_REDERIVE as usize),
        ("WHY_HEAD_UNBOUND", wave_twin::WHY_HEAD_UNBOUND as usize),
        ("WHY_NEG_TERM", wave_twin::WHY_NEG_TERM as usize),
        ("WHY_COUNT_BELOW", wave_twin::WHY_COUNT_BELOW as usize),
        ("WHY_COUNTS_GROUP", wave_twin::WHY_COUNTS_GROUP as usize),
        ("WHY_DEPTH", wave_twin::WHY_DEPTH as usize),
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
    // A value room's text not interned yet (64 bits).
    s += &format!("#define VL_NEW {:#x}ull\n", wave_twin::VL_NEW);
    // The functions (R13, `functions::F`): each one's number, and the table of their signatures (`<ukl/delta/fns.h>`'s
    // `FN_SIG`: the arguments' count, each a text at bit 4 + its place, the result a text at bit 8).
    use rerail_delta_twins::functions::{F, Kind};
    for &f in F::ALL {
        let mut name = String::new();
        for (i, c) in format!("{f:?}").chars().enumerate() {
            if c.is_ascii_uppercase() && i > 0 {
                name.push('_');
            }
            name.push(c.to_ascii_uppercase());
        }
        s += &format!("#define FN_{name} {}u\n", f as u32);
    }
    let sig = |f: F| {
        let g = f.sig();
        g.args.len() as u32 | g.args.iter().enumerate().map(|(i, k)| u32::from(*k == Kind::Text) << (4 + i)).sum::<u32>() | u32::from(g.ret == Kind::Text) << 8
    };
    s += &format!("#define FN_COUNT {}u\n", F::ALL.len());
    s += &format!("#define FN_SIGS {{{}}}\n", F::ALL.iter().map(|&f| format!("{}u", sig(f))).collect::<Vec<_>>().join(", "));
    s
}

#[cfg(test)]
#[path = "ukl_tests.rs"]
mod tests;
