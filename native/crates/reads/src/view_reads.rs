//! The views' reads in Rust, written directly (decision 0353 step 3 on the CPU, the user's standing rule: all
//! generated Rust is written directly, never translated from CLIF): a view's row is a read of the document's tape and
//! of its projection's numbering where they lie, through its entry (`ViewDoc`) in its batch's views' directory. The
//! reads in CLIF (`rerail_clif::view_reads`) are the JIT's and the kernels'; these take the same steps over the same
//! bytes, so the host's executor reads the same blocks as the device's. Tests hold them to the JIT's and to the
//! host's rows (`the_view_reads_are_the_hosts_rows`, and an embedder's placement in `the_rust_reads_place_an_embedders_spans_as_its_segments_do`).
//!
//! The views no CLIF reads yet (`tape`, `ast_depth`, `node_order`, `next_sibling`, `rr_report_location`) are read here
//! from the same entry and tape: their first definition, the host's rows the reference.

use crate::tape::{NONE, f16, f16z::Z, f17};
use crate::ids::{INDEX_BITS, Nodes, Numbering, SLOT_BITS, SPAN_SLOTS};
use crate::view::{F16_FORMAT, F16Z_FORMAT, F17_FORMAT, TapeView};
use crate::views::{NO_ROW, NO_SPAN, PLACED_AT, PLACED_COPIED, PLACED_SEGMENTS, PLACED_TABLE, ViewDoc};

/// A document's tape as the views read it: its bytes from its view's base, its view, in its format; a 16z tape with
/// the cache its reads share.
#[derive(Clone, Copy)]
pub enum Tape<'a> {
    F16(&'a [u8], &'a TapeView),
    F16Z(Z<'a>),
    /// A format 17 tape, read in place with no cache (`f17::S`).
    F17(f17::S<'a>),
}

impl<'a> Tape<'a> {
    /// The tape `t` of view `v`; `cache`, the cache a 16z tape's reads share (a live `view::cache::Spec` of at least
    /// the view's entry size), unread for another format.
    pub fn new(t: &'a [u8], v: &'a TapeView, cache: *const u8) -> Tape<'a> {
        match v.format {
            F16Z_FORMAT => Tape::F16Z(Z { t, v, cache }),
            F17_FORMAT => Tape::F17(f17::S { t, v }),
            F16_FORMAT => Tape::F16(t, v),
            f => panic!("a tape view of format {f}: the formats are 16, 16z and 17"),
        }
    }
    /// The format 17 tape `t` of view `v` (its own, `Tape16Z::view`), read in place (`f17::S`, AD-003).
    pub fn standalone(t: &'a [u8], v: &'a TapeView) -> Tape<'a> {
        Tape::F17(f17::S { t, v })
    }
    fn view(&self) -> &TapeView {
        match self {
            Tape::F16(_, v) => v,
            Tape::F16Z(z) => z.v,
            Tape::F17(s) => s.v,
        }
    }
    #[inline]
    pub fn number(&self, i: u32) -> u32 {
        match *self {
            Tape::F16(t, v) => f16::number(t, v, i),
            Tape::F16Z(z) => z.number(i),
            Tape::F17(s) => s.number(i),
        }
    }
    #[inline]
    pub fn size(&self, i: u32) -> u32 {
        match *self {
            Tape::F16(t, v) => f16::size(t, v, i),
            Tape::F16Z(z) => z.size(i),
            Tape::F17(s) => s.size(i),
        }
    }
    #[inline]
    pub fn start(&self, i: u32) -> u32 {
        match *self {
            Tape::F16(t, v) => f16::start(t, v, i),
            Tape::F16Z(z) => z.start(i),
            Tape::F17(s) => s.start(i),
        }
    }
    #[inline]
    pub fn end(&self, i: u32) -> u32 {
        match *self {
            Tape::F16(t, v) => f16::end(t, v, i),
            Tape::F16Z(z) => z.end(i),
            Tape::F17(s) => s.end(i),
        }
    }
    /// Nodes `from..to`'s spans in order, `f(node, start, end)`: each start from the one before (a gap's add), as
    /// `start` and `end` answer, so a scan of a view's rows reads no checkpoint or group start a row. A 16z tape's are
    /// its point reads (its blocks from its cache).
    #[inline]
    pub fn spans(&self, from: u32, to: u32, mut f: impl FnMut(u32, u32, u32)) {
        let to = to.min(self.view().nodes);
        if from >= to {
            return;
        }
        let len = self.view().source_len;
        let mut go = |start_next: &dyn Fn(u32, u32) -> u32, length: &dyn Fn(u32) -> u32, first: u32| {
            let mut stated = first;
            for i in from..to {
                if i != from {
                    stated = start_next(i, stated);
                }
                let start = stated.min(len);
                f(i, start, stated.wrapping_add(length(i)).max(start).min(len));
            }
        };
        match *self {
            Tape::F16(t, v) => go(&|i, p| f16::start_next(t, v, i, p), &|i| f16::length(t, v, i), f16::start_stated(t, v, from)),
            Tape::F17(s) => go(&|i, p| s.start_next(i, p), &|i| s.length(i), s.start_stated(from)),
            Tape::F16Z(z) => (from..to).for_each(|i| f(i, z.start(i), z.end(i))),
        }
    }
    /// Node `i`'s children in order, `f(child)` until it answers false: `first_child` and `next_in`'s hops. (A
    /// format 17 group's children in one vector compare was slower: AD-009.)
    #[inline]
    pub fn children(&self, i: u32, mut f: impl FnMut(u32) -> bool) {
        let end = self.end_of(i);
        let mut c = self.first_child(i);
        while c != NONE && f(c) {
            c = self.next_in(c, end);
        }
    }
    /// The node's parent, `NONE` at the root (`tape_parent`).
    #[inline]
    pub fn parent(&self, i: u32) -> u32 {
        if i == 0 {
            return NONE;
        }
        match *self {
            Tape::F16(t, v) => f16::parent(t, v, i),
            Tape::F16Z(z) => z.parent(i),
            Tape::F17(s) => s.parent(i),
        }
    }
    /// The line (from 0) of the node's start (`end`: of its end), where the tape holds lines (format 17's line groups,
    /// AD-006), else `None`: a line is then read in the newline index.
    #[inline(always)]
    pub fn held_line(&self, i: u32, end: bool) -> Option<u32> {
        match self {
            Tape::F17(s) if end => s.end_line(i),
            Tape::F17(s) => s.line(i),
            _ => None,
        }
    }
    /// One past the node's subtree, no further than the tape's nodes (`tape_end_of`, `hop`).
    #[inline]
    pub fn end_of(&self, i: u32) -> u32 {
        i.saturating_add(self.size(i).max(1)).min(self.view().nodes)
    }
    /// The node's first child, or `NONE` (`tape_first_child`).
    #[inline]
    pub fn first_child(&self, i: u32) -> u32 {
        if self.size(i) > 1 && i.saturating_add(1) < self.view().nodes { i + 1 } else { NONE }
    }
    /// The node after `i`'s subtree while it is before `end`, else `NONE` (`tape_next_in`).
    #[inline]
    pub fn next_in(&self, i: u32, end: u32) -> u32 {
        let after = self.end_of(i);
        if after < end { after } else { NONE }
    }
    /// Named node `node`'s place among its parent's named children (`tape_place`): `crate::tape::place`, the
    /// one Rust read of it, over this tape's reads. `NONE` where the home holds no index.
    pub fn place(&self, node: u32) -> u32 {
        self.place_by(node, false)
    }
    /// Named node `node`'s place among its parent's named children that are no comment (`tape_place_past_comments`,
    /// T's shape's places), as `place`.
    pub fn place_past_comments(&self, node: u32) -> u32 {
        self.place_by(node, true)
    }
    fn place_by(&self, node: u32, past_comments: bool) -> u32 {
        if let (Tape::F17(s), false) = (self, past_comments)
            && let Some(p) = s.place(node)
        {
            return p;
        }
        let t = match *self {
            Tape::F16(t, _) => t,
            Tape::F16Z(z) => z.t,
            Tape::F17(s) => s.t,
        };
        crate::tape::place(t, self.view(), node, past_comments, |x| self.parent(x), |x| self.number(x), |x| self.end_of(x))
    }
}

