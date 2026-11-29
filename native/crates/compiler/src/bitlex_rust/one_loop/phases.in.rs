
// Tier 2 as phases (decision 0726's tier 2 as phases). Each phase runs a block operator over fixed-size chunks (of
// records, or of items in level order), each reading only its chunk, the arrays earlier phases wrote and their sums
// at its start; returns a fixed-size summary; and may write an array. One exclusive prefix sum of the summaries by
// the phase's associative merge gives each chunk its sum, the next phase's input. Nothing is carried from one chunk to
// the next, and nothing forks.
//
// - P1 depth: each chunk's change of depth and its lowest depth below its start; writes each record's depth and its
//   items (an opener two: one in its parent's level, one as its own level's head).
// - P2 the level sort: two phases of keyed counts (an 8-bit digit of the level a phase, 256 counts a chunk, merged
//   elementwise), each item scattered at its digit's offset.
// - P3a containers: over the items in level order, a segmented last-value of the heads: each record's container.
// - B brackets: each chunk's bracket word (its anti-opens and opens left, merged by cancelling); each chunk's
//   anti-opens' and opens' kinds pushed at its sum's places, a level's kind read by a walk on B's tree.
// - Part 1 lanes: each chunk walked from every split loop's place, its levels B's: a lane a place (its place past
//   it, nodes, frame summary, pushes, last start and token end), merged lane by lane.
// - Part 2a frames: each chunk's sum on Part 1's tree, and from its place the frames it leaves open pushed at the
//   sum's places, a frame read later by a walk on Part 1's tree.
// - P5a shape: each chunk from its place: its writer events, nodes, and its change of frame depth and lowest frame
//   depth below its start (the writer's frames are a stack of their own: a JSON object opens its node and a pair).
// - P5b events: each chunk again, each event written at its number (P5a's sum), with its frame depth and its items (an
//   open two: a child in its frame's level, and its own level's head; a child one).
// - P7 the frame sort: the events' items by frame depth, as P2.
// - P8a frames, P8b children: over the events' items in frame order, the segmented last-value of the heads (each
//   item's frame) and the segmented count and last-value of the children's nodes.
// - P6 rows: each chunk from its state (P1-P8), by `write_step`.

/// A lane's refusal (its walk refused).
pub const STEP_REFUSED: u8 = 255;
/// A lane's end of the file (the root ended before it).
pub const STEP_ENDS: u8 = 254;
/// No record.
const NO: u32 = u32::MAX;

/// The exclusive prefix sum of `outs` by `merge` (`unit` its identity): each chunk's value the merge of all before it.
/// The library's one scan (`rerail_tape_format::phases::prefix`), the same for every phase.
pub fn prefix<T: Clone>(outs: &[T], unit: T, order: Order<'_>, merge: impl Fn(&T, &T) -> T) -> Vec<T> {
    rerail_tape_format::phases::prefix(outs, unit, order, merge).0
}

/// The chunks of `n` elements, `size` each: their bounds.
fn chunks_of(n: usize, size: usize) -> Vec<(usize, usize)> {
    let size = size.max(1);
    (0..n.div_ceil(size).max(1)).map(|c| (c * size, ((c + 1) * size).min(n))).collect()
}

/// P1's summary: the change of depth over a chunk, and the lowest depth reached below its start (0 or less); the
/// items it writes. `(d, m) · (d', m') = (d + d', min(m, d + m'))`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Depth {
    pub d: i64,
    pub m: i64,
    pub items: u32,
}

impl Depth {
    pub fn merge(a: &Depth, b: &Depth) -> Depth {
        Depth { d: a.d + b.d, m: a.m.min(a.d + b.m), items: a.items + b.items }
    }
}

/// An item of the level order: its level, its record, and whether it is its record's level's head.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Item {
    pub level: u32,
    pub record: u32,
    pub head: bool,
}

/// P3a's summary: a segmented last-value of the heads (a level's first item resets it).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Last {
    pub reset: bool,
    pub v: u32,
}

impl Last {
    pub const UNIT: Last = Last { reset: false, v: NO };
    pub fn merge(a: &Last, b: &Last) -> Last {
        if b.reset { *b } else { Last { reset: a.reset, v: if b.v != NO { b.v } else { a.v } } }
    }
}

/// P3b's summary: a segmented count of children and the last child's node (a level's first item and each head reset
/// it).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kids {
    pub reset: bool,
    pub count: u32,
    pub last: u32,
}

impl Kids {
    pub const UNIT: Kids = Kids { reset: false, count: 0, last: NO };
    pub fn merge(a: &Kids, b: &Kids) -> Kids {
        if b.reset { *b } else { Kids { reset: a.reset, count: a.count + b.count, last: if b.last != NO { b.last } else { a.last } } }
    }
}

/// A writer event, as P5's walk writes it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Event {
    /// 1 a node opened (a child of the frame open, and a frame), 2 a child, 3 a frame closed.
    pub what: u8,
    /// The frames open before it.
    pub f: u32,
    /// Its first node (within its walk, then the file's), and its nodes.
    pub node: u32,
    pub nodes: u32,
    /// The node's start; the start of its last node.
    pub start: u64,
    pub last: u64,
}

/// P5a's summary: nodes, events and their items; the change of frame depth and the lowest frame depth below the
/// start (as `Depth`); the start of the last node and the last token's end (last-values).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    pub nodes: u32,
    pub events: u32,
    pub items: u32,
    pub net: i64,
    pub low: i64,
    pub last_start: Option<u64>,
    pub e: Option<usize>,
}

impl Shape {
    pub const UNIT: Shape = Shape { nodes: 0, events: 0, items: 0, net: 0, low: 0, last_start: None, e: None };
    pub fn merge(a: &Shape, b: &Shape) -> Shape {
        Shape {
            nodes: a.nodes + b.nodes,
            events: a.events + b.events,
            items: a.items + b.items,
            net: a.net + b.net,
            low: a.low.min(a.net + b.low),
            last_start: b.last_start.or(a.last_start),
            e: b.e.or(a.e),
        }
    }

    /// One event's.
    fn of(ev: &Event) -> Shape {
        match ev.what {
            1 => Shape { nodes: ev.nodes, events: 1, items: 2, net: 1, low: 0, last_start: Some(ev.last), e: None },
            2 => Shape { nodes: ev.nodes, events: 1, items: 1, net: 0, low: 0, last_start: Some(ev.last), e: None },
            _ => Shape { nodes: 0, events: 1, items: 0, net: -1, low: -1, last_start: None, e: None },
        }
    }
}

/// What a walk writes, through the token pass's answers: nothing (`events: None`), or each event.
struct Walk<'a> {
    toks: &'a [Token],
    events: Vec<Event>,
    nodes: u32,
}

impl Out for Walk<'_> {
    fn known(&self, i: usize) -> Option<Result<Token, u32>> {
        let t = *self.toks.get(i)?;
        if t.err != NONE {
            Some(Err(t.err))
        } else if t.kind == NONE {
            None
        } else {
            Some(Ok(t))
        }
    }
    unsafe fn skip(&mut self, start: u64, t: Token) -> usize {
        self.events.push(Event { what: 2, f: 0, node: self.nodes, nodes: t.nodes, start, last: u64::from(t.last) });
        self.nodes += t.nodes;
        t.end as usize
    }
    unsafe fn open(&mut self, _: u32, start: u64) {
        self.events.push(Event { what: 1, f: 0, node: self.nodes, nodes: 1, start, last: start });
        self.nodes += 1;
    }
    unsafe fn leaf(&mut self, _: u32, start: u64, _: u64) {
        self.events.push(Event { what: 2, f: 0, node: self.nodes, nodes: 1, start, last: start });
        self.nodes += 1;
    }
    unsafe fn leaf_in(&mut self, _: u32, _: u32, start: u64, cs: u64, _: u64, _: u64) {
        self.events.push(Event { what: 2, f: 0, node: self.nodes, nodes: 2, start, last: cs });
        self.nodes += 2;
    }
    unsafe fn close(&mut self, _: u64) {
        self.events.push(Event { what: 3, f: 0, node: self.nodes, nodes: 0, start: 0, last: 0 });
    }
}

/// Part 1's and Part 2a's walk (`Out`): each writer event folded into the lane `s` (`lane_event`), through the token
/// pass's answers; with `push` (Part 2a: `frame_push`'s words, the pushes' room) each one's frames pushed first.
struct Lanes<'a> {
    toks: &'a [Token],
    s: [u32; LANE_W],
    push: Option<([u32; 4], *mut u32)>,
}

impl Lanes<'_> {
    fn event(&mut self, what: u32, nodes: u32, start: u64, last: u64) {
        if let Some((w, frames)) = self.push {
            // SAFETY: the pushes' room is the walk's caller's.
            unsafe { frame_push(self.s, what, start as u32, w[0], w[1], w[2], w[3], frames) };
        }
        lane_event(&mut self.s, what, nodes, last as u32);
    }
}

impl Out for Lanes<'_> {
    fn known(&self, i: usize) -> Option<Result<Token, u32>> {
        let t = *self.toks.get(i)?;
        if t.err != NONE {
            Some(Err(t.err))
        } else if t.kind == NONE {
            None
        } else {
            Some(Ok(t))
        }
    }
    unsafe fn skip(&mut self, start: u64, t: Token) -> usize {
        self.event(2, t.nodes, start, u64::from(t.last));
        t.end as usize
    }
    unsafe fn open(&mut self, _: u32, start: u64) {
        self.event(1, 1, start, start);
    }
    unsafe fn leaf(&mut self, _: u32, start: u64, _: u64) {
        self.event(2, 1, start, start);
    }
    unsafe fn leaf_in(&mut self, _: u32, _: u32, start: u64, cs: u64, _: u64, _: u64) {
        self.event(2, 2, start, cs);
    }
    unsafe fn close(&mut self, _: u64) {
        self.event(3, 0, 0, 0);
    }
}

/// The phases' arrays and sums for one file: what P1-P5 give, from which each chunk's state is read.
pub struct Phases {
    /// Records `0..=n`, the last the file's end.
    pub n: usize,
    pub size: usize,
    /// Each record's depth before it (P1's), and its walk depth (an empty container's closer in its parent's level);
    /// the depths biased, as the operators take them.
    pub depth: Vec<i64>,
    pub depth_w: Vec<u32>,
    /// Each chunk's P1 summary.
    pub p1: Vec<Depth>,
    /// The items in level order (P2), and each record's head item's place there (`NO`: none).
    pub items: Vec<Item>,
    pub head_at: Vec<u32>,
    /// Each record's container: the opener of the level its item is in (P3a; `NO`: the root's level).
    pub container: Vec<u32>,
    /// B's: each chunk's bracket word and its sum, B's tree (its leaves first), its anti-opens' and opens' kinds
    /// pushed.
    pub b_outs: Vec<[u32; B_W]>,
    pub b_sums: Vec<[u32; B_W]>,
    pub b_nodes: Vec<u32>,
    pub anti: Vec<u32>,
    pub opens: Vec<u32>,
    /// Part 1's tree (its leaves first: each chunk's lanes, `LANE_W * STEP_PLACES` words), each chunk's sum (Part
    /// 2a's: the file's first place's lane through the chunks before it, `LANE_W` words), the frames pushed (Part 2a's,
    /// `FRAME_W` words each), and the chunk refused at its place.
    pub part1: Vec<u32>,
    pub at: Vec<u32>,
    pub frames: Vec<u32>,
    pub refused: Option<usize>,
    /// Each chunk's shape and its sum (P5a); the events in file order (P5b).
    pub shapes: Vec<Shape>,
    pub shape_at: Vec<Shape>,
    pub events: Vec<Event>,
    /// The events' items in frame order (P7: `record` is the event's number), each one's frame's opening event (P8a)
    /// and its frame's children so far (P8b, inclusive).
    pub eitems: Vec<Item>,
    pub frame_of: Vec<u32>,
    pub kids: Vec<Kids>,
    /// The events' items, their frames' children and the events as words, as the operators take them.
    pub eitems_w: Vec<u32>,
    pub kids_w: Vec<u32>,
    pub events_w: Vec<u32>,
}

