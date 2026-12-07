//! Raw-byte and TOCTOU live-mutation fuzzing targets for memory-mapped tapes and block structures.
//!
//! Each target enforces the mapped trust-boundary invariants:
//! - No out-of-bounds reads/writes (caught immediately under ASan/guard pages).
//! - No infinite loops or superlinear/quadratic work (bounded time & step checks).
//! - Every returned span/node index obeys structural bounds (`start <= end <= source_len`,
//!   `i < end_of(i) <= nodes`, `first_child < nodes`, `parent < nodes`).
//! - Controlled panics on corrupt non-tape block headers (`Rel::get_in`, `NodeIndex::in_slice`, etc.)
//!   are caught as acceptable controlled crashes rather than memory safety bugs.

use std::sync::{Arc, OnceLock};
use std::time::Instant;

use rerail_clif::view::TapeView;
use rerail_tape_format::aux_index::AuxIndex;
use rerail_tape_format::f16::{self, Lang, Node, StoredPresence, Written, g17};
use rerail_tape_format::newlines::{self, Terminators};
use rerail_tape_format::reads::{self as rt, NONE};
use rerail_tape_format::tape::{CodeTable, Entry};
use rerail_tape_format::view_reads::Tape as ViewTape;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MappedTarget {
    /// Default engine tape format: Format `17p` (`places: true, lines: false`, stride = 12,
    /// inline `PLACES` + `SIDE_PLACES`, `aux_index`, and `E_AT` E-list + granule list).
    TapeF17P,
    /// Format `17l` (`places: false, lines: true`, stride = 15, `LINE_GROUPS_AT != 0` with
    /// `SIDE_LINES`/`SIDE_ENDS`, places via `aux_index`).
    TapeF17L,
    /// Format `17` / `17lp` (`places: true, lines: true`, stride = 12, both `PLACES` and
    /// `LINE_GROUPS_AT != 0` + `aux_index` + `E_AT`).
    TapeF17,
    TapeF16,
    TapeF16Z,
    AuxNewlines,
    Blocks,
}

impl MappedTarget {
    pub const ALL: &'static [MappedTarget] = &[
        MappedTarget::TapeF17P,
        MappedTarget::TapeF17L,
        MappedTarget::TapeF17,
        MappedTarget::TapeF16,
        MappedTarget::TapeF16Z,
        MappedTarget::AuxNewlines,
        MappedTarget::Blocks,
    ];

    pub fn label(self) -> &'static str {
        match self {
            MappedTarget::TapeF17P => "mapped-tape-f17p",
            MappedTarget::TapeF17L => "mapped-tape-f17l",
            MappedTarget::TapeF17 => "mapped-tape-f17",
            MappedTarget::TapeF16 => "mapped-tape-f16",
            MappedTarget::TapeF16Z => "mapped-tape-f16z",
            MappedTarget::AuxNewlines => "mapped-aux-newlines",
            MappedTarget::Blocks => "mapped-blocks",
        }
    }

    pub fn from_label(label: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|t| t.label() == label)
    }
}

struct SharedFixture {
    lang: Lang,
    f16_bytes: Vec<u8>,
    f16_view: TapeView,
    f17p_bytes: Vec<u8>,
    f17p_view: TapeView,
    f17l_bytes: Vec<u8>,
    f17l_view: TapeView,
    f17_bytes: Vec<u8>,
    f17_view: TapeView,
    f16z_bytes: Vec<u8>,
    f16z_view: TapeView,
    aux_bytes: Vec<u8>,
    lines_bytes: Vec<u8>,
    atoms_words: Vec<u64>,
    plan_output_bytes: Vec<u8>,
    _reads: rerail_clif::jit::Reads,
    jit: JitFns,
}

// SAFETY: JitFns holds immutable function pointers into `_reads`'s JIT code memory, which lives
// inside the `OnceLock<SharedFixture>` for the lifetime of the process.
unsafe impl Sync for SharedFixture {}
unsafe impl Send for SharedFixture {}

#[derive(Clone, Copy)]
struct JitFns {
    size: extern "C" fn(*const u8, *const TapeView, *const u8, u32) -> u32,
    number: extern "C" fn(*const u8, *const TapeView, *const u8, u32) -> u32,
    start: extern "C" fn(*const u8, *const TapeView, *const u8, u32) -> u32,
    end: extern "C" fn(*const u8, *const TapeView, *const u8, u32) -> u32,
    parent: extern "C" fn(*const u8, *const TapeView, *const u8, u32) -> u32,
    end_of: extern "C" fn(*const u8, *const TapeView, *const u8, u32) -> u32,
    next: extern "C" fn(*const u8, *const TapeView, *const u8, u32) -> u32,
    first_child: extern "C" fn(*const u8, *const TapeView, *const u8, u32) -> u32,
    child_count: extern "C" fn(*const u8, *const TapeView, *const u8, u32) -> u32,
    line: extern "C" fn(*const u8, *const TapeView, *const u8, u32) -> u32,
    line_start: extern "C" fn(*const u8, *const TapeView, *const u8, u32) -> u32,
    has_kind: extern "C" fn(*const u8, *const TapeView, *const u8, u32, u32) -> u32,
    place: extern "C" fn(*const u8, *const TapeView, *const u8, u32) -> u32,
    place_past_comments: extern "C" fn(*const u8, *const TapeView, *const u8, u32) -> u32,
}

