//! White-box exploit, TOCTOU live-mutation, leading+trailing `PROT_NONE` guard-page,
//! and GPU hardening tests for memory-mapped tapes (F16, F16Z, F17), newline indexes,
//! presence bitmaps, auxiliary indexes, and code tables.

use std::time::Instant;

use rerail_clif::view::TapeView;
use rerail_reads::tape::{self as rt, NONE};
use rerail_reads::view_reads::Tape as ViewTape;

use crate::aux_index::AuxIndex;
use crate::f16::{self, Lang, Node, Written, g17};
use crate::newlines::Terminators;
use crate::tape::{CodeTable, Entry};

// ---- Guard-page allocation (leading AND trailing 64 KiB PROT_NONE pages) ----------------------------

#[cfg(unix)]
mod pages {
    unsafe extern "C" {
        fn mmap(addr: *mut u8, len: usize, prot: i32, flags: i32, fd: i32, offset: i64) -> *mut u8;
        fn mprotect(addr: *mut u8, len: usize, prot: i32) -> i32;
        fn munmap(addr: *mut u8, len: usize) -> i32;
    }
    #[cfg(target_os = "macos")]
    const ANON: i32 = 0x1000;
    #[cfg(not(target_os = "macos"))]
    const ANON: i32 = 0x20;
    pub unsafe fn map(len: usize) -> *mut u8 {
        let p = unsafe { mmap(std::ptr::null_mut(), len, 3, 2 | ANON, -1, 0) };
        if p as isize == -1 { std::ptr::null_mut() } else { p }
    }
    pub unsafe fn guard(p: *mut u8, len: usize) -> bool {
        unsafe { mprotect(p, len, 0) == 0 }
    }
    pub unsafe fn unmap(p: *mut u8, len: usize) {
        unsafe { munmap(p, len) };
    }
}

#[cfg(windows)]
mod pages {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn VirtualAlloc(addr: *mut u8, len: usize, kind: u32, protect: u32) -> *mut u8;
        fn VirtualProtect(addr: *mut u8, len: usize, protect: u32, old: *mut u32) -> i32;
        fn VirtualFree(addr: *mut u8, len: usize, kind: u32) -> i32;
    }
    pub unsafe fn map(len: usize) -> *mut u8 {
        unsafe { VirtualAlloc(std::ptr::null_mut(), len, 0x3000, 0x04) }
    }
    pub unsafe fn guard(p: *mut u8, len: usize) -> bool {
        let mut old = 0;
        unsafe { VirtualProtect(p, len, 0x01, &mut old) != 0 }
    }
    pub unsafe fn unmap(p: *mut u8, _len: usize) {
        unsafe { VirtualFree(p, 0, 0x8000) };
    }
}

/// A buffer flanked by 64 KiB unreadable guard pages on BOTH sides.
/// `trailing()` places the payload's last byte flush against the trailing guard page;
/// `leading()` places the payload's first byte flush against the leading guard page.
struct GuardedBoth {
    map: *mut u8,
    span: usize,
    at: *mut u8,
    len: usize,
}

impl GuardedBoth {
    const GUARD: usize = 1 << 16;

    fn trailing(bytes: &[u8]) -> Self {
        let mid = bytes.len().max(1).next_multiple_of(Self::GUARD);
        let span = Self::GUARD + mid + Self::GUARD;
        let map = unsafe { pages::map(span) };
        assert!(!map.is_null(), "mmap failed");
        assert!(unsafe { pages::guard(map, Self::GUARD) }, "leading guard");
        assert!(unsafe { pages::guard(map.add(Self::GUARD + mid), Self::GUARD) }, "trailing guard");
        // Align down to 16 bytes only when needed? No: flush to the exact byte before the trailing guard
        // catches even a 1-byte over-read; `bytes` itself has 8-byte aligned length (next_multiple_of(16) for tapes).
        let at = unsafe { map.add(Self::GUARD + mid - bytes.len()) };
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), at, bytes.len()) };
        Self { map, span, at, len: bytes.len() }
    }

    fn leading(bytes: &[u8]) -> Self {
        let mid = bytes.len().max(1).next_multiple_of(Self::GUARD);
        let span = Self::GUARD + mid + Self::GUARD;
        let map = unsafe { pages::map(span) };
        assert!(!map.is_null(), "mmap failed");
        assert!(unsafe { pages::guard(map, Self::GUARD) }, "leading guard");
        assert!(unsafe { pages::guard(map.add(Self::GUARD + mid), Self::GUARD) }, "trailing guard");
        let at = unsafe { map.add(Self::GUARD) };
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), at, bytes.len()) };
        Self { map, span, at, len: bytes.len() }
    }

    fn as_slice(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.at, self.len) }
    }

    fn as_mut_slice(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.at, self.len) }
    }
}

impl Drop for GuardedBoth {
    fn drop(&mut self) {
        unsafe { pages::unmap(self.map, self.span) };
    }
}

// ---- Fixture builders --------------------------------------------------------------------------------

struct Fixture {
    lang: Lang,
    f16_bytes: Vec<u8>,
    f16_view: TapeView,
    /// Default engine format: Format `17p` (`places: true, lines: false`, stride = 12, inline
    /// `PLACES` + `SIDE_PLACES`, `aux_index`, and trailing `E_AT` E-list + granule list).
    f17p_bytes: Vec<u8>,
    f17p_view: TapeView,
    /// Format `17l` (`places: false, lines: true`, stride = 15, `LINE_GROUPS_AT != 0` with
    /// `SIDE_LINES`/`SIDE_ENDS`, places resolved via `aux_index`).
    f17l_bytes: Vec<u8>,
    f17l_view: TapeView,
    /// Format `17` / `17lp` (`places: true, lines: true`, stride = 12, both `PLACES` and
    /// `LINE_GROUPS_AT != 0` + `SIDE_LINES`/`SIDE_ENDS` + `aux_index` + `E_AT`).
    f17_bytes: Vec<u8>,
    f17_view: TapeView,
    f16z_bytes: Vec<u8>,
    f16z_view: TapeView,
}

/// Append a valid `E_AT` section (two `(starts, entries)` E-lists + granule list `(g_entries, g_count)`)
/// to a Format 17 home so `held_e`, `held_e_escaped`, `held_g_len`, and `held_g` are exercised.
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

