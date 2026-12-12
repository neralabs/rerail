//! Format 16 written by the writer (decision 0434 §6), its Rust written directly (`writer16`, decision 0532): the
//! host's region, each part its own buffer, named in the state by its offset from the state's address. Before each
//! op the host reserves what the op can need, as a `Vec` reserves before a push, so an op never finds a part full:
//! a full part is the device's failure, whose document is parsed again on the host.

use super::{Finished, K, Lang, Tape16, Tape16Z, Written, Z, before, bytes_for, mask, stride_of};
use crate::writer16 as ops;
use rerail_clif::writer::{self as w, LAID_AT, OPEN, Part, SIDE_AREA, SIDE_HEAD, SIDE_UNIT, State, TABLE, part};

/// An op called in its Rust (`writer16`); in a test, by the JIT's where the writer has it (`Jit`).
macro_rules! call {
    ($w:expr, $op:ident($($a:expr),*)) => {{
        #[cfg(test)]
        // SAFETY: the op's own: the JIT's function is the same op, of the same signature.
        let r = match $w.jit { Some(j) => unsafe { (j.$op)($($a),*) }, None => unsafe { ops::$op($($a),*) } };
        // SAFETY: the op's own (its caller's).
        #[cfg(not(test))]
        let r = unsafe { ops::$op($($a),*) };
        r
    }};
}

/// The ops compiled by the JIT (decision 0434 §6, R15), a test's: what `Writer` calls in place of their Rust.
#[cfg(test)]
pub(super) struct Jit {
    _module: rerail_clif::jit::Writer,
    w_open: unsafe extern "C" fn(*const u8, u32, u64) -> u32,
    w_close: unsafe extern "C" fn(*const u8, u64) -> u32,
    w_leaf: unsafe extern "C" fn(*const u8, u32, u64, u64) -> u32,
    w_commit: unsafe extern "C" fn(*const u8) -> u32,
    w_retag: unsafe extern "C" fn(*const u8, u32, u32) -> u32,
    w_set_start: unsafe extern "C" fn(*const u8, u32, u64) -> u32,
    w_finish_blocks: unsafe extern "C" fn(*const u8) -> u32,
    w_finish_tail: unsafe extern "C" fn(*const u8) -> u32,
}

#[cfg(test)]
impl Jit {
    /// The JIT's ops, for the test's life.
    pub(super) fn leaked() -> &'static Jit {
        let m = rerail_clif::jit::Writer::new();
        // SAFETY: each function is the op of that name, compiled to the signature it is typed with here
        // (`writer::signature`: the state's address, then the op's parameters), in the C convention.
        unsafe {
            Box::leak(Box::new(Jit {
                w_open: std::mem::transmute::<*const u8, unsafe extern "C" fn(*const u8, u32, u64) -> u32>(m.function("w_open")),
                w_close: std::mem::transmute::<*const u8, unsafe extern "C" fn(*const u8, u64) -> u32>(m.function("w_close")),
                w_leaf: std::mem::transmute::<*const u8, unsafe extern "C" fn(*const u8, u32, u64, u64) -> u32>(m.function("w_leaf")),
                w_commit: std::mem::transmute::<*const u8, unsafe extern "C" fn(*const u8) -> u32>(m.function("w_commit")),
                w_retag: std::mem::transmute::<*const u8, unsafe extern "C" fn(*const u8, u32, u32) -> u32>(m.function("w_retag")),
                w_set_start: std::mem::transmute::<*const u8, unsafe extern "C" fn(*const u8, u32, u64) -> u32>(m.function("w_set_start")),
                w_finish_blocks: std::mem::transmute::<*const u8, unsafe extern "C" fn(*const u8) -> u32>(m.function("w_finish_blocks")),
                w_finish_tail: std::mem::transmute::<*const u8, unsafe extern "C" fn(*const u8) -> u32>(m.function("w_finish_tail")),
                _module: m,
            }))
        }
    }
}

/// The most a block's four side-list parts take, laid (`w_lay`): each a u16 a sub-block, a byte and 8 bytes an
/// entry, and 8 bytes of room.
const LAID_MAX: usize = 4 * (2 * (Z / 256) + 9 * Z) + 8;

/// The laid side lists of `count` blocks holding `entries` entries in all, at most: each list's sub-block counts, and
/// an offset byte and a value (8 bytes at most) an entry (`writer16::State::laid_len`).
fn laid_most(count: usize, entries: usize) -> usize {
    count * (4 * 2 * (Z / 256) + 8) + 9 * entries
}
/// The most a 16z piece holds raw (a column of 8-byte cells and its part), and the most a final block adds to
/// the payload while its pieces are stored (each raw at the end, the last one's LZ4 room past it).
const PIECE_MAX: usize = 8 * Z + (2 * (Z / 256) + 9 * Z);
const ZBLOCK_MAX: usize = 4 * PIECE_MAX + w::lz4_bound(PIECE_MAX as u64) as usize + 64;

/// What a fresh byte of the tape's buffer holds: in tests not zero, so a byte the ops do not write shows.
const FRESH: u8 = if cfg!(test) { 0xa5 } else { 0 };

/// What a writer writes a tape of (`Writer::begin_with`): a document of `source` in `lang`, of about `nodes` nodes,
/// the producer's `tag`, in 16z where `z`, with each block's presence where `blocks`. `sha256`: the source's digest
/// where its reader took it already (the observer's, as it read the file), so the writer takes none of its own.
/// `g17`: format 17 holding what it names (AD-010), written from the writer's record of its nodes at `finish`, where
/// given (then `z` is not).
pub struct Document<'a> {
    pub lang: &'a Lang,
    pub source: &'a [u8],
    pub tag: u8,
    pub z: bool,
    pub blocks: bool,
    pub nodes: usize,
    pub sha256: Option<[u8; 32]>,
    /// Format 17 holding what it names (AD-011), else 16 or 16z (`z`).
    pub g17: Option<super::g17::Holds>,
    /// The language's named codes, a bit a code (`aux_index::named_codes`, the set its auxiliary index is built
    /// with): what format 17's places count. `None`: the language's own (`Lang::named_codes`).
    pub named: Option<&'a [u64]>,
}

impl<'a> Document<'a> {
    /// A document of no known hash.
    pub fn new(lang: &'a Lang, source: &'a [u8], tag: u8, z: bool, blocks: bool, nodes: usize) -> Self {
        Document { lang, source, tag, z, blocks, nodes, sha256: None, g17: None, named: None }
    }
}

/// Format 16 or 16z written in one pass as a parser goes (decision 0434 §2), by the writer's ops in CLIF (§6)
/// through their Rust: `f16::Writer`. Its API and its bytes are the hand-written reference writer's
/// (`reference::Writer`, whose doc says what each op writes where), which the tests check it against (R13, R16).
pub struct Writer {
    state: Box<State>,
    /// The parts' buffers, by `part::*`, each its capacity long.
    parts: [crate::Vector<u8>; part::COUNT],
    presence_words: (usize, usize),
    keep_blocks: bool,
    z: bool,
    /// Format 17 holding what it names (AD-011): the ops write each node into its group (`writer16::g17`), the tape
    /// part at a cache line (`g17::aligned_room`), and `finish` lays its tail where it is.
    g17: Option<super::g17::Holds>,
    /// The tape `finish` gave out: its buffer's address and the bytes of it written (its length before it was cut to
    /// the tape's), which `recycle` takes back as they are.
    given: (usize, usize),
    /// Where its tapes go (decision 0353 step 4a, row 17): rooms every reader reads, the device too. With them the OUT
    /// part is `region`'s free bytes, and `finish` gives the tape out where it lies; without them, or where none is
    /// given, it is `parts[OUT]`, a vector of the writer's own.
    rooms: Option<std::sync::Arc<dyn crate::home::Rooms>>,
    region: Option<Box<dyn crate::home::Region>>,
    /// Each node as the ops were given it, its edits included (`retag`, `set_start`): what its auxiliary index is laid
    /// from (`Finished::nodes`), so the tape is not read back for it. A producer that writes its nodes through the
    /// state itself (`state_address`) leaves it short, and its index is read off its tape.
    nodes: crate::aux_index::Nodes,
    /// The nodes opened and not yet closed, innermost last.
    opened: Vec<u32>,
    /// The source's SHA-256, taken at `begin`, where the newline index reads the source.
    digest: Option<super::SourceDigest>,
    /// A part held at its capacity (a test's: the device's region, which the host does not grow).
    #[cfg(test)]
    fixed: Option<(u32, u64)>,
    /// The JIT's ops, called in place of their Rust (a test's).
    #[cfg(test)]
    pub(super) jit: Option<&'static Jit>,
}

impl Writer {
    /// A writer of a document of `source` in `lang`, of about `nodes` nodes, in 16z where `z`, with each block's
    /// presence where `blocks`. Its parts' room is reserved for `nodes` nodes, their side lists' usual share and the
    /// source's newline index: more nodes grow them.
    pub fn new(lang: &Lang, source: &[u8], terminators: crate::newlines::Terminators, tag: u8, z: bool, blocks: bool, nodes: usize) -> Self {
        // (`Writers::take_for` takes the machine's writer between documents instead.)
        let mut w = Writer::empty();
        w.begin(&Document::new(lang, source, tag, z, blocks, nodes), terminators);
        w
    }

