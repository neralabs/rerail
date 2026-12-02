//! The join operators over views (the join phase's build, §5, J2): a single-file wave's frames, and the five
//! operators that move them from one step position to the next.
//!
//! A frame is a scratch block of tuples, each a chain's derivation so far in one document: its chain, its document
//! (its place in the docs block), its sign, a tag (the operator that owns it at this position, and its count or
//! place), then one row id a column the chain has added (a view's row id is its node). Values are never copied into
//! it: a column's value is read through its row id where the tape lies. Every frame of a wave has one stride: the
//! tag's words and the widest chain's columns.
//!
//! `seed` writes frame 0: a tuple for each single-file chain and each document, no column added. Then, a position at a
//! time, each operator launches once over the frame: `source` and `join` (a view probed by its bound columns: a
//! bound node read where it lies, a bound parent's children walked, else every node; each match a tuple, the node a
//! column when the step adds one), `semi` (the same probe, a tuple kept when a match exists, or when none does for a
//! `not`), `filter` (a comparison of two terms), each appending its tuples to the next frame (`open`: the first to
//! write it); and `head`, which writes the row of each tuple whose chain ends at the position into its K-form
//! relation's δ runs (+1), each row once (a set of the run's rows: the first tuple to derive a row writes it).
//!
//! Each frame operator has three phases: `count` (a lane a tuple: its outputs, its tag), `scan` (one item: each owned
//! tuple's place, the next frame grown to them) and `write` (a lane a tuple). `head` has five: `count` (its
//! candidates), `size` (the set's table), `claim` (each row into the set), `scan` (each relation's places claimed in
//! its runs) and `write`.

use crate::chains::{self as ch, CHAIN_WORDS, COL_WORDS, FCOL_NONE, KFORM, NONE32, SRC_DOC, STEP_WORDS, VIEW_DOC, VIEW_NODE_COL};
use crate::tape::Reads;
use crate::{Ctx, Tile, TwinPhase};
use rerail_blocks::gens::{BODY_AT, Table, set_word, word};
use rerail_blocks::layer::{runs_claim_in, runs_set_in};

crate::params! {
    /// The step position the launch runs, and whether it opens the frame it writes (its first writer).
    pub struct WaveP {
        pub p: u32,
        pub open: u32,
    }
}

/// A frame's words: its tuples, its stride (u32s a tuple), then its tuples.
pub const FR_N_AT: usize = BODY_AT;
pub const FR_STRIDE_AT: usize = BODY_AT + 4;
pub const FR_TUPLES_AT: usize = BODY_AT + 64;
/// A tuple's words: its chain, its document, its sign, its tag, then its columns.
pub const T_CHAIN: usize = 0;
pub const T_DOC: usize = 1;
pub const T_SIGN: usize = 2;
pub const T_TAG: usize = 3;
pub const T_COLS: usize = 4;
/// A tag: the operator that owns the tuple, four bits up top; its count, then its place, below.
pub const TAG_SHIFT: u32 = 28;
pub const TAG_MASK: u32 = (1 << TAG_SHIFT) - 1;
/// A head tuple whose relation's runs had no room: no place.
pub const UNPLACED: u32 = TAG_MASK;
/// The widest tuple: the tag's words and a column a step.
pub const MAX_STRIDE: usize = T_COLS + ch::MAX_STEPS;

/// A tuple, read: its words.
pub type Tuple = [u32; MAX_STRIDE];
/// A head's row, read: its columns (its arity the head step's).
pub type Row = [i64; ch::MAX_ARITY];

/// A frame's bytes for `n` tuples of `stride` words.
pub const fn frame_bytes(stride: usize, n: usize) -> usize {
    FR_TUPLES_AT + 4 * stride * n
}

/// The head's set: its table's entries (a power of two), then the table (a tuple's place plus one, 0 empty).
pub const SET_CAP_AT: usize = BODY_AT;
pub const SET_TABLE_AT: usize = BODY_AT + 64;