fn make_fixture(n_leaves: usize) -> Fixture {
    // Use kind flags with named entries (entry.flags == 0 is named in `named_codes`) so Format 17p
    // actually exercises inline `PLACES`, wide-family `STEP_SAME`, and `SIDE_PLACES` escapes.
    let entries: Vec<Entry> = (0..320u16)
        .map(|k| Entry { kind: k, field: k % 17, flags: 0, alias: None, classes: Vec::new() })
        .collect();
    let table = CodeTable::new(entries);
    let lang = Lang::new(table, [1, 1, 1], 1).unwrap();
    let mut source = Vec::new();
    let mut nodes: Vec<Node> = Vec::with_capacity(n_leaves + 2);
    // Root spans the whole tree.
    let total_nodes = n_leaves + 1;
    nodes.push(Node { number: 3, start: 0, end: 0, subtree_end: total_nodes });
    for i in 0..n_leaves {
        let start = source.len() as u64;
        if i == 10 {
            // 5 newlines inside one leaf so `17l` / `17lp` emit `SIDE_ENDS` (>= 3 lines end delta).
            source.extend_from_slice(b"multi\nline\ntoken\nwith\nfive\nlines\n");
        } else if i == 25 {
            // > 255 newlines in one gap so `17l` / `17lp` emit `SIDE_LINES` (line step >= 255).
            source.extend(std::iter::repeat_n(b'\n', 260));
            source.extend_from_slice(b"far_line ");
        } else if i % 5 == 0 {
            source.extend_from_slice(b"ident_long_token\n");
        } else {
            source.extend_from_slice(b"x ");
        }
        let end = source.len() as u64;
        // Include escaped codes (>255) and normal codes.
        let code = if i % 11 == 0 { 300 } else { (i % 200) as u32 };
        nodes.push(Node { number: code, start, end, subtree_end: i + 2 });
    }
    nodes[0].end = source.len() as u64;

    let codes_set = crate::aux_index::CodeSets {
        named: lang.named_codes().to_vec(),
        comments: crate::aux_index::named_codes(320, |c| c % 19 == 0),
    };

    let mut w16 = f16::write_present(&lang, nodes.len(), &source, Terminators::Lf, 0, crate::Format::F16, |i| nodes[i]).unwrap();
    let aux = {
        let Written::F16(ref t) = w16 else { panic!("expected F16") };
        crate::aux_index::build(&t.reader(&lang).unwrap(), &source, 0, &codes_set, crate::aux_index::Sections::ALL).unwrap()
    };
    w16.lay_aux(&aux).unwrap();
    let Written::F16(t16) = w16 else { panic!("expected F16") };
    let f16_bytes = t16.home().to_vec();
    let f16_view = f16::view_in_place(&f16_bytes, &lang).unwrap();

    let mut w16z = f16::write_present(&lang, nodes.len(), &source, Terminators::Lf, 0, crate::Format::F16Z, |i| nodes[i]).unwrap();
    w16z.lay_aux(&aux).unwrap();
    let Written::F16Z(t16z) = w16z else { panic!("expected F16Z") };
    let f16z_bytes = t16z.home().to_vec();
    let f16z_view = t16z.view(&lang).unwrap();

    // Genuine Format `17p` (default: `places: true, lines: false`, stride = 12) + aux + E_AT lists.
    let mut w17p = f16::write_present(&lang, nodes.len(), &source, Terminators::Lf, 0, crate::Format::F17P, |i| nodes[i]).unwrap();
    w17p.lay_aux(&aux).unwrap();
    let Written::F17(t17p_base) = w17p else { panic!("expected F17P") };
    let mut f17p_bytes = t17p_base.bytes().to_vec();
    append_synthetic_e_and_g(&mut f17p_bytes, nodes.len());
    let t17p = g17::Tape17::from_bytes(&f17p_bytes).unwrap();
    let f17p_view = t17p.view(&lang).unwrap();
    assert_eq!(f17p_view.columns[3], 1, "17p must hold inline places");
    assert_eq!(f17p_view.stride, rt::f17::GROUP, "17p stride must be 12");
    assert_eq!(f17p_view.columns[4], 0, "17p must not hold line groups");

    // Genuine Format `17l` (`places: false, lines: true`, stride = 15, `LINE_GROUPS_AT != 0`) + aux.
    let mut w17l = f16::write_present(&lang, nodes.len(), &source, Terminators::Lf, 0, crate::Format::F17L, |i| nodes[i]).unwrap();
    w17l.lay_aux(&aux).unwrap();
    let Written::F17(t17l) = w17l else { panic!("expected F17L") };
    let f17l_bytes = t17l.bytes().to_vec();
    let f17l_view = t17l.view(&lang).unwrap();
    assert_eq!(f17l_view.columns[3], 0, "17l must not hold inline places");
    assert_eq!(f17l_view.stride, rt::f17::GROUP_NO_PLACES, "17l stride must be 15");
    assert_ne!(f17l_view.columns[4], 0, "17l must hold line groups");

    // Genuine Format `17` / `17lp` (`places: true, lines: true`, stride = 12, `LINE_GROUPS_AT != 0`) + aux + E_AT.
    let mut w17 = f16::write_present(&lang, nodes.len(), &source, Terminators::Lf, 0, crate::Format::F17_ALL, |i| nodes[i]).unwrap();
    w17.lay_aux(&aux).unwrap();
    let Written::F17(t17_base) = w17 else { panic!("expected F17_ALL") };
    let mut f17_bytes = t17_base.bytes().to_vec();
    append_synthetic_e_and_g(&mut f17_bytes, nodes.len());
    let t17 = g17::Tape17::from_bytes(&f17_bytes).unwrap();
    let f17_view = t17.view(&lang).unwrap();
    assert_eq!(f17_view.columns[3], 1, "17lp must hold inline places");
    assert_eq!(f17_view.stride, rt::f17::GROUP, "17lp stride must be 12");
    assert_ne!(f17_view.columns[4], 0, "17lp must hold line groups");

    Fixture { lang, f16_bytes, f16_view, f17p_bytes, f17p_view, f17l_bytes, f17l_view, f17_bytes, f17_view, f16z_bytes, f16z_view }
}

// ---- Multi-engine exercise: Rust reads + CLIF JIT + vectorized lanes.rs ------------------------------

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
    child: extern "C" fn(*const u8, *const TapeView, *const u8, u32, u32) -> u32,
    line: extern "C" fn(*const u8, *const TapeView, *const u8, u32) -> u32,
    line_start: extern "C" fn(*const u8, *const TapeView, *const u8, u32) -> u32,
    has_kind: extern "C" fn(*const u8, *const TapeView, *const u8, u32, u32) -> u32,
    place: extern "C" fn(*const u8, *const TapeView, *const u8, u32) -> u32,
    place_past_comments: extern "C" fn(*const u8, *const TapeView, *const u8, u32) -> u32,
}

impl JitFns {
    fn from(reads: &rerail_clif::jit::Reads) -> Self {
        type Fn4 = extern "C" fn(*const u8, *const TapeView, *const u8, u32) -> u32;
        type Fn5 = extern "C" fn(*const u8, *const TapeView, *const u8, u32, u32) -> u32;
        unsafe {
            Self {
                size: std::mem::transmute::<*const u8, Fn4>(reads.function("tape_size")),
                number: std::mem::transmute::<*const u8, Fn4>(reads.function("tape_number")),
                start: std::mem::transmute::<*const u8, Fn4>(reads.function("tape_start")),
                end: std::mem::transmute::<*const u8, Fn4>(reads.function("tape_end")),
                parent: std::mem::transmute::<*const u8, Fn4>(reads.function("tape_parent")),
                end_of: std::mem::transmute::<*const u8, Fn4>(reads.function("tape_end_of")),
                next: std::mem::transmute::<*const u8, Fn4>(reads.function("tape_next")),
                first_child: std::mem::transmute::<*const u8, Fn4>(reads.function("tape_first_child")),
                child_count: std::mem::transmute::<*const u8, Fn4>(reads.function("tape_child_count")),
                child: std::mem::transmute::<*const u8, Fn5>(reads.function("tape_child")),
                line: std::mem::transmute::<*const u8, Fn4>(reads.function("tape_line")),
                line_start: std::mem::transmute::<*const u8, Fn4>(reads.function("tape_line_start")),
                has_kind: std::mem::transmute::<*const u8, Fn5>(reads.function("tape_has_kind")),
                place: std::mem::transmute::<*const u8, Fn4>(reads.function("tape_place")),
                place_past_comments: std::mem::transmute::<*const u8, Fn4>(reads.function("tape_place_past_comments")),
            }
        }
    }
}

fn make_z_cache_buf(view: &TapeView) -> (Vec<u8>, TapeView) {
    use rerail_clif::view::cache;
    let mut v = *view;
    if v.format == rerail_clif::view::F16Z_FORMAT {
        let blocks = v.nodes.div_ceil(rerail_clif::view::F16Z_BLOCK).max(1);
        let spec = cache::Spec::new(3, blocks + 2, v.columns[3].max(4096) as usize);
        let mut buf = vec![0u8; spec.bytes()];
        spec.init(&mut buf).unwrap();
        v.columns[3] = spec.entry_bytes() as u32;
        v.columns[4] = 1;
        (buf, v)
    } else {
        (vec![0u8; 64], v)
    }
}

