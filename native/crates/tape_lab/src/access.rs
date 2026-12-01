//! The accessors: each a pattern the engine reads a tape by (the page "Tape access library" names its sites), written
//! once over the `Tape` trait, `DocIndex` and the lines' reads, and compiled for each format (`acc!`). Each returns a
//! fold of what it read (the same in every format) and how many units it read (nodes, or calls).

use rerail_tape_format::doc_index::DocIndex;
use rerail_tape_format::f16::{F16, F16Z, Z, g17::F17};
use rerail_reads::ids::{Numbering, Run, ITEMS, NONE as NUM_NONE, SAMPLE, WORDS};
use rerail_tape_format::tape::Tape;

/// A document as an accessor reads it.
pub struct Ctx<'a, T: Tape> {
    pub t: &'a T,
    pub ix: DocIndex<'a>,
    /// The newline index, from its first byte (its count first).
    pub lines: &'a [u8],
    pub src: &'a [u8],
    /// Ids in a fixed pseudo-random order, as many as the nodes: the point reads' and navigations' nodes.
    pub random: Vec<u32>,
    /// The strings a text prefilter asks for: a few of the document's own leaf texts, and two it lacks (made before the
    /// clock starts).
    pub probes: Vec<Vec<u8>>,
    /// The newlines before each `NL_SAMPLE`-th byte of the source: the text-based line reads' only index (made before
    /// the clock starts).
    pub nl: Vec<u32>,
    /// A rank index of the named nodes (item 0), in the numbering's layout (`rerail_reads::ids::Numbering`), built
    /// before the clock starts as a projection's is: the id → node reads' (`num_*`).
    pub num: Num,
    /// The codes of the field children hold most often (`field(p, f, c)`'s set: `nav_field_child`), made before the
    /// clock starts.
    pub field: rerail_tape_format::tape::CodeSetBuf,
}

/// A numbering of the document's named nodes: its descriptor (boxed, its runs relative to their own address) and the
/// groups and samples it names.
pub struct Num {
    pub d: Box<Numbering>,
    _groups: Vec<[u64; WORDS as usize]>,
    _samples: Vec<u32>,
    /// Numbers in a fixed pseudo-random order (as many as the nodes), and the same ascending.
    pub random: Vec<u32>,
    pub ascending: Vec<u32>,
    /// `random`'s nodes: the ids a join holds where ids are preorder (0724), made before the clock starts.
    pub nodes: Vec<u32>,
}

impl Num {
    fn of<T: Tape>(t: &T, ix: &DocIndex<'_>, random: &[u32]) -> Num {
        let n = t.len();
        let mut groups = vec![[0u64; WORDS as usize]; n.div_ceil(64).max(1)];
        let mut samples = Vec::new();
        let mut count = 0u32;
        for (g, group) in groups.iter_mut().enumerate() {
            group[ITEMS as usize] = u64::from(count);
            for i in g * 64..((g + 1) * 64).min(n) {
                if ix.named(t.code(i)) {
                    if count % SAMPLE == 0 {
                        samples.push(g as u32);
                    }
                    group[0] |= 1 << (i % 64);
                    count += 1;
                }
            }
        }
        let mut d = Box::new(Numbering::default());
        d.count[0] = count;
        // SAFETY: the runs name the vectors this `Num` holds, whose buffers stay where they are.
        unsafe {
            Run::set(&raw mut d.groups, groups.as_ptr(), groups.len());
            Run::set(&raw mut d.samples[0], samples.as_ptr(), samples.len());
        }
        let random: Vec<u32> = random.iter().map(|&x| if count == 0 { 0 } else { x % count }).collect();
        let mut ascending = random.clone();
        ascending.sort_unstable();
        // SAFETY: the runs were just set to the vectors moved into the `Num` below (their buffers do not move).
        let nodes = random.iter().map(|&r| if count == 0 { 0 } else { unsafe { d.select(0, r) } }).collect();
        Num { d, _groups: groups, _samples: samples, random, ascending, nodes }
    }
    fn count(&self) -> u32 {
        self.d.count[0]
    }
}

impl<'a, T: Tape> Ctx<'a, T> {
    pub fn new(t: &'a T, aux: &'a [u8], lines: &'a [u8], src: &'a [u8]) -> Self {
        let ix = DocIndex::read(aux).expect("a document's index");
        let n = t.len() as u32;
        let mut x = 0x9e37_79b9_7f4a_7c15u64 ^ u64::from(n);
        let random: Vec<u32> = (0..n)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                (x % u64::from(n.max(1))) as u32
            })
            .collect();
        let num = Num::of(t, &ix, &random);
        let mut nl = vec![0u32];
        for chunk in src.chunks(NL_SAMPLE) {
            let last = *nl.last().unwrap();
            nl.push(last + chunk.iter().filter(|&&b| b == b'\n').count() as u32);
        }
        let field = {
            let table = t.table();
            let mut count = std::collections::HashMap::<u16, usize>::new();
            (0..n as usize).map(|i| table.kind_field(t.code(i)).1).filter(|&f| f != 0).for_each(|f| *count.entry(f).or_default() += 1);
            let f = count.into_iter().max_by_key(|&(f, k)| (k, f)).map_or(u16::MAX, |(f, _)| f);
            table.set(|e| e.field == f)
        };
        let mut c = Ctx { t, ix, lines, src, random, probes: Vec::new(), num, nl, field };
        c.probes = probes(&c);
        c
    }
    fn n(&self) -> usize {
        self.t.len()
    }
}

fn mix(h: u64, v: u64) -> u64 {
    (h ^ v).wrapping_mul(0x0100_0000_01b3)
}

/// An accessor, compiled for each format.
pub struct Accessor {
    pub name: &'static str,
    pub r16: fn(&Ctx<'_, F16<'_>>) -> (u64, u64),
    pub r16z: fn(&Ctx<'_, F16Z<'_>>) -> (u64, u64),
    pub r17: fn(&Ctx<'_, F17<'_>>) -> (u64, u64),
}

macro_rules! acc {
    ($($name:ident),* $(,)?) => {
        pub const ACCESSORS: &[Accessor] = &[$(Accessor { name: stringify!($name), r16: |c| $name(c), r16z: |c| $name(c), r17: |c| $name(c) }),*];
    };
}

