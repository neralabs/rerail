//! 16z's next form, measured (the design page "16z, the next form", step 2), over corpus0's Python files and
//! simdjson's JSON examples:
//!
//! - **today**: `f16::z_of`, its parts (pieces, raw checkpoints, raw newline index, the rest);
//! - **the block form** (0727's `z16_at_rest`, made block-local): codes, shape (leaf bit and closes) with each block's
//!   frame record, lead gaps (start less the previous boundary), lengths (one-node lengths and tail gaps, in close
//!   order); no checkpoints. Every block is decoded alone, from its own pieces and frame record, and its slots,
//!   starts and lengths checked against the tape's;
//! - **with text** (0156 §6): the lead, name and tail columns as piece ids, and the pools of gaps and terms, each
//!   entry with its newline count and line starts; no gaps, lengths or newline index stored. The source is rebuilt
//!   from the pieces and checked byte for byte;
//! - **a dictionary per tape** (0727's cover over exact counts), sorted only to its d-mer's depth, against libsais's
//!   whole suffix array and LCP; each file takes the best of no dictionary and every candidate, its bytes counted.
//!
//! Run by name, capped: `--ignored z16_next --nocapture`. `RERAIL_Z16_PY` (corpus0) and `RERAIL_Z16_JSON` (the JSON
//! examples) name the inputs.

use rerail_tape_format::f16;
use rerail_tape_format::reads::f16 as r;
use std::collections::HashMap;
use std::os::raw::{c_char, c_int, c_void};
use std::time::{Duration, Instant};

unsafe extern "C" {
    fn LZ4_loadDict(s: *mut lz4_sys::LZ4StreamEncode, dict: *const c_char, size: c_int) -> c_int;
    fn LZ4_compress_fast_continue(s: *mut lz4_sys::LZ4StreamEncode, src: *const c_char, dst: *mut c_char, n: c_int, cap: c_int, accel: c_int) -> c_int;
    fn LZ4_decompress_safe_usingDict(src: *const c_char, dst: *mut c_char, n: c_int, cap: c_int, dict: *const c_char, size: c_int) -> c_int;
    fn LZ4_createStreamHC() -> *mut c_void;
    fn LZ4_freeStreamHC(s: *mut c_void) -> c_int;
    fn LZ4_resetStreamHC_fast(s: *mut c_void, level: c_int);
    fn LZ4_loadDictHC(s: *mut c_void, dict: *const c_char, size: c_int) -> c_int;
    fn LZ4_compress_HC_continue(s: *mut c_void, src: *const c_char, dst: *mut c_char, n: c_int, cap: c_int) -> c_int;
}

const K: usize = f16::K;
const Z: usize = f16::Z;

// ---- LZ4, with and without a dictionary -------------------------------------------------------------------------

/// `s` as one LZ4 block against `dict` (empty: none): the fast parse (`hc` false) or HC 12.
fn lz4(s: &[u8], dict: &[u8], hc: bool) -> Vec<u8> {
    let cap = unsafe { lz4_sys::LZ4_compressBound(s.len() as i32) } as usize;
    let mut out = vec![0u8; cap];
    // SAFETY: the streams are made and freed here; `out` holds the bound's bytes.
    let n = unsafe {
        if hc {
            let st = LZ4_createStreamHC();
            LZ4_resetStreamHC_fast(st, 12);
            LZ4_loadDictHC(st, dict.as_ptr().cast(), dict.len() as c_int);
            let n = LZ4_compress_HC_continue(st, s.as_ptr().cast(), out.as_mut_ptr().cast(), s.len() as c_int, cap as c_int);
            LZ4_freeStreamHC(st);
            n
        } else {
            let st = lz4_sys::LZ4_createStream();
            LZ4_loadDict(st, dict.as_ptr().cast(), dict.len() as c_int);
            let n = LZ4_compress_fast_continue(st, s.as_ptr().cast(), out.as_mut_ptr().cast(), s.len() as c_int, cap as c_int, 1);
            lz4_sys::LZ4_freeStream(st);
            n
        }
    };
    assert!(n > 0, "LZ4 failed");
    out.truncate(n as usize);
    out
}

fn unlz4(z: &[u8], dict: &[u8], n: usize) -> Vec<u8> {
    let mut out = vec![0u8; n];
    // SAFETY: `out` holds `n` bytes.
    let got = unsafe { LZ4_decompress_safe_usingDict(z.as_ptr().cast(), out.as_mut_ptr().cast(), z.len() as c_int, n as c_int, dict.as_ptr().cast(), dict.len() as c_int) };
    assert_eq!(got as usize, n, "a piece did not decode");
    out
}

/// A piece's stored bytes as 16z stores one: LZ4 where that saves a tenth, else raw. Each LZ4 piece decoded back.
fn stored(raw: &[u8], dict: &[u8], hc: bool) -> usize {
    if raw.len() >= 16 {
        let z = lz4(raw, dict, hc);
        if z.len() * 10 <= raw.len() * 9 {
            assert!(unlz4(&z, dict, raw.len()) == raw, "a piece decodes to itself");
            return z.len();
        }
    }
    raw.len()
}

fn stored_all(ps: &[Vec<u8>], dict: &[u8], hc: bool) -> usize {
    ps.iter().map(|p| stored(p, dict, hc)).sum()
}

// ---- cells and varints ----------------------------------------------------------------------------------------------

/// Values as format 16 stores a column: a byte each, 255 an escape whose value follows in the side part as a u32.
fn cells(vals: &[u32]) -> Vec<u8> {
    let mut fixed = Vec::with_capacity(vals.len());
    let mut side = Vec::new();
    for &x in vals {
        if x < 255 {
            fixed.push(x as u8);
        } else {
            fixed.push(255);
            side.extend_from_slice(&x.to_le_bytes());
        }
    }
    fixed.extend_from_slice(&side);
    fixed
}