fn append_synthetic_e_and_g(home: &mut Vec<u8>, n: usize) {
    let e_at = home.len().next_multiple_of(8);
    home.resize(e_at, 0);
    let side_blocks = n.div_ceil(rt::f17::SIDE_BLOCK as usize);
    let differ: Vec<(u32, u32)> = (1..n as u32).step_by(7).map(|i| (i, i % 19)).collect();
    let escaped: Vec<(u32, u32)> = (0..n as u32).step_by(17).map(|i| (i, 0)).collect();
    let gs: Vec<(u32, u32)> = (1..n as u32).step_by(13).take(16).map(|i| (i, 0)).collect();

    let mut tail = vec![0u8; 24];
    for (k, list) in [&differ, &escaped].into_iter().enumerate() {
        let starts = e_at + tail.len();
        let mut j = 0usize;
        for blk in 0..=side_blocks {
            while j < list.len() && (list[j].0 as usize) < blk * rt::f17::SIDE_BLOCK as usize {
                j += 1;
            }
            tail.extend_from_slice(&(j as u32).to_le_bytes());
        }
        let entries = e_at + tail.len();
        for &(node, val) in list {
            tail.extend_from_slice(&node.to_le_bytes());
            tail.extend_from_slice(&val.to_le_bytes());
        }
        tail[8 * k..8 * k + 4].copy_from_slice(&(starts as u32).to_le_bytes());
        tail[8 * k + 4..8 * k + 8].copy_from_slice(&(entries as u32).to_le_bytes());
    }
    let g_entries = e_at + tail.len();
    tail[16..20].copy_from_slice(&(g_entries as u32).to_le_bytes());
    tail[20..24].copy_from_slice(&(gs.len() as u32).to_le_bytes());
    for (node, parent_g) in gs {
        tail.extend_from_slice(&node.to_le_bytes());
        tail.extend_from_slice(&parent_g.to_le_bytes());
    }
    home.extend_from_slice(&tail);
    home[g17::E_AT..g17::E_AT + 4].copy_from_slice(&(e_at as u32).to_le_bytes());
}