acc!(
    scan_kinds, scan_kfe, scan_parents, scan_spans, scan_columns, scan_index_image, scan_leaf_texts, scan_closure,
    kinds_by_presence, kinds_by_scan, kinds_by_rare, counts_by_index, counts_by_scan,
    point_kind, point_span, point_size, point_text, point_line, point_line_only, point_end_line, point_line_text,
    nav_parent, nav_ancestors, nav_children, nav_field_child, nav_next_sibling, nav_place, nav_place_walk, nav_nth_child,
    nav_nth_child_walk, nav_implied_after, nav_structural_key,
    term_atoms, term_atoms_hash, may_have_text_index, may_have_text_source, line_of, line_of_text, line_text,
    kind_by_entry, kind_by_kind_field, kinds_by_postings, text_eq_scan, text_eq_by_term, text_eq_by_start,
    gaps_per_child, gaps_per_parent, scope_walk_up, scope_one_pass, depth_climb, depth_carried,
    parent_cache, parent_cache_build, line_point_in_order, line_cursor, place_cache, children_parent_hop,
    num_build, num_is, num_rank, num_select, num_select_near, num_walk_select, num_walk_nodes, id_span_rank,
    id_span_preorder, id_place_rank, id_place_preorder,
);

// ---- A. whole-document scans in preorder ----------------------------------------------------------------------------

/// Every node's kind, in order (prefilter, search index, anchors, matcher memo).
fn scan_kinds<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let table = c.t.table();
    let mut h = 0;
    for i in 0..c.n() {
        h = mix(h, u64::from(table.kind_field(c.t.code(i)).0));
    }
    (h, c.n() as u64)
}

/// Kind, field and flags (named) of every node (the transducer's index: kind and field postings, flags column).
fn scan_kfe<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let table = c.t.table();
    let mut h = 0;
    for i in 0..c.n() {
        let code = c.t.code(i);
        let (k, f, fl) = table.kind_field(code);
        h = mix(h, u64::from(k) | u64::from(f) << 16 | u64::from(fl) << 32 | u64::from(c.ix.named(code)) << 40);
    }
    (h, c.n() as u64)
}

/// Each node's parent from the subtrees open around it (`transducer_parents`).
fn scan_parents<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let mut open: Vec<(u32, usize)> = Vec::new();
    let mut h = 0;
    for i in 0..c.n() {
        while open.last().is_some_and(|&(_, end)| end <= i) {
            open.pop();
        }
        h = mix(h, open.last().map_or(u64::MAX, |&(p, _)| u64::from(p)));
        open.push((i as u32, c.t.subtree_end(i)));
    }
    (h, c.n() as u64)
}

/// Every node's start and end, by the cursor's steps (`start_next`, `end_with_start`).
fn scan_spans<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let (mut h, mut prev) = (0, 0);
    for i in 0..c.n() {
        let s = c.t.start_next(i, prev);
        let e = c.t.end_with_start(i, s);
        prev = s;
        h = mix(h, s << 32 | e);
    }
    (h, c.n() as u64)
}

/// The relational copy (`Columns::build`): parent, subtree end, kind, field, start, end and flags of every node.
fn scan_columns<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let table = c.t.table();
    let mut open: Vec<(u32, usize)> = Vec::new();
    let mut h = 0;
    for i in 0..c.n() {
        while open.last().is_some_and(|&(_, end)| end <= i) {
            open.pop();
        }
        let parent = open.last().map_or(u64::MAX, |&(p, _)| u64::from(p));
        let (code, end) = c.t.code_and_end(i);
        let (s, e) = c.t.span(i);
        let (k, f, fl) = table.kind_field(code);
        h = mix(mix(mix(h, parent), end as u64), u64::from(k) | u64::from(f) << 16 | u64::from(fl) << 32);
        h = mix(h, s << 32 | e);
        open.push((i as u32, end));
    }
    (h, c.n() as u64)
}

/// The anchors' index image (`index_of`): each node's code and subtree end, its span, and whether it is the first child
/// in its field among its parent's children.
fn scan_index_image<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let table = c.t.table();
    let mut open: Vec<(usize, u64)> = Vec::new();
    let mut h = 0;
    for i in 0..c.n() {
        while open.last().is_some_and(|&(end, _)| end <= i) {
            open.pop();
        }
        let (code, end) = c.t.code_and_end(i);
        let field = table.kind_field(code).1;
        let first = match open.last_mut() {
            Some((_, filled)) if field != 0 && field < 64 => {
                let first = *filled & 1 << field == 0;
                *filled |= 1 << field;
                first
            }
            _ => true,
        };
        let (s, e) = c.t.span(i);
        h = mix(mix(h, u64::from(code) | (end as u64) << 32), s << 33 | e << 1 | u64::from(first));
        open.push((end, 0));
    }
    (h, c.n() as u64)
}

/// Every leaf's text, and whether a node has a named child (the anchors' values image, the prefilter's values).
fn scan_leaf_texts<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let mut h = 0;
    for i in 0..c.n() {
        let end = c.t.subtree_end(i);
        if end == i + 1 {
            let (s, e) = c.t.span(i);
            for &b in &c.src[s as usize..e as usize] {
                h = mix(h, u64::from(b));
            }
        } else {
            let mut child = i + 1;
            let mut interior = false;
            while child < end {
                if c.ix.named(c.t.code(child)) {
                    interior = true;
                    break;
                }
                child = c.t.subtree_end(child);
            }
            h = mix(h, u64::from(interior));
        }
    }
    (h, c.n() as u64)
}

/// The transducer's descendant closure: every ancestor of a node of the set's kinds (here: the leaves), marked in one
/// preorder pass, an ancestor's own ancestors left once it is marked.
fn scan_closure<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let n = c.n();
    let mut bits = vec![0u64; n.div_ceil(64)];
    let mut open: Vec<(u32, usize)> = Vec::new();
    for i in 0..n {
        while open.last().is_some_and(|&(_, end)| end <= i) {
            open.pop();
        }
        let end = c.t.subtree_end(i);
        if end == i + 1 && !c.ix.named(c.t.code(i)) {
            for &(a, _) in open.iter().rev() {
                if bits[a as usize / 64] >> (a % 64) & 1 != 0 {
                    break;
                }
                bits[a as usize / 64] |= 1 << (a % 64);
            }
        }
        open.push((i as u32, end));
    }
    (bits.iter().fold(0, |h, &w| mix(h, w)), n as u64)
}