// ---- The phases' block operators in closed form: u32 words and pointers, as the UKL printer prints them (one
// source for the CPU's phases and the device's, decision 0726 step 4) ----

/// The bias of a depth held in a u32: depth `d` is `D0 + d`, so a chunk's depths below its start stay unsigned, and
/// two biased words add to under 2^32 (a merge's `a + b - D0`), for files of under `D0 / 2` records (`MOST_RECORDS`).
pub const D0: u32 = 1 << 30;
/// The most records the phases take: past it, every depth's sum would not fit its word.
pub const MOST_RECORDS: usize = 1 << 29;

/// A word of a phase's record: a chunk's output, a sum (a tree's node on the device, `<ukl/phases_run.h>`).
pub type Rec = u32;

/// The device program's trees (`<ukl/t2_phases.h>`'s `UKL_T2_T*`, the same names and numbers, held by
/// `the_device_programs_numbers_are_the_layouts`), in the layout's order: P1's depths, P3's last heads, Part 1's
/// lanes, P5's shapes, P8's frames and children, the blocks' laid bytes (F), 16z's heads and stored bytes, and B's
/// brackets.
pub const T_P1: u32 = 0;
pub const T_P3: u32 = 1;
pub const T_PART1: u32 = 2;
pub const T_P5: u32 = 3;
pub const T_P8A: u32 = 4;
pub const T_P8B: u32 = 5;
pub const T_B: u32 = 6;
pub const T_ZH: u32 = 7;
pub const T_Z3: u32 = 8;
pub const T_BR: u32 = 9;
pub const LAY_NT: u32 = 10;

/// The device program's arrays (`UKL_T2_O_*`, the same names and numbers), in the layout's order: what later phases
/// read.
pub const O_DEPTH: u32 = 0;
pub const O_ITEMS: u32 = 1;
pub const O_CONTAINER: u32 = 2;
pub const O_HEAD_AT: u32 = 3;
pub const O_AT: u32 = 4;
pub const O_SHAPE_AT: u32 = 5;
pub const O_EVENTS: u32 = 6;
pub const O_EITEMS: u32 = 7;
pub const O_FRAME_OF: u32 = 8;
pub const O_KIDS: u32 = 9;
pub const O_ZR: u32 = 10;
pub const O_ZL: u32 = 11;
pub const O_ZITEMS: u32 = 12;
pub const O_SK1: u32 = 13;
pub const O_SK2: u32 = 14;
pub const O_SV1: u32 = 15;
pub const O_SV2: u32 = 16;
pub const O_SHIST: u32 = 17;
pub const O_SSUMS: u32 = 18;
pub const O_ZREP: u32 = 19;
pub const O_ZSTORED: u32 = 20;
pub const O_ZSTART: u32 = 21;
pub const O_ZKIND: u32 = 22;
pub const O_ANTI: u32 = 23;
pub const O_OPENS: u32 = 24;
pub const O_FRAMES: u32 = 25;
pub const LAY_NA: u32 = 26;

/// `t2_layout`'s words: each tree's values and sums (`LAY_TREES + 2t`, `+ 2t + 1`), the pool's room (`2 LAY_NT`),
/// each array's offset (`LAY_ARRAYS + x`), the arrays' room (`LAY_ARRAYS + LAY_NA`), the arrivals' stride, each tree's
/// width (`LAY_WIDTHS + t`).
pub const LAY_TREES: u32 = 0;
pub const LAY_ROOM: u32 = 20;
pub const LAY_ARRAYS: u32 = 21;
pub const LAY_AROOM: u32 = 47;
pub const LAY_MS: u32 = 48;
pub const LAY_WIDTHS: u32 = 49;
/// The pool's words before the trees: the runner's header and the program's.
pub const LAY_HEAD: u32 = 280;

/// A count the layout sizes by, from what the host gives (`size` records a chunk, `recs` the records' room, `most` the
/// tape's blocks at most): 0 the chunks of records (and the end), 1 of the records' items, 2 of the events' items, 3
/// the blocks, 4 16z's chunks of pieces, 5 the records and the end, 6 the records' items, 7 the events, 8 16z's
/// pieces, 9 the sorts' rows (the most of the three sorts'), 10 their histograms' words, 11 their tiles' sums'.
pub fn lay_count(kind: u32, size: u32, recs: u32, most: u32) -> u32 {
    let items = 2 * (recs + 1);
    let events = 2 * (recs + 1) + 2;
    let zp = 4 * most;
    let rows0 = if items > 2 * events { items } else { 2 * events };
    let rows = if rows0 > zp { rows0 } else { zp };
    if kind == 0 {
        return (recs + 1 + size - 1) / size;
    }
    if kind == 1 {
        return (items + size - 1) / size;
    }
    if kind == 2 {
        return (2 * events + size - 1) / size;
    }
    if kind == 3 {
        return most;
    }
    if kind == 4 {
        return (zp + size - 1) / size;
    }
    if kind == 5 {
        return recs + 1;
    }
    if kind == 6 {
        return items;
    }
    if kind == 7 {
        return events;
    }
    if kind == 8 {
        return zp;
    }
    if kind == 9 {
        return rows;
    }
    if kind == 10 {
        return 256 * ((rows + 1023) / 1024) + 1;
    }
    1024 + 1
}

/// Tree `t`'s leaves (`lay_count`'s kind): the chunks of records, of the items, of the events' items, the blocks or
/// 16z's chunks.
pub fn lay_leaves(t: u32) -> u32 {
    if t == T_P3 {
        return 1;
    }
    if t == T_P8A || t == T_P8B {
        return 2;
    }
    if t == T_B {
        return 3;
    }
    if t == T_ZH || t == T_Z3 {
        return 4;
    }
    0
}

/// Tree `t`'s width: its record's words.
pub fn lay_width(t: u32) -> u32 {
    if t == T_P1 || t == T_P8B {
        return 3;
    }
    if t == T_PART1 {
        return (LANE_W * STEP_PLACES) as u32;
    }
    if t == T_P5 {
        return SHAPE_W as u32;
    }
    if t == T_B {
        return 5;
    }
    if t == T_BR {
        return B_W as u32;
    }
    if t == T_Z3 {
        return 1;
    }
    2
}

/// Array `x`'s words at its bound: its count (`lay_count`'s) times its words an entry.
pub fn lay_array(x: u32, size: u32, recs: u32, most: u32) -> u32 {
    let mut kind = 8;
    let mut w = 1;
    if x == O_DEPTH || x == O_CONTAINER || x == O_HEAD_AT || x == O_ANTI || x == O_OPENS {
        kind = 5;
    } else if x == O_ITEMS {
        kind = 6;
        w = 3;
    } else if x == O_AT {
        kind = 0;
        w = LANE_W as u32;
    } else if x == O_SHAPE_AT {
        kind = 0;
        w = SHAPE_W as u32;
    } else if x == O_EVENTS {
        kind = 7;
        w = 8;
    } else if x == O_EITEMS || x == O_KIDS {
        kind = 7;
        w = 6;
    } else if x == O_FRAME_OF {
        kind = 7;
        w = 2;
    } else if x == O_FRAMES {
        kind = 7;
        w = FRAME_W as u32;
    } else if x == O_ZITEMS {
        w = 3;
    } else if x == O_SK1 || x == O_SK2 {
        kind = 9;
        w = 2;
    } else if x == O_SV1 || x == O_SV2 {
        kind = 9;
    } else if x == O_SHIST {
        kind = 10;
    } else if x == O_SSUMS {
        kind = 11;
    }
    w * lay_count(kind, size, recs, most)
}

/// The device program's layout (`<ukl/t2_phases.h>`), word `k` of it (`LAY_*`): a pure function of what the run is
/// given (`size` records a chunk, `recs` the records' room, `most` the tape's blocks at most), which every phase
/// computes where it reads it and the host sizes its buffers by. Nothing lays it out before the phases. Each tree at
/// its leaves' bound, `w` words a node: its nodes (each level half the one below, rounded up), then two sum records a
/// leaf; each array at its bound, the sorts' 64-bit keys at even words.
pub fn t2_layout(size: u32, recs: u32, most: u32, k: u32) -> u32 {
    if k >= LAY_WIDTHS {
        return lay_width(k - LAY_WIDTHS);
    }
    if k <= LAY_ROOM || k == LAY_MS {
        let mut at = LAY_HEAD;
        let mut ms = 0;
        for q in 0..2 * LAY_NT {
            if q == k {
                return at;
            }
            let t = q / 2;
            let n = lay_count(lay_leaves(t), size, recs, most);
            if q % 2 == 0 {
                at += (2 * n + 40) * lay_width(t);
                ms = if 2 * n + 40 > ms { 2 * n + 40 } else { ms };
            } else {
                at += 2 * n * lay_width(t);
            }
        }
        if k == LAY_MS {
            return ms;
        }
        return at;
    }
    let mut aw = 0;
    for x in 0..LAY_NA {
        if x == O_SK1 {
            aw += aw & 1;
        }
        if LAY_ARRAYS + x == k {
            return aw;
        }
        aw += lay_array(x, size, recs, most);
    }
    aw
}

/// Record `r`'s bracket code (`n` the file's records; `n` its end, none): twice its kind, plus one where it opens;
/// `NONE` for none.
pub fn bracket_code(src: &[u8], starts: &[u32], n: usize, r: usize) -> u32 {
    if r >= n {
        return NONE;
    }
    bracket_byte(src[starts[r] as usize])
}

/// A byte's bracket code (`bracket`'s, as one word: the printer's `bracket`).
pub fn bracket_byte(b: u8) -> u32 {
    match bracket(b) {
        Some((k, open)) => 2 * u32::from(k) + u32::from(open),
        None => NONE,
    }
}

/// Whether record `r` closes an empty container: its record before opens it (the same kind, opening).
pub fn empty_close_at(src: &[u8], starts: &[u32], n: usize, r: usize) -> bool {
    if r == 0 {
        return false;
    }
    let x = bracket_code(src, starts, n, r);
    let y = bracket_code(src, starts, n, r - 1);
    x != NONE && x % 2 == 0 && y == x + 1
}

/// P1's unit: no change of depth, nothing below the start, no items.
///
/// # Safety
/// `out` has room for three words.
pub unsafe fn p1_unit(out: *mut Rec) {
    unsafe { *out.add(0) = D0 };
    unsafe { *out.add(1) = D0 };
    unsafe { *out.add(2) = 0 };
}

