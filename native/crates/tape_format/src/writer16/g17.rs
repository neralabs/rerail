//! Format 17's ops (AD-011): the writer's ops over its state where the tape is format 17 (`G17`), each node written
//! into its group where it lies in the tape's part, as the ops are called: one pass, no record laid after, no tape of
//! another format made first.
//!
//! An open writes all a group holds of its node that its open knows: its code byte (in the codes' part, laid after
//! the groups at the end), its start or gap, its step back to its parent and its place among its named siblings (its
//! parent's frame counts them), its line where the tape holds lines (a cursor moved along the newline index: starts
//! only rise in preorder), its presence bits and its fault. Its close writes the rest: its subtree's size, its length
//! and its end's lines. A value past its byte is escaped (255) to its side list: the side lists are laid in node order,
//! so an escape is kept as written (node, value, list) and marked in its list's mask, and `finish17` places each kept
//! entry at its rank among its list's marked nodes, as format 16's writers from the middle place theirs (decision 0726):
//! no sort. A rewrite (`retag`, `set_start`) marks or clears a node's bit, and the last entry kept for it wins.
//!
//! The groups, the codes, the line groups and the side lists are format 17's (`f16::g17`, the reads' `f17`); the
//! newline index is format 16's, as written at `begin`.

use super::{ERROR_CODE, FAULT, KIND_MASK, NONE, OPEN, R, State, fail, part};
use super::{copy, ld8, ld32, ld64, present, st8, st32, st64, zero};
use crate::f16::g17::{BLOCKS, CODES_AT, END, GROUPS_AT, HEAD, LINES_AT, LINES_LEN, LINE_GROUPS_AT, PLACES_HELD, SIDE_AT};
use crate::reads::f16 as r16;
use crate::reads::f17::{ESCAPE, GROUP, GROUP_NO_PLACES, LINE, LINE_ENDS, LINE_GROUP, LINE_STEPS, SIDE_BLOCK, SIDES, START, STEP_SAME, field_at};
use crate::reads::f17::{GAPS, LENGTHS, PLACES, SIZES, STEPS};
use crate::reads::f17::{SIDE_CODES, SIDE_ENDS, SIDE_GAPS, SIDE_LENGTHS, SIDE_LINES, SIDE_PLACES, SIDE_SIZES, SIDE_STEPS};
use rerail_clif::view::TapeView;

/// The state's flags: the tape is format 17 (`super::G17`), holding each node's place, holding its line groups.
pub const HOLDS_PLACES: u32 = 16;
pub const HOLDS_LINES: u32 = 32;

/// A kept escape's bytes: its node with its list in the top 3 bits, then its value (u32s).
pub const KEPT: u64 = 8;
/// The nodes a format 17 writer takes: an index below it leaves a kept entry's list its 3 bits.
pub const MAX_NODES17: u32 = 1 << 29;
const LIST_SHIFT: u32 = 29;
/// The most escapes an open keeps (code, gap, step, place, line), and a close (size, length, end lines): a node's,
/// what a run of nodes reserves (`rooms`).
pub const KEPT_OPEN: u64 = 5 * KEPT;
pub const KEPT_CLOSE: u64 = 3 * KEPT;
pub const KEPT_NODE: u64 = KEPT_OPEN + KEPT_CLOSE;
/// The masks' bytes for 64 nodes: a word a list.
pub const MASK_WORDS: u64 = 8 * SIDES as u64;

/// The ops' variables (`part::VARS17`): the line cursor at the last node's start (its line, the line's start, the
/// next line's start, and that node's line), the edits that left places or the presence to be made again at the end,
/// and the group's nodes so far, for a node of a wide family to name an earlier one (`g17::lay`'s `family`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Vars17 {
    pub line_at: u32,
    pub line_from: u32,
    pub next_line: u32,
    pub prev_line: u32,
    pub dirty: u32,
    /// The group's nodes that name their parent themselves (a bit a node of the group).
    pub family_direct: u32,
    pub family_parent: [u32; 16],
    pub family_place: [u32; 16],
}

/// A run of nodes given at once (`State::run17`, `w_run17`): `n` nodes in preorder from the next on, node `j` of number
/// `numbers[j]` at `starts[j]`, its subtree `sizes[j]` nodes, all in the run, closed at `ends[j]`; or open after the
/// run where `sizes[j]` is 0. The open nodes whose subtrees end before the run are closed before it.
#[repr(C)]
pub struct Run17 {
    pub numbers: *const u32,
    pub starts: *const u32,
    pub sizes: *const u32,
    pub ends: *const u32,
    pub n: u32,
}

/// `Vars17::dirty`: a retag changed a closed node's namedness (places made again at the end), or a code's kind
/// (the presence and faults made again).
const PLACES_DIRTY: u32 = 1;
const PRESENCE_DIRTY: u32 = 2;

/// The room format 17's node-indexed parts need for `nodes` nodes, holding places and lines as `places` and
/// `lines_held` say, `words` presence bytes a presence (blocks' kept where `blocks`): by part, bytes. The kept escapes
/// and the faults are a node's at most each (`KEPT_NODE`, 4 bytes), added by their writer to what they hold.
pub fn rooms(nodes: usize, lines_held: bool, places: bool, words: usize, blocks: bool) -> [(usize, usize); 5] {
    let gn = if places { GROUP } else { GROUP_NO_PLACES } as usize;
    [
        (part::OUT, HEAD + nodes.div_ceil(gn) * LINE),
        (part::CODES17, nodes),
        (part::LINES17, if lines_held { nodes.div_ceil(LINE_GROUP as usize) * LINE } else { 0 }),
        (part::MASKS17, nodes.div_ceil(64) * MASK_WORDS as usize),
        (part::PRESENCE, words * (1 + if blocks { 1 + nodes.div_ceil(super::Z as usize) } else { 0 })),
    ]
}

impl State {
    /// Format 17's variables, read.
    fn vars(&self) -> &Vars17 {
        // SAFETY: the VARS17 part holds a `Vars17` (`begin`), the state's alone.
        unsafe { &*(self.part(part::VARS17) as *const Vars17) }
    }
    /// Format 17's variables, written: through the state's one `&mut`, so no two are live at once (it was a `&mut`
    /// from `&self`, which nothing kept from aliasing another).
    fn vars_mut(&mut self) -> &mut Vars17 {
        // SAFETY: the VARS17 part holds a `Vars17` (`begin`), the state's alone, borrowed as the state is.
        unsafe { &mut *(self.part(part::VARS17) as *mut Vars17) }
    }

    /// Whether `finish17` makes every node's step and place again (`PLACES_DIRTY`).
    pub fn places_again(&self) -> bool {
        self.vars().dirty & PLACES_DIRTY != 0
    }

    fn holds_places(&self) -> bool {
        self.flags & HOLDS_PLACES != 0
    }

    fn holds_lines(&self) -> bool {
        self.flags & HOLDS_LINES != 0
    }

    /// Nodes a group.
    fn gn(&self) -> u32 {
        if self.holds_places() { GROUP } else { GROUP_NO_PLACES }
    }

    /// Node `i`'s group's address, and its place in it.
    fn group(&self, i: u32) -> (usize, usize) {
        let gn = self.gn();
        (self.part(part::OUT) + HEAD + (i / gn) as usize * LINE, (i % gn) as usize)
    }

    /// Node `i`'s line group's address, and its place in it.
    fn line_group(&self, i: u32) -> (usize, usize) {
        (self.part(part::LINES17) + (i / LINE_GROUP) as usize * LINE, (i % LINE_GROUP) as usize)
    }

    /// List `f`'s mask word of node `x`.
    fn mask_word(&self, f: usize, x: u32) -> usize {
        self.part(part::MASKS17) + ((x / 64) as usize * SIDES + f) * 8
    }

    /// Whether number `c` is named (the NAMED17 part, a bit a number).
    fn named17(&self, c: u32) -> bool {
        let w = (c / 64) as u64;
        // SAFETY: the named codes' words, `len` bytes of them.
        8 * w < self.len(part::NAMED17) && unsafe { ld64(self.part(part::NAMED17) + 8 * w as usize) } >> (c % 64) & 1 != 0
    }

    /// The newline index, with the word's room after it its reads load.
    fn newline_index(&self) -> &[u8] {
        // SAFETY: the LINES part's bytes and the 8 past them every part keeps.
        unsafe { std::slice::from_raw_parts(self.part(part::LINES) as *const u8, self.len(part::LINES) as usize + 8) }
    }

    /// Line `k`'s successor's start, or past every position for the last line.
    fn next_of(&self, k: u32) -> u32 {
        if k < self.newlines { r16::line_start(self.newline_index(), &TapeView::default(), k + 1) } else { u32::MAX }
    }

    /// Node `x`'s mark in list `f` cleared.
    unsafe fn unescape(&self, f: usize, x: u32) {
        let a = self.mask_word(f, x);
        // SAFETY: the node's mask word, made at its first node.
        unsafe {
            let w = ld64(a);
            let bit = 1u64 << (x % 64);
            if w & bit != 0 {
                st64(a, w & !bit);
            }
        }
    }