fn exercise_all_three_engines(tape: &[u8], view: &TapeView, jit: &JitFns) {
    let (zc_buf, v) = make_z_cache_buf(view);
    let zc = zc_buf.as_ptr();
    let t_ptr = tape.as_ptr();
    let v_ptr = &v as *const TapeView;
    let n = v.nodes;
    let src_len = v.source_len;

    // 1. Rust reads (`rerail_reads::view_reads::Tape` + `rt::has_kind` / `rt::place`)
    let r = ViewTape::new(tape, &v, zc);
    for i in 0..n {
        let _sz = r.size(i);
        let _num = r.number(i);
        let s = r.start(i);
        let e = r.end(i);
        assert!(s <= e && e <= src_len, "Rust span {s}..{e} past {src_len}");
        let p = r.parent(i);
        assert!(p == NONE || p < n, "Rust parent {p} >= {n}");
        let eo = r.end_of(i);
        assert!(eo > i && eo <= n, "Rust end_of({i}) = {eo} (nodes={n})");
        let fc = r.first_child(i);
        assert!(fc == NONE || fc < n, "Rust first_child({i}) = {fc} >= {n}");
        if v.lines != 0 {
            let _ln = rt::f16::line(tape, &v, s);
            let _ls = rt::f16::line_start(tape, &v, i);
        }
        if v.presence != 0 {
            let _hk = rt::has_kind(tape, &v, NONE, i);
            let _pl = rt::place(tape, &v, i, false, |x| r.parent(x), |x| r.number(x), |x| r.end_of(x));
            let _ppc = rt::place(tape, &v, i, true, |x| r.parent(x), |x| r.number(x), |x| r.end_of(x));
        }
    }

    // 2. CLIF JIT reads
    for i in 0..n {
        let _sz = (jit.size)(t_ptr, v_ptr, zc, i);
        let _num = (jit.number)(t_ptr, v_ptr, zc, i);
        let s = (jit.start)(t_ptr, v_ptr, zc, i);
        let e = (jit.end)(t_ptr, v_ptr, zc, i);
        assert!(s <= e && e <= src_len, "JIT span {s}..{e} past {src_len}");
        let p = (jit.parent)(t_ptr, v_ptr, zc, i);
        assert!(p == NONE || p < n, "JIT parent {p} >= {n}");
        let eo = (jit.end_of)(t_ptr, v_ptr, zc, i);
        assert!(eo > i && eo <= n, "JIT end_of({i}) = {eo} (nodes={n})");
        let fc = (jit.first_child)(t_ptr, v_ptr, zc, i);
        assert!(fc == NONE || fc < n, "JIT first_child({i}) = {fc} >= {n}");
        let _nx = (jit.next)(t_ptr, v_ptr, zc, i);
        let _cc = (jit.child_count)(t_ptr, v_ptr, zc, i);
        let _ch = (jit.child)(t_ptr, v_ptr, zc, i, 0);
        if v.lines != 0 {
            let _ln = (jit.line)(t_ptr, v_ptr, zc, s);
            let _ls = (jit.line_start)(t_ptr, v_ptr, zc, i);
        }
        if v.presence != 0 {
            let _hk = (jit.has_kind)(t_ptr, v_ptr, zc, NONE, i);
            let _pl = (jit.place)(t_ptr, v_ptr, zc, i);
            let _ppc = (jit.place_past_comments)(t_ptr, v_ptr, zc, i);
        }
    }

    // 3. Vectorized CPU `rerail_reads::lanes` (generated from UKL headers, format-dispatched)
    if v.format == rerail_clif::view::F16_FORMAT || v.format == rerail_clif::view::F17_FORMAT {
        use rerail_reads::lanes::*;
        use rerail_ukl_lanes::{every, u};
        let tv = u::<usize, 1>(t_ptr as usize);
        let vv = u::<usize, 1>(v_ptr as usize);
        let zv = u::<usize, 1>(zc as usize);
        let is_f17 = v.format == rerail_clif::view::F17_FORMAT;
        for i in 0..n {
            let iv = u::<u32, 1>(i);
            unsafe {
                let (_sz, _num, s, e, p, eo, fc, _nx, _cc, _ln, _ls, _pl, _ppc) = if is_f17 {
                    let s = clif_f17_start(every::<1>(), tv, vv, zv, iv).0;
                    (
                        clif_f17_size(every::<1>(), tv, vv, zv, iv).0,
                        clif_f17_number(every::<1>(), tv, vv, zv, iv).0,
                        s,
                        clif_f17_end(every::<1>(), tv, vv, zv, iv).0,
                        clif_f17_parent(every::<1>(), tv, vv, zv, iv).0,
                        clif_f17_end_of(every::<1>(), tv, vv, zv, iv).0,
                        clif_f17_first_child(every::<1>(), tv, vv, zv, iv).0,
                        clif_f17_next(every::<1>(), tv, vv, zv, iv).0,
                        clif_f17_child_count(every::<1>(), tv, vv, zv, iv).0,
                        if v.lines != 0 { clif_f17_line(every::<1>(), tv, vv, zv, u(s)).0 } else { 0 },
                        if v.lines != 0 { clif_f17_line_start(every::<1>(), tv, vv, zv, iv).0 } else { 0 },
                        if v.presence != 0 { clif_f17_held_place(every::<1>(), tv, vv, zv, iv).0 } else { 0 },
                        0,
                    )
                } else {
                    let s = clif_f16_start(every::<1>(), tv, vv, zv, iv).0;
                    (
                        clif_f16_size(every::<1>(), tv, vv, zv, iv).0,
                        clif_f16_number(every::<1>(), tv, vv, zv, iv).0,
                        s,
                        clif_f16_end(every::<1>(), tv, vv, zv, iv).0,
                        clif_f16_parent(every::<1>(), tv, vv, zv, iv).0,
                        clif_f16_end_of(every::<1>(), tv, vv, zv, iv).0,
                        clif_f16_first_child(every::<1>(), tv, vv, zv, iv).0,
                        clif_f16_next(every::<1>(), tv, vv, zv, iv).0,
                        clif_f16_child_count(every::<1>(), tv, vv, zv, iv).0,
                        if v.lines != 0 { clif_f16_line(every::<1>(), tv, vv, zv, u(s)).0 } else { 0 },
                        if v.lines != 0 { clif_f16_line_start(every::<1>(), tv, vv, zv, iv).0 } else { 0 },
                        if v.presence != 0 { clif_f16_place(every::<1>(), tv, vv, zv, iv).0 } else { 0 },
                        if v.presence != 0 { clif_f16_place_past_comments(every::<1>(), tv, vv, zv, iv).0 } else { 0 },
                    )
                };
                assert!(s <= e && e <= src_len, "lanes span {s}..{e} past {src_len}");
                assert!(p == NONE || p < n, "lanes parent {p} >= {n}");
                assert!(eo > i && eo <= n, "lanes end_of({i}) = {eo} (nodes={n})");
                assert!(fc == NONE || fc < n, "lanes first_child({i}) = {fc} >= {n}");
                if v.presence != 0 {
                    let _hk = clif_tape_has_kind(every::<1>(), tv, vv, zv, u(NONE), iv).0;
                }
            }
        }
    }
}

// ---- White-box exploit tests -------------------------------------------------------------------------

#[test]
fn whitebox_f17_step_same_at_node_0_and_place_far() {
    // 280 named siblings under root forces wide-family `STEP_SAME` (240..254) and `SIDE_PLACES` escapes.
    let fix = make_fixture(280);
    let reads = rerail_clif::jit::Reads::new();
    let jit = JitFns::from(&reads);
    for (bytes, view) in [(&fix.f17p_bytes, &fix.f17p_view), (&fix.f17_bytes, &fix.f17_view)] {
        // First confirm valid 17p/17 held places agree across Rust, CLIF JIT, and vectorized lanes.
        let s_valid = rt::f17::S { t: bytes, v: view };
        for i in [0u32, 1, 12, 239, 240, 255, 279] {
            let rp = s_valid.place(i).expect("17p/17 holds places");
            let jp = (jit.place)(bytes.as_ptr(), view, std::ptr::null(), i);
            assert_eq!(rp, jp, "17p/17 Rust vs JIT place mismatch at node {i}");
        }
        for mut guarded in [GuardedBoth::trailing(bytes), GuardedBoth::leading(bytes)] {
            let base = view.columns[0] as usize;
            let stride = view.stride as usize;
            let steps_off = rt::f17::field_at(rt::f17::STEPS, view.stride);
            let places_off = rt::f17::field_at(rt::f17::PLACES, view.stride);
            // Corrupt node 0's step byte to STEP_SAME (240) and place byte to ESCAPE (255).
            let b = guarded.as_mut_slice();
            b[base + steps_off] = rt::f17::STEP_SAME;
            b[base + places_off] = rt::f17::ESCAPE;
            // Also corrupt every group's step/place bytes to STEP_SAME / ESCAPE to hit place_far & SIDE_PLACES.
            for g in 0..(view.nodes as usize).div_ceil(stride) {
                let off = base + g * rt::f17::LINE;
                if off + rt::f17::LINE <= b.len() {
                    b[off + steps_off..off + steps_off + stride].fill(rt::f17::STEP_SAME + 3);
                    b[off + places_off..off + places_off + stride].fill(if g % 2 == 0 { rt::f17::STEP_SAME + 5 } else { rt::f17::ESCAPE });
                }
            }
            exercise_all_three_engines(guarded.as_slice(), view, &jit);
            let s17 = rt::f17::S { t: guarded.as_slice(), v: view };
            let _ = s17.end_line(0);
            let _ = s17.end_line(view.nodes - 1);
            let _ = s17.place(0);
            let _ = s17.place(view.nodes - 1);
        }
    }
}

