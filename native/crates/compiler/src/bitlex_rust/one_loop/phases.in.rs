
// Tier 2 as phases (decision 0726's four functions, version 4). Each phase runs a block operator over fixed-size
// chunks of records, each reading only its chunk, the arrays earlier phases wrote and their sums at its start; returns
// a fixed-size summary; and may write or push into an array at the places its sum gives. One exclusive prefix sum of
// the summaries by the phase's associative merge gives each chunk its sum. Nothing is carried from one chunk to the
// next, nothing forks, no type holds a stack, and nothing is sorted.
//
// - B brackets: each chunk's bracket word (its anti-opens and opens left, merged by cancelling); each chunk's
//   anti-opens' and opens' kinds pushed at its sum's places, a level's kind read by a walk on B's tree.
// - Part 1 lanes: each chunk walked from every split loop's place, its levels B's: a lane a place (its place past
//   it, nodes, frame summary, pushes, last start and token end), merged lane by lane.
// - Part 2a frames: each chunk's sum on Part 1's tree, and from its place the frames it leaves open pushed at the
//   sum's places, a frame read later by a walk on Part 1's tree.
// - Part 2b rows: each chunk from its state (its place, B's levels, its frames by the walk), by `write_step`, once:
//   each side-list entry's row marked in its list's mask, the entry kept by its row.
// - Part 2c side lists: each chunk's nodes' kept entries at their ranks in their lists' masks.

/// A lane's refusal (its walk refused).
pub const STEP_REFUSED: u8 = 255;
/// A lane's end of the file (the root ended before it).
pub const STEP_ENDS: u8 = 254;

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