    /// Node `x`'s value `v` in list `f`: marked, and kept.
    unsafe fn escape(&mut self, f: usize, x: u32, v: u32) -> R {
        let len = self.len(part::KEPT17);
        self.room(part::KEPT17, len + KEPT)?;
        // SAFETY: the node's mask word; the kept entries' room, checked.
        unsafe {
            let a = self.mask_word(f, x);
            st64(a, ld64(a) | 1u64 << (x % 64));
            let k = self.part(part::KEPT17) + len as usize;
            st32(k, x | (f as u32) << LIST_SHIFT);
            st32(k + 4, v);
        }
        self.set_len(part::KEPT17, len + KEPT);
        Ok(())
    }

    /// Node `x`'s value `v` at byte `at`: the byte where it is below `limit`, else an escape to list `f`.
    #[inline(always)]
    unsafe fn put17(&mut self, f: usize, at: usize, x: u32, v: u32, limit: u8) -> R {
        // SAFETY: the caller's: `at` in its group or line group.
        unsafe {
            if v < u32::from(limit) {
                st8(at, v);
                self.unescape(f, x);
                Ok(())
            } else {
                st8(at, u32::from(ESCAPE));
                self.escape(f, x, v)
            }
        }
    }

    /// Node `x`'s value in list `f` as kept last, where its mark says it is escaped.
    unsafe fn kept_value(&self, f: usize, x: u32) -> u32 {
        let base = self.part(part::KEPT17);
        let mut k = self.len(part::KEPT17);
        let key = x | (f as u32) << LIST_SHIFT;
        // SAFETY: the kept entries, `len` bytes of them.
        unsafe {
            while k >= KEPT {
                k -= KEPT;
                let e = base + k as usize;
                if ld32(e) == key {
                    return ld32(e + 4);
                }
            }
        }
        0
    }

    /// Node `x`'s value at byte `at` (list `f`'s where escaped).
    unsafe fn value17(&self, f: usize, at: usize, x: u32) -> u32 {
        // SAFETY: the caller's.
        unsafe {
            let b = ld8(at);
            if b == u32::from(ESCAPE) && ld64(self.mask_word(f, x)) >> (x % 64) & 1 != 0 { self.kept_value(f, x) } else { b }
        }
    }

    /// Node `x`'s number, from its code byte (and its code list's entry past the cutoff).
    unsafe fn number17(&self, x: u32) -> u32 {
        // SAFETY: node `x` is written.
        let b = unsafe { ld8(self.part(part::CODES17) + x as usize) };
        if b < self.cut { b } else { self.cut + (b - self.cut) * self.per + unsafe { self.kept_value(SIDE_CODES, x) } }
    }

    /// Node `x`'s code byte for `number`, its code list's entry kept where it is past the cutoff.
    unsafe fn code17(&mut self, x: u32, number: u32) -> R {
        let (cut, per) = (self.cut, self.per);
        let byte = if number < cut { number } else { cut + (number - cut) / per };
        if byte > 0xff {
            return self.fail(fail::NUMBER, x);
        }
        // SAFETY: the codes' room for node `x` (`open17`).
        unsafe {
            if number < cut {
                self.unescape(SIDE_CODES, x);
            } else {
                self.escape(SIDE_CODES, x, (number - cut) % per)?;
            }
            st8(self.part(part::CODES17) + x as usize, byte);
        }
        Ok(())
    }

    /// Node `x`'s presence bits and fault, for `number` (format 16's, `present`): the document's and its block's.
    unsafe fn present17(&mut self, x: u32, number: u32) -> R {
        let kinds = self.part(part::KINDS);
        let kf = if u64::from(number) * 4 < self.len(part::KINDS) { unsafe { ld32(kinds + 4 * number as usize) } } else { 0 };
        let (kind, field, fault) = (kf & KIND_MASK, kf >> 16, kf & FAULT != 0);
        let kw = u64::from(self.kw);
        let words = 8 * (kw + u64::from(self.fw)) as usize;
        let base = self.part(part::PRESENCE);
        // SAFETY: the presence's words, the document's and, where kept, each block's to the node's (`open17`).
        unsafe {
            present(base, kw, kind, field, fault);
            if self.flags & 1 != 0 {
                present(base + words * (1 + (x / super::Z) as usize), kw, kind, field, fault);
            }
        }
        if kind == u32::from(ERROR_CODE) || fault {
            let len = self.len(part::ERRORS);
            self.room(part::ERRORS, len + 4)?;
            // SAFETY: the faults' room, checked.
            unsafe { st32(self.part(part::ERRORS) + len as usize, x) };
            self.set_len(part::ERRORS, len + 4);
        }
        Ok(())
    }

    /// `present17` of the run's nodes from `i0` on: a block's nodes' kind, field and fault bits gathered in words of
    /// their own (the presence's own few), then set in the document's words and the block's once a block; an error's
    /// or a fault's node listed in the faults, in order.
    unsafe fn present_run17(&mut self, i0: u32, numbers: &[u32]) -> R {
        const WORDS: usize = 64;
        let (kw, fw) = (self.kw as usize, self.fw as usize);
        let words = kw + fw;
        if words > WORDS {
            for (j, &number) in numbers.iter().enumerate() {
                // SAFETY: the caller's.
                unsafe { self.present17(i0 + j as u32, number)? };
            }
            return Ok(());
        }
        let kinds = self.part(part::KINDS);
        let kinds_len = self.len(part::KINDS);
        let blocks = self.flags & 1 != 0;
        let mut acc = [0u64; WORDS];
        let mut block = i0 / super::Z;
        // The block's gathered bits into the document's words and, where kept, the block's.
        let flush = |this: &Self, acc: &mut [u64; WORDS], block: u32| {
            let base = this.part(part::PRESENCE);
            let blk_base = base + 8 * words * (1 + block as usize);
            for (w, a) in acc[..words].iter_mut().enumerate() {
                let bits = *a;
                if bits == 0 {
                    continue;
                }
                *a = 0;
                // SAFETY: the presence's words, the document's and each block's to the run's (`begin_run`).
                unsafe {
                    let at = base + 8 * w;
                    st64(at, ld64(at) | bits);
                    if blocks {
                        let at = blk_base + 8 * w;
                        st64(at, ld64(at) | bits);
                    }
                }
            }
        };
        for (j, &number) in numbers.iter().enumerate() {
            let x = i0 + j as u32;
            if x / super::Z != block {
                flush(self, &mut acc, block);
                block = x / super::Z;
            }
            // SAFETY: the kinds' entries, `kinds_len` bytes of them.
            let kf = if u64::from(number) * 4 < kinds_len { unsafe { ld32(kinds + 4 * number as usize) } } else { 0 };
            let (kind, field, fault) = (kf & KIND_MASK, kf >> 16, kf & FAULT != 0);
            acc[(kind >> 6) as usize] |= 1u64 << (kind & 63);
            acc[kw + (field >> 6) as usize] |= 1u64 << (field & 63);
            if kind == u32::from(ERROR_CODE) || fault {
                acc[usize::from(ERROR_CODE >> 6)] |= 1u64 << (ERROR_CODE & 63);
                let len = self.len(part::ERRORS);
                self.room(part::ERRORS, len + 4)?;
                // SAFETY: the faults' room, checked.
                unsafe { st32(self.part(part::ERRORS) + len as usize, x) };
                self.set_len(part::ERRORS, len + 4);
            }
        }
        flush(self, &mut acc, block);
        Ok(())
    }

    /// The line of position `x`, from the cursor at the last node's start (forward), else searched.
    fn line_of17(&self, x: u32) -> u32 {
        let v = self.vars();
        if x >= v.line_from {
            let (mut l, mut next) = (v.line_at, v.next_line);
            while x >= next {
                l += 1;
                next = self.next_of(l);
            }
            l
        } else {
            r16::line(self.newline_index(), &TapeView::default(), x)
        }
    }

