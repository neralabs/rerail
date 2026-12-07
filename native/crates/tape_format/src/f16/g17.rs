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

use super::{Lang, MAGIC17, byte_table, head, presence, u32_at, u64_at};
#[cfg(any(test, feature = "test-hooks"))]
use super::Tape16;
use crate::reads::f16 as r16;
use crate::reads::f17::{self as r, magic, GROUP, GROUP_NO_PLACES, LINE, LINE_GROUP, SIDES, SIDE_BLOCK};
#[cfg(any(test, feature = "test-hooks"))]
use crate::reads::f17::{field_at, ESCAPE, GAPS, LENGTHS, LINE_ENDS, LINE_STEPS, PLACES, SIZES, START, STEPS, STEP_SAME};
use crate::tape::{CodeSet, CodeTable, Tape};
use rerail_clif::view::TapeView;

/// The header's bytes; the groups follow it.
pub const HEAD: usize = 128;
/// Its own fields, u32s (the language tag, mark, newline count, source length and node count where format 16's
/// header has them): where the groups, the side lists' table and the newline index lie, the newline index's length,
/// the tape's end, and its presence's blocks.
pub const GROUPS_AT: usize = 32;
pub(crate) const SIDE_AT: usize = 36;
pub(crate) const LINES_AT: usize = 40;
pub(crate) const LINES_LEN: usize = 44;
pub(crate) const END: usize = 48;
pub(crate) const BLOCKS: usize = 52;
pub(crate) const CODES_AT: usize = 56;
pub(crate) const PLACES_HELD: usize = 60;
pub(crate) const LINE_GROUPS_AT: usize = 64;
/// Where its E list (TS-001) and granule list (TS-002) lie in its home, past its presence and index (`e_list`); 0 for none.
pub const E_AT: usize = 68;
/// The view's format number.
pub const FORMAT: u32 = rerail_reads::view::F17_FORMAT;

/// A home's bytes as 64-byte lines, so its groups lie at cache lines.
#[repr(C, align(64))]
#[derive(Clone, Copy)]
pub struct Line(pub [u8; LINE]);
// SAFETY: 64 bytes, every one a named field's, no address.
unsafe impl crate::Pod for Line {}

#[cfg(any(test, feature = "test-hooks"))]
/// Value `value` of node `x` at byte `at`: the byte, or an escape and its entry in side list `f`.
fn put(out: &mut [u8], side: &mut [Vec<(u32, u32)>; SIDES], at: usize, x: u32, f: usize, value: u32) {
    out[at] = if value < u32::from(ESCAPE) {
        value as u8
    } else {
        side[f].push((x, value));
        ESCAPE
    };
}

#[cfg(any(test, feature = "test-hooks"))]
/// Format 16 home `home` (its tape, and its presence and auxiliary index where it has them) as a format 17 home, read
/// with `lang`'s choices. A converter (the tests' and the lab's): a writer's own comes with the writer ops.
pub fn g17_of(home: &[u8], lang: &Lang) -> Result<Vec<u8>, String> {
    g17_with(home, lang, Holds { places: true, lines: true })
}

/// What a format 17 tape holds past its groups' four fields (AD-008): each node's place (its groups then 12 nodes, not
/// 15), and its line groups.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Holds {
    pub places: bool,
    pub lines: bool,
}

#[cfg(any(test, feature = "test-hooks"))]
/// `g17_of`, holding what `holds` names (places only where the home has an index).
pub fn g17_with(home: &[u8], lang: &Lang, holds: Holds) -> Result<Vec<u8>, String> {
    let t = Tape16::from_bytes(crate::Vector::from(home))?;
    let p = t.placement();
    let v = p.view(lang, 0)?;
    let b: &[u8] = t.home();
    let rd = t.reader(lang)?;
    // Places from the home's index, where it has one and they are held (`aux_index::place`).
    let aux = if holds.places { t.aux_bytes().map(crate::aux_index::AuxIndex::read).transpose()? } else { None };
    let head16: &[u8; 24] = home[8..32].try_into().expect("a format 16 header");
    let nodes = Nodes17 {
        n: t.len(),
        code: |i: usize| rd.code(i),
        start: |i: usize| r16::start_stated(b, &v, i as u32),
        length: |i: usize| r16::length(b, &v, i as u32),
        end: |i: usize| rd.subtree_end(i),
    };
    let (cut, per, _) = lang.device();
    let mut out = lay(&nodes, head16, (cut, per), &b[p.lines..p.end], p.end - 8 - p.lines, holds.lines, aux.as_ref().map(|a| move |c: u32| a.named(c)))?;
    // The home's presence and index after the tape, as they lay after format 16's (`presence::at`).
    let at16 = presence::at(p.end);
    if home.len() > at16 {
        out.resize(presence::at(out.len()), 0);
        out.extend_from_slice(&home[at16..]);
    }
    Ok(out)
}

#[cfg(any(test, feature = "test-hooks"))]
/// The nodes a format 17 tape is laid from, by preorder index: each one's code (its language's number), its start and
/// length as stated, and one past its subtree. A writer's record (`aux_index::Nodes`) or a format 16 tape's reads.
pub struct Nodes17<C, S, L, E> {
    pub n: usize,
    pub code: C,
    pub start: S,
    pub length: L,
    pub end: E,
}