fn varint(out: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        out.push((v as u8) | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

// ---- a tape's nodes ------------------------------------------------------------------------------------------------

struct Nodes {
    code: Vec<u32>,
    slot: Vec<u64>,
    size: Vec<u32>,
    start: Vec<u32>,
    len: Vec<u32>,
}

fn nodes_of(t: &[u8], lang: &f16::Lang) -> Nodes {
    let p = f16::placement(t).unwrap();
    let v = p.view(lang, 0).unwrap();
    let n = p.n as u32;
    let mut prev = 0;
    let start = (0..n)
        .map(|i| {
            prev = r::start_next(t, &v, i, prev);
            prev
        })
        .collect();
    Nodes {
        code: (0..n).map(|i| r::number(t, &v, i)).collect(),
        slot: (0..n).map(|i| r::slot(t, &v, i)).collect(),
        size: (0..n).map(|i| r::size(t, &v, i)).collect(),
        start,
        len: (0..n).map(|i| r::length(t, &v, i)).collect(),
    }
}

// ---- the block form: the encoder's walk ---------------------------------------------------------------------------

/// What the block form stores, by node, from one walk of the tape (the encoder's: the product's finds a block's entry
/// frames by the tape's parent reads instead, each block on its own).
struct Walk {
    /// Per node: its leaf bit, and the subtrees that close right after it (0: an inner node, which opens).
    closes: Vec<u32>,
    leaf: Vec<bool>,
    /// Per node: the boundary before it (the previous node's start where it opened, else the end of the outermost
    /// node it closed), and its lead gap, its start less that.
    boundary: Vec<u32>,
    lead: Vec<u32>,
    /// Per node: its tail gaps' (node closed, tail) in close order, after its own length for a one-node subtree.
    tails: Vec<Vec<(u32, u32)>>,
    /// Per block: the frames open at its first node, before it: (node, children so far, last child).
    entry: Vec<Vec<(u32, u32, u32)>>,
    /// The boundary after the last node: the file's trailing bytes start there.
    last_boundary: u32,
    /// Nodes whose start is before their boundary, or a node's end before its last node's: none in a tree.
    overlaps: usize,
}

fn walk(nd: &Nodes) -> Walk {
    let n = nd.code.len();
    let mut w = Walk { closes: vec![0; n], leaf: vec![false; n], boundary: vec![0; n], lead: vec![0; n], tails: vec![Vec::new(); n], entry: Vec::new(), last_boundary: 0, overlaps: 0 };
    // Open frames: (node, its end index, children so far, last child).
    let mut stack: Vec<(u32, u32, u32, u32)> = Vec::new();
    let mut b = 0u32;
    for k in 0..n {
        if k % Z == 0 {
            w.entry.push(stack.iter().map(|f| (f.0, f.2, f.3)).collect());
        }
        if let Some(f) = stack.last_mut() {
            f.2 += 1;
            f.3 = k as u32;
        }
        let start = nd.start[k];
        if start < b {
            w.overlaps += 1;
        }
        w.boundary[k] = b;
        w.lead[k] = start.wrapping_sub(b);
        w.leaf[k] = nd.slot[k] & 1 == 1;
        if nd.size[k] > 1 {
            stack.push((k as u32, k as u32 + nd.size[k], 0, 0));
            b = start;
            continue;
        }
        let mut end = start + nd.len[k];
        let mut c = 1;
        while let Some(&(j, e, ..)) = stack.last() {
            if e != k as u32 + 1 {
                break;
            }
            stack.pop();
            let ej = nd.start[j as usize] + nd.len[j as usize];
            if ej < end {
                w.overlaps += 1;
            }
            w.tails[k].push((j, ej.wrapping_sub(end)));
            end = ej;
            c += 1;
        }
        w.closes[k] = c;
        b = end;
    }
    w.last_boundary = b;
    w
}

/// Block `blk`'s frame record: its entry frames (distance back to the node, children so far modulo `K`, distance back
/// to the last child), the nodes of the block still open at its end (size, length), its first boundary, and (with
/// text) its first line.
fn frame_record(nd: &Nodes, w: &Walk, blk: usize, first_line: Option<u32>) -> Vec<u8> {
    let (s, e) = (blk * Z, ((blk + 1) * Z).min(nd.code.len()));
    let mut out = Vec::new();
    let entry = &w.entry[blk];
    varint(&mut out, entry.len() as u64);
    for &(p, idx, last) in entry {
        varint(&mut out, (s as u32 - p) as u64);
        out.push((idx % K as u32) as u8);
        varint(&mut out, if idx == 0 { 0 } else { (s as u32 - last) as u64 });
    }
    let exits: Vec<usize> = (s..e).filter(|&j| nd.size[j] > 1 && j + nd.size[j] as usize > e).collect();
    varint(&mut out, exits.len() as u64);
    for j in exits {
        varint(&mut out, nd.size[j] as u64);
        varint(&mut out, nd.len[j] as u64);
    }
    varint(&mut out, w.boundary[s] as u64);
    if let Some(l) = first_line {
        varint(&mut out, l as u64);
    }
    out
}

// ---- the block form: decoding one block alone ---------------------------------------------------------------------

/// What a block's decoder is given: its own pieces' values (shape, lead gaps, its lengths in close order) and its
/// frame record's. With text, the lead gaps and lengths are its pieces' lengths in the pools.
struct BlockIn<'a> {
    s: usize,
    e: usize,
    n: usize,
    closes: &'a [u32],
    leaf: &'a [bool],
    lead: &'a [u32],
    /// A one-node subtree's length, then the tails it closes, node by node.
    lens: &'a [u32],
    entry: &'a [(u32, u32, u32)],
    exits: &'a [(u32, u32)],
    first_boundary: u32,
}

/// The block's slots, starts and lengths, rebuilt from `b` alone. Serial over the block here; the product's is
/// prefix sums over the block (starts by the lead gaps' and lengths' sums, depth by opens less closes).
fn decode_block(b: &BlockIn) -> (Vec<u64>, Vec<u32>, Vec<u32>) {
    let m = b.e - b.s;
    let (mut slots, mut starts, mut lens) = (vec![0u64; m], vec![0u32; m], vec![0u32; m]);
    // Frames: (node, children so far, last child, its start where it is the block's).
    let mut stack: Vec<(u32, u32, u32, Option<u32>)> = b.entry.iter().map(|&(p, i, l)| (p, i, l, None)).collect();
    let mut bd = b.first_boundary;
    let mut li = 0;
    for k in b.s..b.e {
        let x = k - b.s;
        if let Some(f) = stack.last_mut() {
            f.1 += 1;
            f.2 = k as u32;
        }
        let start = bd + b.lead[x];
        starts[x] = start;
        let c = b.closes[x];
        if c == 0 {
            stack.push((k as u32, 0, 0, Some(start)));
            bd = start;
            continue;
        }
        let mut end = start + b.lens[li];
        li += 1;
        lens[x] = end - start;
        slots[x] = 2;
        for _ in 1..c {
            let (j, _, _, st) = stack.pop().expect("a close has its open");
            end += b.lens[li];
            li += 1;
            if let Some(st) = st {
                slots[j as usize - b.s] = u64::from(k as u32 + 1 - j) << 1;
                lens[j as usize - b.s] = end - st;
            }
        }
        bd = end;
        if b.leaf[x] && k + 1 < b.n {
            let &(p, idx, last, _) = stack.last().expect("a node after a leaf has a parent");
            slots[x] = if (idx as usize).is_multiple_of(K) { u64::from(k as u32 + 1 - p) << 2 | 3 } else { u64::from(k as u32 + 1 - last) << 2 | 1 };
        }
    }
    // The block's nodes still open: their values from the frame record, in the order they opened.
    let open: Vec<u32> = stack.iter().filter_map(|f| f.3.map(|_| f.0)).collect();
    assert_eq!(open.len(), b.exits.len(), "the frame record names each node left open");
    for (j, &(size, len)) in open.iter().zip(b.exits) {
        slots[*j as usize - b.s] = u64::from(size) << 1;
        lens[*j as usize - b.s] = len;
    }
    (slots, starts, lens)
}

// ---- text: the stream of pieces -----------------------------------------------------------------------------------

/// A pool: the pieces of one kind seen more than once, numbered most frequent first from 1 (ties by first sight).
/// A piece seen once takes id 0: its bytes follow in `once`, in source order, so a file's unique strings and numbers
/// cost no id and stay beside their neighbours.
struct Pool {
    ids: HashMap<Vec<u8>, u32>,
    entries: Vec<Vec<u8>>,
    once: Vec<Vec<u8>>,
}

impl Pool {
    fn of(pieces: &[&[u8]]) -> Pool {
        let mut count: HashMap<&[u8], (u32, usize)> = HashMap::new();
        for (i, p) in pieces.iter().enumerate() {
            count.entry(p).or_insert((0, i)).0 += 1;
        }
        let mut order: Vec<(&[u8], (u32, usize))> = count.iter().filter(|e| e.1.0 > 1).map(|(k, v)| (*k, *v)).collect();
        order.sort_by(|a, b| b.1.0.cmp(&a.1.0).then(a.1.1.cmp(&b.1.1)));
        let entries: Vec<Vec<u8>> = order.iter().map(|e| e.0.to_vec()).collect();
        let ids = entries.iter().enumerate().map(|(i, e)| (e.clone(), i as u32 + 1)).collect();
        let once = pieces.iter().filter(|p| count[**p].0 == 1).map(|p| p.to_vec()).collect();
        Pool { ids, entries, once }
    }
    fn id(&self, p: &[u8]) -> u32 {
        self.ids.get(p).copied().unwrap_or(0)
    }
    fn len_of(&self, id: u32) -> Option<u32> {
        (id > 0).then(|| self.entries[id as usize - 1].len() as u32)
    }
    /// Its stored columns: each entry's length, newline count and line starts within it (varints), then the same for
    /// the pieces seen once; the entries' bytes; the once pieces' bytes.
    fn columns(&self) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
        let mut meta = Vec::new();
        for e in self.entries.iter().chain(&self.once) {
            varint(&mut meta, e.len() as u64);
            let ends = line_ends(e);
            varint(&mut meta, ends.len() as u64);
            for &x in &ends {
                varint(&mut meta, x as u64);
            }
        }
        (meta, self.entries.concat(), self.once.concat())
    }
}