// ---- B. selection by kind -------------------------------------------------------------------------------------------

/// The document's rarest few codes (from its counts): the codes a selection asks for.
fn rare_codes<T: Tape>(c: &Ctx<'_, T>) -> Vec<u32> {
    let mut counts: Vec<(u32, u32)> = c.ix.counts().collect();
    counts.sort_by_key(|&(code, n)| (n, code));
    counts.into_iter().take(3).map(|(code, _)| code).collect()
}

/// The nodes of a few rare codes, reading only the blocks the presence admits (`transducer_nodes_of_kinds`).
fn kinds_by_presence<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let codes = rare_codes(c);
    let table = c.t.table();
    let kinds: Vec<u16> = codes.iter().map(|&code| table.kind_field(code).0).collect();
    let mut h = 0;
    for b in 0..c.n().div_ceil(Z) {
        if !kinds.iter().any(|&k| c.t.has_kind(b as u32, k)) {
            continue;
        }
        for i in b * Z..((b + 1) * Z).min(c.n()) {
            if codes.contains(&c.t.code(i)) {
                h = mix(h, i as u64);
            }
        }
    }
    (h, c.n() as u64)
}

/// The same nodes by a scan of every node's code.
fn kinds_by_scan<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let codes = rare_codes(c);
    let mut h = 0;
    for i in 0..c.n() {
        if codes.contains(&c.t.code(i)) {
            h = mix(h, i as u64);
        }
    }
    (h, c.n() as u64)
}

/// The same nodes from the index's RARE lists, where it lists them, else a scan.
fn kinds_by_rare<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let codes = rare_codes(c);
    let mut found: Vec<u32> = Vec::new();
    for &code in &codes {
        match c.ix.listed(code) {
            Some(nodes) => found.extend(nodes),
            None => found.extend((0..c.n() as u32).filter(|&i| c.t.code(i as usize) == code)),
        }
    }
    found.sort_unstable();
    (found.iter().fold(0, |h, &i| mix(h, u64::from(i))), c.n() as u64)
}

/// Each code's count and whether every named node has a named parent, from the index (projection sizing).
fn counts_by_index<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let h = c.ix.counts().fold(u64::from(c.ix.named_all_rooted()), |h, (code, n)| mix(h, u64::from(code) << 32 | u64::from(n)));
    (h, 1)
}

/// The same by a scan of the codes and the parents.
fn counts_by_scan<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let mut counts: rustc_hash::FxHashMap<u32, u32> = Default::default();
    let mut rooted = true;
    let mut open: Vec<(u32, usize)> = Vec::new();
    for i in 0..c.n() {
        while open.last().is_some_and(|&(_, end)| end <= i) {
            open.pop();
        }
        let (code, end) = c.t.code_and_end(i);
        *counts.entry(code).or_default() += 1;
        if c.ix.named(code) && i > 0 && !open.last().is_some_and(|&(p, _)| c.ix.named(p)) {
            rooted = false;
        }
        open.push((code, end));
    }
    let mut counts: Vec<(u32, u32)> = counts.into_iter().collect();
    counts.sort_unstable();
    (counts.into_iter().fold(u64::from(rooted), |h, (code, n)| mix(h, u64::from(code) << 32 | u64::from(n))), 1)
}

// ---- C. point reads by node id --------------------------------------------------------------------------------------

fn point_kind<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let table = c.t.table();
    let h = c.random.iter().fold(0, |h, &i| mix(h, u64::from(table.kind_field(c.t.code(i as usize)).0)));
    (h, c.random.len() as u64)
}

fn point_span<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let h = c.random.iter().fold(0, |h, &i| {
        let (s, e) = c.t.span(i as usize);
        mix(h, s << 32 | e)
    });
    (h, c.random.len() as u64)
}

fn point_size<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let h = c.random.iter().fold(0, |h, &i| mix(h, c.t.subtree_end(i as usize) as u64));
    (h, c.random.len() as u64)
}

/// A node's text (its first 16 bytes folded: a reader takes the slice).
fn point_text<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let h = c.random.iter().fold(0, |h, &i| {
        let (s, e) = c.t.span(i as usize);
        c.src[s as usize..(e as usize).min(s as usize + 16)].iter().fold(h, |h, &b| mix(h, u64::from(b)))
    });
    (h, c.random.len() as u64)
}

/// A node's line and column.
fn point_line<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let h = c.random.iter().fold(0, |h, &i| {
        let s = c.t.start(i as usize) as u32;
        let line = c.t.held_line(i as usize).unwrap_or_else(|| rerail_reads::lines::line(c.lines, s));
        let col = s - rerail_reads::lines::start(c.lines, line);
        mix(h, u64::from(line) << 32 | u64::from(col))
    });
    (h, c.random.len() as u64)
}

/// A node's start's line alone (`line(n, l)`): held where the format holds it, else the newline index.
fn point_line_only<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let h = c.random.iter().fold(0, |h, &i| {
        let line = c.t.held_line(i as usize).unwrap_or_else(|| rerail_reads::lines::line(c.lines, c.t.start(i as usize) as u32));
        mix(h, u64::from(line))
    });
    (h, c.random.len() as u64)
}

/// A node's end's line (`end_line(n, l)`): held where the format holds it, else the newline index.
fn point_end_line<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let h = c.random.iter().fold(0, |h, &i| {
        let line = c.t.held_end_line(i as usize).unwrap_or_else(|| rerail_reads::lines::line(c.lines, c.t.end(i as usize) as u32));
        mix(h, u64::from(line))
    });
    (h, c.random.len() as u64)
}

/// Bytes a newline sample covers.
const NL_SAMPLE: usize = 512;