    /// The node after the last, at `start`, of `number`: its group's bytes its open knows, and its frame where `push`
    /// (an open node). Its index.
    pub(super) unsafe fn open17(&mut self, number: u32, start: u64, push: bool) -> Result<u32, u32> {
        let (i, prev) = (self.n, self.prev_start);
        if start < prev || start > self.source_len || start > u64::from(u32::MAX) || i.wrapping_add(1) >= MAX_NODES17 {
            return self.fail(fail::BOUNDS, i);
        }
        let open_len = self.open_len;
        if i != 0 && open_len == 0 {
            return self.fail(fail::OUTSIDE, i);
        }
        let (places, lines) = (self.holds_places(), self.holds_lines());
        let words = 8 * (u64::from(self.kw) + u64::from(self.fw));
        // Every part's room before a byte is written, so a full part leaves the node unwritten.
        if push {
            self.room(part::OPEN, (u64::from(open_len) + 1) * OPEN)?;
        }
        self.room(part::OUT, (HEAD + (i / self.gn() + 1) as usize * LINE) as u64)?;
        self.room(part::CODES17, u64::from(i) + 1)?;
        if lines {
            self.room(part::LINES17, u64::from(i / LINE_GROUP + 1) * LINE as u64)?;
        }
        self.room(part::MASKS17, u64::from(i / 64 + 1) * MASK_WORDS)?;
        self.room(part::KEPT17, self.len(part::KEPT17) + KEPT_OPEN)?;
        let blocks = self.flags & 1 != 0;
        self.room(part::PRESENCE, words * if blocks { u64::from(2 + i / super::Z) } else { 1 })?;
        let (g, k) = self.group(i);
        let start = start as u32;
        // SAFETY: each part's room, checked above.
        unsafe {
            if i == 0 {
                let next_line = self.next_of(0);
                *self.vars_mut() = Vars17 { next_line, ..Vars17::default() };
            }
            if k == 0 {
                zero(g, LINE as u64);
                self.vars_mut().family_direct = 0;
            }
            if i % 64 == 0 {
                zero(self.mask_word(0, i), MASK_WORDS);
            }
            if lines && i % LINE_GROUP == 0 {
                zero(self.line_group(i).0, LINE as u64);
            }
            if blocks && i % super::Z == 0 {
                zero(self.part(part::PRESENCE) + words as usize * (1 + (i / super::Z) as usize), words);
            }
            self.code17(i, number)?;
            if k == 0 {
                st32(g + START, start);
            } else {
                self.put17(SIDE_GAPS, g + field_at(GAPS, self.gn()) + k, i, start.wrapping_sub(prev as u32), ESCAPE)?;
            }
            // Its parent, the innermost open node; its place, the named children that parent had before it.
            let named = places && self.named17(number);
            let (parent, place) = if open_len == 0 {
                (NONE, 0)
            } else {
                let t = self.part(part::OPEN) + (open_len as usize - 1) * OPEN as usize;
                let count = ld32(t + 4);
                st32(t + 4, count + u32::from(named));
                (ld32(t), count)
            };
            let step = if parent == NONE { 0 } else { i - parent };
            self.family17(i, g, k, parent, place, step)?;
            if lines {
                let line = self.advance17(start);
                let (lg, lk) = self.line_group(i);
                if lk == 0 {
                    st32(lg, line);
                } else {
                    let step = line.wrapping_sub(self.vars().prev_line);
                    self.put17(SIDE_LINES, lg + LINE_STEPS + lk, i, step, ESCAPE)?;
                }
                self.vars_mut().prev_line = line;
            }
            self.present17(i, number)?;
            self.prev_start = u64::from(start);
            self.n = i + 1;
            if push {
                let t = self.part(part::OPEN) + open_len as usize * OPEN as usize;
                st32(t, i);
                st32(t + 4, 0);
                st32(t + 8, NONE);
                st64(t + 16, u64::from(start));
                self.open_len = open_len + 1;
            }
        }
        Ok(i)
    }

    /// Node `i`'s step to its parent and its place (`g17::lay`'s): where either is past its byte, an earlier node of
    /// the group with the same parent, naming its own, names both.
    unsafe fn family17(&mut self, i: u32, g: usize, k: usize, parent: u32, place: u32, step: u32) -> R {
        let places = self.holds_places();
        let gn = self.gn();
        let (steps_at, places_at) = (g + field_at(STEPS, gn) + k, g + field_at(PLACES, gn) + k);
        let v = *self.vars();
        let same = if parent != NONE && (step >= u32::from(STEP_SAME) || (places && place >= u32::from(STEP_SAME))) {
            (0..k).find(|&j| v.family_direct >> j & 1 != 0 && v.family_parent[j] == parent).filter(|&j| place - v.family_place[j] < u32::from(ESCAPE - STEP_SAME))
        } else {
            None
        };
        // SAFETY: the node's group, in the tape's room.
        unsafe {
            match same {
                Some(j) => {
                    st8(steps_at, u32::from(STEP_SAME) - 1 + (k - j) as u32);
                    self.unescape(SIDE_STEPS, i);
                    if places {
                        st8(places_at, u32::from(STEP_SAME) + place - v.family_place[j]);
                        self.unescape(SIDE_PLACES, i);
                    }
                }
                None => {
                    self.put17(SIDE_STEPS, steps_at, i, step, STEP_SAME)?;
                    if places {
                        self.put17(SIDE_PLACES, places_at, i, place, STEP_SAME)?;
                    }
                }
            }
        }
        let v = self.vars_mut();
        v.family_parent[k] = parent;
        v.family_place[k] = place;
        if same.is_none() {
            v.family_direct |= 1 << k;
        } else {
            v.family_direct &= !(1 << k);
        }
        Ok(())
    }

    /// The cursor moved to `start` (starts only rise in preorder; one before the cursor's line searched): its line.
    fn advance17(&mut self, start: u32) -> u32 {
        let index_line = |x| r16::line(self.newline_index(), &TapeView::default(), x);
        let v = *self.vars();
        let (mut line_at, mut line_from, mut next_line) = (v.line_at, v.line_from, v.next_line);
        if start < line_from {
            line_at = index_line(start);
            (line_from, next_line) = (r16::line_start(self.newline_index(), &TapeView::default(), line_at), self.next_of(line_at));
        }
        while start >= next_line {
            line_at += 1;
            (line_from, next_line) = (next_line, self.next_of(line_at));
        }
        let v = self.vars_mut();
        (v.line_at, v.line_from, v.next_line) = (line_at, line_from, next_line);
        line_at
    }

    /// Node `i` (from `start`) closed at `end`: its size (the nodes since it), its length, and its end's lines past
    /// its last node's start's.
    unsafe fn end17(&mut self, i: u32, start: u64, end: u64) -> R {
        if end < start || end > self.source_len {
            return self.fail(fail::BOUNDS, i);
        }
        self.room(part::KEPT17, self.len(part::KEPT17) + KEPT_CLOSE)?;
        let (g, k) = self.group(i);
        let gn = self.gn();
        // SAFETY: the node's group and line group, made at its open.
        unsafe {
            self.put17(SIDE_SIZES, g + field_at(SIZES, gn) + k, i, self.n - i, ESCAPE)?;
            self.put17(SIDE_LENGTHS, g + field_at(LENGTHS, gn) + k, i, (end - start) as u32, ESCAPE)?;
            if self.holds_lines() {
                self.line_ends17(i, end as u32)?;
            }
        }
        Ok(())
    }

    /// Node `i`'s lines from its last node's start to its end, `end` (`end17`'s).
    #[inline(always)]
    unsafe fn line_ends17(&mut self, i: u32, end: u32) -> R {
        let ends = self.line_of17(end).wrapping_sub(self.vars().prev_line);
        // SAFETY: the caller's.
        unsafe { self.line_ends_at17(i, ends) }
    }

    /// Node `i`'s lines from its last node's start to its end, `ends`, in its line group (its mark, where escaped).
    #[inline(always)]
    unsafe fn line_ends_at17(&mut self, i: u32, ends: u32) -> R {
        let (lg, lk) = self.line_group(i);
        let at = lg + LINE_ENDS + lk / 4;
        let shift = 2 * (lk % 4);
        // SAFETY: the caller's: node `i`'s line group, made at its open.
        unsafe {
            st8(at, ld8(at) & !(3 << shift) | ends.min(3) << shift);
            if ends >= 3 {
                self.escape(SIDE_ENDS, i, ends)
            } else {
                self.unescape(SIDE_ENDS, i);
                Ok(())
            }
        }
    }

    /// The node a run out of bounds fails at (`run_in_bounds`).
    #[cold]
    #[inline(never)]
    fn run_bounds(&mut self, starts: &[u32], sizes: &[u32], ends: &[u32], i0: u32) -> R {
        let j = first_out_of_bounds(starts, sizes, ends, self.prev_start, self.source_len).unwrap_or(0);
        self.fail(fail::BOUNDS, i0 + j as u32)
    }

    /// What a run of `n` nodes from `i0` needs before its bytes (`run17`'s): every part's room for its nodes' opens and
    /// closes, the variables made at the first node, and the groups, mask words, line groups and presence blocks it
    /// begins, each made once.
    fn begin_run(&mut self, i0: u32, n: u32) -> R {
        let lines = self.holds_lines();
        let blocks = self.flags & 1 != 0;
        let words = 8 * (u64::from(self.kw) + u64::from(self.fw));
        let last = i0 + n - 1;
        let gn = self.gn();
        self.room(part::OPEN, (u64::from(self.open_len) + u64::from(n) + 1) * OPEN)?;
        self.room(part::OUT, (HEAD + (last / gn + 1) as usize * LINE) as u64)?;
        self.room(part::CODES17, u64::from(last) + 1)?;
        if lines {
            self.room(part::LINES17, u64::from(last / LINE_GROUP + 1) * LINE as u64)?;
        }
        self.room(part::MASKS17, u64::from(last / 64 + 1) * MASK_WORDS)?;
        self.room(part::KEPT17, self.len(part::KEPT17) + u64::from(n) * KEPT_NODE)?;
        self.room(part::PRESENCE, words * if blocks { u64::from(2 + last / super::Z) } else { 1 })?;
        self.room(part::ERRORS, self.len(part::ERRORS) + 4 * u64::from(n))?;
        // SAFETY: each part's room, checked above.
        unsafe {
            if i0 == 0 {
                let next_line = self.next_of(0);
                *self.vars_mut() = Vars17 { next_line, ..Vars17::default() };
            }
            for g in i0.div_ceil(gn)..=last / gn {
                zero(self.part(part::OUT) + HEAD + g as usize * LINE, LINE as u64);
            }
            for w in i0.div_ceil(64)..=last / 64 {
                zero(self.mask_word(0, 64 * w), MASK_WORDS);
            }
            if lines {
                for g in i0.div_ceil(LINE_GROUP)..=last / LINE_GROUP {
                    zero(self.part(part::LINES17) + g as usize * LINE, LINE as u64);
                }
            }
            if blocks {
                for b in i0.div_ceil(super::Z)..=last / super::Z {
                    zero(self.part(part::PRESENCE) + words as usize * (1 + b as usize), words);
                }
            }
        }
        Ok(())
    }