    /// The writer's tapes go to `rooms` from its next document (decision 0353 step 4a, row 17; `placing`): a region
    /// left from other rooms is not this document's.
    pub fn place_in(&mut self, rooms: Option<std::sync::Arc<dyn crate::home::Rooms>>) {
        let same = match (&self.rooms, &rooms) {
            (Some(a), Some(b)) => std::sync::Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        if !same {
            self.region = None;
        }
        self.rooms = rooms;
    }

    /// The writer between documents, kept for the next (`Writers::give`): its rooms and their region stay with their
    /// run, so a writer kept holds no run's memory. Its tape, once finished, is the document's own: `finish` took it
    /// out.
    pub fn release_rooms(&mut self) {
        self.region = None;
        self.rooms = None;
    }

    /// A writer of no document yet, its parts empty: `begin` starts each.
    pub fn empty() -> Self {
        Writer { state: Box::default(), parts: Default::default(), presence_words: (0, 0), keep_blocks: false, z: false, g17: None, given: (0, 0), nodes: Default::default(), opened: Vec::new(), digest: None, rooms: None, region: None, #[cfg(test)] fixed: None, #[cfg(test)] jit: None }
    }

    /// A writer of no document yet whose tapes go to `rooms` where it is given them (decision 0353 step 4a): each
    /// written in a region's free bytes and given out there by `finish`, never copied into a room after.
    pub fn placing(rooms: Option<std::sync::Arc<dyn crate::home::Rooms>>) -> Self {
        Writer { rooms, ..Writer::empty() }
    }

    /// The tape's bytes (its OUT part) written in `room` from here on: the tape lies where it was written, and
    /// `finish` gives it there (decision 0736, B4).
    pub fn out_in(&mut self, room: std::sync::Arc<dyn rerail_vector::Room>) {
        self.parts[part::OUT as usize] = crate::Vector::new_in(room);
    }

    /// The next document, in this writer: as `new`, its parts' buffers kept from the documents before (each grown only
    /// where it is short, so a writer used again zeroes no room), as simdjson's parser keeps its tape from one document to
    /// the next. A buffer's bytes are the last document's: the ops write each byte before they read it (in tests every
    /// part kept is filled with `FRESH`, so a byte read before it is written shows).
    /// The line index is of the source's lines as its language's `terminators` end them (decision 0612).
    pub fn begin(&mut self, doc: &Document<'_>, terminators: crate::newlines::Terminators) {
        self.begin_with(doc, |out| crate::newlines::index_into(out, doc.source, terminators));
    }

    /// `begin`, the newline index written into its part by `lines` (`newlines::index_of`), in the part's own buffer: a
    /// producer that has the source's newlines (tier 1's bits) makes it with no scan of the source.
    pub fn begin_with(&mut self, doc: &Document<'_>, lines: impl FnOnce(&mut crate::Vector<u8>)) {
        let &Document { lang, source, tag, z, blocks, nodes, sha256, g17, named } = doc;
        let z = z && g17.is_none();
        self.g17 = g17;
        // The named codes format 17's places count: the document's set, else its language's (`Lang::named_codes`).
        let named = if g17.is_some_and(|h| h.places) { named.unwrap_or(lang.named_codes()) } else { &[] };
        let source_len = source.len() as u64;
        let wd = lang.widths;
        let cw = bytes_for(source_len);
        let mut index = std::mem::take(&mut self.parts[part::LINES as usize]);
        lines(&mut index);
        let lines = index;
        // The source's digest where its reader took it; none taken here: a tape's index takes it where it is laid
        // (`AuxFor::make`), and a parse whose tape has no index (a rule file's) never reads it.
        self.digest = sha256.map(|sha256| super::SourceDigest::taken(sha256, source));
        self.nodes.clear();
        self.nodes.reserve(nodes);
        self.opened.clear();
        let newlines = crate::newlines::count(&lines).unwrap_or(0);
        let (kind_words, field_words) = lang.presence_words();
        let w3 = [wd[0] as u32, wd[1] as u32, wd[2] as u32];
        let mut state = Box::new(State {
            esc: [mask(wd[0]), mask(wd[1]), mask(wd[2])],
            source_len,
            prev_start: 0,
            w: w3,
            cw: cw as u32,
            vw: [lang.low_w as u32, 4, bytes_for(source_len) as u32, bytes_for(source_len) as u32],
            cut: lang.cut,
            per: lang.per,
            stride: stride_of(wd, cw) as u32,
            at: std::array::from_fn(|r| (Z * before(wd, r)) as u32),
            flags: u32::from(blocks)
                | u32::from(z) << 1
                | match g17 {
                    Some(h) => ops::G17 | if h.places { ops::HOLDS_PLACES } else { 0 } | if h.lines { ops::HOLDS_LINES } else { 0 },
                    None => 0,
                },
            kw: kind_words as u32,
            fw: field_words as u32,
            tag: u32::from(tag),
            mark: u32::from(lang.revision),
            newlines,
            ..State::default()
        });
        debug_assert_eq!(state.stride, w::stride_of(w3, cw as u32));
        // The language's kinds' part, made once with it (`Lang::kinds_part`), into this part's own buffer: built from
        // the code table at each document, it was a third of a small document's writer (a rule file's).
        let mut kinds = std::mem::take(&mut self.parts[part::KINDS as usize]);
        kinds.clear();
        kinds.extend_from_slice(lang.kinds_part());
        let words = 8 * (kind_words + field_words);
        let count = nodes.div_ceil(Z).max(1);
        let buckets = (4 * count).next_power_of_two().max(64);
        state.zbuckets = buckets as u32;
        let stride = state.stride as usize;
        let mut lens = [0u64; part::COUNT];
        (lens[part::KINDS as usize], lens[part::PRESENCE as usize], lens[part::LINES as usize]) = (kinds.len() as u64, words as u64, lines.len() as u64);
        lens[part::NAMED17 as usize] = 8 * named.len() as u64;
        // Format 17's parts for the hint's nodes (`writer16::rooms17`), and its tape's: its groups, codes, line groups,
        // side lists' table and starts and a kept escape in eight nodes, the newline index, its presence and faults.
        let r17 = g17.map(|h| ops::rooms17(nodes, h.lines, h.places, words, blocks));
        let room17 = |k: u32| r17.map_or(0, |r| r.iter().find(|p| p.0 == k as usize).map_or(0, |p| p.1)) + 8;
        let out17 = room17(part::OUT) + room17(part::CODES17) + room17(part::LINES17) + 8 * 8 * (nodes.div_ceil(1024) + 2) + nodes + lines.len() + 64 + super::presence::HEAD + room17(part::PRESENCE) + 4 * Z;
        if z {
            // 16z's payload follows its header's room; its seen pieces' buckets start empty.
            lens[part::OUT as usize] = w::HEAD16 as u64;
            lens[part::SEEN as usize] = 4 * buckets as u64;
            lens[part::LZ as usize] = u64::from(w::LZ_TABLES);
        }
        let caps: [usize; part::COUNT] = [
            kinds.len() + 8,
            64 * OPEN as usize,
            // 16: the tape is this part (R4): its blocks, then the tail's room at `finish` (the side lists' usual share,
            // their part starts, the newline index) and the presence's after it, so a tape within the hint is not
            // moved.
            if g17.is_some() { out17 } else if z { w::HEAD16 as usize + ZBLOCK_MAX + 64 } else { w::HEAD16 as usize + count * stride + 8 + nodes / 2 + 16 * (count + 1) + lines.len() + 9 * 4 * count + 64 + 8 + 8 + super::presence::HEAD + words * (1 + if blocks { count } else { 0 }) },
            count * TABLE as usize,
            2 * SIDE_AREA as usize,
            64,
            // A block's laid parts, and the 8 bytes past them `reserve` keeps: the first node's `reserve_final` asks
            // for that much, and a part held at `LAID_MAX` was moved to twice it at once.
            LAID_MAX + 8,
            count * LAID_AT as usize,
            words * (1 + if blocks { count + 1 } else { 0 }) + 8,
            lines.len() + 8,
            if z { 2 * stride + 8 } else { 8 },
            64,
            if z { 4 * count * w::PIECE as usize + 8 } else { 8 },
            if z { 4 * buckets + 8 } else { 8 },
            if z { count * (Z / K) * cw + 8 } else { 8 },
            if z { w::LZ_TABLES as usize + 8 } else { 8 },
            // The faults: room for a block's (each node may be one), as the first node's `reserve_final` asks.
            4 * Z + 8,
            room17(part::CODES17),
            room17(part::LINES17),
            room17(part::MASKS17),
            if g17.is_some() { (nodes / 8).max(64) * ops::KEPT as usize + 8 } else { 8 },
            8 * named.len() + 8,
            std::mem::size_of::<ops::Vars17>() + 8,
            8,
        ];
        // The kinds' table and the newline index are their parts, made where they are computed.
        self.parts[part::KINDS as usize] = kinds;
        self.parts[part::LINES as usize] = lines;
        // The tape's part in a region of the writer's rooms, where it has them: its free bytes kept from the document
        // before where they hold the hint, else a region of the hint's size (the one before given back). Format 17's
        // from a cache line (`line_up`).
        let pad = if g17.is_some() { crate::reads::f17::LINE } else { 0 };
        if let Some(rooms) = &self.rooms
            && self.region.as_mut().is_none_or(|r| r.free().len() < caps[part::OUT as usize] + pad)
        {
            self.region = None;
            self.region = rooms.region(caps[part::OUT as usize] + pad);
        }
        if g17.is_some()
            && let Some(r) = self.region.as_mut()
        {
            line_up(r.as_mut());
        }
        #[cfg(test)]
        if let Some(r) = self.region.as_mut() {
            r.free().fill(FRESH);
        }
        // Format 17's tape part at a cache line, in its room where it has one (`out_in`): the one before's where it is
        // at one and holds the hint.
        if g17.is_some() && self.region.is_none() {
            let out = &mut self.parts[part::OUT as usize];
            if !(out.as_ptr() as usize).is_multiple_of(crate::reads::f17::LINE) || out.len() < caps[part::OUT as usize] {
                *out = super::g17::aligned_room_in(caps[part::OUT as usize], out.room().cloned());
            }
        }
        for (k, (buf, &cap)) in self.parts.iter_mut().zip(&caps).enumerate() {
            if k as u32 == part::OUT && self.region.is_some() {
                continue;
            }
            // Kept from the document before; in tests made `FRESH`, as a byte the ops read before they write it shows.
            #[cfg(test)]
            if k as u32 != part::KINDS && k as u32 != part::LINES {
                buf.fill(FRESH);
            }
            let _ = k;
            if buf.len() < cap {
                buf.resize(cap, if cfg!(test) { FRESH } else { 0 });
            }
        }
        // What the ops read before they write: the presence's words (each node's bits are or-ed in), and in 16z the
        // seen pieces' buckets (empty) and the LZ4 tables.
        self.parts[part::PRESENCE as usize][..words * (1 + if blocks { count + 1 } else { 0 })].fill(0);
        // Format 17's named codes, and its variables (`writer16::Vars17`) zero.
        for (k, word) in named.iter().enumerate() {
            self.parts[part::NAMED17 as usize][8 * k..8 * k + 8].copy_from_slice(&word.to_le_bytes());
        }
        self.parts[part::VARS17 as usize][..std::mem::size_of::<ops::Vars17>()].fill(0);
        if z {
            self.parts[part::SEEN as usize][..4 * buckets].fill(0xff);
            self.parts[part::LZ as usize][..w::LZ_TABLES as usize].fill(0);
        }
        (self.presence_words, self.keep_blocks, self.z) = ((kind_words, field_words), blocks, z);
        #[cfg(test)]
        {
            self.fixed = None;
        }
        for (k, &len) in lens.iter().enumerate() {
            *self.part_mut(&mut state, k) = Part { at: 0, cap: 0, len };
        }
        self.state = state;
        self.bind();
    }

    /// A tape this writer finished, given back: its bytes are the next document's room (`begin` keeps them), so a writer
    /// used again allocates no tape.
    pub fn recycle(&mut self, tape: super::Written) {
        let Some(mut buf) = tape.into_own() else { return };
        let (at, written) = std::mem::take(&mut self.given);
        if buf.as_ptr() as usize != at || written <= self.parts[part::OUT as usize].len() {
            return;
        }
        // SAFETY: the same allocation `finish` gave out (laying the presence did not move it), whose first `written`
        // bytes were written (each initialized before `finish` cut the length to the tape's), within its capacity.
        unsafe { buf.set_len(written.min(buf.capacity())) };
        self.parts[part::OUT as usize] = buf;
        self.bind();
    }

    fn part_mut<'s>(&self, state: &'s mut State, k: usize) -> &'s mut Part {
        match k as u32 {
            part::KINDS => &mut state.kinds,
            part::OPEN => &mut state.open,
            part::OUT => &mut state.out,
            part::TABLE => &mut state.table,
            part::SIDES => &mut state.sides,
            part::FREE => &mut state.free,
            part::LAID => &mut state.laid,
            part::LAID_AT => &mut state.laid_at,
            part::PRESENCE => &mut state.presence,
            part::LINES => &mut state.lines,
            part::ROOMS => &mut state.rooms,
            part::ROOM_FREE => &mut state.room_free,
            part::PIECES => &mut state.pieces,
            part::SEEN => &mut state.seen,
            part::CKPT => &mut state.ckpt,
            part::LZ => &mut state.lz,
            part::ERRORS => &mut state.errors,
            part::CODES17 => &mut state.codes17,
            part::LINES17 => &mut state.lines17,
            part::MASKS17 => &mut state.masks17,
            part::KEPT17 => &mut state.kept17,
            part::NAMED17 => &mut state.named17,
            part::VARS17 => &mut state.vars17,
            _ => &mut state.ops17,
        }
    }

    /// Each part's place and capacity in the state, from its buffer (8 bytes of each kept as room past its last).
    fn bind(&mut self) {
        let base = std::ptr::from_ref::<State>(&self.state) as i64;
        let mut state = *self.state;
        let region = self.region.as_mut().map(|r| {
            let free = r.free();
            (free.as_mut_ptr() as i64, free.len())
        });
        for k in 0..part::COUNT {
            let (at, len) = match region {
                Some(r) if k as u32 == part::OUT => r,
                // Format 17's ops' table, the CLIF ops' (`writer16::OPS17`): its own, no buffer's.
                _ if k as u32 == part::OPS17 => (std::ptr::from_ref(&ops::OPS17) as i64, std::mem::size_of::<ops::Ops17>() + 8),
                _ => (self.parts[k].as_ptr() as i64, self.parts[k].len()),
            };
            let cap = len.saturating_sub(8) as u64;
            #[cfg(test)]
            let cap = match self.fixed {
                Some((f, fixed)) if f as usize == k => fixed,
                _ => cap,
            };
            let p = self.part_mut(&mut state, k);
            p.at = at.wrapping_sub(base);
            p.cap = cap;
        }
        *self.state = state;
    }

    fn len_of(&self, k: u32) -> usize {
        let s = &self.state;
        let p = match k {
            part::KINDS => &s.kinds,
            part::OPEN => &s.open,
            part::OUT => &s.out,
            part::TABLE => &s.table,
            part::SIDES => &s.sides,
            part::FREE => &s.free,
            part::LAID => &s.laid,
            part::LAID_AT => &s.laid_at,
            part::PRESENCE => &s.presence,
            part::LINES => &s.lines,
            part::ROOMS => &s.rooms,
            part::ROOM_FREE => &s.room_free,
            part::PIECES => &s.pieces,
            part::SEEN => &s.seen,
            part::CKPT => &s.ckpt,
            part::LZ => &s.lz,
            part::ERRORS => &s.errors,
            part::CODES17 => &s.codes17,
            part::LINES17 => &s.lines17,
            part::MASKS17 => &s.masks17,
            part::KEPT17 => &s.kept17,
            part::NAMED17 => &s.named17,
            part::VARS17 => &s.vars17,
            _ => &s.ops17,
        };
        p.len as usize
    }