fn fixture() -> &'static SharedFixture {
    static FIX: OnceLock<SharedFixture> = OnceLock::new();
    FIX.get_or_init(|| {
        let entries: Vec<Entry> = (0..320u16)
            .map(|k| Entry {
                kind: k,
                field: k % 17,
                flags: 0,
                alias: None,
                classes: Vec::new(),
            })
            .collect();
        let table = CodeTable::new(entries);
        let lang = Lang::new(table, [1, 1, 1], 1).unwrap();

        // 260 named siblings under root forces wide-family `STEP_SAME` and `SIDE_PLACES` escapes in 17p.
        let n_leaves = 260usize;
        let mut source = Vec::new();
        let mut nodes = Vec::with_capacity(n_leaves + 1);
        nodes.push(Node { number: 3, start: 0, end: 0, subtree_end: n_leaves + 1 });
        for i in 0..n_leaves {
            let start = source.len() as u64;
            if i == 10 {
                // Multi-line leaf so `17l` / `17lp` emit `SIDE_ENDS`.
                source.extend_from_slice(b"multi\nline\nleaf\nwith\nfive\n");
            } else if i == 25 {
                // > 255 newlines in one step so `17l` / `17lp` emit `SIDE_LINES`.
                source.extend(std::iter::repeat_n(b'\n', 260));
                source.extend_from_slice(b"far ");
            } else if i % 4 == 0 {
                source.extend_from_slice(b"tok_line\n");
            } else {
                source.extend_from_slice(b"ab ");
            }
            let end = source.len() as u64;
            let code = if i % 9 == 0 { 290 } else { (i % 180) as u32 };
            nodes.push(Node { number: code, start, end, subtree_end: i + 2 });
        }
        nodes[0].end = source.len() as u64;

        let code_sets = rerail_tape_format::aux_index::CodeSets {
            named: lang.named_codes().to_vec(),
            comments: rerail_tape_format::aux_index::named_codes(320, |c| c % 19 == 0),
        };

        let mut w16 = f16::write_present(
            &lang,
            nodes.len(),
            &source,
            Terminators::Lf,
            0,
            rerail_tape_format::Format::F16,
            |i| nodes[i],
        )
        .unwrap();
        let aux_bytes = {
            let Written::F16(ref t) = w16 else { panic!("expected F16") };
            rerail_tape_format::aux_index::build(
                &t.reader(&lang).unwrap(),
                &source,
                0,
                &code_sets,
                rerail_tape_format::aux_index::Sections::ALL,
            )
            .unwrap()
        };
        w16.lay_aux(&aux_bytes).unwrap();
        let Written::F16(t16) = w16 else { panic!("expected F16") };
        let f16_bytes = t16.home().to_vec();
        let f16_view = f16::view_in_place(&f16_bytes, &lang).unwrap();

        let mut w16z = f16::write_present(
            &lang,
            nodes.len(),
            &source,
            Terminators::Lf,
            0,
            rerail_tape_format::Format::F16Z,
            |i| nodes[i],
        )
        .unwrap();
        w16z.lay_aux(&aux_bytes).unwrap();
        let Written::F16Z(t16z) = w16z else { panic!("expected F16Z") };
        let f16z_bytes = t16z.home().to_vec();
        let f16z_view = t16z.view(&lang).unwrap();

        // Genuine Format `17p` (default: places held, stride = 12, no line groups) + aux + E_AT lists.
        let mut w17p = f16::write_present(
            &lang,
            nodes.len(),
            &source,
            Terminators::Lf,
            0,
            rerail_tape_format::Format::F17P,
            |i| nodes[i],
        )
        .unwrap();
        w17p.lay_aux(&aux_bytes).unwrap();
        let Written::F17(t17p_base) = w17p else { panic!("expected F17P") };
        let mut f17p_bytes = t17p_base.bytes().to_vec();
        append_synthetic_e_and_g(&mut f17p_bytes, nodes.len());
        let t17p = g17::Tape17::from_bytes(&f17p_bytes).unwrap();
        let f17p_view = t17p.view(&lang).unwrap();

        // Genuine Format `17l` (`places: false, lines: true`, stride = 15, `LINE_GROUPS_AT != 0`) + aux.
        let mut w17l = f16::write_present(
            &lang,
            nodes.len(),
            &source,
            Terminators::Lf,
            0,
            rerail_tape_format::Format::F17L,
            |i| nodes[i],
        )
        .unwrap();
        w17l.lay_aux(&aux_bytes).unwrap();
        let Written::F17(t17l) = w17l else { panic!("expected F17L") };
        let f17l_bytes = t17l.bytes().to_vec();
        let f17l_view = t17l.view(&lang).unwrap();

        // Genuine Format `17` / `17lp` (`places: true, lines: true`, stride = 12, `LINE_GROUPS_AT != 0`) + aux + E_AT.
        let mut w17 = f16::write_present(
            &lang,
            nodes.len(),
            &source,
            Terminators::Lf,
            0,
            rerail_tape_format::Format::F17_ALL,
            |i| nodes[i],
        )
        .unwrap();
        w17.lay_aux(&aux_bytes).unwrap();
        let Written::F17(t17_base) = w17 else { panic!("expected F17_ALL") };
        let mut f17_bytes = t17_base.bytes().to_vec();
        append_synthetic_e_and_g(&mut f17_bytes, nodes.len());
        let t17 = g17::Tape17::from_bytes(&f17_bytes).unwrap();
        let f17_view = t17.view(&lang).unwrap();

        let lines_bytes = newlines::Lines::of(&source, Terminators::Lf).bytes().to_vec();

        let atoms_words = {
            let mut w = rerail_blocks::atoms::AtomsW::anon(0, 16, 1024);
            let _ = w.append("alpha", 0x1111_2222_3333_4444);
            let _ = w.append("beta", 0x5555_6666_7777_8888);
            let blk = w.block();
            let used = blk.used();
            let mut words = vec![0u64; used.div_ceil(8)];
            // SAFETY: `words` is 8-aligned and has at least `used` bytes.
            unsafe {
                std::ptr::copy_nonoverlapping(blk.extent_bytes().as_ptr(), words.as_mut_ptr().cast::<u8>(), used);
            }
            words
        };
        let plan_output_bytes = {
            use crate::code_rule_dsl::logic::plan::output::{Builder, Doc, col};
            let mut b = Builder::new(0, false);
            let s0 = i64::from(b.text("alpha"));
            let s1 = i64::from(b.text("beta"));
            b.place(-2, "src/lib.rs", 10);
            b.doc(1, &Doc { path: Some("src/lib.rs".into()), first: Some(0) });
            b.rows_as_is("r:demo", &[col::TEXT, col::INT], &[s0, 42, s1, 99]);
            b.finish()
        };

        type Fn4 = extern "C" fn(*const u8, *const TapeView, *const u8, u32) -> u32;
        type Fn5 = extern "C" fn(*const u8, *const TapeView, *const u8, u32, u32) -> u32;
        let reads = rerail_clif::jit::Reads::new();
        let jit = unsafe {
            JitFns {
                size: std::mem::transmute::<*const u8, Fn4>(reads.function("tape_size")),
                number: std::mem::transmute::<*const u8, Fn4>(reads.function("tape_number")),
                start: std::mem::transmute::<*const u8, Fn4>(reads.function("tape_start")),
                end: std::mem::transmute::<*const u8, Fn4>(reads.function("tape_end")),
                parent: std::mem::transmute::<*const u8, Fn4>(reads.function("tape_parent")),
                end_of: std::mem::transmute::<*const u8, Fn4>(reads.function("tape_end_of")),
                next: std::mem::transmute::<*const u8, Fn4>(reads.function("tape_next")),
                first_child: std::mem::transmute::<*const u8, Fn4>(reads.function("tape_first_child")),
                child_count: std::mem::transmute::<*const u8, Fn4>(reads.function("tape_child_count")),
                line: std::mem::transmute::<*const u8, Fn4>(reads.function("tape_line")),
                line_start: std::mem::transmute::<*const u8, Fn4>(reads.function("tape_line_start")),
                has_kind: std::mem::transmute::<*const u8, Fn5>(reads.function("tape_has_kind")),
                place: std::mem::transmute::<*const u8, Fn4>(reads.function("tape_place")),
                place_past_comments: std::mem::transmute::<*const u8, Fn4>(reads.function("tape_place_past_comments")),
            }
        };

        SharedFixture {
            lang,
            f16_bytes,
            f16_view,
            f17p_bytes,
            f17p_view,
            f17l_bytes,
            f17l_view,
            f17_bytes,
            f17_view,
            f16z_bytes,
            f16z_view,
            aux_bytes,
            lines_bytes,
            atoms_words,
            plan_output_bytes,
            _reads: reads,
            jit,
        }
    })
}

/// Apply compact, deterministic mutations to `dst` driven by fuzzer `input` bytes.
/// Simulates arbitrary post-load TOCTOU modification of a memory-mapped file.
fn apply_mutations(dst: &mut [u8], input: &[u8]) {
    let len = dst.len();
    if len == 0 || input.is_empty() {
        return;
    }
    let mut i = 0;
    let mut ops = 0;
    while i + 3 <= input.len() && ops < 64 {
        let op = input[i];
        let pos_raw = u16::from_le_bytes([input[i + 1], input[i + 2]]) as usize;
        let at = pos_raw % len;
        i += 3;
        ops += 1;
        match op & 7 {
            0 => {
                // Single-byte overwrite
                if let Some(&val) = input.get(i) {
                    dst[at] = val;
                    i += 1;
                }
            }
            1 => {
                // Single-byte XOR
                if let Some(&val) = input.get(i) {
                    dst[at] ^= val;
                    i += 1;
                }
            }
            2 => {
                // 32-bit extreme word write
                let extremes = [0u32, 1, 32, 254, 255, 0x7fff_ffff, 0x8000_0000, u32::MAX];
                let val = extremes[(op as usize >> 3) % extremes.len()];
                if at + 4 <= len {
                    dst[at..at + 4].copy_from_slice(&val.to_le_bytes());
                }
            }
            3 => {
                // Flood short span with 0xff
                let span = ((op as usize >> 3) + 1).min(len - at);
                dst[at..at + span].fill(0xff);
            }
            4 => {
                // Zero short span
                let span = ((op as usize >> 3) + 1).min(len - at);
                dst[at..at + span].fill(0x00);
            }
            5 => {
                // Splice literal bytes from input
                let take = ((op as usize >> 3) + 1).min(input.len() - i).min(len - at);
                dst[at..at + take].copy_from_slice(&input[i..i + take]);
                i += take;
            }
            6 => {
                // 32-bit arbitrary word from input
                if i + 4 <= input.len() && at + 4 <= len {
                    dst[at..at + 4].copy_from_slice(&input[i..i + 4]);
                    i += 4;
                }
            }
            _ => {
                // Invert a byte range
                let span = ((op as usize >> 3) + 1).min(len - at);
                for b in &mut dst[at..at + span] {
                    *b = !*b;
                }
            }
        }
    }
}