    /// A run of nodes given at once (`Run17`, the host's window), top-down: the bytes `open17`, `end17` and `close17`
    /// write node by node, from the run's columns. Its subtrees' sizes nest, so no stack of open nodes is kept:
    ///
    /// 1. each node's parent and place from the chains of its sizes (a node's children are `p + 1`, then each next one
    ///    past the last one's subtree), every node reached once, as a child;
    /// 2. each node's bytes in order: its code, start or gap, step and place (a wide family's, the group's earlier
    ///    node's), and a closed node's size and length at once, with its line and its presence bits;
    /// 3. each closed node's end's lines, from its last node's line;
    /// 4. the run's nodes open after it (size 0, each the next one's ancestor) given frames, for their closes
    ///    (`close17`), with the named children they have.
    ///
    /// Sizes that do not nest (a subtree past its parent's, an open node in a closed one) are written node by node
    /// (`run17_nodes`), as before.
    pub(super) unsafe fn run17(&mut self, r: &Run17) -> R {
        let (i0, n) = (self.n, r.n);
        if n == 0 {
            return Ok(());
        }
        // SAFETY: the caller's: `n` of each.
        let (numbers, starts, sizes, ends) = unsafe {
            (
                std::slice::from_raw_parts(r.numbers, n as usize),
                std::slice::from_raw_parts(r.starts, n as usize),
                std::slice::from_raw_parts(r.sizes, n as usize),
                std::slice::from_raw_parts(r.ends, n as usize),
            )
        };
        if i0.checked_add(n).is_none_or(|m| m >= MAX_NODES17) {
            return self.fail(fail::BOUNDS, i0);
        }
        if !run_in_bounds(starts, sizes, ends, self.prev_start, self.source_len) {
            return self.run_bounds(starts, sizes, ends, i0);
        }
        let open_len = self.open_len;
        if i0 != 0 && open_len == 0 {
            return self.fail(fail::OUTSIDE, i0);
        }
        let (places, lines) = (self.holds_places(), self.holds_lines());
        let nn = n as usize;
        // 1. Parents and places. The outer node: the innermost open before the run (none at the document's first).
        // The thread's columns keep their length from run to run: grown (its new part zeroed) only past the longest run
        // so far, not cleared and zeroed each run. Pass 1 writes every node's parent and place (each node is its
        // parent's child, or the outer one's), pass 2 every node's line, before they are read. They were made of
        // reserved room (`set_len`): a `&mut [u32]` over bytes never written, which Rust does not allow.
        let mut cols = RUN_COLUMNS.take();
        if cols.len() < 3 * nn {
            cols.resize(3 * nn, 0);
        }
        let (parent_of, rest) = cols[..3 * nn].split_at_mut(nn);
        let (place_of, line_of) = rest.split_at_mut(nn);
        let (named_at, named_len) = (self.part(part::NAMED17), self.len(part::NAMED17));
        // SAFETY: the named codes' words, `named_len` bytes of them.
        let named = |number: u32| places && 8 * u64::from(number / 64) < named_len && unsafe { ld64(named_at + 8 * (number / 64) as usize) } >> (number % 64) & 1 != 0;
        let outer = (open_len > 0).then(|| self.part(part::OPEN) + (open_len as usize - 1) * OPEN as usize);
        // SAFETY: the innermost open frame.
        let (outer_node, mut outer_count) = outer.map_or((NONE, 0), |t| unsafe { (ld32(t), ld32(t + 4)) });
        // The nodes open after the run (size 0), outermost first, each with its named children.
        let mut open_after = OPEN_AFTER.take();
        open_after.clear();
        let mut nests = true;
        {
            // The run's own top nodes: the outer node's children (or, at the document's first, the roots).
            let mut c = 0usize;
            while c < nn {
                parent_of[c] = outer_node;
                place_of[c] = if outer.is_some() { outer_count } else { 0 };
                if outer.is_some() {
                    outer_count += u32::from(named(numbers[c]));
                }
                if sizes[c] == 0 {
                    break;
                }
                c += sizes[c] as usize;
            }
            for p in 0..nn {
                let size = sizes[p] as usize;
                if size == 1 {
                    continue;
                }
                // A closed node's children end where its subtree does; an open one's at the run's end, or at its open
                // child (whose subtree the rest is).
                let limit = if size == 0 { nn } else { p + size };
                let (mut c, mut count) = (p + 1, 0u32);
                while c < limit {
                    parent_of[c] = i0 + p as u32;
                    place_of[c] = count;
                    count += u32::from(named(numbers[c]));
                    if sizes[c] == 0 {
                        // An open node in a closed one: no nesting.
                        nests &= size == 0;
                        c = limit;
                        break;
                    }
                    c += sizes[c] as usize;
                }
                nests &= c == limit;
                if size == 0 {
                    open_after.push((p as u32, count));
                }
            }
        }
        if !nests {
            RUN_COLUMNS.set(cols);
            OPEN_AFTER.set(open_after);
            // SAFETY: the caller's.
            return unsafe { self.run17_nodes(r) };
        }
        self.begin_run(i0, n)?;
        let gn = self.gn();
        // SAFETY: each part's room, checked (`begin_run`); the frames, the state's.
        unsafe {
            let codes = self.part(part::CODES17);
            let (cut, per) = (self.cut, self.per);
            let (mut g, mut k) = self.group(i0);
            let (steps_f, places_f, gaps_f) = (field_at(STEPS, gn), field_at(PLACES, gn), field_at(GAPS, gn));
            let (sizes_f, lengths_f) = (field_at(SIZES, gn), field_at(LENGTHS, gn));
            let mut prev = self.prev_start as u32;
            // 2a. The codes, a column: 16 nodes a store where none is past the cutoff.
            {
                use rerail_simd::prelude::*;
                let mut j = 0usize;
                while j < nn {
                    if j + 16 <= nn {
                        let num = u32x16::from_slice(&numbers[j..]);
                        if !num.simd_ge(u32x16::splat(cut)).any() {
                            let bytes = num.cast::<u8>().to_array();
                            std::ptr::copy_nonoverlapping(bytes.as_ptr(), (codes + i0 as usize + j) as *mut u8, 16);
                            j += 16;
                            continue;
                        }
                    }
                    let (i, number) = (i0 + j as u32, numbers[j]);
                    if number < cut {
                        st8(codes + i as usize, number);
                    } else {
                        let byte = cut + (number - cut) / per;
                        if byte > 0xff {
                            return self.fail(fail::NUMBER, i);
                        }
                        self.escape(SIDE_CODES, i, (number - cut) % per)?;
                        st8(codes + i as usize, byte);
                    }
                    j += 1;
                }
            }
            // 2b. Each group's bytes: a whole group of the run from its columns at once (`group_columns17`), a group
            // the run begins or ends in the middle of node by node.
            let mut j = 0usize;
            while j < nn {
                if k == 0 && j + gn as usize <= nn {
                    self.group_columns17(g, i0 + j as u32, j, gn as usize, places, starts, sizes, ends, parent_of, place_of)?;
                    prev = starts[j + gn as usize - 1];
                    j += gn as usize;
                    g += LINE;
                    continue;
                }
                let i = i0 + j as u32;
                let (start, size) = (starts[j], sizes[j]);
                if k == 0 {
                    self.vars_mut().family_direct = 0;
                }
                if k == 0 {
                    st32(g + START, start);
                } else {
                    self.put_new(SIDE_GAPS, g + gaps_f + k, i, start.wrapping_sub(prev), ESCAPE)?;
                }
                let (parent, place) = (parent_of[j], place_of[j]);
                let step = if parent == NONE { 0 } else { i - parent };
                let v = self.vars();
                let same = if parent != NONE && (step >= u32::from(STEP_SAME) || (places && place >= u32::from(STEP_SAME))) {
                    use rerail_simd::prelude::*;
                    let parents = u32x16::from_array(v.family_parent).simd_eq(u32x16::splat(parent)).to_bitmask() as u32;
                    let m = parents & v.family_direct & ((1u32 << k) - 1);
                    (m != 0).then(|| m.trailing_zeros() as usize).filter(|&q| place - v.family_place[q] < u32::from(ESCAPE - STEP_SAME))
                } else {
                    None
                };
                match same {
                    Some(q) => {
                        st8(g + steps_f + k, u32::from(STEP_SAME) - 1 + (k - q) as u32);
                        if places {
                            st8(g + places_f + k, u32::from(STEP_SAME) + place - v.family_place[q]);
                        }
                        self.vars_mut().family_direct &= !(1 << k);
                    }
                    None => {
                        self.put_new(SIDE_STEPS, g + steps_f + k, i, step, STEP_SAME)?;
                        if places {
                            self.put_new(SIDE_PLACES, g + places_f + k, i, place, STEP_SAME)?;
                        }
                        self.vars_mut().family_direct |= 1 << k;
                    }
                }
                let v = self.vars_mut();
                v.family_parent[k] = parent;
                v.family_place[k] = place;
                // A closed node's size and length (`end17`'s), known at its open: its bounds the run's, checked.
                if size != 0 {
                    self.put_new(SIDE_SIZES, g + sizes_f + k, i, size, ESCAPE)?;
                    self.put_new(SIDE_LENGTHS, g + lengths_f + k, i, ends[j] - start, ESCAPE)?;
                }
                prev = start;
                k += 1;
                if k == gn as usize {
                    (g, k) = (g + LINE, 0);
                }
                j += 1;
            }
            // 2c. Each node's line, in order: keep the line cursor & line-group pointer in registers
            // across the run (eliminates per-node `Vars` copies, `prev_line` loads/stores, and divides).
            if lines {
                let v0 = *self.vars();
                let (mut line_at, mut line_from, mut next_line, mut prev_line) = (v0.line_at, v0.line_from, v0.next_line, v0.prev_line);
                let (mut lg, mut lk) = self.line_group(i0);
                for j in 0..nn {
                    let start = starts[j];
                    if start < line_from {
                        line_at = r16::line(self.newline_index(), &TapeView::default(), start);
                        line_from = r16::line_start(self.newline_index(), &TapeView::default(), line_at);
                        next_line = self.next_of(line_at);
                    }
                    while start >= next_line {
                        line_at += 1;
                        line_from = next_line;
                        next_line = self.next_of(line_at);
                    }
                    if lk == 0 {
                        st32(lg, line_at);
                    } else {
                        let step = line_at.wrapping_sub(prev_line);
                        if step < u32::from(ESCAPE) {
                            st8(lg + LINE_STEPS + lk, step);
                        } else {
                            st8(lg + LINE_STEPS + lk, u32::from(ESCAPE));
                            self.escape(SIDE_LINES, i0 + j as u32, step)?;
                        }
                    }
                    prev_line = line_at;
                    line_of[j] = line_at;
                    lk += 1;
                    if lk == LINE_GROUP as usize {
                        lg += LINE;
                        lk = 0;
                    }
                }
                let v = self.vars_mut();
                (v.line_at, v.line_from, v.next_line, v.prev_line) = (line_at, line_from, next_line, prev_line);
            }
            // 2d. The presence: each block's nodes' bits gathered in words of their own, then set in the document's
            // and the block's at once; an error's or a fault's node listed, in order.
            self.present_run17(i0, numbers)?;
            self.prev_start = u64::from(prev);
            self.n = i0 + n;
            // 3. Each closed node's end's lines past its last node's start's: from that node's line, forward.
            if lines {
                for j in 0..nn {
                    let size = sizes[j] as usize;
                    if size == 0 {
                        continue;
                    }
                    let from = line_of[j + size - 1];
                    let mut l = from;
                    while ends[j] >= self.next_of(l) {
                        l += 1;
                    }
                    self.line_ends_at17(i0 + j as u32, l - from)?;
                }
            }
            // 4. The run's nodes open after it: their frames, outermost first; the outer node's named children.
            if let Some(t) = outer {
                st32(t + 4, outer_count);
            }
            let opens = self.part(part::OPEN);
            let mut len = open_len as usize;
            for &(p, count) in open_after.iter() {
                let t = opens + len * OPEN as usize;
                st32(t, i0 + p);
                st32(t + 4, count);
                st32(t + 8, NONE);
                st64(t + 16, u64::from(starts[p as usize]));
                len += 1;
            }
            self.open_len = len as u32;
        }
        RUN_COLUMNS.set(cols);
        OPEN_AFTER.set(open_after);
        Ok(())
    }