/// The slots of `seed`.
pub const S_CHAIN: usize = 0;
pub const S_DOCS: usize = 1;
pub const S_OUT: usize = 2;
/// The slots of a frame operator (the language's table: the device's tape reads).
pub const F_CHAIN: usize = 0;
pub const F_IN: usize = 1;
pub const F_DOCS: usize = 2;
pub const F_LANG: usize = 3;
pub const F_OUT: usize = 4;
/// The slots of `head`: the K-form relations' runs from `H_RUNS`, in `kform::RELATIONS`' order.
pub const H_CHAIN: usize = 0;
pub const H_IN: usize = 1;
pub const H_DOCS: usize = 2;
pub const H_LANG: usize = 3;
pub const H_SET: usize = 4;
pub const H_RUNS: usize = 5;

/// The kernels, by the operator code their tags carry: `semi` owns `not` too.
pub const K_SOURCE: u32 = ch::OP_SOURCE;
pub const K_JOIN: u32 = ch::OP_JOIN;
pub const K_SEMI: u32 = ch::OP_SEMI;
pub const K_FILTER: u32 = ch::OP_FILTER;
pub const K_HEAD: u32 = ch::OP_HEAD;

/// The kernel that runs a step of operator `op`.
pub const fn kernel_of(op: u32) -> u32 {
    if op == ch::OP_ANTI { K_SEMI } else { op }
}

/// A document of the launch, read where it lies: its module (the views' first column), its tape's reads and its
/// symbols block.
pub struct Doc<'t> {
    pub module: i64,
    pub t: Reads<'t>,
    pub syms: &'t [u8],
}

/// Document `k` of the docs block `docs`, its blocks reached through the descriptor table.
pub fn doc_at<'t>(table: &Table<'t>, docs: &[u8], k: usize) -> Doc<'t> {
    use crate::k0::{DOC_WORDS, DOCS_AT};
    let w = |i: usize| word::<u64>(docs, DOCS_AT + 8 * (DOC_WORDS * k + i));
    let source = table.block(w(1) as u32).expect("a source's block, reached by reference");
    let tape = table.block(w(2) as u32).expect("a tape's block, reached by reference");
    let src = core::str::from_utf8(&source[w(4) as usize..(w(4) + w(5)) as usize]).expect("a source the file layer checked is UTF-8");
    let t = Reads::in_place(&tape[w(6) as usize..(w(6) + w(7)) as usize], src).expect("a tape the parser wrote");
    let syms = table.block(w(3) as u32).expect("a symbols block, reached by reference");
    Doc { module: w(0) as i64, t, syms }
}

/// The documents of a docs block.
pub fn docs_len(docs: &[u8]) -> usize {
    word::<u64>(docs, crate::k0::DOCS_N_AT) as usize
}

impl Doc<'_> {
    /// Whether node `n` is a row of view `v` (`tape::TapeView`'s rows).
    pub fn live(&self, v: u32, n: usize) -> bool {
        let r = &self.t;
        match v {
            0 | 1 => true,
            2 => r.node(n).1 != 0 && r.parent(n).is_some(),
            3 => r.counted(n) && r.parent(n).is_some(),
            4 => crate::intern::text(self.syms, n) != 0,
            5 => r.has_value(n),
            _ => n == 0,
        }
    }

    /// Column `c` of node `n`'s row of view `v`, its kinds' and fields' symbols the chain block's (`tape::TapeView`'s
    /// cells).
    pub fn cell(&self, chb: &[u8], v: u32, n: usize, c: usize) -> i64 {
        let r = &self.t;
        let lsym = |k: usize| i64::from(word::<u32>(chb, ch::CH_LSYMS_AT + 4 * k));
        match (v, c) {
            (_, 0) => self.module,
            (6, 1) => i64::from(crate::intern::doc_syms(self.syms).0),
            (6, 2) => i64::from(crate::intern::doc_syms(self.syms).1),
            (0 | 1, 2) => lsym(r.node(n).0 as usize),
            (0, 3) => i64::from(r.start(n)),
            (0, 4) => i64::from(r.end(n)),
            (2 | 3, 1) => r.parent(n).map_or(-1, |x| x as i64),
            (2, 2) => lsym(ch::KINDS + r.node(n).1 as usize),
            (3, 3) => r.parent(n).map_or(-1, |x| r.index(x, n)),
            (4, 2) => i64::from(crate::intern::text(self.syms, n)),
            (5, 2) => r.number(n).unwrap_or_else(|| i64::from(crate::intern::value(self.syms, n))),
            _ => n as i64,
        }
    }
}

/// A chain's step at byte `s` of the chain block.
#[derive(Clone, Copy)]
pub struct Step {
    pub s: usize,
    pub op: u32,
    pub arity: usize,
    pub wh: u32,
    pub adds: u32,
}

