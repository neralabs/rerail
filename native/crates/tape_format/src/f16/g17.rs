//! Format 17 (AD-004): a tape's nodes in groups of 12, each group one 64-byte line that holds everything a point read
//! of its nodes takes (`reads::f17`): its first node's start, then a byte a node of code, subtree size, gap, length and
//! step back to the parent, 255 escaping a value to its field's side list. A point read (kind, size, span, parent)
//! reads one line, and a second only for an escaped value; nothing is decoded and no index is searched.
//!
//! The groups start at a multiple of 64 bytes in the home, and the home is held in 64-byte lines (`Line`), so every
//! group is one cache line (two to one of Apple's 128-byte lines).
//!
//! A home: its header (`HEAD` bytes), the groups, the side lists' table and lists, the newline index (format 16's, as
//! it is), then its presence and auxiliary index where it has them, as a format 16 home lays them after its tape.

use super::{Lang, MAGIC17, Tape16, byte_table, head, presence, u32_at, u64_at, NIBBLE_HIGH, NIBBLE_LOW, ByteSet};
use crate::reads::f16 as r16;
use crate::reads::f17::{self as r, CODES, ESCAPE, GAPS, GROUP, LENGTHS, LINE, SIDES, SIDE_BLOCK, SIZES, START, STEPS};
use crate::tape::{CodeSet, CodeTable, Tape};
use rerail_clif::view::TapeView;

/// The header's bytes; the groups follow it.
pub const HEAD: usize = 128;
/// Its own fields, u32s (the language tag, mark, newline count, source length and node count where format 16's
/// header has them): where the groups, the side lists' table and the newline index lie, the newline index's length,
/// the tape's end, and its presence's blocks.
const GROUPS_AT: usize = 32;
const SIDE_AT: usize = 36;
const LINES_AT: usize = 40;
const LINES_LEN: usize = 44;
const END: usize = 48;
const BLOCKS: usize = 52;
/// The view's format number.
pub const FORMAT: u32 = 17;

/// A home's bytes as 64-byte lines, so its groups lie at cache lines.
#[repr(C, align(64))]
#[derive(Clone, Copy)]
pub struct Line(pub [u8; LINE]);
// SAFETY: 64 bytes, every one a named field's, no address.
unsafe impl crate::Pod for Line {}

/// Format 16 home `home` (its tape, and its presence and auxiliary index where it has them) as a format 17 home, read
/// with `lang`'s choices. A converter (the tests' and the lab's): a writer's own comes with the writer ops.
pub fn g17_of(home: &[u8], lang: &Lang) -> Result<Vec<u8>, String> {
    let t = Tape16::from_bytes(crate::Vector::from(home))?;
    let p = t.placement();
    let v = p.view(lang, 0)?;
    let b: &[u8] = t.home();
    let rd = t.reader(lang)?;
    let n = t.len();
    let (cut, per, _) = lang.device();
    let mut out = vec![0u8; HEAD];
    out[..8].copy_from_slice(MAGIC17);
    out[8..HEAD.min(head::NODES + 8)].copy_from_slice(&home[8..head::NODES + 8]);
    let groups = n.div_ceil(GROUP as usize);
    out.resize(HEAD + groups * LINE, 0);
    // Each field's escapes: (node, value), in node order.
    let mut side: [Vec<(u32, u32)>; SIDES] = Default::default();
    let mut prev = 0u32;
    for i in 0..n {
        let x = i as u32;
        let (g, k) = (HEAD + (i / GROUP as usize) * LINE, i % GROUP as usize);
        let number = rd.code(i);
        let byte = if number < cut {
            number
        } else {
            let over = number - cut;
            side[r::SIDE_CODES].push((x, over % per));
            cut + over / per
        };
        let byte = u8::try_from(byte).map_err(|_| format!("node {i}'s code {number} past a code byte"))?;
        let start = r16::start_stated(b, &v, x);
        let mut put = |at: usize, f: usize, value: u32| {
            out[g + at + k] = if value < u32::from(ESCAPE) {
                value as u8
            } else {
                side[f].push((x, value));
                ESCAPE
            };
        };
        put(SIZES, r::SIDE_SIZES, (rd.subtree_end(i) - i) as u32);
        put(LENGTHS, r::SIDE_LENGTHS, r16::length(b, &v, x));
        put(STEPS, r::SIDE_STEPS, rd.parent(i).map_or(0, |q| (i - q) as u32));
        if k == 0 {
            out[g + START..g + START + 4].copy_from_slice(&start.to_le_bytes());
        } else {
            put(GAPS, r::SIDE_GAPS, start.wrapping_sub(prev));
        }
        out[g + CODES + k] = byte;
        prev = start;
    }
    // The side lists: a table of (starts, entries) a field, then each field's starts (a u32 a block of `SIDE_BLOCK`
    // nodes, and one more) and entries.
    let side_at = out.len();
    out.resize(side_at + 8 * SIDES, 0);
    let side_blocks = n.div_ceil(SIDE_BLOCK as usize);
    for (f, list) in side.iter().enumerate() {
        let starts = out.len();
        let mut k = 0;
        for blk in 0..=side_blocks {
            while k < list.len() && (list[k].0 as usize) < blk * SIDE_BLOCK as usize {
                k += 1;
            }
            out.extend_from_slice(&(k as u32).to_le_bytes());
        }
        let entries = out.len();
        for &(node, value) in list {
            out.extend_from_slice(&node.to_le_bytes());
            out.extend_from_slice(&value.to_le_bytes());
        }
        out[side_at + 8 * f..side_at + 8 * f + 4].copy_from_slice(&(starts as u32).to_le_bytes());
        out[side_at + 8 * f + 4..side_at + 8 * f + 8].copy_from_slice(&(entries as u32).to_le_bytes());
    }
    // The newline index as format 16 holds it, with its word's room.
    out.resize(out.len().next_multiple_of(8), 0);
    let lines_at = out.len();
    let lines = &b[p.lines..p.end - 8];
    out.extend_from_slice(lines);
    out.extend_from_slice(&[0; 8]);
    let end = out.len();
    for (at, value) in [(GROUPS_AT, HEAD), (SIDE_AT, side_at), (LINES_AT, lines_at), (LINES_LEN, lines.len()), (END, end), (BLOCKS, p.block_count())] {
        out[at..at + 4].copy_from_slice(&u32::try_from(value).map_err(|_| "a tape past 4 GiB")?.to_le_bytes());
    }
    // The home's presence and index after the tape, as they lay after format 16's (`presence::at`).
    let at16 = presence::at(p.end);
    if home.len() > at16 {
        out.resize(presence::at(end), 0);
        out.extend_from_slice(&home[at16..]);
    }
    Ok(out)
}