#[cfg(any(test, feature = "test-hooks"))]
/// The format 17 tape of `nodes` (its header's language tag, mark, newline count, source length and node count from
/// `head16`, format 16's bytes 8 to 32), its codes past `cut` a byte and `per` codes a byte (its language's), its newline index the first `lines_len` bytes of
/// `lines` (format 16's; `lines` holds at least the word's room after them, which its reads load), its line groups where `lines_held`, its places where `named` says which codes
/// are named: the tape alone, its end rounded to nothing; its presence and index are laid after it.
///
/// One pass in preorder (AD-010): the subtrees open around a node, each with its named children so far, give its
/// parent and its place (its named siblings before it, `aux_index::place`) with no search; starts only rise in
/// preorder, so its start's line is the last line found moved on; its end lines take the start lines it found.
pub fn lay<C, S, L, E, N>(nodes: &Nodes17<C, S, L, E>, head16: &[u8; 24], (cut, per): (u32, u32), lines: &[u8], lines_len: usize, lines_held: bool, named: Option<N>) -> Result<Vec<u8>, String>
where
    C: Fn(usize) -> u32,
    S: Fn(usize) -> u32,
    L: Fn(usize) -> u32,
    E: Fn(usize) -> usize,
    N: Fn(u32) -> bool,
{
    let n = nodes.n;
    // The newline index read where it lies, as a view of it alone reads it (`view_reads`' `loc_start`).
    let lv = TapeView::default();
    let mut out = vec![0u8; HEAD];
    out[..8].copy_from_slice(MAGIC17);
    out[8..32].copy_from_slice(head16);
    let places_held = named.is_some();
    let gn = if places_held { GROUP } else { GROUP_NO_PLACES } as usize;
    let [sizes, gaps, lengths, steps, places] = [SIZES, GAPS, LENGTHS, STEPS, PLACES].map(|f| field_at(f, gn as u32));
    let groups = n.div_ceil(gn);
    // The code bytes after the groups, at a line: 64 a line, as format 16's code column.
    let codes_at = HEAD + groups * LINE;
    out.resize((codes_at + n).next_multiple_of(LINE), 0);
    // The line groups after them (AD-006): a line a group's first node's start's, and a byte a node after it.
    let line_groups_at = if lines_held { out.len() } else { 0 };
    if lines_held {
        out.resize(line_groups_at + n.div_ceil(LINE_GROUP as usize) * LINE, 0);
    }
    let mut prev_line = 0u32;
    let mut open: Vec<(usize, usize, u32)> = Vec::new();
    let newlines = u32::from_le_bytes(head16[head::NEWLINES - 8..head::NEWLINES - 4].try_into().expect("4 bytes"));
    let next_of = |k: u32| if k < newlines { r16::line_start(lines, &lv, k + 1) } else { u32::MAX };
    let (mut line_at, mut line_from, mut next_line) = (0u32, 0u32, next_of(0));
    let mut start_lines: Vec<u32> = Vec::with_capacity(if lines_held { n } else { 0 });
    // Each field's escapes: (node, value), in node order.
    let mut side: [Vec<(u32, u32)>; SIDES] = Default::default();
    let mut prev = 0u32;
    // The group's nodes so far: (parent, place, its step a step), for a node of a wide family to name an earlier one.
    let mut family: Vec<(Option<usize>, u32, bool)> = Vec::with_capacity(gn);
    for i in 0..n {
        if i % gn == 0 {
            family.clear();
        }
        let x = i as u32;
        let (g, k) = (HEAD + (i / gn) * LINE, i % gn);
        let number = (nodes.code)(i);
        let byte = if number < cut {
            number
        } else {
            let over = number - cut;
            side[r::SIDE_CODES].push((x, over % per));
            cut + over / per
        };
        let byte = u8::try_from(byte).map_err(|_| format!("node {i}'s code {number} past a code byte"))?;
        let start = (nodes.start)(i);
        let end = (nodes.end)(i);
        put(&mut out, &mut side, g + sizes + k, x, r::SIDE_SIZES, (end - i) as u32);
        put(&mut out, &mut side, g + lengths + k, x, r::SIDE_LENGTHS, (nodes.length)(i));
        while open.last().is_some_and(|&(_, e, _)| e <= i) {
            open.pop();
        }
        let is_named = named.as_ref().is_some_and(|named| named(number));
        let (parent, place) = match open.last_mut() {
            Some((q, _, count)) => {
                let place = *count;
                *count += u32::from(is_named);
                (Some(*q), place)
            }
            None => (None, 0),
        };
        open.push((i, end, 0));
        let step = parent.map_or(0, |q| (i - q) as u32);
        // A step or place past a byte: an earlier node of the group with the same parent, if one, names both.
        let same = (step >= u32::from(STEP_SAME) || (places_held && place >= u32::from(STEP_SAME)))
            .then(|| family.iter().position(|&(p, _, direct)| direct && p == parent && parent.is_some()))
            .flatten()
            .filter(|&j| place - family[j].1 < u32::from(ESCAPE - STEP_SAME));
        match same {
            Some(j) => {
                out[g + steps + k] = STEP_SAME - 1 + (k - j) as u8;
                if places_held {
                    out[g + places + k] = STEP_SAME + (place - family[j].1) as u8;
                }
            }
            None => {
                out[g + steps + k] = if step < u32::from(STEP_SAME) {
                    step as u8
                } else {
                    side[r::SIDE_STEPS].push((x, step));
                    ESCAPE
                };
                if places_held {
                    // A place's byte below 240 (above it, a family's mark).
                    out[g + places + k] = if place < u32::from(STEP_SAME) {
                        place as u8
                    } else {
                        side[r::SIDE_PLACES].push((x, place));
                        ESCAPE
                    };
                }
            }
        }
        family.push((parent, place, same.is_none()));
        if k == 0 {
            out[g + START..g + START + 4].copy_from_slice(&start.to_le_bytes());
        } else {
            put(&mut out, &mut side, g + gaps + k, x, r::SIDE_GAPS, start.wrapping_sub(prev));
        }
        out[codes_at + i] = byte;
        prev = start;
        if !lines_held {
            continue;
        }
        if start < line_from {
            // A start before the last one's line (none in a parser's preorder): its line searched for.
            line_at = r16::line(lines, &lv, start);
            (line_from, next_line) = (r16::line_start(lines, &lv, line_at), next_of(line_at));
        }
        while start >= next_line {
            line_at += 1;
            (line_from, next_line) = (next_line, next_of(line_at));
        }
        let line = line_at;
        let (lg, lk) = (line_groups_at + (i / LINE_GROUP as usize) * LINE, i % LINE_GROUP as usize);
        if lk == 0 {
            out[lg..lg + 4].copy_from_slice(&line.to_le_bytes());
        } else {
            let step = line - prev_line;
            out[lg + LINE_STEPS + lk] = if step < u32::from(ESCAPE) {
                step as u8
            } else {
                side[r::SIDE_LINES].push((x, step));
                ESCAPE
            };
        }
        prev_line = line;
        start_lines.push(line);
    }
    // The lines from each node's last leaf's start (its start's line, found above) to its end: two bits, 3 escaping to
    // the side list.
    for i in 0..if lines_held { n } else { 0 } {
        let x = i as u32;
        let lg = line_groups_at + (i / LINE_GROUP as usize) * LINE;
        let lk = i % LINE_GROUP as usize;
        let last = (nodes.end)(i) - 1;
        let ends = r16::line(lines, &lv, (nodes.start)(i) + (nodes.length)(i)) - start_lines[last];
        out[lg + LINE_ENDS + lk / 4] |= (ends.min(3) as u8) << (2 * (lk % 4));
        if ends >= 3 {
            side[r::SIDE_ENDS].push((x, ends));
        }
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
    if lines.len() < lines_len + 8 {
        return Err("a newline index without its word's room".into());
    }
    out.extend_from_slice(&lines[..lines_len]);
    out.extend_from_slice(&[0; 8]);
    let end = out.len();
    for (at, value) in [(GROUPS_AT, HEAD), (SIDE_AT, side_at), (LINES_AT, lines_at), (LINES_LEN, lines_len), (END, end), (BLOCKS, n.div_ceil(super::PART)), (CODES_AT, codes_at), (PLACES_HELD, usize::from(places_held)), (LINE_GROUPS_AT, line_groups_at)] {
        out[at..at + 4].copy_from_slice(&u32::try_from(value).map_err(|_| "a tape past 4 GiB")?.to_le_bytes());
    }
    Ok(out)
}

/// `len` zero bytes at a cache line, in lines of their own: a format 17 writer's tape part (`ops::Writer`), written
/// in place and given out as the tape's home.
pub fn aligned_room(len: usize) -> crate::Vector<u8> {
    aligned_room_in(len, None)
}

/// `aligned_room`, in `room` where one is given (the room a writer's tape part is in, `ops::Writer::out_in`): the
/// tape lies where it is written, and grows there.
pub fn aligned_room_in(len: usize, room: Option<std::sync::Arc<dyn rerail_vector::Room>>) -> crate::Vector<u8> {
    if len == 0 {
        return crate::Vector::new();
    }
    let mut lines = match &room {
        Some(r) => crate::Vector::with_capacity_in(r.clone(), len.div_ceil(LINE)),
        None => crate::Vector::with_capacity(len.div_ceil(LINE)),
    };
    lines.resize(len.div_ceil(LINE), Line([0; LINE]));
    let (region, _) = lines.into_region();
    // SAFETY: the region holds at least `len` written bytes, its own, at a line.
    unsafe { crate::Vector::<u8>::from_region(region, len, room) }
}

/// Where a format 17 home's tape ends and its presence's blocks, from its header: what a reader of its presence alone
/// takes (`StoredPresence`). `None` for a header too short.
pub fn end_and_blocks(buf: &[u8]) -> Option<(usize, usize)> {
    (buf.len() >= HEAD && buf.starts_with(MAGIC17)).then(|| (u32_at(buf, END) as usize, u32_at(buf, BLOCKS) as usize))
}

/// A format 17 home, read where it lies (a room's, the store's, or its writer's): its groups at cache lines where its
/// home is at one (`aligned`, and every room's).
#[derive(Clone)]
pub struct Tape17 {
    buf: crate::home::Home,
    n: usize,
    mark: u8,
    source_len: u64,
    newlines: u32,
    at: [usize; 9],
    presence: usize,
    aux: usize,
    e: usize,
}

impl Tape17 {
    /// Bytes in hand as a home at a cache line, in 64-byte lines (`Line`): a copy, for bytes nothing placed (a
    /// converter's, a test's).
    pub fn aligned(bytes: &[u8]) -> crate::home::Home {
        let mut room = aligned_room(bytes.len());
        // Bytes in hand into lines; the room's bytes, `bytes.len()` of them.
        room.copy_from_slice(bytes);
        crate::home::Home::from(room)
    }

    /// Bytes in hand loaded at a cache line (`aligned`), checked (`from_home`).
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        Self::from_home(Self::aligned(bytes))
    }

    /// Home `buf` read where it lies, checked (`Head17::of`).
    pub fn from_home(buf: impl Into<crate::home::Home>) -> Result<Self, String> {
        let buf: crate::home::Home = buf.into();
        let Head17 { n, mark, source_len, newlines, at, presence, aux, e, home_len: _ } = Head17::of(&buf)?;
        Ok(Tape17 { buf, n, mark, source_len, newlines, at, presence, aux, e })
    }

    fn head(&self) -> Head17 {
        Head17 {
            n: self.n,
            mark: self.mark,
            source_len: self.source_len,
            newlines: self.newlines,
            at: self.at,
            presence: self.presence,
            aux: self.aux,
            e: self.e,
            home_len: self.buf.len(),
        }
    }

    /// Where its home's presence and index end: its E list's start, else its end.
    fn home_end(&self) -> usize {
        if self.e != 0 { self.e } else { self.buf.len() }
    }
}