#[test]
fn whitebox_f17p_held_places_e_list_granules_and_stride_mismatch() {
    use crate::tape::{CodeBits, CodeSet, Tape};
    use rerail_ukl_lanes::{every, u};

    let fix = make_fixture(280);
    let reads = rerail_clif::jit::Reads::new();
    let jit = JitFns::from(&reads);

    // 1. Corrupt `TapeView` invariants that previously caused OOB panics or 4-billion-step infinite loops:
    //    - `columns[3] = 1` with `stride = 15` (`field_at(PLACES, 15) = 64` -> OOB on 64-byte line)
    //    - `stride = 0` or mismatched `side[0]` making `r = i - g * stride = u32::MAX` (infinite `k <= r` loop!)
    for mut bad_view in [
        TapeView { stride: rt::f17::GROUP_NO_PLACES, ..fix.f17p_view },
        TapeView { stride: 0, ..fix.f17p_view },
        TapeView { stride: 20, ..fix.f17p_view },
        TapeView { side: [0xFFFF_FFFF, 0, 0, 0], ..fix.f17p_view },
    ] {
        bad_view.columns[3] = 1;
        let g = GuardedBoth::trailing(&fix.f17p_bytes);
        let b = g.as_slice();
        let started = Instant::now();
        let s17 = rt::f17::S { t: b, v: &bad_view };
        for i in [0u32, 1, 11, 12, 240, 279, u32::MAX] {
            let _ = s17.place(i);
            let _ = s17.start(i);
            let _ = s17.parent(i);
            let _ = s17.number(i);
            let _ = s17.line(i);
            let _ = s17.end_line(i);
            let _ = (jit.start)(b.as_ptr(), &bad_view, std::ptr::null(), i);
            let _ = (jit.parent)(b.as_ptr(), &bad_view, std::ptr::null(), i);
            let _ = (jit.place)(b.as_ptr(), &bad_view, std::ptr::null(), i);
            let tv = u::<usize, 1>(b.as_ptr() as usize);
            let vv = u::<usize, 1>((&bad_view as *const TapeView) as usize);
            let zv = u::<usize, 1>(0);
            unsafe {
                let _ = rerail_reads::lanes::clif_f17_start(every::<1>(), tv, vv, zv, u(i)).0;
                let _ = rerail_reads::lanes::clif_f17_held_place(every::<1>(), tv, vv, zv, u(i)).0;
                let _ = rerail_reads::lanes::clif_f17_parent(every::<1>(), tv, vv, zv, u(i)).0;
            }
        }
        s17.parents(0, bad_view.nodes, |_, _| {});
        let _ = s17.walk(0, bad_view.nodes).count();
        let _ = s17.kept(0, bad_view.nodes, [0; 32]).count();
        assert!(started.elapsed().as_secs_f64() < 2.0, "corrupt 17p TapeView stalled: {:?}", started.elapsed());
    }

    // 2. TOCTOU mutation of Format 17p's `E_AT` E-list, granule list, and `SIDE_CODES` table:
    //    open `F17` via `read_in_place` BEFORE mutating the mapped buffer, then corrupt in place.
    let g = GuardedBoth::trailing(&fix.f17p_bytes);
    let e_at = u32::from_le_bytes(g.as_slice()[g17::E_AT..g17::E_AT + 4].try_into().unwrap()) as usize;
    assert!(e_at > 0 && e_at + 24 <= g.as_slice().len(), "17p fixture must contain E_AT section");
    let reader = g17::read_in_place(g.as_slice(), &fix.lang).expect("valid 17p home");
    assert!(reader.held_e(1).is_some());
    assert!(reader.held_g_len().is_some_and(|n| n > 0));
    // Simulate a concurrent/external writer mutating the mapped file's E_AT & side tables after load!
    unsafe {
        let raw = std::slice::from_raw_parts_mut(g.at, g.len);
        // Corrupt E_AT directory: giant g_count = u32::MAX, OOB starts/entries.
        raw[e_at..e_at + 24].fill(0xff);
        // Also corrupt SIDE_CODES `starts` entries to huge ranges to test `match_groups_in` + `side_next`.
        let side_at = fix.f17p_view.columns[1] as usize;
        if side_at + 8 <= raw.len() {
            let starts = u32::from_le_bytes(raw[side_at..side_at + 4].try_into().unwrap()) as usize;
            if starts + 8 <= raw.len() {
                raw[starts..starts + 4].copy_from_slice(&0u32.to_le_bytes());
                raw[starts + 4..starts + 8].copy_from_slice(&u32::MAX.to_le_bytes());
            }
        }
    }
    let started = Instant::now();
    for i in [0usize, 1, 7, 17, 279] {
        let _ = reader.held_e(i);
        let _ = reader.held_e_escaped(i);
        let _ = reader.held_place(i);
        let _ = reader.subtree_end(i);
        let _ = reader.code_and_end(i);
    }
    assert!(reader.held_g_len().is_none(), "corrupted g_count=u32::MAX must return None, never OOM");
    let _ = reader.held_g(0);
    let _ = reader.held_g(usize::MAX / 8);
    // `match_groups_in` with an escaped code (>255) exercises the `tail` side-list path.
    let set = CodeSet::Few(&[300]);
    reader.match_groups_in(&set, &|_| true, |_, _| {});
    let _ = reader.preorder_reads(0).count();
    let pass = CodeBits::new(320, |c| c == 300);
    let _ = reader.preorder_kept(0, &pass).count();
    reader.each_parent(0, reader.len(), |_, _| {});
    assert!(started.elapsed().as_secs_f64() < 2.0, "mutated 17p E_AT/side read stalled: {:?}", started.elapsed());
}

#[test]
fn whitebox_f17l_and_17lp_line_groups_and_aux_fallback() {
    let fix = make_fixture(280);
    let reads = rerail_clif::jit::Reads::new();
    let jit = JitFns::from(&reads);

    // Confirm valid 17l (stride=15, places via aux) and 17lp (stride=12, inline places) line groups,
    // SIDE_LINES (260-line jump at node 26), and SIDE_ENDS (5-line leaf at node 11).
    assert!(fix.f17l_view.prove_f17_groups().is_some());
    assert!(fix.f17l_view.prove_f17_line_groups().is_some());
    assert!(fix.f17_view.prove_f17_groups().is_some());
    assert!(fix.f17_view.prove_f17_line_groups().is_some());
    assert!(fix.f17p_view.prove_f17_line_groups().is_none());

    let s17l_ok = rt::f17::S { t: &fix.f17l_bytes, v: &fix.f17l_view };
    let s17lp_ok = rt::f17::S { t: &fix.f17_bytes, v: &fix.f17_view };
    for i in [0u32, 1, 11, 25, 26, 47, 48, 240, 279] {
        assert_eq!(s17l_ok.line(i), s17lp_ok.line(i), "17l vs 17lp start line mismatch at {i}");
        assert_eq!(s17l_ok.end_line(i), s17lp_ok.end_line(i), "17l vs 17lp end line mismatch at {i}");
        // 17l has no inline places (`None`), so `jit.place` falls back to `aux_index` and must match 17lp.
        assert!(s17l_ok.place(i).is_none());
        let p_17l = (jit.place)(fix.f17l_bytes.as_ptr(), &fix.f17l_view, std::ptr::null(), i);
        let p_17lp = (jit.place)(fix.f17_bytes.as_ptr(), &fix.f17_view, std::ptr::null(), i);
        assert_eq!(p_17l, p_17lp, "17l aux-fallback place vs 17lp inline place mismatch at {i}");
    }

    // Mutate `LINE_GROUPS` (`from = u32::MAX`, `steps = ESCAPE`, `ends = 0xFF` -> 3 = escaped to SIDE_ENDS)
    // and corrupt `SIDE_LINES`/`SIDE_ENDS` directory entries under leading + trailing PROT_NONE guard pages.
    for (bytes, view) in [(&fix.f17l_bytes, &fix.f17l_view), (&fix.f17_bytes, &fix.f17_view)] {
        for mut guarded in [GuardedBoth::trailing(bytes), GuardedBoth::leading(bytes)] {
            {
                let b = guarded.as_mut_slice();
                let lg = view.columns[4] as usize;
                let lg_count = (view.nodes as usize).div_ceil(rt::f17::LINE_GROUP as usize);
                for g in 0..lg_count {
                    let off = lg + g * rt::f17::LINE;
                    if off + rt::f17::LINE <= b.len() {
                        // `from = u32::MAX` tests saturating `k + 1` in `view_reads` + wrapping_add safety.
                        b[off..off + 4].copy_from_slice(&u32::MAX.to_le_bytes());
                        // All line steps escaped (0xFF -> SIDE_LINES) and all 2-bit ends = 3 (0xFF -> SIDE_ENDS).
                        b[off + 4..off + rt::f17::LINE].fill(0xFF);
                    }
                }
                // Corrupt SIDE_LINES (6) and SIDE_ENDS (7) side table entries to OOB u32::MAX.
                let side_at = view.columns[1] as usize;
                for f in [rt::f17::SIDE_LINES, rt::f17::SIDE_ENDS] {
                    let tbl = side_at + 8 * f;
                    if tbl + 8 <= b.len() {
                        b[tbl..tbl + 8].fill(0xFF);
                    }
                }
            }
            exercise_all_three_engines(guarded.as_slice(), view, &jit);
            let s = rt::f17::S { t: guarded.as_slice(), v: view };
            let vt = ViewTape::new(guarded.as_slice(), view, std::ptr::null());
            for i in [0u32, 1, 11, 26, 47, 48, view.nodes - 1, u32::MAX] {
                let _ = s.line(i);
                let _ = s.end_line(i);
                let _ = vt.held_line(i, false).map(|k| k.saturating_add(1));
                let _ = vt.held_line(i, true).map(|k| k.saturating_add(1));
            }
        }
        // Corrupt `columns[4]` (line groups offset) to near u32::MAX -> must return None, never panic/OOB.
        let g = GuardedBoth::trailing(bytes);
        let mut bad_lg_view = *view;
        bad_lg_view.columns[4] = u32::MAX - 16;
        assert!(bad_lg_view.prove_f17_line_groups().is_none());
        let s = rt::f17::S { t: g.as_slice(), v: &bad_lg_view };
        assert!(s.line(0).is_none());
        assert!(s.end_line(0).is_none());
    }
}

#[test]
fn whitebox_f16_quadratic_parent_chain_and_corrupt_side() {
    // 400 flat siblings under root (>> K=16): corrupt sizes/slots so every slot says "sibling link",
    // verifying `parent` is O(K) capped and never O(N^2), AND corrupt `parts` to u32::MAX against PROT_NONE.
    let fix = make_fixture(400);
    let reads = rerail_clif::jit::Reads::new();
    let jit = JitFns::from(&reads);
    let mut guarded = GuardedBoth::trailing(&fix.f16_bytes);
    {
        let b = guarded.as_mut_slice();
        // Overwrite side parts directory with 0xffffffff.
        for q in 0..4 {
            let p = fix.f16_view.parts[q] as usize;
            if p + 8 <= b.len() {
                b[p..p + 8].fill(0xff);
            }
        }
        // Overwrite slots column with 0xff (all escaped -> hits corrupted side list).
        let slots_at = fix.f16_view.columns[1] as usize;
        if slots_at + 64 <= b.len() {
            b[slots_at..slots_at + 64].fill(0xff);
        }
    }
    let started = Instant::now();
    exercise_all_three_engines(guarded.as_slice(), &fix.f16_view, &jit);
    assert!(started.elapsed().as_secs_f64() < 5.0, "F16 parent/side took {:?}", started.elapsed());
}