fn check_tape_reads(label: &str, tape: &[u8], base_view: &TapeView, jit: &JitFns) -> Result<(), String> {
    use rerail_clif::view::cache;
    let mut v = *base_view;
    let zc_buf = if v.format == rerail_clif::view::F16Z_FORMAT {
        let blocks = v.nodes.div_ceil(rerail_clif::view::F16Z_BLOCK).clamp(1, 64);
        let entry_max = (v.columns[3] as usize).clamp(4096, 1 << 20);
        let spec = cache::Spec::new(3, blocks + 2, entry_max);
        let mut buf = vec![0u8; spec.bytes()];
        if spec.init(&mut buf).is_err() {
            return Ok(());
        }
        v.columns[3] = spec.entry_bytes() as u32;
        v.columns[4] = 1;
        buf
    } else {
        vec![0u8; 64]
    };

    let zc = zc_buf.as_ptr();
    let t_ptr = tape.as_ptr();
    let v_ptr = &v as *const TapeView;
    let n = v.nodes.min(2048);
    let src_len = v.source_len;
    let started = Instant::now();

    let r = ViewTape::new(tape, &v, zc);
    for i in 0..n {
        let _ = r.size(i);
        let _ = r.number(i);
        let s = r.start(i);
        let e = r.end(i);
        if s > e || e > src_len {
            return Err(format!("{label}: Rust span out of bounds at {i}: {s}..{e} (source_len={src_len})"));
        }
        let p = r.parent(i);
        if p != NONE && p >= v.nodes {
            return Err(format!("{label}: Rust parent out of bounds at {i}: {p} (nodes={})", v.nodes));
        }
        let eo = r.end_of(i);
        if eo <= i || eo > v.nodes {
            return Err(format!("{label}: Rust end_of invalid at {i}: {eo} (nodes={})", v.nodes));
        }
        let fc = r.first_child(i);
        if fc != NONE && fc >= v.nodes {
            return Err(format!("{label}: Rust first_child OOB at {i}: {fc} (nodes={})", v.nodes));
        }
        if v.lines != 0 {
            let _ = rt::f16::line(tape, &v, s);
            let _ = rt::f16::line_start(tape, &v, i);
        }
        if v.presence != 0 {
            let _ = rt::has_kind(tape, &v, NONE, i);
            let _ = rt::place(tape, &v, i, false, |x| r.parent(x), |x| r.number(x), |x| r.end_of(x));
            let _ = rt::place(tape, &v, i, true, |x| r.parent(x), |x| r.number(x), |x| r.end_of(x));
        }

        // CLIF JIT reads on the same node
        let _ = (jit.size)(t_ptr, v_ptr, zc, i);
        let _ = (jit.number)(t_ptr, v_ptr, zc, i);
        let js = (jit.start)(t_ptr, v_ptr, zc, i);
        let je = (jit.end)(t_ptr, v_ptr, zc, i);
        if js > je || je > src_len {
            return Err(format!("{label}: JIT span out of bounds at {i}: {js}..{je} (source_len={src_len})"));
        }
        let jp = (jit.parent)(t_ptr, v_ptr, zc, i);
        if jp != NONE && jp >= v.nodes {
            return Err(format!("{label}: JIT parent OOB at {i}: {jp} (nodes={})", v.nodes));
        }
        let jeo = (jit.end_of)(t_ptr, v_ptr, zc, i);
        if jeo <= i || jeo > v.nodes {
            return Err(format!("{label}: JIT end_of invalid at {i}: {jeo} (nodes={})", v.nodes));
        }
        let jfc = (jit.first_child)(t_ptr, v_ptr, zc, i);
        if jfc != NONE && jfc >= v.nodes {
            return Err(format!("{label}: JIT first_child OOB at {i}: {jfc} (nodes={})", v.nodes));
        }
        let _ = (jit.next)(t_ptr, v_ptr, zc, i);
        let _ = (jit.child_count)(t_ptr, v_ptr, zc, i);
        if v.lines != 0 {
            let _ = (jit.line)(t_ptr, v_ptr, zc, js);
            let _ = (jit.line_start)(t_ptr, v_ptr, zc, i);
        }
        if v.presence != 0 {
            let _ = (jit.has_kind)(t_ptr, v_ptr, zc, NONE, i);
            let _ = (jit.place)(t_ptr, v_ptr, zc, i);
            let _ = (jit.place_past_comments)(t_ptr, v_ptr, zc, i);
        }

        if started.elapsed().as_millis() > 250 {
            return Err(format!("{label}: superlinear tape read time ({:?}) for {n} nodes", started.elapsed()));
        }
    }
    Ok(())
}

