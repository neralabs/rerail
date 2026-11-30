//! The join program's reads of a batch's views and atoms, in Rust (decisions 0534, 0536, 0704): a view's row is a
//! read of its document's tape, numbering, lines and source where they lie, never a relation made of it (decision
//! 0353), through the views' one Rust reader, the host executor's (`rerail_reads::view_reads::Doc`). Here a
//! document is found from its directory's row (`doc`), and a row of a view from it once (`At`); and the atoms
//! directory's reads (`atoms_len`, `atoms_str`, `atoms_find`), the CLIF's written directly. A test holds each to its
//! CLIF over real batches' directories (`tests_lang`: `the_join_programs_view_reads_are_the_jits`).
//!
//! # Safety
//!
//! Every read takes a document of a directory in its batch's block (`doc`'s caller's), and rows and nodes within
//! what it holds, as its CLIF does.
#![allow(unsafe_op_in_unsafe_fn, clippy::missing_safety_doc)]

use rerail_reads::view_reads::{Doc, Place, Tape};
use rerail_reads::views::{ViewDir, ViewDoc, ViewHome, ViewRow, code_atoms};

/// The directory's block: its address less its offset in it.
#[inline]
pub unsafe fn block(d: *const ViewDir) -> *const u8 {
    d.cast::<u8>().wrapping_sub((*d).at as usize)
}

/// Home `h`'s bytes at `at`, by its host address: this executor is the host's, whatever device the directory is also
/// made for (`ViewHome::gpu` is that device's).
#[inline]
pub unsafe fn home(d: *const ViewDir, h: u32, at: u64) -> *const u8 {
    let homes = block(d).add((*d).homes as usize).cast::<ViewHome>();
    ((*homes.add(h as usize)).host as *const u8).wrapping_add(at as usize)
}

/// Directory `d`'s row `m`.
#[inline]
pub unsafe fn row<'a>(d: *const ViewDir, m: u32) -> &'a ViewRow {
    &*block(d).add((*d).rows as usize).cast::<ViewRow>().add(m as usize)
}

/// `len` bytes at `p`, or none where `p` is null: a home the document's row never wrote. A document of no nodes has
/// a row that names its entry alone (its `doc` row's path and module atoms, `RowReads`' early return in the reads
/// layer), its tape's, lines' and source's homes unset, and no view reads them.
#[inline]
unsafe fn bytes_at<'a>(p: *const u8, len: usize) -> &'a [u8] {
    if p.is_null() { &[] } else { core::slice::from_raw_parts(p, len) }
}

/// Directory `d`'s document `m` as the views' reads take it: its entry, its tape at its home's host address (a 16z
/// tape with the cache its batch's reads share, the directory's home of it), its line index and its source where they
/// lie, and its language's codes in the directory's codes' home (decision 0697).
#[inline]
pub unsafe fn doc<'a>(d: *const ViewDir, m: u32) -> Doc<'a> {
    let row = row(d, m);
    let e = &*block(d).add(row.entry as usize).cast::<ViewDoc>();
    let tape = bytes_at(home(d, row.homes[0], row.tape), row.bytes as usize);
    let lines = home(d, row.homes[1], row.lines);
    // Its line index (decision 0612), its length from its head, and its word's room after it.
    let len = rerail_reads::lines::len_of(bytes_at(lines, rerail_reads::lines::HEAD)).unwrap_or(0);
    let lines = bytes_at(lines, len + 8);
    let source = bytes_at(home(d, row.homes[2], row.source), e.source_len as usize);
    let cache = match (*d).cache {
        0 => core::ptr::null(),
        k => home(d, k - 1, 0),
    };
    let codes = home(d, (*d).codes, 0);
    let tag = e.tag as u8;
    Doc::new(e, Tape::new(tape, &row.view, cache), lines, source, (code_atoms(codes, tag, 0), code_atoms(codes, tag, 1)))
}

/// Node `low`'s (a node id's low half) span of directory `d`'s document `m`'s source, read where it lies
/// (`join_stages`' `node_txt`, decision 0287 §2): its numbered node's bytes (`text_span`), or, for a document's `source`
/// span or a `src_line` span (decision 0353 row 7), its line's bytes less its terminator where it has one
/// (`line_terminated`, `lines::length_ending_at`), marked a line's (`rr_node_text_any` reads it, `rr_node_text` not).
/// None for a node the document does not number.
pub unsafe fn node_span(d: *const ViewDir, m: u32, low: u32) -> Option<(*const u8, u32, bool)> {
    let doc = doc(d, m);
    let source = doc.source.as_ptr();
    let line = doc.line_span(low);
    if line != u64::MAX {
        let (from, mut to) = ((line >> 32) as u32, line as u32);
        if doc.line_terminated(low) {
            to = to.wrapping_sub(rerail_reads::lines::length_ending_at(doc.source, to.wrapping_sub(1) as usize) as u32);
        }
        return Some((source.add(from as usize), to.saturating_sub(from), true));
    }
    let l = doc.number(low);
    if l == rerail_reads::views::NO_ROW {
        return None;
    }
    let span = doc.text_span(l);
    let (from, to) = ((span >> 32) as u32, span as u32);
    Some((source.add(from as usize), to.saturating_sub(from), false))
}