/// Where each line a piece ends starts again within it (the offset after each terminator), the language's
/// terminators being `\r\n`, `\r` and `\n` (Python's and JSON's, 0612), each counted by its last byte. A `\r` that
/// ends the piece counts here; `newline_faults` counts where the next piece then starts with `\n`.
fn line_ends(p: &[u8]) -> Vec<u32> {
    let mut out = Vec::new();
    for (i, &c) in p.iter().enumerate() {
        if c == b'\n' || (c == b'\r' && p.get(i + 1) != Some(&b'\n')) {
            out.push(i as u32 + 1);
        }
    }
    out
}

/// A file's pieces in source order, each with its kind: 0 a lead gap, 1 a term (a one-node subtree's text), 2 a tail
/// gap, 3 the file's trailing bytes.
fn pieces<'a>(nd: &Nodes, w: &Walk, src: &'a [u8]) -> Vec<(u8, &'a [u8])> {
    let mut out = Vec::with_capacity(nd.code.len() * 2);
    for k in 0..nd.code.len() {
        let st = nd.start[k] as usize;
        out.push((0, &src[w.boundary[k] as usize..st]));
        if w.closes[k] > 0 {
            let mut end = st + nd.len[k] as usize;
            out.push((1, &src[st..end]));
            for &(_, t) in &w.tails[k] {
                out.push((2, &src[end..end + t as usize]));
                end += t as usize;
            }
        }
    }
    out.push((3, &src[w.last_boundary as usize..]));
    out
}

// ---- the dictionary --------------------------------------------------------------------------------------------------

/// Each position's d-mer group and each group's count of pieces it is in (0 where it is in one only), by libsais's
/// whole suffix array and its LCP array (0727's).
fn groups_sais(text: &[u8], piece: &[u32], d: usize) -> (Vec<u32>, Vec<u32>) {
    let n = text.len();
    let mut sa = vec![0i32; n];
    let (mut plcp, mut lcp) = (vec![0i32; n], vec![0i32; n]);
    // SAFETY: each array holds `n` entries.
    unsafe {
        assert_eq!(libsais_sys::libsais::libsais(text.as_ptr(), sa.as_mut_ptr(), n as i32, 0, std::ptr::null_mut()), 0);
        assert_eq!(libsais_sys::libsais::libsais_plcp(text.as_ptr(), sa.as_ptr(), plcp.as_mut_ptr(), n as i32), 0);
        assert_eq!(libsais_sys::libsais::libsais_lcp(plcp.as_ptr(), sa.as_ptr(), lcp.as_mut_ptr(), n as i32), 0);
    }
    let fits = |p: usize| p + d <= n && piece[p + d - 1] == piece[p];
    let (mut group, mut freq) = (vec![u32::MAX; n], Vec::new());
    let mut r = 0;
    let mut seen = std::collections::HashSet::new();
    while r < n {
        let mut e = r + 1;
        while e < n && lcp[e] as usize >= d {
            e += 1;
        }
        // A run's positions whose d-mer lies in one piece (0727's took a run only where its first did).
        if sa[r..e].iter().any(|&p| fits(p as usize)) {
            let g = freq.len() as u32;
            seen.clear();
            for &p in &sa[r..e] {
                if fits(p as usize) {
                    group[p as usize] = g;
                    seen.insert(piece[p as usize]);
                }
            }
            freq.push(if seen.len() > 1 { seen.len() as u32 } else { 0 });
        }
        r = e;
    }
    (group, freq)
}