    /// Part `k` with room for `need` bytes: its buffer grown (the writer's own memory, moved as a `Vec` grows).
    fn reserve(&mut self, k: u32, need: usize) {
        #[cfg(test)]
        if self.fixed.is_some_and(|f| f.0 == k) {
            return;
        }
        if k == part::OUT
            && let Some(old) = self.region.as_mut()
        {
            let had = old.free().len();
            if need + 8 <= had {
                return;
            }
            // Grown as a vector grows (the writer's own working room): a region twice the size, its bytes moved
            // there, the one before given back; a refused region leaves the tape in a vector of the writer's own.
            let cap = (need + 8).max(2 * had);
            let pad = if self.g17.is_some() { crate::reads::f17::LINE } else { 0 };
            let mut grown = self.rooms.as_ref().and_then(|rooms| rooms.region(cap + pad));
            match grown.as_mut() {
                Some(new) => {
                    if self.g17.is_some() {
                        line_up(new.as_mut());
                    }
                    new.free()[..had].copy_from_slice(&old.free()[..had]);
                }
                None if self.g17.is_some() => {
                    let mut own = super::g17::aligned_room(cap);
                    own[..had].copy_from_slice(old.free());
                    self.parts[k as usize] = own;
                }
                None => {
                    let mut own = std::mem::take(&mut self.parts[k as usize]);
                    own.clear();
                    own.extend_from_slice(old.free());
                    own.resize(cap, FRESH);
                    self.parts[k as usize] = own;
                }
            }
            self.region = grown;
            self.bind();
            return;
        }
        if need + 8 <= self.parts[k as usize].len() {
            return;
        }
        let cap = (need + 8).max(2 * self.parts[k as usize].len());
        if k == part::OUT && self.g17.is_some() {
            // Format 17's tape part grown at a cache line (`g17::aligned_room_in`), in its room, its bytes moved there.
            let mut grown = super::g17::aligned_room_in(cap, self.parts[k as usize].room().cloned());
            let old = &self.parts[k as usize];
            grown[..old.len()].copy_from_slice(old);
            #[cfg(test)]
            grown[old.len()..].fill(FRESH);
            self.parts[k as usize] = grown;
            self.bind();
            return;
        }
        self.parts[k as usize].resize(cap, if k == part::OUT { FRESH } else { 0 });
        self.bind();
    }

    /// Part `k` with room for `need` bytes, exactly: a region laid once for the device, which grows nothing (not
    /// `reserve`'s twice the room before, a host writer's amortized growth).
    fn reserve_exact(&mut self, k: u32, need: usize) {
        if need + 8 <= self.parts[k as usize].len() {
            return;
        }
        self.parts[k as usize].resize(need + 8, if k == part::OUT { FRESH } else { 0 });
        self.bind();
    }

    /// `reserve_exact` where `exact`, else `reserve`.
    fn reserve_by(&mut self, exact: bool, k: u32, need: usize) {
        if exact { self.reserve_exact(k, need) } else { self.reserve(k, need) }
    }

    /// Room for `blocks` blocks made final: their laid parts, their side areas given back, their entries; in 16z
    /// their pieces and their rooms given back.
    fn reserve_final(&mut self, blocks: usize) {
        self.reserve_final_most(blocks, blocks * LAID_MAX, Z * blocks, false);
    }

    /// `reserve_final`, its blocks' laid side lists `laid_most` bytes at most, and `faults` faults; `exact` for a
    /// region laid once for the device (`reserve_exact`).
    fn reserve_final_most(&mut self, blocks: usize, laid_most: usize, faults: usize, exact: bool) {
        if blocks == 0 {
            return;
        }
        let (laid, free) = (self.len_of(part::LAID), self.len_of(part::FREE));
        self.reserve_by(exact, part::LAID, laid + laid_most);
        self.reserve_by(exact, part::FREE, free + 4 * blocks);
        // Each of a block's nodes may be a fault (`w_finalize` lists them).
        let errors = self.len_of(part::ERRORS);
        self.reserve_by(exact, part::ERRORS, errors + 4 * faults);
        // Each block's entry by its number: the blocks made, and the `blocks` more a run (`reserve_run`) may make
        // before it lays them.
        let count = self.state.blocks as usize + blocks;
        self.reserve_by(exact, part::LAID_AT, count * LAID_AT as usize);
        if self.z {
            let (out, rooms) = (self.len_of(part::OUT), self.len_of(part::ROOM_FREE));
            self.reserve_by(exact, part::OUT, out + blocks * ZBLOCK_MAX);
            self.reserve_by(exact, part::ROOM_FREE, rooms + 4 * blocks);
        }
    }

    /// Part `k` held at `cap` bytes, not grown, its buffer's bytes past `cap + 8` (the op's room past its last cell)
    /// set to `canary`.
    #[cfg(test)]
    pub(super) fn fix(&mut self, k: u32, cap: usize, canary: u8) {
        let len = self.len_of(k);
        assert!(len <= cap, "the part's bytes fit");
        let buf = &mut self.parts[k as usize];
        buf.resize(buf.len().max(cap + 8 + 64), 0);
        buf[cap + 8..].fill(canary);
        self.fixed = Some((k, cap as u64));
        self.bind();
    }

    /// Part `k`'s buffer (a test's).
    #[cfg(test)]
    pub(super) fn buffer(&self, k: u32) -> &[u8] {
        &self.parts[k as usize]
    }

    /// Room for a run of up to `nodes` nodes, `depth` open at once, whose ops code calls itself, with no host
    /// between them to reserve (tier 2's words, decision 0434 §6, R17): each block's share as `open` reserves it,
    /// and room for every block made final as `reserve_final` does. A part found full after it is the run's
    /// failure (`fail::FULL`), and the run goes again with more room.
    pub fn reserve_run(&mut self, nodes: usize, depth: usize) {
        if let Some(h) = self.g17 {
            // Format 17: the cursor's open frames, each node-indexed part to the run's last node, and a node's most
            // kept escapes and fault each (`writer16::KEPT_NODE`), so no op of the run finds a part full.
            self.reserve(part::OPEN, (depth + 1) * OPEN as usize);
            let total = self.state.n as usize + nodes;
            let words = 8 * (self.presence_words.0 + self.presence_words.1);
            for (k, need) in ops::rooms17(total, h.lines, h.places, words, self.keep_blocks) {
                self.reserve(k as u32, need);
            }
            let (kept, errors) = (self.len_of(part::KEPT17), self.len_of(part::ERRORS));
            // And a retag's code escape a node (a compiled program retags as it goes).
            self.reserve(part::KEPT17, kept + nodes * (ops::KEPT_NODE + ops::KEPT) as usize);
            self.reserve(part::ERRORS, errors + 4 * nodes);
            return;
        }
        let count = nodes.div_ceil(Z).max(1);
        let stride = self.state.stride as usize;
        self.reserve(part::OPEN, (depth + 1) * OPEN as usize);
        if self.z {
            let rooms = self.len_of(part::ROOMS);
            self.reserve(part::ROOMS, rooms + count * stride);
            self.reserve(part::PIECES, 4 * count * w::PIECE as usize);
            self.reserve(part::CKPT, count * (Z / K) * self.state.cw as usize);
        } else {
            self.reserve(part::OUT, w::HEAD16 as usize + count * stride);
        }
        self.reserve(part::TABLE, count * TABLE as usize);
        let sides = self.len_of(part::SIDES);
        self.reserve(part::SIDES, sides + count * SIDE_AREA as usize);
        if self.keep_blocks {
            let words = 8 * (self.presence_words.0 + self.presence_words.1);
            self.reserve(part::PRESENCE, (count + 1) * words);
        }
        self.reserve_final(count);
    }

    /// Room for a tape of up to `nodes` nodes written by cursors from the middle (decision 0726), `depth` open at once,
    /// with at most `entries` side-list entries (the scratch's room: `writer16::kept_bytes`) and `faults` faults:
    /// `reserve_run`'s, but each block's side area and laid lists sized by the entries (`writer16::State::mid_areas`),
    /// not `Z` a list, and the faults' list by the faults, not one a node. A run past either room fails, and the next
    /// is given more.
    pub fn reserve_middle(&mut self, nodes: usize, depth: usize, entries: usize, faults: usize) {
        let count = nodes.div_ceil(Z).max(1);
        let stride = self.state.stride as usize;
        self.reserve_exact(part::OPEN, (depth + 1) * OPEN as usize);
        if self.z {
            let rooms = self.len_of(part::ROOMS);
            self.reserve_exact(part::ROOMS, rooms + count * stride);
            self.reserve_exact(part::PIECES, 4 * count * w::PIECE as usize);
            self.reserve_exact(part::CKPT, count * (Z / K) * self.state.cw as usize);
        } else {
            self.reserve_exact(part::OUT, w::HEAD16 as usize + count * stride);
        }
        self.reserve_exact(part::TABLE, count * TABLE as usize);
        let sides = self.len_of(part::SIDES);
        // A block's area: its head, and 10 bytes (a value, an offset) an entry of each of its four lists' room, the
        // most of its lists' counts (so at most its entries).
        self.reserve_exact(part::SIDES, sides + count * (SIDE_HEAD + SIDE_UNIT) as usize + 4 * 10 * entries);
        if self.keep_blocks {
            let words = 8 * (self.presence_words.0 + self.presence_words.1);
            self.reserve_exact(part::PRESENCE, (count + 1) * words);
        }
        self.reserve_final_most(count, laid_most(count, entries), faults, true);
    }

    /// Each node final as it is written: no commit is needed, and no node is changed after (`w::FINAL_AS_WRITTEN`).
    /// The blocks settle as they would with a commit after each node, so the tape is the same.
    pub fn final_as_written(&mut self) {
        self.state.flags |= w::FINAL_AS_WRITTEN;
    }

    /// Every block of a tape of `n` nodes made (`reserve_middle` first), for cursors from the middle
    /// (`writer16::Cursor::resume`, decision 0726), each writing a chunk of its nodes; then `mid_areas`, `place_kept`, `end_middle`
    /// and `finish`.
    pub fn make_blocks(&mut self, n: usize) -> Result<(), String> {
        if self.g17.is_some() {
            return Err("format 17 is not written from the middle".into());
        }
        let desc = self.desc();
        // SAFETY: the parts' room is `reserve_run`'s; the state is the writer's own.
        match unsafe { ops::w_make_blocks(desc, n as u32) } {
            0 => Ok(()),
            c => Err(format!("the blocks from the middle: failure {c}")),
        }
    }

    /// Part 2c's first half (decision 0726): each block's side area made for its entries, from the cursors from the
    /// middle's scratch `kept` (`writer16::kept_init`'s); a scratch past its room is a failure, the next run's room
    /// its count (`writer16::kept_count`).
    ///
    /// # Safety
    /// The cursors from the middle kept their entries in `kept` (`Cursor::resume`), every chunk written.
    pub unsafe fn mid_areas(&mut self, kept: *const u8) -> Result<(), String> {
        let desc = self.desc();
        // SAFETY: the caller's.
        match unsafe { ops::w_mid_areas(desc, kept) } {
            0 => Ok(()),
            c => Err(format!("the side areas from the middle: failure {c}")),
        }
    }

    /// Part 2c's second half: the kept entries `from..to` each at its rank among its list's rows.
    ///
    /// # Safety
    /// As `mid_areas`', after it; no other call places these entries.
    pub unsafe fn place_kept(&mut self, kept: *const u8, from: usize, to: usize) {
        let desc = self.desc();
        // SAFETY: the caller's.
        unsafe { ops::w_mid_place(desc, kept, from as u32, to as u32) };
    }

    /// The tape's `n` nodes written by cursors from the middle, the last one starting at `prev_start`: the state's.
    pub fn end_middle(&mut self, n: usize, prev_start: u64) {
        let desc = self.desc();
        // SAFETY: the state is the writer's own.
        unsafe { ops::w_end_middle(desc, n as u32, prev_start) };
    }