/// Node `low`'s text in directory `d`'s document `m` as `@rr_node_name` reads it (`TEXTFN_NODE_NAME`): its bytes and
/// its kind flags (`Doc::kind_flags`: `views::KIND_NAME`, `KIND_VARIABLE`, `KIND_UNHELD`); flags 0 for a line's span,
/// which is no node and has no name. None for a node the document does not number.
pub unsafe fn node_name_span(d: *const ViewDir, m: u32, low: u32) -> Option<(*const u8, u32, u32)> {
    let doc = doc(d, m);
    let source = doc.source.as_ptr();
    if doc.line_span(low) != u64::MAX {
        return Some((source, 0, 0));
    }
    let l = doc.number(low);
    if l == rerail_reads::views::NO_ROW {
        return None;
    }
    let span = doc.text_span(l);
    let (from, to) = ((span >> 32) as u32, span as u32);
    Some((source.add(from as usize), to.saturating_sub(from), doc.kind_flags(l)))
}

/// Node `low`'s operator at place `i` in directory `d`'s document `m` (`@rr_node_op_at`, `TEXTFN_NODE_OP_AT`): its name
/// atom (`Doc::op_at`), `NO_ROW` past its last, `OP_UNHELD` where the entry holds none; `Err(true)` for a line's span
/// (no node: no row), `Err(false)` for a node the document does not number.
pub unsafe fn node_op_at(d: *const ViewDir, m: u32, low: u32, i: u32) -> Result<u32, bool> {
    let doc = doc(d, m);
    if doc.line_span(low) != u64::MAX {
        return Err(true);
    }
    let l = doc.number(low);
    if l == rerail_reads::views::NO_ROW {
        return Err(false);
    }
    Ok(doc.op_at(l, i))
}

/// Node `low`'s value in directory `d`'s document `m` (`@rr_node_value`, `TEXTFN_NODE_VALUE`): its atom (`Doc::value`),
/// `NO_ROW` for a node with none, `VALUE_UNHELD` where the entry holds no values; `Err(true)` for a line's span (no
/// node: no row), `Err(false)` for a node the document does not number.
pub unsafe fn node_value(d: *const ViewDir, m: u32, low: u32) -> Result<u32, bool> {
    let doc = doc(d, m);
    if doc.line_span(low) != u64::MAX {
        return Err(true);
    }
    let l = doc.number(low);
    if l == rerail_reads::views::NO_ROW {
        return Err(false);
    }
    Ok(doc.value(l))
}

/// Node `low`'s preorder key in directory `d`'s document `m` (`@rr_node_order`, `ARITH_NODE_ORDER`; the `order`
/// view's column 1, `Doc::order_row`): none for a node the document does not number, as the host's
/// (`LongTexts::order_any`).
pub unsafe fn node_order(d: *const ViewDir, m: u32, low: u32) -> Option<u64> {
    let doc = doc(d, m);
    let l = doc.number(low);
    (l != rerail_reads::views::NO_ROW).then(|| doc.order_row(l, 1) as u64)
}

/// A view's row found once (`at`): its document, its view (`views::VIEWS`) and its row in the document. Its document
/// keeps the tape node its columns last selected, so a row's columns select it once.
#[derive(Clone)]
pub struct At<'a> {
    d: Doc<'a>,
    k: u32,
    r: u32,
}

/// View `k`'s (`views::VIEWS`) row `r` of document `d`.
#[inline]
pub fn at(d: Doc<'_>, k: u32, r: u32) -> At<'_> {
    At { d, k, r }
}

impl<'a> At<'a> {
    /// Its document's reads.
    #[inline]
    pub fn doc(&self) -> &Doc<'a> {
        &self.d
    }

    /// Its column `col` (a row alone: its unit climbed, no walk on from a row before).
    #[inline]
    pub fn col(&self, c: u32) -> u64 {
        col(&self.d, &mut rerail_reads::units::UnitWalk::new(), self.k, self.r, c)
    }
}