fn exercise_aux(bytes: &[u8]) -> Result<(), String> {
    let started = Instant::now();
    if let Ok(ax) = AuxIndex::read(bytes) {
        for idx in 0..16u32 {
            let _ = ax.leaf_rank(idx);
            let _ = ax.leaf_node(idx);
            let _ = ax.term_of_leaf(idx);
            let _ = ax.term(idx);
            let _ = ax.by_hash(idx);
            let _ = ax.hash_lower_bound(u64::from(idx));
            let _ = ax.named(idx);
            let _ = ax.comment(idx);
            let _ = ax.eighth(idx, 1);
            let _ = ax.eighth_at_or_before(idx, 64);
            let _ = ax.eighth_past_comments(idx, 64);
            let _ = ax.count(idx);
            let _ = ax.rare_range(idx);
            let _ = ax.rare_node(idx);
        }
    }
    if started.elapsed().as_millis() > 250 {
        return Err(format!("mapped-aux: superlinear read time ({:?})", started.elapsed()));
    }
    Ok(())
}

fn exercise_newlines(bytes: &[u8]) -> Result<(), String> {
    let started = Instant::now();
    if newlines::check(bytes, 1 << 20).is_ok() {
        let _ = newlines::count(bytes);
        for x in [0u32, 1, 17, 255, 4096, u32::MAX] {
            let _ = newlines::line(bytes, x);
        }
        for k in [0u32, 1, 2, 10, 1000, u32::MAX] {
            let _ = newlines::start(bytes, k);
        }
    }
    if started.elapsed().as_millis() > 250 {
        return Err(format!("mapped-newlines: superlinear read time ({:?})", started.elapsed()));
    }
    Ok(())
}

fn exercise_f17_extras(label: &str, bytes: &[u8], view: &TapeView, lang: &Lang) -> Result<(), String> {
    use rerail_tape_format::tape::{CodeBits, CodeSet, Tape};
    let started = Instant::now();
    let s17 = rt::f17::S { t: bytes, v: view };
    let n = view.nodes.min(512);
    for i in [0u32, 1, 11, 12, 239, 240, n.saturating_sub(1)] {
        if i < view.nodes {
            let _ = s17.place(i);
            let _ = s17.line(i);
            let _ = s17.end_line(i);
        }
    }
    let _ = s17.walk(0, n).count();
    let _ = s17.kept(0, n, [0; 32]).count();
    s17.parents(0, n, |_, _| {});
    // Exercise `F17` trait methods (including `held_e`, `held_e_escaped`, `held_g_len`, `held_g`, `match_groups_in`).
    if let Ok(reader) = g17::read_in_place(bytes, lang) {
        for i in [0usize, 1, 7, 17, n.saturating_sub(1) as usize] {
            if i < reader.len() {
                let _ = reader.held_place(i);
                let _ = reader.held_e(i);
                let _ = reader.held_e_escaped(i);
            }
        }
        if let Some(gl) = reader.held_g_len() {
            for k in 0..gl.min(32) {
                let _ = reader.held_g(k);
            }
        }
        let set = CodeSet::Few(&[290]);
        reader.match_groups_in(&set, &|_| true, |_, _| {});
        let pass = CodeBits::new(320, |c| c == 290);
        let _ = reader.preorder_kept(0, &pass).take(64).count();
    }
    if started.elapsed().as_millis() > 250 {
        return Err(format!("{label}: superlinear f17 extra read time ({:?})", started.elapsed()));
    }
    Ok(())
}