/// P1, records `a..b` of `n`: the chunk's change of depth (`D0`-biased) and its lowest depth below its start
/// (biased, at most `D0`), and the items it writes, at `out[0..3]`.
///
/// # Safety
/// `out` has room for three words.
pub unsafe fn p1_run(src: &[u8], starts: &[u32], n: usize, a: usize, b: usize, out: *mut Rec) {
    let mut d = D0;
    let mut m = D0;
    let mut k = 0u32;
    for r in a..b {
        let x = bracket_code(src, starts, n, r);
        if x == NONE {
            k += 1;
        } else if x % 2 == 1 {
            d += 1;
            k += 2;
        } else {
            d -= 1;
            k += 1;
            if d < m {
                m = d;
            }
        }
    }
    unsafe { *out.add(0) = d };
    unsafe { *out.add(1) = m };
    unsafe { *out.add(2) = k };
}

/// P1's merge: `(d, m) · (d', m') = (d + d', min(m, d + m'))`, each biased; the items added.
///
/// # Safety
/// `a` and `b` hold three words each, `out` has room for three.
pub unsafe fn p1_merge(a: &[Rec], b: &[Rec], out: *mut Rec) {
    let d = a[0] + b[0] - D0;
    let mb = a[0] + b[1] - D0;
    let m = if mb < a[1] { mb } else { a[1] };
    unsafe { *out.add(0) = d };
    unsafe { *out.add(1) = m };
    unsafe { *out.add(2) = a[2] + b[2] };
}

/// P1's writes, records `a..b` from the chunk's sum `sum` (P1's prefix: the depth before it, biased, and its first
/// item): each record's depth (biased) at `depth[r]`, and its items at `items[3k..]` (level, record, head): an
/// opener two (its parent's level, and its own level's head), a closer one (an empty container's in its parent's
/// level), any other record one; a record that opens nothing no head item (`head_at[r]`, `NONE`: P3 writes the
/// openers').
///
/// # Safety
/// `depth` and `head_at` have room for `b` words, `items` for the chunk's items from its first.
pub unsafe fn p1_write(src: &[u8], starts: &[u32], n: usize, a: usize, b: usize, sum: &[Rec], depth: *mut u32, items: *mut u32, head_at: *mut u32) {
    let mut d = sum[0];
    let mut k = sum[2] as usize;
    for r in a..b {
        unsafe { *depth.add(r) = d };
        let x = bracket_code(src, starts, n, r);
        // The level of its item in the level order: its depth (an empty container's closer one less), at least 0.
        let mut level = if d > D0 { d - D0 } else { 0 };
        if x != NONE && x % 2 == 0 && empty_close_at(src, starts, n, r) {
            level = if d > D0 + 1 { d - D0 - 1 } else { 0 };
        }
        unsafe { *items.add(3 * k) = level };
        unsafe { *items.add(3 * k + 1) = r as u32 };
        unsafe { *items.add(3 * k + 2) = 0 };
        k += 1;
        if x != NONE && x % 2 == 1 {
            unsafe { *items.add(3 * k) = d - D0 + 1 };
            unsafe { *items.add(3 * k + 1) = r as u32 };
            unsafe { *items.add(3 * k + 2) = 1 };
            k += 1;
            d += 1;
        } else {
            unsafe { *head_at.add(r) = NONE };
            if x != NONE {
                d -= 1;
            }
        }
    }
}

/// The keys of a level sort's digit.
pub const KEYS: usize = 256;

/// B's record (`B_W` words, decision 0726's four functions, version 4): the chunk's bracket word's counts, its
/// anti-opens and opens left (`(a, o) · (a', o') = (a + a' - c, o + o' - c)`, `c = min(o, a')`); the same added
/// without cancelling, the places of their pushes; the first record whose closer meets an open of another kind in the
/// chunk (`NONE`), by a min.
pub const B_W: usize = 5;

pub unsafe fn b_unit(out: *mut Rec) {
    unsafe { *out.add(0) = 0 };
    unsafe { *out.add(1) = 0 };
    unsafe { *out.add(2) = 0 };
    unsafe { *out.add(3) = 0 };
    unsafe { *out.add(4) = NONE };
}

pub unsafe fn b_merge(a: &[Rec], b: &[Rec], out: *mut Rec) {
    let c = if a[1] < b[0] { a[1] } else { b[0] };
    unsafe { *out.add(0) = a[0] + b[0] - c };
    unsafe { *out.add(1) = a[1] + b[1] - c };
    unsafe { *out.add(2) = a[2] + b[2] };
    unsafe { *out.add(3) = a[3] + b[3] };
    unsafe { *out.add(4) = if b[4] < a[4] { b[4] } else { a[4] } };
}

/// Record `r`'s bracket kind, `NONE` for none (`bracket_code`'s kind).
pub fn b_kind(src: &[u8], starts: &[u32], n: usize, r: usize) -> u32 {
    let x = bracket_code(src, starts, n, r);
    if x == NONE {
        return NONE;
    }
    x / 2
}

/// The open in records `a..r` a closer at `r` meets in the chunk: the last open the records between leave open.
pub fn b_meets(src: &[u8], starts: &[u32], n: usize, a: usize, r: usize) -> usize {
    let mut t = 0u32;
    let mut q = r;
    while q > a {
        q -= 1;
        let x = bracket_code(src, starts, n, q);
        if x != NONE && x % 2 == 0 {
            t += 1;
        } else if x != NONE {
            if t == 0 {
                return q;
            }
            t -= 1;
        }
    }
    r
}

/// B over records `a..b`: its bracket word's counts, and its first closer meeting another kind's open.
pub unsafe fn b_run(src: &[u8], starts: &[u32], n: usize, a: usize, b: usize, out: *mut Rec) {
    let mut h = 0u32;
    let mut an = 0u32;
    let mut bad = NONE;
    for r in a..b {
        let x = bracket_code(src, starts, n, r);
        if x == NONE {
            continue;
        }
        if x % 2 == 1 {
            h += 1;
        } else if h == 0 {
            an += 1;
        } else {
            h -= 1;
            let q = b_meets(src, starts, n, a, r);
            if b_kind(src, starts, n, q) != x / 2 && bad == NONE {
                bad = r as u32;
            }
        }
    }
    unsafe { *out.add(0) = an };
    unsafe { *out.add(1) = h };
    unsafe { *out.add(2) = an };
    unsafe { *out.add(3) = h };
    unsafe { *out.add(4) = bad };
}

/// B's pushes from chunk `a..b`'s sum `sum` and its own record `own`: each anti-open's kind at `anti[sum[2]..]`, in
/// file order (the first closes the chunk's start depth), and each open it leaves open at `opens[sum[3]..]`, the
/// outermost first. An open at a level the chunk leaves open is written again by a later open of that level, the
/// last the one left open.
pub unsafe fn b_write(src: &[u8], starts: &[u32], n: usize, a: usize, b: usize, sum: &[Rec], own: &[Rec], anti: *mut u32, opens: *mut u32) {
    let mut h = 0u32;
    let mut j = 0u32;
    for r in a..b {
        let x = bracket_code(src, starts, n, r);
        if x == NONE {
            continue;
        }
        if x % 2 == 1 {
            h += 1;
            if h <= own[1] {
                unsafe { *opens.add((sum[3] + h - 1) as usize) = x / 2 };
            }
        } else if h == 0 {
            unsafe { *anti.add((sum[2] + j) as usize) = x / 2 };
            j += 1;
        } else {
            h -= 1;
        }
    }
}

/// Tree `nodes`'s level `k`'s first node (`leaves` leaves; each level half the one below, rounded up).
pub fn tree_level(leaves: usize, k: usize) -> usize {
    let mut base = 0;
    let mut lv = leaves;
    for _q in 0..k {
        base += lv;
        lv = (lv + 1) / 2;
    }
    base
}

/// The open of level `l` (1-based: the depth its opener leaves) at chunk `c`'s start, by a walk on B's tree `nodes`
/// (`leaves` leaves of `B_W` words, each level the merges of pairs below it, a last odd node its child's): `dc` the
/// chunk's start depth and `noc` the opens pushed before it (its sum's). The latest chunk `e < c` whose low point is
/// below `l` opened it; its place in `opens`. `NONE` where no chunk did.
pub fn b_find(nodes: &[u32], leaves: usize, c: usize, dc: u32, noc: u32, l: u32) -> u32 {
    let mut lv = leaves;
    let mut base = 0;
    let mut x = c;
    let mut k = 0;
    let mut dl = dc;
    let mut nol = noc;
    let mut s = NONE as usize;
    while lv > 1 {
        if x % 2 == 1 {
            let y = base + x - 1;
            let start = dl + nodes[B_W * y] - nodes[B_W * y + 1];
            if start < l + nodes[B_W * y] {
                s = x - 1;
                break;
            }
            dl = start;
            nol -= nodes[B_W * y + 3];
        }
        base += lv;
        lv = (lv + 1) / 2;
        x = x / 2;
        k += 1;
    }
    if s == NONE as usize {
        return NONE;
    }
    while k > 0 {
        k -= 1;
        let below = tree_level(leaves, k);
        let mut len = leaves;
        for _q in 0..k {
            len = (len + 1) / 2;
        }
        let r = 2 * s + 1;
        if r < len {
            let y = below + r;
            let start = dl + nodes[B_W * y] - nodes[B_W * y + 1];
            if start < l + nodes[B_W * y] {
                s = r;
                continue;
            }
            dl = start;
            nol -= nodes[B_W * y + 3];
        }
        s = 2 * s;
    }
    let start = dl + nodes[B_W * s] - nodes[B_W * s + 1];
    nol - nodes[B_W * s + 3] + l - (start - nodes[B_W * s]) - 1
}

/// Chunk `c` (records `a..b`, its sum `sum`, its record `own`)'s first anti-open that meets an open of another kind,
/// or closes past the file's start: its record, `NONE` for none. Each anti-open's open by `b_find` on B's tree.
pub fn b_check(src: &[u8], starts: &[u32], n: usize, a: usize, b: usize, sum: &[Rec], own: &[Rec], nodes: &[u32], leaves: usize, c: usize, opens: &[u32]) -> u32 {
    if own[0] == 0 {
        return NONE;
    }
    let dc = sum[1];
    let mut h = 0u32;
    let mut j = 0u32;
    for r in a..b {
        let x = bracket_code(src, starts, n, r);
        if x == NONE {
            continue;
        }
        if x % 2 == 1 {
            h += 1;
        } else if h == 0 {
            if sum[0] > 0 || j >= dc {
                return r as u32;
            }
            let at = b_find(nodes, leaves, c, dc, sum[3], dc - j);
            if at == NONE || opens[at as usize] != x / 2 {
                return r as u32;
            }
            j += 1;
        } else {
            h -= 1;
        }
    }
    NONE
}

/// Chunk `c`'s walk depth at its start (its first record `a`): B's start depth (its sum `sum`'s opens) less an empty
/// container's closer at `a` (a level the walk never opens); `STEP_DEPTH + 1` where a closer before it met no open
/// (the file is refused before it).
pub fn b_depth(src: &[u8], starts: &[u32], n: usize, a: usize, sum: &[Rec]) -> usize {
    let e = if empty_close_at(src, starts, n, a) { 1 } else { 0 };
    if sum[0] != 0 || sum[1] < e {
        return STEP_DEPTH + 1;
    }
    (sum[1] - e) as usize
}