    /// Each part's bytes (its room), by its number (`writer::part`): a test's measure of the region.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn part_lens(&self) -> Vec<usize> {
        self.parts.iter().map(|p| p.len()).collect()
    }

    /// The writer's region as one buffer, for a test that runs cursors from the middle on the device (decision 0726): the
    /// state, then each part at a 64-byte boundary as its buffer is, each part's place its offset from the state.
    /// `from_device_region` takes it back.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn device_region(&self) -> Vec<u8> {
        let mut state = *self.state;
        let mut end = size_of::<State>().next_multiple_of(64);
        let mut ats = [0usize; part::COUNT];
        for (k, at) in ats.iter_mut().enumerate() {
            *at = end;
            end = (end + self.parts[k].len()).next_multiple_of(64);
        }
        let mut bytes = vec![0u8; end];
        for (k, &at) in ats.iter().enumerate() {
            // A test's region handed to the device (the product's parts are the device's memory).
            bytes[at..at + self.parts[k].len()].copy_from_slice(&self.parts[k]);
            self.part_mut(&mut state, k).at = at as i64;
        }
        // SAFETY: the state is plain integers (`repr(C)`), and the region starts with its room.
        unsafe { std::ptr::write_unaligned(bytes.as_mut_ptr().cast::<State>(), state) };
        bytes
    }

    /// `device_region`'s bytes (its length).
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn device_region_len(&self) -> usize {
        let mut end = size_of::<State>().next_multiple_of(64);
        for k in 0..part::COUNT {
            end = (end + self.parts[k].len()).next_multiple_of(64);
        }
        end
    }

    /// `device_region` laid in `dst` (the device's buffer, kept from file to file), its layout the same, with only what
    /// the device reads before it writes: the state and each part's bytes in use (`len`). Each part's room past them
    /// is left as `dst` holds it, since the writer's ops write a byte before they read it (`FRESH`'s rule). Its length.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn device_region_into(&self, dst: &mut [u8]) -> usize {
        let mut state = *self.state;
        let mut at = size_of::<State>().next_multiple_of(64);
        for k in 0..part::COUNT {
            let used = self.len_of(k as u32).min(self.parts[k].len());
            assert!(at + self.parts[k].len() <= dst.len(), "the device's region is too small");
            // A test's region handed to the device (the product's parts are the device's memory).
            dst[at..at + used].copy_from_slice(&self.parts[k][..used]);
            self.part_mut(&mut state, k).at = at as i64;
            at = (at + self.parts[k].len()).next_multiple_of(64);
        }
        // SAFETY: the state is plain integers (`repr(C)`), and `dst` starts with its room.
        unsafe { std::ptr::write_unaligned(dst.as_mut_ptr().cast::<State>(), state) };
        at
    }

    /// The region back from the device (`device_region`'s, as the device left it): each part's bytes and the state's
    /// fields, each part's place its buffer's again.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn from_device_region(&mut self, bytes: &[u8]) {
        // SAFETY: as `device_region`'s.
        let state: State = unsafe { std::ptr::read_unaligned(bytes.as_ptr().cast::<State>()) };
        for k in 0..part::COUNT {
            let at = self.part_mut(&mut state.clone(), k).at as usize;
            let len = self.parts[k].len();
            // A test's region read back from the device.
            self.parts[k].copy_from_slice(&bytes[at..at + len]);
        }
        *self.state = state;
        self.bind();
    }

    /// Room in the tape for its tail and its presence, laid by the device (decision 0726: a run of up to `nodes` nodes
    /// and `entries` side-list entries and `faults` faults finished where it was written, `reserve_middle` first): the
    /// blocks, every block's side lists laid at most, their part starts, the newline index, the presence (each block's
    /// where blocks are kept) and the faults.
    pub fn reserve_device_finish(&mut self, nodes: usize, entries: usize, faults: usize) {
        let count = nodes.div_ceil(Z).max(1);
        let (kw, fw) = self.presence_words;
        let need = w::HEAD16 as usize
            + count * self.state.stride as usize
            + laid_most(count, entries)
            + 16 * (count + 1)
            + self.len_of(part::LINES)
            + 128
            + super::presence::HEAD
            + 8 * (kw + fw) * (count + 1)
            + 4 * faults;
        self.reserve_exact(part::OUT, need);
    }

    /// The tape the device finished in the writer's region (`from_device_region` first): its OUT part to the end of
    /// its presence, as `finish` lays it, no op run on the host.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn finished_on_device(&mut self) -> Result<Finished, String> {
        if self.state.bad != 0 {
            return Err(format!("the device's writer failed: {:#x} at node {}", self.state.bad, self.state.bad_node as i32));
        }
        let count = (self.state.n as usize).div_ceil(Z);
        let (kw, fw) = self.presence_words;
        let blocks = if self.keep_blocks { count } else { 0 };
        let end = self.len_of(part::OUT);
        let home = super::presence::at(end) + super::presence::HEAD + 8 * (kw + fw) * (1 + blocks) + self.len_of(part::ERRORS);
        let mut out = std::mem::take(&mut self.parts[part::OUT as usize]);
        self.given = (out.as_ptr() as usize, out.len());
        out.truncate(home);
        let tape = if self.z { Written::F16Z(Tape16Z::from_bytes(out)?) } else { Written::F16(Tape16::from_bytes(out)?) };
        // The device wrote the nodes: no record of them here, and no digest of the source taken.
        Ok(Finished { tape, nodes: None, digest: None })
    }

    /// The state's address: what code that calls the ops itself passes them (`reserve_run` first).
    pub fn state_address(&mut self) -> *mut u8 {
        std::ptr::from_mut::<State>(&mut self.state).cast::<u8>()
    }

    /// The state's address and the record of the nodes, for a walk that writes both itself
    /// (`writer16::Cursor::recording`): its tape's auxiliary index is then laid from the record (`Finished::nodes`).
    pub fn cursor_parts(&mut self) -> (*mut u8, *mut crate::aux_index::Nodes) {
        (std::ptr::from_mut::<State>(&mut self.state).cast::<u8>(), &raw mut self.nodes)
    }

    /// Whether the writer writes format 17 (its nodes given a window at a time, `window17`).
    pub fn is_17(&self) -> bool {
        self.g17.is_some()
    }

    /// The nodes so far.
    pub fn len(&self) -> usize {
        self.state.n as usize
    }
    pub fn is_empty(&self) -> bool {
        self.state.n == 0
    }

    fn desc(&mut self) -> *const u8 {
        std::ptr::from_mut::<State>(&mut self.state).cast::<u8>()
    }

    /// The next node opened, of `number`, at `start` (`w_open`): its index.
    pub fn open(&mut self, number: u32, start: u64) -> usize {
        if self.g17.is_some() {
            let i = self.room17();
            let desc = self.desc();
            // SAFETY: the state's parts lie in their buffers, each with the room the op can need, reserved above.
            unsafe { ops::w_open(desc, number, start) };
            self.nodes.push(number, u32::MAX, start as u32, 0);
            self.opened.push(i as u32);
            return i;
        }
        let i = self.room_to_open();
        let desc = self.desc();
        // SAFETY: the state's parts lie in their buffers, each with the room the op can need, reserved above.
        call!(self, w_open(desc, number, start));
        self.nodes.push(number, u32::MAX, start as u32, 0);
        self.opened.push(i as u32);
        i
    }

    /// Format 17's run of nodes (AD-011; `crate::Writer::pass`), each written once (`writer16::State::run17`): node
    /// `j` numbered `numbers[j] - 1` (a window's numbers plus one), at `starts[j]`, its subtree `sizes[j]` nodes, all
    /// in the run, closed at `ends[j]`; open after the run where `sizes[j]` is 0. The room every part can need for them
    /// reserved at once, and the record of the nodes (`aux_index::Nodes`) laid a column at a time, eight nodes at once:
    /// each number and start, and where a node's subtree is in the run, its subtree's end and its end (an open node's
    /// at its `close`).
    pub fn run17(&mut self, numbers: &[u32], starts: &[u32], sizes: &[u32], ends: &[u32]) {
        use rerail_simd::prelude::*;
        let h = self.g17.expect("a format 17 writer");
        let nodes = numbers.len();
        debug_assert!(starts.len() == nodes && sizes.len() == nodes && ends.len() == nodes);
        let (i, open) = (self.state.n as usize, self.state.open_len as usize);
        self.reserve(part::OPEN, (open + nodes + 1) * OPEN as usize);
        let (kept, errors) = (self.len_of(part::KEPT17), self.len_of(part::ERRORS));
        self.reserve(part::KEPT17, kept + nodes * ops::KEPT_NODE as usize);
        self.reserve(part::ERRORS, errors + 4 * nodes);
        let words = 8 * (self.presence_words.0 + self.presence_words.1);
        for (k, need) in ops::rooms17((i + nodes).next_multiple_of(64) + 64, h.lines, h.places, words, self.keep_blocks) {
            self.reserve(k as u32, need);
        }
        let r = &mut self.nodes;
        debug_assert_eq!(r.len(), i, "the record holds every node before");
        r.code.reserve(nodes);
        r.end.reserve(nodes);
        r.stop.reserve(nodes);
        let (one, zero, none) = (u32x8::splat(1), u32x8::splat(0), u32x8::splat(u32::MAX));
        let mut k = 0;
        while k + 8 <= nodes {
            let size = u32x8::from_slice(&sizes[k..k + 8]);
            let at = u32x8::from_array(std::array::from_fn(|q| (i + k + q) as u32));
            let open = size.simd_eq(zero);
            r.code.extend_from_slice((u32x8::from_slice(&numbers[k..k + 8]) - one).as_array());
            r.end.extend_from_slice(open.select(none, at + size).as_array());
            r.stop.extend_from_slice(open.select(zero, u32x8::from_slice(&ends[k..k + 8])).as_array());
            k += 8;
        }
        for q in k..nodes {
            r.code.push(numbers[q] - 1);
            let open = sizes[q] == 0;
            r.end.push(if open { u32::MAX } else { (i + q) as u32 + sizes[q] });
            r.stop.push(if open { 0 } else { ends[q] });
        }
        r.start.extend_from_slice(starts);
        // The run's open nodes, closed by `close` after it.
        self.opened.extend(sizes.iter().enumerate().filter(|&(_, &s)| s == 0).map(|(q, _)| (i + q) as u32));
        // The ops take each number as it is: the window's less one, the record's column.
        let run = ops::Run17 { numbers: self.nodes.code[i..].as_ptr(), starts: starts.as_ptr(), sizes: sizes.as_ptr(), ends: ends.as_ptr(), n: nodes as u32 };
        let desc = self.desc();
        // SAFETY: the state's parts lie in their buffers, each with the room the run's ops can need, reserved above;
        // the run's columns hold its nodes.
        unsafe { ops::w_run17(desc, &run) };
    }

    /// Format 17's room for the next node's `w_open` (or `w_leaf`): the open nodes' one more, a node's most kept
    /// escapes and a fault, and at every 64th node the next 64 nodes' in the node-indexed parts. The node's index.
    fn room17(&mut self) -> usize {
        let (i, open) = (self.state.n as usize, self.state.open_len as usize);
        self.reserve(part::OPEN, (open + 1) * OPEN as usize);
        let (kept, errors) = (self.len_of(part::KEPT17), self.len_of(part::ERRORS));
        self.reserve(part::KEPT17, kept + ops::KEPT_NODE as usize);
        self.reserve(part::ERRORS, errors + 4);
        if i.is_multiple_of(64)
            && let Some(h) = self.g17
        {
            let words = 8 * (self.presence_words.0 + self.presence_words.1);
            for (k, need) in ops::rooms17(i + 64, h.lines, h.places, words, self.keep_blocks) {
                self.reserve(k as u32, need);
            }
        }
        i
    }

    /// The room the next node's `w_open` (or `w_leaf`) can need: the open nodes' one more, and at a block's first
    /// node the block's. The node's index.
    fn room_to_open(&mut self) -> usize {
        let (i, open) = (self.state.n as usize, self.state.open_len as usize);
        self.reserve(part::OPEN, (open + 1) * OPEN as usize);
        if i.is_multiple_of(Z) {
            let b = i / Z;
            let stride = self.state.stride as usize;
            if self.z {
                let rooms = self.len_of(part::ROOMS);
                self.reserve(part::ROOMS, rooms + stride);
                self.reserve(part::PIECES, 4 * (b + 1) * w::PIECE as usize);
                self.reserve(part::CKPT, (b + 1) * (Z / K) * self.state.cw as usize);
            } else {
                self.reserve(part::OUT, w::HEAD16 as usize + (b + 1) * stride);
            }
            self.reserve(part::TABLE, (b + 1) * TABLE as usize);
            let sides = self.len_of(part::SIDES);
            self.reserve(part::SIDES, sides + SIDE_AREA as usize);
            if self.keep_blocks {
                let words = 8 * (self.presence_words.0 + self.presence_words.1);
                self.reserve(part::PRESENCE, (b + 2) * words);
            }
            self.reserve_final(1);
        }
        i
    }

    /// The innermost open node closed at `end` (`w_close`).
    pub fn close(&mut self, end: u64) {
        if self.g17.is_some() {
            let kept = self.len_of(part::KEPT17);
            self.reserve(part::KEPT17, kept + ops::KEPT_CLOSE as usize);
            let desc = self.desc();
            // SAFETY: as `open`'s.
            unsafe { ops::w_close(desc, end) };
            if let Some(i) = self.opened.pop() {
                self.nodes.end[i as usize] = self.state.n;
                self.nodes.stop[i as usize] = end as u32;
            }
            return;
        }
        // A close makes the closing node's block final only once a later block has begun.
        let open = self.state.open_len as usize;
        if open > 0 {
            let at = (open - 1) * OPEN as usize;
            let node = u32::from_le_bytes(self.parts[part::OPEN as usize][at..at + 4].try_into().expect("4 bytes")) as usize;
            if node / Z < self.state.n as usize / Z {
                self.reserve_final(1);
            }
        }
        let desc = self.desc();
        // SAFETY: as `open`'s.
        call!(self, w_close(desc, end));
        if let Some(i) = self.opened.pop() {
            let n = self.nodes.len() as u32;
            self.nodes.end[i as usize] = n;
            self.nodes.stop[i as usize] = end as u32;
        }
    }

    /// A closed node with no children.
    pub fn leaf(&mut self, number: u32, start: u64, end: u64) -> usize {
        if self.g17.is_some() {
            let i = self.room17();
            let desc = self.desc();
            // SAFETY: as `open`'s.
            unsafe { ops::w_leaf(desc, number, start, end) };
            self.nodes.push(number, i as u32 + 1, start as u32, end as u32);
            return i;
        }
        // A leaf's close makes no block final (`w_leaf`): the room is its open's.
        let i = self.room_to_open();
        let desc = self.desc();
        // SAFETY: as `open`'s.
        call!(self, w_leaf(desc, number, start, end));
        self.nodes.push(number, i as u32 + 1, start as u32, end as u32);
        i
    }

    /// The nodes so far final but for the open ones (`w_commit`): no edit reaches before them (decision 0434 §2).
    pub fn commit(&mut self) {
        if self.g17.is_some() {
            return;
        }
        let blocks = (self.state.n as usize / Z).saturating_sub(self.state.frontier as usize / Z);
        self.reserve_final(blocks);
        let desc = self.desc();
        // SAFETY: as `open`'s.
        call!(self, w_commit(desc));
    }

    /// Node `i`'s number made `number` (`w_retag`): an edit of a node not yet final.
    pub fn retag(&mut self, i: usize, number: u32) {
        if self.g17.is_some() {
            // A code's escape kept (its finish's room for the families made again is `finish_17`'s).
            let kept = self.len_of(part::KEPT17);
            self.reserve(part::KEPT17, kept + ops::KEPT as usize);
            let desc = self.desc();
            // SAFETY: as `open`'s.
            unsafe { ops::w_retag(desc, i as u32, number) };
        } else {
            let desc = self.desc();
            // SAFETY: as `open`'s; a code's entry takes no room past its list's.
            call!(self, w_retag(desc, i as u32, number));
        }
        if let Some(c) = self.nodes.code.get_mut(i) {
            *c = number;
        }
    }

    /// Node `i`'s start made `start` (`w_set_start`): an edit of a node not yet final.
    pub fn set_start(&mut self, i: usize, start: u64) {
        if self.g17.is_some() {
            // Its gap, the next node's, and both nodes' lines escaped at most.
            let kept = self.len_of(part::KEPT17);
            self.reserve(part::KEPT17, kept + 4 * ops::KEPT as usize);
            let desc = self.desc();
            // SAFETY: as `open`'s.
            unsafe { ops::w_set_start(desc, i as u32, start) };
        } else {
            let desc = self.desc();
            // SAFETY: as `open`'s.
            call!(self, w_set_start(desc, i as u32, start));
        }
        if let Some(s) = self.nodes.start.get_mut(i) {
            *s = start as u32;
        }
    }

    /// The failure the ops kept, as a code and its node.
    pub fn failure(&self) -> Option<(u32, u32)> {
        (self.state.bad != 0).then_some((self.state.bad, self.state.bad_node))
    }

    /// The tape and its presence (`w_finish_blocks`, then `w_finish_tail`); `Err` where an op failed, with the
    /// first failure's code (`fail`) and node.
    pub fn finish(&mut self) -> Result<Finished, String> {
        self.finish_laid(None)
    }

    /// `finish`, with the tape's auxiliary index laid in its home after its presence where `lay` is given (decision
    /// 0656 step 3), built from the writer's record of its nodes, never read back off the tape (decision 0703). In a
    /// region (decision 0353 row 17), it is laid after its presence before the region gives the room out, so the tape, its presence and its index are
    /// one room, never written after it is given; in the tape's own bytes, by `Written::lay_aux`.
    pub fn finish_laid(&mut self, lay: Option<super::LayAux<'_>>) -> Result<Finished, String> {
        if self.g17.is_some() {
            return self.finish_17(lay);
        }
        self.finish_ops()?;
        // The nodes as the ops had them, where every node was given through them (what the index is laid from), and
        // the source's digest the writer took.
        let whole = self.nodes.len() == self.state.n as usize && self.opened.is_empty();
        let nodes = whole.then(|| std::mem::take(&mut self.nodes));
        let digest = self.digest.take();
        let count = (self.state.n as usize).div_ceil(Z);
        let end = self.len_of(part::OUT);
        let faults = self.len_of(part::ERRORS);
        let blocks = self.keep_blocks.then_some(count);
        let mut aux = None;
        if self.region.is_some() {
            // The tape where it lies in its region, its presence and faults laid after it there (the room `finish_ops`
            // reserved).
            let (low, high) = self.parts.split_at_mut(part::ERRORS as usize);
            let free = self.region.as_mut().expect("a region").free();
            let len = lay_presence(free, end, &low[part::PRESENCE as usize], self.presence_words, blocks, &mut high[0][..faults]);
            let at_tape = free.as_ptr();
            let mut home = len;
            if let Some(lay) = lay {
                // The index built from the writer's record of its nodes (decision 0703), the tape lent where it lies
                // for its header: nothing writes the region until the reader is gone.
                let record = nodes.as_ref().ok_or("a tape in a room without the record of its nodes, for its index")?;
                let lent: std::sync::Arc<dyn crate::home::Room> = std::sync::Arc::new(Lent(at_tape, len));
                let built = {
                    let tape = self.written(crate::home::Home::Placed(lent.clone()))?;
                    Some(lay(tape.tag(), record, digest.as_ref())?)
                };
                if std::sync::Arc::strong_count(&lent) != 1 {
                    return Err("a tape lent to its index's maker was kept".into());
                }
                drop(lent);
                if let Some(bytes) = built {
                    crate::aux_index::AuxIndex::read(&bytes)?;
                    let at = super::presence::aux_at(super::presence::at(end), len);
                    // The region grown with its bytes, the presence among them, where the index needs the room.
                    self.reserve(part::OUT, at + bytes.len());
                    match self.region.as_mut() {
                        Some(region) => {
                            let free = region.free();
                            free[len..at].fill(0);
                            free[at..at + bytes.len()].copy_from_slice(&bytes);
                            home = at + bytes.len();
                        }
                        // A region refused as it grew: the tape in a vector of the writer's own, laid there.
                        None => aux = Some(bytes),
                    }
                }
            }
            if let Some(region) = self.region.as_mut() {
                let room = region.give(home);
                let tape = self.written(crate::home::Home::Placed(room))?;
                self.given = (0, 0);
                return Ok(Finished { tape, nodes, digest });
            }
        }
        let mut out = std::mem::take(&mut self.parts[part::OUT as usize]);
        self.given = (out.as_ptr() as usize, out.len());
        out.truncate(end);
        let (low, high) = self.parts.split_at_mut(part::ERRORS as usize);
        let mut f = finished(out, &low[part::PRESENCE as usize], &mut high[0][..faults], self.presence_words, blocks, self.z)?;
        let aux = match (aux, lay) {
            (Some(bytes), _) => Some(bytes),
            (None, Some(lay)) => Some(lay(f.tape.tag(), nodes.as_ref().ok_or("a tape without the record of its nodes, for its index")?, digest.as_ref())?),
            (None, None) => None,
        };
        if let Some(bytes) = aux {
            f.tape.lay_aux(&bytes)?;
        }
        f.nodes = nodes;
        f.digest = digest;
        Ok(f)
    }

    /// Format 17's `finish` (AD-011): the ops lay its tail after its groups where they lie (`writer16::g17`), its
    /// presence and faults go after it, and its auxiliary index after them where `lay` builds one (from the record of
    /// its nodes, decision 0703): its home is the tape part, at a cache line, given out as written.
    fn finish_17(&mut self, lay: Option<super::LayAux<'_>>) -> Result<Finished, String> {
        let n = self.state.n as usize;
        let whole = self.nodes.len() == n && self.opened.is_empty();
        let nodes = whole.then(|| std::mem::take(&mut self.nodes));
        let digest = self.digest.take();
        let fail = |s: &State| format!("the writer's ops failed: {:#x} at node {}", s.bad, s.bad_node as i32);
        if self.state.bad != 0 {
            return Err(fail(&self.state));
        }
        // The tail's room (`tail17`), every node's family made again by a retag's escapes included, then the
        // presence's and the faults'.
        let (kw, fw) = self.presence_words;
        let count = 1 + if self.keep_blocks { n.div_ceil(Z) } else { 0 };
        let faults = self.len_of(part::ERRORS);
        let desc = self.desc();
        // SAFETY: the writer's state.
        let (tail, again) = unsafe { (ops::w_tail17(desc) as usize, ops::w_again17(desc)) };
        // Where a retag made a node's namedness another, every node's step and place made again: two escapes each.
        let again = if again { 2 * n * ops::KEPT as usize } else { 0 };
        let kept = self.len_of(part::KEPT17);
        self.reserve(part::KEPT17, kept + again);
        let tail = tail + again;
        self.reserve(part::OUT, tail + 8 + super::presence::HEAD + 8 * (kw + fw) * count + 4 * n + 8);
        let desc = self.desc();
        // SAFETY: the room each part can need, reserved.
        if unsafe { ops::w_finish_tail(desc) } != 0 {
            return Err(fail(&self.state));
        }
        let end = self.len_of(part::OUT);
        let faults = faults.max(self.len_of(part::ERRORS));
        let (low, high) = self.parts.split_at_mut(part::ERRORS as usize);
        let (out, presence) = low.split_at_mut(part::PRESENCE as usize);
        // The tape where it lies: its region's, or its part's.
        let tape: &mut [u8] = match self.region.as_mut() {
            Some(r) => r.free(),
            None => &mut out[part::OUT as usize][..],
        };
        let mut home = lay_presence(tape, end, &presence[0][..], self.presence_words, self.keep_blocks.then_some(n.div_ceil(Z)), &mut high[0][..faults]);
        if let Some(lay) = lay {
            let record = nodes.as_ref().ok_or("a format 17 tape without the record of its nodes, for its index")?;
            let bytes = lay(self.state.tag as u8, record, digest.as_ref())?;
            crate::aux_index::AuxIndex::read(&bytes)?;
            let at = super::presence::aux_at(super::presence::at(end), home);
            self.reserve(part::OUT, at + bytes.len());
            let out: &mut [u8] = match self.region.as_mut() {
                Some(r) => r.free(),
                None => &mut self.parts[part::OUT as usize][..],
            };
            out[home..at].fill(0);
            // The index built from the record, written once into the tape's home, as `lay_aux` does
            out[at..at + bytes.len()].copy_from_slice(&bytes);
            home = at + bytes.len();
        }
        // The E list after them (TS-001), its start in the header (`g17::e_list`): node paths' steps read from it.
        {
            let tag = self.state.tag as u8;
            if let Some(lang) = super::lang(tag) {
                let at = home.next_multiple_of(8);
                let written: &[u8] = match self.region.as_mut() {
                    Some(r) => r.free(),
                    None => &self.parts[part::OUT as usize][..],
                };
                if let Some(bytes) = super::g17::e_list(&written[..home], lang, at)? {
                    self.reserve(part::OUT, at + bytes.len());
                    let out: &mut [u8] = match self.region.as_mut() {
                        Some(r) => r.free(),
                        None => &mut self.parts[part::OUT as usize][..],
                    };
                    out[home..at].fill(0);
                    out[at..at + bytes.len()].copy_from_slice(&bytes);
                    out[super::g17::E_AT..super::g17::E_AT + 4].copy_from_slice(&(at as u32).to_le_bytes());
                    home = at + bytes.len();
                }
            }
        }
        // In a region: given out there, where its readers read it (decision 0353 step 4a, row 17).
        if let Some(region) = self.region.as_mut() {
            let room = region.give(home);
            self.given = (0, 0);
            let tape = Written::F17(super::g17::Tape17::from_home(crate::home::Home::Placed(room))?);
            return Ok(Finished { tape, nodes, digest });
        }
        let mut out = std::mem::take(&mut self.parts[part::OUT as usize]);
        self.given = (out.as_ptr() as usize, out.len());
        out.truncate(home);
        let tape = Written::F17(super::g17::Tape17::from_home(out)?);
        Ok(Finished { tape, nodes, digest })
    }

    /// The tape in `home`, in the writer's format (16 or 16z).
    fn written(&self, home: crate::home::Home) -> Result<Written, String> {
        Ok(if self.z { Written::F16Z(Tape16Z::from_bytes(home)?) } else { Written::F16(Tape16::from_bytes(home)?) })
    }

    /// `finish` by phases, for a tape written from the middle (format 16): F1 each block's counts (its faults, its
    /// side lists' bytes, its kinds and fields seen), their prefix sums placing what F2 writes, each block made final
    /// at its places; then the tail, each list's parts placed by a prefix sum of their bytes a block (Z1), each block's
    /// copied there (Z2). Each phase's blocks on their own, in `order`'s order. The tape is `finish`'s byte for byte.
    pub fn finish_by_phases(&mut self, order: crate::phases::Order<'_>) -> Result<Finished, String> {
        self.finish_by_phases_with(order, None)
    }

    /// `finish_by_phases`, 16z's LZ4 blocks by `encode` where given (a device's encoder: `lz4_greedy`), else the
    /// writer's own.
    #[allow(clippy::type_complexity)]
    pub fn finish_by_phases_with(&mut self, order: crate::phases::Order<'_>, encode: Option<&dyn Fn(&[u8]) -> Vec<u8>>) -> Result<Finished, String> {
        if self.g17.is_some() {
            return Err("format 17 is not finished by phases".into());
        }
        use crate::phases::{each, prefix};
        let why = |r: u32| format!("the writer's ops failed: {r:#x}");
        let count = (self.state.n as usize).div_ceil(Z);
        self.reserve_final(count);
        let (kw, fw) = self.presence_words;
        let words = kw + fw;
        let desc = self.desc();
        // SAFETY: the state is the writer's own, its parts reserved (`reserve_final`).
        let st = unsafe { crate::writer16::state_of(desc) };
        unsafe { st.phases_begin() }.map_err(why)?;
        let (n, blocks) = st.phases_shape();
        let rows = |b: usize| (n - b as u32 * Z as u32).min(Z as u32);
        // F1: each block's faults, side lists' bytes and presence; a block already final (made so as it was written)
        // has its parts written, and its lists' bytes count only in the tail.
        type F1 = (u64, u64, Vec<u64>, u64);
        let f1: Vec<(u32, [u32; 4], Vec<u64>, bool)> = each(blocks as usize, order, |b| {
            // SAFETY: block `b` is made.
            if let Some(lens) = unsafe { st.final_lens(b as u32) } {
                return (0, lens, vec![0; words], true);
            }
            let mut ws = vec![0u64; words];
            // SAFETY: block `b` is made, not yet final.
            let (faults, lens) = unsafe { st.block_counts(b as u32, rows(b), &mut ws) };
            (faults, lens, ws, false)
        });
        let sums: Vec<F1> = f1.iter().map(|(f, l, w, done)| if *done { (0, 0, w.clone(), 0) } else { (u64::from(*f), l.iter().map(|&x| u64::from(x)).sum(), w.clone(), 1) }).collect();
        let (at, total) = prefix(&sums, (0, 0, vec![0; words], 0), order, |a, b| (a.0 + b.0, a.1 + b.1, a.2.iter().zip(&b.2).map(|(x, y)| x | y).collect(), a.3 + b.3));
        // The parts F2 writes, at their totals.
        let (e0, l0, f0) = st.phases_parts(total.0, total.1, total.3 as u32).map_err(why)?;
        // F2: each block not yet final made final at its places.
        each(blocks as usize, order, |b| {
            if !f1[b].3 {
                // SAFETY: block `b` is made, not yet final; its places are F1's sums.
                unsafe { st.block_final_at(b as u32, rows(b), crate::writer16::FinalAt { errors: e0 + 4 * at[b].0, laid: l0 + at[b].1, free: f0 + 4 * at[b].3 }, f1[b].1, &f1[b].2) };
            }
        });
        // SAFETY: as above.
        unsafe { st.phases_presence(&total.2) };
        if self.z {
            return self.zfinish_by_phases(order, f1.iter().map(|x| (x.1, x.3)).collect(), encode);
        }
        // The tail's room, as `finish_ops` reserves it; then its start.
        let (laid, lines) = (self.len_of(part::LAID), self.len_of(part::LINES));
        let s = &self.state;
        let blocks_end = if count == 0 {
            w::HEAD16 as usize
        } else {
            let r = s.n as usize - (count - 1) * Z;
            w::HEAD16 as usize + (count - 1) * s.stride as usize + r * (s.at[4] as usize / Z) + r.div_ceil(K) * s.cw as usize
        };
        let need = blocks_end + laid + 16 * (count + 1) + lines + 8 * 6 + 8;
        let need = need + 8 + super::presence::HEAD + 8 * (kw + fw) * (1 + if self.keep_blocks { count } else { 0 });
        self.reserve(part::OUT, need);
        let desc = self.desc();
        // SAFETY: as above.
        let st = unsafe { crate::writer16::state_of(desc) };
        let blocks_end = unsafe { st.tail_begin() }.map_err(why)?;
        // Z1: each list's bytes a block, their prefix sum: each list's part's start, each block's place in it.
        let lens: Vec<[u32; 4]> = f1.iter().map(|x| x.1).collect();
        let (before, tot) = prefix(&lens, [0; 4], order, |a, b| std::array::from_fn(|q| a[q].wrapping_add(b[q])));
        let mut tail = [0u64; 10];
        let mut pos = blocks_end + 8;
        let mut ends = [0u64; 4];
        for q in 0..4 {
            tail[q] = pos;
            pos += u64::from(tot[q]);
            ends[q] = pos;
            pos += 8;
        }
        // The padding to the starts' alignment: a zero word at `pad` (the starts after it overwrite its last bytes).
        let pad = pos;
        pos = (pos + 3) & !3;
        for q in 0..4 {
            tail[4 + q] = pos;
            pos += 4 * (u64::from(blocks) + 1);
        }
        let lines_at = pos;
        // SAFETY: as above.
        unsafe { st.tail_zeros(tail[0], ends, pad) };
        // Z2: each block's lists copied to their places, and their starts.
        each(blocks as usize, order, |b| {
            for q in 0..4 {
                // SAFETY: the tail's room (`tail_begin`); the places are Z1's.
                unsafe { st.tail_block(b as u32, q, tail[q] + u64::from(before[b][q]), tail[4 + q] + 4 * b as u64, before[b][q]) };
            }
        });
        let lasts = std::array::from_fn(|q| (tail[4 + q] + 4 * u64::from(blocks), tot[q]));
        // SAFETY: as above.
        unsafe { st.tail_end(&mut tail, lasts, lines_at) };
        self.finished_tape()
    }

    /// 16z's payload and tail by phases, F2 done (`blocks`: each block's side lists' bytes, and whether it was final
    /// before the end, as it was written: then its pieces are stored already, and the phases refuse). ZP1 each piece's
    /// bytes, hash and LZ4 block, each on its own; ZP2 the repeats by a table of keys (the device's: `State::zkey`),
    /// the first piece of a key by a min, a piece repeating it where their bytes are the same; ZP3 each piece's stored
    /// bytes, their prefix sum its place; ZP4 each piece stored there, each block's checkpoints at theirs; then the
    /// tail, each list's part starts by block from a prefix sum (Z1). No sort.
    #[allow(clippy::type_complexity)]
    fn zfinish_by_phases(&mut self, order: crate::phases::Order<'_>, blocks: Vec<([u32; 4], bool)>, encode: Option<&dyn Fn(&[u8]) -> Vec<u8>>) -> Result<Finished, String> {
        use crate::phases::{each, prefix};
        use crate::writer16 as z;
        let why = |r: u32| format!("the writer's ops failed: {r:#x}");
        if blocks.iter().any(|b| b.1) {
            return Err("16z by phases: a block made final as it was written stored its pieces in order".into());
        }
        let nb = blocks.len();
        let np = 4 * nb;
        let desc = self.desc();
        // SAFETY: the state is the writer's own; its blocks laid (F2).
        let st = unsafe { crate::writer16::state_of(desc) };
        let n = st.phases_shape().0;
        let rows = |b: usize| (n - b as u32 * Z as u32).min(Z as u32);
        // ZP1: each piece's bytes, its hash, its LZ4 block.
        struct Piece {
            raw: Vec<u8>,
            h: u64,
            z: Option<Vec<u8>>,
        }
        let ps: Vec<Piece> = each(np, order, |j| {
            let mut raw = Vec::new();
            // SAFETY: block `j / 4` is made and laid.
            unsafe { st.zpiece_raw(j as u32, rows(j / 4), &mut raw) };
            let len = raw.len() as u64;
            let h = if len >= z::REPEAT_MIN { z::State::zhash(&raw) } else { 0 };
            let z = (len >= z::LZ4_MIN).then(|| {
                if let Some(e) = encode {
                    return e(&raw);
                }
                let mut d = vec![0u8; raw.len() + raw.len() / 255 + 16];
                // SAFETY: `d`'s room is the compressor's bound.
                let k = unsafe { st.zlz4(&raw, &mut d) };
                d.truncate(k as usize);
                d
            });
            Piece { raw, h, z }
        });
        // ZP2: each keyed piece's key, and the first piece of each key (a min, in any order); a piece repeats the first
        // of its key where their bytes are the same, else it is stored itself.
        let keyed = |j: usize| ps[j].raw.len() as u64 >= z::REPEAT_MIN;
        let keys: Vec<Option<u32>> = each(np, order, |j| keyed(j).then(|| z::State::zkey(&ps[j].raw)));
        let mut first = std::collections::HashMap::new();
        for j in order(np) {
            if let Some(k) = keys[j] {
                first.entry(k).and_modify(|f: &mut usize| *f = (*f).min(j)).or_insert(j);
            }
        }
        let rep: Vec<usize> = each(np, order, |j| match keys[j] {
            Some(k) if first[&k] < j && ps[first[&k]].raw == ps[j].raw => first[&k],
            _ => j,
        });
        // ZP3: each piece's stored bytes and kind; their prefix sum, each one's place in the payload.
        let stored: Vec<(u32, Vec<u8>)> = each(np, order, |j| {
            let p = &ps[j];
            if rep[j] != j {
                (z::REPEAT, (rep[j] as u32).to_le_bytes().to_vec())
            } else if p.z.as_ref().is_some_and(|z| z.len() * 10 <= p.raw.len() * 9) {
                (z::LZ4, p.z.clone().expect("its block"))
            } else {
                (z::RAW, p.raw.clone())
            }
        });
        let (at, total) = prefix(&stored.iter().map(|s| s.1.len() as u64).collect::<Vec<_>>(), 0, order, |a, b| a + b);
        // The tape's room: the payload, then the tail (`zfinish`'s), then the presence (`finished`).
        let pos0 = self.len_of(part::OUT) as u64;
        let end = pos0 + total;
        let (kw, fw) = self.presence_words;
        let (clen, llen) = (nb * (Z / K) * self.state.cw as usize, self.len_of(part::LINES));
        let need = end as usize + 16 * (nb + 1) + clen + llen + 9 * np + 64;
        let need = need + 8 + super::presence::HEAD + 8 * (kw + fw) * (1 + if self.keep_blocks { nb } else { 0 });
        self.reserve(part::OUT, need);
        let desc = self.desc();
        // SAFETY: as above.
        let st = unsafe { crate::writer16::state_of(desc) };
        st.zparts(end, np as u32, nb as u32).map_err(why)?;
        // ZP4: each piece at its place, each block's checkpoints at theirs.
        each(np, order, |j| {
            let (kind, bytes) = &stored[j];
            // SAFETY: the tape's room (`zparts`); the places are ZP3's.
            unsafe { st.zpiece_at(j as u32, pos0 + at[j], bytes, ps[j].raw.len() as u64, *kind, ps[j].h) };
        });
        each(nb, order, |b| {
            // SAFETY: block `b`'s checkpoints, at their place.
            unsafe { st.zckpt(b as u32, rows(b)) };
        });
        // Z1: each list's bytes a block, their prefix sum; then the tail.
        let lens: Vec<[u32; 4]> = blocks.iter().map(|b| b.0).collect();
        let (before, tot) = prefix(&lens, [0; 4], order, |a, b| std::array::from_fn(|q| a[q].wrapping_add(b[q])));
        // SAFETY: as above.
        unsafe { st.zfinish_at(nb as u32, &before, tot) }.map_err(why)?;
        self.finished_tape()
    }

    /// The finished writer's tape (`finished`), its OUT part taken.
    fn finished_tape(&mut self) -> Result<Finished, String> {
        let count = (self.state.n as usize).div_ceil(Z);
        let end = self.len_of(part::OUT);
        let faults = self.len_of(part::ERRORS);
        let mut out = std::mem::take(&mut self.parts[part::OUT as usize]);
        self.given = (out.as_ptr() as usize, out.len());
        out.truncate(end);
        let (low, high) = self.parts.split_at_mut(part::ERRORS as usize);
        finished(out, &low[part::PRESENCE as usize], &mut high[0][..faults], self.presence_words, self.keep_blocks.then_some(count), self.z)
    }

    /// `finish`'s ops, each with the room it can need reserved first.
    fn finish_ops(&mut self) -> Result<(), String> {
        let count = (self.state.n as usize).div_ceil(Z);
        self.reserve_final(count);
        let desc = self.desc();
        // SAFETY: as `open`'s.
        let mut r = call!(self, w_finish_blocks(desc));
        if r == 0 {
            // The tail's room, the blocks' laid parts now known. In 16, `w_finish_tail`'s own: the last block's
            // columns moved down to its rows, then the laid parts, their starts, the newline index (so a tape within
            // the writer's hint stays where it is: R4). In 16z, its checkpoints and piece index too.
            let (laid, lines) = (self.len_of(part::LAID), self.len_of(part::LINES));
            let need = if self.z {
                self.len_of(part::OUT) + laid + 16 * (count + 1) + lines + self.len_of(part::CKPT) + 9 * 4 * count + 64
            } else {
                let s = &self.state;
                let blocks_end = if count == 0 {
                    w::HEAD16 as usize
                } else {
                    let rows = s.n as usize - (count - 1) * Z;
                    w::HEAD16 as usize + (count - 1) * s.stride as usize + rows * (s.at[4] as usize / Z) + rows.div_ceil(K) * s.cw as usize
                };
                blocks_end + laid + 16 * (count + 1) + lines + 8 * 6 + 8
            };
            // And the presence's, laid after the tape (`finished`), so the tape stays where it is (R4).
            let (kw, fw) = self.presence_words;
            let need = need + 8 + super::presence::HEAD + 8 * (kw + fw) * (1 + if self.keep_blocks { count } else { 0 }) + self.len_of(part::ERRORS);
            self.reserve(part::OUT, need);
            let desc = self.desc();
            // SAFETY: as `open`'s.
            r = call!(self, w_finish_tail(desc));
        }
        if r != 0 {
            return Err(format!("the writer's ops failed: {r:#x} at node {}", self.state.bad_node as i32));
        }
        Ok(())
    }
}