/// A format 17 home, held in 64-byte lines (`Line`): its groups at cache lines.
pub struct Tape17 {
    lines: crate::Vector<Line>,
    len: usize,
    n: usize,
    mark: u8,
    source_len: u64,
    newlines: u32,
    at: [usize; 6],
    presence: usize,
    aux: usize,
}

impl Tape17 {
    /// The home `bytes` loaded into lines (a load: the bytes as they are, where its reads read them), checked: its
    /// header, its regions within it, its side lists' starts in order and within their entries, its presence.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < HEAD || !bytes.starts_with(MAGIC17) {
            return Err("not a format 17 tape".into());
        }
        let n = usize::try_from(u64_at(bytes, head::NODES)?).ok().filter(|&n| n < 1 << 30).ok_or("a tape of too many nodes")?;
        let at: [usize; 6] = std::array::from_fn(|k| u32_at(bytes, GROUPS_AT + 4 * k) as usize);
        let [groups_at, side_at, lines_at, lines_len, end, blocks] = at;
        let groups = n.div_ceil(GROUP as usize);
        let bad = || "a format 17 tape's regions do not fit it".to_owned();
        if groups_at != HEAD || side_at != groups_at + groups * LINE || side_at + 8 * SIDES > lines_at || lines_at + lines_len + 8 != end || end > bytes.len() || blocks != n.div_ceil(super::PART) {
            return Err(bad());
        }
        let side_blocks = n.div_ceil(SIDE_BLOCK as usize);
        for f in 0..SIDES {
            let (starts, entries) = (u32_at(bytes, side_at + 8 * f) as usize, u32_at(bytes, side_at + 8 * f + 4) as usize);
            if starts + 4 * (side_blocks + 1) != entries || entries > lines_at {
                return Err(bad());
            }
            let s: Vec<usize> = (0..=side_blocks).map(|k| u32_at(bytes, starts + 4 * k) as usize).collect();
            if s[0] != 0 || s.windows(2).any(|w| w[0] > w[1]) || entries + 8 * s[side_blocks] > lines_at {
                return Err(bad());
            }
        }
        let (presence, aux) = presence::find(bytes, end, blocks)?;
        let mut lines = crate::Vector::with_capacity(bytes.len().div_ceil(LINE));
        lines.resize(bytes.len().div_ceil(LINE), Line([0; LINE]));
        // SAFETY: the lines' bytes, at least `bytes.len()` of them.
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), lines.as_mut_ptr().cast::<u8>(), bytes.len()) };
        Ok(Tape17 { lines, len: bytes.len(), n, mark: bytes[head::MARK], source_len: u64_at(bytes, head::SOURCE_LEN)?, newlines: u32_at(bytes, head::NEWLINES), at, presence, aux })
    }

    /// Its home's bytes.
    pub fn bytes(&self) -> &[u8] {
        // SAFETY: the lines' first `len` bytes, written by the load.
        unsafe { std::slice::from_raw_parts(self.lines.as_ptr().cast::<u8>(), self.len) }
    }
    pub fn len(&self) -> usize {
        self.n
    }
    pub fn is_empty(&self) -> bool {
        self.n == 0
    }
    /// Where its newline index starts in its home (`Tape16::lines_at`).
    pub fn lines_at(&self) -> usize {
        self.at[2]
    }
    /// Its auxiliary index's bytes in its home, if it has one.
    pub fn aux_bytes(&self) -> Option<&[u8]> {
        (self.aux != 0).then(|| &self.bytes()[self.aux..])
    }
    /// Its presence's bytes in its home, if it has one.
    pub fn presence_bytes(&self) -> Option<&[u8]> {
        (self.presence != 0).then(|| &self.bytes()[self.presence..if self.aux == 0 { self.len } else { self.aux }])
    }
    /// Its groups' first byte's address (a multiple of 64).
    pub fn groups_addr(&self) -> usize {
        self.bytes().as_ptr() as usize + self.at[0]
    }

    /// The view its reads take (`reads::f17`): its groups at `columns[0]`, its side lists' table at `columns[1]`, its
    /// newline index and presence, and `lang`'s code choices.
    pub fn view(&self, lang: &Lang) -> Result<TapeView, String> {
        if self.mark != lang.revision {
            return Err(format!("a tape of revision {}, read with revision {}", self.mark, lang.revision));
        }
        let (cut, per, _) = lang.device();
        let at = |x: usize| x as u32;
        Ok(TapeView {
            nodes: at(self.n),
            format: FORMAT,
            columns: [at(self.at[0]), at(self.at[1]), 0, 0, 0],
            cut,
            per,
            source_len: u32::try_from(self.source_len).map_err(|_| "a source past 4 GiB")?,
            lines: at(self.at[2]),
            line_count: self.newlines + 1,
            presence: at(self.presence),
            ..Default::default()
        })
    }

    /// Read with `lang`'s choices, in place.
    pub fn reader<'a>(&'a self, lang: &'a Lang) -> Result<F17<'a>, String> {
        presence::of_lang(self.presence_bytes(), lang)?;
        Ok(F17 { t: self, lang, view: self.view(lang)? })
    }
}