impl Step {
    fn at(chb: &[u8], s: usize) -> Step {
        let w = |i: usize| word::<u32>(chb, s + 4 * i);
        Step { s, op: w(0), arity: w(2) as usize, wh: w(3), adds: w(6) }
    }

    /// Column `i`'s entry: its tag, location and value.
    pub fn col(&self, chb: &[u8], i: usize) -> (u32, u32, i64) {
        let e = self.s + 4 * (STEP_WORDS + COL_WORDS * i);
        let v = i64::from(word::<u32>(chb, e + 8)) | i64::from(word::<u32>(chb, e + 12)) << 32;
        (word::<u32>(chb, e), word::<u32>(chb, e + 4), v)
    }

    /// The view it reads.
    pub fn view(&self) -> u32 {
        self.wh & 0xFF
    }

    pub fn neg(&self) -> bool {
        self.wh >> 16 & 1 != 0
    }
}

/// Chain `x`'s step at position `p` (its head at its steps' count), or `None` past its head.
pub fn step_of(chb: &[u8], x: u32, p: u32) -> Option<Step> {
    let o = ch::chain_at(chb, x as usize);
    let steps = word::<u32>(chb, o + 24);
    if p > steps {
        return None;
    }
    let mut s = o + 4 * CHAIN_WORDS;
    for _ in 0..p {
        s += 4 * (STEP_WORDS + COL_WORDS * word::<u32>(chb, s + 8) as usize);
    }
    Some(Step::at(chb, s))
}

/// The value at location `l` for a tuple of columns `cols` in document `d`: a view's cell at the node its frame column
/// holds (`doc`'s, the document's row), or the document.
pub fn value_at(chb: &[u8], d: &Doc<'_>, cols: &[u32], l: u32) -> i64 {
    let (f, src, c) = (ch::loc_fcol(l), ch::loc_src(l), ch::loc_col(l));
    if src == SRC_DOC {
        return d.module;
    }
    assert!(src < ch::VIEWS as u32, "a location in a view (traces come with the cross-file wave)");
    let n = if src == VIEW_DOC || f == FCOL_NONE { 0 } else { cols[f as usize] as usize };
    d.cell(chb, src, n, c as usize)
}

/// The known value of a step's column `i` (one it reads, a constant), if any.
fn known(chb: &[u8], d: &Doc<'_>, cols: &[u32], st: &Step, i: usize) -> Option<i64> {
    match st.col(chb, i) {
        (ch::TAG_READ, l, _) => Some(value_at(chb, d, cols, l)),
        (ch::TAG_SYM | ch::TAG_NUM, _, v) => Some(v),
        _ => None,
    }
}

/// Each node of the view step `st`'s view whose row agrees with its known columns and its columns tested against its
/// own row, in node order, until `f` says stop: the view probed as `tape::TapeView` probes (a bound node read where
/// it lies, a bound parent's children walked, else every node).
pub fn each_match(chb: &[u8], d: &Doc<'_>, cols: &[u32], st: &Step, f: &mut dyn FnMut(usize) -> bool) {
    let v = st.view();
    if known(chb, d, cols, st, 0).is_some_and(|x| x != d.module) {
        return;
    }
    let len = d.t.len();
    let fits = |n: usize| {
        d.live(v, n)
            && (0..st.arity).all(|i| match st.col(chb, i) {
                (ch::TAG_SAME, l, _) => d.cell(chb, v, n, i) == d.cell(chb, v, n, ch::loc_col(l) as usize),
                _ => known(chb, d, cols, st, i).is_none_or(|k| d.cell(chb, v, n, i) == k),
            })
    };
    let node = if v == VIEW_DOC { None } else { known(chb, d, cols, st, VIEW_NODE_COL[v as usize] as usize) };
    if v == VIEW_DOC {
        if fits(0) {
            f(0);
        }
    } else if let Some(n) = node {
        if let Ok(n) = usize::try_from(n)
            && n < len
            && fits(n)
        {
            f(n);
        }
    } else if let (Some(p), 2 | 3) = (known(chb, d, cols, st, 1), v) {
        if let Ok(p) = usize::try_from(p)
            && p < len
        {
            for n in d.t.children(p) {
                if fits(n) && !f(n) {
                    return;
                }
            }
        }
    } else {
        for n in 0..len {
            if fits(n) && !f(n) {
                return;
            }
        }
    }
}