/// A region's bytes not yet given out, lent to a reader of the tape they hold while `finish_laid` builds its index from
/// them: read only, and held by nothing past the build.
#[derive(Debug)]
struct Lent(*const u8, usize);

// SAFETY: its bytes are only read, and only while the region that holds them is neither written nor given
// (`finish_laid`, which checks that nothing holds it after).
unsafe impl Send for Lent {}
// SAFETY: as `Send`'s.
unsafe impl Sync for Lent {}

impl crate::home::Room for Lent {
    fn bytes(&self) -> &[u8] {
        // SAFETY: `self.1` bytes of the region's free bytes, live and unwritten while it is (`Send`'s note).
        unsafe { std::slice::from_raw_parts(self.0, self.1) }
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Region `r`'s free bytes started at a cache line, as format 17's tape part is (`Writer::begin_with`): the bytes
/// before the line given out unwritten, and dropped.
fn line_up(r: &mut dyn crate::home::Region) {
    let pad = r.free().as_ptr().align_offset(crate::reads::f17::LINE);
    if pad != 0 && pad <= r.free().len() {
        drop(r.give(pad));
    }
}

/// A finished writer's presence and faults laid in `out` after its tape's `end` bytes, as `presence::lay_words` lays
/// them in a vector (`finished`): the home's length.
fn lay_presence(out: &mut [u8], end: usize, presence: &[u8], (kind_words, field_words): (usize, usize), blocks: Option<usize>, faults: &mut [u8]) -> usize {
    let count = 1 + blocks.unwrap_or(0);
    let at = super::presence::at(end);
    out[end..at].fill(0);
    in_preorder(faults);
    for (k, v) in [kind_words, field_words, count, faults.len() / 4].into_iter().enumerate() {
        out[at + 4 * k..at + 4 * k + 4].copy_from_slice(&(v as u32).to_le_bytes());
    }
    let n = 8 * (kind_words + field_words) * count;
    let words = at + super::presence::HEAD;
    out[words..words + n].copy_from_slice(&presence[..n]);
    let f = faults.len() / 4 * 4;
    out[words + n..words + n + f].copy_from_slice(&faults[..f]);
    words + n + f
}

/// A finished writer's tape (`out`, its OUT part at its length), with its presence laid after it in its home
/// (`presence::lay_words`), from its PRESENCE part: the document's, and a presence a block where `blocks` counts them.
/// Its faults (`faults`, its ERRORS part: each block's in preorder, the blocks in the order they were made final) laid
/// after it in preorder.
fn finished(mut out: crate::Vector<u8>, presence: &[u8], faults: &mut [u8], words: (usize, usize), blocks: Option<usize>, z: bool) -> Result<Finished, String> {
    let word = |k: usize| u64::from_le_bytes(presence[8 * k..8 * k + 8].try_into().expect("8 bytes"));
    let count = 1 + blocks.unwrap_or(0);
    in_preorder(faults);
    super::presence::lay_words(&mut out, words, count, &mut (0..(words.0 + words.1) * count).map(word), faults);
    let tape = if z { Written::F16Z(Tape16Z::from_bytes(out)?) } else { Written::F16(Tape16::from_bytes(out)?) };
    Ok(Finished { tape, nodes: None, digest: None })
}


/// The ERRORS part's u32s sorted where they lie: a block made final after a later one (a node of it open past the
/// later one's end) listed its faults after the later one's.
fn in_preorder(faults: &mut [u8]) {
    let n = faults.len() / 4;
    let at = |f: &[u8], k: usize| u32::from_le_bytes(f[4 * k..4 * k + 4].try_into().expect("4 bytes"));
    if (1..n).all(|k| at(faults, k - 1) <= at(faults, k)) {
        return;
    }
    // Insertion by block runs: each run ascends, so a run moves down past the later blocks' ids before it.
    for k in 1..n {
        let x = at(faults, k);
        let mut j = k;
        while j > 0 && at(faults, j - 1) > x {
            faults.copy_within(4 * (j - 1)..4 * j, 4 * j);
            j -= 1;
        }
        faults[4 * j..4 * j + 4].copy_from_slice(&x.to_le_bytes());
    }
}

/// The CLIF LZ4 compressor alone (a test's): its state, its tables, a piece's room.
#[cfg(test)]
pub(super) struct Lz {
    state: Box<State>,
    tables: Vec<u8>,
}

#[cfg(test)]
impl Lz {
    pub(super) fn new() -> Self {
        let mut lz = Lz { state: Box::default(), tables: vec![0; w::LZ_TABLES as usize + 8] };
        let base = std::ptr::from_ref::<State>(&lz.state) as i64;
        lz.state.lz = Part { at: (lz.tables.as_ptr() as i64).wrapping_sub(base), cap: w::LZ_TABLES as u64, len: w::LZ_TABLES as u64 };
        lz
    }

    /// `src` as one LZ4 block, by the ops.
    pub(super) fn compress(&mut self, src: &[u8]) -> Vec<u8> {
        let n = src.len();
        // The piece with 3 readable bytes before it and 8 after, then the output's room.
        let mut room = vec![0xeeu8; 8 + n + 8 + w::lz4_bound(n as u64) as usize + 8];
        room[8..8 + n].copy_from_slice(src);
        let (s, d) = (room.as_mut_ptr().wrapping_add(8), room.as_mut_ptr().wrapping_add(8 + n + 8));
        let desc = std::ptr::from_mut::<State>(&mut self.state).cast::<u8>();
        // SAFETY: the piece and the output lie in `room`, with the bytes the op reads and writes past each.
        let len = unsafe { ops::w_lz4(desc, s as u64, n as u64, d as u64) } as usize;
        room[8 + n + 8..8 + n + 8 + len].to_vec()
    }
}

/// The kernel: thread `id` replays writer `id` of `args.n`: its calls (an op and up to three arguments each, at
/// `jobs[id].calls` in `c`) through the ops (`<ukl/writer.h>`) on its region (at `jobs[id].region` in `r`), then
/// `finish`. A writer's ops are one thread's, in a group of its own; the writers are many groups.
#[cfg(any(test, feature = "test-hooks"))]
pub const REPLAY: &str = r#"
#include <ukl/writer.h>

typedef struct ReplayArgs {
    uint32_t n;
    uint32_t pad;
} ReplayArgs;
UKL_REFLECT_STRUCT(ReplayArgs, n, pad)

UKL_DEFINE_KERNEL(writer, replay,
                  ARGS,     ReplayArgs, args, ,
                  RWBUFFER, uint8_t,    r,    "[bytes]",
                  ROBUFFER, uint64_t,   c,    "[calls]",
                  ROBUFFER, uint64_t,   jobs, "[3 * n]",
                  RWBUFFER, uint32_t,   out,  "[n]",
                  GID0,     uint32_t,   id,   )
{
    if (id >= args.n)
        return;
    UKL_GLOBAL const uint8_t* t = r + jobs[3u * id];
    ROBUFFER(uint64_t) calls = c + 4u * jobs[3u * id + 1u];
    uint32_t count = (uint32_t)jobs[3u * id + 2u];
    for (uint32_t k = 0u; k < count; k++) {
        ROBUFFER(uint64_t) e = calls + 4u * k;
        switch ((uint32_t)e[0]) {
            case 0u: clif_w_open(t, 0ul, (uint32_t)e[1], e[2]); break;
            case 1u: clif_w_close(t, 0ul, e[1]); break;
            case 2u: clif_w_leaf(t, 0ul, (uint32_t)e[1], e[2], e[3]); break;
            case 3u: clif_w_commit(t, 0ul); break;
            case 4u: clif_w_retag(t, 0ul, (uint32_t)e[1], (uint32_t)e[2]); break;
            default: clif_w_set_start(t, 0ul, (uint32_t)e[1], e[2]); break;
        }
    }
    out[id] = clif_w_finish(t, 0ul);
}
"#;

/// The replay's program's name (`REPLAY` its text: `f16::kernels`).
#[cfg(any(test, feature = "test-hooks"))]
pub const REPLAY_NAME: &str = "tape_writer_replay";

/// The ops in UKL on the device (decisions 0434 §6 R15, 0440), a test's: the calls are recorded, then replayed by one
/// thread of a kernel over the region in one buffer, the state at its start and each part at its offset from it, as
/// the host names them. The device's region does not grow: each part gets the room the host's run of the same calls
/// reserved (sizing it from bounds is tier 2's, R17). On the process's device, whatever its backend.
#[cfg(test)]
pub(super) mod device {
    use super::{FRESH, Writer, State, Z, finished, part};
    use crate::f16::{Finished, Lang};


    #[repr(C)]
    #[derive(Clone, Copy)]
    struct ReplayArgs {
        n: u32,
        pad: u32,
    }
    // SAFETY: two u32s, no padding.
    rerail_gpu::pod_struct!(ReplayArgs { n, pad });

    pub(in crate::f16) struct DeviceOps {
        /// The host's run of the calls, for the room each part needs; and the writer as made, for the region.
        host: Writer,
        made: Writer,
        calls: Vec<[u64; 4]>,
    }

    impl DeviceOps {
        pub(in crate::f16) fn new(lang: &Lang, source: &[u8], terminators: crate::newlines::Terminators, tag: u8, z: bool, blocks: bool, nodes: usize) -> Self {
            DeviceOps { host: Writer::new(lang, source, terminators, tag, z, blocks, nodes), made: Writer::new(lang, source, terminators, tag, z, blocks, nodes), calls: Vec::new() }
        }
        pub(in crate::f16) fn open(&mut self, number: u32, start: u64) -> usize {
            self.calls.push([0, number.into(), start, 0]);
            self.host.open(number, start)
        }
        pub(in crate::f16) fn close(&mut self, end: u64) {
            self.calls.push([1, end, 0, 0]);
            self.host.close(end);
        }
        pub(in crate::f16) fn leaf(&mut self, number: u32, start: u64, end: u64) -> usize {
            self.calls.push([2, number.into(), start, end]);
            self.host.leaf(number, start, end)
        }
        pub(in crate::f16) fn commit(&mut self) {
            self.calls.push([3, 0, 0, 0]);
            self.host.commit();
        }
        pub(in crate::f16) fn retag(&mut self, i: usize, number: u32) {
            self.calls.push([4, i as u64, number.into(), 0]);
            self.host.retag(i, number);
        }
        pub(in crate::f16) fn set_start(&mut self, i: usize, start: u64) {
            self.calls.push([5, i as u64, start, 0]);
            self.host.set_start(i, start);
        }

        pub(in crate::f16) fn finish(self) -> Result<Finished, String> {
            Self::finish_all(vec![self]).pop().unwrap()
        }

        /// The region `finish` hands the device: the state, then each part at a 64-byte boundary, as long as the
        /// host's buffer for it.
        fn region(&mut self) -> Result<Vec<u8>, String> {
            self.host.finish_ops()?;
            let mut offsets = [0usize; part::COUNT];
            let mut end = size_of::<State>().next_multiple_of(64);
            for (k, at) in offsets.iter_mut().enumerate() {
                *at = end;
                end = (end + self.host.parts[k].len()).next_multiple_of(64);
            }
            let mut bytes = vec![0u8; end];
            let mut state = *self.made.state;
            for (k, &at) in offsets.iter().enumerate() {
                let len = self.host.parts[k].len();
                // A part's fresh bytes as the host's: the tape's marked, the seen buckets empty; the kinds' table
                // and the newline index as made.
                bytes[at..at + len].fill(match k as u32 {
                    part::OUT => FRESH,
                    part::SEEN => 0xff,
                    _ => 0,
                });
                if matches!(k as u32, part::KINDS | part::LINES) {
                    let made = &self.made.parts[k];
                    bytes[at..at + made.len()].copy_from_slice(made);
                }
                let p = self.made.part_mut(&mut state, k);
                p.at = at as i64;
                p.cap = len.saturating_sub(8) as u64;
            }
            // SAFETY: the state is plain integers (`repr(C)`), and the region starts with its room.
            unsafe { std::ptr::write_unaligned(bytes.as_mut_ptr().cast::<State>(), state) };
            Ok(bytes)
        }

        /// Each writer's `finish`, in one launch: a thread a writer, each on its region of one buffer.
        pub(in crate::f16) fn finish_all(mut ws: Vec<Self>) -> Vec<Result<Finished, String>> {
            use rerail_gpu::kernels::{buffer_of, launch, read};
            let regions: Vec<Result<Vec<u8>, String>> = ws.iter_mut().map(DeviceOps::region).collect();
            // The writers whose host run succeeded: their regions and calls, one after another.
            let (mut bytes, mut calls, mut jobs, mut at) = (Vec::new(), Vec::<u64>::new(), Vec::<u64>::new(), Vec::new());
            for (w, region) in ws.iter().zip(&regions) {
                let Ok(region) = region else {
                    at.push(None);
                    continue;
                };
                at.push(Some((bytes.len(), region.len())));
                jobs.extend([bytes.len() as u64, (calls.len() / 4) as u64, w.calls.len() as u64]);
                bytes.extend_from_slice(region);
                calls.extend(w.calls.iter().flatten());
            }
            let n = jobs.len() / 3;
            let ran = (|| -> Result<(Vec<u32>, Vec<u8>), String> {
                if n == 0 {
                    return Ok((Vec::new(), Vec::new()));
                }
                let shared = rerail_gpu::shared::get().ok_or("no device")?;
                let program = rerail_gpu::kernels::program(super::REPLAY_NAME, super::REPLAY).unwrap_or_else(|e| panic!("{}: the writer's ops in UKL: {e}", rerail_gpu::device::backend()));
                // At least one call's room: a buffer is never empty.
                calls.extend([0; 4]);
                let (region, calls, jobs, result) = (buffer_of(&bytes)?, buffer_of(&calls)?, buffer_of(&jobs)?, buffer_of(&vec![0u32; n])?);
                let mut q = rerail_gpu::device::ComputeQueue::new(&shared.queue);
                launch(&q, program.function("replay")?)
                    .value("args", &ReplayArgs { n: n as u32, pad: 0 })
                    .buffer("r", &region)
                    .buffer("c", &calls)
                    .buffer("jobs", &jobs)
                    .buffer("out", &result)
                    // A group a writer: its ops are one thread's, and other writers' in its group would diverge from
                    // them at every op (the group taking their sum, past a driver's watchdog on Windows).
                    .run(&[n as u64], &[1])?;
                q.flush().await_()?;
                Ok((read::<u32>(&result, n), read(&region, bytes.len())))
            })();
            let mut thread = 0;
            ws.into_iter()
                .zip(regions)
                .zip(at)
                .map(|((w, region), at)| {
                    let (off, end) = at.ok_or_else(|| region.unwrap_err())?;
                    let (results, all) = ran.as_ref().map_err(String::clone)?;
                    let (r, bytes) = (results[thread], &all[off..off + end]);
                    thread += 1;
                    // SAFETY: the region starts with the state, plain integers.
                    let state: State = unsafe { std::ptr::read_unaligned(bytes.as_ptr().cast::<State>()) };
                    if r != 0 {
                        return Err(format!("the writer's ops failed on the device: {r:#x} at node {}", state.bad_node as i32));
                    }
                    let (at, len) = (state.out.at as usize, state.out.len as usize);
                    let count = (state.n as usize).div_ceil(Z);
                    let presence = &bytes[state.presence.at as usize..][..w.host.parts[part::PRESENCE as usize].len()];
                    // A test's faults read back from the device's region, sorted where they lie.
                    let mut faults = bytes[state.errors.at as usize..][..state.errors.len as usize].to_vec();
                    finished(crate::Vector::from(&bytes[at..at + len]), presence, &mut faults, w.made.presence_words, w.made.keep_blocks.then_some(count), w.made.z)
                })
                .collect()
        }
    }
}

/// The writer's Rust reads the state the JIT's and the device's ops read: the same layout, the same constants.
#[cfg(test)]
mod layout {
    use crate::writer16 as d;
    use rerail_clif::writer as c;
    use std::mem::{offset_of, size_of};

    #[test]
    fn the_writers_state_is_the_ops() {
        assert_eq!(size_of::<d::State>(), size_of::<c::State>());
        assert_eq!(size_of::<d::Part>(), size_of::<c::Part>());
        let pairs = [
            (offset_of!(d::State, esc), offset_of!(c::State, esc)),
            (offset_of!(d::State, source_len), offset_of!(c::State, source_len)),
            (offset_of!(d::State, prev_start), offset_of!(c::State, prev_start)),
            (offset_of!(d::State, w), offset_of!(c::State, w)),
            (offset_of!(d::State, cw), offset_of!(c::State, cw)),
            (offset_of!(d::State, vw), offset_of!(c::State, vw)),
            (offset_of!(d::State, cut), offset_of!(c::State, cut)),
            (offset_of!(d::State, per), offset_of!(c::State, per)),
            (offset_of!(d::State, stride), offset_of!(c::State, stride)),
            (offset_of!(d::State, at), offset_of!(c::State, at)),
            (offset_of!(d::State, flags), offset_of!(c::State, flags)),
            (offset_of!(d::State, kw), offset_of!(c::State, kw)),
            (offset_of!(d::State, fw), offset_of!(c::State, fw)),
            (offset_of!(d::State, tag), offset_of!(c::State, tag)),
            (offset_of!(d::State, mark), offset_of!(c::State, mark)),
            (offset_of!(d::State, newlines), offset_of!(c::State, newlines)),
            (offset_of!(d::State, n), offset_of!(c::State, n)),
            (offset_of!(d::State, frontier), offset_of!(c::State, frontier)),
            (offset_of!(d::State, bad), offset_of!(c::State, bad)),
            (offset_of!(d::State, bad_node), offset_of!(c::State, bad_node)),
            (offset_of!(d::State, open_len), offset_of!(c::State, open_len)),
            (offset_of!(d::State, blocks), offset_of!(c::State, blocks)),
            (offset_of!(d::State, zbuckets), offset_of!(c::State, zbuckets)),
            (offset_of!(d::State, zbase), offset_of!(c::State, zbase)),
            (offset_of!(d::State, zprev), offset_of!(c::State, zprev)),
            (offset_of!(d::State, znext), offset_of!(c::State, znext)),
            (offset_of!(d::State, zoff), offset_of!(c::State, zoff)),
            (offset_of!(d::State, zback), offset_of!(c::State, zback)),
            (offset_of!(d::State, parts), offset_of!(c::State, kinds)),
            (offset_of!(d::State, parts) + d::part::LZ * size_of::<d::Part>(), offset_of!(c::State, lz)),
            (offset_of!(d::Part, at), offset_of!(c::Part, at)),
            (offset_of!(d::Part, cap), offset_of!(c::Part, cap)),
            (offset_of!(d::Part, len), offset_of!(c::Part, len)),
        ];
        for (k, (a, b)) in pairs.into_iter().enumerate() {
            assert_eq!(a, b, "field {k}");
        }
        let parts = [
            (d::part::KINDS, c::part::KINDS),
            (d::part::OPEN, c::part::OPEN),
            (d::part::OUT, c::part::OUT),
            (d::part::TABLE, c::part::TABLE),
            (d::part::SIDES, c::part::SIDES),
            (d::part::FREE, c::part::FREE),
            (d::part::LAID, c::part::LAID),
            (d::part::LAID_AT, c::part::LAID_AT),
            (d::part::PRESENCE, c::part::PRESENCE),
            (d::part::LINES, c::part::LINES),
            (d::part::ROOMS, c::part::ROOMS),
            (d::part::ROOM_FREE, c::part::ROOM_FREE),
            (d::part::PIECES, c::part::PIECES),
            (d::part::SEEN, c::part::SEEN),
            (d::part::CKPT, c::part::CKPT),
            (d::part::LZ, c::part::LZ),
            (d::part::ERRORS, c::part::ERRORS),
            (d::part::CODES17, c::part::CODES17),
            (d::part::LINES17, c::part::LINES17),
            (d::part::MASKS17, c::part::MASKS17),
            (d::part::KEPT17, c::part::KEPT17),
            (d::part::NAMED17, c::part::NAMED17),
            (d::part::VARS17, c::part::VARS17),
            (d::part::OPS17, c::part::OPS17),
        ];
        assert_eq!(c::OPS17.len() * 8, size_of::<d::Ops17>(), "a C op a name");
        assert_eq!(c::G17, d::G17);
        for (a, b) in parts {
            assert_eq!(a, b as usize);
        }
        assert_eq!(d::part::COUNT, c::part::COUNT);
        let consts = [
            (u64::from(d::Z), u64::from(c::Z)),
            (u64::from(d::K), u64::from(c::K)),
            (u64::from(d::BLOCK), u64::from(c::BLOCK)),
            (d::HEAD16, u64::from(c::HEAD16)),
            (u64::from(d::MAX_NODES), u64::from(c::MAX_NODES)),
            (u64::from(d::NONE), u64::from(c::NONE)),
            (d::MAGIC16, c::MAGIC16),
            (d::MAGIC16Z, c::MAGIC16Z),
            (d::OPEN, u64::from(c::OPEN)),
            (d::TABLE, u64::from(c::TABLE)),
            (d::LAID_AT, u64::from(c::LAID_AT)),
            (d::SIDE_HEAD, u64::from(c::SIDE_HEAD)),
            (d::SIDE_UNIT, u64::from(c::SIDE_UNIT)),
            (d::SIDE_AREA, u64::from(c::SIDE_AREA)),
            (d::PIECE, u64::from(c::PIECE)),
            (u64::from(d::RAW), u64::from(c::RAW)),
            (u64::from(d::LZ4), u64::from(c::LZ4)),
            (u64::from(d::REPEAT), u64::from(c::REPEAT)),
            (d::REPEAT_MIN, u64::from(c::REPEAT_MIN)),
            (d::LZ4_MIN, u64::from(c::LZ4_MIN)),
            (u64::from(d::LZ_HASH_LOG), u64::from(c::LZ_HASH_LOG)),
            (u64::from(d::LZ_TABLES), u64::from(c::LZ_TABLES)),
            (d::LZ_ATTEMPTS as u64, u64::from(c::LZ_ATTEMPTS)),
            (u64::from(d::fail::BOUNDS), u64::from(c::fail::BOUNDS)),
            (u64::from(d::fail::OUTSIDE), u64::from(c::fail::OUTSIDE)),
            (u64::from(d::fail::FINAL), u64::from(c::fail::FINAL)),
            (u64::from(d::fail::NOT_OPEN), u64::from(c::fail::NOT_OPEN)),
            (u64::from(d::fail::NO_OPEN), u64::from(c::fail::NO_OPEN)),
            (u64::from(d::fail::UNCLOSED), u64::from(c::fail::UNCLOSED)),
            (u64::from(d::fail::NUMBER), u64::from(c::fail::NUMBER)),
            (u64::from(d::fail::PASSED), u64::from(c::fail::PASSED)),
            (u64::from(d::fail::WIDTHS), u64::from(c::fail::WIDTHS)),
            (u64::from(d::fail::FULL), u64::from(c::fail::FULL)),
        ];
        for (k, (a, b)) in consts.into_iter().enumerate() {
            assert_eq!(a, b, "constant {k}");
        }
    }
}