#[test]
fn whitebox_f16z_wraparound_and_corrupt_lz4() {
    let fix = make_fixture(300);
    let reads = rerail_clif::jit::Reads::new();
    let jit = JitFns::from(&reads);
    for mode in 0..3 {
        let mut guarded = GuardedBoth::trailing(&fix.f16z_bytes);
        {
            let b = guarded.as_mut_slice();
            match mode {
                0 => {
                    // Corrupt parts offsets to u32::MAX (32-bit wraparound attack).
                    let parts_at = fix.f16z_view.columns[2] as usize;
                    if parts_at + 16 <= b.len() {
                        b[parts_at..parts_at + 16].fill(0xff);
                    }
                }
                1 => {
                    // Flood compressed piece payload with 0xff (corrupt LZ4 tokens & huge match lengths).
                    let mid = b.len() / 2;
                    b[mid..].fill(0xff);
                }
                _ => {
                    // Flood with 0x00 (zero-offset LZ4 matches & zero lengths).
                    let mid = b.len() / 2;
                    b[mid..].fill(0x00);
                }
            }
        }
        exercise_all_three_engines(guarded.as_slice(), &fix.f16z_view, &jit);
    }
}

#[test]
fn whitebox_newlines_and_aux_toctou_corruption() {
    let fix = make_fixture(120);
    let reads = rerail_clif::jit::Reads::new();
    let jit = JitFns::from(&reads);
    for (label, bytes, view) in [
        ("f17p", &fix.f17p_bytes, &fix.f17p_view),
        ("f17l", &fix.f17l_bytes, &fix.f17l_view),
        ("f17lp", &fix.f17_bytes, &fix.f17_view),
        ("f16", &fix.f16_bytes, &fix.f16_view),
    ] {
        // Case A: corrupt newline header (`l = 32`, `words = u32::MAX`, `zs = u32::MAX`, `os = 0`).
        let mut g = GuardedBoth::trailing(bytes);
        {
            let b = g.as_mut_slice();
            let nl = view.lines as usize;
            if nl != 0 && nl + 20 <= b.len() {
                b[nl..nl + 4].copy_from_slice(&u32::MAX.to_le_bytes()); // m
                b[nl + 4..nl + 8].copy_from_slice(&32u32.to_le_bytes()); // l = 32 (shift UB if unguarded)
                b[nl + 8..nl + 12].copy_from_slice(&u32::MAX.to_le_bytes()); // zs
                b[nl + 12..nl + 16].copy_from_slice(&0u32.to_le_bytes()); // os
                b[nl + 16..nl + 20].copy_from_slice(&u32::MAX.to_le_bytes()); // words
            }
            // Corrupt presence + aux index header.
            let pr = view.presence as usize;
            if pr != 0 && pr + 16 <= b.len() {
                b[pr..pr + 4].copy_from_slice(&u32::MAX.to_le_bytes()); // kinds
                b[pr + 4..pr + 8].copy_from_slice(&u32::MAX.to_le_bytes()); // fields
                b[pr + 8..pr + 12].copy_from_slice(&u32::MAX.to_le_bytes()); // count
                b[pr + 12..pr + 16].copy_from_slice(&u32::MAX.to_le_bytes()); // tail
            }
        }
        exercise_all_three_engines(g.as_slice(), view, &jit);

        // Case B: keep valid presence header so aux_at resolves, then corrupt AuxIndex directory & sections!
        let mut g2 = GuardedBoth::trailing(bytes);
        {
            let b = g2.as_mut_slice();
            let pr = view.presence as usize;
            if pr != 0 && pr + 16 <= b.len() {
                let k = u32::from_le_bytes(b[pr..pr + 4].try_into().unwrap()) as usize;
                let f = u32::from_le_bytes(b[pr + 4..pr + 8].try_into().unwrap()) as usize;
                let c = u32::from_le_bytes(b[pr + 8..pr + 12].try_into().unwrap()) as usize;
                let tail = u32::from_le_bytes(b[pr + 12..pr + 16].try_into().unwrap()) as usize;
                let plen = 16 + 8 * (k + f) * c + 4 * tail;
                let aux = pr + plen.next_multiple_of(16);
                if aux + 32 <= b.len() {
                    // Corrupt directory count to 0xffff while keeping RAX1 magic & version 1.
                    b[aux + 4..aux + 8].copy_from_slice(&((0xffffu32 << 16) | 1u32).to_le_bytes());
                    // Corrupt every remaining byte after the 32-byte header with 0xff.
                    b[aux + 32..].fill(0xff);
                    // Also directly hammer Rust `AuxIndex` methods on the corrupted aux slice.
                    if let Ok(ax) = AuxIndex::read(&b[aux..]) {
                        for idx in 0..8u32 {
                            let _ = ax.leaf_rank(idx);
                            let _ = ax.leaf_node(idx);
                            let _ = ax.term_of_leaf(idx);
                            let _ = ax.term(idx);
                            let _ = ax.by_hash(idx);
                            let _ = ax.hash_lower_bound(idx as u64);
                            let _ = ax.named(idx);
                            let _ = ax.comment(idx);
                            let _ = ax.eighth(idx, 1);
                            let _ = ax.eighth_at_or_before(idx, 50);
                            let _ = ax.eighth_past_comments(idx, 50);
                            let _ = ax.count(idx);
                            let _ = ax.rare_range(idx);
                            let _ = ax.rare_node(idx);
                        }
                    }
                }
            }
        }
        exercise_all_three_engines(g2.as_slice(), view, &jit);
        let _ = label;
    }
}

#[test]
fn whitebox_code_table_rejects_full_hash_and_bad_utf8() {
    let entries = vec![
        Entry { kind: 1, field: 0, flags: 0, alias: Some(("hello".into(), true)), classes: vec![1, 2] },
        Entry { kind: 2, field: 1, flags: 1, alias: Some(("é".into(), false)), classes: vec![3] },
    ];
    let raw = CodeTable::encode(&entries);
    // Corrupt every hash slot to non-zero (no empty slot) -> `CodeTable::over` must reject, never spin.
    let mut full = raw.clone();
    let len = full.len();
    full[len.saturating_sub(8)..].fill(u32::MAX);
    assert!(CodeTable::over(std::sync::Arc::new(full)).is_err(), "full hash table should be rejected");

    // Corrupt UTF-8 bytes in the alias section ("é" is 2 bytes `c3 a9`).
    let mut bad_utf8 = raw;
    let raw_bytes: &mut [u8] = unsafe { std::slice::from_raw_parts_mut(bad_utf8.as_mut_ptr() as *mut u8, bad_utf8.len() * 4) };
    if let Some(pos) = raw_bytes.windows(2).position(|w| w == "é".as_bytes()) {
        raw_bytes[pos] = 0xff;
        assert!(CodeTable::over(std::sync::Arc::new(bad_utf8)).is_err(), "invalid UTF-8 alias should be rejected");
    }
}

// ---- TOCTOU live-mutation sweep with leading + trailing PROT_NONE guard pages ------------------------

#[test]
fn toctou_live_mutation_sweep_with_guard_pages() {
    let fix = make_fixture(96);
    let reads = rerail_clif::jit::Reads::new();
    let jit = JitFns::from(&reads);

    let mut rng = 0x51a7_cafe_beef_1234u64;
    let mut next_u64 = || {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        rng
    };

    for (_fmt, bytes, view) in [
        ("f17p", &fix.f17p_bytes, &fix.f17p_view),
        ("f17l", &fix.f17l_bytes, &fix.f17l_view),
        ("f17lp", &fix.f17_bytes, &fix.f17_view),
        ("f16", &fix.f16_bytes, &fix.f16_view),
        ("f16z", &fix.f16z_bytes, &fix.f16z_view),
    ] {
        // Test both trailing and leading PROT_NONE guard pages.
        for leading in [false, true] {
            let mut g = if leading { GuardedBoth::leading(bytes) } else { GuardedBoth::trailing(bytes) };
            for round in 0..32 {
                // Restore baseline, then mutate in-place AFTER TapeView was already constructed!
                g.as_mut_slice().copy_from_slice(bytes);
                let b = g.as_mut_slice();
                let len = b.len();
                match round % 4 {
                    0 => {
                        // Random word-sized extreme values (0, 1, 0x7fffffff, 0x80000000, u32::MAX).
                        let extremes = [0u32, 1, 32, 254, 255, 0x7fff_ffff, 0x8000_0000, u32::MAX];
                        for _ in 0..16 {
                            let at = (next_u64() as usize) % len.saturating_sub(3).max(1);
                            let val = extremes[(next_u64() as usize) % extremes.len()];
                            if at + 4 <= len {
                                b[at..at + 4].copy_from_slice(&val.to_le_bytes());
                            }
                        }
                    }
                    1 => {
                        // Flip random bits across the whole tape.
                        for _ in 0..32 {
                            let at = (next_u64() as usize) % len;
                            let bit = 1u8 << ((next_u64() as usize) % 8);
                            b[at] ^= bit;
                        }
                    }
                    2 => {
                        // Flood a random slice with 0xff.
                        let start = (next_u64() as usize) % len;
                        let span = ((next_u64() as usize) % 128).min(len - start);
                        b[start..start + span].fill(0xff);
                    }
                    _ => {
                        // Zero a random slice.
                        let start = (next_u64() as usize) % len;
                        let span = ((next_u64() as usize) % 128).min(len - start);
                        b[start..start + span].fill(0x00);
                    }
                }
                exercise_all_three_engines(g.as_slice(), view, &jit);
            }
        }
    }
}