/// The newlines in `b`: 16 bytes a step (NEON), the rest one at a time.
#[inline(always)]
fn newlines(b: &[u8]) -> u32 {
    let mut n = 0u32;
    let mut chunks = b.chunks_exact(16);
    #[cfg(target_arch = "aarch64")]
    // SAFETY: NEON is the target's baseline; each load is a chunk's 16 bytes. At most 32 steps a sample: no lane
    // carries.
    unsafe {
        use core::arch::aarch64::*;
        let nlv = vdupq_n_u8(b'\n');
        let mut acc = vdupq_n_u8(0);
        let mut k = 0;
        for c in chunks.by_ref() {
            acc = vsubq_u8(acc, vceqq_u8(vld1q_u8(c.as_ptr()), nlv));
            k += 1;
            if k == 255 {
                n += u32::from(vaddlvq_u8(acc));
                acc = vdupq_n_u8(0);
                k = 0;
            }
        }
        n += u32::from(vaddlvq_u8(acc));
    }
    #[cfg(not(target_arch = "aarch64"))]
    for c in chunks.by_ref() {
        n += c.iter().filter(|&&x| x == b'\n').count() as u32;
    }
    n + chunks.remainder().iter().filter(|&&x| x == b'\n').count() as u32
}

/// Byte `x`'s line and column by the source's text: its sample's newline count and the newlines after it to `x`;
/// its line's start the last newline before it (`memrchr`).
#[inline(always)]
fn line_col_text<T: Tape>(c: &Ctx<'_, T>, x: usize) -> (u32, u32) {
    let k = x / NL_SAMPLE;
    let line = c.nl[k] + newlines(&c.src[k * NL_SAMPLE..x]);
    let from = memchr::memrchr(b'\n', &c.src[..x]).map_or(0, |p| p + 1);
    (line, (x - from) as u32)
}

/// `point_line` by the source's text (`line_col_text`), no newline index.
fn point_line_text<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let h = c.random.iter().fold(0, |h, &i| {
        let (line, col) = line_col_text(c, c.t.start(i as usize) as usize);
        mix(h, u64::from(line) << 32 | u64::from(col))
    });
    (h, c.random.len() as u64)
}

/// `line_of` by the source's text: the sample and a count, no column.
fn line_of_text<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let len = c.src.len().max(1) as u32;
    let h = c.random.iter().fold(0, |h, &i| {
        let x = (i.wrapping_mul(2_654_435_761) % len) as usize;
        let k = x / NL_SAMPLE;
        mix(h, u64::from(c.nl[k] + newlines(&c.src[k * NL_SAMPLE..x])))
    });
    (h, c.random.len() as u64)
}

// ---- D. navigation --------------------------------------------------------------------------------------------------

fn nav_parent<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let h = c.random.iter().fold(0, |h, &i| mix(h, c.t.parent(i as usize).map_or(u64::MAX, |p| p as u64)));
    (h, c.random.len() as u64)
}

/// The chain of parents to the root (the matcher's `inside`, `view_depth`): units are the steps.
fn nav_ancestors<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let (mut h, mut steps) = (0, 0);
    for &i in c.random.iter().take(c.random.len() / 4 + 1) {
        let mut x = i as usize;
        while let Some(p) = c.t.parent(x) {
            h = mix(h, p as u64);
            steps += 1;
            x = p;
        }
    }
    (h, steps.max(1))
}

/// Every inner node's children, in order: units are the children.
fn nav_children<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let (mut h, mut units) = (0, 0);
    for &i in &c.random {
        let i = i as usize;
        let end = c.t.subtree_end(i);
        let mut child = c.t.first_child(i);
        while let Some(x) = child {
            h = mix(h, x as u64);
            units += 1;
            child = c.t.next_sibling(x, end);
        }
    }
    (h, units.max(1))
}

/// A node's first child with the most common field (`field(p, f, c)`): units are the queries.
fn nav_field_child<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let set = c.field.view();
    let h = c.random.iter().fold(0, |h, &p| mix(h, c.t.child_in(p as usize, &set).map_or(u64::MAX, |x| x as u64)));
    (h, c.random.len() as u64)
}

/// The next named sibling (`transducer_next_sibling`).
fn nav_next_sibling<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let h = c.random.iter().fold(0, |h, &i| {
        let next = c.t.parent(i as usize).and_then(|p| {
            let end = c.t.subtree_end(p);
            let mut next = c.t.next_sibling(i as usize, end);
            while let Some(x) = next {
                if c.ix.named(c.t.code(x)) {
                    return Some(x);
                }
                next = c.t.next_sibling(x, end);
            }
            None
        });
        mix(h, next.map_or(u64::MAX, |x| x as u64))
    });
    (h, c.random.len() as u64)
}

/// The named nodes of `random`.
fn named_random<'a, T: Tape>(c: &'a Ctx<'a, T>) -> impl Iterator<Item = u32> + 'a {
    c.random.iter().copied().filter(|&i| c.ix.named(c.t.code(i as usize)))
}

/// A named node's place among its parent's named children, by the index's SIBLINGS.
fn nav_place<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let (mut h, mut units) = (0, 0);
    for i in named_random(c) {
        h = mix(h, u64::from(c.ix.place(c.t, i)));
        units += 1;
    }
    (h, units.max(1))
}

/// The same by walking the parent's children from its first, with no SIBLINGS.
fn nav_place_walk<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let (mut h, mut units) = (0, 0);
    for i in named_random(c) {
        let place = match c.t.parent(i as usize) {
            None => 0,
            Some(p) => {
                let end = c.t.subtree_end(p);
                let (mut child, mut k) = (c.t.first_child(p), 0);
                while let Some(x) = child {
                    if x == i as usize {
                        break;
                    }
                    k += u32::from(c.ix.named(c.t.code(x)));
                    child = c.t.next_sibling(x, end);
                }
                k
            }
        };
        h = mix(h, u64::from(place));
        units += 1;
    }
    (h, units.max(1))
}

/// A parent's i-th named child, by the index (i its middle named child's place).
fn nav_nth_child<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let (mut h, mut units) = (0, 0);
    for &p in &c.random {
        if c.t.subtree_end(p as usize) == p as usize + 1 {
            continue;
        }
        for k in [0, 3, 9] {
            h = mix(h, c.ix.child(c.t, p, k).map_or(u64::MAX, u64::from));
            units += 1;
        }
    }
    (h, units.max(1))
}