/// Whether a filter step holds for a tuple: its two terms compared by its code.
pub fn holds(chb: &[u8], d: &Doc<'_>, cols: &[u32], st: &Step) -> bool {
    let (a, b) = (known(chb, d, cols, st, 0).expect("a filter's terms bound"), known(chb, d, cols, st, 1).expect("a filter's terms bound"));
    match st.wh & 0xFF {
        0 => a == b,
        1 => a != b,
        2 => a < b,
        3 => a <= b,
        4 => a > b,
        _ => a >= b,
    }
}

/// The head's row for a tuple: each column a constant or a value read through its location.
pub fn head_row(chb: &[u8], d: &Doc<'_>, cols: &[u32], st: &Step) -> Row {
    let mut r = [0i64; ch::MAX_ARITY];
    for (i, x) in r.iter_mut().enumerate().take(st.arity) {
        *x = known(chb, d, cols, st, i).expect("a head's columns bound");
    }
    r
}

/// A head row's place in the set's table: its relation and its columns mixed.
pub fn row_hash(port: u32, row: &[i64]) -> u32 {
    let mut h = 0x9E37_79B9u32 ^ port;
    for &v in row {
        h = (h ^ v as u32).wrapping_mul(0x85EB_CA77);
        h = (h ^ (v >> 32) as u32).wrapping_mul(0xC2B2_AE3D);
    }
    h ^ h >> 15
}

/// A frame's tuples, and its stride.
pub fn frame_len(fr: &[u8]) -> usize {
    word::<u32>(fr, FR_N_AT) as usize
}
pub fn frame_stride(fr: &[u8]) -> usize {
    word::<u32>(fr, FR_STRIDE_AT) as usize
}

/// Tuple `i`'s words (its stride's; the rest 0).
pub fn tuple(fr: &[u8], i: usize) -> Tuple {
    let st = frame_stride(fr);
    let mut t = [0u32; MAX_STRIDE];
    for (w, x) in t.iter_mut().enumerate().take(st) {
        *x = word::<u32>(fr, FR_TUPLES_AT + 4 * (st * i + w));
    }
    t
}

/// Tuple `i`'s tag.
pub fn tag(fr: &[u8], i: usize) -> u32 {
    word::<u32>(fr, FR_TUPLES_AT + 4 * (frame_stride(fr) * i + T_TAG))
}

fn set_tuple_word(fr: &mut [u8], i: usize, w: usize, v: u32) {
    let st = frame_stride(fr);
    set_word::<u32>(fr, FR_TUPLES_AT + 4 * (st * i + w), v);
}

/// The stride the chain block's frames take.
pub fn stride_of(chb: &[u8]) -> usize {
    T_COLS + word::<u32>(chb, ch::CH_WIDEST_AT) as usize
}

fn wave_p(c: &Ctx<'_, '_, '_>) -> WaveP {
    <WaveP as crate::Params>::read(c.params)
}

// ---- seed ---------------------------------------------------------------------------------------------------------

fn seed_items(c: &Ctx<'_, '_, '_>) -> u32 {
    let (chb, docs) = (c.read(S_CHAIN), c.read(S_DOCS));
    word::<u32>(chb, ch::CH_SINGLE_AT) * docs_len(docs) as u32
}

/// `open`: one item. Frame 0's header (its tuples, a (document, single-file chain) each, and its stride), the frame
/// grown to them.
fn seed_open(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let n = seed_items(c) as usize;
    let stride = stride_of(c.read(S_CHAIN));
    if !c.reach(S_OUT, frame_bytes(stride, n)) {
        return;
    }
    let ([], [out]) = c.views([], [S_OUT]);
    set_word::<u32>(out, FR_N_AT, n as u32);
    set_word::<u32>(out, FR_STRIDE_AT, stride as u32);
}