/// Chunk `c`'s known levels at walk depth `wd` (`b_depth`'s): the return places of the levels it closes below its
/// start (its own anti-opens `own`, less an empty container's closer at `a`), at `ret[low..wd]`, each by the kind of
/// the level that holds it (`b_find` on B's tree `nodes` of `leaves` leaves, its opens `opens`; the root's under the
/// first). `low`.
pub fn b_rets(src: &[u8], starts: &[u32], n: usize, a: usize, sum: &[Rec], own: &[Rec], nodes: &[u32], leaves: usize, c: usize, opens: &[u32], wd: usize, ret: &mut [u8; DEPTH]) -> usize {
    let e = if empty_close_at(src, starts, n, a) { 1 } else { 0 };
    let closes = if own[0] >= e { (own[0] - e) as usize } else { 0 };
    let len = if closes < wd { closes } else { wd };
    for i in 1..len + 1 {
        let lv = wd - i;
        let mut k = ROOT as u32;
        if lv > 0 {
            let at = b_find(nodes, leaves, c, sum[1], sum[3], lv as u32);
            if at != NONE {
                k = opens[at as usize];
            }
        }
        ret[lv] = step_cont(k as usize) as u8;
    }
    wd - len
}

// ---- Part 1 and Part 2a (decision 0726's four functions, version 4) ----

/// Part 1's lane (`LANE_W` words): a chunk walked from one place. Its place past it (`STEP_REFUSED`, `STEP_ENDS`),
/// its nodes; the writer's frames' change and their lowest below its start (biased by `D0`); the children of the
/// frame open at that lowest and the last one's node (from the chunk's first node; `NONE`); the frames it leaves open
/// (its pushes, added); its last node's start and its last token's end (`NONE` for none; last-values). Its record is
/// a lane a place (`STEP_PLACES` of them), each lane `b`'s at the place `a`'s ends at.
pub const L_END: usize = 0;
pub const L_NODES: usize = 1;
pub const L_NET: usize = 2;
pub const L_LOW: usize = 3;
pub const L_N: usize = 4;
pub const L_LAST: usize = 5;
pub const L_FO: usize = 6;
pub const L_START: usize = 7;
pub const L_E: usize = 8;
pub const LANE_W: usize = 9;

/// Place `p`'s lane over no records.
pub fn lane_unit(out: &mut [u32; LANE_W], p: u32) {
    out[L_END] = p;
    out[L_NODES] = 0;
    out[L_NET] = D0;
    out[L_LOW] = D0;
    out[L_N] = 0;
    out[L_LAST] = NONE;
    out[L_FO] = 0;
    out[L_START] = NONE;
    out[L_E] = NONE;
}

/// Lane `a`, then lane `b` from the place `a` ends at, into `out`; `a` where it ends at no place (refused, or past the
/// file's end: nothing after it is walked).
pub fn lane_cat(a: [u32; LANE_W], b: [u32; LANE_W], out: &mut [u32; LANE_W]) {
    if a[L_END] as usize >= STEP_PLACES {
        for k in 0..LANE_W {
            out[k] = a[k];
        }
        return;
    }
    let lb = a[L_NET] + b[L_LOW] - D0;
    out[L_END] = b[L_END];
    out[L_NODES] = a[L_NODES] + b[L_NODES];
    out[L_NET] = a[L_NET] + b[L_NET] - D0;
    out[L_LOW] = if lb < a[L_LOW] { lb } else { a[L_LOW] };
    let mut kids = a[L_N];
    let mut last = a[L_LAST];
    if lb < a[L_LOW] {
        kids = 0;
        last = NONE;
    }
    if lb <= a[L_LOW] {
        kids += b[L_N];
        if b[L_LAST] != NONE {
            last = a[L_NODES] + b[L_LAST];
        }
    }
    out[L_N] = kids;
    out[L_LAST] = last;
    out[L_FO] = a[L_FO] + b[L_FO];
    out[L_START] = if b[L_START] != NONE { b[L_START] } else { a[L_START] };
    out[L_E] = if b[L_E] != NONE { b[L_E] } else { a[L_E] };
}

/// One writer event folded into lane `s`: `what` 1 a node opened (a child of the frame open, and a frame), 2 a child
/// of `nodes` nodes, the last starting at `last`, 3 a frame closed.
pub fn lane_event(s: &mut [u32; LANE_W], what: u32, nodes: u32, last: u32) {
    if what == 3 {
        s[L_NET] -= 1;
        if s[L_NET] < s[L_LOW] {
            s[L_LOW] = s[L_NET];
            s[L_N] = 0;
            s[L_LAST] = NONE;
        }
        return;
    }
    if s[L_NET] == s[L_LOW] {
        s[L_N] += 1;
        s[L_LAST] = s[L_NODES];
    }
    s[L_NODES] += nodes;
    s[L_START] = last;
    if what == 1 {
        s[L_NET] += 1;
    }
}

/// Part 2a: event `what` (`lane_event`'s, of a node starting at `start`) of a chunk whose lowest frame depth is `low`
/// and which leaves `fo` frames open, before it is folded into the chunk's lane `s`: its frames pushed at `frames`
/// (`FRAME_W` words each: node, children, last child, start), the chunk's from `fo0` (its sum's pushes), its nodes
/// from `nodes0` (its sum's). A frame opened at height `h` above `low` is pushed at `fo0 + h - 1` (its node, none
/// yet, none last), a child counted in its frame's; only the heights it leaves open, a later open of a height writing
/// over an earlier, so the last state of each is the one left.
pub unsafe fn frame_push(s: [u32; LANE_W], what: u32, start: u32, low: u32, fo: u32, nodes0: u32, fo0: u32, frames: *mut u32) {
    if what == 3 {
        return;
    }
    let h = s[L_NET] - low;
    if h >= 1 && h <= fo {
        let f = FRAME_W * (fo0 + h - 1) as usize;
        unsafe { *frames.add(f + 1) = *frames.add(f + 1) + 1 };
        unsafe { *frames.add(f + 2) = nodes0 + s[L_NODES] };
    }
    if what == 1 && h < fo {
        let f = FRAME_W * (fo0 + h) as usize;
        unsafe { *frames.add(f) = nodes0 + s[L_NODES] };
        unsafe { *frames.add(f + 1) = 0 };
        unsafe { *frames.add(f + 2) = NONE };
        unsafe { *frames.add(f + 3) = start };
        unsafe { *frames.add(f + 4) = 0 };
    }
}

/// Part 1's record over no records: each place's lane its unit.
///
/// # Safety
/// `out` has room for `LANE_W * STEP_PLACES` words.
pub unsafe fn part1_unit(out: *mut Rec) {
    let mut l = [0u32; LANE_W];
    for p in 0..STEP_PLACES {
        lane_unit(&mut l, p as u32);
        for k in 0..LANE_W {
            unsafe { *out.add(LANE_W * p + k) = l[k] };
        }
    }
}

/// Part 1's merge: each place's lane `a`'s, then `b`'s at the place it ends at (`lane_cat`).
///
/// # Safety
/// `a` and `b` hold `LANE_W * STEP_PLACES` words each, `out` has room for as many.
pub unsafe fn part1_merge(a: &[Rec], b: &[Rec], out: *mut Rec) {
    let mut x = [0u32; LANE_W];
    let mut y = [0u32; LANE_W];
    let mut o = [0u32; LANE_W];
    for p in 0..STEP_PLACES {
        let m = a[LANE_W * p + L_END] as usize;
        for k in 0..LANE_W {
            x[k] = a[LANE_W * p + k];
            y[k] = if m < STEP_PLACES { b[LANE_W * m + k] } else { 0 };
        }
        lane_cat(x, y, &mut o);
        for k in 0..LANE_W {
            unsafe { *out.add(LANE_W * p + k) = o[k] };
        }
    }
}

/// Node `y` of Part 1's tree `nodes`: its lane at place `p`, into `out`.
pub fn part1_lane(nodes: &[u32], y: usize, p: usize, out: &mut [u32; LANE_W]) {
    for k in 0..LANE_W {
        out[k] = nodes[LANE_W * STEP_PLACES * y + LANE_W * p + k];
    }
}

/// Chunk `c`'s sum on Part 1's tree `nodes` (`leaves` leaves): the file's first place's lane through every chunk
/// before it, at `out`. The left siblings on its way down from the root, in file order, as the runner's sums walk
/// (`<ukl/phases_run.h>`'s `ukl_ph_sum`), one lane each.
pub fn part1_sum(nodes: &[u32], leaves: usize, c: usize, out: &mut [u32; LANE_W]) {
    let mut levels = 0;
    let mut lv = leaves;
    while lv > 1 {
        levels += 1;
        lv = (lv + 1) / 2;
    }
    let mut s = [0u32; LANE_W];
    let mut y = [0u32; LANE_W];
    lane_unit(&mut s, 0);
    let mut l = levels;
    while l > 0 {
        let x = c >> (l - 1);
        if x % 2 == 1 {
            let m = s[L_END] as usize;
            if m < STEP_PLACES {
                part1_lane(nodes, tree_level(leaves, l - 1) + x - 1, m, &mut y);
            }
            lane_cat(s, y, out);
            for k in 0..LANE_W {
                s[k] = out[k];
            }
        }
        l -= 1;
    }
    for k in 0..LANE_W {
        out[k] = s[k];
    }
}

/// The frame of level `l` (the writer's frames, 1-based) at chunk `c`'s start, by a walk on Part 1's tree `nodes`
/// (`leaves` leaves), each span's lane at its first chunk's place (`at`, the chunks' sums, `LANE_W` words each): the
/// latest chunk `e` before `c` whose frames go below `l` opened it and pushed it (`frames`, at its sum's pushes and
/// the frame's height above its lowest); its children since are the spans' between whose lowest is `l` (the last
/// from the latest). Its words (`FRAME_W`: node, children, last child, start) at `out`; `NONE` where no chunk opened
/// it, else 0.
pub unsafe fn f_find(nodes: &[u32], leaves: usize, at: &[u32], frames: &[u32], c: usize, l: u32, out: *mut u32) -> u32 {
    // The walk's left edge: its frame depth, nodes and pushes before it; the children it passed and the last one's.
    let mut f = at[LANE_W * c + L_NET] - D0;
    let mut nd = at[LANE_W * c + L_NODES];
    let mut fo = at[LANE_W * c + L_FO];
    let mut kids = 0u32;
    let mut last = NONE;
    let mut y = [0u32; LANE_W];
    let mut lv = leaves;
    let mut base = 0;
    let mut x = c;
    let mut k = 0;
    let mut s = NONE as usize;
    while lv > 1 {
        if x % 2 == 1 {
            part1_lane(nodes, base + x - 1, at[LANE_W * ((x - 1) << k) + L_END] as usize, &mut y);
            let f0 = f + D0 - y[L_NET];
            if f0 + y[L_LOW] - D0 < l {
                s = x - 1;
                break;
            }
            if f0 + y[L_LOW] - D0 == l {
                kids += y[L_N];
                if last == NONE && y[L_LAST] != NONE {
                    last = nd - y[L_NODES] + y[L_LAST];
                }
            }
            f = f0;
            nd -= y[L_NODES];
            fo -= y[L_FO];
        }
        base += lv;
        lv = (lv + 1) / 2;
        x = x / 2;
        k += 1;
    }
    if s == NONE as usize {
        return NONE;
    }
    // Down to the latest leaf under `s` whose lowest is below `l`, past the right children that stay at or above it.
    while k > 0 {
        k -= 1;
        let mut len = leaves;
        for _q in 0..k {
            len = (len + 1) / 2;
        }
        let r = 2 * s + 1;
        if r < len {
            part1_lane(nodes, tree_level(leaves, k) + r, at[LANE_W * (r << k) + L_END] as usize, &mut y);
            let f0 = f + D0 - y[L_NET];
            if f0 + y[L_LOW] - D0 < l {
                s = r;
                continue;
            }
            if f0 + y[L_LOW] - D0 == l {
                kids += y[L_N];
                if last == NONE && y[L_LAST] != NONE {
                    last = nd - y[L_NODES] + y[L_LAST];
                }
            }
            f = f0;
            nd -= y[L_NODES];
            fo -= y[L_FO];
        }
        s = 2 * s;
    }
    // Chunk `s` pushed it: at its pushes' start and the frame's height above its lowest.
    part1_lane(nodes, s, at[LANE_W * s + L_END] as usize, &mut y);
    let f0 = f + D0 - y[L_NET];
    let h = l - (f0 + y[L_LOW] - D0);
    let g = FRAME_W * (fo - y[L_FO] + h - 1) as usize;
    unsafe { *out.add(0) = frames[g] };
    unsafe { *out.add(1) = frames[g + 1] + kids };
    unsafe { *out.add(2) = if last != NONE { last } else { frames[g + 2] } };
    unsafe { *out.add(3) = frames[g + 3] };
    unsafe { *out.add(4) = frames[g + 4] };
    0
}