/// Which place a `Loc` view's second column holds (`view_loc_*`), and core.rerail's `rr_report_location`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    Line,
    EndLine,
    Col,
    Docof,
    /// `rr_report_location(n, line, column, end_line, end_column)`: each end's line and its column from 1.
    Report,
}

/// A document as its views' reads take it: its entry, its tape, and its line index (decision 0612: its language's
/// one, `newlines`, with its word's room after it), where its directory row places them; and its source where it
/// lies, whose bytes say where a line's text ends (its terminator's length: `Report`'s end column).
#[derive(Clone)]
pub struct Doc<'a> {
    pub entry: &'a ViewDoc,
    pub tape: Tape<'a>,
    pub lines: &'a [u8],
    pub source: &'a [u8],
    /// Its language's codes' kind atoms and field atoms, by code (decision 0697, `views::code_atoms`): the `node`
    /// view's kind and the `field` view's field.
    pub kinds: &'a [u32],
    pub fields: &'a [u32],
    /// The numbered node last selected and its tape node (`tape_node`), and the `field` view's row it is the node of
    /// (`fielded`; `u32::MAX`: none): a row's columns read one after another select its node once. `u32::MAX`: none
    /// yet.
    last: std::cell::Cell<Selected>,
    /// The walk of the numbering on from the last node selected (`Numbering::nodes_at`), made by the first row read in
    /// order after it: each next row's node its next set bit, with no select (an index's keys, a copy, a scan).
    walk: std::cell::Cell<Option<Nodes<'a>>>,
}

/// What a `Doc` last selected (`Doc::selected`): numbered node `l`, its tape node `x`, and the `field` view's row
/// `field_row` whose node it is (`u32::MAX`: none).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Selected {
    pub l: u32,
    pub x: u32,
    pub field_row: u32,
}

impl Selected {
    /// Nothing selected.
    pub const NONE: Selected = Selected { l: u32::MAX, x: 0, field_row: u32::MAX };
}