    /// A whole group of a run (`run17`), from the run's columns at node `j` on (node `i` the group's first): its
    /// line made at once, each field a vector of its nodes' values (a lane a node), and stored once; the escapes and a
    /// wide family's nodes (a step or place past `STEP_SAME`'s, naming an earlier node of the group) from their masks.
    /// The bytes `run17`'s node by node writes, the group's family state left as a group begun after it needs none.
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    unsafe fn group_columns17(
        &mut self,
        g: usize,
        i: u32,
        j: usize,
        gn: usize,
        places: bool,
        starts: &[u32],
        sizes: &[u32],
        ends: &[u32],
        parent_of: &[u32],
        place_of: &[u32],
    ) -> R {
        use rerail_simd::prelude::*;
        // A column's 16 lanes from node `j`: the group's `gn`, and past it the next group's (masked) or zeros.
        let load = |col: &[u32]| {
            if j + 16 <= col.len() {
                u32x16::from_slice(&col[j..])
            } else {
                let mut a = [0u32; 16];
                a[..gn].copy_from_slice(&col[j..j + gn]);
                u32x16::from_array(a)
            }
        };
        let (st, sz, en, par, pl) = (load(starts), load(sizes), load(ends), load(parent_of), load(place_of));
        let zero = u32x16::splat(0);
        let lane = u32x16::from_array(std::array::from_fn(|q| q as u32));
        let valid = lane.simd_lt(u32x16::splat(gn as u32));
        let (esc, same_lim) = (u32x16::splat(u32::from(ESCAPE)), u32x16::splat(u32::from(STEP_SAME)));
        // Gaps: each start's from the one before (the first node's start is the group's, not a gap).
        let gap = st - st.rotate_elements_right::<1>();
        let gapped = valid & lane.simd_ne(zero);
        let gap_esc = gapped & gap.simd_ge(esc);
        let gap_b = gapped.select(gap_esc.select(esc, gap), zero);
        // A closed node's size and length; an open one's are its close's.
        let closed = valid & sz.simd_ne(zero);
        let len = en - st;
        let (size_esc, len_esc) = (closed & sz.simd_ge(esc), closed & len.simd_ge(esc));
        let size_b = closed.select(size_esc.select(esc, sz), zero);
        let len_b = closed.select(len_esc.select(esc, len), zero);
        // Steps and places: each its own where below `STEP_SAME`, else escaped; a wide family's node may name the
        // group's first earlier direct node of its parent instead.
        let parented = valid & par.simd_ne(u32x16::splat(NONE));
        let step = parented.select(u32x16::splat(i) + lane - par, zero);
        let (step_wide, place_wide) = (step.simd_ge(same_lim), pl.simd_ge(same_lim));
        let mut step_esc = (valid & step_wide).to_bitmask() as u32;
        let mut place_esc = if places { (valid & place_wide).to_bitmask() as u32 } else { 0 };
        let mut step_a = step_wide.select(esc, step).to_array();
        let mut place_a = place_wide.select(esc, pl).to_array();
        let mut wide = (parented & (step_wide | (place_wide & places))).to_bitmask() as u32;
        if wide != 0 {
            let (pa, pla) = (par.to_array(), pl.to_array());
            let mut direct = !wide;
            while wide != 0 {
                let k = wide.trailing_zeros() as usize;
                wide &= wide - 1;
                let m = par.simd_eq(u32x16::splat(pa[k])).to_bitmask() as u32 & direct & ((1u32 << k) - 1);
                if m != 0 {
                    let q = m.trailing_zeros() as usize;
                    if pla[k].wrapping_sub(pla[q]) < u32::from(ESCAPE - STEP_SAME) {
                        step_a[k] = u32::from(STEP_SAME) - 1 + (k - q) as u32;
                        place_a[k] = u32::from(STEP_SAME) + pla[k] - pla[q];
                        (step_esc, place_esc) = (step_esc & !(1 << k), place_esc & !(1 << k));
                        continue;
                    }
                }
                direct |= 1 << k;
            }
        }
        // The line: its start, then each field's lanes at its place, in order, each store's lanes past the group's
        // overwritten by the next field's (the last's past the line, into the buffer's tail).
        let mut line = [0u8; LINE + 16];
        line[START..START + 4].copy_from_slice(&st[0].to_le_bytes());
        let mut put = |f: usize, v: u32x16| line[field_at(f, gn as u32)..field_at(f, gn as u32) + 16].copy_from_slice(&v.cast::<u8>().to_array());
        put(SIZES, size_b);
        put(GAPS, gap_b);
        put(LENGTHS, len_b);
        put(STEPS, valid.select(u32x16::from_array(step_a), zero));
        if places {
            put(PLACES, valid.select(u32x16::from_array(place_a), zero));
        }
        // SAFETY: the caller's: the group's line, in the tape part's room (`begin_run`).
        unsafe { std::ptr::copy_nonoverlapping(line.as_ptr(), g as *mut u8, LINE) };
        // The escapes, each to its list.
        let lists: [(usize, u32, [u32; 16]); 5] = [
            (SIDE_GAPS, gap_esc.to_bitmask() as u32, gap.to_array()),
            (SIDE_SIZES, size_esc.to_bitmask() as u32, sz.to_array()),
            (SIDE_LENGTHS, len_esc.to_bitmask() as u32, len.to_array()),
            (SIDE_STEPS, step_esc, step.to_array()),
            (SIDE_PLACES, place_esc, pl.to_array()),
        ];
        for (f, mut m, v) in lists {
            while m != 0 {
                let k = m.trailing_zeros() as usize;
                m &= m - 1;
                // SAFETY: the caller's.
                unsafe { self.escape(f, i + k as u32, v[k])? };
            }
        }
        Ok(())
    }