/// The same by walking the children.
fn nav_nth_child_walk<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let (mut h, mut units) = (0, 0);
    for &p in &c.random {
        let p = p as usize;
        let end = c.t.subtree_end(p);
        if end == p + 1 {
            continue;
        }
        for k in [0u32, 3, 9] {
            let (mut child, mut seen, mut found) = (c.t.first_child(p), 0, None);
            while let Some(x) = child {
                if c.ix.named(c.t.code(x)) {
                    if seen == k {
                        found = Some(x as u32);
                        break;
                    }
                    seen += 1;
                }
                child = c.t.next_sibling(x, end);
            }
            h = mix(h, found.map_or(u64::MAX, u64::from));
            units += 1;
        }
    }
    (h, units.max(1))
}

/// The tokens the tape leaves out after each child: the bytes between it and the next (or its parent's end).
fn nav_implied_after<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let (mut h, mut units) = (0, 0);
    for &p in c.random.iter().take(c.random.len() / 4 + 1) {
        let p = p as usize;
        let end = c.t.subtree_end(p);
        let mut child = c.t.first_child(p);
        while let Some(x) = child {
            let next = c.t.next_sibling(x, end);
            let from = c.t.end(x) as usize;
            let to = next.map_or(c.t.end(p), |y| c.t.start(y)) as usize;
            h = c.src[from..to.max(from)].iter().take(8).fold(h, |h, &b| mix(h, u64::from(b)));
            units += 1;
            child = next;
        }
    }
    (h, units.max(1))
}

/// A subtree's kinds and shape (ast-grep's repeated captures), for subtrees up to 256 nodes: units are the nodes.
fn nav_structural_key<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    fn key<T: Tape>(t: &T, i: usize, h: &mut u64, units: &mut u64) {
        *h = mix(*h, u64::from(t.code(i)));
        *units += 1;
        let end = t.subtree_end(i);
        let mut child = t.first_child(i);
        while let Some(x) = child {
            key(t, x, h, units);
            child = t.next_sibling(x, end);
        }
    }
    let (mut h, mut units) = (0, 0);
    for &i in c.random.iter().take(c.random.len() / 16 + 1) {
        if c.t.subtree_end(i as usize) - i as usize <= 256 {
            key(c.t, i as usize, &mut h, &mut units);
        }
    }
    (h, units.max(1))
}

// ---- E. text, terms and lines ---------------------------------------------------------------------------------------

/// Each leaf's text as its term, interned once a term (the syntax vtab's `text_atom`): the index's NAMES.
fn term_atoms<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let mut atoms = vec![u32::MAX; c.ix.terms() as usize];
    let (mut next, mut h) = (0u32, 0);
    for i in 0..c.n() as u32 {
        if let Some(term) = c.ix.term(i) {
            let a = &mut atoms[term as usize];
            if *a == u32::MAX {
                *a = next;
                next += 1;
            }
            h = mix(h, u64::from(*a));
        }
    }
    (h, c.n() as u64)
}

/// The same with no NAMES: each leaf's text hashed and looked up.
fn term_atoms_hash<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let mut atoms: rustc_hash::FxHashMap<&[u8], u32> = Default::default();
    let (mut h, mut prev) = (0, 0);
    for i in 0..c.n() {
        let s = c.t.start_next(i, prev);
        prev = s;
        if c.t.subtree_end(i) == i + 1 {
            let e = c.t.end_with_start(i, s);
            let next = atoms.len() as u32;
            let a = *atoms.entry(&c.src[s as usize..e as usize]).or_insert(next);
            h = mix(h, u64::from(a));
        }
    }
    (h, c.n() as u64)
}

/// The strings a text prefilter asks for: a few of the document's own leaf texts, and two it lacks.
fn probes<T: Tape>(c: &Ctx<'_, T>) -> Vec<Vec<u8>> {
    let mut out: Vec<Vec<u8>> = c.random.iter().take(64).filter(|&&i| c.t.subtree_end(i as usize) == i as usize + 1).take(6).map(|&i| {
        let (s, e) = c.t.span(i as usize);
        c.src[s as usize..e as usize].to_vec()
    }).collect();
    out.push(b"zz_not_here_zz".to_vec());
    out.push(b"__qq_absent".to_vec());
    out
}

fn may_have_text_index<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let ps = &c.probes;
    let h = ps.iter().fold(0, |h, p| mix(h, u64::from(c.ix.may_have_text(p, c.src))));
    (h, ps.len() as u64)
}

fn may_have_text_source<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let ps = &c.probes;
    let h = ps.iter().fold(0, |h, p| mix(h, u64::from(p.is_empty() || memchr::memmem::find(c.src, p).is_some())));
    (h, ps.len() as u64)
}

/// The line of a byte offset (offsets in a fixed pseudo-random order).
fn line_of<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let len = c.src.len().max(1) as u32;
    let h = c.random.iter().fold(0, |h, &i| mix(h, u64::from(rerail_reads::lines::line(c.lines, i.wrapping_mul(2_654_435_761) % len))));
    (h, c.random.len() as u64)
}

/// A line's text (its first 16 bytes folded).
fn line_text<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let lines = rerail_reads::lines::count(c.lines).unwrap_or(0) + 1;
    let h = c.random.iter().fold(0, |h, &i| {
        let k = i % lines;
        let s = rerail_reads::lines::start(c.lines, k) as usize;
        c.src[s..(s + 16).min(c.src.len())].iter().fold(h, |h, &b| mix(h, u64::from(b)))
    });
    (h, c.random.len() as u64)
}

// ---- G. the survey's before/after pairs (the page "Slow tape reads": each the slow shape a site had and the one that
// replaced it, or the cache it built) ----------------------------------------------------------------------------------

/// Each node's kind by its whole entry (`CodeTable::entry`: its alias and classes too), the shape some sites read.
fn kind_by_entry<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let table = c.t.table();
    let h = (0..c.n()).fold(0, |h, i| {
        let e = table.entry(c.t.code(i));
        mix(h, u64::from(e.kind) | (e.classes.len() as u64) << 16 | u64::from(e.alias.is_some()) << 40)
    });
    (h, c.n() as u64)
}