// ---- Real GPU (Metal / CUDA) TOCTOU mutated-tape test ------------------------------------------------

const GPU_HARDENING_KERNEL: &str = r#"
#define CLIF_VIEW_SPACE UKL_GLOBAL
#include <ukl/reads/tape_z.h>
#include <ukl/reads/aux_index_tape.h>

typedef struct HardenArgs {
    uint32_t n;
    uint32_t cache;
} HardenArgs;
UKL_REFLECT_STRUCT(HardenArgs, n, cache)

UKL_DEFINE_KERNEL(hardening_tests, t_harden_reads,
                  ARGS,     HardenArgs, args, ,
                  RWBUFFER, uint8_t,    tape, "[bytes]",
                  ROBUFFER, uint32_t,   view, "[35]",
                  RWBUFFER, uint32_t,   out,  "[n * 14]",
                  GID0,     uint32_t,   i,    )
{
    if (i >= args.n)
        return;
    RWBUFFER(uint32_t) o = out + i * 14u;
    UKL_GLOBAL const uint8_t* zc = tape + args.cache;
    o[0]  = clif_tape_size(tape, view, zc, i);
    o[1]  = clif_tape_end_of(tape, view, zc, i);
    o[2]  = clif_tape_number(tape, view, zc, i);
    uint32_t s = clif_tape_start(tape, view, zc, i);
    uint32_t e = clif_tape_end(tape, view, zc, i);
    o[3]  = s;
    o[4]  = e;
    o[5]  = clif_tape_parent(tape, view, zc, i);
    o[6]  = clif_tape_next(tape, view, zc, i);
    o[7]  = clif_tape_first_child(tape, view, zc, i);
    o[8]  = clif_tape_child_count(tape, view, zc, i);
    o[9]  = clif_tape_line(tape, view, zc, s);
    o[10] = clif_tape_line_start(tape, view, zc, i);
    o[11] = clif_tape_has_kind(tape, view, zc, CLIF_T_NONE, i);
    o[12] = clif_tape_place(tape, view, zc, i);
    o[13] = clif_tape_place_past_comments(tape, view, zc, i);
}
"#;

#[repr(C)]
#[derive(Clone, Copy)]
struct HardenArgs {
    n: u32,
    cache: u32,
}
rerail_gpu::pod_struct!(HardenArgs { n, cache });

#[test]
fn device_reads_survive_post_load_tape_mutation() {
    if rerail_gpu::shared::get().is_none() {
        eprintln!("no GPU device: skipping device_reads_survive_post_load_tape_mutation");
        return;
    }
    use rerail_clif::view::cache;
    use rerail_gpu::kernels::{alloc, buffer_of, launch, read};

    let shared = rerail_gpu::shared::get().expect("a GPU device");
    let program = rerail_gpu::kernels::program("tape_harden_reads.uglykl", GPU_HARDENING_KERNEL)
        .unwrap_or_else(|e| panic!("compile GPU_HARDENING_KERNEL: {e}"));
    let fix = make_fixture(128);

    let run_mutated = |label: &str, base_bytes: &[u8], base_view: &TapeView, mutator: &dyn Fn(&mut [u8], &TapeView)| {
        let mut bytes = base_bytes.to_vec();
        mutator(&mut bytes, base_view);
        let mut view = *base_view;
        let cache_at = if view.format == rerail_clif::view::F16Z_FORMAT {
            let blocks = view.nodes.div_ceil(rerail_clif::view::F16Z_BLOCK).max(1);
            let spec = cache::Spec::new(3, blocks + 2, view.columns[3].max(4096) as usize);
            let at = bytes.len().next_multiple_of(64);
            bytes.resize(at + spec.bytes(), 0);
            spec.init(&mut bytes[at..]).unwrap();
            view.columns[3] = spec.entry_bytes() as u32;
            view.columns[4] = 1;
            at as u32
        } else {
            bytes.resize(bytes.len().next_multiple_of(8) + 8, 0);
            0u32
        };

        let n = view.nodes;
        let view_words: [u32; 35] = unsafe { std::mem::transmute(view) };
        let tape_buf = buffer_of(&bytes).unwrap();
        let view_buf = buffer_of(&view_words).unwrap();
        let out_buf = alloc::<u32>(n as usize * 14).unwrap();
        let mut q = rerail_gpu::device::ComputeQueue::new(&shared.queue);
        let started = Instant::now();
        launch(&q, program.function("t_harden_reads").unwrap())
            .value("args", &HardenArgs { n, cache: cache_at })
            .buffer("tape", &tape_buf)
            .buffer("view", &view_buf)
            .buffer("out", &out_buf)
            .run(&[(n as usize).div_ceil(64) as u64], &[64])
            .unwrap_or_else(|e| panic!("{label}: GPU launch failed: {e}"));
        q.flush().await_().unwrap_or_else(|e| panic!("{label}: GPU await failed: {e}"));
        let elapsed = started.elapsed();
        assert!(elapsed.as_secs_f64() < 5.0, "{label}: GPU launch took {elapsed:?} (hang/quadratic)");
        let out: Vec<u32> = read(&out_buf, n as usize * 14);
        for i in 0..n {
            let o = &out[i as usize * 14..][..14];
            let (eo, s, e, p, fc) = (o[1], o[3], o[4], o[5], o[7]);
            assert!(eo > i && eo <= n, "{label}: GPU end_of({i}) = {eo} (nodes={n})");
            assert!(s <= e && e <= view.source_len, "{label}: GPU span({i}) = {s}..{e} > {}", view.source_len);
            assert!(p == NONE || p < n, "{label}: GPU parent({i}) = {p} >= {n}");
            assert!(fc == NONE || fc < n, "{label}: GPU first_child({i}) = {fc} >= {n}");
        }
    };

    for (fmt, bytes, view) in [
        ("f17p", &fix.f17p_bytes, &fix.f17p_view),
        ("f17l", &fix.f17l_bytes, &fix.f17l_view),
        ("f17lp", &fix.f17_bytes, &fix.f17_view),
        ("f16", &fix.f16_bytes, &fix.f16_view),
        ("f16z", &fix.f16z_bytes, &fix.f16z_view),
    ] {
        run_mutated(&format!("{fmt}/all-ff"), bytes, view, &|b, _| b.fill(0xff));
        run_mutated(&format!("{fmt}/all-00"), bytes, view, &|b, _| b.fill(0x00));
        run_mutated(&format!("{fmt}/corrupt-newlines-aux"), bytes, view, &|b, v| {
            let nl = v.lines as usize;
            if nl != 0 && nl + 20 <= b.len() {
                b[nl..nl + 4].copy_from_slice(&u32::MAX.to_le_bytes());
                b[nl + 4..nl + 8].copy_from_slice(&32u32.to_le_bytes());
                b[nl + 8..nl + 20].fill(0xff);
            }
            let pr = v.presence as usize;
            if pr != 0 && pr + 16 <= b.len() {
                b[pr..].fill(0xff);
            }
        });
    }
}