/// The same groups by sorting only to depth `d`: each position keyed by its first `d` bytes (a u64), sorted with its
/// position; equal keys are one group. Nothing past the d-mer is compared.
fn groups_sorted(text: &[u8], piece: &[u32], d: usize) -> (Vec<u32>, Vec<u32>) {
    let n = text.len();
    let fits = |p: usize| p + d <= n && piece[p + d - 1] == piece[p];
    let mut keys: Vec<(u64, u32)> = (0..n)
        .filter(|&p| fits(p))
        .map(|p| {
            let mut k = 0u64;
            for &c in &text[p..p + d] {
                k = k << 8 | u64::from(c);
            }
            (k, p as u32)
        })
        .collect();
    keys.sort_unstable();
    let (mut group, mut freq) = (vec![u32::MAX; n], Vec::new());
    let mut r = 0;
    let mut seen = std::collections::HashSet::new();
    while r < keys.len() {
        let mut e = r + 1;
        while e < keys.len() && keys[e].0 == keys[r].0 {
            e += 1;
        }
        let g = freq.len() as u32;
        seen.clear();
        for &(_, p) in &keys[r..e] {
            group[p as usize] = g;
            seen.insert(piece[p as usize]);
        }
        freq.push(if seen.len() > 1 { seen.len() as u32 } else { 0 });
        r = e;
    }
    (group, freq)
}

/// 0727's cover over the groups: the best `k`-byte segment of each epoch by its distinct d-mers' counts, their counts
/// then zeroed; filled from the dictionary's end.
fn cover(text: &[u8], group: &[u32], freq: &[u32], size: usize, d: usize, k: usize) -> Vec<u8> {
    let mut freq = freq.to_vec();
    let n = text.len();
    let epochs = (size / k / 4).max(1);
    let span = n / epochs;
    let mut dict = vec![0u8; size];
    let mut tail = size;
    let mut in_seg = vec![0u16; freq.len()];
    let (mut stale, mut e) = (0, 0);
    while tail > 0 && stale < epochs {
        let (b, end) = (e * span, ((e + 1) * span).min(n));
        e = (e + 1) % epochs;
        let (mut best, mut score, mut s0) = ((0usize, 0usize, 0u64), 0u64, b);
        for p in b..end {
            let g = group[p];
            if g != u32::MAX {
                if in_seg[g as usize] == 0 {
                    score += freq[g as usize] as u64;
                }
                in_seg[g as usize] += 1;
            }
            if p + 1 - s0 > k - d + 1 {
                let h = group[s0];
                if h != u32::MAX {
                    in_seg[h as usize] -= 1;
                    if in_seg[h as usize] == 0 {
                        score -= freq[h as usize] as u64;
                    }
                }
                s0 += 1;
            }
            if score > best.2 {
                best = (s0, p + 1, score);
            }
        }
        for p in s0..end {
            if group[p] != u32::MAX {
                in_seg[group[p] as usize] -= 1;
            }
        }
        if best.2 == 0 {
            stale += 1;
            continue;
        }
        stale = 0;
        for p in best.0..best.1 {
            if group[p] != u32::MAX {
                freq[group[p] as usize] = 0;
            }
        }
        let seg = &text[best.0..(best.1 + d - 1).min(n)];
        let take = seg.len().min(tail);
        dict[tail - take..tail].copy_from_slice(&seg[seg.len() - take..]);
        tail -= take;
    }
    dict[tail..].to_vec()
}

/// The pieces end to end, and each position's piece.
fn concat(ps: &[Vec<u8>]) -> (Vec<u8>, Vec<u32>) {
    let text: Vec<u8> = ps.concat();
    let mut piece = Vec::with_capacity(text.len());
    for (q, p) in ps.iter().enumerate() {
        piece.extend(std::iter::repeat_n(q as u32, p.len()));
    }
    (text, piece)
}

/// The fewest bytes the pieces take, fast and HC: with no dictionary, or with the best of the candidates (sizes up to
/// a quarter of the pieces, d 6 and 8, k 32 to 128; chosen by the fast parse), its bytes counted. Also the same
/// with fixed choices (d 8, k 64, an eighth of the pieces, 1–32 KB), and the build times by libsais and by the sort
/// to the d-mer.
/// The fixed choices' dictionary: d 8, k 64, an eighth of the pieces' bytes, 1–32 KB (none under 4 KB of pieces).
fn fixed_dictionary(ps: &[Vec<u8>]) -> Vec<u8> {
    let (text, piece) = concat(ps);
    if text.len() < 4 << 10 {
        return Vec::new();
    }
    let (g, f) = groups_sorted(&text, &piece, 8);
    cover(&text, &g, &f, (text.len() / 8).clamp(1 << 10, 32 << 10), 8, 64)
}

/// The text's chunkings measured: fixed sizes, and one chunk per block of nodes (the once-seen pieces of that block;
/// the shared entries in 4 KB chunks).
const CHUNKINGS: [(&str, usize); 6] = [("2 KB", 2 << 10), ("4 KB", 4 << 10), ("8 KB", 8 << 10), ("16 KB", 16 << 10), ("64 KB", 64 << 10), ("per node block", 0)];

struct DictResult {
    fast: usize,
    hc: usize,
    fixed_fast: usize,
    fixed_hc: usize,
    took_sais: Duration,
    took_sorted: Duration,
    used: bool,
}

fn with_dictionary(ps: &[Vec<u8>]) -> DictResult {
    let (none_fast, none_hc) = (stored_all(ps, &[], false), stored_all(ps, &[], true));
    let (text, piece) = concat(ps);
    let total = text.len();
    let mut best: Option<(usize, Vec<u8>)> = None;
    let mut groups: HashMap<usize, (Vec<u32>, Vec<u32>)> = HashMap::new();
    let (mut took_sais, mut took_sorted) = (Duration::ZERO, Duration::ZERO);
    for d in [6usize, 8] {
        let t0 = Instant::now();
        let a = groups_sorted(&text, &piece, d);
        took_sorted += t0.elapsed();
        let t0 = Instant::now();
        let b = groups_sais(&text, &piece, d);
        took_sais += t0.elapsed();
        // The same groups, numbered alike up to order: each position's group's count agrees.
        for p in 0..total {
            let fa = if a.0[p] == u32::MAX { u32::MAX } else { a.1[a.0[p] as usize] };
            let fb = if b.0[p] == u32::MAX { u32::MAX } else { b.1[b.0[p] as usize] };
            assert_eq!(fa, fb, "the sort to depth {d} groups position {p} as libsais does");
        }
        groups.insert(d, a);
    }
    for size in [1usize << 10, 2 << 10, 4 << 10, 8 << 10, 16 << 10, 32 << 10] {
        if size > total / 4 {
            break;
        }
        for d in [6usize, 8] {
            let (g, f) = &groups[&d];
            for k in [32usize, 64, 128] {
                let dict = cover(&text, g, f, size, d, k);
                let z = stored_all(ps, &dict, false) + dict.len();
                if best.as_ref().is_none_or(|b| z < b.0) {
                    best = Some((z, dict));
                }
            }
        }
    }
    let (fast, hc, used) = match &best {
        Some((z, dict)) if *z < none_fast => (*z, (stored_all(ps, dict, true) + dict.len()).min(none_hc), true),
        _ => (none_fast, none_hc, false),
    };
    let fixed = (total / 8).clamp(1 << 10, 32 << 10);
    let (fixed_fast, fixed_hc) = if total >= 4 << 10 {
        let (g, f) = &groups[&8];
        let dict = cover(&text, g, f, fixed, 8, 64);
        ((stored_all(ps, &dict, false) + dict.len()).min(none_fast), (stored_all(ps, &dict, true) + dict.len()).min(none_hc))
    } else {
        (none_fast, none_hc)
    };
    DictResult { fast, hc, fixed_fast, fixed_hc, took_sais, took_sorted, used }
}