/// `seed`: a lane a (document, single-file chain): its tuple, at its own place, no column added.
fn seed(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let ([chb], [out]) = c.views([S_CHAIN], [S_OUT]);
    let stride = frame_stride(out);
    let (single, slist) = (word::<u32>(chb, ch::CH_SINGLE_AT) as usize, word::<u32>(chb, ch::CH_SLIST_AT) as usize);
    for i in tile.items() {
        let (k, x) = (i / single, word::<u32>(chb, slist + 4 * (i % single)));
        let at = FR_TUPLES_AT + 4 * stride * i;
        for w in 0..stride {
            set_word::<u32>(out, at + 4 * w, 0);
        }
        set_word::<u32>(out, at + 4 * T_CHAIN, x);
        set_word::<u32>(out, at + 4 * T_DOC, k as u32);
        set_word::<u32>(out, at + 4 * T_SIGN, 1);
    }
}

pub const SEED_PHASES: &[TwinPhase] = &[
    TwinPhase { name: "open", items: |_| 1, run: seed_open, again: None },
    TwinPhase { name: "seed", items: seed_items, run: seed, again: None },
];

// ---- the frame operators -------------------------------------------------------------------------------------------

fn frame_items(c: &Ctx<'_, '_, '_>) -> u32 {
    frame_len(c.read(F_IN)) as u32
}

/// Tuple `t`'s outputs at position `p` under kernel `k`, in order, each its columns (none when `t` is no tuple of
/// `k`'s at `p`); `f` until it says stop.
fn outputs(chb: &[u8], table: &Table<'_>, docs: &[u8], t: &[u32], p: u32, k: u32, f: &mut dyn FnMut(&[u32]) -> bool) {
    let Some(st) = step_of(chb, t[T_CHAIN], p) else { return };
    if kernel_of(st.op) != k || st.op == ch::OP_HEAD {
        return;
    }
    let d = doc_at(table, docs, t[T_DOC] as usize);
    let cols = &t[T_COLS..T_COLS + word::<u32>(chb, ch::CH_WIDEST_AT) as usize];
    match k {
        K_SOURCE | K_JOIN => {
            let mut out = [0u32; MAX_STRIDE - T_COLS];
            out[..cols.len()].copy_from_slice(cols);
            each_match(chb, &d, cols, &st, &mut |n| {
                if st.adds != NONE32 {
                    out[st.adds as usize] = n as u32;
                }
                f(&out[..cols.len()])
            });
        }
        K_SEMI => {
            let mut found = false;
            each_match(chb, &d, cols, &st, &mut |_| {
                found = true;
                false
            });
            if found != st.neg() {
                f(cols);
            }
        }
        _ => {
            if holds(chb, &d, cols, &st) {
                f(cols);
            }
        }
    }
}

/// `count`: a lane a tuple of the frame: the tuple's outputs under kernel `k`, its tag.
fn op_count<const K: u32>(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let p = wave_p(c).p;
    let table = c.table;
    let ([chb, docs], [fin]) = c.views([F_CHAIN, F_DOCS], [F_IN]);
    for i in tile.items() {
        let t = tuple(fin, i);
        let (mut n, mut ours) = (0u32, false);
        if step_of(chb, t[T_CHAIN], p).is_some_and(|st| kernel_of(st.op) == K && st.op != ch::OP_HEAD) {
            ours = true;
            outputs(chb, table, docs, &t, p, K, &mut |_| {
                n += 1;
                true
            });
        }
        if ours {
            set_tuple_word(fin, i, T_TAG, K << TAG_SHIFT | n);
        }
    }
}

/// `scan`: one item. Each tuple kernel `k` owns, its place in the next frame from its count (the frame's tuples so
/// far, or none when the launch opens it); the frame grown to them.
fn op_scan<const K: u32>(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let w = wave_p(c);
    let stride = stride_of(c.read(F_CHAIN));
    let (n, total) = {
        let fin = c.read(F_IN);
        let n = frame_len(fin);
        let total: usize = (0..n).map(|i| tag(fin, i)).filter(|t| t >> TAG_SHIFT == K).map(|t| (t & TAG_MASK) as usize).sum();
        (n, total)
    };
    let base = if w.open != 0 { 0 } else { frame_len(c.read(F_OUT)) };
    if !c.reach(F_OUT, frame_bytes(stride, base + total)) {
        return;
    }
    let ([], [fin, out]) = c.views([], [F_IN, F_OUT]);
    let mut place = base as u32;
    for i in 0..n {
        let t = tag(fin, i);
        if t >> TAG_SHIFT == K {
            set_tuple_word(fin, i, T_TAG, K << TAG_SHIFT | place);
            place += t & TAG_MASK;
        }
    }
    set_word::<u32>(out, FR_N_AT, place);
    set_word::<u32>(out, FR_STRIDE_AT, stride as u32);
}