/// The last view (`views::VIEWS`), `def_unit`: a kind past it reads it.
pub const LAST_VIEW: u32 = (rerail_reads::views::VIEWS.len() - 1) as u32;

/// Column `col` of view `k`'s (`views::VIEWS`) row `r` of document `d`: through `d`, which keeps the tape node it last
/// selected, so a row's columns select it once, and `def_unit`'s by the reader's walk of `d`'s units (`units`, reset
/// for `d`).
#[inline]
pub fn col(d: &Doc<'_>, units: &mut rerail_reads::units::UnitWalk, k: u32, r: u32, col: u32) -> u64 {
    (match k {
        0 => d.node(r, col),
        1 => d.child(r, col),
        2 => d.field(r, col),
        3 => d.core(r, col),
        4 => d.line(r, col),
        // A token's `Loc` views (13 to 16, decision 0724 §3) read as a node's: a row is its position.
        5 | 13 => d.loc(Place::Line, r, col),
        6 | 14 => d.loc(Place::EndLine, r, col),
        7 | 15 => d.loc(Place::Col, r, col),
        8 | 16 => d.loc(Place::Docof, r, col),
        9 => d.tape_row(r, col),
        10 => d.depth_row(r, col),
        11 => d.order_row(r, col),
        12 => d.op(r, col),
        17 => d.doc(col),
        18 => d.visit(r, col),
        19 => d.text_row(r, col),
        _ => d.unit_walked(r, col, units),
    }) as u64
}

/// The atoms reads' layouts (`rerail_blocks::atoms::AtomsArgs`, `AtomsDirRoot`, `DirEntry`; a test holds them to
/// them): a launch's arguments (how many blocks, which is the directory's and its root's offset there, each block's
/// stable id and its descriptor's offset from the record), the directory's runs' count and entries, and each entry's
/// first id, end, the id its strings start at, its block's stable id, and the byte offsets there of its ends,
/// strings and hash table from hash to id (0666's: `atoms_find`'s), with its slots.
pub(crate) mod atoms_at {
    pub const A_N: usize = 0;
    pub const A_DIR: usize = 4;
    pub const A_ROOT: usize = 8;
    pub const A_IDS: usize = 16;
    pub const A_ARGS: usize = 136;
    pub const DIR_N: usize = 0;
    pub const DIR_ENTRIES: usize = 8;
    pub const E_FIRST: usize = 0;
    pub const E_END: usize = 4;
    pub const E_FROM: usize = 8;
    pub const E_DESC: usize = 12;
    pub const E_ENDS: usize = 16;
    pub const E_STRINGS: usize = 20;
    pub const E_TABLE: usize = 32;
    pub const E_SLOTS: usize = 36;
    pub const E_SIZE: usize = 40;
}

#[inline(always)]
unsafe fn u32_at(p: *const u8, o: usize) -> u32 {
    p.add(o).cast::<u32>().read_unaligned()
}

/// The address a floor span (`RelSpan<T>`) at `p + o` names: its 32-bit offset, in units of `T`'s alignment
/// (`align`), from its own place rounded down to one.
#[inline(always)]
unsafe fn follow_rel(p: *const u8, o: usize, align: usize) -> *const u8 {
    let field = p.wrapping_add(o);
    let units = field.cast::<i32>().read_unaligned() as isize;
    field.wrapping_sub(field as usize & (align - 1)).wrapping_offset(units * align as isize)
}

/// The address of argument `k`'s block (its descriptor's) in the launch's arguments at `t`.
#[inline(always)]
unsafe fn atoms_arg(t: *const u8, k: u32) -> *const u8 {
    t.wrapping_offset(t.add(atoms_at::A_ARGS + 8 * k as usize).cast::<i64>().read_unaligned() as isize)
}

/// The directory's root, its runs' count and entries.
#[inline(always)]
unsafe fn atoms_dir(t: *const u8) -> (u32, *const u8) {
    use atoms_at::*;
    let dir = atoms_arg(t, u32_at(t, A_DIR)).wrapping_add(u32_at(t, A_ROOT) as usize);
    (u32_at(dir, DIR_N), follow_rel(dir, DIR_ENTRIES, 4))
}

/// Entry `e`'s block: the argument whose stable id is the entry's (`ids` ascending), if the launch passes it.
#[inline]
unsafe fn atoms_block(t: *const u8, e: *const u8) -> Option<*const u8> {
    use atoms_at::*;
    let (desc, n) = (u32_at(e, E_DESC), u32_at(t, A_N));
    let (mut lo, mut hi) = (0u32, n);
    while lo < hi {
        let m = lo + (hi - lo) / 2;
        if u32_at(t, A_IDS + 4 * m as usize) < desc { lo = m + 1 } else { hi = m }
    }
    (lo < n && u32_at(t, A_IDS + 4 * lo as usize) == desc).then(|| atoms_arg(t, lo))
}