/// The same kinds by `kind_field` (the record alone).
fn kind_by_kind_field<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let table = c.t.table();
    let h = (0..c.n()).fold(0, |h, i| mix(h, u64::from(table.kind_field(c.t.code(i)).0)));
    (h, c.n() as u64)
}

/// The rare codes' nodes from a by-code postings list built from a scan (the by_kind caches'): build and probes, by
/// node.
fn kinds_by_postings<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let codes = rare_codes(c);
    let mut postings: rustc_hash::FxHashMap<u32, Vec<u32>> = Default::default();
    for i in 0..c.n() {
        postings.entry(c.t.code(i)).or_default().push(i as u32);
    }
    let mut found: Vec<u32> = codes.iter().flat_map(|code| postings.get(code).into_iter().flatten().copied()).collect();
    found.sort_unstable();
    (found.iter().fold(0, |h, &i| mix(h, u64::from(i))), c.n() as u64)
}

/// The leaves whose text is a probe, by comparing every leaf's text (before 37f8fd8c9e): units are the probes.
fn text_eq_scan<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let mut h = 0;
    for p in &c.probes {
        let mut prev = 0;
        for i in 0..c.n() {
            let s = c.t.start_next(i, prev);
            prev = s;
            if c.t.subtree_end(i) == i + 1 && c.t.end_with_start(i, s) - s == p.len() as u64 && c.src[s as usize..s as usize + p.len()] == p[..] {
                h = mix(h, i as u64);
            }
        }
    }
    (h, c.probes.len() as u64)
}

/// The same by the probe's term (the index's vocabulary) and the leaves of that term (NAMES): no node's text read.
fn text_eq_by_term<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let mut h = 0;
    for p in &c.probes {
        for i in c.ix.leaves_with_text(p, c.src) {
            h = mix(h, u64::from(i));
        }
    }
    (h, c.probes.len() as u64)
}

/// The same by the probe's places in the source and a binary search of the nodes' starts (37f8fd8c9e): the starts
/// rise in preorder, so the tape is searched where it lies.
fn text_eq_by_start<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let mut h = 0;
    let n = c.n();
    for p in &c.probes {
        if p.is_empty() {
            continue;
        }
        let mut found = Vec::new();
        for at in memchr::memmem::find_iter(c.src, p) {
            let at = at as u64;
            let (mut lo, mut hi) = (0, n);
            while lo < hi {
                let mid = (lo + hi) / 2;
                if c.t.start(mid) < at { lo = mid + 1 } else { hi = mid }
            }
            let mut i = lo;
            while i < n && c.t.start(i) == at {
                if c.t.subtree_end(i) == i + 1 && c.t.end(i) == at + p.len() as u64 {
                    found.push(i);
                }
                i += 1;
            }
        }
        h = found.iter().fold(h, |h, &i| mix(h, i as u64));
    }
    (h, c.probes.len() as u64)
}

/// The bytes after each child up to the next (or its parent's end), the child's parent read for each (before
/// 4c5e850579): units are the children.
fn gaps_per_child<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let mut h = 0;
    for &x in &c.random {
        let x = x as usize;
        let Some(p) = c.t.parent(x) else { continue };
        let end = c.t.subtree_end(p);
        let to = c.t.next_sibling(x, end).map_or(c.t.end(p), |y| c.t.start(y)) as usize;
        let from = c.t.end(x) as usize;
        h = c.src[from..to.max(from)].iter().take(8).fold(h, |h, &b| mix(h, u64::from(b)));
    }
    (h, c.random.len() as u64)
}

/// The same for every child of each parent, the parent read once (4c5e850579): units are the children.
fn gaps_per_parent<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    // Each child of `random`'s parents once, as `gaps_per_child` reads each of `random`.
    let mut parents: Vec<usize> = c.random.iter().filter_map(|&x| c.t.parent(x as usize)).collect();
    parents.sort_unstable();
    parents.dedup();
    let (mut h, mut units) = (0, 0);
    for p in parents {
        let end = c.t.subtree_end(p);
        let pend = c.t.end(p);
        let mut child = c.t.first_child(p);
        while let Some(x) = child {
            let next = c.t.next_sibling(x, end);
            let from = c.t.end(x) as usize;
            let to = next.map_or(pend, |y| c.t.start(y)) as usize;
            h = c.src[from..to.max(from)].iter().take(8).fold(h, |h, &b| mix(h, u64::from(b)));
            units += 1;
            child = next;
        }
    }
    (h, units.max(1))
}

/// Every node's nearest named ancestor, each by its parents (a scope's walk up, before c80c17d2e8; t39's point
/// reads): units are the nodes.
fn scope_walk_up<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let mut h = 0;
    for i in 0..c.n() {
        let mut x = c.t.parent(i);
        while let Some(p) = x {
            if c.ix.named(c.t.code(p)) {
                break;
            }
            x = c.t.parent(p);
        }
        h = mix(h, x.map_or(u64::MAX, |p| p as u64));
    }
    (h, c.n() as u64)
}

/// The same in one pass down, the open ancestors' nearest named carried (c80c17d2e8; t39's bulk read).
fn scope_one_pass<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    // Open: (its end, the nearest named at or above it).
    let mut open: Vec<(usize, u64)> = Vec::new();
    let mut h = 0;
    for i in 0..c.n() {
        while open.last().is_some_and(|&(end, _)| end <= i) {
            open.pop();
        }
        let above = open.last().map_or(u64::MAX, |o| o.1);
        h = mix(h, above);
        let (code, end) = c.t.code_and_end(i);
        open.push((end, if c.ix.named(code) { i as u64 } else { above }));
    }
    (h, c.n() as u64)
}

/// Every node's depth by climbing its parents: units are the nodes.
fn depth_climb<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let mut h = 0;
    for i in 0..c.n() {
        let (mut x, mut d) = (i, 0u64);
        while let Some(p) = c.t.parent(x) {
            x = p;
            d += 1;
        }
        h = mix(h, d);
    }
    (h, c.n() as u64)
}

/// The same carried in a preorder walk.
fn depth_carried<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let mut open: Vec<usize> = Vec::new();
    let mut h = 0;
    for i in 0..c.n() {
        while open.last().is_some_and(|&end| end <= i) {
            open.pop();
        }
        h = mix(h, open.len() as u64);
        open.push(c.t.subtree_end(i));
    }
    (h, c.n() as u64)
}