/// A format 17 home's header, read and checked where its bytes lie.
#[derive(Clone, Copy)]
struct Head17 {
    n: usize,
    mark: u8,
    source_len: u64,
    newlines: u32,
    at: [usize; 9],
    presence: usize,
    aux: usize,
    /// Its E list's start (`E_AT`), 0 for none.
    e: usize,
    /// Total byte length of the home buffer (populated into `TapeView::tape_len`).
    home_len: usize,
}

/// Where a format 17 home's presence and index end: its E list's start (`E_AT`), else its end.
pub fn home_end(buf: &[u8]) -> usize {
    let e = if buf.len() >= HEAD && buf.starts_with(MAGIC17) { u32_at(buf, E_AT) as usize } else { 0 };
    if e != 0 && e <= buf.len() { e } else { buf.len() }
}

/// The view (`Tape17::view`) of the format 17 home `bytes`, read where they lie (a room's in a slab), checked as
/// `Tape17::from_home` checks it: no home made, nothing copied.
pub fn view_of(bytes: &[u8], lang: &Lang) -> Result<TapeView, String> {
    Head17::of(bytes)?.view(lang)
}

/// The format 17 home `bytes` read where they lie (a slot's, a room's), with `lang`'s choices: checked as
/// `Tape17::from_home` and `Tape17::reader` check it, nothing copied (format 16's `read_in_place`).
pub fn read_in_place<'a>(bytes: &'a [u8], lang: &'a Lang) -> Result<F17<'a>, String> {
    let h = Head17::of(bytes)?;
    let presence = (h.presence != 0).then(|| &bytes[h.presence..if h.aux == 0 { home_end(bytes) } else { h.aux }]);
    presence::of_lang(presence, lang)?;
    Ok(F17 { t: h, b: bytes, lang, view: h.view(lang)? })
}