// ---- one file -------------------------------------------------------------------------------------------------------

#[derive(Default)]
struct Sums {
    files: usize,
    nodes: usize,
    source: usize,
    source_zstd: usize,
    tape: usize,
    // Today's 16z: whole, and its parts.
    today: [usize; 2],
    today_pieces: [usize; 2],
    today_ckpt: usize,
    today_lines: usize,
    today_index: usize,
    // The block form without text: its pieces by column (codes, shape, lead, lengths), frame records raw.
    block_cols: [[usize; 4]; 2],
    frames: usize,
    lines_blocks: [usize; 2],
    block_total: [usize; 2],
    block_dict: [usize; 2],
    block_dict_fixed: [usize; 2],
    block_dict_files: usize,
    // With text: codes, shape, lead ids, name ids, tail ids; the pools' metadata and bytes.
    text_cols: [[usize; 5]; 2],
    pool_meta: [usize; 2],
    pool_bytes: [usize; 2],
    pool_bytes_zstd: usize,
    pool_once: usize,
    gaps: usize,
    terms: usize,
    text_total: [usize; 2],
    text_dict: [usize; 2],
    text_dict_fixed: [usize; 2],
    text_dict_files: usize,
    // Format 16 as it is, with the text beside it: raw, LZ4 HC, LZ4 HC with a dictionary over the text's pieces.
    f16_text: [usize; 3],
    // The home past the tape: its presence and its auxiliary index; and the tape's own regions.
    presence: usize,
    aux: usize,
    regions: [usize; 6],
    // Format 17 with text, HC, by the text's chunking: no dictionary, the fixed dictionary; chunks; the largest chunk.
    chunked: [[usize; 2]; 6],
    chunks: [usize; 6],
    chunk_max: [usize; 6],
    took_sais: Duration,
    took_sorted: Duration,
    took_encode: Duration,
    took_decode: Duration,
    // Checks.
    overlaps: usize,
    slot_faults: usize,
    last_slot_faults: usize,
    newline_faults: usize,
}