/// `write`: a lane a tuple kernel `k` owns: its outputs, at its place.
fn op_write<const K: u32>(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let p = wave_p(c).p;
    let table = c.table;
    let ([chb, docs, fin], [out]) = c.views([F_CHAIN, F_DOCS, F_IN], [F_OUT]);
    let stride = frame_stride(out);
    for i in tile.items() {
        let t = tuple(fin, i);
        if t[T_TAG] >> TAG_SHIFT != K {
            continue;
        }
        let mut at = (t[T_TAG] & TAG_MASK) as usize;
        outputs(chb, table, docs, &t, p, K, &mut |cols| {
            let o = FR_TUPLES_AT + 4 * stride * at;
            for (w, v) in [t[T_CHAIN], t[T_DOC], t[T_SIGN], 0].into_iter().chain(cols.iter().copied()).enumerate() {
                set_word::<u32>(out, o + 4 * w, v);
            }
            at += 1;
            true
        });
    }
}

macro_rules! frame_phases {
    ($name:ident, $k:expr) => {
        pub const $name: &[TwinPhase] = &[
            TwinPhase { name: "count", items: frame_items, run: op_count::<{ $k }>, again: None },
            TwinPhase { name: "scan", items: |_| 1, run: op_scan::<{ $k }>, again: None },
            TwinPhase { name: "write", items: frame_items, run: op_write::<{ $k }>, again: None },
        ];
    };
}
frame_phases!(SOURCE_PHASES, K_SOURCE);
frame_phases!(JOIN_PHASES, K_JOIN);
frame_phases!(SEMI_PHASES, K_SEMI);
frame_phases!(FILTER_PHASES, K_FILTER);

// ---- head ---------------------------------------------------------------------------------------------------------

fn head_items(c: &Ctx<'_, '_, '_>) -> u32 {
    frame_len(c.read(H_IN)) as u32
}

/// Whether tuple `t` ends its chain at position `p`: its chain's head, and its K-form relation.
fn head_of(chb: &[u8], t: &[u32], p: u32) -> Option<(Step, u32)> {
    let st = step_of(chb, t[T_CHAIN], p).filter(|s| s.op == ch::OP_HEAD)?;
    let port = word::<u32>(chb, ch::chain_at(chb, t[T_CHAIN] as usize) + 44);
    (port != NONE32).then_some((st, port))
}

/// `count`: a lane a tuple: one that ends its chain here a candidate.
fn head_count(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let p = wave_p(c).p;
    let ([chb], [fin]) = c.views([H_CHAIN], [H_IN]);
    for i in tile.items() {
        if head_of(chb, &tuple(fin, i), p).is_some() {
            set_tuple_word(fin, i, T_TAG, K_HEAD << TAG_SHIFT | 1);
        }
    }
}

/// `size`: one item. The set's table, twice the candidates (a power of two, 16 the least), emptied.
fn head_size(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let cand = {
        let fin = c.read(H_IN);
        (0..frame_len(fin)).filter(|&i| tag(fin, i) >> TAG_SHIFT == K_HEAD).count()
    };
    let cap = (2 * cand).max(16).next_power_of_two();
    if !c.reach(H_SET, SET_TABLE_AT + 4 * cap) {
        return;
    }
    let ([], [set]) = c.views([], [H_SET]);
    set_word::<u32>(set, SET_CAP_AT, cap as u32);
    for e in 0..cap {
        set_word::<u32>(set, SET_TABLE_AT + 4 * e, 0);
    }
}