/// A scan's tree as the device lays it (`<ukl/phases_run.h>`): the leaves `outs` (`w` words each), then each level
/// the merges of pairs below it, a last odd node its child's.
pub fn tree_of(outs: &[u32], w: usize, merge: impl Fn(&[u32], &[u32], &mut [u32])) -> Vec<u32> {
    let mut nodes = outs.to_vec();
    let (mut base, mut lv) = (0, outs.len() / w);
    while lv > 1 {
        let up = (lv + 1) / 2;
        for p in 0..up {
            let l = base + 2 * p;
            let mut m = vec![0u32; w];
            if 2 * p + 1 < lv {
                merge(&nodes[w * l..w * l + w], &nodes[w * (l + 1)..w * (l + 1) + w], &mut m);
            } else {
                m.copy_from_slice(&nodes[w * l..w * l + w]);
            }
            nodes.extend_from_slice(&m);
        }
        base += lv;
        lv = up;
    }
    nodes
}

/// A sum of one word: no count.
///
/// # Safety
/// `out` has room for a word.
pub unsafe fn add1_unit(out: *mut Rec) {
    unsafe { *out = 0 };
}

/// One word's sum.
///
/// # Safety
/// `a` and `b` hold a word each, `out` has room for one.
pub unsafe fn add1_merge(a: &[Rec], b: &[Rec], out: *mut Rec) {
    unsafe { *out = a[0] + b[0] };
}

/// P2's unit: no key counted.
///
/// # Safety
/// `out` has room for `KEYS` words.
pub unsafe fn p2_unit(out: *mut Rec) {
    for g in 0..KEYS {
        unsafe { *out.add(g) = 0 };
    }
}

/// P2's merge: the keys' counts added.
///
/// # Safety
/// `a` and `b` hold `KEYS` words each, `out` has room for as many.
pub unsafe fn p2_merge(a: &[Rec], b: &[Rec], out: *mut Rec) {
    for g in 0..KEYS {
        unsafe { *out.add(g) = a[g] + b[g] };
    }
}

/// P2, items `a..b` (three words each: level, record, head), the digit at `shift` of each one's level: each key's
/// count.
///
/// # Safety
/// `items` holds the chunk's items, `out` has room for `KEYS` words.
pub unsafe fn p2_run(items: &[u32], a: usize, b: usize, shift: u32, out: *mut Rec) {
    unsafe { p2_unit(out) };
    for x in a..b {
        let g = ((items[3 * x] >> shift) & 0xff) as usize;
        unsafe { *out.add(g) += 1 };
    }
}

/// P2's writes, items `a..b`: each at its key's start (`keys`) and the chunk's count of its key before it (its sum,
/// `sum`, counted on in place).
///
/// # Safety
/// `sum` is the chunk's own (`KEYS` words), `out` has room for every item.
pub unsafe fn p2_write(items: &[u32], a: usize, b: usize, shift: u32, sum: *mut Rec, keys: &[u32], out: *mut u32) {
    for x in a..b {
        let g = ((items[3 * x] >> shift) & 0xff) as usize;
        let at = (keys[g] + unsafe { *sum.add(g) }) as usize;
        unsafe { *out.add(3 * at) = items[3 * x] };
        unsafe { *out.add(3 * at + 1) = items[3 * x + 1] };
        unsafe { *out.add(3 * at + 2) = items[3 * x + 2] };
        unsafe { *sum.add(g) += 1 };
    }
}

/// Whether item `x` of the level order starts its level (`items`, three words each): a read of its neighbour.
pub fn starts_level(items: &[u32], x: usize) -> bool {
    x == 0 || items[3 * (x - 1)] != items[3 * x]
}

/// A segmented last-value's unit (`Last`'s: no reset, no value), two words.
///
/// # Safety
/// `out` has room for two words.
pub unsafe fn last_unit(out: *mut Rec) {
    unsafe { *out.add(0) = 0 };
    unsafe { *out.add(1) = NONE };
}

/// `Last::merge` in words: `b` where it resets, else `a`'s reset and `b`'s value where it has one, else `a`'s.
///
/// # Safety
/// `a` and `b` hold two words each, `out` has room for two.
pub unsafe fn last_merge(a: &[Rec], b: &[Rec], out: *mut Rec) {
    if b[0] != 0 {
        unsafe { *out.add(0) = b[0] };
        unsafe { *out.add(1) = b[1] };
    } else {
        unsafe { *out.add(0) = a[0] };
        unsafe { *out.add(1) = if b[1] != NONE { b[1] } else { a[1] } };
    }
}

/// P3 (and P8a), items `a..b` in level order: the segmented last-value of the heads' records (a level's first item
/// resets it), at `out[0..2]`.
///
/// # Safety
/// `items` holds the chunk's items, `out` has room for two words.
pub unsafe fn p3_run(items: &[u32], a: usize, b: usize, out: *mut Rec) {
    let mut reset = 0;
    let mut v = NONE;
    for x in a..b {
        let head = items[3 * x + 2] != 0;
        if starts_level(items, x) {
            reset = 1;
            v = NONE;
        }
        if head {
            v = items[3 * x + 1];
        }
    }
    unsafe { *out.add(0) = reset };
    unsafe { *out.add(1) = v };
}

/// P3's writes, items `a..b` from the chunk's sum: each record's container (the head before its item in its level,
/// `NONE` for the root's level) at `container[record]` for a record's item that is no head, and each head's place
/// at `head_at[record]`.
///
/// # Safety
/// `container` and `head_at` have room for every record.
pub unsafe fn p3_write(items: &[u32], a: usize, b: usize, sum: &[Rec], container: *mut u32, head_at: *mut u32) {
    let mut v = sum[1];
    for x in a..b {
        let head = items[3 * x + 2] != 0;
        let r = items[3 * x + 1] as usize;
        if starts_level(items, x) {
            v = NONE;
        }
        if head {
            v = items[3 * x + 1];
            unsafe { *head_at.add(r) = x as u32 };
        } else {
            unsafe { *container.add(r) = v };
        }
    }
}

/// P8a's writes, items `a..b` in frame order from the chunk's sum: each item's frame (the head before it in its
/// level, inclusive: a head its own) at `frame_of[x]`.
///
/// # Safety
/// `frame_of` has room for every item.
pub unsafe fn p8a_write(items: &[u32], a: usize, b: usize, sum: &[Rec], frame_of: *mut u32) {
    let mut v = sum[1];
    for x in a..b {
        if starts_level(items, x) {
            v = NONE;
        }
        if items[3 * x + 2] != 0 {
            v = items[3 * x + 1];
        }
        unsafe { *frame_of.add(x) = v };
    }
}

/// `Kids`' unit in words (reset, count, last child's node).
///
/// # Safety
/// `out` has room for three words.
pub unsafe fn kids_unit(out: *mut Rec) {
    unsafe { *out.add(0) = 0 };
    unsafe { *out.add(1) = 0 };
    unsafe { *out.add(2) = NONE };
}

/// `Kids::merge` in words: `b` where it resets, else `a`'s reset, the counts added, `b`'s last where it has one.
///
/// # Safety
/// `a` and `b` hold three words each, `out` has room for three.
pub unsafe fn kids_merge(a: &[Rec], b: &[Rec], out: *mut Rec) {
    if b[0] != 0 {
        unsafe { *out.add(0) = b[0] };
        unsafe { *out.add(1) = b[1] };
        unsafe { *out.add(2) = b[2] };
    } else {
        unsafe { *out.add(0) = a[0] };
        unsafe { *out.add(1) = a[1] + b[1] };
        unsafe { *out.add(2) = if b[2] != NONE { b[2] } else { a[2] } };
    }
}

/// P8b, items `a..b` in frame order: the segmented count of children and the last one's node (`events`, 8 words
/// each, the node its third), a level's first item and each head resetting it.
///
/// # Safety
/// `out` has room for three words.
pub unsafe fn p8b_run(items: &[u32], events: &[u32], a: usize, b: usize, out: *mut Rec) {
    let mut reset = 0;
    let mut count = 0;
    let mut last = NONE;
    for x in a..b {
        let head = items[3 * x + 2] != 0;
        if starts_level(items, x) || head {
            reset = 1;
            count = 0;
            last = NONE;
        }
        if !head {
            count += 1;
            last = events[8 * items[3 * x + 1] as usize + 2];
        }
    }
    unsafe { *out.add(0) = reset };
    unsafe { *out.add(1) = count };
    unsafe { *out.add(2) = last };
}

/// P8b's writes, items `a..b` from the chunk's sum: each item's frame's children so far, inclusive (reset, count,
/// last child's node), at `kids[3x..]`.
///
/// # Safety
/// `kids` has room for every item's three words.
pub unsafe fn p8b_write(items: &[u32], events: &[u32], a: usize, b: usize, sum: &[Rec], kids: *mut u32) {
    let mut reset = sum[0];
    let mut count = sum[1];
    let mut last = sum[2];
    for x in a..b {
        let head = items[3 * x + 2] != 0;
        if starts_level(items, x) || head {
            reset = 1;
            count = 0;
            last = NONE;
        }
        if !head {
            count += 1;
            last = events[8 * items[3 * x + 1] as usize + 2];
        }
        unsafe { *kids.add(3 * x) = reset };
        unsafe { *kids.add(3 * x + 1) = count };
        unsafe { *kids.add(3 * x + 2) = last };
    }
}

/// A writer frame's words (`<ukl/writer_mid.h>`'s): its node, its children so far, its last child (`NONE`: none), its
/// start's low and high words.
pub const FRAME_W: usize = 5;