fn measure(name: &str, src: &[u8], t: &[u8], lang: &f16::Lang, s: &mut Sums, verbose: bool) {
    let p = f16::placement(t).unwrap();
    let nd = nodes_of(t, lang);
    let n = nd.code.len();
    if n == 0 {
        return;
    }
    s.files += 1;
    s.nodes += n;
    s.source += src.len();
    s.source_zstd += zstd::bulk::compress(src, 3).unwrap().len();
    s.tape += t.len();
    if p.presence != 0 {
        s.presence += if p.aux == 0 { t.len() } else { p.aux } - p.presence;
    }
    if p.aux != 0 {
        s.aux += t.len() - p.aux;
    }
    // Format 16's regions: header, blocks (codes, slots, gaps, lengths, checkpoints), side lists, newline index.
    s.regions[0] += p.blocks;
    s.regions[1] += p.side[0] - p.blocks;
    s.regions[2] += p.lines - p.side[0];
    s.regions[3] += p.end - p.lines;
    s.regions[4] += t.len().saturating_sub(p.end);

    // Today's 16z.
    let blocks = n.div_ceil(Z);
    let ckpt: usize = (0..blocks).map(|b| (n - b * Z).min(Z).div_ceil(K) * p.cw).sum();
    let lines = p.end - 8 - p.lines;
    let index = blocks * 4 * 9;
    // Today's whole, and its pieces' stored bytes; what every form keeps of it (its header, the side lists' part
    // starts, the padding) is the rest.
    let mut today_file = [0usize; 2];
    let mut keep = [0usize; 2];
    for (h, hc) in [false, true].into_iter().enumerate() {
        let got = std::cell::Cell::new(0usize);
        let z = f16::z_of(t, &|raw: &[u8]| {
            let z = lz4(raw, &[], hc);
            got.set(got.get() + if raw.len() >= 16 && z.len() * 10 <= raw.len() * 9 { z.len() } else { raw.len() });
            z
        })
        .unwrap();
        today_file[h] = z.len();
        keep[h] = z.len() - got.get() - ckpt - lines - index;
        s.today[h] += z.len();
        s.today_pieces[h] += got.get();
    }
    s.today_ckpt += ckpt;
    s.today_lines += lines;
    s.today_index += index;

    // The block form.
    let t0 = Instant::now();
    let w = walk(&nd);
    s.overlaps += w.overlaps;
    let mut block_pieces: Vec<Vec<u8>> = Vec::new();
    let mut frames_raw = 0;
    let mut by_col: Vec<Vec<Vec<u8>>> = vec![Vec::new(); 4];
    for b in 0..blocks {
        let (bs, be) = (b * Z, ((b + 1) * Z).min(n));
        let codes = cells(&nd.code[bs..be]);
        let shape_vals: Vec<u32> = (bs..be).map(|k| u32::from(w.leaf[k]) | w.closes[k] << 1).collect();
        let fr = frame_record(&nd, &w, b, None);
        frames_raw += fr.len();
        let mut shape = cells(&shape_vals);
        shape.extend_from_slice(&fr);
        let lead = cells(&w.lead[bs..be]);
        let lens_vals: Vec<u32> = (bs..be).filter(|&k| w.closes[k] > 0).flat_map(|k| std::iter::once(nd.len[k]).chain(w.tails[k].iter().map(|t| t.1))).collect();
        let lens = cells(&lens_vals);
        for (c, piece) in [codes, shape, lead, lens].into_iter().enumerate() {
            by_col[c].push(piece.clone());
            block_pieces.push(piece);
        }
    }
    s.took_encode += t0.elapsed();
    s.frames += frames_raw;

    // Every block decoded alone, from its own values and its frame record's.
    let t0 = Instant::now();
    for b in 0..blocks {
        let (bs, be) = (b * Z, ((b + 1) * Z).min(n));
        let lens_vals: Vec<u32> = (bs..be).filter(|&k| w.closes[k] > 0).flat_map(|k| std::iter::once(nd.len[k]).chain(w.tails[k].iter().map(|t| t.1))).collect();
        let exits: Vec<(u32, u32)> = (bs..be).filter(|&j| nd.size[j] > 1 && j + nd.size[j] as usize > be).map(|j| (nd.size[j], nd.len[j])).collect();
        let bin = BlockIn { s: bs, e: be, n, closes: &w.closes[bs..be], leaf: &w.leaf[bs..be], lead: &w.lead[bs..be], lens: &lens_vals, entry: &w.entry[b], exits: &exits, first_boundary: w.boundary[bs] };
        let (slots, starts, lens) = decode_block(&bin);
        assert_eq!(starts, nd.start[bs..be], "{name}: block {b}'s starts");
        assert_eq!(lens, nd.len[bs..be], "{name}: block {b}'s lengths");
        for k in bs..be {
            if slots[k - bs] != nd.slot[k] {
                if k + 1 == n {
                    s.last_slot_faults += 1;
                } else {
                    s.slot_faults += 1;
                    if s.slot_faults <= 5 {
                        eprintln!("{name}: node {k}'s slot {} rebuilt as {} (size {}, closes {})", nd.slot[k], slots[k - bs], nd.size[k], w.closes[k]);
                    }
                }
            }
        }
    }
    s.took_decode += t0.elapsed();

    // The newline index as line lengths in blocks of 1,024 lines.
    let ends = line_ends(src);
    assert_eq!(ends.len(), p.newlines as usize, "{name}: the source's newlines are the tape's");
    let line_lens: Vec<u32> = std::iter::once(0).chain(ends.iter().copied()).collect::<Vec<u32>>().windows(2).map(|w| w[1] - w[0]).collect();
    let line_pieces: Vec<Vec<u8>> = line_lens.chunks(1024).map(cells).collect();
    // A piece's index entry: its start, length and kind (9 bytes), and where its side part starts (4).
    let block_index = block_pieces.len() * 13;
    let mut block_file = [0usize; 2];
    for (h, hc) in [false, true].into_iter().enumerate() {
        for (c, col) in by_col.iter().enumerate().take(4) {
            s.block_cols[h][c] += stored_all(col, &[], hc);
        }
        let lb = stored_all(&line_pieces, &[], hc).min(lines);
        s.lines_blocks[h] += lb;
        block_file[h] = keep[h] + block_index + stored_all(&block_pieces, &[], hc) + lb;
        s.block_total[h] += block_file[h];
    }

    // The block form with a dictionary.
    let mut dict_pieces = block_pieces.clone();
    dict_pieces.extend(line_pieces.iter().cloned());
    let dr = with_dictionary(&dict_pieces);
    s.took_sais += dr.took_sais;
    s.took_sorted += dr.took_sorted;
    s.block_dict_files += usize::from(dr.used);
    for (h, (v, f)) in [(dr.fast, dr.fixed_fast), (dr.hc, dr.fixed_hc)].into_iter().enumerate() {
        // The newline index's blocks are always taken here (the dictionary may make them pay).
        let base = keep[h] + block_index + line_pieces.len() * 13;
        s.block_dict[h] += (base + v).min(block_file[h]);
        s.block_dict_fixed[h] += (base + f).min(block_file[h]);
    }
    let block_dict_hc = (keep[1] + block_index + line_pieces.len() * 13 + dr.hc).min(block_file[1]);

    // With text.
    let ps = pieces(&nd, &w, src);
    let rebuilt: Vec<u8> = ps.iter().flat_map(|p| p.1.iter().copied()).collect();
    assert!(rebuilt == src, "{name}: the pieces are the source");
    let gap_list: Vec<&[u8]> = ps.iter().filter(|p| p.0 != 1).map(|p| p.1).collect();
    let term_list: Vec<&[u8]> = ps.iter().filter(|p| p.0 == 1).map(|p| p.1).collect();
    let (gaps, terms) = (Pool::of(&gap_list), Pool::of(&term_list));
    s.gaps += gaps.entries.len();
    s.terms += terms.entries.len();
    // The newlines the pieces count, against the tape's.
    let mut nl = 0usize;
    for (i, p) in ps.iter().enumerate() {
        nl += line_ends(p.1).len();
        if p.1.last() == Some(&b'\r') && ps[i + 1..].iter().find(|q| !q.1.is_empty()).is_some_and(|q| q.1[0] == b'\n') {
            s.newline_faults += 1;
            nl -= 1;
        }
    }
    assert_eq!(nl, p.newlines as usize, "{name}: the pieces' newlines are the tape's");
    // Each block's first line: the newlines of the pieces before its first node's lead gap.
    let mut first_lines = Vec::new();
    {
        let (mut line_before, mut k) = (0u32, 0usize);
        for p in &ps {
            if p.0 == 0 {
                if k % Z == 0 {
                    first_lines.push(line_before);
                }
                k += 1;
            }
            line_before += line_ends(p.1).len() as u32;
        }
    }
    let mut text_pieces: Vec<Vec<u8>> = Vec::new();
    let mut text_by_col: Vec<Vec<Vec<u8>>> = vec![Vec::new(); 5];
    for (b, &first_line) in first_lines.iter().enumerate().take(blocks) {
        let (bs, be) = (b * Z, ((b + 1) * Z).min(n));
        let codes = cells(&nd.code[bs..be]);
        let shape_vals: Vec<u32> = (bs..be).map(|k| u32::from(w.leaf[k]) | w.closes[k] << 1).collect();
        let mut shape = cells(&shape_vals);
        shape.extend_from_slice(&frame_record(&nd, &w, b, Some(first_line)));
        let lead: Vec<u32> = (bs..be).map(|k| gaps.id(&src[w.boundary[k] as usize..nd.start[k] as usize])).collect();
        let names: Vec<u32> = (bs..be).filter(|&k| w.closes[k] > 0).map(|k| terms.id(&src[nd.start[k] as usize..(nd.start[k] + nd.len[k]) as usize])).collect();
        let mut tail = Vec::new();
        for k in (bs..be).filter(|&k| w.closes[k] > 0) {
            let mut end = (nd.start[k] + nd.len[k]) as usize;
            for &(_, tl) in &w.tails[k] {
                tail.push(gaps.id(&src[end..end + tl as usize]));
                end += tl as usize;
            }
        }
        for (c, piece) in [codes, shape, cells(&lead), cells(&names), cells(&tail)].into_iter().enumerate() {
            text_by_col[c].push(piece.clone());
            text_pieces.push(piece);
        }
        // The geometry from the pools' lengths: the block decodes as from its numbers.
        for (x, &g) in lead.iter().enumerate() {
            if let Some(l) = gaps.len_of(g) {
                assert_eq!(l, w.lead[bs + x], "{name}: node {}'s lead gap is its piece's length", bs + x);
            }
        }
    }
    let mut pool_pieces: Vec<Vec<u8>> = Vec::new();
    let (gm, gb, go) = gaps.columns();
    let (tm, tb, to) = terms.columns();
    s.pool_bytes_zstd += [&gb, &go, &tb, &to].iter().map(|c| if c.is_empty() { 0 } else { zstd::bulk::compress(c, 3).unwrap().len() }).sum::<usize>();
    s.pool_once += gaps.once.len() + terms.once.len();
    let mut meta_pieces = Vec::new();
    let mut byte_pieces = Vec::new();
    for c in [gm, tm] {
        meta_pieces.extend(c.chunks(64 << 10).map(<[u8]>::to_vec));
    }
    for c in [gb, go, tb, to] {
        byte_pieces.extend(c.chunks(64 << 10).map(<[u8]>::to_vec));
    }
    pool_pieces.extend(meta_pieces.iter().cloned());
    pool_pieces.extend(byte_pieces.iter().cloned());
    let text_index = (text_pieces.len() + pool_pieces.len()) * 13;
    {
        // Each once-seen piece's block of nodes: a lead gap starts its node's pieces.
        let mut once_by_block: Vec<(Vec<u8>, Vec<u8>)> = vec![(Vec::new(), Vec::new()); blocks];
        let mut k = 0usize;
        for p in &ps {
            if p.0 == 0 {
                k += 1;
            }
            let b = (k.max(1) - 1) / Z;
            let pool = if p.0 == 1 { &terms } else { &gaps };
            if pool.id(p.1) == 0 {
                let (meta, bytes) = &mut once_by_block[b];
                varint(meta, p.1.len() as u64);
                let ends = line_ends(p.1);
                varint(meta, ends.len() as u64);
                for &x in &ends {
                    varint(meta, x as u64);
                }
                bytes.extend_from_slice(p.1);
            }
        }
        let shared = |pool: &Pool| {
            let mut meta = Vec::new();
            for e in &pool.entries {
                varint(&mut meta, e.len() as u64);
                let ends = line_ends(e);
                varint(&mut meta, ends.len() as u64);
                for &x in &ends {
                    varint(&mut meta, x as u64);
                }
            }
            (meta, pool.entries.concat())
        };
        let (gsm, gsb) = shared(&gaps);
        let (tsm, tsb) = shared(&terms);
        let once_meta: Vec<u8> = once_by_block.iter().flat_map(|b| b.0.iter().copied()).collect();
        let once_bytes: Vec<u8> = once_by_block.iter().flat_map(|b| b.1.iter().copied()).collect();
        let dict = fixed_dictionary(&pool_pieces);
        for (c, &(_, size)) in CHUNKINGS.iter().enumerate() {
            let mut chunks: Vec<Vec<u8>> = Vec::new();
            let fixed = if size == 0 { 4 << 10 } else { size };
            for col in [&gsm, &gsb, &tsm, &tsb] {
                chunks.extend(col.chunks(fixed).map(<[u8]>::to_vec));
            }
            if size == 0 {
                for (m, b) in &once_by_block {
                    if !b.is_empty() {
                        chunks.push(m.clone());
                        chunks.push(b.clone());
                    }
                }
            } else {
                for col in [&once_meta, &once_bytes] {
                    chunks.extend(col.chunks(size).map(<[u8]>::to_vec));
                }
            }
            let index = (text_pieces.len() + chunks.len()) * 13;
            let ids = stored_all(&text_pieces, &[], true);
            let plain = stored_all(&chunks, &[], true);
            let with = if dict.is_empty() { plain } else { (stored_all(&chunks, &dict, true) + dict.len()).min(plain) };
            s.chunked[c][0] += keep[1] + index + ids + plain;
            s.chunked[c][1] += keep[1] + index + ids + with;
            s.chunks[c] += chunks.len();
            s.chunk_max[c] = s.chunk_max[c].max(chunks.iter().map(Vec::len).max().unwrap_or(0));
        }
    }
    // The text form keeps today's header and part starts, less the checkpoints, the newline index, today's pieces and
    // index; the source's digest is the pieces'.
    for (h, &kept) in keep.iter().enumerate() {
        let hc = h == 1;
        for (c, col) in text_by_col.iter().enumerate().take(5) {
            s.text_cols[h][c] += stored_all(col, &[], hc);
        }
        s.pool_meta[h] += stored_all(&meta_pieces, &[], hc);
        s.pool_bytes[h] += stored_all(&byte_pieces, &[], hc);
        s.text_total[h] += kept + text_index + stored_all(&text_pieces, &[], hc) + stored_all(&pool_pieces, &[], hc);
    }
    let mut all_text = text_pieces.clone();
    all_text.extend(pool_pieces.iter().cloned());
    {
        // Format 16 keeps its tree raw; the text is the lead, name and tail ids and the pools.
        let mut f16_text: Vec<Vec<u8>> = text_by_col[2..5].iter().flatten().cloned().collect();
        f16_text.extend(pool_pieces.iter().cloned());
        let index = f16_text.len() * 13;
        let raw: usize = f16_text.iter().map(Vec::len).sum();
        let hc = stored_all(&f16_text, &[], true);
        let d = with_dictionary(&f16_text).hc;
        s.f16_text[0] += t.len() + raw;
        s.f16_text[1] += t.len() + index + hc;
        s.f16_text[2] += t.len() + index + d.min(hc);
    }
    let dr = with_dictionary(&all_text);
    s.took_sais += dr.took_sais;
    s.took_sorted += dr.took_sorted;
    s.text_dict_files += usize::from(dr.used);
    for (h, (v, f)) in [(dr.fast, dr.fixed_fast), (dr.hc, dr.fixed_hc)].into_iter().enumerate() {
        s.text_dict[h] += keep[h] + text_index + v;
        s.text_dict_fixed[h] += keep[h] + text_index + f;
    }
    if verbose {
        let z = zstd::bulk::compress(src, 3).unwrap().len();
        eprintln!(
            "{name}: {n} nodes, source {} (zstd {z}); HC: 16z {} + source = {}; block form {}, with a dictionary {}; with text {}, with a dictionary {}",
            src.len(),
            today_file[1],
            today_file[1] + z,
            block_file[1],
            block_dict_hc,
            keep[1] + text_index + stored_all(&all_text, &[], true),
            keep[1] + text_index + dr.hc,
        );
    }
}