/// Every node's parent in a per-node array (`DocTape::parents`' cache), built by one pass: units are the nodes.
fn parent_cache_build<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let p = parents_of(c);
    (p.iter().fold(0, |h, &x| mix(h, u64::from(x))), c.n() as u64)
}

fn parents_of<T: Tape>(c: &Ctx<'_, T>) -> Vec<u32> {
    let mut parents = vec![u32::MAX; c.n()];
    let mut open: Vec<(u32, usize)> = Vec::new();
    for (i, slot) in parents.iter_mut().enumerate() {
        while open.last().is_some_and(|&(_, end)| end <= i) {
            open.pop();
        }
        *slot = open.last().map_or(u32::MAX, |o| o.0);
        open.push((i as u32, c.t.subtree_end(i)));
    }
    parents
}

/// `nav_parent`'s reads from that array, its build counted: units are the reads (as many as the nodes).
fn parent_cache<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let p = parents_of(c);
    let h = c.random.iter().fold(0, |h, &i| mix(h, match p[i as usize] { u32::MAX => u64::MAX, x => u64::from(x) }));
    (h, c.random.len() as u64)
}

/// Every node's line, in preorder, each by a search of the newline index.
fn line_point_in_order<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let (mut h, mut prev) = (0, 0);
    for i in 0..c.n() {
        let s = c.t.start_next(i, prev);
        prev = s;
        let line = c.t.held_line(i).unwrap_or_else(|| rerail_reads::lines::line(c.lines, s as u32));
        h = mix(h, u64::from(line));
    }
    (h, c.n() as u64)
}

/// The same by a cursor that moves forward through the lines as the starts rise (a merge).
fn line_cursor<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let lines = rerail_reads::lines::count(c.lines).unwrap_or(0) + 1;
    let (mut h, mut prev, mut line) = (0, 0, 0u32);
    let mut next = if lines > 1 { rerail_reads::lines::start(c.lines, 1) } else { u32::MAX };
    for i in 0..c.n() {
        let s = c.t.start_next(i, prev);
        prev = s;
        while s as u32 >= next {
            line += 1;
            next = if line + 1 < lines { rerail_reads::lines::start(c.lines, line + 1) } else { u32::MAX };
        }
        h = mix(h, u64::from(line));
    }
    (h, c.n() as u64)
}

/// `nav_place`'s answers from a per-node place column made in one pass (the place caches'), its build counted: units
/// are the reads.
fn place_cache<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let n = c.n();
    let mut place = vec![0u32; n];
    // Open: (its end, its named children so far).
    let mut open: Vec<(usize, u32)> = Vec::new();
    for (i, slot) in place.iter_mut().enumerate() {
        while open.last().is_some_and(|&(end, _)| end <= i) {
            open.pop();
        }
        let (code, end) = c.t.code_and_end(i);
        if let Some(top) = open.last_mut() {
            *slot = top.1;
            top.1 += u32::from(c.ix.named(code));
        }
        open.push((end, 0));
    }
    let (mut h, mut units) = (0, 0);
    for i in named_random(c) {
        h = mix(h, u64::from(place[i as usize]));
        units += 1;
    }
    (h, units.max(1))
}

/// `nav_children` with each hop's parent read again for its end (`tape_next`, before 0457): units are the children.
fn children_parent_hop<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let (mut h, mut units) = (0, 0);
    for &i in &c.random {
        let mut child = c.t.first_child(i as usize);
        while let Some(x) = child {
            h = mix(h, x as u64);
            units += 1;
            child = c.t.parent(x).and_then(|p| c.t.next_sibling(x, c.t.subtree_end(p)));
        }
    }
    (h, units.max(1))
}

// ---- H. ids: a numbering's rank index of the named nodes (`rerail_reads::ids::Numbering`), against preorder ids ---

/// The rank index built by a scan of the codes: units are the nodes.
fn num_build<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let num = Num::of(c.t, &c.ix, &[]);
    (u64::from(num.count()), c.n() as u64)
}

fn num_is<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    // SAFETY: the numbering's runs name `Num`'s vectors.
    let h = c.random.iter().fold(0, |h, &x| mix(h, u64::from(unsafe { c.num.d.is(0, x) })));
    (h, c.random.len() as u64)
}

/// A node's number (`num_rank`): node → id.
fn num_rank<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    // SAFETY: as `num_is`'s.
    let h = c.random.iter().fold(0, |h, &x| mix(h, u64::from(unsafe { c.num.d.rank(0, x) })));
    (h, c.random.len() as u64)
}

/// A number's node (`num_select`): id → node, in a random order.
fn num_select<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    if c.num.count() == 0 {
        return (0, 1);
    }
    // SAFETY: as `num_is`'s.
    let h = c.num.random.iter().fold(0, |h, &r| mix(h, u64::from(unsafe { c.num.d.select(0, r) })));
    (h, c.num.random.len() as u64)
}

/// The same numbers ascending, through a probe's cursor (`select_near`).
fn num_select_near<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    if c.num.count() == 0 {
        return (0, 1);
    }
    let mut hint = 0;
    // SAFETY: as `num_is`'s.
    let h = c.num.ascending.iter().fold(0, |h, &r| mix(h, u64::from(unsafe { c.num.d.select_near(0, r, &mut hint) })));
    (h, c.num.ascending.len() as u64)
}

/// Every numbered node in order by a `select` of each number (a column read a row at a time).
fn num_walk_select<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    // SAFETY: as `num_is`'s.
    let h = (0..c.num.count()).fold(0, |h, r| mix(h, u64::from(unsafe { c.num.d.select(0, r) })));
    (h, u64::from(c.num.count().max(1)))
}

/// The same by one walk of the groups' bits (`nodes_from`).
fn num_walk_nodes<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    let mut h = 0;
    // SAFETY: as `num_is`'s.
    unsafe {
        let mut it = c.num.d.nodes_from(0, 0);
        loop {
            let x = it.next();
            if x == NUM_NONE {
                break;
            }
            h = mix(h, u64::from(x));
        }
    }
    (h, u64::from(c.num.count().max(1)))
}