impl<'a> Doc<'a> {
    /// The document's reads, through its directory row's `entry`, with its language's codes' `(kinds, fields)`.
    #[inline]
    pub fn new(entry: &'a ViewDoc, tape: Tape<'a>, lines: &'a [u8], source: &'a [u8], (kinds, fields): (&'a [u32], &'a [u32])) -> Doc<'a> {
        Doc { entry, tape, lines, source, kinds, fields, last: std::cell::Cell::new(Selected::NONE), walk: std::cell::Cell::new(None) }
    }
    #[inline(always)]
    fn numbering(&self) -> &'a Numbering {
        // SAFETY: the entry's numbering, one, set where the entry was made (`ViewEntry::new`) to its projection's in
        // the same block, which lives as long as the entry.
        unsafe { &self.entry.numbering.as_slice::<Numbering>()[0] }
    }
    #[inline(always)]
    fn items(&self, run: &'a crate::ids::Run) -> &'a [u32] {
        // SAFETY: one of the entry's runs of u32s, set where it was made, in its block.
        unsafe { run.as_slice::<u32>() }
    }
    /// What it last selected: what a caller keeps to read the document again without selecting the node again.
    #[inline]
    pub fn selected(&self) -> Selected {
        self.last.get()
    }
    /// It, knowing numbered node `l`'s tape node `x` (a probe's hop found it), and the `field` view's row it is the
    /// node of (`u32::MAX`: not known).
    #[inline]
    pub fn knowing(self, l: u32, x: u32, field_row: u32) -> Self {
        self.know(l, x, field_row);
        self
    }
    /// It knows numbered node `l`'s tape node `x` (a walk's step from the node in hand found it), and the `field`
    /// view's row it is the node of (`u32::MAX`: not known): as `knowing`, in place.
    #[inline]
    pub fn know(&self, l: u32, x: u32, field_row: u32) {
        self.last.set(Selected { l, x, field_row });
        self.walk.set(None);
    }
    /// The tape node of `item`'s next numbered node after the last selected (tape node `x`): its walk's next, the walk
    /// made from `x` where the last select was not of `item` in order.
    #[inline]
    fn next_after(&self, item: u32, x: u32) -> u32 {
        // SAFETY: as `tape_node`.
        let mut w = match self.walk.get() {
            Some(w) if w.item() == item => w,
            _ => unsafe { self.numbering().nodes_at(item, x + 1) },
        };
        // SAFETY: as `tape_node`.
        let next = unsafe { w.next() };
        self.walk.set(Some(w));
        next
    }
    /// Numbered node `l`'s tape node (`num_select`).
    #[inline]
    pub fn tape_node(&self, l: u32) -> u32 {
        let s = self.last.get();
        if s.l == l {
            return s.x;
        }
        let x = match crate::packed::get(self.items(&self.entry.node_x), l) {
            // The number after the last selected: its node is the next numbered one past it (rows read in order: an
            // index's keys, a copy), the walk's next; else from the sample.
            crate::packed::NONE if s.l != u32::MAX && l == s.l + 1 => self.next_after(0, s.x),
            crate::packed::NONE => {
                self.walk.set(None);
                // SAFETY: the entry's numbering (`numbering`).
                unsafe { self.numbering().select(0, l) }
            }
            // A sampled node: the walk, if any, stands at an earlier select, not at `x` (the next row would take its
            // next, a node before `l + 1`'s).
            x => {
                self.walk.set(None);
                x
            }
        };
        self.last.set(Selected { l, x, field_row: u32::MAX });
        x
    }
    /// The numbered nodes before tape node `x` (`num_rank`).
    #[inline]
    pub fn rank(&self, x: u32) -> u32 {
        // SAFETY: as `tape_node`.
        unsafe { self.numbering().rank(0, x) }
    }
    /// Whether tape node `x` is numbered (`num_is`).
    #[inline]
    pub fn is(&self, item: u32, x: u32) -> bool {
        // SAFETY: as `tape_node`.
        unsafe { self.numbering().is(item, x) }
    }
    /// Numbered node `l`'s id: the document's key, then its low bits, its tape node (`l` itself where ids are local
    /// ids).
    #[inline]
    pub fn node_id(&self, l: u32) -> i64 {
        self.node_id_by(l, || self.tape_node(l))
    }
    /// `node_id` of numbered node `l` whose tape node `x` the caller has (`NONE`: not), no select made where ids are
    /// tape nodes and `x` is known, and the last selected kept.
    #[inline]
    pub fn node_id_at(&self, l: u32, x: u32) -> i64 {
        self.node_id_by(l, || if x == NONE { self.tape_node(l) } else { x })
    }
    /// `node_id`, numbered node `l`'s tape node by `x` where ids are tape nodes; its cell where the batch's cells are
    /// based (`cell`).
    #[inline(always)]
    fn node_id_by(&self, l: u32, x: impl FnOnce() -> u32) -> i64 {
        let low = if self.entry.preorder == crate::views::IDS_TAPE { x() } else { l };
        self.cell(low).unwrap_or((i64::from(self.entry.key) << 32) | i64::from(low))
    }
    /// The id whose low 32 bits are `low` (`units::UnitSpans::id_low`'s): the cell itself where the batch's cells are
    /// based (a cell is 32 bits, decision 0724 §9), else its document's key above them.
    #[inline(always)]
    fn id_of_low_bits(&self, low: u32) -> i64 {
        if self.tape.view().cells != 0 { i64::from(low) } else { (i64::from(self.entry.key) << 32) | i64::from(low) }
    }
    /// The cell of tape position `x` where the batch's cells are based (`TapeView::cells`, decision 0724 §9): its
    /// document's base and `x`.
    #[inline]
    fn cell(&self, x: u32) -> Option<i64> {
        let cells = self.tape.view().cells;
        (cells != 0).then(|| i64::from(cells - 1) + i64::from(x))
    }
    /// Numbered node `l`'s parent's id: its tape parent's, or the root's where that is not numbered (a narrowed
    /// projection's anchor); -1 for the root.
    #[inline]
    pub fn parent_id(&self, l: u32, x: u32) -> i64 {
        if l == 0 {
            return -1;
        }
        let q = self.tape.parent(x);
        self.node_id(if self.is(0, q) { self.rank(q) } else { 0 })
    }

    /// Numbered node `l`'s tape node: `x` where the caller has it (`NONE`: not), else selected (`tape_node`).
    #[inline(always)]
    fn x_of(&self, l: u32, x: u32) -> u32 {
        if x == NONE { self.tape_node(l) } else { x }
    }

    /// `view_node(l, col)`: the document (a program's file), the id, the kind atom, the start, the end.
    #[inline]
    pub fn node(&self, l: u32, col: u32) -> i64 {
        self.node_at(l, NONE, col)
    }
    /// `node`, numbered node `l`'s tape node `x` given where the caller has it (`NONE`: not): no select.
    #[inline]
    pub fn node_at(&self, l: u32, x: u32, col: u32) -> i64 {
        match col {
            0 => i64::from(self.entry.file),
            1 => self.node_id(l),
            _ => {
                let x = self.x_of(l, x);
                match col {
                    2 => i64::from(self.kinds.get(self.tape.number(x) as usize).copied().unwrap_or(0)),
                    3 => i64::from(self.tape.start(x)),
                    _ => i64::from(self.tape.end(x)),
                }
            }
        }
    }
    /// `view_child(i, col)`, of numbered node `i + 1`: the parent's id, the child's id, its place.
    #[inline]
    pub fn child(&self, i: u32, col: u32) -> i64 {
        self.child_at(i, NONE, col)
    }
    /// `child`, the child's tape node `x` given where the caller has it (`NONE`: not).
    #[inline]
    pub fn child_at(&self, i: u32, x: u32, col: u32) -> i64 {
        let l = i + 1;
        match col {
            0 => self.parent_id(l, self.x_of(l, x)),
            1 => self.node_id(l),
            // An outermost anchor's, its rank among the anchors; any other's read in the tape's auxiliary index, as the
            // entry's shape numbers places (decision 0656 step 4).
            _ => {
                let x = self.x_of(l, x);
                let anchor = crate::views::ANCHOR_ITEM as u32;
                i64::from(if self.is(anchor, x) {
                    // SAFETY: as `tape_node`.
                    unsafe { self.numbering().rank(anchor, x) }
                } else if self.entry.place == crate::views::PLACE_PAST_COMMENTS {
                    self.tape.place_past_comments(x)
                } else {
                    self.tape.place(x)
                })
            }
        }
    }
    /// The numbered node of the `field` view's row `i`, and its tape node.
    #[inline]
    pub fn fielded(&self, i: u32) -> (u32, u32) {
        let s = self.last.get();
        if s.field_row == i {
            return (s.l, s.x);
        }
        // The row after the last: its node is the next fielded one past it (rows read in order); else from the sample.
        let x = if s.field_row != u32::MAX && i == s.field_row + 1 {
            self.next_after(2, s.x)
        } else {
            self.walk.set(None);
            // SAFETY: as `tape_node`.
            unsafe { self.numbering().select(2, i) }
        };
        let l = self.rank(x);
        self.last.set(Selected { l, x, field_row: i });
        (l, x)
    }
    /// `view_field(i, col)`: the parent's id, the field atom, the child's id.
    #[inline]
    pub fn field(&self, i: u32, col: u32) -> i64 {
        let (l, x) = self.fielded(i);
        self.field_at(l, x, col)
    }
    /// `field`'s row of numbered node `l`, its tape node `x` (`fielded`'s), where the caller has both.
    #[inline]
    pub fn field_at(&self, l: u32, x: u32, col: u32) -> i64 {
        match col {
            0 => self.parent_id(l, x),
            1 => i64::from(self.fields.get(self.tape.number(x) as usize).copied().unwrap_or(0)),
            _ => self.node_id(l),
        }
    }
    /// `view_core(l, col)`: the document, its tape node, its id.
    #[inline]
    pub fn core(&self, l: u32, col: u32) -> i64 {
        self.core_at(l, NONE, col)
    }
    /// `core`, `l`'s tape node `x` given where the caller has it (`NONE`: not).
    #[inline]
    pub fn core_at(&self, l: u32, x: u32, col: u32) -> i64 {
        match col {
            0 => i64::from(self.entry.key),
            1 => i64::from(self.x_of(l, x)),
            _ => self.node_id(l),
        }
    }
    /// `view_line(l, col)`: its id, the line its start is on (from 1, `lines_line`).
    #[inline]
    pub fn line(&self, l: u32, col: u32) -> i64 {
        self.line_at(l, NONE, col)
    }
    /// `line`, `l`'s tape node `x` given where the caller has it (`NONE`: not).
    #[inline]
    pub fn line_at(&self, l: u32, x: u32, col: u32) -> i64 {
        match col {
            0 => self.node_id(l),
            _ => {
                let x = self.x_of(l, x);
                i64::from(self.tape.held_line(x, false).map_or_else(|| lines_line(self.lines, self.tape.start(x)), |k| k.saturating_add(1)))
            }
        }
    }

    /// `tape(n, p, size, depth)`: its id, its parent's, the numbered nodes under it, its depth.
    #[inline]
    pub fn tape_row(&self, l: u32, col: u32) -> i64 {
        self.tape_row_at(l, NONE, col)
    }
    /// `tape_row`, `l`'s tape node `x` given where the caller has it (`NONE`: not).
    #[inline]
    pub fn tape_row_at(&self, l: u32, x: u32, col: u32) -> i64 {
        match col {
            0 => self.node_id(l),
            1 => self.parent_id(l, self.x_of(l, x)),
            2 => i64::from(self.size_at(l, x)),
            _ => i64::from(self.depth_at(l, x)),
        }
    }
    /// The numbered nodes under numbered node `l`: those of its tape subtree, by rank.
    #[inline]
    pub fn size(&self, l: u32) -> u32 {
        self.size_at(l, NONE)
    }
    /// `size`, `l`'s tape node `x` given where the caller has it (`NONE`: not).
    #[inline]
    pub fn size_at(&self, l: u32, x: u32) -> u32 {
        let x = self.x_of(l, x);
        self.rank(self.tape.end_of(x)).wrapping_sub(l).wrapping_sub(1)
    }
    /// Numbered node `l`'s depth, the root's 0: its numbered tape ancestors, by a climb.
    #[inline]
    pub fn depth(&self, l: u32) -> u32 {
        self.depth_at(l, NONE)
    }
    /// `depth`, `l`'s tape node `x` given where the caller has it (`NONE`: not).
    #[inline]
    pub fn depth_at(&self, l: u32, x: u32) -> u32 {
        let mut x = self.x_of(l, x);
        let mut d = 0;
        loop {
            let q = self.tape.parent(x);
            if q == NONE {
                return d;
            }
            d += u32::from(self.is(0, q));
            x = q;
        }
    }
    /// `ast_depth(n, k)`: its id, its depth.
    #[inline]
    pub fn depth_row(&self, l: u32, col: u32) -> i64 {
        self.depth_row_at(l, NONE, col)
    }
    /// `depth_row`, `l`'s tape node `x` given where the caller has it (`NONE`: not).
    #[inline]
    pub fn depth_row_at(&self, l: u32, x: u32, col: u32) -> i64 {
        if col == 0 { self.node_id(l) } else { i64::from(self.depth_at(l, x)) }
    }
    /// `node_order(n, k)`: its id, `document << 32 |` its order key (`num_order_of`).
    #[inline]
    pub fn order_row(&self, l: u32, col: u32) -> i64 {
        if col == 0 {
            return self.node_id(l);
        }
        // As the CLIF's (`view_order`): its number where ids are local ids, its tape node where they are tape positions
        // (the tape is in preorder).
        let order = if self.entry.preorder == crate::views::IDS_TAPE { self.tape_node(l) } else { l };
        (i64::from(self.entry.key) << 32) | i64::from(order)
    }
    /// The `op` view's row `i`: the document's `i`-th anonymous child of a numbered node (`Item::Op`), its tape node.
    #[inline]
    pub fn op_child(&self, i: u32) -> u32 {
        // SAFETY: as `tape_node`.
        unsafe { self.numbering().select(crate::ids::OP_ITEM, i) }
    }
    /// `view_op(i, col)`: row `i`'s numbered node's id (an anonymous child is no root), its name atom (by its tape
    /// code, `ViewDoc::names`).
    #[inline]
    pub fn op(&self, i: u32, col: u32) -> i64 {
        let x = self.op_child(i);
        match col {
            0 => self.parent_id(1, x),
            _ => i64::from(self.items(&self.entry.names).get(self.tape.number(x) as usize).copied().unwrap_or(0)),
        }
    }
    /// `view_doc(col)`, the document's one row: its key, its path's atom and its module's (`ViewDoc::doc_path`,
    /// `doc_module`).
    #[inline]
    pub fn doc(&self, col: u32) -> i64 {
        i64::from(match col {
            0 => self.entry.key,
            1 => self.entry.doc_path,
            _ => self.entry.doc_module,
        })
    }
    /// `view_visit(l, col)`: numbered node `l`'s id, its place in the visit order (`ViewDoc::visits`).
    #[inline]
    pub fn visit(&self, l: u32, col: u32) -> i64 {
        if col == 0 { self.node_id(l) } else { i64::from(self.items(&self.entry.visits)[l as usize]) }
    }
    /// `view_text(i, col)`: `text`'s row `i`'s id (`loc_id` of its local id, as `Projected::text_local` finds it),
    /// its text's atom (`ViewDoc::texts`).
    #[inline]
    pub fn text_row(&self, i: u32, col: u32) -> i64 {
        if col != 0 {
            return i64::from(self.items(&self.entry.texts)[i as usize]);
        }
        let e = self.entry;
        let l = if i < e.text_nodes {
            // SAFETY: as `tape_node`.
            let x = unsafe { self.numbering().select(crate::ids::TEXT_ITEM, i) };
            self.rank(x)
        } else {
            let k = i - e.text_nodes;
            if k < e.text_tokens { e.nodes + k } else { e.nodes + e.tokens + (k - e.text_tokens) + (1 - e.text_source) }
        };
        self.loc_id(l)
    }
    /// `view_unit(l, col)`: numbered node `l`'s id, its unit's id (`units::unit_of`, by the granule flags in
    /// `ViewDoc::unit_flags`), -1 for the root.
    #[inline]
    pub fn unit(&self, l: u32, col: u32) -> i64 {
        if col == 0 {
            return self.node_id(l);
        }
        crate::units::unit_of(self, l).map_or(-1, |u| self.node_id(u))
    }
    /// `unit`, rows read in order walked (`units::UnitWalk`, the reader's `walk`, of this document since its last
    /// `reset`): the walk holds each unit's id, so the read selects nothing but `l`, and the next row's node is the
    /// next after it.
    #[inline]
    pub fn unit_walked(&self, l: u32, col: u32, walk: &mut crate::units::UnitWalk) -> i64 {
        if col == 0 || l == 0 {
            return self.unit(l, col);
        }
        self.id_of_low_bits(walk.unit_of(self, l))
    }
    /// `view_unit_root(u)`: the root of unit `u`'s walk (`units::unit_root`), else `NO_ROW`.
    #[inline]
    pub fn unit_root(&self, u: u32) -> u32 {
        crate::units::unit_root(self, u).unwrap_or(NO_ROW)
    }
    /// `view_unit_wrapped(l)`: the definition numbered node `l`'s parent claims where it is a wrapper rooting a unit
    /// (`units::unit_wrapped`), else `NO_ROW`.
    #[inline]
    pub fn unit_wrapped(&self, l: u32) -> u32 {
        crate::units::unit_wrapped(self, l).unwrap_or(NO_ROW)
    }
    /// `view_unit_step(l)`: the next node of a unit's walk after `l`, its parent no wrapper rooting a unit
    /// (`units::unit_step`).
    #[inline]
    pub fn unit_step(&self, l: u32) -> u32 {
        crate::units::unit_step(self, l)
    }
    /// The numbered node of the `next_sibling` view's row `i` (a node after a numbered sibling), and its tape node.
    #[inline]
    pub fn after_sibling(&self, i: u32) -> (u32, u32) {
        // SAFETY: as `tape_node`.
        let x = unsafe { self.numbering().select(3, i) };
        (self.rank(x), x)
    }
    /// `next_sibling(a, b)`'s row `i`: `a`, the numbered sibling before `b`, by id (`-1` for none: a climb from the
    /// tape node before `b` to its parent's child, past siblings left out); `b`'s id.
    #[inline]
    pub fn sibling(&self, i: u32, col: u32) -> i64 {
        let (l, x) = self.after_sibling(i);
        self.sibling_at(l, x, col)
    }
    /// `sibling`'s row of numbered node `l`, its tape node `x` (`after_sibling`'s), where the caller has both.
    #[inline]
    pub fn sibling_at(&self, l: u32, x: u32, col: u32) -> i64 {
        if col != 0 {
            return self.node_id(l);
        }
        let q = self.tape.parent(x);
        if q == NONE || x == 0 {
            return -1;
        }
        let mut c = x - 1;
        loop {
            loop {
                let up = self.tape.parent(c);
                if up == NONE || up == q {
                    break;
                }
                c = up;
            }
            if self.is(0, c) {
                return self.node_id(self.rank(c));
            }
            if c == 0 {
                return -1;
            }
            c -= 1;
        }
    }

    /// `Loc` position `l`'s id: a node's or token's by its numbering, a span's in the top slots; `l` itself where
    /// ids are local ids.
    #[inline]
    pub fn loc_id(&self, l: u32) -> i64 {
        let e = self.entry;
        let low = if e.preorder != crate::views::IDS_TAPE {
            l
        } else if l < e.nodes {
            self.tape_node(l)
        } else {
            let i = l - e.nodes;
            if i < e.tokens {
                // SAFETY: as `tape_node`.
                unsafe { self.numbering().select(1, i) }
            } else {
                let j = i - e.tokens;
                let hi = (j >> INDEX_BITS).min(SPAN_SLOTS - 1);
                let slot = ((1u32 << SLOT_BITS) - 1) - hi;
                slot << INDEX_BITS | j & ((1 << INDEX_BITS) - 1)
            }
        };
        // A node's or a stored token's cell (its tape position), where the batch's cells are based; a span's its key's.
        if l < e.nodes.wrapping_add(e.tokens) && let Some(c) = self.cell(low) {
            return c;
        }
        (i64::from(e.key) << 32) | i64::from(low)
    }
    /// The document's lines (`lines_count`), read off its line index: the one definition of a line and a place
    /// (decision 0612); a guest's are its host's.
    #[inline(always)]
    fn loc_count(&self) -> u32 {
        crate::lines::count(self.lines).expect("a line index") + 1
    }
    /// Line `k`'s first byte (from 0, `lines_start`).
    #[inline(always)]
    fn loc_start(&self, k: u32) -> u32 {
        f16::line_start(self.lines, &TapeView::default(), k)
    }
    /// Where line `k`'s (from 0) text ends: its terminator's first byte, or the text's end on the last line
    /// (`LineTable::end`).
    #[inline]
    fn loc_end(&self, k: u32) -> u32 {
        if k + 1 >= self.loc_count() {
            return self.entry.source_len;
        }
        let last = self.loc_start(k + 1) - 1;
        last + 1 - crate::lines::length_ending_at(self.source, last as usize) as u32
    }
    /// `Loc` position `l`'s byte span: a node's or token's off the tape, the whole text, a line's text, or a node's
    /// end point.
    #[inline]
    pub fn loc_span(&self, l: u32) -> (u32, u32) {
        let e = self.entry;
        let of_tape = |x: u32| (self.tape.start(x), self.tape.end(x));
        if l < e.nodes {
            return of_tape(self.tape_node(l));
        }
        let i = l - e.nodes;
        if i < e.tokens {
            // SAFETY: as `tape_node`.
            return of_tape(unsafe { self.numbering().select(1, i) });
        }
        let j = i - e.tokens;
        // The end points follow the whole text and the lines where the text is the document's own.
        let ends_from = if e.own_text != 0 { self.loc_count() + 1 } else { 0 };
        if j >= ends_from {
            let end = self.tape.end(self.tape_node(j - ends_from));
            (end, end)
        } else if j == 0 {
            (0, e.source_len)
        } else {
            // Line `j`'s (from 1) text: its start, and its end before its terminator (on the line, as the CLIF reads'
            // start alone stands for both ends where only its line and column are read).
            (self.loc_start(j - 1), self.loc_end(j - 1))
        }
    }
    /// A guest's span where it stands in its host: copied, each end moved by `delta` and kept within `within`; at
    /// `within`; an embedder's, by its segments (`placed_segments`). A file's own, as it is. The CLIF read's
    /// (`placed`); a placement by its table is `placed_loc`'s.
    #[inline]
    pub fn placed(&self, (s, e): (u32, u32)) -> (u32, u32) {
        let d = self.entry;
        match d.placement {
            0 => (s, e),
            PLACED_AT => (d.within_lo, d.within_hi),
            PLACED_SEGMENTS => self.placed_segments((s, e)),
            PLACED_COPIED => {
                let (lo, hi) = (i64::from(d.within_lo), i64::from(d.within_hi));
                let clamp = |x: u32| (i64::from(x).wrapping_add(d.delta)).max(lo).min(hi) as u32;
                (clamp(s), clamp(e))
            }
            other => unreachable!("placement {other} places no span as read"),
        }
    }
    /// An embedder's program's span `s..e` where it stands in its host (`SegmentMap::file_ranges(s..e).primary()`),
    /// read off its segments where they lie (`ViewDoc::segments`): the CLIF read's (`placed_segments`), step for step.
    /// The segment holding `s` (or the last before it) and those starting before `e` give one piece each, a copied
    /// one's overlapped part, a written one's whole anchor, pieces of no bytes left out; the span is the run of pieces,
    /// overlapping or touching, that holds the first one, or, with none, the point `s` maps to.
    fn placed_segments(&self, (s, e): (u32, u32)) -> (u32, u32) {
        // SAFETY: the entry's segments (`SEGMENT_WORDS` u32s each), set where it was made, in its block.
        let segs = unsafe { self.entry.segments.as_slice::<[u32; 5]>() };
        if segs.is_empty() {
            return (s, e);
        }
        // `[start, end, from, to, copied]`: its program range, its host range, 1 where it is copied.
        let point = |g: &[u32; 5], at: u32| {
            if g[4] != 0 {
                let end = g[1].max(g[0]);
                g[2].saturating_add(at.max(g[0]).min(end) - g[0])
            } else {
                g[2]
            }
        };
        let first = segs.partition_point(|g| g[1] <= s).min(segs.len() - 1);
        let at = point(&segs[first], s);
        if s == e {
            return (at, at);
        }
        let last = segs.partition_point(|g| g[0] < e);
        let (mut cs, mut ce, mut have) = (0u32, 0u32, false);
        loop {
            let mut grew = false;
            for g in segs.iter().take(last).skip(first) {
                let (ps, pe) = if g[4] != 0 { (point(g, s), point(g, e)) } else { (g[2], g[3]) };
                if g[0] == g[1] || ps >= pe {
                    continue;
                }
                if !have {
                    (cs, ce, have) = (ps, pe, true);
                } else if ps <= ce && cs <= pe && (ps < cs || pe > ce) {
                    (cs, ce, grew) = (cs.min(ps), ce.max(pe), true);
                }
            }
            if !grew {
                break;
            }
        }
        if have { (cs, ce) } else { (at, at) }
    }
    /// `Loc` position `l`'s span where it stands in its host: by the entry's table where its placement is one
    /// (`PLACED_TABLE`: no word maps it, its spans placed once), else its span as read, placed (`placed`). The CLIF
    /// read's (`loc`).
    #[inline]
    fn placed_loc(&self, l: u32) -> (u32, u32) {
        if self.entry.placement == PLACED_TABLE {
            // SAFETY: the entry's table of u64s (`ViewDoc::placed`), one a position, set where it was made, in its block.
            let span = unsafe { self.entry.placed.as_slice::<u64>() }[l as usize];
            return ((span >> 32) as u32, span as u32);
        }
        self.placed(self.loc_span(l))
    }
    /// The 1-based line holding byte `at` (`LineTable::line` + 1: the `line` view's read, `lines_line`).
    #[inline]
    fn loc_line(&self, at: u32) -> u32 {
        lines_line(self.lines, at)
    }
    /// A `Loc` view's row `l`, its position (every one: a `place`'s reads, `place_*` and `rr_report_location`, take a
    /// token as well as a node, whose ids are distinct tape positions): the id, then its place (`view_loc_line`,
    /// `view_loc_end`, `view_loc_col`, `view_loc_docof`; `rr_report_location`'s four).
    #[inline]
    pub fn loc(&self, place: Place, l: u32, col: u32) -> i64 {
        self.position_loc(place, l, col)
    }
    /// Position `l`'s id, then its place: a node's `Loc` views' and a token's (decision 0724 §3), whose rows are
    /// positions alike.
    #[inline]
    fn position_loc(&self, place: Place, l: u32, col: u32) -> i64 {
        if col == 0 {
            return self.loc_id(l);
        }
        if place == Place::Docof {
            return i64::from(self.entry.file);
        }
        let (s, e) = self.placed_loc(l);
        // A node's line where its tape holds it, unless its span is placed elsewhere (an embedder's program's in its
        // host): the same as the newline index's line of its start or end.
        let held = |end: bool| (self.entry.placement == 0 && l < self.entry.nodes).then(|| self.tape.held_line(self.tape_node(l), end)).flatten().map(|k| k.saturating_add(1));
        if place == Place::Report {
            let at = if col <= 2 { s } else { e };
            let line = held(col > 2).unwrap_or_else(|| self.loc_line(at));
            return i64::from(if col % 2 == 1 { line } else { at.wrapping_sub(self.loc_start(line.saturating_sub(1))).wrapping_add(1) });
        }
        let line = held(false).unwrap_or_else(|| self.loc_line(s));
        i64::from(match place {
            Place::Line => line,
            // The line holding its end offset: a span ending with a terminator ends on the line after it.
            Place::EndLine => held(true).unwrap_or_else(|| self.loc_line(e)),
            _ => s.wrapping_sub(self.loc_start(line.saturating_sub(1))),
        })
    }

    /// The `child` row of the first numbered node from tape node `c` on, `c` and each sibling after it within
    /// `end`, or `NO_ROW`.
    fn numbered_from(&self, mut c: u32, end: u32) -> u32 {
        loop {
            if c == NO_ROW {
                return NO_ROW;
            }
            if self.is(0, c) {
                return self.rank(c).wrapping_sub(1);
            }
            c = self.tape.next_in(c, end);
        }
    }
    /// `view_child_first(l)`: the `child` row of numbered node `l`'s first child, or `NO_ROW`.
    #[inline]
    pub fn child_first(&self, l: u32) -> u32 {
        let x = self.tape_node(l);
        self.numbered_from(self.tape.first_child(x), self.tape.end_of(x))
    }
    /// `view_child_next(i)`: the `child` row of the next child of the parent of `child` row `i`, or `NO_ROW`.
    #[inline]
    pub fn child_next(&self, i: u32) -> u32 {
        let x = self.tape_node(i + 1);
        let p = self.tape.parent(x);
        if p == NO_ROW {
            return NO_ROW;
        }
        let end = self.tape.end_of(p);
        self.numbered_from(self.tape.next_in(x, end), end)
    }
    /// `view_up(l)`: numbered node `l`'s nearest numbered strict tape ancestor, or `NO_ROW`.
    #[inline]
    pub fn up(&self, l: u32) -> u32 {
        let mut p = self.tape.parent(self.tape_node(l));
        while p != NO_ROW {
            if self.is(0, p) {
                return self.rank(p);
            }
            p = self.tape.parent(p);
        }
        NO_ROW
    }
    /// `view_end(l)`: the number past numbered node `l`'s numbered descendants.
    #[inline]
    pub fn end(&self, l: u32) -> u32 {
        self.rank(self.tape.end_of(self.tape_node(l)))
    }
    /// The `item` positions before tape node `x` (`num_rank`): 0 the numbered nodes, 2 the fielded ones.
    #[inline]
    pub fn rank_of(&self, item: u32, x: u32) -> u32 {
        // SAFETY: as `tape_node`.
        unsafe { self.numbering().rank(item, x) }
    }
    /// The tape node of `item`'s position `i` (`num_select`): 2 a `field` row's.
    #[inline]
    pub fn select(&self, item: u32, i: u32) -> u32 {
        // SAFETY: as `tape_node`.
        unsafe { self.numbering().select(item, i) }
    }
    /// Tape node `x`'s kind atom (the `node` view's column 2), read off the tape: no row found, no select.
    #[inline]
    pub fn kind_of(&self, x: u32) -> u32 {
        self.kinds[self.tape.number(x) as usize]
    }
    /// `view_field_row(l)`: numbered node `l`'s `field` row (its rank among the fielded nodes), or `NO_ROW` where it is
    /// under no field.
    #[inline]
    pub fn field_row(&self, l: u32) -> u32 {
        let x = self.tape_node(l);
        if self.is(2, x) { self.rank_of(2, x) } else { NO_ROW }
    }
    /// The `field` row of the first fielded node from tape node `c` on, among its siblings before `end`, or `NO_ROW`.
    #[inline]
    pub fn fielded_from(&self, mut c: u32, end: u32) -> u32 {
        while c != NO_ROW {
            if self.is(2, c) {
                return self.rank_of(2, c);
            }
            c = self.tape.next_in(c, end);
        }
        NO_ROW
    }
    /// `view_field_first(l)`: the `field` row of numbered node `l`'s first fielded tape child, or `NO_ROW`.
    #[inline]
    pub fn field_first(&self, l: u32) -> u32 {
        let x = self.tape_node(l);
        self.fielded_from(self.tape.first_child(x), self.tape.end_of(x))
    }
    /// `view_loc_number(low)`: the `Loc` position (`loc_id`'s inverse: a node, then a token, then a span) whose id's
    /// low 32 bits are `low`, or `NO_ROW`; past the positions the caller checks.
    #[inline]
    pub fn loc_number(&self, low: u32) -> u32 {
        let e = self.entry;
        if e.preorder != crate::views::IDS_TAPE {
            return low;
        }
        let slot = low >> INDEX_BITS;
        if slot >= (1 << SLOT_BITS) - SPAN_SLOTS {
            let j = ((1 << SLOT_BITS) - 1 - slot) << INDEX_BITS | low & ((1 << INDEX_BITS) - 1);
            return e.nodes.wrapping_add(e.tokens).wrapping_add(j);
        }
        if self.is(0, low) {
            self.rank(low)
        } else if self.is(1, low) {
            e.nodes.wrapping_add(self.rank_of(1, low))
        } else {
            NO_ROW
        }
    }
    /// `view_number(low)`: the numbered node whose id's low 32 bits are `low`, or `NO_ROW`.
    #[inline]
    pub fn number(&self, low: u32) -> u32 {
        let l = if self.entry.preorder == crate::views::IDS_TAPE {
            if self.is(0, low) { self.rank(low) } else { NO_ROW }
        } else {
            low
        };
        if l < self.entry.nodes { l } else { NO_ROW }
    }
    /// `view_kind_flags(l)`: numbered node `l`'s kind flags, its tape code's byte in its language's table
    /// (`ViewDoc::unit_flags`); `KIND_UNHELD` where the entry holds none of its code.
    #[inline]
    pub fn kind_flags(&self, l: u32) -> u32 {
        // SAFETY: the entry's run of its language's flags by tape code, in its batch's block (`tape_rows::unit_flags`).
        let flags = unsafe { self.entry.unit_flags.as_slice::<u16>() };
        flags.get(self.tape.number(self.tape_node(l)) as usize).map_or(crate::views::KIND_UNHELD, |&f| u32::from(f))
    }
    /// `view_op_at(l, i)`: the name atom of numbered node `l`'s `i`-th tape child whose code is `KIND_OPERATOR`'s (its
    /// language's `operator` or `operators` field); `NO_ROW` past its last; `OP_UNHELD` where the entry holds no flags
    /// or names of a child's code.
    pub fn op_at(&self, l: u32, i: u32) -> u32 {
        use crate::views::{KIND_OPERATOR, NO_ROW, OP_UNHELD};
        // SAFETY: the entry's runs of its language's flags and names by tape code, in its batch's block.
        let (flags, names) = unsafe { (self.entry.unit_flags.as_slice::<u16>(), self.entry.names.as_slice::<u32>()) };
        let x = self.tape_node(l);
        let end = self.tape.end_of(x);
        let (mut c, mut k) = (self.tape.first_child(x), 0);
        while c < end {
            let code = self.tape.number(c) as usize;
            let (Some(&f), Some(&atom)) = (flags.get(code), names.get(code)) else { return OP_UNHELD };
            if f & KIND_OPERATOR != 0 {
                if k == i {
                    return atom;
                }
                k += 1;
            }
            c = self.tape.next_in(c, end);
        }
        NO_ROW
    }
    /// `view_value(l)`: the atom of numbered node `l`'s value as W reads it (`ViewDoc::values`), `NO_ROW` for a node
    /// with none; `VALUE_UNHELD` where the entry holds no values.
    #[inline]
    pub fn value(&self, l: u32) -> u32 {
        // SAFETY: the entry's run of its values' atoms by local id, in its projection's block (`tape_rows::values`).
        let values = unsafe { self.entry.values.as_slice::<u32>() };
        if values.is_empty() {
            return crate::views::VALUE_UNHELD;
        }
        values.get(l as usize).copied().unwrap_or(NO_ROW)
    }
    /// `view_text_span(l)`: numbered node `l`'s bytes' range in its document's own source, `start << 32 | end`.
    #[inline]
    pub fn text_span(&self, l: u32) -> u64 {
        let x = self.tape_node(l);
        u64::from(self.tape.start(x)) << 32 | u64::from(self.tape.end(x))
    }
    /// `view_line_span(low)`: the line whose span's id has low bits `low` (`LINE_SLOT << INDEX_BITS | l`: line `l`
    /// from 1, 0 the whole source) as its bytes in the document's own source, `start << 32 | stop`, `stop` one past
    /// its terminator's last byte, or the source's end on its last line and on line 0; `NO_SPAN` for another id, a
    /// guest's (its lines are its host's) or a line past its last.
    #[inline]
    pub fn line_span(&self, low: u32) -> u64 {
        let l = low & ((1 << INDEX_BITS) - 1);
        let count = self.loc_count();
        if low >> INDEX_BITS != crate::ids::LINE_SLOT || self.entry.own_text == 0 || l > count {
            return NO_SPAN;
        }
        let len = self.entry.source_len;
        if l == 0 {
            return u64::from(len);
        }
        let stop = if l >= count { len } else { self.loc_start(l) };
        u64::from(self.loc_start(l - 1)) << 32 | u64::from(stop)
    }
    /// `view_line_terminated(low)`: whether that line ends with a terminator (from 1, before the last).
    #[inline]
    pub fn line_terminated(&self, low: u32) -> bool {
        let l = low & ((1 << INDEX_BITS) - 1);
        low >> INDEX_BITS == crate::ids::LINE_SLOT && l != 0 && l < self.loc_count()
    }
    /// The text of the line whose span's id has low bits `low` (`line_span`), read where the source lies, its
    /// terminator's length off the source's bytes where it has one (`lines_terminator_length`), as
    /// `LineTable::text_of` gives it.
    pub fn line_text(&self, low: u32) -> Option<&'a str> {
        let span = self.line_span(low);
        if span == NO_SPAN {
            return None;
        }
        let (start, mut stop) = ((span >> 32) as usize, span as u32 as usize);
        if self.line_terminated(low) && stop > start {
            stop = stop.saturating_sub(crate::lines::length_ending_at(self.source, stop - 1));
        }
        std::str::from_utf8(self.source.get(start..stop)?).ok()
    }
    /// Numbered node `l`'s text, read where its source lies (`text_span`): none where the range is not the source's
    /// text (a tape and a source that disagree).
    pub fn text(&self, l: u32) -> Option<&'a str> {
        let span = self.text_span(l);
        std::str::from_utf8(self.source.get((span >> 32) as usize..span as u32 as usize)?).ok()
    }
}