impl Head17 {
    /// Its header, its regions within it, its side lists' starts in order and within their entries, its presence.
    fn of(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < HEAD || !bytes.starts_with(MAGIC17) {
            return Err("not a format 17 tape".into());
        }
        let n = usize::try_from(u64_at(bytes, head::NODES)?).ok().filter(|&n| n < 1 << 30).ok_or("a tape of too many nodes")?;
        let at: [usize; 9] = std::array::from_fn(|k| u32_at(bytes, GROUPS_AT + 4 * k) as usize);
        let [groups_at, side_at, lines_at, lines_len, end, blocks, codes_at, held, line_groups_at] = at;
        let bad = || "a format 17 tape's regions do not fit it".to_owned();
        if held > 1 {
            return Err(bad());
        }
        let groups = n.div_ceil(if held == 1 { GROUP } else { GROUP_NO_PLACES } as usize);
        let groups_bytes = groups.checked_mul(LINE).ok_or_else(bad)?;
        let expected_codes_at = groups_at.checked_add(groups_bytes).ok_or_else(bad)?;
        let codes_end = codes_at.checked_add(n).and_then(|x| x.checked_next_multiple_of(LINE)).ok_or_else(bad)?;
        let lines_fit = if line_groups_at == 0 {
            side_at == codes_end
        } else {
            let lg_bytes = n.div_ceil(LINE_GROUP as usize).checked_mul(LINE).ok_or_else(bad)?;
            line_groups_at == codes_end && line_groups_at.checked_add(lg_bytes) == Some(side_at)
        };
        let side_dir_end = side_at.checked_add(8 * SIDES).ok_or_else(bad)?;
        let lines_end = lines_at.checked_add(lines_len).ok_or_else(bad)?;
        let expected_end = lines_end.checked_add(8).ok_or_else(bad)?;
        if groups_at != HEAD
            || codes_at != expected_codes_at
            || !lines_fit
            || side_dir_end > lines_at
            || expected_end != end
            || end > bytes.len()
            || blocks != n.div_ceil(super::PART)
        {
            return Err(bad());
        }
        let side_blocks = n.div_ceil(SIDE_BLOCK as usize);
        let starts_bytes = (side_blocks + 1).checked_mul(4).ok_or_else(bad)?;
        for f in 0..SIDES {
            let (starts, entries) = (u32_at(bytes, side_at + 8 * f) as usize, u32_at(bytes, side_at + 8 * f + 4) as usize);
            if starts < side_dir_end || starts.checked_add(starts_bytes) != Some(entries) || entries > lines_at {
                return Err(bad());
            }
            // Its blocks' starts, from 0 and never falling, the last within the tape: read in place, as a reader in a
            // phase that takes nothing from the heap opens a tape (the delta twins' `heap_watch`).
            let mut last = 0;
            for k in 0..=side_blocks {
                let x = u32_at(bytes, starts + 4 * k) as usize;
                if (k == 0 && x != 0) || x < last {
                    return Err(bad());
                }
                last = x;
            }
            if entries.checked_add(8usize.checked_mul(last).ok_or_else(bad)?).is_none_or(|e| e > lines_at) {
                return Err(bad());
            }
        }
        let (mark, source_len, newlines) = (bytes[head::MARK], u64_at(bytes, head::SOURCE_LEN)?, u32_at(bytes, head::NEWLINES));
        if newlines == u32::MAX {
            return Err(bad());
        }
        crate::newlines::check(&bytes[lines_at..lines_end], source_len)?;
        if crate::newlines::count(&bytes[lines_at..lines_end]) != Some(newlines) {
            return Err("a newline index whose count is not its header's".into());
        }
        let e_at = u32_at(bytes, E_AT) as usize;
        let (presence, aux) = if e_at != 0 {
            if e_at < end || !e_at.is_multiple_of(8) || e_at + 24 > bytes.len() {
                return Err(bad());
            }
            let mut cursor = e_at + 24;
            for k in 0..2 {
                let (starts, entries) = (u32_at(bytes, e_at + 8 * k) as usize, u32_at(bytes, e_at + 8 * k + 4) as usize);
                let starts_bytes = (side_blocks + 1).checked_mul(4).ok_or_else(bad)?;
                let starts_end = starts.checked_add(starts_bytes).ok_or_else(bad)?;
                if starts != cursor || starts_end != entries || entries > bytes.len() {
                    return Err(bad());
                }
                let mut last = 0usize;
                for blk in 0..=side_blocks {
                    let x = u32_at(bytes, starts + 4 * blk) as usize;
                    if (blk == 0 && x != 0) || x < last {
                        return Err(bad());
                    }
                    last = x;
                }
                cursor = entries.checked_add(8usize.checked_mul(last).ok_or_else(bad)?).ok_or_else(bad)?;
                if cursor > bytes.len() {
                    return Err(bad());
                }
            }
            let (g_entries, g_count) = (u32_at(bytes, e_at + 16) as usize, u32_at(bytes, e_at + 20) as usize);
            if g_entries != 0 {
                if g_entries != cursor {
                    return Err(bad());
                }
                cursor = g_entries.checked_add(8usize.checked_mul(g_count).ok_or_else(bad)?).ok_or_else(bad)?;
            } else if g_count != 0 {
                return Err(bad());
            }
            if cursor != bytes.len() {
                return Err(bad());
            }
            presence::find_before_e(&bytes[..e_at], end, blocks)?
        } else {
            presence::find(bytes, end, blocks)?
        };
        Ok(Head17 { n, mark, source_len, newlines, at, presence, aux, e: e_at, home_len: bytes.len() })
    }

    fn group_nodes(&self) -> u32 {
        if self.at[7] == 1 { GROUP } else { GROUP_NO_PLACES }
    }

    fn view(&self, lang: &Lang) -> Result<TapeView, String> {
        if self.mark != lang.revision {
            return Err(format!("a tape of revision {}, read with revision {}", self.mark, lang.revision));
        }
        let (cut, per, _) = lang.device();
        let at = |x: usize| x as u32;
        Ok(TapeView {
            nodes: at(self.n),
            format: FORMAT,
            columns: [at(self.at[0]), at(self.at[1]), at(self.at[6]), at(self.at[7]), at(self.at[8])],
            // Its groups' nodes, and the magic that divides by it (`reads::f17::S::group`).
            stride: self.group_nodes(),
            side: [magic(self.group_nodes()), 0, 0, 0],
            cut,
            per,
            source_len: u32::try_from(self.source_len).map_err(|_| "a source past 4 GiB")?,
            lines: at(self.at[2]),
            line_count: self.newlines + 1,
            presence: at(self.presence),
            tape_len: u32::try_from(self.home_len).map_err(|_| "a tape past 4 GiB")?,
            ..Default::default()
        })
    }
}

impl Tape17 {

    /// Where its presence lies in its home (0 for none).
    pub(super) fn presence_at(&self) -> usize {
        self.presence
    }

    /// Its home, given back (`Written::into_own`).
    pub fn into_home(self) -> crate::home::Home {
        self.buf
    }