    /// A run of nodes given at once (`Run17`), node by node: each node's bytes `open17`, `end17` and `close17` write,
    /// with the run's bounds and rooms checked once, each group, line group, mask word and presence block it begins
    /// made once, and no call a node. A node of a known subtree is closed in the run where its subtree ends (its frame
    /// holds where, at 8, and its end, at 12); one of size 0 stays open (`close17`). `run17`'s where sizes do not nest.
    #[cold]
    #[inline(never)]
    unsafe fn run17_nodes(&mut self, r: &Run17) -> R {
        let (i0, n) = (self.n, r.n);
        if n == 0 {
            return Ok(());
        }
        // SAFETY: the caller's: `n` of each.
        let (numbers, starts, sizes, ends) = unsafe {
            (
                std::slice::from_raw_parts(r.numbers, n as usize),
                std::slice::from_raw_parts(r.starts, n as usize),
                std::slice::from_raw_parts(r.sizes, n as usize),
                std::slice::from_raw_parts(r.ends, n as usize),
            )
        };
        // The bounds `open17` and `end17` check, for every node at once.
        if i0.checked_add(n).is_none_or(|m| m >= MAX_NODES17) {
            return self.fail(fail::BOUNDS, i0);
        }
        if !run_in_bounds(starts, sizes, ends, self.prev_start, self.source_len) {
            return self.run_bounds(starts, sizes, ends, i0);
        }
        if i0 != 0 && self.open_len == 0 {
            return self.fail(fail::OUTSIDE, i0);
        }
        let (places, lines) = (self.holds_places(), self.holds_lines());
        self.begin_run(i0, n)?;
        let gn = self.gn();
        // SAFETY: each part's room, checked (`begin_run`); the open frames, the state's.
        unsafe {
            let (opens, codes) = (self.part(part::OPEN), self.part(part::CODES17));
            let (cut, per) = (self.cut, self.per);
            let (mut g, mut k) = self.group(i0);
            let (steps_f, places_f, gaps_f) = (field_at(STEPS, gn), field_at(PLACES, gn), field_at(GAPS, gn));
            let (sizes_f, lengths_f) = (field_at(SIZES, gn), field_at(LENGTHS, gn));
            let mut prev = self.prev_start as u32;
            let mut open_len = self.open_len;
            for j in 0..n as usize {
                let i = i0 + j as u32;
                // The run's nodes whose subtrees end before this one, closed.
                while open_len > 0 {
                    let t = opens + (open_len as usize - 1) * OPEN as usize;
                    if ld32(t + 8) > i {
                        break;
                    }
                    open_len -= 1;
                    self.open_len = open_len;
                    self.end17(ld32(t), ld64(t + 16), u64::from(ld32(t + 12)))?;
                }
                let (number, start, size) = (numbers[j], starts[j], sizes[j]);
                if k == 0 {
                    self.vars_mut().family_direct = 0;
                }
                // Its code byte, its code list's entry where it is past the cutoff (a new node: no mark to clear).
                if number < cut {
                    st8(codes + i as usize, number);
                } else {
                    let byte = cut + (number - cut) / per;
                    if byte > 0xff {
                        return self.fail(fail::NUMBER, i);
                    }
                    self.escape(SIDE_CODES, i, (number - cut) % per)?;
                    st8(codes + i as usize, byte);
                }
                if k == 0 {
                    st32(g + START, start);
                } else {
                    self.put_new(SIDE_GAPS, g + gaps_f + k, i, start.wrapping_sub(prev), ESCAPE)?;
                }
                // Its parent, the innermost open node; its place, the named children that parent had before it.
                let named = places && self.named17(number);
                let (parent, place) = if open_len == 0 {
                    (NONE, 0)
                } else {
                    let t = opens + (open_len as usize - 1) * OPEN as usize;
                    let count = ld32(t + 4);
                    st32(t + 4, count + u32::from(named));
                    (ld32(t), count)
                };
                let step = if parent == NONE { 0 } else { i - parent };
                // `family17`'s: a wide family names an earlier node of the group with the same parent.
                let v = self.vars();
                let same = if parent != NONE && (step >= u32::from(STEP_SAME) || (places && place >= u32::from(STEP_SAME))) {
                    // The group's first node before this one that names this parent itself: the 16 parents at once.
                    use rerail_simd::prelude::*;
                    let parents = u32x16::from_array(v.family_parent).simd_eq(u32x16::splat(parent)).to_bitmask() as u32;
                    let m = parents & v.family_direct & ((1u32 << k) - 1);
                    (m != 0).then(|| m.trailing_zeros() as usize).filter(|&q| place - v.family_place[q] < u32::from(ESCAPE - STEP_SAME))
                } else {
                    None
                };
                match same {
                    Some(q) => {
                        st8(g + steps_f + k, u32::from(STEP_SAME) - 1 + (k - q) as u32);
                        if places {
                            st8(g + places_f + k, u32::from(STEP_SAME) + place - v.family_place[q]);
                        }
                        self.vars_mut().family_direct &= !(1 << k);
                    }
                    None => {
                        self.put_new(SIDE_STEPS, g + steps_f + k, i, step, STEP_SAME)?;
                        if places {
                            self.put_new(SIDE_PLACES, g + places_f + k, i, place, STEP_SAME)?;
                        }
                        self.vars_mut().family_direct |= 1 << k;
                    }
                }
                let v = self.vars_mut();
                v.family_parent[k] = parent;
                v.family_place[k] = place;
                if lines {
                    let line = self.advance17(start);
                    let (lg, lk) = self.line_group(i);
                    if lk == 0 {
                        st32(lg, line);
                    } else {
                        let step = line.wrapping_sub(self.vars().prev_line);
                        self.put_new(SIDE_LINES, lg + LINE_STEPS + lk, i, step, ESCAPE)?;
                    }
                    self.vars_mut().prev_line = line;
                }
                self.present17(i, number)?;
                prev = start;
                self.prev_start = u64::from(start);
                self.n = i + 1;
                if size == 1 {
                    // A leaf, closed here (`end17`'s): its bounds the run's, checked; its size 1; its group's.
                    st8(g + sizes_f + k, 1);
                    self.put_new(SIDE_LENGTHS, g + lengths_f + k, i, ends[j] - start, ESCAPE)?;
                    if lines {
                        self.line_ends17(i, ends[j])?;
                    }
                } else {
                    let t = opens + open_len as usize * OPEN as usize;
                    st32(t, i);
                    st32(t + 4, 0);
                    // Where its subtree ends, and its end: `NONE` for a node open after the run.
                    if size == 0 {
                        st32(t + 8, NONE);
                    } else {
                        st32(t + 8, i + size);
                        st32(t + 12, ends[j]);
                    }
                    st64(t + 16, u64::from(start));
                    open_len += 1;
                    self.open_len = open_len;
                }
                k += 1;
                if k == gn as usize {
                    (g, k) = (g + LINE, 0);
                }
            }
            // The run's nodes whose subtrees end at its end, closed.
            let end = i0 + n;
            while open_len > 0 {
                let t = opens + (open_len as usize - 1) * OPEN as usize;
                if ld32(t + 8) > end {
                    break;
                }
                open_len -= 1;
                self.open_len = open_len;
                self.end17(ld32(t), ld64(t + 16), u64::from(ld32(t + 12)))?;
            }
        }
        Ok(())
    }

    /// `put17` of a node just written: its marks are clear (its mask word was made with it, and no edit reached it).
    #[inline(always)]
    unsafe fn put_new(&mut self, f: usize, at: usize, x: u32, v: u32, limit: u8) -> R {
        // SAFETY: the caller's: `at` in its group or line group.
        unsafe {
            if v < u32::from(limit) {
                st8(at, v);
                Ok(())
            } else {
                st8(at, u32::from(ESCAPE));
                self.escape(f, x, v)
            }
        }
    }

    pub(super) unsafe fn close17(&mut self, end: u64) -> R {
        let open_len = self.open_len;
        if open_len == 0 {
            return self.fail(fail::NO_OPEN, self.n);
        }
        let t = self.part(part::OPEN) + (open_len as usize - 1) * OPEN as usize;
        // SAFETY: the innermost open frame.
        let (i, start) = unsafe { (ld32(t), ld64(t + 16)) };
        self.open_len = open_len - 1;
        // SAFETY: node `i` written.
        unsafe { self.end17(i, start, end) }
    }