/// Deterministic GPU pseudo-fuzzer across all 5 tape formats (`17p`, `17l`, `17lp`, `16`, `16z`) plus
/// adversarial `TapeView` field mutations (stride mismatch, 32-bit/64-bit wraparound offsets).
/// Runs tightly bounded dispatches on real Metal / CUDA GPUs to verify zero hangs, faults, or OOB reads.
#[test]
fn device_gpu_fuzz_mutated_tapes_and_corrupt_views() {
    if rerail_gpu::shared::get().is_none() {
        eprintln!("no GPU device: skipping device_gpu_fuzz_mutated_tapes_and_corrupt_views");
        return;
    }
    use rerail_clif::view::cache;
    use rerail_gpu::kernels::{alloc, buffer_of, launch, read};

    let shared = rerail_gpu::shared::get().expect("a GPU device");
    let program = rerail_gpu::kernels::program("tape_harden_reads.uglykl", GPU_HARDENING_KERNEL)
        .unwrap_or_else(|e| panic!("compile GPU_HARDENING_KERNEL: {e}"));
    let fix = make_fixture(96);

    let mut rng = 0x517cc1b727220a95u64;
    let mut next_u64 = || {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        rng
    };

    let formats: [(&str, &[u8], &TapeView); 5] = [
        ("f17p", &fix.f17p_bytes, &fix.f17p_view),
        ("f17l", &fix.f17l_bytes, &fix.f17l_view),
        ("f17lp", &fix.f17_bytes, &fix.f17_view),
        ("f16", &fix.f16_bytes, &fix.f16_view),
        ("f16z", &fix.f16z_bytes, &fix.f16z_view),
    ];

    for (fmt, base_bytes, base_view) in formats {
        for round in 0..8usize {
            let mut bytes = base_bytes.to_vec();
            let mut view = *base_view;
            // Apply deterministic post-load mutations to the mapped tape bytes.
            for _ in 0..24 {
                let len = bytes.len();
                let at = (next_u64() as usize) % len;
                match (next_u64() & 3) as u8 {
                    0 => bytes[at] ^= (next_u64() as u8) | 1,
                    1 => {
                        let span = ((next_u64() as usize) & 15).min(len - at);
                        bytes[at..at + span].fill(0xff);
                    }
                    2 => {
                        let span = ((next_u64() as usize) & 15).min(len - at);
                        bytes[at..at + span].fill(0x00);
                    }
                    _ => {
                        if at + 4 <= len {
                            let extremes = [0u32, 1, 255, 0x7fff_ffff, 0x8000_0000, 0xffff_fff8, u32::MAX];
                            let w = extremes[(next_u64() as usize) % extremes.len()];
                            bytes[at..at + 4].copy_from_slice(&w.to_le_bytes());
                        }
                    }
                }
            }
            // On rounds 6..8, also fuzz `TapeView` fields (stride mismatch, overflowing side/columns).
            if round == 6 && view.format == 17 {
                view.stride = 19; // > GROUP_NO_PLACES (15)
                view.columns[1] = 0xFFFF_FFF8; // pre-check u32 wrap vector
            } else if round == 7 {
                view.side[0] = u32::MAX;
                view.lines = u32::MAX - 8;
            }

            let cache_at = if view.format == rerail_clif::view::F16Z_FORMAT {
                let blocks = view.nodes.div_ceil(rerail_clif::view::F16Z_BLOCK).max(1);
                let spec = cache::Spec::new(3, blocks + 2, view.columns[3].max(4096) as usize);
                let at = bytes.len().next_multiple_of(64);
                bytes.resize(at + spec.bytes(), 0);
                spec.init(&mut bytes[at..]).unwrap();
                view.columns[3] = spec.entry_bytes() as u32;
                view.columns[4] = 1;
                at as u32
            } else {
                bytes.resize(bytes.len().next_multiple_of(8) + 8, 0);
                0u32
            };

            let n = view.nodes;
            let view_words: [u32; 35] = unsafe { std::mem::transmute(view) };
            let tape_buf = buffer_of(&bytes).unwrap();
            let view_buf = buffer_of(&view_words).unwrap();
            let out_buf = alloc::<u32>(n as usize * 14).unwrap();
            let mut q = rerail_gpu::device::ComputeQueue::new(&shared.queue);
            let started = Instant::now();
            launch(&q, program.function("t_harden_reads").unwrap())
                .value("args", &HardenArgs { n, cache: cache_at })
                .buffer("tape", &tape_buf)
                .buffer("view", &view_buf)
                .buffer("out", &out_buf)
                .run(&[(n as usize).div_ceil(64) as u64], &[64])
                .unwrap_or_else(|e| panic!("{fmt}/round-{round}: GPU launch failed: {e}"));
            q.flush().await_().unwrap_or_else(|e| panic!("{fmt}/round-{round}: GPU await failed: {e}"));
            let elapsed = started.elapsed();
            assert!(elapsed.as_secs_f64() < 2.0, "{fmt}/round-{round}: GPU launch took {elapsed:?} (hang/quadratic)");
            let out: Vec<u32> = read(&out_buf, n as usize * 14);
            for i in 0..n {
                let o = &out[i as usize * 14..][..14];
                let (eo, s, e, p, fc) = (o[1], o[3], o[4], o[5], o[7]);
                assert!(eo > i && eo <= n, "{fmt}/round-{round}: GPU end_of({i}) = {eo} (nodes={n})");
                assert!(s <= e && e <= view.source_len, "{fmt}/round-{round}: GPU span({i}) = {s}..{e} > {}", view.source_len);
                assert!(p == NONE || p < n, "{fmt}/round-{round}: GPU parent({i}) = {p} >= {n}");
                assert!(fc == NONE || fc < n, "{fmt}/round-{round}: GPU first_child({i}) = {fc} >= {n}");
            }
        }
    }
}

/// White-box regression tests for concrete address-generation integer overflow / wraparound vectors
/// across Rust `rerail-reads`, CLIF JIT, and generated vectorized `lanes.rs`, wrapped in `PROT_NONE` guard pages.
#[test]
fn address_generation_overflow_regressions_rust_clif_and_lanes() {
    use rerail_reads::LinearProof;
    use rerail_ukl_lanes::{every, u};

    let fix = make_fixture(32);
    let reads = rerail_clif::jit::Reads::new();
    let jit = JitFns::from(&reads);
    let f17_side_jit: extern "C" fn(*const u8, *const TapeView, *const u8, u32, u32) -> u32 =
        unsafe { std::mem::transmute(reads.function("tape_f17_side")) };
    let f16_side_jit: extern "C" fn(*const u8, *const TapeView, *const u8, u32, u32) -> u64 =
        unsafe { std::mem::transmute(reads.function("tape_f16_side")) };

    // 1. 64-bit `<< 3` wraparound in `has_kind` and `aux_at`:
    //    kinds=0x4000_0000, fields=0, count=0x8000_0001, block=0x7FFF_FFFF -> idx*(k+f)=2^61 -> <<3 wraps u64 to 0!
    {
        let mut buf = vec![0u8; 128];
        // Presence at offset 16: kinds, fields, count, tail
        buf[16..20].copy_from_slice(&0x4000_0000u32.to_le_bytes());
        buf[20..24].copy_from_slice(&0u32.to_le_bytes());
        buf[24..28].copy_from_slice(&0x8000_0001u32.to_le_bytes());
        buf[28..32].copy_from_slice(&0u32.to_le_bytes());
        // Put all 1s right after the header so a wrapped offset=16 would return 1 instead of 0!
        buf[32..64].fill(0xff);
        let g = GuardedBoth::trailing(&buf);
        let mut v = TapeView {
            format: 16,
            nodes: 32,
            presence: 16,
            tape_len: g.as_slice().len() as u32,
            ..Default::default()
        };
        let tv = u::<usize, 1>(g.as_slice().as_ptr() as usize);
        let vv = u::<usize, 1>((&v as *const TapeView) as usize);
        let zv = u::<usize, 1>(0);

        assert_eq!(rerail_reads::tape::has_kind(g.as_slice(), &v, 0x7FFF_FFFF, 0), 0);
        assert_eq!((jit.has_kind)(g.as_slice().as_ptr(), &v, std::ptr::null(), 0x7FFF_FFFF, 0), 0);
        let lane_res = unsafe {
            rerail_reads::lanes::clif_tape_has_kind(every::<1>(), tv, vv, zv, u(0x7FFF_FFFFu32), u(0u32)).0
        };
        assert_eq!(lane_res, 0);

        // Same wraparound vector for `aux_at` (`kinds=0x8000_0000, fields=0x8000_0000, count=0x2000_0000` -> product=2^61 -> <<3=0).
        let mut buf2 = vec![0u8; 128];
        buf2[16..20].copy_from_slice(&0x8000_0000u32.to_le_bytes());
        buf2[20..24].copy_from_slice(&0x8000_0000u32.to_le_bytes());
        buf2[24..28].copy_from_slice(&0x2000_0000u32.to_le_bytes());
        buf2[28..32].copy_from_slice(&0u32.to_le_bytes());
        let g2 = GuardedBoth::trailing(&buf2);
        v.tape_len = g2.as_slice().len() as u32;
        let tv2 = u::<usize, 1>(g2.as_slice().as_ptr() as usize);
        let vv2 = u::<usize, 1>((&v as *const TapeView) as usize);
        let aux_off = unsafe { rerail_reads::lanes::ukl_aux_in_home(every::<1>(), tv2, vv2, zv).0 };
        assert_eq!(aux_off, 0, "ukl_aux_in_home must reject 64-bit << 3 wraparound");
        assert_eq!((jit.place)(g2.as_slice().as_ptr(), &v, std::ptr::null(), 1), rerail_reads::tape::NONE);
    }

    // 2. `f17_side` pre-check u32 wrap: `columns[1] = 0xFFFF_FFF8, f = 1` wrapped `table = 0` before `table + 8 <= tlen`.
    {
        let mut buf = vec![0xFFu8; 128];
        // Write a non-zero valid-looking table at offset 0 so if `columns[1] + 8` wraps to 0 it would read it!
        buf[0..4].copy_from_slice(&16u32.to_le_bytes());
        buf[4..8].copy_from_slice(&32u32.to_le_bytes());
        let g = GuardedBoth::trailing(&buf);
        let mut v = TapeView {
            format: 17,
            nodes: 32,
            tape_len: g.as_slice().len() as u32,
            ..Default::default()
        };
        v.columns[1] = 0xFFFF_FFF8;
        let tv = u::<usize, 1>(g.as_slice().as_ptr() as usize);
        let vv = u::<usize, 1>((&v as *const TapeView) as usize);
        let zv = u::<usize, 1>(0);
        assert_eq!(f17_side_jit(g.as_slice().as_ptr(), &v, std::ptr::null(), 1, 0), 0);
        let lane_s = unsafe { rerail_reads::lanes::clif_f17_side(every::<1>(), tv, vv, zv, u(1u32), u(0u32)).0 };
        assert_eq!(lane_s, 0);
    }

    // 3. `f16::side` `nsub == 0` (when `i >= v.nodes`) under leading PROT_NONE guard page:
    //    previously CLIF computed `last = nsub - 1 = u32::MAX` -> `start - 2` reading before `side`!
    {
        let g = GuardedBoth::leading(&fix.f16_bytes);
        let mut v = fix.f16_view;
        v.nodes = 0; // forces blocks = 0, nsub = 0!
        let _ = f16_side_jit(g.as_slice().as_ptr(), &v, std::ptr::null(), 0, 0);
        assert_eq!(f16_side_jit(g.as_slice().as_ptr(), &v, std::ptr::null(), 0, 0), 0);
    }

    // 4. Hoisted `LinearProof` & `TapeView` layout proofs:
    assert!(fix.f16_view.prove_f16_blocks().is_some());
    assert!(fix.f17p_view.prove_f17_groups().is_some());
    assert!(fix.f17_view.prove_f17_groups().is_some());
    let mut bad_v = fix.f16_view;
    bad_v.nodes = 1 << 20;
    bad_v.stride = 0x0100_0000;
    assert!(bad_v.prove_f16_blocks().is_none(), "overflowing f16 column layout must fail hoisted LinearProof");
    let p = LinearProof::new(64, 100, 16, 2000).expect("valid proof");
    assert_eq!(p.offset(0), Some(64));
    assert_eq!(p.offset(99), Some(64 + 99 * 16));
    assert_eq!(p.offset(100), None);
    assert!(LinearProof::new(0xFFFF_FF00, 16, 32, u32::MAX).is_none(), "u32 overflow must fail LinearProof");

    // 5. Rust `lz4` malformed huge-length stream must stop cleanly without wraparound or OOB.
    let mut bad_lz4 = vec![0xFFu8; 64];
    bad_lz4[0] = 0xF0;
    let mut out = [0u8; 32];
    let out_len = out.len();
    let n = rerail_reads::tape::lz4(&bad_lz4, 0, bad_lz4.len(), &mut out, out_len);
    assert!(n <= out_len);
}