/// A document's numbered tree as `def_unit` reads it (`units`): its tape's parents and children, and its codes' granule
/// flags in its entry (`ViewDoc::unit_flags`).
impl crate::units::UnitTree for Doc<'_> {
    #[inline]
    fn parent(&self, l: u32) -> u32 {
        if l == 0 {
            return NONE;
        }
        let q = self.tape.parent(self.tape_node(l));
        if q == NONE || !self.is(0, q) {
            return 0;
        }
        let p = self.rank(q);
        // The climb reads the parent next: its tape node is in hand.
        self.know(p, q, u32::MAX);
        p
    }
    #[inline]
    fn flags(&self, l: u32) -> u8 {
        // SAFETY: the entry's run of its language's flags by tape code, in its batch's block (`tape_rows::unit_flags`).
        let flags = unsafe { self.entry.unit_flags.as_slice::<u16>() };
        flags[self.tape.number(self.tape_node(l)) as usize] as u8
    }
    #[inline]
    fn first_child(&self, l: u32, mut f: impl FnMut(u32) -> bool) -> u32 {
        let x = self.tape_node(l);
        let end = self.tape.end_of(x);
        let mut c = self.tape.first_child(x);
        while c != NONE {
            if self.is(0, c) {
                let k = self.rank(c);
                // `f` reads the child: its tape node is in hand.
                self.know(k, c, u32::MAX);
                if f(k) {
                    return k;
                }
            }
            c = self.tape.next_in(c, end);
        }
        NONE
    }
}