/// The entry of the run holding atom `id`, and its block, if one does and the launch passes it: the last entry whose
/// first id is at most `id`, if `id` is below its end.
#[inline]
unsafe fn atoms_entry(t: *const u8, id: u32) -> Option<(*const u8, *const u8)> {
    use atoms_at::*;
    let (n, entries) = atoms_dir(t);
    let entry = |r: u32| entries.wrapping_add(r as usize * E_SIZE);
    let (mut lo, mut hi) = (0u32, n);
    while lo < hi {
        let m = lo + (hi - lo) / 2;
        if u32_at(entry(m), E_FIRST) <= id { lo = m + 1 } else { hi = m }
    }
    let e = entry(lo.max(1) - 1);
    if lo == 0 || id >= u32_at(e, E_END) {
        return None;
    }
    Some((e, atoms_block(t, e)?))
}

/// The offsets in its run's strings where atom `id` of entry `e` (its block at `block`) begins and ends.
#[inline]
unsafe fn atoms_bounds(e: *const u8, block: *const u8, id: u32) -> (u64, u64) {
    use atoms_at::*;
    let i = id.wrapping_sub(u32_at(e, E_FROM)) as usize;
    let ends = block.wrapping_add(u32_at(e, E_ENDS) as usize).cast::<u64>();
    (if i == 0 { 0 } else { ends.add(i - 1).read_unaligned() }, ends.add(i).read_unaligned())
}

/// The length of atom `id`'s string through the launch's arguments at `t`, `u32::MAX` for an id no run holds (0 for
/// id 0): the CLIF's `atoms_len` (`rerail_blocks::atoms::str_in`'s).
#[inline]
pub unsafe fn atoms_len(t: *const u8, id: u32) -> u32 {
    if id == 0 {
        return 0;
    }
    match atoms_entry(t, id) {
        Some((e, block)) => {
            let (start, end) = atoms_bounds(e, block, id);
            end.wrapping_sub(start) as u32
        }
        None => u32::MAX,
    }
}

/// The address of atom `id`'s string's first byte through the launch's arguments at `t` (theirs for an id no run
/// holds, or for id 0's empty string): the CLIF's `atoms_at`.
#[inline]
pub unsafe fn atoms_str(t: *const u8, id: u32) -> *const u8 {
    if id == 0 {
        return t;
    }
    match atoms_entry(t, id) {
        Some((e, block)) => block.wrapping_add(u32_at(e, atoms_at::E_STRINGS) as usize).wrapping_add(atoms_bounds(e, block, id).0 as usize),
        None => t,
    }
}

/// The `want`th atom (from 0, the runs in order) through the launch's arguments at `t` whose slot in its run's table,
/// probed from hash `h` to the first empty slot, has `h`'s high half, whose id is one of the run's own, and whose
/// string is `len` bytes; `u32::MAX` past the last: the CLIF's `atoms_find` (decision 0666). A run whose block the
/// launch does not pass holds none. The caller compares each one's bytes.
pub unsafe fn atoms_find(t: *const u8, h: u64, len: u32, want: u32) -> u32 {
    use atoms_at::*;
    let (n, entries) = atoms_dir(t);
    let tag = h & 0xFFFF_FFFF_0000_0000;
    let mut seen = 0u32;
    for r in 0..n {
        let e = entries.wrapping_add(r as usize * E_SIZE);
        let Some(block) = atoms_block(t, e) else { continue };
        let table = block.wrapping_add(u32_at(e, E_TABLE) as usize).cast::<u64>();
        let slots = u64::from(u32_at(e, E_SLOTS));
        let mask = slots.wrapping_sub(1);
        let (first, end) = (u32_at(e, E_FIRST), u32_at(e, E_END));
        let mut i = h & mask;
        for _ in 0..slots {
            let v = table.add(i as usize).read_unaligned();
            if v == 0 {
                break;
            }
            let id = (v as u32).wrapping_sub(1);
            if v & 0xFFFF_FFFF_0000_0000 == tag && id >= first && id < end {
                let (s0, s1) = atoms_bounds(e, block, id);
                if s1.wrapping_sub(s0) as u32 == len {
                    if seen == want {
                        return id;
                    }
                    seen += 1;
                }
            }
            i = (i + 1) & mask;
        }
    }
    u32::MAX
}
