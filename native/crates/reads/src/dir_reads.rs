//! A batch's views read through their directory where it lies (decision 0353 step 4d), on the host: a document found
//! from its directory's row (`doc`), a row of a view from it once (`At`), and a view's row by its number (`Rows`).
//! Every reader of a view on the CPU reads it here: the join classes (decision 0724). A directory's homes are
//! references (decision 0740), each resolved through the host's table of bases its reader passes.
//!
//! # Safety
//!
//! Every read takes a document of a directory in its batch's block (`doc`'s caller's), and rows and nodes within
//! what it holds.
#![allow(unsafe_op_in_unsafe_fn, clippy::missing_safety_doc)]

use crate::view_reads::{Doc, Place, Tape};
use crate::views::{ViewDir, ViewDoc, ViewHome, ViewRow, code_atoms};

/// The directory's block: its address less its offset in it.
#[inline]
pub unsafe fn block(d: *const ViewDir) -> *const u8 {
    d.cast::<u8>().wrapping_sub((*d).at as usize)
}

/// Home `h`'s bytes at `at`: its reference (decision 0740) resolved through the host's table of bases (`b`,
/// `rerail_blocks::descriptor::host_table`: word `d` the base of descriptor `d`'s block); null for a home never
/// written (0).
#[inline]
pub unsafe fn home(b: *const *mut u8, d: *const ViewDir, h: u32, at: u64) -> *const u8 {
    let homes = block(d).add((*d).homes as usize).cast::<ViewHome>();
    let r = (*homes.add(h as usize)).r;
    if r == 0 {
        return core::ptr::null();
    }
    (*b.add((r >> 32) as usize)).cast_const().wrapping_add(r as u32 as usize).wrapping_add(at as usize)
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

/// Directory `d`'s document `m` as the views' reads take it, its homes resolved through the host's table `b`: its
/// entry, its tape in its home (a 16z
/// tape with the cache its batch's reads share, the directory's home of it), its line index and its source where they
/// lie, and its language's codes in the directory's codes' home (decision 0697).
#[inline]
pub unsafe fn doc<'a>(b: *const *mut u8, d: *const ViewDir, m: u32) -> Doc<'a> {
    let row = row(d, m);
    let e = &*block(d).add(row.entry as usize).cast::<ViewDoc>();
    let tape = bytes_at(home(b, d, row.homes[0], u64::from(row.tape)), row.bytes as usize);
    let lines = home(b, d, row.homes[1], u64::from(row.lines));
    // Its line index (decision 0612), its length from its head, and its word's room after it.
    let len = crate::lines::len_of(bytes_at(lines, crate::lines::HEAD)).unwrap_or(0);
    let lines = bytes_at(lines, len + 8);
    let source = bytes_at(home(b, d, row.homes[2], u64::from(row.source)), e.source_len as usize);
    let cache = match (*d).cache {
        0 => core::ptr::null(),
        k => home(b, d, k - 1, 0),
    };
    let codes = home(b, d, (*d).codes, 0);
    let tag = e.tag as u8;
    Doc::new(e, Tape::new(tape, &row.view, cache), lines, source, (code_atoms(codes, tag, 0), code_atoms(codes, tag, 1)))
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
        col(&self.d, &mut crate::units::UnitWalk::new(), self.k, self.r, c)
    }
}

/// The last view (`views::VIEWS`), `def_unit`: a kind past it reads it.
pub const LAST_VIEW: u32 = (crate::views::VIEWS.len() - 1) as u32;

/// Column `col` of view `k`'s (`views::VIEWS`) row `r` of document `d`: through `d`, which keeps the tape node it last
/// selected, so a row's columns select it once, and `def_unit`'s by the reader's walk of `d`'s units (`units`, reset
/// for `d`).
#[inline]
pub fn col(d: &Doc<'_>, units: &mut crate::units::UnitWalk, k: u32, r: u32, col: u32) -> u64 {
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


/// A view's rows of a directory, read by their numbers (the view's rows in the directory's order, `ViewRow::rows`):
/// each row's document found once, the one found last tried first, and its reads (`Doc`) kept, which keep the tape
/// node they last selected, so a row's columns select it once and the next row of the same document finds it there,
/// and its walk of the document's units (`def_unit`'s rows read in order).
/// The join classes' reads of a view on the CPU (decision 0724): no row made, no source's call a value.
pub struct Rows<'a> {
    /// The host's table of bases its homes resolve through (decision 0740).
    b: *const *mut u8,
    d: *const ViewDir,
    /// The view's place in `views::VIEWS`.
    k: u32,
    found: core::cell::RefCell<(u32, Option<Doc<'a>>, crate::units::UnitWalk)>,
}

impl<'a> Rows<'a> {
    /// View `kind`'s (its read's kind: 1 + its place in `views::VIEWS`) rows of the directory `dir` names (its
    /// reference, decision 0749: its block's descriptor and its offset there), it and its homes resolved through the
    /// host's table of bases `b` (`rerail_blocks::descriptor::host_table`). None for a kind of no view here (a placed
    /// view's, whose rows past its directory's are a relation's), or no directory.
    ///
    /// # Safety
    /// `dir` names a views' directory, its batch held while this lives; `b` the host's table.
    pub unsafe fn new(b: *const *mut u8, dir: u64, kind: u32) -> Option<Rows<'a>> {
        if kind == 0 || kind > LAST_VIEW + 1 || dir == 0 {
            return None;
        }
        let d = (*b.add((dir >> 32) as usize)).cast_const().wrapping_add(dir as u32 as usize).cast::<ViewDir>();
        Some(Rows { b, d, k: kind - 1, found: core::cell::RefCell::new((u32::MAX, None, crate::units::UnitWalk::new())) })
    }

    /// Row `r`'s column `c` (the view's own column, the source's numbering).
    ///
    /// # Safety
    /// `r` is one of the view's rows.
    #[inline]
    pub unsafe fn get(&self, r: u32, c: u32) -> i64 {
        let mut f = self.found.borrow_mut();
        let (m, doc, units) = &mut *f;
        let at = ViewDir::doc_of_row(self.d, self.k, r, *m);
        if at != *m || doc.is_none() {
            *m = at;
            *doc = Some(self::doc(self.b, self.d, at));
            *units = crate::units::UnitWalk::new();
        }
        let i = r.wrapping_sub(row(self.d, at).rows[self.k as usize]);
        match doc {
            Some(doc) => col(doc, units, self.k.min(LAST_VIEW), i, c) as i64,
            None => unreachable!("found just above"),
        }
    }

    /// Column `c` of rows `rows`, each into `out` in turn.
    ///
    /// # Safety
    /// As `get`'s, for each row.
    #[inline]
    pub unsafe fn read(&self, rows: impl Iterator<Item = u32>, c: u32, out: &mut [i64]) {
        for (o, r) in out.iter_mut().zip(rows) {
            *o = self.get(r, c);
        }
    }
}