pub fn check(target: MappedTarget, bytes: &[u8]) -> Result<(), String> {
    let fix = fixture();
    match target {
        MappedTarget::TapeF17P => {
            use rerail_tape_format::tape::{CodeSet, Tape};
            // Mode 1: Raw arbitrary bytes parsed as Format 17p / 17
            if let Ok(t17) = g17::Tape17::from_bytes(bytes)
                && let Ok(v) = t17.view(&fix.lang)
            {
                check_tape_reads("f17p-raw", bytes, &v, &fix.jit)?;
                exercise_f17_extras("f17p-raw", bytes, &v, &fix.lang)?;
            }
            // Mode 2: TOCTOU post-load mutation of genuine Format 17p (places held, stride=12, aux + E_AT!)
            // Open `F17` reader BEFORE mutating to exercise TOCTOU on `held_e`, `held_g_len`, `held_g`, `match_groups_in`.
            let mut mutated = fix.f17p_bytes.clone();
            {
                let mut_ptr = mutated.as_mut_ptr();
                let mut_len = mutated.len();
                let reader = g17::read_in_place(&mutated, &fix.lang).expect("valid 17p fixture");
                // SAFETY: exclusive ownership of `mutated` inside this scope; simulates concurrent mmap mutation.
                unsafe {
                    apply_mutations(std::slice::from_raw_parts_mut(mut_ptr, mut_len), bytes);
                }
                for i in [0usize, 1, 7, 17, 240, 260] {
                    if i < reader.len() {
                        let _ = reader.held_place(i);
                        let _ = reader.held_e(i);
                        let _ = reader.held_e_escaped(i);
                        let _ = reader.subtree_end(i);
                    }
                }
                if let Some(gl) = reader.held_g_len() {
                    for k in 0..gl.min(32) {
                        let _ = reader.held_g(k);
                    }
                }
                let set = CodeSet::Few(&[290]);
                reader.match_groups_in(&set, &|_| true, |_, _| {});
            }
            check_tape_reads("f17p-toctou", &mutated, &fix.f17p_view, &fix.jit)?;
            exercise_f17_extras("f17p-toctou", &mutated, &fix.f17p_view, &fix.lang)?;
            // Mode 3: Fuzzed `TapeView` fields (stride / columns[3] / side[0]) on mutated 17p bytes.
            if bytes.len() >= 4 {
                let mut bad_v = fix.f17p_view;
                bad_v.stride = u32::from(bytes[0] % 20);
                bad_v.columns[3] = u32::from(bytes[1] & 3);
                if bytes[2] & 1 != 0 {
                    bad_v.side[0] = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
                }
                let s17 = rt::f17::S { t: &mutated, v: &bad_v };
                for i in [0u32, 1, 11, 12, 240] {
                    let _ = s17.place(i);
                    let _ = s17.start(i);
                    let _ = s17.parent(i);
                    let _ = (fix.jit.start)(mutated.as_ptr(), &bad_v, std::ptr::null(), i);
                    let _ = (fix.jit.place)(mutated.as_ptr(), &bad_v, std::ptr::null(), i);
                    let _ = (fix.jit.parent)(mutated.as_ptr(), &bad_v, std::ptr::null(), i);
                }
            }
            Ok(())
        }
        MappedTarget::TapeF17L => {
            // Mode 1: Raw arbitrary bytes parsed as Format 17l (stride=15, line groups, places via aux)
            if let Ok(t17) = g17::Tape17::from_bytes(bytes)
                && let Ok(v) = t17.view(&fix.lang)
            {
                check_tape_reads("f17l-raw", bytes, &v, &fix.jit)?;
                exercise_f17_extras("f17l-raw", bytes, &v, &fix.lang)?;
            }
            // Mode 2: TOCTOU post-load mutation of genuine Format 17l (stride=15 + LINE_GROUPS + SIDE_LINES/ENDS + aux)
            let mut mutated = fix.f17l_bytes.clone();
            apply_mutations(&mut mutated, bytes);
            check_tape_reads("f17l-toctou", &mutated, &fix.f17l_view, &fix.jit)?;
            exercise_f17_extras("f17l-toctou", &mutated, &fix.f17l_view, &fix.lang)?;
            Ok(())
        }
        MappedTarget::TapeF17 => {
            use rerail_tape_format::tape::{CodeSet, Tape};
            // Mode 1: Raw arbitrary bytes parsed as Format 17 / 17lp (places + line groups + E_AT)
            if let Ok(t17) = g17::Tape17::from_bytes(bytes)
                && let Ok(v) = t17.view(&fix.lang)
            {
                check_tape_reads("f17lp-raw", bytes, &v, &fix.jit)?;
                exercise_f17_extras("f17lp-raw", bytes, &v, &fix.lang)?;
            }
            // Mode 2: TOCTOU post-load mutation of genuine Format 17lp (open reader BEFORE mutating)
            let mut mutated = fix.f17_bytes.clone();
            {
                let mut_ptr = mutated.as_mut_ptr();
                let mut_len = mutated.len();
                let reader = g17::read_in_place(&mutated, &fix.lang).expect("valid 17lp fixture");
                // SAFETY: exclusive ownership of `mutated` inside this scope; simulates concurrent mmap mutation.
                unsafe {
                    apply_mutations(std::slice::from_raw_parts_mut(mut_ptr, mut_len), bytes);
                }
                for i in [0usize, 1, 11, 26, 48, 240, 260] {
                    if i < reader.len() {
                        let _ = reader.held_place(i);
                        let _ = reader.held_line(i);
                        let _ = reader.held_end_line(i);
                        let _ = reader.held_e(i);
                        let _ = reader.held_e_escaped(i);
                    }
                }
                if let Some(gl) = reader.held_g_len() {
                    for k in 0..gl.min(32) {
                        let _ = reader.held_g(k);
                    }
                }
                let set = CodeSet::Few(&[290]);
                reader.match_groups_in(&set, &|_| true, |_, _| {});
            }
            check_tape_reads("f17lp-toctou", &mutated, &fix.f17_view, &fix.jit)?;
            exercise_f17_extras("f17lp-toctou", &mutated, &fix.f17_view, &fix.lang)?;
            Ok(())
        }
        MappedTarget::TapeF16 => {
            // Mode 1: Raw arbitrary bytes parsed as F16
            if let Ok(v) = f16::view_in_place(bytes, &fix.lang) {
                check_tape_reads("f16-raw", bytes, &v, &fix.jit)?;
            }
            // Mode 2: TOCTOU post-load mutation of valid F16 tape
            let mut mutated = fix.f16_bytes.clone();
            apply_mutations(&mut mutated, bytes);
            check_tape_reads("f16-toctou", &mutated, &fix.f16_view, &fix.jit)?;
            Ok(())
        }
        MappedTarget::TapeF16Z => {
            // Mode 1: Raw arbitrary bytes parsed as F16Z
            if let Ok(tz) = f16::Tape16Z::from_bytes(Arc::new(bytes.to_vec()))
                && let Ok(v) = tz.view(&fix.lang)
            {
                check_tape_reads("f16z-raw", tz.home(), &v, &fix.jit)?;
            }
            // Mode 2: TOCTOU post-load mutation of valid F16Z tape
            let mut mutated = fix.f16z_bytes.clone();
            apply_mutations(&mut mutated, bytes);
            check_tape_reads("f16z-toctou", &mutated, &fix.f16z_view, &fix.jit)?;
            Ok(())
        }
        MappedTarget::AuxNewlines => {
            // Raw bytes
            exercise_aux(bytes)?;
            exercise_newlines(bytes)?;
            if let Some(p) = StoredPresence::of(bytes, &fix.lang) {
                let _ = p.has_kind(NONE, 0);
                let _ = p.has_kind(0, u16::MAX);
            }
            if bytes.len() >= 16 {
                let words: Vec<u32> = bytes
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|c| u32::from_le_bytes(*c))
                    .collect();
                if let Ok(ct) = CodeTable::over(Arc::new(words)) {
                    let _ = ct.number(Entry { kind: 1, field: 0, flags: 0, alias: None, classes: Vec::new() }.as_ref());
                }
            }
            // TOCTOU mutation of valid AuxIndex and valid newlines
            if !fix.aux_bytes.is_empty() {
                let mut mutated_aux = fix.aux_bytes.clone();
                apply_mutations(&mut mutated_aux, bytes);
                exercise_aux(&mutated_aux)?;
            }
            if !fix.lines_bytes.is_empty() {
                let mut mutated_nl = fix.lines_bytes.clone();
                apply_mutations(&mut mutated_nl, bytes);
                exercise_newlines(&mutated_nl)?;
            }
            Ok(())
        }
        MappedTarget::Blocks => {
            let started = Instant::now();
            // 1. PlanOutput
            if let Ok(img) = crate::code_rule_dsl::logic::plan::output::Image::one(bytes) {
                for (name, rel) in img.relations().take(32) {
                    let _ = name.len();
                    for c in 0..rel.width.min(8) {
                        let _ = rel.col(c).first();
                    }
                }
                let _ = img.place(0);
                let _ = img.place(i64::MAX);
            }
            // 2. ProgramImage
            if let Ok(img) = crate::code_rule_dsl::logic::program_image::Image::open(bytes) {
                let _ = img.find("a");
                let _ = img.find("nonexistent_probe");
                if img.atoms() > 0 {
                    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        let _ = img.text(crate::code_rule_dsl::logic::program_image::AtomId(img.atom_base()));
                    }));
                }
            }
            // 3. delta_core NodeIndex::in_slice, Rel::get_in, RelSpan::as_slice_in, pod::words
            if bytes.len() >= 16 {
                let aligned: Vec<u64> = bytes
                    .as_chunks::<8>()
                    .0
                    .iter()
                    .map(|c| u64::from_le_bytes(*c))
                    .collect();
                let abytes: &[u8] = unsafe {
                    std::slice::from_raw_parts(aligned.as_ptr() as *const u8, aligned.len() * 8)
                };
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let idx = rerail_blocks::relation::NodeIndex::in_slice(abytes, None);
                    let mut hint = 0u32;
                    let _ = idx.has(0, &mut hint);
                    let _ = idx.has(i64::MAX, &mut hint);
                }));
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let rel: &rerail_blocks::flat::Rel<u64> =
                        unsafe { &*(abytes.as_ptr() as *const rerail_blocks::flat::Rel<u64>) };
                    let _ = rel.get_in(abytes);
                }));
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let span: &rerail_blocks::flat::RelSpan<u64> =
                        unsafe { &*(abytes.as_ptr() as *const rerail_blocks::flat::RelSpan<u64>) };
                    let _ = span.as_slice_in(abytes);
                }));
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let n = aligned[0] as usize;
                    let at = (aligned[1] as usize) & 0xff;
                    let _ = rerail_blocks::gens::words::<u64>(abytes, at, n);
                }));
                // 4. Raw `Bloom::may_hold_hashed_in`
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let b: &rerail_blocks::bloom::Bloom =
                        unsafe { &*(abytes.as_ptr() as *const rerail_blocks::bloom::Bloom) };
                    let _ = b.may_hold_hashed_in(abytes, aligned[0]);
                    let _ = b.may_hold_hashed_in(abytes, u64::MAX);
                }));
                // 5. Raw `Runs::of` + `trace::State` (key_next cycle & index_probe bounds)
                if let Some(runs) = rerail_blocks::layer::Runs::of(abytes) {
                    let arity = runs.head.shape.arity().min(rerail_blocks::layer::MAX_COLS);
                    for i in 0..runs.len().min(8) {
                        for c in 0..arity.min(4) {
                            let _ = runs.get(i, c);
                        }
                        let _ = runs.diff(i);
                        let _ = runs.slot(i);
                        let _ = runs.key_next(0, i as u32);
                    }
                    let _ = runs.key(0);
                    let _ = runs.net_at(0);
                    let _ = runs.key_first(0, 42);
                    let _ = runs.bounds(0);
                    let _ = runs.net_of(aligned[0], |c| runs.get(0, c));
                    struct One<'a>(&'a [u8]);
                    impl rerail_blocks::gens::Reach for One<'_> {
                        fn block(&self, id: rerail_blocks::gens::Id) -> Option<&[u8]> {
                            (id == 1).then_some(self.0)
                        }
                    }
                    if arity > 0 {
                        let one = One(abytes);
                        if let Ok(state) = rerail_blocks::layer::State::chain(&one, Some(1), arity) {
                            let _ = state.probe_price(&[0]);
                            for _ in state.matching(&[rerail_blocks::ids::ColumnIndex::new(0)], &[42]).take(64) {}
                        }
                    }
                }
                // 6. Raw `Layer::new` + reads (inside catch_unwind for inner Relation RelSpans)
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    if let Ok(layer) = rerail_blocks::layer::Layer::new(abytes) {
                        let _ = layer.serves(&[0]);
                        let _ = layer.may_hold(&[0], &[42]);
                        let _ = layer.bloom(0);
                        let _ = layer.order_range(&[0], &[42]);
                        let _ = layer.part_rows(0);
                    }
                }));
            }
            // 7. TOCTOU mutation of a valid keyed `Runs` block (exercises header TOCTOU, full hash table, cyclic key_next)
            {
                use rerail_blocks::layer::{
                    IndexW, MAX_COLS, MAX_IX, MAX_KEY, NONE, Runs, ShapeW, State, init_runs,
                    runs_claim_in, runs_set_in,
                };
                #[repr(C, align(64))]
                struct RunsBuf([u8; 4096]);
                let mut buf = RunsBuf([0u8; 4096]);
                let mut types = [0u8; MAX_COLS];
                types[0] = 1;
                let mut order = [0u8; MAX_COLS];
                order[0] = 0;
                order[1] = 1;
                let mut indexes = [IndexW { kind: 0, ncols: 0, cols: [0; MAX_KEY] }; MAX_IX];
                indexes[0] = IndexW { kind: 1, ncols: 1, cols: [0; MAX_KEY] };
                let shape = ShapeW {
                    arity: 2,
                    partition: NONE,
                    levels: 0,
                    encoding: 0,
                    placement: 0,
                    retention: 0,
                    nidx: 1,
                    pad: 0,
                    types,
                    order,
                    indexes,
                };
                init_runs(&mut buf.0, &shape, 8);
                if let Some(first) = runs_claim_in(&mut buf.0, 3) {
                    runs_set_in(&mut buf.0, first, &[42, 1], 1);
                    runs_set_in(&mut buf.0, first + 1, &[42, 2], 1);
                    runs_set_in(&mut buf.0, first + 2, &[99, 3], 1);
                }
                {
                    let ptr = buf.0.as_mut_ptr();
                    let runs = Runs::of(&buf.0).expect("valid runs fixture");
                    // SAFETY: exclusive ownership of `buf` inside this scope; simulates concurrent mmap mutation.
                    unsafe {
                        apply_mutations(std::slice::from_raw_parts_mut(ptr, 4096), bytes);
                    }
                    let _ = runs.get(0, 0);
                    let _ = runs.get(1, 1);
                    let _ = runs.diff(0);
                    let _ = runs.key(0);
                    let _ = runs.slot(0);
                    let _ = runs.net_at(0);
                    let _ = runs.key_first(0, 42);
                    let _ = runs.key_next(0, 0);
                    let _ = runs.bounds(0);
                    let _ = runs.net_of(0x1234, |c| if c == 0 { 42 } else { 1 });
                }
                struct One<'a>(&'a [u8]);
                impl rerail_blocks::gens::Reach for One<'_> {
                    fn block(&self, id: rerail_blocks::gens::Id) -> Option<&[u8]> {
                        (id == 1).then_some(self.0)
                    }
                }
                let one = One(&buf.0);
                if let Ok(state) = State::chain(&one, Some(1), 2) {
                    let _ = state.probe_price(&[0]);
                    for _ in state.matching(&[rerail_blocks::ids::ColumnIndex::new(0)], &[42]).take(64) {}
                }
            }
            // 8. TOCTOU mutation of a valid `AtomsW` block (find_in, name_in, Ranged::of/find/name)
            {
                use rerail_blocks::atoms::{Ranged, find_in, name_in};
                let mut aligned_atoms = fix.atoms_words.clone();
                let abytes_mut = unsafe {
                    std::slice::from_raw_parts_mut(aligned_atoms.as_mut_ptr().cast::<u8>(), aligned_atoms.len() * 8)
                };
                apply_mutations(abytes_mut, bytes);
                let abytes: &[u8] = abytes_mut;
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let _ = find_in(abytes, "alpha", 0x1111_2222_3333_4444);
                    let _ = find_in(abytes, "missing", 0x9999_aaaa_bbbb_cccc);
                    let _ = name_in(abytes, 0);
                    let _ = name_in(abytes, 1);
                }));
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    if let Ok(mut ranged) = Ranged::of(|at, len| {
                        at.checked_add(len)
                            .and_then(|end| abytes.get(at..end))
                            .ok_or_else(|| "oob".to_string())
                    }) {
                        let _ = ranged.find("alpha", 0x1111_2222_3333_4444);
                        let _ = ranged.find("missing", 0x9999_aaaa_bbbb_cccc);
                        let _ = ranged.name(0);
                        let _ = ranged.name(1);
                    }
                }));
            }
            // 9. TOCTOU post-load mutation of a valid `PlanOutput` image (exercises Rel::col, Rel::types, string, place, doc, node)
            {
                use crate::code_rule_dsl::logic::plan::output::Image;
                if let Ok(img) = Image::one(&fix.plan_output_bytes) {
                    // SAFETY: `Image::one` owns its `Backing::Owned` buffer exclusively inside this scope;
                    // mutating through its pointer simulates post-load TOCTOU modification of a mapped PlanOutput.
                    let ptr = img.bytes().as_ptr().cast_mut();
                    let len = img.bytes().len();
                    unsafe {
                        apply_mutations(std::slice::from_raw_parts_mut(ptr, len), bytes);
                    }
                    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        for (name, rel) in img.relations().take(16) {
                            let _ = name.len();
                            let _ = rel.types();
                            for c in 0..rel.width.min(4) {
                                let _ = rel.col(c).first();
                            }
                        }
                        let _ = img.checked_string(0);
                        let _ = img.place(-2);
                        let _ = img.doc(1);
                        let _ = img.node(-2);
                    }));
                }
            }
            // 10. SQLite container segment (`segment_positions`), `RERAILB1` binary request, and ANE constant (`RRBITS01` on macOS)
            let _ = crate::content_store::segment_positions(bytes);
            let _ = rerail_workspace::code_rule_dsl::workspace::ingest::decode_buffer_request(bytes);
            #[cfg(target_os = "macos")]
            {
                let _ = rerail_accel::ane::package::read_constant::<Vec<u64>>(bytes);
            }
            if started.elapsed().as_millis() > 250 {
                return Err(format!("mapped-blocks: superlinear read time ({:?})", started.elapsed()));
            }
            Ok(())
        }
    }
}

#[test]
fn mapped_fuzz_targets_smoke() {
    // Verify all 5 fuzz targets execute cleanly in ordinary unit tests on empty, all-0x00,
    // all-0xff, and structured mutation inputs.
    let samples: [&[u8]; 4] = [
        b"",
        &[0x00; 128],
        &[0xff; 128],
        &[2, 0, 0, 2, 16, 0, 3, 64, 0, 4, 32, 0, 0, 8, 0, 0xff, 1, 12, 0, 0x55],
    ];
    for &target in MappedTarget::ALL {
        for sample in samples {
            check(target, sample).unwrap_or_else(|e| panic!("{}: {e}", target.label()));
        }
    }
}
