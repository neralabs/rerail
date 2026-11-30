//! A batch's views read through their directory where it lies (decision 0353 step 4d), on the host: a document found
//! from its directory's row (`doc`), a row of a view from it once (`At`), a view's row by its number (`Rows`), and a
//! node's text span and preorder key. Every reader of a view on the CPU reads it here: the join classes (decision
//! 0724) and the CPU's join program, whose reads these were.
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

/// Directory `d`'s document `m` as the views' reads take it: its entry, its tape at its home's host address (a 16z
/// tape with the cache its batch's reads share, the directory's home of it), its line index and its source where they
/// lie, and its language's codes in the directory's codes' home (decision 0697).
#[inline]
pub unsafe fn doc<'a>(d: *const ViewDir, m: u32) -> Doc<'a> {
    let row = row(d, m);
    let e = &*block(d).add(row.entry as usize).cast::<ViewDoc>();
    let tape = core::slice::from_raw_parts(home(d, row.homes[0], row.tape), row.bytes as usize);
    let lines = home(d, row.homes[1], row.lines);
    // Its line index (decision 0612), its length from its head, and its word's room after it.
    let len = crate::lines::len_of(core::slice::from_raw_parts(lines, crate::lines::HEAD)).unwrap_or(0);
    let lines = core::slice::from_raw_parts(lines, len + 8);
    let source = core::slice::from_raw_parts(home(d, row.homes[2], row.source), e.source_len as usize);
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
            to = to.wrapping_sub(crate::lines::length_ending_at(doc.source, to.wrapping_sub(1) as usize) as u32);
        }
        return Some((source.add(from as usize), to.saturating_sub(from), true));
    }
    let l = doc.number(low);
    if l == crate::views::NO_ROW {
        return None;
    }
    let span = doc.text_span(l);
    let (from, to) = ((span >> 32) as u32, span as u32);
    Some((source.add(from as usize), to.saturating_sub(from), false))
}

/// Node `low`'s preorder key in directory `d`'s document `m` (`@rr_node_order`, `ARITH_NODE_ORDER`; the `order`
/// view's column 1, `Doc::order_row`): none for a node the document does not number, as the host's
/// (`LongTexts::order_any`).
pub unsafe fn node_order(d: *const ViewDir, m: u32, low: u32) -> Option<u64> {
    let doc = doc(d, m);
    let l = doc.number(low);
    (l != crate::views::NO_ROW).then(|| doc.order_row(l, 1) as u64)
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

    /// Its column `col`.
    #[inline]
    pub fn col(&self, c: u32) -> u64 {
        col(&self.d, self.k, self.r, c)
    }
}

/// The last view (`views::VIEWS`), `doc`: a kind past it reads it.
pub const LAST_VIEW: u32 = (crate::views::VIEWS.len() - 1) as u32;

/// Column `col` of view `k`'s (`views::VIEWS`) row `r` of document `d`: through `d`, which keeps the tape node it last
/// selected, so a row's columns select it once.
#[inline]
pub fn col(d: &Doc<'_>, k: u32, r: u32, col: u32) -> u64 {
    (match k {
        0 => d.node(r, col),
        1 => d.child(r, col),
        2 => d.field(r, col),
        3 => d.core(r, col),
        4 => d.line(r, col),
        5 => d.loc(Place::Line, r, col),
        6 => d.loc(Place::EndLine, r, col),
        7 => d.loc(Place::Col, r, col),
        8 => d.loc(Place::Docof, r, col),
        9 => d.tape_row(r, col),
        10 => d.depth_row(r, col),
        11 => d.order_row(r, col),
        12 => d.op(r, col),
        _ => d.doc(col),
    }) as u64
}


/// A view's rows of a directory, read by their numbers (the view's rows in the directory's order, `ViewRow::rows`):
/// each row's document found once, the one found last tried first, and its reads (`Doc`) kept, which keep the tape
/// node they last selected, so a row's columns select it once and the next row of the same document finds it there.
/// The join classes' reads of a view on the CPU (decision 0724): no row made, no source's call a value.
pub struct Rows<'a> {
    d: *const ViewDir,
    /// The view's place in `views::VIEWS`.
    k: u32,
    found: core::cell::RefCell<(u32, Option<Doc<'a>>)>,
}

impl<'a> Rows<'a> {
    /// View `kind`'s (its read's kind: 1 + its place in `views::VIEWS`) rows of directory `dir` (its host address).
    /// None for a kind of no view here (a placed view's, whose rows past its directory's are a relation's).
    ///
    /// # Safety
    /// `dir` is a views' directory at its host address, its batch held while this lives.
    pub unsafe fn new(dir: u64, kind: u32) -> Option<Rows<'a>> {
        if kind == 0 || kind > LAST_VIEW + 1 || dir == 0 {
            return None;
        }
        Some(Rows { d: dir as *const ViewDir, k: kind - 1, found: core::cell::RefCell::new((u32::MAX, None)) })
    }

    /// Row `r`'s column `c` (the view's own column, the source's numbering).
    ///
    /// # Safety
    /// `r` is one of the view's rows.
    #[inline]
    pub unsafe fn get(&self, r: u32, c: u32) -> i64 {
        let mut f = self.found.borrow_mut();
        let (m, doc) = &mut *f;
        let at = ViewDir::doc_of_row(self.d, self.k, r, *m);
        if at != *m || doc.is_none() {
            *m = at;
            *doc = Some(self::doc(self.d, at));
        }
        let i = r.wrapping_sub(row(self.d, at).rows[self.k as usize]);
        match doc {
            Some(doc) => col(doc, self.k.min(LAST_VIEW), i, c) as i64,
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