    pub(super) unsafe fn leaf17(&mut self, number: u32, start: u64, end: u64) -> R {
        // SAFETY: the caller's.
        unsafe {
            let i = self.open17(number, start, false)?;
            self.end17(i, start, end)
        }
    }

    pub(super) unsafe fn leaf_in17(&mut self, number: u32, child: u32, start: u64, cs: u64, ce: u64, end: u64) -> R {
        // SAFETY: the caller's.
        unsafe {
            self.open17(number, start, true)?;
            self.leaf17(child, cs, ce)?;
            self.close17(end)
        }
    }

    /// Node `i`'s number made `number`: its code byte. Its presence and faults are made again at the end, and its
    /// siblings' places where it is closed and its namedness changed (an open node's parent's count is fixed here).
    pub(super) unsafe fn retag17(&mut self, i: u32, number: u32) -> R {
        if i >= self.n {
            return self.fail(fail::FINAL, i);
        }
        // SAFETY: node `i` written.
        unsafe {
            let old = self.number17(i);
            if old == number {
                return Ok(());
            }
            self.code17(i, number)?;
            self.vars_mut().dirty |= PRESENCE_DIRTY;
            if self.holds_places() && self.named17(old) != self.named17(number) {
                let opens = self.part(part::OPEN);
                match (0..self.open_len).rev().find(|&k| ld32(opens + k as usize * OPEN as usize) == i) {
                    // Open: its later siblings are not written yet; its parent's count of named children moves.
                    Some(k) if k > 0 => {
                        let t = opens + (k as usize - 1) * OPEN as usize;
                        let count = ld32(t + 4);
                        st32(t + 4, if self.named17(number) { count + 1 } else { count.wrapping_sub(1) });
                    }
                    Some(_) => {}
                    None => self.vars_mut().dirty |= PLACES_DIRTY,
                }
            }
        }
        Ok(())
    }

    /// Node `x`'s start (its group's first's, and the gaps after it).
    unsafe fn start17(&self, x: u32) -> u32 {
        let (g, k) = self.group(x);
        let at = g + field_at(GAPS, self.gn());
        // SAFETY: node `x`'s group, written.
        unsafe { (1..=k).fold(ld32(g + START), |s, j| s.wrapping_add(self.value17(SIDE_GAPS, at + j, x - k as u32 + j as u32))) }
    }

    /// Node `x`'s line (its line group's first's, and the steps after it).
    unsafe fn line17(&self, x: u32) -> u32 {
        let (lg, k) = self.line_group(x);
        // SAFETY: node `x`'s line group, written.
        unsafe { (1..=k).fold(ld32(lg), |l, j| l.wrapping_add(self.value17(SIDE_LINES, lg + LINE_STEPS + j, x - k as u32 + j as u32))) }
    }

    /// Open node `i`'s start made `start`, between the node before's and the node after's: its gap or group start,
    /// the next node's gap, and both nodes' lines.
    pub(super) unsafe fn set_start17(&mut self, i: u32, start: u64) -> R {
        let opens = self.part(part::OPEN);
        // SAFETY: the open frames.
        let found = (0..self.open_len).rev().find(|&k| unsafe { ld32(opens + k as usize * OPEN as usize) } == i);
        let Some(fk) = found else { return self.fail(fail::NOT_OPEN, i) };
        let has_next = i + 1 < self.n;
        // SAFETY: nodes `i - 1`, `i` and `i + 1` written.
        unsafe {
            let prev = if i == 0 { 0 } else { u64::from(self.start17(i - 1)) };
            let next = if has_next { u64::from(self.start17(i + 1)) } else { self.source_len };
            if start < prev || start > next {
                return self.fail(fail::BOUNDS, i);
            }
            let s = start as u32;
            let gaps = field_at(GAPS, self.gn());
            let (g, k) = self.group(i);
            if k == 0 {
                st32(g + START, s);
            } else {
                self.put17(SIDE_GAPS, g + gaps + k, i, s - prev as u32, ESCAPE)?;
            }
            if has_next {
                let (g1, k1) = self.group(i + 1);
                if k1 != 0 {
                    self.put17(SIDE_GAPS, g1 + gaps + k1, i + 1, next as u32 - s, ESCAPE)?;
                }
            } else {
                self.prev_start = start;
            }
            if self.holds_lines() {
                let line_after = has_next.then(|| self.line17(i + 1));
                let line = r16::line(self.newline_index(), &TapeView::default(), s);
                let (lg, lk) = self.line_group(i);
                if lk == 0 {
                    st32(lg, line);
                } else {
                    self.put17(SIDE_LINES, lg + LINE_STEPS + lk, i, line.wrapping_sub(self.line17(i - 1)), ESCAPE)?;
                }
                match line_after {
                    Some(after) => {
                        let (lg1, lk1) = self.line_group(i + 1);
                        if lk1 != 0 {
                            self.put17(SIDE_LINES, lg1 + LINE_STEPS + lk1, i + 1, after.wrapping_sub(line), ESCAPE)?;
                        }
                    }
                    // The last node: the cursor is at its start.
                    None => {
                        let next_line = self.next_of(line);
                        let line_from = r16::line_start(self.newline_index(), &TapeView::default(), line);
                        let v = self.vars_mut();
                        (v.line_at, v.line_from, v.next_line, v.prev_line) = (line, line_from, next_line, line);
                    }
                }
            }
            st64(opens + fk as usize * OPEN as usize + 16, start);
        }
        Ok(())
    }

    /// The bytes `finish17` lays after the groups, at most: the codes, the line groups, the side lists (their table,
    /// each list's starts, the kept entries), the newline index and its word.
    pub fn tail17(&self) -> u64 {
        let n = u64::from(self.n);
        let lines = if self.holds_lines() { n.div_ceil(u64::from(LINE_GROUP)) * LINE as u64 } else { 0 };
        let starts = SIDES as u64 * 4 * (n.div_ceil(u64::from(SIDE_BLOCK)) + 1);
        HEAD as u64 + n.div_ceil(u64::from(self.gn())) * LINE as u64 + n.next_multiple_of(LINE as u64) + lines + 8 * SIDES as u64 + starts + 8 * (self.len(part::KEPT17) / KEPT) + 8 + self.len(part::LINES) + 8
    }

    /// The tape's tail after its groups and its header (`g17::lay`'s layout), in the tape's part, its room reserved
    /// (`tail17`): the codes, the line groups, the side lists (each kept entry at its rank), the newline index.
    pub(super) unsafe fn finish17(&mut self) -> R {
        if self.bad != 0 {
            return Err(self.bad);
        }
        let n = self.n;
        if self.open_len != 0 {
            return self.fail(fail::UNCLOSED, n);
        }
        // SAFETY: every node written; the tape's room for its tail, checked after the passes that may keep more.
        unsafe {
            if self.vars().dirty & PLACES_DIRTY != 0 {
                self.places_again17()?;
            }
            if self.vars().dirty & PRESENCE_DIRTY != 0 {
                self.presence_again17();
            }
            self.room(part::OUT, self.tail17())?;
            let out = self.part(part::OUT);
            let nn = n as usize;
            let groups = nn.div_ceil(self.gn() as usize);
            let codes_at = HEAD + groups * LINE;
            copy(out + codes_at, self.part(part::CODES17), nn as u64);
            let mut pos = (codes_at + nn).next_multiple_of(LINE);
            zero(out + codes_at + nn, (pos - codes_at - nn) as u64);
            let line_groups_at = if self.holds_lines() {
                let at = pos;
                let len = nn.div_ceil(LINE_GROUP as usize) * LINE;
                copy(out + at, self.part(part::LINES17), len as u64);
                pos += len;
                at
            } else {
                0
            };
            // The side lists: their table, then each list's starts (a u32 a block of `SIDE_BLOCK` nodes, and one
            // more) and entries, each a marked node's last kept value at its rank among the list's marked nodes.
            let side_at = pos;
            zero(out + side_at, 8 * SIDES as u64);
            pos += 8 * SIDES;
            let side_blocks = nn.div_ceil(SIDE_BLOCK as usize);
            let mask_words = nn.div_ceil(64);
            let per_block = (SIDE_BLOCK / 64) as usize;
            let word = |f: usize, w: usize| ld64(self.part(part::MASKS17) + (w * SIDES + f) * 8);
            let mut lists = [(0usize, 0usize); SIDES];
            for (f, list) in lists.iter_mut().enumerate() {
                let starts = pos;
                let mut k = 0u32;
                for blk in 0..=side_blocks {
                    st32(out + pos, k);
                    pos += 4;
                    for w in blk * per_block..((blk + 1) * per_block).min(mask_words) {
                        k += word(f, w).count_ones();
                    }
                }
                *list = (starts, pos);
                st32(out + side_at + 8 * f, starts as u32);
                st32(out + side_at + 8 * f + 4, pos as u32);
                pos += 8 * k as usize;
            }
            let kept = self.part(part::KEPT17);
            for e in (0..self.len(part::KEPT17) as usize).step_by(KEPT as usize) {
                let (key, v) = (ld32(kept + e), ld32(kept + e + 4));
                let (x, f) = (key & (MAX_NODES17 - 1), (key >> LIST_SHIFT) as usize);
                let w = (x / 64) as usize;
                let bit = 1u64 << (x % 64);
                if word(f, w) & bit == 0 {
                    continue;
                }
                let blk = (x / SIDE_BLOCK) as usize;
                let (starts, entries) = lists[f];
                let mut rank = ld32(out + starts + 4 * blk) + (word(f, w) & (bit - 1)).count_ones();
                for ww in blk * per_block..w {
                    rank += word(f, ww).count_ones();
                }
                let at = out + entries + 8 * rank as usize;
                st32(at, x);
                st32(at + 4, v);
            }
            // The newline index as format 16 holds it, with its word's room.
            let lines_at = pos.next_multiple_of(8);
            zero(out + pos, (lines_at - pos) as u64);
            let lines_len = self.len(part::LINES) as usize;
            copy(out + lines_at, self.part(part::LINES), lines_len as u64);
            zero(out + lines_at + lines_len, 8);
            let end = lines_at + lines_len + 8;
            // The header: format 16's fields 8 to 32 where it has them, then format 17's.
            zero(out, HEAD as u64);
            st64(out, u64::from_le_bytes(*crate::f16::MAGIC17));
            st8(out + 8, self.tag);
            st8(out + 9, self.mark);
            st8(out + 10, self.cw);
            st32(out + 12, self.newlines);
            st64(out + 16, self.source_len);
            st64(out + 24, u64::from(n));
            let fields = [
                (GROUPS_AT, HEAD),
                (SIDE_AT, side_at),
                (LINES_AT, lines_at),
                (LINES_LEN, lines_len),
                (END, end),
                (BLOCKS, nn.div_ceil(super::Z as usize)),
                (CODES_AT, codes_at),
                (PLACES_HELD, usize::from(self.holds_places())),
                (LINE_GROUPS_AT, line_groups_at),
            ];
            for (at, v) in fields {
                st32(out + at, v as u32);
            }
            self.set_len(part::OUT, end as u64);
        }
        Ok(())
    }