    /// Its home's bytes.
    #[inline(always)]
    pub fn bytes(&self) -> &[u8] {
        &self.buf
    }
    /// Its home's bytes, as the store keeps them (format 16's `extent`).
    pub fn extent(&self) -> &[u8] {
        &self.buf
    }
    /// Where its bytes are.
    pub fn home(&self) -> &crate::home::Home {
        &self.buf
    }
    /// The source's length.
    pub fn source_len(&self) -> u64 {
        self.source_len
    }
    /// The language tag its header names.
    pub fn tag(&self) -> u8 {
        self.buf[head::LANGUAGE]
    }
    /// Its ERROR and MISSING nodes, in preorder, as its writer listed them, read in its home; `None` where its home
    /// holds no presence.
    pub fn faults(&self) -> Option<&[u32]> {
        self.presence_bytes().and_then(presence::faults_in_place)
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
    /// Its E/granule list's start offset in its home, or 0 if none.
    pub(super) fn e_at(&self) -> usize {
        self.e
    }
    /// Its presence's unpadded byte range `(start, end)` in its home, if it has one.
    pub(super) fn presence_range(&self) -> Option<(usize, usize)> {
        (self.presence != 0).then(|| {
            let end = self.presence.saturating_add(presence::len_at(self.bytes(), self.presence) as usize).min(self.home_end());
            (self.presence, end)
        })
    }
    /// Its auxiliary index's bytes in its home, if it has one.
    pub fn aux_bytes(&self) -> Option<&[u8]> {
        (self.aux != 0 && self.aux <= self.home_end()).then(|| &self.bytes()[self.aux..self.home_end()])
    }
    /// Its presence's bytes in its home, if it has one.
    pub fn presence_bytes(&self) -> Option<&[u8]> {
        (self.presence != 0 && self.presence <= self.home_end()).then(|| {
            let end = if self.aux != 0 {
                self.aux
            } else if self.e != 0 {
                self.presence.saturating_add(presence::len_at(self.bytes(), self.presence) as usize)
            } else {
                self.home_end()
            }
            .min(self.home_end())
            .max(self.presence);
            &self.bytes()[self.presence..end]
        })
    }
    /// Its groups' first byte's address (a multiple of 64 where its home is at a cache line).
    pub fn groups_addr(&self) -> usize {
        self.bytes().as_ptr() as usize + self.at[0]
    }

    /// The view its reads take (`reads::f17`): its groups at `columns[0]`, its side lists' table at `columns[1]`, its
    /// newline index and presence, and `lang`'s code choices.
    pub fn view(&self, lang: &Lang) -> Result<TapeView, String> {
        self.head().view(lang)
    }

    /// What it holds past its groups' four fields (AD-008).
    pub fn holds(&self) -> Holds {
        Holds { places: self.at[7] == 1, lines: self.at[8] != 0 }
    }

    /// The nodes a group holds: 12 with places, 15 without (AD-008).
    pub fn group_nodes(&self) -> u32 {
        if self.at[7] == 1 { GROUP } else { GROUP_NO_PLACES }
    }

    /// Read with `lang`'s choices, in place.
    pub fn reader<'a>(&'a self, lang: &'a Lang) -> Result<F17<'a>, String> {
        presence::of_lang(self.presence_bytes(), lang)?;
        Ok(F17 { t: self.head(), b: self.bytes(), lang, view: self.view(lang)? })
    }
}

impl std::fmt::Debug for Tape17 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Tape17").field("nodes", &self.n).field("bytes", &self.buf.len()).field("holds", &self.holds()).finish()
    }
}

/// A format 17 tape read in place, through the reads written once (`reads::f17::S`).
#[derive(Clone, Copy)]
pub struct F17<'a> {
    /// Its header, checked.
    t: Head17,
    /// Its home's bytes, held so a read takes no call to find them.
    b: &'a [u8],
    lang: &'a Lang,
    view: TapeView,
}

impl F17<'_> {
    #[inline(always)]
    fn s(&self) -> r::S<'_> {
        r::S { t: self.b, v: &self.view }
    }
    /// The line (from 0) byte `x` of the source lies in, by its newline index.
    pub fn line(&self, x: u32) -> u32 {
        r16::line(self.b, &self.view, x)
    }
    /// Its view, for the views' reads (`view_reads::Tape::standalone`).
    pub fn view(&self) -> &TapeView {
        &self.view
    }
}