/// A format 17 tape read in place, through the reads written once (`reads::f17::S`).
#[derive(Clone, Copy)]
pub struct F17<'a> {
    t: &'a Tape17,
    lang: &'a Lang,
    view: TapeView,
}

impl F17<'_> {
    #[inline(always)]
    fn s(&self) -> r::S<'_> {
        r::S { t: self.t.bytes(), v: &self.view }
    }
    /// The line (from 0) byte `x` of the source lies in, by its newline index.
    pub fn line(&self, x: u32) -> u32 {
        r16::line(self.t.bytes(), &self.view, x)
    }
    /// Its view, for the views' reads (`view_reads::Tape::standalone`).
    pub fn view(&self) -> &TapeView {
        &self.view
    }

    /// Bit `j` set where the code byte of group `g`'s node `j` (of 12) is in `set` (bytes below the cutoff).
    #[cfg(target_arch = "aarch64")]
    #[inline(always)]
    fn group_bits(line: &[u8; LINE], set: &ByteSet) -> u64 {
        use core::arch::aarch64::*;
        const WEIGHT: [u8; 16] = [1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128];
        // SAFETY: NEON is the target's baseline; the loads are within the line (bytes 4..20) and the tables' 16.
        unsafe {
            let x = vld1q_u8(line.as_ptr().add(CODES));
            let lo = vandq_u8(x, vdupq_n_u8(15));
            let hi = vshrq_n_u8::<4>(x);
            let a = vtstq_u8(vqtbl1q_u8(vld1q_u8(set.low.as_ptr()), lo), vqtbl1q_u8(vld1q_u8(NIBBLE_LOW.as_ptr()), hi));
            let b = vtstq_u8(vqtbl1q_u8(vld1q_u8(set.high.as_ptr()), lo), vqtbl1q_u8(vld1q_u8(NIBBLE_HIGH.as_ptr()), hi));
            let m = vandq_u8(vorrq_u8(a, b), vld1q_u8(WEIGHT.as_ptr()));
            (u64::from(vaddv_u8(vget_low_u8(m))) | u64::from(vaddv_u8(vget_high_u8(m))) << 8) & 0xfff
        }
    }

    #[cfg(not(target_arch = "aarch64"))]
    #[inline(always)]
    fn group_bits(line: &[u8; LINE], set: &ByteSet) -> u64 {
        (0..GROUP as usize).fold(0, |m, j| {
            let b = line[CODES + j];
            let (lo, hi) = (usize::from(b & 15), b >> 4);
            let hit = if hi < 8 { set.low[lo] >> hi } else { set.high[lo] >> (hi - 8) } & 1;
            m | u64::from(hit) << j
        })
    }
}