/// The frames chunk `c` writes into at its start (P8's), outermost first, at `out` (`FRAME_W` words each): its sum
/// `at` (P5's) says the frames open before it and its events before it, its own shape's lowest frame depth (`low`,
/// biased) how many of them it reaches. Frame `k`'s is level `k + 1` of the events' items in frame order (`eitems`,
/// `ne` of them), its last item before the chunk's first event (a bounded search): that item's frame's opening event
/// and its children so far. Their count.
///
/// # Safety
/// `out` has room for the frames.
pub unsafe fn chunk_frames(eitems: &[u32], ne: usize, frame_of: &[u32], kids: &[u32], events: &[u32], at: &[u32], low: u32, out: *mut u32) -> usize {
    let fd = (at[3] - D0) as usize;
    let up = (D0 + 1 - low) as usize;
    let need = if up < fd { up } else { fd };
    let mut w = 0;
    for k in fd - need..fd {
        let level = (k + 1) as u32;
        let mut lo = 0;
        let mut hi = ne;
        while lo < hi {
            let mid = (lo + hi) / 2;
            let l = eitems[3 * mid];
            if l < level || (l == level && eitems[3 * mid + 1] < at[1]) {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        let x = lo - 1;
        let head = eitems[3 * x + 2] != 0;
        let o = frame_of[x] as usize;
        unsafe { *out.add(FRAME_W * w) = events[8 * o + 2] };
        unsafe { *out.add(FRAME_W * w + 1) = if head { 0 } else { kids[3 * x + 1] } };
        unsafe { *out.add(FRAME_W * w + 2) = if head { NONE } else { kids[3 * x + 2] } };
        unsafe { *out.add(FRAME_W * w + 3) = events[8 * o + 4] };
        unsafe { *out.add(FRAME_W * w + 4) = events[8 * o + 5] };
        w += 1;
    }
    w
}

/// The return place of a level of kind `k` (`STEP_CONT`'s, as the printer's table).
pub fn step_cont(k: usize) -> u32 {
    step_cont_t(k)
}

/// `STEP_CONT`'s entry `k` (the printer prints the table as this function).
fn step_cont_t(k: usize) -> u32 {
    u32::from(STEP_CONT[k])
}

/// Record `r`'s walk depth: its depth (`depth`, biased) less an empty container's closer, at least 0.
pub fn walk_depth_at(src: &[u8], starts: &[u32], n: usize, depth: &[u32], r: usize) -> usize {
    let e = if empty_close_at(src, starts, n, r) { 1 } else { 0 };
    if depth[r] >= D0 + e { (depth[r] - D0 - e) as usize } else { 0 }
}

/// Chunk `a..`'s known levels: the return places of the levels it closes below its start (`low`, its P1 lowest depth,
/// biased), each from the kind of the container that holds it (P3's), at `ret[depth - len..depth]` (its walk depth's),
/// innermost last; `len`. None past the walk's levels (it is refused there).
pub fn known_rets(src: &[u8], starts: &[u32], n: usize, depth: &[u32], container: &[u32], low: u32, a: usize, ret: &mut [u8; DEPTH]) -> usize {
    let wd = walk_depth_at(src, starts, n, depth, a);
    if wd > STEP_DEPTH {
        return 0;
    }
    let e = if empty_close_at(src, starts, n, a) { 1 } else { 0 };
    let below = D0 - low;
    let closes = if below >= e { (below - e) as usize } else { 0 };
    let len = closes.min(wd);
    // The open levels' openers, innermost first: the record's container, its container's, ...
    let mut o = container[a];
    for i in 1..len + 1 {
        if o != NONE {
            o = container[o as usize];
        }
        let k = if o != NONE { bracket_code(src, starts, n, o as usize) / 2 } else { ROOT as u32 };
        ret[wd - i] = step_cont(k as usize) as u8;
    }
    len
}

/// A shape's words (`Shape`): nodes, events, items, the frames' change and lowest (biased), the last node's start
/// (two words) and whether, the last token's end and whether.
pub const SHAPE_W: usize = 10;

/// No shape.
///
/// # Safety
/// `out` has room for `SHAPE_W` words.
pub unsafe fn shape_unit(out: *mut Rec) {
    for k in 0..SHAPE_W {
        unsafe { *out.add(k) = 0 };
    }
    unsafe { *out.add(3) = D0 };
    unsafe { *out.add(4) = D0 };
}

/// `Shape::merge` in words.
///
/// # Safety
/// `a` and `b` hold `SHAPE_W` words each, `out` has room for as many.
pub unsafe fn shape_merge(a: &[Rec], b: &[Rec], out: *mut Rec) {
    unsafe { *out.add(0) = a[0] + b[0] };
    unsafe { *out.add(1) = a[1] + b[1] };
    unsafe { *out.add(2) = a[2] + b[2] };
    unsafe { *out.add(3) = a[3] + b[3] - D0 };
    let lb = a[3] + b[4] - D0;
    unsafe { *out.add(4) = if lb < a[4] { lb } else { a[4] } };
    if b[7] != 0 {
        unsafe { *out.add(5) = b[5] };
        unsafe { *out.add(6) = b[6] };
        unsafe { *out.add(7) = 1 };
    } else {
        unsafe { *out.add(5) = a[5] };
        unsafe { *out.add(6) = a[6] };
        unsafe { *out.add(7) = a[7] };
    }
    if b[9] != 0 {
        unsafe { *out.add(8) = b[8] };
        unsafe { *out.add(9) = 1 };
    } else {
        unsafe { *out.add(8) = a[8] };
        unsafe { *out.add(9) = a[9] };
    }
}

/// A shape as its words.
pub fn shape_words(s: &Shape) -> [u32; SHAPE_W] {
    let ls = s.last_start.unwrap_or(0);
    [s.nodes, s.events, s.items, (i64::from(D0) + s.net) as u32, (i64::from(D0) + s.low) as u32, ls as u32, (ls >> 32) as u32, u32::from(s.last_start.is_some()), s.e.unwrap_or(0) as u32, u32::from(s.e.is_some())]
}

/// Words as a shape.
pub fn shape_of_words(w: &[u32; SHAPE_W]) -> Shape {
    Shape {
        nodes: w[0],
        events: w[1],
        items: w[2],
        net: i64::from(w[3]) - i64::from(D0),
        low: i64::from(w[4]) - i64::from(D0),
        last_start: (w[7] != 0).then_some(u64::from(w[5]) | (u64::from(w[6]) << 32)),
        e: (w[9] != 0).then_some(w[8] as usize),
    }
}

/// A record's bracket, by its first byte (`n`: the file's end, none).
fn bracket_of(src: &[u8], lx: &crate::tier1::Lexed, r: usize) -> Option<(u8, bool)> {
    if r < lx.count { bracket(src[lx.starts[r] as usize]) } else { None }
}

/// Whether record `r` closes an empty container (its record before opens it): one level the walk never opens.
fn empty_close(src: &[u8], lx: &crate::tier1::Lexed, r: usize) -> bool {
    r > 0 && matches!((bracket_of(src, lx, r - 1), bracket_of(src, lx, r)), (Some((a, true)), Some((b, false))) if a == b)
}

impl Phases {
    /// P1-P5 over `src`'s records in chunks of `size`, each phase's chunks in `order`'s order.
    pub fn run(src: &[u8], lx: &crate::tier1::Lexed, toks: &[Token], size: usize, order: Order<'_>) -> Phases {
        let n = lx.count;
        let rc = chunks_of(n + 1, size);
        // P1: each chunk's depth summary (`p1_run`), their prefix sum (`p1_merge`), each chunk's writes from its sum
        // (`p1_write`): the block operators the device runs too.
        let st = &lx.starts[..];
        let words: Vec<[u32; 3]> = each(rc.len(), order, |c| {
            let mut w = [0u32; 3];
            // SAFETY: three words.
            unsafe { p1_run(src, st, n, rc[c].0, rc[c].1, w.as_mut_ptr()) };
            w
        });
        let merge3 = |a: &[u32; 3], b: &[u32; 3]| {
            let mut w = [0u32; 3];
            // SAFETY: three words each.
            unsafe { p1_merge(a, b, w.as_mut_ptr()) };
            w
        };
        let mut unit = [0u32; 3];
        // SAFETY: three words.
        unsafe { p1_unit(unit.as_mut_ptr()) };
        let at3 = prefix(&words, unit, order, merge3);
        let total = merge3(&at3[rc.len() - 1], &words[rc.len() - 1]);
        let p1: Vec<Depth> = words.iter().map(|w| Depth { d: i64::from(w[0]) - i64::from(D0), m: i64::from(w[1]) - i64::from(D0), items: w[2] }).collect();
        let mut dw = vec![0u32; n + 1];
        let mut iw = vec![0u32; 3 * total[2] as usize];
        let mut head_at = vec![0u32; n + 1];
        let (dp, ip, hp) = (dw.as_mut_ptr(), iw.as_mut_ptr(), head_at.as_mut_ptr());
        each(rc.len(), order, |c| {
            // SAFETY: each chunk its own records' depths and heads, and its own items, at its sum.
            unsafe { p1_write(src, st, n, rc[c].0, rc[c].1, &at3[c], dp, ip, hp) };
        });
        let depth: Vec<i64> = dw.iter().map(|&d| i64::from(d) - i64::from(D0)).collect();
        let items: Vec<Item> = iw.chunks_exact(3).map(|w| Item { level: w[0], record: w[1], head: w[2] != 0 }).collect();
        // P2: the level sort, two 8-bit digits, each a phase of keyed counts over chunks of items. Within a level the
        // items keep their order: by record, an opener's head after its item in its parent's level.
        let items = sort_by_level(items, size, order);
        // P3: each record's container and each head's place, a segmented last-value of the heads over the items in
        // level order (`p3_run`, `last_merge`, `p3_write`).
        let ic = chunks_of(items.len(), size);
        let iw: Vec<u32> = items.iter().flat_map(|x| [x.level, x.record, u32::from(x.head)]).collect();
        let lasts: Vec<[u32; 2]> = each(ic.len(), order, |c| {
            let mut w = [0u32; 2];
            // SAFETY: two words; the chunk's items.
            unsafe { p3_run(&iw, ic[c].0, ic[c].1, w.as_mut_ptr()) };
            w
        });
        let merge2 = |a: &[u32; 2], b: &[u32; 2]| {
            let mut w = [0u32; 2];
            // SAFETY: two words each.
            unsafe { last_merge(a, b, w.as_mut_ptr()) };
            w
        };
        let mut unit2 = [0u32; 2];
        // SAFETY: two words.
        unsafe { last_unit(unit2.as_mut_ptr()) };
        let p3_at = prefix(&lasts, unit2, order, merge2);
        let mut container = vec![NO; n + 1];
        let (cp, hp) = (container.as_mut_ptr(), head_at.as_mut_ptr());
        each(ic.len(), order, |c| {
            // SAFETY: each record's item in one chunk only; its head in one.
            unsafe { p3_write(&iw, ic[c].0, ic[c].1, &p3_at[c], cp, hp) };
        });
        let mut ph = Phases { n, size, depth, depth_w: dw, p1, items, head_at, container, b_outs: Vec::new(), b_sums: Vec::new(), b_nodes: Vec::new(), anti: Vec::new(), opens: Vec::new(), part1: Vec::new(), at: Vec::new(), frames: Vec::new(), refused: None, shapes: Vec::new(), shape_at: Vec::new(), events: Vec::new(), eitems: Vec::new(), frame_of: Vec::new(), kids: Vec::new(), eitems_w: Vec::new(), kids_w: Vec::new(), events_w: Vec::new() };
        // B: each chunk's bracket word (`b_run`), their prefix sum (`b_merge`), each chunk's anti-opens' and opens'
        // kinds pushed from its sum (`b_write`); B's tree as the device lays it, for the walk (`b_find`).
        let bmerge = |a: &[u32; B_W], b: &[u32; B_W]| {
            let mut w = [0u32; B_W];
            // SAFETY: `B_W` words each.
            unsafe { b_merge(a, b, w.as_mut_ptr()) };
            w
        };
        let mut bunit = [0u32; B_W];
        // SAFETY: `B_W` words.
        unsafe { b_unit(bunit.as_mut_ptr()) };
        ph.b_outs = each(rc.len(), order, |c| {
            let mut w = [0u32; B_W];
            // SAFETY: `B_W` words; the chunk's records.
            unsafe { b_run(src, st, n, rc[c].0, rc[c].1, w.as_mut_ptr()) };
            w
        });
        ph.b_sums = prefix(&ph.b_outs, bunit, order, bmerge);
        let bt = bmerge(&ph.b_sums[rc.len() - 1], &ph.b_outs[rc.len() - 1]);
        ph.anti = vec![0u32; bt[2] as usize];
        ph.opens = vec![0u32; bt[3] as usize];
        let (ap, op) = (ph.anti.as_mut_ptr(), ph.opens.as_mut_ptr());
        each(rc.len(), order, |c| {
            // SAFETY: each chunk its own pushes, at its sum's.
            unsafe { b_write(src, st, n, rc[c].0, rc[c].1, &ph.b_sums[c], &ph.b_outs[c], ap, op) };
        });
        let bw: Vec<u32> = ph.b_outs.iter().flatten().copied().collect();
        ph.b_nodes = tree_of(&bw, B_W, |a, b, o| {
            // SAFETY: `B_W` words each.
            unsafe { b_merge(a, b, o.as_mut_ptr()) }
        });
        // Part 1: each chunk walked from every place, its levels B's: its lanes, a leaf of Part 1's tree
        // (`part1_merge`).
        let lanes: Vec<[[u32; LANE_W]; STEP_PLACES]> = each(rc.len(), order, |c| core::array::from_fn(|p| ph.lane(src, lx, toks, c, p as u8, None)));
        let lw: Vec<u32> = lanes.iter().flatten().flatten().copied().collect();
        ph.part1 = tree_of(&lw, LANE_W * STEP_PLACES, |a, b, o| {
            // SAFETY: a lane a place each.
            unsafe { part1_merge(a, b, o.as_mut_ptr()) }
        });
        // Part 2a: each chunk's sum on the tree (`part1_sum`), the first chunk refused at its place (a min), and each
        // chunk's frames pushed from its place (`frame_push`).
        let sums: Vec<[u32; LANE_W]> = each(rc.len(), order, |c| {
            let mut s = [0u32; LANE_W];
            part1_sum(&ph.part1, rc.len(), c, &mut s);
            s
        });
        ph.at = sums.iter().flatten().copied().collect();
        let own = |c: usize| lanes[c][(sums[c][L_END] as usize).min(STEP_PLACES - 1)];
        ph.refused = (0..rc.len()).filter(|&c| ph.place(c) < STEP_PLACES && own(c)[L_END] == u32::from(STEP_REFUSED)).min();
        if ph.refused.is_some() {
            return ph;
        }
        let last = rc.len() - 1;
        let pushes = if ph.place(last) < STEP_PLACES { sums[last][L_FO] + own(last)[L_FO] } else { sums[last][L_FO] };
        ph.frames = vec![0u32; FRAME_W * pushes as usize];
        let fp = ph.frames.as_mut_ptr();
        each(rc.len(), order, |c| {
            if ph.place(c) < STEP_PLACES {
                let w = [own(c)[L_LOW], own(c)[L_FO], sums[c][L_NODES], sums[c][L_FO]];
                ph.lane(src, lx, toks, c, ph.place(c) as u8, Some((w, fp)));
            }
        });
        // P5a: each chunk from its place: its shape.
        let shape_of = |c: usize| -> (Shape, Vec<Event>) {
            // A chunk after the file's end (its place `STEP_ENDS`: the root ended before it) writes nothing.
            if ph.place(c) >= STEP_PLACES {
                return (Shape::UNIT, Vec::new());
            }
            let mut w = (Vec::new(), None);
            ph.walk(src, lx, toks, rc[c], ph.place(c) as u8, Some(&mut w));
            let mut s = Shape::UNIT;
            let mut evs = Vec::new();
            for ev in w.0 {
                // Its frame depth and first node within the chunk.
                evs.push(Event { f: s.net as u32, node: s.nodes, ..ev });
                s = Shape::merge(&s, &Shape::of(&ev));
            }
            s.e = w.1;
            (s, evs)
        };
        let shapes: Vec<Shape> = each(rc.len(), order, |c| shape_of(c).0);
        let smerge = |a: &[u32; SHAPE_W], b: &[u32; SHAPE_W]| {
            let mut w = [0u32; SHAPE_W];
            // SAFETY: `SHAPE_W` words each.
            unsafe { shape_merge(a, b, w.as_mut_ptr()) };
            w
        };
        let mut sunit = [0u32; SHAPE_W];
        // SAFETY: `SHAPE_W` words.
        unsafe { shape_unit(sunit.as_mut_ptr()) };
        let shapes_w: Vec<[u32; SHAPE_W]> = shapes.iter().map(shape_words).collect();
        let shape_at: Vec<Shape> = prefix(&shapes_w, sunit, order, smerge).iter().map(shape_of_words).collect();
        let total = Shape::merge(&shape_at[rc.len() - 1], &shapes[rc.len() - 1]);
        // P5b: each chunk again, its events written at their numbers, with the file's frame depths and nodes, and
        // their items.
        let mut events = vec![Event::default(); total.events as usize];
        let mut eitems = vec![Item::default(); total.items as usize];
        for c in order(rc.len()) {
            let at = shape_at[c];
            let (_, evs) = shape_of(c);
            let (mut g, mut k) = (at.events as usize, at.items as usize);
            for ev in evs {
                let ev = Event { f: (at.net + i64::from(ev.f)) as u32, node: at.nodes + ev.node, ..ev };
                events[g] = ev;
                match ev.what {
                    1 => {
                        eitems[k] = Item { level: ev.f, record: g as u32, head: false };
                        eitems[k + 1] = Item { level: ev.f + 1, record: g as u32, head: true };
                        k += 2;
                    }
                    2 => {
                        eitems[k] = Item { level: ev.f, record: g as u32, head: false };
                        k += 1;
                    }
                    _ => {}
                }
                g += 1;
            }
        }
        ph.shapes = shapes;
        ph.shape_at = shape_at;
        ph.events = events;
        // P7: the events' items by frame depth.
        let eitems = sort_by_level(eitems, size, order);
        let ec = chunks_of(eitems.len(), size);
        // P8a: each item's frame (the opening event of the level it is in), a segmented last-value of the heads
        // (`p3_run`, `last_merge`, `p8a_write`).
        let ew: Vec<u32> = eitems.iter().flat_map(|x| [x.level, x.record, u32::from(x.head)]).collect();
        let lasts: Vec<[u32; 2]> = each(ec.len(), order, |c| {
            let mut w = [0u32; 2];
            // SAFETY: two words; the chunk's items.
            unsafe { p3_run(&ew, ec[c].0, ec[c].1, w.as_mut_ptr()) };
            w
        });
        let p8a_at = prefix(&lasts, unit2, order, merge2);
        let mut frame_of = vec![NO; eitems.len()];
        let fp = frame_of.as_mut_ptr();
        each(ec.len(), order, |c| {
            // SAFETY: each chunk its own items.
            unsafe { p8a_write(&ew, ec[c].0, ec[c].1, &p8a_at[c], fp) };
        });
        // P8b: each item's frame's children so far and the last one's node (`p8b_run`, `kids_merge`, `p8b_write`).
        let evw: Vec<u32> = ph.events.iter().flat_map(|e| [u32::from(e.what), e.f, e.node, e.nodes, e.start as u32, (e.start >> 32) as u32, e.last as u32, (e.last >> 32) as u32]).collect();
        let kmerge = |a: &[u32; 3], b: &[u32; 3]| {
            let mut w = [0u32; 3];
            // SAFETY: three words each.
            unsafe { kids_merge(a, b, w.as_mut_ptr()) };
            w
        };
        let mut kunit = [0u32; 3];
        // SAFETY: three words.
        unsafe { kids_unit(kunit.as_mut_ptr()) };
        let p8b: Vec<[u32; 3]> = each(ec.len(), order, |c| {
            let mut w = [0u32; 3];
            // SAFETY: three words; the chunk's items.
            unsafe { p8b_run(&ew, &evw, ec[c].0, ec[c].1, w.as_mut_ptr()) };
            w
        });
        let p8b_at = prefix(&p8b, kunit, order, kmerge);
        let mut kw = vec![0u32; 3 * eitems.len()];
        let kp = kw.as_mut_ptr();
        each(ec.len(), order, |c| {
            // SAFETY: each chunk its own items.
            unsafe { p8b_write(&ew, &evw, ec[c].0, ec[c].1, &p8b_at[c], kp) };
        });
        let kids: Vec<Kids> = kw.chunks_exact(3).map(|w| Kids { reset: w[0] != 0, count: w[1], last: w[2] }).collect();
        ph.eitems_w = ew;
        ph.kids_w = kw;
        ph.events_w = evw;
        ph.eitems = eitems;
        ph.frame_of = frame_of;
        ph.kids = kids;
        ph
    }

    /// Chunk `c`'s place at its start: its sum's lane's end (`STEP_REFUSED`, `STEP_ENDS`: none).
    pub fn place(&self, c: usize) -> usize {
        self.at[LANE_W * c + L_END] as usize
    }

    /// Chunk `c`'s records.
    fn cut(&self, c: usize) -> (usize, usize) {
        let a = c * self.size.max(1);
        (a, (a + self.size.max(1)).min(self.n + 1))
    }

    /// Chunk `c` walked from place `p` (Part 1), its levels B's (`b_depth`, `b_rets`): its lane. With `push` (Part
    /// 2a: the chunk's lowest frame depth and pushes, its sum's nodes and pushes; the pushes' room) its frames pushed.
    fn lane(&self, src: &[u8], lx: &crate::tier1::Lexed, toks: &[Token], c: usize, p: u8, push: Option<([u32; 4], *mut u32)>) -> [u32; LANE_W] {
        let (a, b) = self.cut(c);
        let st = &lx.starts[..];
        let mut s = [0u32; LANE_W];
        lane_unit(&mut s, u32::from(p));
        let wd = b_depth(src, st, lx.count, a, &self.b_sums[c]);
        // Deeper than the walk's levels: refused (the serial walk refuses at the bracket that passes them).
        if wd > STEP_DEPTH {
            s[L_END] = u32::from(STEP_REFUSED);
            return s;
        }
        let mut ret = [0u8; DEPTH];
        let low = b_rets(src, st, lx.count, a, &self.b_sums[c], &self.b_outs[c], &self.b_nodes, self.b_outs.len(), c, &self.opens, wd, &mut ret);
        let mut d = Lanes { toks, s, push };
        // SAFETY: `ret` holds the levels from `low` the walk reads; the pushes' room is the caller's.
        let x = unsafe { run_step(src, lx, &mut d, Entry { i: a, e: usize::MAX, depth: wd, st: p }, &mut ret, low, b) };
        let mut s = d.s;
        s[L_END] = u32::from(match x {
            Stop::At(x) if x.i >= b => {
                if x.e != usize::MAX {
                    s[L_E] = x.e as u32;
                }
                x.st
            }
            Stop::Done(Ok(())) => STEP_ENDS,
            _ => STEP_REFUSED,
        });
        s[L_FO] = s[L_NET] - s[L_LOW];
        s
    }

    /// The levels of the frames chunk `c` writes into (1-based): from its lowest frame depth's (its own lane's at its
    /// place) to its start's (its sum's), the root's level 0 none.
    pub fn frame_levels(&self, c: usize) -> core::ops::RangeInclusive<u32> {
        let low = self.part1[LANE_W * STEP_PLACES * c + LANE_W * self.place(c) + L_LOW];
        let fd = self.at[LANE_W * c + L_NET] - D0;
        let need = (D0 + 1 - low).min(fd);
        fd - need + 1..=fd
    }

    /// Chunk `c`'s frames at its start by the frame walk on Part 1's tree (`f_find`), outermost first: those it writes
    /// into (from its lowest frame depth's to the innermost).
    pub fn frames_at(&self, c: usize) -> Vec<Frame> {
        self.frame_levels(c)
            .map(|l| {
                let mut f = [0u32; FRAME_W];
                // SAFETY: `FRAME_W` words.
                let r = unsafe { f_find(&self.part1, self.b_outs.len(), &self.at, &self.frames, c, l, f.as_mut_ptr()) };
                assert_eq!(r, 0, "chunk {c}'s frame {l} found");
                Frame { node: f[0], kids: f[1], last: f[2], start: u64::from(f[3]) | (u64::from(f[4]) << 32) }
            })
            .collect()
    }

    /// Record `r`'s walk depth: its depth less an empty container's closer.
    fn walk_depth(&self, src: &[u8], lx: &crate::tier1::Lexed, r: usize) -> usize {
        (self.depth[r] - i64::from(r < lx.count && empty_close(src, lx, r))).max(0) as usize
    }

    /// The return places of the levels chunk `c` (first record `a`) closes below its start, innermost last (as
    /// `At::ret`), and its walk depth: `known_rets`'s.
    fn rets(&self, src: &[u8], lx: &crate::tier1::Lexed, c: usize, a: usize) -> (Vec<u8>, usize) {
        let dw = &self.depth_w;
        let low = (i64::from(D0) + self.p1[c].m) as u32;
        let mut ret = [0u8; DEPTH];
        let len = known_rets(src, &lx.starts, lx.count, dw, &self.container, low, a, &mut ret);
        let depth = walk_depth_at(src, &lx.starts, lx.count, dw, a);
        let known = if depth > STEP_DEPTH { Vec::new() } else { ret[depth - len..depth].to_vec() };
        (known, depth)
    }

    /// Chunk `(a, b)` walked from place `p` with its levels known: its place past it (or `STEP_REFUSED`,
    /// `STEP_ENDS`). With `events`, each event the walk makes, and the last token's end it leaves where it stops at a
    /// place (none past the file's end: nothing reads it).
    fn walk(&self, src: &[u8], lx: &crate::tier1::Lexed, toks: &[Token], (a, b): (usize, usize), p: u8, events: Option<&mut (Vec<Event>, Option<usize>)>) -> u8 {
        let c = a / self.size.max(1);
        let (known, depth) = self.rets(src, lx, c, a);
        // Deeper than the walk's levels: refused (the serial walk refuses at the bracket that passes them).
        if depth > STEP_DEPTH {
            return STEP_REFUSED;
        }
        let mut ret = [0u8; STEP_DEPTH];
        let base = depth - known.len();
        ret[base..depth].copy_from_slice(&known);
        let en = Entry { i: a, e: usize::MAX, depth, st: p };
        let mut d = Walk { toks, events: Vec::new(), nodes: 0 };
        // SAFETY: `ret` holds the levels below `base` it reads; `d` writes nothing.
        let s = unsafe { run_step(src, lx, &mut d, en, &mut ret, base, b) };
        let (out, e) = match s {
            Stop::At(x) if x.i >= b => (x.st, (x.e != usize::MAX).then_some(x.e)),
            Stop::Done(Ok(())) => (STEP_ENDS, None),
            _ => (STEP_REFUSED, None),
        };
        if let Some(ev) = events {
            *ev = (d.events, e);
        }
        out
    }

    /// Chunk `c`'s state at its start: its place, levels, first node, frames and the node before (P1-P5's sums).
    pub fn at(&self, src: &[u8], lx: &crate::tier1::Lexed, c: usize) -> At {
        let a = c * self.size.max(1);
        let (ret, depth) = self.rets(src, lx, c, a);
        // The frames it closes and the one it writes into (`chunk_frames`).
        let (ew, kw, evw) = (&self.eitems_w, &self.kids_w, &self.events_w);
        let at_w = shape_words(&self.shape_at[c]);
        let low = shape_words(&self.shapes[c])[4];
        let mut fw = vec![0u32; FRAME_W * (STEP_DEPTH + 2)];
        // SAFETY: room for a frame a level the walk holds, and one.
        let nf = unsafe { chunk_frames(ew, ew.len() / 3, &self.frame_of, kw, evw, &at_w, low, fw.as_mut_ptr()) };
        let frames = fw[..FRAME_W * nf].chunks_exact(FRAME_W).map(|f| Frame { node: f[0], kids: f[1], last: f[2], start: u64::from(f[3]) | (u64::from(f[4]) << 32) }).collect();
        let s = self.shape_at[c];
        At { entry: Entry { i: a, e: s.e.unwrap_or(0), depth, st: self.place(c) as u8 }, ret, nodes: s.nodes, end: None, frames, prev_start: s.last_start.unwrap_or(0) }
    }
}

/// `items` stably sorted by level: per 8-bit digit of the level, the chunks' keyed counts (`p2_run`) and their prefix
/// sum (`p2_merge`), the keys' starts (a prefix sum over the keys' totals), each chunk's items scattered from its sum
/// (`p2_write`): the block operators the device runs too.
fn sort_by_level(items: Vec<Item>, size: usize, order: Order<'_>) -> Vec<Item> {
    let mut xs: Vec<u32> = items.iter().flat_map(|x| [x.level, x.record, u32::from(x.head)]).collect();
    let n = items.len();
    for shift in [0u32, 8] {
        let ic = chunks_of(n, size);
        let counts: Vec<[u32; KEYS]> = each(ic.len(), order, |c| {
            let mut k = [0u32; KEYS];
            // SAFETY: `KEYS` words; the chunk's items.
            unsafe { p2_run(&xs, ic[c].0, ic[c].1, shift, k.as_mut_ptr()) };
            k
        });
        let add = |a: &[u32; KEYS], b: &[u32; KEYS]| {
            let mut s = [0u32; KEYS];
            // SAFETY: `KEYS` words each.
            unsafe { p2_merge(a, b, s.as_mut_ptr()) };
            s
        };
        let mut unit = [0u32; KEYS];
        // SAFETY: `KEYS` words.
        unsafe { p2_unit(unit.as_mut_ptr()) };
        let mut at = prefix(&counts, unit, order, add);
        let total = add(&at[ic.len() - 1], &counts[ic.len() - 1]);
        // The keys' starts: a prefix sum over the keys' totals.
        let add1 = |a: &[u32; 1], b: &[u32; 1]| {
            let mut s = [0u32; 1];
            // SAFETY: a word each.
            unsafe { add1_merge(a, b, s.as_mut_ptr()) };
            s
        };
        let keys: Vec<u32> = prefix(&total.map(|t| [t; 1]), [0], order, add1).iter().map(|k| k[0]).collect();
        let mut out = vec![0u32; 3 * n];
        let op = out.as_mut_ptr();
        let ap = at.as_mut_ptr();
        each(ic.len(), order, |c| {
            // SAFETY: each chunk its own sum, and its own items' places (its keys' ranges past its sum).
            unsafe { p2_write(&xs, ic[c].0, ic[c].1, shift, (*ap.add(c)).as_mut_ptr(), &keys, op) };
        });
        xs = out;
    }
    xs.chunks_exact(3).map(|w| Item { level: w[0], record: w[1], head: w[2] != 0 }).collect()
}

/// `src`'s tape into `w` by phases: P1-P5, then each chunk written from its state (P6), twice (each block's side-list
/// entries counted, then written at their ranks). Or the byte it is refused at.
pub fn parse_phases(src: &[u8], lx: &crate::tier1::Lexed, types: &[Vec<u32>], w: &mut Writer, size: usize, order: Order<'_>) -> Result<(), u32> {
    if lx.refused {
        return Err(0);
    }
    if lx.count == 0 {
        return Err(lx.len as u32);
    }
    if lx.count >= MOST_RECORDS {
        return Err(u32::MAX);
    }
    let toks = tokens(src, lx, types, order);
    let ph = Phases::run(src, lx, &toks, size, order);
    let rc = chunks_of(lx.count + 1, size);
    if let Some(c) = ph.refused {
        // The byte: chunk `c` from its place.
        let at = ph.at_place(src, lx, c);
        let mut d = Walk { toks: &toks, events: Vec::new(), nodes: 0 };
        let mut ret = [0u8; STEP_DEPTH];
        let base = at.entry.depth - at.ret.len();
        ret[base..at.entry.depth].copy_from_slice(&at.ret);
        // SAFETY: as `Phases::walk`'s.
        return match unsafe { run_step(src, lx, &mut d, at.entry, &mut ret, base, rc[c].1) } {
            Stop::Done(Err(b)) => Err(b),
            Stop::At(_) | Stop::Read(_) | Stop::Done(Ok(())) => Err(u32::MAX),
        };
    }
    let last = rc.len() - 1;
    let total = Shape::merge(&ph.shape_at[last], &ph.shapes[last]);
    w.reserve_run(1 + lx.count + lx.len, (DEPTH + 1) * 3 + 1);
    w.final_as_written();
    w.make_blocks(total.nodes as usize).map_err(|_| u32::MAX)?;
    let state = w.state_address();
    let ats: Vec<At> = each(rc.len(), order, |c| if ph.place(c) < STEP_PLACES { ph.at(src, lx, c) } else { At::start() });
    // The chunks the walk reaches: those before the file's end.
    let live = |c: usize| ph.place(c) < STEP_PLACES;
    for count in [true, false] {
        for c in order(rc.len()) {
            if !live(c) {
                continue;
            }
            // SAFETY: the state's room is reserved and its blocks made; `ats[c]` is the chunk's state.
            match unsafe { write_step(src, lx, state, &ats[c], rc[c].1, count) } {
                Stop::At(x) if x.i == rc[c].1 => {}
                Stop::Done(Ok(())) if c == last || !live(c + 1) => {}
                _ => return Err(u32::MAX),
            }
        }
    }
    w.end_middle(total.nodes as usize, total.last_start.unwrap_or(0));
    match w.failure() {
        None => Ok(()),
        Some(_) => Err(u32::MAX),
    }
}

impl Phases {
    /// Chunk `c`'s place and levels alone (what a refused chunk is walked from).
    fn at_place(&self, src: &[u8], lx: &crate::tier1::Lexed, c: usize) -> At {
        let a = c * self.size.max(1);
        let (ret, depth) = self.rets(src, lx, c, a);
        At { entry: Entry { i: a, e: 0, depth, st: self.place(c) as u8 }, ret, nodes: 0, end: None, frames: Vec::new(), prev_start: 0 }
    }
}