fn pct(a: usize, b: usize) -> String {
    format!("{:+.1}%", 100.0 * (a as f64 / b as f64 - 1.0))
}

fn report(what: &str, s: &Sums) {
    eprintln!("\n== {what}: {} files, {} nodes, source {} B (zstd 3: {} B), format 16 tapes {} B", s.files, s.nodes, s.source, s.source_zstd, s.tape);
    eprintln!("checks: overlaps {}, slots rebuilt wrong {} (the last node's: {}), CR/LF split across pieces {}", s.overlaps, s.slot_faults, s.last_slot_faults, s.newline_faults);
    for (h, enc) in ["fast", "HC 12"].iter().enumerate() {
        eprintln!("-- {enc}");
        eprintln!(
            "today's 16z: {} B: pieces {}, checkpoints {}, newline index {}, piece index {}, the rest {}",
            s.today[h],
            s.today_pieces[h],
            s.today_ckpt,
            s.today_lines,
            s.today_index,
            s.today[h] - s.today_pieces[h] - s.today_ckpt - s.today_lines - s.today_index
        );
        let c = s.block_cols[h];
        eprintln!(
            "block form: {} B ({}): codes {}, shape and frame records {} (frame records raw {}), lead gaps {}, lengths {}, newline index in blocks {}",
            s.block_total[h],
            pct(s.block_total[h], s.today[h]),
            c[0],
            c[1],
            s.frames,
            c[2],
            c[3],
            s.lines_blocks[h]
        );
        eprintln!(
            "  with each file's dictionary (best per file, {} of {} files take one): {} B ({} on today, {} on the block form); fixed choices {} B ({})",
            s.block_dict_files,
            s.files,
            s.block_dict[h],
            pct(s.block_dict[h], s.today[h]),
            pct(s.block_dict[h], s.block_total[h]),
            s.block_dict_fixed[h],
            pct(s.block_dict_fixed[h], s.today[h])
        );
        let c = s.text_cols[h];
        eprintln!(
            "with text: {} B: codes {}, shape and frame records {}, lead ids {}, name ids {}, tail ids {}; pools: {} gaps, {} terms seen twice or more, {} pieces once; entries {}, bytes {} (zstd 3: {})",
            s.text_total[h], c[0], c[1], c[2], c[3], c[4], s.gaps, s.terms, s.pool_once, s.pool_meta[h], s.pool_bytes[h], s.pool_bytes_zstd
        );
        let today_src = s.today[h] + s.source_zstd;
        let block_src = s.block_total[h] + s.source_zstd;
        eprintln!(
            "  against tape and source: today's 16z + zstd source {} B; block form + zstd source {} B; with text {} B ({} on today's, {} on the block form's); with text and a dictionary ({} files) {} B ({}), fixed choices {} B ({})",
            today_src,
            block_src,
            s.text_total[h],
            pct(s.text_total[h], today_src),
            pct(s.text_total[h], block_src),
            s.text_dict_files,
            s.text_dict[h],
            pct(s.text_dict[h], today_src),
            s.text_dict_fixed[h],
            pct(s.text_dict_fixed[h], today_src)
        );
    }
    eprintln!(
        "format 17 with text, HC, by the text's chunks (no dictionary / the fixed dictionary, chunks, largest): {}",
        CHUNKINGS.iter().enumerate().map(|(c, (n, _))| format!("{n}: {} / {} ({} / {}), {} chunks, {} B", s.chunked[c][0], s.chunked[c][1], pct(s.chunked[c][0], s.text_total[1]), pct(s.chunked[c][1], s.text_total[1]), s.chunks[c], s.chunk_max[c])).collect::<Vec<_>>().join("; ")
    );
    eprintln!(
        "format 16's tape: header {} B, blocks {} B, side lists {} B, newline index {} B; past it in the home {} B (presence {} B, auxiliary index {} B)",
        s.regions[0], s.regions[1], s.regions[2], s.regions[3], s.regions[4], s.presence, s.aux
    );
    eprintln!(
        "format 16 with text: raw {} B ({} on format 16 + source); text LZ4 HC {} B ({}); text LZ4 HC with a dictionary {} B ({})",
        s.f16_text[0],
        pct(s.f16_text[0], s.tape + s.source),
        s.f16_text[1],
        pct(s.f16_text[1], s.tape + s.source),
        s.f16_text[2],
        pct(s.f16_text[2], s.tape + s.source)
    );
    eprintln!(
        "times: block form encode {:.1?} decode {:.1?} ({:.2} ns a node); dictionaries' groups by libsais {:.1?}, by the sort to the d-mer {:.1?}",
        s.took_encode,
        s.took_decode,
        s.took_decode.as_nanos() as f64 / s.nodes as f64,
        s.took_sais,
        s.took_sorted
    );
}