impl Tape for F17<'_> {
    #[inline(always)]
    fn len(&self) -> usize {
        self.t.n
    }
    fn has_kind(&self, block: u32, kind: u16) -> bool {
        crate::reads::has_kind(self.t.bytes(), &self.view, block, u32::from(kind)) != 0
    }
    #[inline(always)]
    fn table(&self) -> &CodeTable {
        &self.lang.table
    }
    #[inline(always)]
    fn code(&self, i: usize) -> u32 {
        self.s().number(i as u32)
    }
    #[inline(always)]
    fn subtree_end(&self, i: usize) -> usize {
        i + self.s().size(i as u32) as usize
    }
    #[inline(always)]
    fn parent(&self, i: usize) -> Option<usize> {
        let p = self.s().parent(i as u32);
        (p != crate::reads::NONE).then_some(p as usize)
    }
    #[inline(always)]
    fn start(&self, i: usize) -> u64 {
        u64::from(self.s().start(i as u32))
    }
    #[inline(always)]
    fn end(&self, i: usize) -> u64 {
        u64::from(self.s().end(i as u32))
    }
    #[inline(always)]
    fn code_and_end(&self, i: usize) -> (u32, usize) {
        let s = self.s();
        (s.number(i as u32), i + s.size(i as u32) as usize)
    }
    #[inline(always)]
    fn span(&self, i: usize) -> (u64, u64) {
        let (a, b) = self.s().span(i as u32);
        (u64::from(a), u64::from(b))
    }
    #[inline(always)]
    fn start_next(&self, i: usize, prev_start: u64) -> u64 {
        u64::from(self.s().start_next(i as u32, prev_start as u32))
    }
    #[inline(always)]
    fn end_with_start(&self, i: usize, start: u64) -> u64 {
        start + u64::from(self.s().length(i as u32))
    }
    fn match_groups(&self, set: &CodeSet, f: impl FnMut(usize, u64)) {
        self.match_groups_in(set, &|_| true, f);
    }
    /// A presence block (`PART` nodes) at a time: each group's 12 code bytes tested at once (NEON's nibble tables, as
    /// format 16's 64), placed at their nodes' bits; a code byte past the cutoff, where the set holds a number past
    /// it, read whole.
    fn match_groups_in(&self, set: &CodeSet, block: &dyn Fn(u32) -> bool, mut f: impl FnMut(usize, u64)) {
        let (byte, tail) = byte_table(self.lang, set);
        let s = self.s();
        let n = self.t.n;
        let g = GROUP as usize;
        let cut = self.lang.device().0;
        for blk in 0..n.div_ceil(super::PART) {
            if !block(blk as u32) {
                continue;
            }
            let (from, to) = (blk * super::PART, ((blk + 1) * super::PART).min(n));
            let mut m = [0u64; super::PART / 64 + 1];
            for grp in from / g..=(to - 1) / g {
                let (line, _) = s.group((grp * g) as u32);
                let mut bits = Self::group_bits(line, &byte);
                if tail {
                    for j in 0..g {
                        let x = grp * g + j;
                        if x < n && u32::from(line[CODES + j]) >= cut && set.contains(s.number(x as u32)) {
                            bits |= 1 << j;
                        }
                    }
                }
                let first = grp * g;
                let (bits, off) = if first < from { (bits >> (from - first), 0) } else { (bits, first - from) };
                let (w, b) = (off / 64, off % 64);
                m[w] |= bits << b;
                if b > 64 - g {
                    m[w + 1] |= bits >> (64 - b);
                }
            }
            let count = (to - from).div_ceil(64);
            if (to - from) % 64 != 0 {
                m[count - 1] &= (1u64 << ((to - from) % 64)) - 1;
            }
            for (k, &word) in m[..count].iter().enumerate() {
                f(from + 64 * k, word);
            }
        }
    }
}