impl crate::units::UnitSubtrees for Doc<'_> {
    #[inline]
    fn size(&self, l: u32) -> u32 {
        self.end(l) - l - 1
    }
    #[inline]
    fn each_child(&self, l: u32, mut f: impl FnMut(u32)) {
        let x = self.tape_node(l);
        let end = self.tape.end_of(x);
        let mut c = self.tape.first_child(x);
        while c != NONE {
            if self.is(0, c) {
                let k = self.rank(c);
                // `f` reads the child: its tape node is in hand.
                self.know(k, c, u32::MAX);
                f(k);
            }
            c = self.tape.next_in(c, end);
        }
    }
}

impl crate::units::UnitSpans for Doc<'_> {
    #[inline]
    fn span(&self, l: u32) -> (u32, u32) {
        let x = self.tape_node(l);
        (x, self.tape.end_of(x))
    }
    #[inline]
    fn parented(&self) -> bool {
        self.entry.parented == 1
    }
    #[inline]
    fn id_low(&self, u: u32, x: u32) -> u32 {
        self.node_id_at(u, x) as u32
    }
}

/// The 1-based line holding byte `at` (`lines_line`: `LineTable::line` + 1), by a line index (`newlines`, decision
/// 0612) at the start of `index`.
#[inline]
pub fn lines_line(index: &[u8], at: u32) -> u32 {
    crate::lines::line(index, at) + 1
}