impl Tape for F17<'_> {
    #[inline(always)]
    fn len(&self) -> usize {
        self.t.n
    }
    fn has_kind(&self, block: u32, kind: u16) -> bool {
        crate::reads::has_kind(self.b, &self.view, block, u32::from(kind)) != 0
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
        let size = self.s().size(i as u32) as usize;
        if rerail_reads::TRUST_MAPPED { i + size } else { i.saturating_add(size).min(self.t.n) }
    }
    #[inline(always)]
    fn held_place(&self, i: usize) -> Option<u32> {
        self.s().place(i as u32)
    }
    #[inline(always)]
    fn held_e(&self, i: usize) -> Option<Option<u32>> {
        (self.t.e != 0).then(|| e_find(self.b, self.t.e, 0, i as u32))
    }
    #[inline(always)]
    fn held_e_escaped(&self, i: usize) -> Option<bool> {
        (self.t.e != 0).then(|| e_find(self.b, self.t.e, 1, i as u32).is_some())
    }
    #[inline(always)]
    fn held_g_len(&self) -> Option<usize> {
        if self.t.e == 0 {
            return None;
        }
        if !rerail_reads::TRUST_MAPPED && self.t.e.checked_add(24).is_none_or(|e| e > self.b.len()) {
            return None;
        }
        let entries = u32_at(self.b, self.t.e + 16) as usize;
        if entries == 0 {
            return None;
        }
        let count = u32_at(self.b, self.t.e + 20) as usize;
        if !rerail_reads::TRUST_MAPPED {
            if count > self.t.n {
                return None;
            }
            let end = entries.checked_add(count.checked_mul(8)?)?;
            if end > self.b.len() {
                return None;
            }
        }
        Some(count)
    }
    #[inline(always)]
    fn held_g(&self, k: usize) -> (u32, u32) {
        if !rerail_reads::TRUST_MAPPED && self.t.e.checked_add(20).is_none_or(|e| e > self.b.len()) {
            return (0, 0);
        }
        let entries = u32_at(self.b, self.t.e + 16) as usize;
        let Some(at) = k.checked_mul(8).and_then(|off| entries.checked_add(off)) else {
            return (0, 0);
        };
        if !rerail_reads::TRUST_MAPPED && at.checked_add(8).is_none_or(|e| e > self.b.len()) {
            return (0, 0);
        }
        (u32_at(self.b, at), u32_at(self.b, at + 4))
    }
    #[inline(always)]
    fn held_line(&self, i: usize) -> Option<u32> {
        self.s().line(i as u32)
    }
    #[inline(always)]
    fn held_end_line(&self, i: usize) -> Option<u32> {
        self.s().end_line(i as u32)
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
        let size = s.size(i as u32) as usize;
        let end = if rerail_reads::TRUST_MAPPED { i + size } else { i.saturating_add(size).min(self.t.n) };
        (s.number(i as u32), end)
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
    /// A group at a time, in vectors (`f17::Kept`).
    fn preorder_kept<'s>(&'s self, first: usize, pass: &'s crate::tape::CodeBits) -> impl Iterator<Item = r::Read> + 's {
        let s = self.s();
        let from = (first as u32).min(s.v.nodes);
        let to = if from < s.v.nodes { from.saturating_add(s.size(from)).min(s.v.nodes) } else { s.v.nodes };
        s.kept(from, to, pass.bytes(s.v.cut, s.v.per))
    }
    /// One sequential reader (`f17::Walk`): starts from the one before's, escapes by cursor.
    fn preorder_reads(&self, first: usize) -> impl Iterator<Item = (u32, usize, u64)> + '_ {
        let s = self.s();
        let from = (first as u32).min(s.v.nodes);
        let to = if from < s.v.nodes { from.saturating_add(s.size(from)).min(s.v.nodes) } else { s.v.nodes };
        s.walk(from, to).map(|(code, end, start)| (code, end as usize, u64::from(start)))
    }
    /// A group's parents, its steps checked in one vector compare (`f17::S::parents`, AD-009).
    #[inline]
    fn each_parent(&self, from: usize, to: usize, mut f: impl FnMut(usize, Option<usize>)) {
        self.s().parents(from as u32, to.min(self.t.n) as u32, |i, p| f(i as usize, (p != crate::reads::NONE).then_some(p as usize)));
    }
    fn match_groups(&self, set: &CodeSet, f: impl FnMut(usize, u64)) {
        self.match_groups_in(set, &|_| true, f);
    }
    /// A presence block (`PART` nodes) at a time: its code bytes, 64 to a line, through format 16's nibble tables
    /// (`code_groups`, in place); a code byte past the cutoff, where the set holds a number past it, by the codes' side
    /// list's entries in the block.
    fn match_groups_in(&self, set: &CodeSet, block: &dyn Fn(u32) -> bool, mut f: impl FnMut(usize, u64)) {
        let (byte, tail) = byte_table(self.lang, set);
        let b = self.b;
        let n = self.t.n;
        let codes = &b[self.t.at[6]..self.t.at[6] + n];
        let (cut, per, _) = self.lang.device();
        let (starts, entries) = (u32_at(b, self.t.at[1]) as usize, u32_at(b, self.t.at[1] + 4) as usize);
        const BATCH_PARTS: usize = 64; // 64 KB contiguous run per SME2 streaming entry
        const WORDS_PER_PART: usize = super::PART / 64;
        let mut batch_m = [0u64; BATCH_PARTS * WORDS_PER_PART];
        let total_blks = n.div_ceil(super::PART);
        let mut blk = 0usize;
        while blk < total_blks {
            if !block(blk as u32) {
                blk += 1;
                continue;
            }
            // Coalesce contiguous accepted `PART` blocks (up to 64 KB) into one bulk SME2/AVX-512 scan.
            let run_start = blk;
            let mut run_end = blk + 1;
            while run_end < total_blks && run_end - run_start < BATCH_PARTS && block(run_end as u32) {
                run_end += 1;
            }
            let from = run_start * super::PART;
            let to = (run_end * super::PART).min(n);
            let run_words = (to - from).div_ceil(64);
            super::code_groups_bulk(&codes[from..to], &byte, &mut batch_m[..run_words]);
            if tail {
                for b_idx in run_start..run_end {
                    let b_from = b_idx * super::PART;
                    let b_to = (b_from + super::PART).min(n);
                    let w_base = (b_idx - run_start) * WORDS_PER_PART;
                    let s_at = starts.saturating_add(4 * b_idx);
                    if !rerail_reads::TRUST_MAPPED && s_at.saturating_add(8) > b.len() {
                        continue;
                    }
                    let (e_lo, e_hi) = (u32_at(b, s_at) as usize, u32_at(b, s_at + 4) as usize);
                    if !rerail_reads::TRUST_MAPPED
                        && (e_lo > e_hi
                            || e_hi - e_lo > super::PART
                            || entries.checked_add(e_hi.saturating_mul(8)).is_none_or(|e| e > b.len()))
                    {
                        continue;
                    }
                    for e in e_lo..e_hi {
                        let at = entries + 8 * e;
                        let (x, low) = (u32_at(b, at) as usize, u32_at(b, at + 4));
                        if x < b_from || x >= b_to {
                            continue;
                        }
                        let byte = u32::from(codes[x]);
                        if byte < cut {
                            continue;
                        }
                        let number = cut.wrapping_add((byte - cut).wrapping_mul(per)).wrapping_add(low);
                        batch_m[w_base + (x - b_from) / 64] |= u64::from(set.contains(number)) << ((x - b_from) % 64);
                    }
                }
            }
            for (k, &word) in batch_m[..run_words].iter().enumerate() {
                f(from + 64 * k, word);
            }
            blk = run_end;
        }
    }
}


/// What a language's node path tables (decision 0722) say of each slot, by its parent's kind code and the child's
/// field: 0 the parent's table lacks the field, 1 listed, 2 listed and kind-grouped; a kind with no table has no row.
/// Made by the engine from its path tables (`set_e_planner`), read by the writer's E list (`e_list`, TS-001).
pub struct EPlan {
    pub fields: usize,
    /// Each kind code's row in `slots`, `u32::MAX` for a kind with no table.
    pub rows: Vec<u32>,
    pub slots: Vec<u8>,
}

impl EPlan {
    pub fn slot(&self, kind: u16, field: u16) -> Option<u8> {
        let row = *self.rows.get(usize::from(kind))?;
        (row != u32::MAX).then(|| self.slots.get(row as usize * self.fields + usize::from(field)).copied().unwrap_or(0))
    }
}

static E_PLANNER: std::sync::OnceLock<fn(u8) -> Option<EPlan>> = std::sync::OnceLock::new();

/// What each kind is to a document's granules (decision 0083 §3; facts' `granules::kind_flags`: 1 a definition, 2 a
/// wrapper, 4 a body, 8 a container's owner), by kind code. Made by the engine (`set_g_planner`), read by the writer's
/// granule list (`lists`, TS-002).
pub struct GPlan {
    pub flags: Vec<u8>,
}

static G_PLANNER: std::sync::OnceLock<fn(u8) -> Option<GPlan>> = std::sync::OnceLock::new();

/// The engine's maker of a language's `GPlan`, by tape tag: a tape of a language without one holds no granule list,
/// and its node paths cut their granules themselves (facts' `granules::table_cut`).
pub fn set_g_planner(f: fn(u8) -> Option<GPlan>) {
    let _ = G_PLANNER.set(f);
}