#[test]
#[ignore]
fn bench_hardening_overhead() {
    use rerail_reads::lanes::*;
    use rerail_reads::tape::f16 as f16_reads;
    use rerail_ukl_lanes::{every, u};
    use std::hint::black_box;
    use std::time::Instant;

    let fix = make_fixture(20_000);
    let reads = rerail_clif::jit::Reads::new();
    let jit = JitFns::from(&reads);
    let n = fix.f16_view.nodes;
    let passes = 5u32;
    let total_nodes = (n as u64) * (passes as u64);

    // 1. Format-16 hot reads (size, number, start, end, parent, end_of)
    let mut acc = 0u64;
    let t0 = Instant::now();
    for _ in 0..passes {
        for i in 0..n {
            acc = acc
                .wrapping_add(f16_reads::size(&fix.f16_bytes, &fix.f16_view, i) as u64)
                .wrapping_add(f16_reads::number(&fix.f16_bytes, &fix.f16_view, i) as u64)
                .wrapping_add(f16_reads::start(&fix.f16_bytes, &fix.f16_view, i) as u64)
                .wrapping_add(f16_reads::end(&fix.f16_bytes, &fix.f16_view, i) as u64)
                .wrapping_add(f16_reads::parent(&fix.f16_bytes, &fix.f16_view, i) as u64);
        }
    }
    let f16_rust_ns = t0.elapsed().as_secs_f64() * 1e9 / total_nodes as f64;
    black_box(acc);

    let mut acc = 0u64;
    let t1 = Instant::now();
    let (tp, vp) = (fix.f16_bytes.as_ptr(), &fix.f16_view as *const TapeView);
    for _ in 0..passes {
        for i in 0..n {
            acc = acc
                .wrapping_add((jit.size)(tp, vp, std::ptr::null(), i) as u64)
                .wrapping_add((jit.number)(tp, vp, std::ptr::null(), i) as u64)
                .wrapping_add((jit.start)(tp, vp, std::ptr::null(), i) as u64)
                .wrapping_add((jit.end)(tp, vp, std::ptr::null(), i) as u64)
                .wrapping_add((jit.parent)(tp, vp, std::ptr::null(), i) as u64);
        }
    }
    let f16_jit_ns = t1.elapsed().as_secs_f64() * 1e9 / total_nodes as f64;
    black_box(acc);

    // 2. Format-17p (default: places held, stride=12) hot reads (Rust + CLIF JIT + lanes, including `place`)
    let mut acc = 0u64;
    let t2r = Instant::now();
    let s17p = rt::f17::S { t: &fix.f17p_bytes, v: &fix.f17p_view };
    for _ in 0..passes {
        for i in 0..n {
            acc = acc
                .wrapping_add(s17p.size(i) as u64)
                .wrapping_add(s17p.number(i) as u64)
                .wrapping_add(s17p.start(i) as u64)
                .wrapping_add(s17p.end(i) as u64)
                .wrapping_add(s17p.parent(i) as u64)
                .wrapping_add(s17p.place(i).unwrap_or(0) as u64);
        }
    }
    let f17p_rust_ns = t2r.elapsed().as_secs_f64() * 1e9 / total_nodes as f64;
    black_box(acc);

    let mut acc = 0u64;
    let t2 = Instant::now();
    let (tp17, vp17) = (fix.f17p_bytes.as_ptr(), &fix.f17p_view as *const TapeView);
    for _ in 0..passes {
        for i in 0..n {
            acc = acc
                .wrapping_add((jit.size)(tp17, vp17, std::ptr::null(), i) as u64)
                .wrapping_add((jit.number)(tp17, vp17, std::ptr::null(), i) as u64)
                .wrapping_add((jit.start)(tp17, vp17, std::ptr::null(), i) as u64)
                .wrapping_add((jit.end)(tp17, vp17, std::ptr::null(), i) as u64)
                .wrapping_add((jit.parent)(tp17, vp17, std::ptr::null(), i) as u64)
                .wrapping_add((jit.place)(tp17, vp17, std::ptr::null(), i) as u64);
        }
    }
    let f17p_jit_ns = t2.elapsed().as_secs_f64() * 1e9 / total_nodes as f64;
    black_box(acc);

    let mut acc = 0u64;
    let t3 = Instant::now();
    let (tv, vv, zv) = (u::<usize, 1>(tp17 as usize), u::<usize, 1>(vp17 as usize), u::<usize, 1>(0));
    for _ in 0..passes {
        for i in 0..n {
            let iv = u(i);
            unsafe {
                acc = acc
                    .wrapping_add(clif_f17_size(every::<1>(), tv, vv, zv, iv).0 as u64)
                    .wrapping_add(clif_f17_number(every::<1>(), tv, vv, zv, iv).0 as u64)
                    .wrapping_add(clif_f17_start(every::<1>(), tv, vv, zv, iv).0 as u64)
                    .wrapping_add(clif_f17_end(every::<1>(), tv, vv, zv, iv).0 as u64)
                    .wrapping_add(clif_f17_parent(every::<1>(), tv, vv, zv, iv).0 as u64)
                    .wrapping_add(clif_f17_held_place(every::<1>(), tv, vv, zv, iv).0 as u64);
            }
        }
    }
    let f17p_lanes_ns = t3.elapsed().as_secs_f64() * 1e9 / total_nodes as f64;
    black_box(acc);

    // 3. Indirect/aux/newline paths (line, line_start, has_kind, place) on f16 JIT + Rust
    let indirect_n = n.min(2000);
    let mut acc = 0u64;
    let t4 = Instant::now();
    for _ in 0..passes {
        for i in 0..indirect_n {
            let s = f16_reads::start(&fix.f16_bytes, &fix.f16_view, i);
            acc = acc
                .wrapping_add(f16_reads::line(&fix.f16_bytes, &fix.f16_view, s) as u64)
                .wrapping_add(f16_reads::line_start(&fix.f16_bytes, &fix.f16_view, i % 100) as u64)
                .wrapping_add(rerail_reads::tape::has_kind(&fix.f16_bytes, &fix.f16_view, NONE, i % 64) as u64);
        }
    }
    let ind_rust_ns = t4.elapsed().as_secs_f64() * 1e9 / (indirect_n as u64 * passes as u64) as f64;
    black_box(acc);

    let mut acc = 0u64;
    let t5 = Instant::now();
    for _ in 0..passes {
        for i in 0..indirect_n {
            let s = (jit.start)(tp, vp, std::ptr::null(), i);
            acc = acc
                .wrapping_add((jit.line)(tp, vp, std::ptr::null(), s) as u64)
                .wrapping_add((jit.line_start)(tp, vp, std::ptr::null(), i % 100) as u64)
                .wrapping_add((jit.has_kind)(tp, vp, std::ptr::null(), NONE, i % 64) as u64);
        }
    }
    let ind_jit_ns = t5.elapsed().as_secs_f64() * 1e9 / (indirect_n as u64 * passes as u64) as f64;
    black_box(acc);

    eprintln!(
        "TAPE_BENCH(TRUST_MAPPED={}): f17p_rust={f17p_rust_ns:.2}ns/node f17p_jit={f17p_jit_ns:.2}ns/node f17p_lanes={f17p_lanes_ns:.2}ns/node f16_rust={f16_rust_ns:.2}ns/node f16_jit={f16_jit_ns:.2}ns/node ind_rust={ind_rust_ns:.2}ns/node ind_jit={ind_jit_ns:.2}ns/node",
        rerail_reads::TRUST_MAPPED
    );
}