fn json_lang() -> f16::Lang {
    let entries = rerail_json_aot::ENTRIES.iter().map(|&(kind, field, classes)| rerail_tape_format::tape::Entry { kind, field, flags: 0, alias: None, classes: classes.to_vec() }).collect();
    f16::Lang::new(rerail_tape_format::tape::CodeTable::new(entries), rerail_json_aot::WIDTHS, 1).expect("a language")
}

fn files_under(dir: &std::path::Path, ext: &str, out: &mut Vec<std::path::PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = rd.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            files_under(&p, ext, out);
        } else if p.extension().is_some_and(|e| e == ext) {
            out.push(p);
        }
    }
}

#[test]
#[ignore]
fn z16_next() {
    let verbose = std::env::var_os("RERAIL_Z16_VERBOSE").is_some();
    if let Some(dir) = std::env::var_os("RERAIL_Z16_PY") {
        let mut files = Vec::new();
        files_under(std::path::Path::new(&dir), "py", &mut files);
        let mut s = Sums::default();
        let mut refused = 0;
        for f in &files {
            let src = std::fs::read(f).unwrap();
            let Ok(fin) = rerail_python_lean::tape(&src) else {
                refused += 1;
                continue;
            };
            let t = fin.tape.as_bytes().to_vec();
            let lang = f16::lang(t[f16::head::LANGUAGE]).expect("Python's table");
            measure(&f.display().to_string(), &src, &t, lang, &mut s, verbose);
        }
        report(&format!("Python ({refused} files the lean parser refuses left out)"), &s);
    }
    if let Some(dir) = std::env::var_os("RERAIL_Z16_JSON") {
        let lang = json_lang();
        let mut s = Sums::default();
        for name in ["twitter.json", "citm_catalog.json", "canada.json", "mesh.json", "gsoc-2018.json", "marine_ik.json", "update-center.json", "github_events.json", "apache_builds.json", "instruments.json"] {
            let Ok(f) = std::fs::read(std::path::Path::new(&dir).join(name)) else { continue };
            let mut w = f16::Writer::new(&lang, &f, rerail_tape_format::newlines::Terminators::Newlines, 0, false, true, f.len() / 2 + 16);
            if rerail_json_aot::parse(&rerail_json_aot::padded(&f), f.len(), &mut w).is_err() {
                eprintln!("{name}: does not parse");
                continue;
            }
            let t = w.finish().unwrap().tape.as_bytes().to_vec();
            let mut one = Sums::default();
            measure(name, &f, &t, &lang, &mut one, true);
            report(name, &one);
            measure(name, &f, &t, &lang, &mut s, false);
        }
        report("JSON", &s);
    }
}