fn g_plan(tag: u8) -> Option<&'static GPlan> {
    static PLANS: [std::sync::OnceLock<Option<GPlan>>; 256] = [const { std::sync::OnceLock::new() }; 256];
    PLANS[usize::from(tag)].get_or_init(|| G_PLANNER.get().and_then(|f| f(tag))).as_ref()
}

/// What the writer's lists read of a node's code, one entry a code (`codes`): so a node is one load, no entry decoded.
#[derive(Clone, Copy, Default)]
struct Code {
    named: bool,
    extra: bool,
    /// Its kind, `u16::MAX` for an error.
    kind: u16,
    field: u16,
    /// Its granule flags (`GPlan`), 0 for an error.
    g: u8,
}

/// Language `tag`'s codes as the lists read them, made once from its table, its named codes and its `GPlan`.
fn codes(tag: u8, lang: &Lang) -> &'static [Code] {
    static CODES: [std::sync::OnceLock<Vec<Code>>; 256] = [const { std::sync::OnceLock::new() }; 256];
    CODES[usize::from(tag)].get_or_init(|| {
        let (table, named, gp) = (lang.table(), lang.named_codes(), g_plan(tag));
        (0..table.len() as u32).map(|c| {
            let e = table.entry(c);
            let error = e.flags & crate::CODE_ERROR != 0;
            Code {
                named: named.get(c as usize / 64).is_some_and(|w| w >> (c % 64) & 1 != 0),
                extra: e.flags & crate::CODE_EXTRA != 0,
                kind: if error { u16::MAX } else { e.kind },
                field: e.field,
                g: if error { 0 } else { gp.and_then(|p| p.flags.get(usize::from(e.kind)).copied()).unwrap_or(0) },
            }
        }).collect()
    })
}

/// The engine's maker of a language's `EPlan`, by tape tag (`boot`): a tape of a language without one holds no E
/// list, and its node paths make the list themselves (`paths::EOrds::of`).
pub fn set_e_planner(f: fn(u8) -> Option<EPlan>) {
    let _ = E_PLANNER.set(f);
}

/// Language `tag`'s plan, made once: a fixed table of its grammar, as `f16::lang`'s.
fn e_plan(tag: u8) -> Option<&'static EPlan> {
    static PLANS: [std::sync::OnceLock<Option<EPlan>>; 256] = [const { std::sync::OnceLock::new() }; 256];
    PLANS[usize::from(tag)].get_or_init(|| E_PLANNER.get().and_then(|f| f(tag))).as_ref()
}

/// List `k` (0 the ordinals, 1 the escaped parents) of the E list at `e`: node `i`'s value, if it has one.
#[inline(always)]
fn e_find(b: &[u8], e: usize, k: usize, i: u32) -> Option<u32> {
    let head = e.checked_add(8 * k)?;
    if !rerail_reads::TRUST_MAPPED && head.checked_add(8).is_none_or(|x| x > b.len()) {
        return None;
    }
    let (starts, entries) = (u32_at(b, head) as usize, u32_at(b, head + 4) as usize);
    let blk = (i / SIDE_BLOCK) as usize;
    let s_at = starts.checked_add(4 * blk)?;
    if !rerail_reads::TRUST_MAPPED && s_at.checked_add(8).is_none_or(|x| x > b.len()) {
        return None;
    }
    let (mut lo, mut hi) = (u32_at(b, s_at) as usize, u32_at(b, s_at + 4) as usize);
    let end = hi;
    if !rerail_reads::TRUST_MAPPED && (lo >= end || entries.checked_add(end.checked_mul(8)?).is_none_or(|x| x > b.len())) {
        return None;
    }
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if u32_at(b, entries + 8 * mid) < i { lo = mid + 1 } else { hi = mid }
    }
    (lo < end && u32_at(b, entries + 8 * lo) == i).then(|| u32_at(b, entries + 8 * lo + 4))
}

/// The lists format 17's writer lays after a home's presence and index (laid at `at`, a multiple of 8 past its end),
/// or `None` for a language without an `EPlan`. Its header: the E list's two (starts, entries) pairs, then the granule
/// list's (entries, count), entries 0 for none.
///
/// - The E list (TS-001): each path child's E ordinal (decision 0722 §2: among its slot's children of its kind where
///   the slot is kind-grouped, else among its slot's), listed where its step codes one and it is not its held place,
///   or its path siblings either side do not show that its slot holds more than one (its field's others past
///   another's); each listed parent with a path child in a field its table lacks. Each list's starts a block of
///   `SIDE_BLOCK` nodes, then its entries, as the side lists are laid. A node path's step is then a few reads
///   (`paths::step_at`).
/// - The granule list (TS-002): each granule's start past the root's and its parent granule (0 the root's), in
///   preorder: the granules of decision 0083 §3, unfolded, as facts' `granules::cut` makes them over the document's
///   named nodes. A document's node paths read them (`granules::granule_cut`), no walk of its nodes.
///
/// One preorder walk of the tape, a frame for each open node: its children's counts for the E list, the granule rule's
/// state (its granule, and whether it and its named parent start one). Memory as deep as the tree, a node one load of
/// its code (`codes`).
pub fn e_list(home: &[u8], lang: &Lang, at: usize) -> Result<Option<Vec<u8>>, String> {
    lists(home, lang, at, true)
}

#[cfg(any(test, feature = "test-hooks"))]
/// `e_list` without its granule list: what the granules cost the writer, measured (`measure_e_steps`).
pub fn e_list_alone(home: &[u8], lang: &Lang, at: usize) -> Result<Option<Vec<u8>>, String> {
    lists(home, lang, at, false)
}

/// An open node of the lists' walk.
struct Frame {
    node: u32,
    end: u32,
    /// Its kind for its children's slots (`u16::MAX` for an error), and whether one is in a field its table lacks.
    kind: u16,
    esc: bool,
    /// Where its children's entries start in the walk's `kids`, `in_field` and `in_kind`.
    kids: u32,
    fields: u32,
    kinds: u32,
    /// Named: the granule rule reads it (an anonymous node's frame is the E list's only).
    named: bool,
    root: bool,
    /// Its granule flags, whether it starts a granule or a wrapper claimed it, its granule, the child its wrapper
    /// claims (`u32::MAX` for none).
    g: u8,
    started: bool,
    gran: u32,
    claim: u32,
    /// Its named parent's flags and whether that starts or was claimed (`up` for whether it has one).
    up: bool,
    up_g: u8,
    up_started: bool,
}