    /// Every node's step and place made again (a retag changed a closed node's namedness): `g17::lay`'s walk over the
    /// written nodes, each node's subtree from its size.
    unsafe fn places_again17(&mut self) -> R {
        let n = self.n;
        let gn = self.gn();
        let mut open: Vec<(u32, u32, u32)> = Vec::new();
        // SAFETY: every node written.
        unsafe {
            for i in 0..n {
                let (g, k) = self.group(i);
                if k == 0 {
                    self.vars_mut().family_direct = 0;
                }
                while open.last().is_some_and(|&(_, e, _)| e <= i) {
                    open.pop();
                }
                let size = self.value17(SIDE_SIZES, g + field_at(SIZES, gn) + k, i);
                let named = self.named17(self.number17(i));
                let (parent, place) = match open.last_mut() {
                    Some((q, _, count)) => {
                        let place = *count;
                        *count += u32::from(named);
                        (*q, place)
                    }
                    None => (NONE, 0),
                };
                open.push((i, i + size, 0));
                let step = if parent == NONE { 0 } else { i - parent };
                self.family17(i, g, k, parent, place, step)?;
            }
        }
        Ok(())
    }

    /// The presence's words and the faults made again from every node's number (a retag changed a code).
    unsafe fn presence_again17(&mut self) {
        let words = 8 * (u64::from(self.kw) + u64::from(self.fw));
        let n = self.n;
        // SAFETY: the presence's words for every block; the faults' room for every node was each node's.
        unsafe {
            let blocks = if self.flags & 1 != 0 { u64::from(n.div_ceil(super::Z)) } else { 0 };
            zero(self.part(part::PRESENCE), words * (1 + blocks));
            self.set_len(part::ERRORS, 0);
            for x in 0..n {
                let number = self.number17(x);
                let _ = self.present17(x, number);
            }
        }
    }
}

thread_local! {
    /// `State::run17`'s columns of its nodes' parents, places and lines, their room kept from run to run.
    static RUN_COLUMNS: std::cell::Cell<Vec<u32>> = const { std::cell::Cell::new(Vec::new()) };
    /// `State::run17`'s nodes open after its run, each with its named children.
    static OPEN_AFTER: std::cell::Cell<Vec<(u32, u32)>> = const { std::cell::Cell::new(Vec::new()) };
}

/// Whether a run's nodes are in bounds (`State::run17`'s check), eight at once: each start from the last one's on (the
/// first from `prev_start`) and in the source, each closed node's end from its start and in the source, its subtree in
/// the run.
fn run_in_bounds(starts: &[u32], sizes: &[u32], ends: &[u32], prev_start: u64, source_len: u64) -> bool {
    use rerail_simd::prelude::*;
    if prev_start > u64::from(u32::MAX) {
        return starts.is_empty();
    }
    let n = starts.len();
    // A start or end is 32 bits: a source past them bounds none.
    let limit = source_len.min(u64::from(u32::MAX)) as u32;
    let (zero, lim, mut prev, mut bad) = (u32x8::splat(0), u32x8::splat(limit), prev_start as u32, mask32x8::splat(false));
    let mut j = 0;
    while j + 8 <= n {
        let start = u32x8::from_slice(&starts[j..j + 8]);
        let before = u32x8::from_array(std::array::from_fn(|q| if q == 0 { prev } else { starts[j + q - 1] }));
        let (size, end) = (u32x8::from_slice(&sizes[j..j + 8]), u32x8::from_slice(&ends[j..j + 8]));
        // The nodes from each on, to the run's end: a subtree's most.
        let room = u32x8::splat(n as u32) - u32x8::from_array(std::array::from_fn(|q| (j + q) as u32));
        let closed = size.simd_ne(zero);
        bad |= start.simd_lt(before) | start.simd_gt(lim);
        bad |= closed & (end.simd_lt(start) | end.simd_gt(lim) | size.simd_gt(room));
        prev = starts[j + 7];
        j += 8;
    }
    let mut tail_bad = false;
    for q in j..n {
        let (start, size) = (starts[q], sizes[q]);
        tail_bad |= start < prev || start > limit;
        tail_bad |= size != 0 && (ends[q] < start || ends[q] > limit || size as usize > n - q);
        prev = start;
    }
    !bad.any() && !tail_bad
}

/// The first node of a run out of bounds (`run_in_bounds`), node by node.
fn first_out_of_bounds(starts: &[u32], sizes: &[u32], ends: &[u32], prev_start: u64, source_len: u64) -> Option<usize> {
    let n = starts.len();
    let mut prev = prev_start;
    for j in 0..n {
        let (start, size, end) = (u64::from(starts[j]), sizes[j], u64::from(ends[j]));
        if start < prev || start > source_len || (size != 0 && (end < start || end > source_len || j + size as usize > n)) {
            return Some(j);
        }
        prev = start;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{first_out_of_bounds, run_in_bounds};

    /// The run's check, eight nodes at once, is the node-by-node one: on runs in bounds, and on runs with one node out
    /// (a start back, a start or end past the source, an end before its start, a subtree past the run), at every place
    /// in a block of eight and the tail's.
    #[test]
    fn run_bounds_are_each_nodes() {
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut r = |m: u32| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % u64::from(m)) as u32
        };
        for round in 0..20_000 {
            let n = 1 + r(40) as usize;
            let source_len = u64::from(r(4) * 1000 + 50 + n as u32 * 8);
            let prev_start = u64::from(r(20));
            let mut starts: Vec<u32> = Vec::with_capacity(n);
            let mut at = prev_start as u32;
            for _ in 0..n {
                at += r(5);
                starts.push(at);
            }
            let sizes: Vec<u32> = (0..n).map(|j| if r(4) == 0 { 0 } else { 1 + r((n - j) as u32) }).collect();
            let ends: Vec<u32> = (0..n).map(|j| starts[j] + r(30)).collect();
            let (mut starts, mut sizes, mut ends) = (starts, sizes, ends);
            if round % 2 == 1 {
                let j = r(n as u32) as usize;
                match r(5) {
                    0 if j > 0 || prev_start > 0 => starts[j] = if j > 0 { starts[j - 1] - 1.min(starts[j - 1]) } else { 0 },
                    1 => starts[j] = source_len as u32 + 1 + r(3),
                    2 => (sizes[j], ends[j]) = (1, source_len as u32 + 1),
                    3 => (sizes[j], ends[j]) = (1, starts[j].wrapping_sub(1)),
                    _ => sizes[j] = (n - j) as u32 + 1 + r(3),
                }
            }
            let fast = run_in_bounds(&starts, &sizes, &ends, prev_start, source_len);
            let slow = first_out_of_bounds(&starts, &sizes, &ends, prev_start, source_len);
            assert_eq!(fast, slow.is_none(), "round {round}: {starts:?} {sizes:?} {ends:?} from {prev_start} in {source_len}: {slow:?}");
        }
        // A source past 32 bits bounds no 32-bit start or end.
        assert!(run_in_bounds(&[5, u32::MAX], &[1, 1], &[u32::MAX, u32::MAX], 0, 1 << 40));
        assert!(!run_in_bounds(&[5], &[1], &[6], u64::from(u32::MAX) + 1, 1 << 40));
    }
}