/// `claim`: a lane a candidate: its row into the set's table (open addressing, a slot a candidate's place plus one),
/// unless another candidate holds it (its relation and its row), when it writes nothing (its count 0). Whichever
/// claims a row first writes it (the device claims by compare-and-swap): the rows written are the same.
fn head_claim(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let p = wave_p(c).p;
    let table = c.table;
    let ([chb, docs], [fin, set]) = c.views([H_CHAIN, H_DOCS], [H_IN, H_SET]);
    let mask = word::<u32>(set, SET_CAP_AT) - 1;
    let widest = word::<u32>(chb, ch::CH_WIDEST_AT) as usize;
    let row_of = |fin: &[u8], i: usize| {
        let t = tuple(fin, i);
        let (st, port) = head_of(chb, &t, p).expect("a candidate ends its chain here");
        let d = doc_at(table, docs, t[T_DOC] as usize);
        (port, head_row(chb, &d, &t[T_COLS..T_COLS + widest], &st), st.arity)
    };
    for i in tile.items() {
        if tag(fin, i) >> TAG_SHIFT != K_HEAD {
            continue;
        }
        let (port, row, arity) = row_of(fin, i);
        let mut e = row_hash(port, &row[..arity]) & mask;
        loop {
            let at = SET_TABLE_AT + 4 * e as usize;
            let k = word::<u32>(set, at);
            if k == 0 {
                set_word::<u32>(set, at, i as u32 + 1);
                break;
            }
            let (op, orow, oarity) = row_of(fin, k as usize - 1);
            if op == port && oarity == arity && orow[..arity] == row[..arity] {
                set_tuple_word(fin, i, T_TAG, K_HEAD << TAG_SHIFT);
                break;
            }
            e = (e + 1) & mask;
        }
    }
}

/// `scan`: one item. Each relation's rows claimed in its runs at once, each writer's place in the frame's order
/// (`UNPLACED`: its runs had no room; the claim counts what was needed, and the driver runs the step again).
fn head_scan(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let p = wave_p(c).p;
    let writer = |chb: &[u8], fin: &[u8], i: usize| (tag(fin, i) == K_HEAD << TAG_SHIFT | 1).then(|| head_of(chb, &tuple(fin, i), p).expect("a writer ends its chain here").1);
    let mut n = [0u32; KFORM];
    {
        let (chb, fin) = (c.read(H_CHAIN), c.read(H_IN));
        for i in 0..frame_len(fin) {
            if let Some(port) = writer(chb, fin, i) {
                n[port as usize] += 1;
            }
        }
    }
    let mut base = [UNPLACED; KFORM];
    for k in 0..KFORM {
        if n[k] > 0 {
            let ([], [runs]) = c.views([], [H_RUNS + k]);
            base[k] = runs_claim_in(runs, n[k]).unwrap_or(UNPLACED);
        }
    }
    let ([chb], [fin]) = c.views([H_CHAIN], [H_IN]);
    for i in 0..frame_len(fin) {
        if let Some(port) = writer(chb, fin, i) {
            let b = &mut base[port as usize];
            let place = *b;
            if *b != UNPLACED {
                *b += 1;
            }
            set_tuple_word(fin, i, T_TAG, K_HEAD << TAG_SHIFT | place);
        }
    }
}

/// `write`: a lane a writer: its row, at its place in its relation's runs, its tuple's sign the diff.
fn head_write(c: &mut Ctx<'_, '_, '_>, tile: Tile) {
    let p = wave_p(c).p;
    let table = c.table;
    for i in tile.items() {
        let (port, row, place, sign) = {
            let (chb, docs, fin) = (c.read(H_CHAIN), c.read(H_DOCS), c.read(H_IN));
            let t = tuple(fin, i);
            if t[T_TAG] >> TAG_SHIFT != K_HEAD || t[T_TAG] & TAG_MASK == UNPLACED {
                continue;
            }
            let Some((st, port)) = head_of(chb, &t, p) else { continue };
            let d = doc_at(table, docs, t[T_DOC] as usize);
            let widest = word::<u32>(chb, ch::CH_WIDEST_AT) as usize;
            (port, head_row(chb, &d, &t[T_COLS..T_COLS + widest], &st), t[T_TAG] & TAG_MASK, t[T_SIGN] as i32)
        };
        let arity = {
            let chb = c.read(H_CHAIN);
            let t = tuple(c.read(H_IN), i);
            head_of(chb, &t, p).expect("a writer").0.arity
        };
        let ([], [runs]) = c.views([], [H_RUNS + port as usize]);
        runs_set_in(runs, place, &row[..arity], sign);
    }
}

pub const HEAD_PHASES: &[TwinPhase] = &[
    TwinPhase { name: "count", items: head_items, run: head_count, again: None },
    TwinPhase { name: "size", items: |_| 1, run: head_size, again: None },
    TwinPhase { name: "claim", items: head_items, run: head_claim, again: None },
    TwinPhase { name: "scan", items: |_| 1, run: head_scan, again: None },
    TwinPhase { name: "write", items: head_items, run: head_write, again: None },
];