fn lists(home: &[u8], lang: &Lang, at: usize, granules: bool) -> Result<Option<Vec<u8>>, String> {
    const DEF: u8 = 1;
    const WRAPPER: u8 = 2;
    const BODY: u8 = 4;
    const OWNER: u8 = 8;
    let tag = home[head::LANGUAGE];
    let Some(plan) = e_plan(tag) else { return Ok(None) };
    let granules = granules && g_plan(tag).is_some();
    let t = read_in_place(home, lang)?;
    let n = t.len();
    let codes = codes(tag, lang);
    let code = |x: usize| codes.get(t.code(x) as usize).copied().unwrap_or_default();
    let mut differ: Vec<(u32, u32)> = Vec::new();
    let mut escaped: Vec<(u32, u32)> = Vec::new();
    let mut gs: Vec<(u32, u32)> = Vec::new();
    let mut in_field: Vec<(u16, u32)> = Vec::new();
    let mut in_kind: Vec<((u16, u16), u32)> = Vec::new();
    let mut kids: Vec<(u32, u32, u16, bool)> = Vec::new();
    let mut stack: Vec<Frame> = Vec::new();
    let mut root = u32::MAX;
    // A closed node's children, settled: each one's entry where its step needs one; its escape.
    let mut close = |f: Frame, kids: &mut Vec<(u32, u32, u16, bool)>, in_field: &mut Vec<(u16, u32)>, in_kind: &mut Vec<((u16, u16), u32)>| {
        let (ks, fs) = (&kids[f.kids as usize..], &in_field[f.fields as usize..]);
        for (i, &(c, ord, field, grouped)) in ks.iter().enumerate() {
            let coded = grouped || fs.iter().any(|x| x.0 == field && x.1 > 1);
            // A reader sees a slot of more than one by the node's path siblings either side (`shown`); where they do
            // not show it (its field's others past another field's child), the entry does.
            let shown = grouped || ks.get(i + 1).is_some_and(|x| x.2 == field) || ord > 0 && i > 0 && ks[i - 1].2 == field;
            if coded && (Some(ord) != t.held_place(c as usize) || !shown) {
                differ.push((c, ord));
            }
        }
        if f.esc {
            escaped.push((f.node, 0));
        }
        kids.truncate(f.kids as usize);
        in_field.truncate(f.fields as usize);
        in_kind.truncate(f.kinds as usize);
    };
    for x in 0..n {
        while stack.last().is_some_and(|f| f.end as usize <= x) {
            let f = stack.pop().expect("an open node");
            close(f, &mut kids, &mut in_field, &mut in_kind);
        }
        let cx = code(x);
        // The E list: a path child of its parent (the open node above it).
        if cx.named && !cx.extra
            && let Some(p) = stack.last_mut() {
                let slot = plan.slot(p.kind, cx.field);
                p.esc |= slot == Some(0);
                let grouped = slot == Some(2);
                let field = cx.field;
                let k = match in_field[p.fields as usize..].iter_mut().find(|e| e.0 == field) {
                    Some(e) => { e.1 += 1; e.1 - 1 }
                    None => { in_field.push((field, 1)); 0 }
                };
                let ord = if grouped {
                    match in_kind[p.kinds as usize..].iter_mut().find(|e| e.0 == (field, cx.kind)) {
                        Some(e) => { e.1 += 1; e.1 - 1 }
                        None => { in_kind.push(((field, cx.kind), 1)); 0 }
                    }
                } else { k };
                kids.push((x as u32, ord, field, grouped));
            }
        // The granules: a named node, by its named parent's frame.
        let (mut started, mut gran, mut claim, mut up) = (false, 0u32, u32::MAX, None::<(u8, bool)>);
        if cx.named && granules {
            match stack.iter().rev().find(|f| f.named) {
                None => {
                    if root == u32::MAX {
                        root = x as u32;
                    }
                }
                Some(q) => {
                    up = Some((q.g, q.started));
                    let owner = q.up && q.up_g & OWNER != 0 && q.up_started;
                    let in_container = q.root || (q.g & BODY != 0 && q.up && owner);
                    let claimed = q.claim == x as u32;
                    let mut start = (cx.g & DEF != 0 && !claimed) || in_container;
                    if cx.g & WRAPPER != 0 {
                        // Its first named child that is a definition: named descendants with no named node between.
                        let (end, mut c) = (t.subtree_end(x), x + 1);
                        while c < end {
                            let cc = code(c);
                            if cc.named {
                                if cc.g & DEF != 0 {
                                    claim = c as u32;
                                    start = true;
                                    break;
                                }
                                c = t.subtree_end(c);
                            } else {
                                c += 1;
                            }
                        }
                    }
                    if claimed {
                        start = false;
                    }
                    started = start || claimed;
                    gran = if start {
                        gs.push((x as u32, q.gran));
                        gs.len() as u32
                    } else {
                        q.gran
                    };
                }
            }
        }
        let end = t.subtree_end(x);
        if end > x + 1 {
            stack.push(Frame {
                node: x as u32,
                end: end as u32,
                kind: cx.kind,
                esc: false,
                kids: kids.len() as u32,
                fields: in_field.len() as u32,
                kinds: in_kind.len() as u32,
                named: cx.named,
                root: x as u32 == root,
                g: cx.g,
                started,
                gran,
                claim,
                up: up.is_some(),
                up_g: up.map_or(0, |u| u.0),
                up_started: up.is_some_and(|u| u.1),
            });
        }
    }
    while let Some(f) = stack.pop() {
        close(f, &mut kids, &mut in_field, &mut in_kind);
    }
    // By node: entries were settled as their parents closed.
    differ.sort_unstable();
    escaped.sort_unstable();
    let blocks = n.div_ceil(SIDE_BLOCK as usize);
    let mut out = vec![0u8; 24];
    for (k, list) in [&differ, &escaped].into_iter().enumerate() {
        let starts = at + out.len();
        let mut j = 0;
        for blk in 0..=blocks {
            while j < list.len() && (list[j].0 as usize) < blk * SIDE_BLOCK as usize {
                j += 1;
            }
            out.extend_from_slice(&(j as u32).to_le_bytes());
        }
        let entries = at + out.len();
        for &(node, value) in list.iter() {
            out.extend_from_slice(&node.to_le_bytes());
            out.extend_from_slice(&value.to_le_bytes());
        }
        out[8 * k..8 * k + 4].copy_from_slice(&(starts as u32).to_le_bytes());
        out[8 * k + 4..8 * k + 8].copy_from_slice(&(entries as u32).to_le_bytes());
    }
    if granules {
        let entries = at + out.len();
        out[16..20].copy_from_slice(&(entries as u32).to_le_bytes());
        out[20..24].copy_from_slice(&(gs.len() as u32).to_le_bytes());
        for (x, q) in gs {
            out.extend_from_slice(&x.to_le_bytes());
            out.extend_from_slice(&q.to_le_bytes());
        }
    }
    Ok(Some(out))
}