/// The phases' arrays and sums for one file: what B, Part 1 and Part 2a give, from which each chunk's state is read.
pub struct Phases {
    /// Records `0..=n`, the last the file's end.
    pub n: usize,
    pub size: usize,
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
/// `the_device_programs_numbers_are_the_layouts`), in the layout's order: Part 1's lanes, the blocks' laid bytes (F),
/// 16z's heads and stored bytes, and B's brackets.
pub const T_PART1: u32 = 0;
pub const T_B: u32 = 1;
pub const T_ZH: u32 = 2;
pub const T_Z3: u32 = 3;
pub const T_BR: u32 = 4;
pub const LAY_NT: u32 = 5;

/// The device program's arrays (`UKL_T2_O_*`, the same names and numbers), in the layout's order: what later phases
/// read. Each chunk's sum on Part 1's tree, B's anti-opens' and opens' kinds, the frames pushed, the kept side-list
/// entries (Part 2b's), and 16z's.
pub const O_AT: u32 = 0;
pub const O_ANTI: u32 = 1;
pub const O_OPENS: u32 = 2;
pub const O_FRAMES: u32 = 3;
pub const O_KEPT: u32 = 4;
pub const O_ZR: u32 = 5;
pub const O_ZL: u32 = 6;
pub const O_ZITEMS: u32 = 7;
pub const O_SK1: u32 = 8;
pub const O_SK2: u32 = 9;
pub const O_SV1: u32 = 10;
pub const O_SV2: u32 = 11;
pub const O_SHIST: u32 = 12;
pub const O_SSUMS: u32 = 13;
pub const O_ZREP: u32 = 14;
pub const O_ZSTORED: u32 = 15;
pub const O_ZSTART: u32 = 16;
pub const O_ZKIND: u32 = 17;
pub const LAY_NA: u32 = 18;

/// `t2_layout`'s words: each tree's values and sums (`LAY_TREES + 2t`, `+ 2t + 1`), the pool's room (`2 LAY_NT`),
/// each array's offset (`LAY_ARRAYS + x`), the arrays' room (`LAY_ARRAYS + LAY_NA`), the arrivals' stride, each tree's
/// width (`LAY_WIDTHS + t`).
pub const LAY_TREES: u32 = 0;
pub const LAY_ROOM: u32 = 10;
pub const LAY_ARRAYS: u32 = 11;
pub const LAY_AROOM: u32 = 29;
pub const LAY_MS: u32 = 30;
pub const LAY_WIDTHS: u32 = 31;
/// The pool's words before the trees: the runner's header and the program's.
pub const LAY_HEAD: u32 = 280;

/// A block's kept side-list entries' words (`writer16::kept_at`'s: a u64 a row of each of its four lists of 1024 rows,
/// two words each).
pub const KEPT_WORDS: u32 = 8192;

/// A count the layout sizes by, from what the host gives (`size` records a chunk, `recs` the records' room, `most` the
/// tape's blocks at most): 0 the chunks of records (and the end), 1 the blocks, 2 16z's chunks of pieces, 3 the
/// records and the end, 4 the frames pushed at most (two a record, and the root's), 5 16z's pieces (its sort's rows),
/// 6 the sort's histograms' words, 7 its tiles' sums'.
pub fn lay_count(kind: u32, size: u32, recs: u32, most: u32) -> u32 {
    let zp = 4 * most;
    if kind == 0 {
        return (recs + 1 + size - 1) / size;
    }
    if kind == 1 {
        return most;
    }
    if kind == 2 {
        return (zp + size - 1) / size;
    }
    if kind == 3 {
        return recs + 1;
    }
    if kind == 4 {
        return 2 * (recs + 1) + 2;
    }
    if kind == 5 {
        return zp;
    }
    if kind == 6 {
        return 256 * ((zp + 1023) / 1024) + 1;
    }
    1024 + 1
}

/// Tree `t`'s leaves (`lay_count`'s kind): the chunks of records, the blocks or 16z's chunks.
pub fn lay_leaves(t: u32) -> u32 {
    if t == T_B {
        return 1;
    }
    if t == T_ZH || t == T_Z3 {
        return 2;
    }
    0
}

/// Tree `t`'s width: its record's words.
pub fn lay_width(t: u32) -> u32 {
    if t == T_PART1 {
        return (LANE_W * STEP_PLACES) as u32;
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
    let mut kind = 5;
    let mut w = 1;
    if x == O_AT {
        kind = 0;
        w = LANE_W as u32;
    } else if x == O_ANTI || x == O_OPENS {
        kind = 3;
    } else if x == O_FRAMES {
        kind = 4;
        w = FRAME_W as u32;
    } else if x == O_KEPT {
        kind = 1;
        w = KEPT_WORDS;
    } else if x == O_ZITEMS {
        w = 3;
    } else if x == O_SK1 || x == O_SK2 {
        w = 2;
    } else if x == O_SHIST {
        kind = 6;
    } else if x == O_SSUMS {
        kind = 7;
    }
    w * lay_count(kind, size, recs, most)
}

/// The device program's layout (`<ukl/t2_phases.h>`), word `k` of it (`LAY_*`): a pure function of what the run is
/// given (`size` records a chunk, `recs` the records' room, `most` the tape's blocks at most), which every phase
/// computes where it reads it and the host sizes its buffers by. Nothing lays it out before the phases. Each tree at
/// its leaves' bound, `w` words a node: its nodes (each level half the one below, rounded up), then two sum records a
/// leaf; each array at its bound, the kept entries' and the sort's 64-bit words at even words.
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
        if x == O_KEPT || x == O_SK1 {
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

/// A writer frame's words (`<ukl/writer_mid.h>`'s): its node, its children so far, its last child (`NONE`: none), its
/// start's low and high words.
pub const FRAME_W: usize = 5;

/// The return place of a level of kind `k` (`STEP_CONT`'s, as the printer's table).
pub fn step_cont(k: usize) -> u32 {
    step_cont_t(k)
}

/// `STEP_CONT`'s entry `k` (the printer prints the table as this function).
fn step_cont_t(k: usize) -> u32 {
    u32::from(STEP_CONT[k])
}


impl Phases {
    /// B, Part 1 and Part 2a over `src`'s records in chunks of `size`, each phase's chunks in `order`'s order.
    pub fn run(src: &[u8], lx: &crate::tier1::Lexed, toks: &[Token], size: usize, order: Order<'_>) -> Phases {
        let n = lx.count;
        let rc = chunks_of(n + 1, size);
        let st = &lx.starts[..];
        let mut ph = Phases { n, size, b_outs: Vec::new(), b_sums: Vec::new(), b_nodes: Vec::new(), anti: Vec::new(), opens: Vec::new(), part1: Vec::new(), at: Vec::new(), frames: Vec::new(), refused: None };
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
        let lanes: Vec<[[u32; LANE_W]; STEP_PLACES]> = each(rc.len(), order, |c| core::array::from_fn(|p| ph.lane(src, lx, toks, c, p as u8, None).0));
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
        ph
    }

    /// The chunks.
    pub fn chunks(&self) -> usize {
        (self.n + 1).div_ceil(self.size.max(1))
    }

    /// Chunk `c`'s place at its start: its sum's lane's end (`STEP_REFUSED`, `STEP_ENDS`: none).
    pub fn place(&self, c: usize) -> usize {
        self.at[LANE_W * c + L_END] as usize
    }

    /// The file's lane from its first place: its nodes, its last node's start (Part 1's root's).
    pub fn total(&self) -> [u32; LANE_W] {
        let mut t = [0u32; LANE_W];
        part1_lane(&self.part1, self.part1.len() / (LANE_W * STEP_PLACES) - 1, 0, &mut t);
        t
    }

    /// Chunk `c`'s records.
    fn cut(&self, c: usize) -> (usize, usize) {
        let a = c * self.size.max(1);
        (a, (a + self.size.max(1)).min(self.n + 1))
    }

    /// Chunk `c`'s levels from B: its walk depth, the lowest level it reads and the levels' return places
    /// (`b_depth`, `b_rets`); none deeper than the walk's levels.
    fn levels(&self, src: &[u8], lx: &crate::tier1::Lexed, c: usize) -> Option<(usize, usize, [u8; DEPTH])> {
        let (a, _) = self.cut(c);
        let st = &lx.starts[..];
        let wd = b_depth(src, st, lx.count, a, &self.b_sums[c]);
        if wd > STEP_DEPTH {
            return None;
        }
        let mut ret = [0u8; DEPTH];
        let low = b_rets(src, st, lx.count, a, &self.b_sums[c], &self.b_outs[c], &self.b_nodes, self.b_outs.len(), c, &self.opens, wd, &mut ret);
        Some((wd, low, ret))
    }

    /// Chunk `c` walked from place `p` (Part 1), its levels B's: its lane, and where the walk stopped (none deeper
    /// than its levels: refused, as the serial walk refuses at the bracket that passes them). With `push` (Part 2a: the
    /// chunk's lowest frame depth and pushes, its sum's nodes and pushes; the pushes' room) its frames pushed.
    fn lane(&self, src: &[u8], lx: &crate::tier1::Lexed, toks: &[Token], c: usize, p: u8, push: Option<([u32; 4], *mut u32)>) -> ([u32; LANE_W], Option<Stop>) {
        let (a, b) = self.cut(c);
        let mut s = [0u32; LANE_W];
        lane_unit(&mut s, u32::from(p));
        let Some((wd, low, mut ret)) = self.levels(src, lx, c) else {
            s[L_END] = u32::from(STEP_REFUSED);
            return (s, None);
        };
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
        (s, Some(x))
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

    /// Chunk `c`'s state at its start (a live chunk's: its place is one), what Part 2b writes it from: its place and
    /// levels (B's), its first node, the start before it and its last token's end (its sum on Part 1's tree), and its
    /// frames (the frame walk's on Part 2a's pushes).
    pub fn at(&self, src: &[u8], lx: &crate::tier1::Lexed, c: usize) -> At {
        let (a, _) = self.cut(c);
        let s = &self.at[LANE_W * c..LANE_W * (c + 1)];
        let (wd, low, ret) = self.levels(src, lx, c).expect("a live chunk's levels within the walk's");
        let e = if s[L_E] != NONE { s[L_E] as usize } else { 0 };
        let prev_start = if s[L_START] != NONE { u64::from(s[L_START]) } else { 0 };
        At { entry: Entry { i: a, e, depth: wd, st: self.place(c) as u8 }, ret: ret[low..wd].to_vec(), nodes: s[L_NODES], end: None, frames: self.frames_at(c), prev_start }
    }

    /// The byte the file is refused at, from the first chunk refused at its place (`refused`): its walk's.
    pub fn refusal(&self, src: &[u8], lx: &crate::tier1::Lexed, toks: &[Token], c: usize) -> u32 {
        match self.lane(src, lx, toks, c, self.place(c) as u8, None).1 {
            Some(Stop::Done(Err(b))) => b,
            _ => u32::MAX,
        }
    }
}

/// `src`'s tape into `w` by phases: B, Part 1 and Part 2a; then Part 2b, each chunk's rows written once from its
/// state, its side-list entries marked in their lists' masks and kept by row; then Part 2c, each chunk's nodes' kept
/// entries placed at their ranks. Or the byte it is refused at.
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
    if let Some(c) = ph.refused {
        return Err(ph.refusal(src, lx, &toks, c));
    }
    let rc = chunks_of(lx.count + 1, size);
    let last = rc.len() - 1;
    let total = ph.total();
    let nodes = total[L_NODES] as usize;
    w.reserve_run(1 + lx.count + lx.len, (DEPTH + 1) * 3 + 1);
    w.final_as_written();
    w.make_blocks(nodes).map_err(|_| u32::MAX)?;
    let state = w.state_address();
    // The chunks the walk reaches: those before the file's end.
    let live = |c: usize| ph.place(c) < STEP_PLACES;
    let ats: Vec<At> = each(rc.len(), order, |c| if live(c) { ph.at(src, lx, c) } else { At::start() });
    // The kept entries' room: a value a row of each side list of each block (`writer16::kept_at`). Part 2b writes only
    // the rows it marks, and Part 2c reads only those.
    let z = rerail_tape_format::writer16::Z as usize;
    let mut kept: Vec<u64> = Vec::with_capacity(rerail_tape_format::writer16::KEPT_LISTS * z * nodes.div_ceil(z).max(1));
    let kp = kept.as_mut_ptr();
    for c in order(rc.len()) {
        if !live(c) {
            continue;
        }
        // SAFETY: the state's room is reserved and its blocks made; `ats[c]` is the chunk's state; `kept` has room
        // for every block's rows.
        match unsafe { write_step(src, lx, state, &ats[c], rc[c].1, kp) } {
            Stop::At(x) if x.i == rc[c].1 => {}
            Stop::Done(Ok(())) if c == last || !live(c + 1) => {}
            _ => return Err(u32::MAX),
        }
    }
    // Part 2c: each chunk's nodes (from its first to the next chunk's).
    for c in order(rc.len()) {
        let from = (ph.at[LANE_W * c + L_NODES] as usize).min(nodes);
        let to = if c < last { (ph.at[LANE_W * (c + 1) + L_NODES] as usize).min(nodes) } else { nodes };
        // SAFETY: every chunk's entries are kept; each chunk places its own nodes'.
        unsafe { w.place_kept(kp, from, to) };
    }
    w.end_middle(nodes, if total[L_START] != NONE { u64::from(total[L_START]) } else { 0 });
    match w.failure() {
        None => Ok(()),
        Some(_) => Err(u32::MAX),
    }
}