/// A numbered id's span: its node by `select`, then the tape's read (a join's id → place step).
fn id_span_rank<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    if c.num.count() == 0 {
        return (0, 1);
    }
    let h = c.num.random.iter().fold(0, |h, &r| {
        // SAFETY: as `num_is`'s.
        let (s, e) = c.t.span(unsafe { c.num.d.select(0, r) } as usize);
        mix(h, s << 32 | e)
    });
    (h, c.num.random.len() as u64)
}

/// The same with preorder ids (0724): the id is the node.
fn id_span_preorder<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    if c.num.count() == 0 {
        return (0, 1);
    }
    let h = c.num.nodes.iter().fold(0, |h, &x| {
        let (s, e) = c.t.span(x as usize);
        mix(h, s << 32 | e)
    });
    (h, c.num.nodes.len() as u64)
}

/// A numbered id's place among its named siblings: `select`, then the index's place.
fn id_place_rank<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    if c.num.count() == 0 {
        return (0, 1);
    }
    // SAFETY: as `num_is`'s.
    let h = c.num.random.iter().fold(0, |h, &r| mix(h, u64::from(c.ix.place(c.t, unsafe { c.num.d.select(0, r) }))));
    (h, c.num.random.len() as u64)
}

/// The same with preorder ids.
fn id_place_preorder<T: Tape>(c: &Ctx<'_, T>) -> (u64, u64) {
    if c.num.count() == 0 {
        return (0, 1);
    }
    let h = c.num.nodes.iter().fold(0, |h, &x| mix(h, u64::from(c.ix.place(c.t, x))));
    (h, c.num.nodes.len() as u64)
}

// ---- F. the views' reads, as joins take them (the JIT's steps, `rerail_reads::view_reads::Tape`) ---------------------

/// A document as the views read it: its tape by its view (16z's through its batch's cache), and the same random ids.
pub struct VCtx<'a> {
    pub t: rerail_reads::view_reads::Tape<'a>,
    pub n: u32,
    pub random: &'a [u32],
}

pub struct ViewAccessor {
    pub name: &'static str,
    pub run: fn(&VCtx<'_>) -> (u64, u64),
}

pub const VIEW_ACCESSORS: &[ViewAccessor] = &[
    ViewAccessor { name: "view_node_row", run: view_node_row },
    ViewAccessor { name: "view_number_scan", run: view_number_scan },
    ViewAccessor { name: "view_size_scan", run: view_size_scan },
    ViewAccessor { name: "view_span_scan", run: view_span_scan },
    ViewAccessor { name: "view_number_point", run: view_number_point },
    ViewAccessor { name: "view_span_point", run: view_span_point },
    ViewAccessor { name: "view_parent_point", run: view_parent_point },
    ViewAccessor { name: "view_depth", run: view_depth },
    ViewAccessor { name: "view_children", run: view_children },
    ViewAccessor { name: "view_place", run: view_place },
];

fn view_number_scan(c: &VCtx<'_>) -> (u64, u64) {
    ((0..c.n).fold(0, |h, i| mix(h, u64::from(c.t.number(i)))), u64::from(c.n))
}

fn view_size_scan(c: &VCtx<'_>) -> (u64, u64) {
    ((0..c.n).fold(0, |h, i| mix(h, u64::from(c.t.size(i)))), u64::from(c.n))
}

/// Every row's span, in order: the views' in-order read (`Tape::spans`), each start from the one before.
fn view_span_scan(c: &VCtx<'_>) -> (u64, u64) {
    let mut h = 0;
    c.t.spans(0, c.n, |_, s, e| h = mix(h, u64::from(s) << 32 | u64::from(e)));
    (h, u64::from(c.n))
}

fn view_number_point(c: &VCtx<'_>) -> (u64, u64) {
    (c.random.iter().fold(0, |h, &i| mix(h, u64::from(c.t.number(i)))), c.random.len() as u64)
}

fn view_span_point(c: &VCtx<'_>) -> (u64, u64) {
    (c.random.iter().fold(0, |h, &i| mix(h, u64::from(c.t.start(i)) << 32 | u64::from(c.t.end(i)))), c.random.len() as u64)
}

fn view_parent_point(c: &VCtx<'_>) -> (u64, u64) {
    (c.random.iter().fold(0, |h, &i| mix(h, u64::from(c.t.parent(i)))), c.random.len() as u64)
}

/// A node's depth by its parents (`view_depth`): units are the steps.
fn view_depth(c: &VCtx<'_>) -> (u64, u64) {
    let (mut h, mut steps) = (0, 0u64);
    for &i in c.random.iter().take(c.random.len() / 4 + 1) {
        let mut x = i;
        let mut d = 0u64;
        while x != 0 {
            x = c.t.parent(x);
            d += 1;
        }
        h = mix(h, d);
        steps += d.max(1);
    }
    (h, steps.max(1))
}

/// Each node's children by `first_child` and `next_in` (`view_child`): units are the children.
fn view_children(c: &VCtx<'_>) -> (u64, u64) {
    let (mut h, mut units) = (0, 0u64);
    for &i in c.random {
        let end = c.t.end_of(i);
        let mut x = c.t.first_child(i);
        while x != rerail_reads::tape::NONE {
            h = mix(h, u64::from(x));
            units += 1;
            x = c.t.next_in(x, end);
        }
    }
    (h, units.max(1))
}

/// A node row as a join reads it by its cell (0724 §9: the document's base and the tape position, so the position is
/// the cell less the base): its kind's number, start, end, parent and place, the row's own reads.
fn view_node_row(c: &VCtx<'_>) -> (u64, u64) {
    let h = c.random.iter().fold(0, |h, &x| {
        let row = u64::from(c.t.number(x)) ^ (u64::from(c.t.start(x)) << 16) ^ (u64::from(c.t.end(x)) << 40) ^ u64::from(c.t.parent(x)).rotate_left(23) ^ u64::from(c.t.place(x)).rotate_left(47);
        mix(h, row)
    });
    (h, c.random.len() as u64)
}

/// A node's place among its named siblings (`tape_place`).
fn view_place(c: &VCtx<'_>) -> (u64, u64) {
    (c.random.iter().fold(0, |h, &i| mix(h, u64::from(c.t.place(i)))), c.random.len() as u64)
}
