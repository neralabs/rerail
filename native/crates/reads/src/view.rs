//! A document's tape as its reads are told where it lies: byte offsets from a base (the document's
//! first byte in its batch's chunk block on the device, decision 0289 §4; the tape's own bytes on the
//! host), its format, its widths. One definition: the device's `DocView` is this, and its MSL is
//! written from it ([`ukl`]), with each field's offset asserted against Rust's.

/// A document's view (140 bytes, u32s; the device's `DocView`, `device_tape.h`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TapeView {
    /// The document's first byte, with `at_high` a reference (decision 0740): its offset from its block's base, and
    /// `at_high` the block's descriptor. Every offset below counts from it. A reader resolves it through its table of
    /// bases (a batch's, word `d` descriptor `d`'s block's base as its kernels reach it; the host's), so a batch
    /// reads its documents where they lie, in as many slabs as they are in (0471), and the view holds no address.
    pub at: u32,
    pub nodes: u32,
    pub node_base: u32,
    /// The tape's format: 16, or `F16Z_FORMAT` (a 16z tape as stored, read through a cache of its decoded
    /// blocks, decision 0353 step 4b).
    pub format: u32,
    /// The slot, gap and length widths at bits 0, 4 and 8, the checkpoints' at 12, and the four side
    /// lists' value widths at 16, 20, 24 and 28.
    pub widths: u32,
    /// Block-major (decision 0434): block 0's start, then the bytes a row holds before the slots, the gaps, the
    /// lengths and the checkpoints (a block of R rows holds column r at `R * columns[r]` from its start).
    pub columns: [u32; 5],
    /// The blocks' stride, in bytes (a block is `F16_PART` nodes).
    pub stride: u32,
    /// The four side lists (codes' low parts, escaped slots, gaps, lengths), and each one's part starts
    /// (u32s, a part a 1,024 nodes).
    pub side: [u32; 4],
    pub parts: [u32; 4],
    /// Its language's cutoff and the numbers a prefix byte covers.
    pub cut: u32,
    pub per: u32,
    /// The code table (its language's).
    pub codes: u32,
    pub source: u32,
    pub source_len: u32,
    /// The document's line index (`rerail_tape_format::newlines`, decision 0612), in its tape or placed beside it. And
    /// how many lines.
    pub lines: u32,
    pub line_count: u32,
    /// The code table's length.
    pub code_count: u32,
    /// The document's place in a batch's numbering of source bytes and lines.
    pub source_base: u32,
    pub line_base: u32,
    /// Where the stored tape starts.
    pub tape: u32,
    /// The tape's presence (decision 0434 §4, step 6), in its home after the tape: `[u32 kind words, u32 field words,
    /// u32 presences, u32 0]`, then the document's words and each block's (`tape_has_kind`). 0 where it has none (a
    /// tape stored without one).
    pub presence: u32,
    /// The document's block's descriptor (`at` and this, a reference: `TapeView::place`).
    pub at_high: u32,
    /// The source's block's descriptor: `source` (its first byte's offset from that block's base) and this, a
    /// reference (`source_place`). A source in a room of its own (decision 0353 step 7, row 13: loaded there, read
    /// where it lies) may be in another slab than its tape, named by its own block as a document is.
    pub source_high: u32,
    /// The document's first node cell in its batch's growth plus one (decision 0724 §9: a node's or a stored token's
    /// cell is its document's base and its tape position), 0 where its cells are its key above its low bits. Per
    /// batch, as the row's view is: a projection shared between batches holds no numbering.
    pub cells: u32,
    /// Immutable byte length of the mapped tape buffer (from the document base `t`) used to bound indirect reads
    /// against TOCTOU / post-load mutation without trusting load-time validation (0 when unspecified).
    pub tape_len: u32,
}
const _: () = assert!(std::mem::size_of::<TapeView>() == 140);

impl TapeView {
    /// The document's first byte as a reference (decision 0740): its block's descriptor and its offset there.
    pub fn place(&self) -> u64 {
        u64::from(self.at_high) << 32 | u64::from(self.at)
    }

    /// Sets the document's first byte's reference (`place`).
    pub fn set_place(&mut self, r: u64) {
        (self.at, self.at_high) = (r as u32, (r >> 32) as u32);
    }

    /// The source's first byte as a reference: its block's descriptor and its offset there.
    pub fn source_place(&self) -> u64 {
        u64::from(self.source_high) << 32 | u64::from(self.source)
    }

    /// Sets the source's first byte's reference (`source_place`).
    pub fn set_source_place(&mut self, r: u64) {
        (self.source, self.source_high) = (r as u32, (r >> 32) as u32);
    }

    /// Hoisted overflow & bounds proof for format-16 block base offsets (`columns[0] + b * stride <= tape_len`).
    ///
    /// Format 16 stores `blocks - 1` full 1024-node blocks of `stride` bytes followed by a shorter
    /// final block of `last_rows = nodes - (blocks - 1) * 1024` rows. Proving
    /// `columns[0] + (blocks - 1) * stride + last_rows <= tape_len` in `u64` once guarantees every
    /// block index `b < blocks` has `columns[0] + b * stride <= tape_len <= u32::MAX` without `u32` wrap.
    pub fn prove_f16_blocks(&self) -> Option<crate::LinearProof> {
        if self.nodes == 0 {
            return crate::LinearProof::new(self.columns[0], 0, self.stride, self.tape_len);
        }
        let blocks = ((u64::from(self.nodes) + 1023) >> 10) as u32;
        let full = blocks - 1;
        let last_rows = u64::from(self.nodes) - u64::from(full) * 1024;
        let last_base = u64::from(self.columns[0]).checked_add(u64::from(full).checked_mul(u64::from(self.stride))?)?;
        let end = last_base.checked_add(last_rows)?;
        if end > u64::from(self.tape_len) {
            return None;
        }
        crate::LinearProof::new(self.columns[0], full, self.stride, self.tape_len)
    }

    /// Hoisted overflow & bounds proof for format-17 64-byte node groups (`columns[0] + groups * 64 <= tape_len`).
    pub fn prove_f17_groups(&self) -> Option<crate::LinearProof> {
        let max_stride = if self.columns[3] != 0 { crate::tape::f17::GROUP } else { crate::tape::f17::GROUP_NO_PLACES };
        if self.stride == 0 || self.stride > max_stride {
            return None;
        }
        let groups = ((u64::from(self.nodes) + u64::from(self.stride) - 1) / u64::from(self.stride)) as u32;
        crate::LinearProof::new(self.columns[0], groups, 64, self.tape_len)
    }

    /// Hoisted proof that all Format `17l` / `17` (`17lp`) line groups (`columns[4]`, 48 nodes per 64-byte line)
    /// lie within `tape_len` without overflow. Returns `None` if line groups are absent (`columns[4] == 0`) or OOB.
    pub fn prove_f17_line_groups(&self) -> Option<crate::LinearProof> {
        if self.columns[4] == 0 {
            return None;
        }
        let lg = crate::tape::f17::LINE_GROUP;
        let groups = ((u64::from(self.nodes) + u64::from(lg) - 1) / u64::from(lg)) as u32;
        crate::LinearProof::new(self.columns[4], groups, 64, self.tape_len)
    }
}

/// The view in UKL: `struct TapeView`, `DocView` its name in the kernels, and each field's offset and
/// the size asserted against this definition's, so the kernels cannot read a layout of their own.
pub fn ukl() -> String {
    use std::mem::offset_of;
    let fields: [(&str, &str, usize); 25] = [
        ("uint32_t", "at", offset_of!(TapeView, at)),
        ("uint32_t", "nodes", offset_of!(TapeView, nodes)),
        ("uint32_t", "node_base", offset_of!(TapeView, node_base)),
        ("uint32_t", "format", offset_of!(TapeView, format)),
        ("uint32_t", "widths", offset_of!(TapeView, widths)),
        ("uint32_t", "columns[5]", offset_of!(TapeView, columns)),
        ("uint32_t", "stride", offset_of!(TapeView, stride)),
        ("uint32_t", "side[4]", offset_of!(TapeView, side)),
        ("uint32_t", "parts[4]", offset_of!(TapeView, parts)),
        ("uint32_t", "cut", offset_of!(TapeView, cut)),
        ("uint32_t", "per", offset_of!(TapeView, per)),
        ("uint32_t", "codes", offset_of!(TapeView, codes)),
        ("uint32_t", "source", offset_of!(TapeView, source)),
        ("uint32_t", "source_len", offset_of!(TapeView, source_len)),
        ("uint32_t", "lines", offset_of!(TapeView, lines)),
        ("uint32_t", "line_count", offset_of!(TapeView, line_count)),
        ("uint32_t", "code_count", offset_of!(TapeView, code_count)),
        ("uint32_t", "source_base", offset_of!(TapeView, source_base)),
        ("uint32_t", "line_base", offset_of!(TapeView, line_base)),
        ("uint32_t", "tape", offset_of!(TapeView, tape)),
        ("uint32_t", "presence", offset_of!(TapeView, presence)),
        ("uint32_t", "at_high", offset_of!(TapeView, at_high)),
        ("uint32_t", "source_high", offset_of!(TapeView, source_high)),
        ("uint32_t", "cells", offset_of!(TapeView, cells)),
        ("uint32_t", "tape_len", offset_of!(TapeView, tape_len)),
    ];
    let mut s = String::from("#include <ukl/backend.h>\ntypedef struct TapeView {\n");
    for (ty, name, _) in fields.iter() {
        s += &format!("    {ty} {name};\n");
    }
    s += "} TapeView;\ntypedef TapeView DocView;\n";
    s += &format!("UKL_STATIC_ASSERT(sizeof(TapeView) == {}, \"TapeView: size\");\n", std::mem::size_of::<TapeView>());
    for (_, name, at) in fields.iter() {
        let name = name.split('[').next().unwrap_or(name);
        s += &format!("UKL_STATIC_ASSERT(UKL_OFFSETOF(TapeView, {name}) == {at}, \"TapeView.{name}\");\n");
    }
    s
}

/// Format 16's numbers the reads are written for (`rerail_tape_format::f16`'s; a test there holds
/// them equal): checkpoints every `K` nodes, side lists in parts of `PART` nodes, blocks of `BLOCK`.
pub const F16_K: u32 = 8;
pub const F16_BLOCK: u32 = 256;
pub const F16_PART: u32 = 1024;
pub const F16_SUB: u32 = F16_PART / F16_BLOCK;
/// A 16z tape's format in its view (decision 0353 step 4b): format 16 stored a block of `F16Z_BLOCK` nodes at a
/// time in `F16Z_PIECES` pieces (decision 0434 §3), read in place, a block decoded where a read falls into an entry
/// of a rolling cache (`cache`). Its view's `columns` are the piece index's offset (each piece's start in the
/// payload, a u32; then each one's length; then each one's kind, a byte), the side lists' part starts' (list `k`'s
/// `blocks + 1` u32s, list after list), the checkpoints' (raw, `F16Z_BLOCK / F16_K` a block), the cache's entry
/// size (a power of two) and whether threads share the cache (1: a read checks its entry after it); `stride` is
/// the payload's offset; `side` is the cache's address less the tape's (an i64, low word first) and the tape's id
/// (a u64, its blocks' keys); `lines` and `line_count` its newline index, raw, as format 16's; its widths, cut and
/// per are format 16's.
pub const F16Z_FORMAT: u32 = 1016;
/// A format 16 tape's format in its view.
pub const F16_FORMAT: u32 = 16;
/// A format 17 tape's (`crate::tape::f17`, AD-002 to AD-009): read in place, no cache. Its view's `columns` are its
/// groups, its side lists' table, its code column, its places (0: none held) and its line groups (0: none held);
/// `stride` its nodes a group; `side[0]` the group's divisor's magic (`f17::magic`).
pub const F17_FORMAT: u32 = 17;
pub const F16Z_BLOCK: u32 = 1024;
/// The pieces a 16z block is stored in (decision 0434 §3): codes, slots, gaps, lengths, each its array's column in
/// the block then its side list's part.
pub const F16Z_PIECES: u32 = 4;

/// A decoded 16z block in a cache entry's payload, from the entry's first byte: the block's view (format 16's, its
/// offsets from the bytes) and its bytes (its regions, each side list's one part, and room for the decode's 8-byte
/// copies past its end).
pub mod z {
    pub const SLOT_VIEW: i32 = 16;
    pub const SLOT_BYTES: i32 = 160;
    /// The room past a block's bytes: its side lists' parts (32 bytes) and the decode's copies past its end.
    pub const SLACK: usize = 64;
    const _: () = assert!(SLOT_VIEW as usize + std::mem::size_of::<super::TapeView>() <= SLOT_BYTES as usize);
    /// How a piece is stored (its kind byte in the piece index): as its bytes, as one LZ4 block, or as a repeat of
    /// another piece (its payload that piece's number, a u32).
    pub const RAW: u8 = 0;
    pub const LZ4: u8 = 1;
    pub const REPEAT: u8 = 2;
}

/// A rolling cache (decision 0353 step 4b, the user's design): a key (a u64) to an entry, in `gens` generations,
/// each a hash index (u32 slots: an entry's number plus one), its entries' offsets by number, and a bump arena of
/// entries of any size up to the cache's most (decision 0478 step 2e: a generation is full when its index or its
/// arena is, so the bound is in bytes too). Of the
/// generations, `gens - 1` are live at an epoch `E` (the head, `E`, and the frozen ones behind it, `E - 1` ...) and
/// one, `E + 1`, is a spare, cleared ahead. A lookup looks in the live ones, head first; a miss computes its entry
/// into the head; a full head makes the spare the head (one compare-and-swap of the epoch) and the thread that
/// turned it clears the next spare, the oldest live one; a hit in the oldest is copied into the head. A lookup that
/// finds its entry being written waits for its writer, `SPIN` times at most (its writer waits for nothing, so it is
/// running), then computes an entry of its own (decision 0540). Every loop is bounded; a lookup that finds no room
/// counts a failure (`FAILED`) and reads the dead entry, so a caller that shares the cache refuses its work.
pub mod cache {
    mod lookup;
    pub use lookup::{FAILS, Fill, NO, PASSES, UNKNOWN, YES, done, failed, get, is_dead, key, lookup, ready, still, text_find, text_open, verdict_get, verdict_put};

    /// The header's u32s, from the cache's first byte.
    pub const EPOCH: i32 = 0;
    pub const GENS: i32 = 4;
    /// Entries a generation.
    pub const ENTRIES: i32 = 8;
    /// The most bytes an entry takes (its header with its payload): a larger one is not kept (the dead entry).
    pub const MAX: i32 = 12;
    /// Index slots a generation, a power of two.
    pub const SLOTS: i32 = 16;
    pub const GEN_STRIDE: i32 = 20;
    /// Where a generation's entries start, from its first byte.
    pub const FIRST_ENTRY: i32 = 24;
    /// The dead entry's offset from the cache.
    pub const DEAD: i32 = 28;
    /// Counts: lookups that found no room, misses, entries copied to the head, generations turned.
    pub const FAILED: i32 = 32;
    pub const MISSES: i32 = 36;
    pub const PROMOTED: i32 = 40;
    pub const ROTATED: i32 = 44;
    /// The statistics, always kept (decision 0749, step 3'd). Sampled, each counting one of 16 (the lookups whose
    /// key's slot hash has its low 4 bits zero, `SAMPLE`): lookups, those that found their entry complete, and those
    /// hits on an entry of a generation older than the batch's first (`FIRST`: carried from an earlier batch).
    /// Exact: lookups that waited for an entry being written and found it, blocks decoded into an entry of their own
    /// while another thread decoded the same one (a wait run out), and the bytes the misses took (a u64, its low
    /// word first, its carry added to its high one).
    pub const LOOKUPS: i32 = 48;
    pub const HITS: i32 = 52;
    pub const WAITED: i32 = 56;
    pub const DUPLICATES: i32 = 60;
    pub const CARRIED: i32 = 64;
    pub const BYTES: i32 = 68;
    /// The first epoch of the batch reading it now (`begin`): a hit on an older generation's entry is carried.
    pub const FIRST: i32 = 76;
    /// Where plain data is not shared between groups within a dispatch (WebGPU, `<ukl/msg.h>`'s `UKL_SHARE` 0): not 0
    /// where a lookup found the head full. The cache turns only at a dispatch's end there (`clif_tc_turn`), and turns
    /// then where this asks it to.
    pub const TURN: i32 = 80;
    /// Not 0 where the cache holds text tests' verdicts (`verdict_reads`: the store's kept cache, `holds_verdicts`).
    /// Where plain data is not shared within a dispatch, a verdict put by an invocation other than the one whose
    /// entry its key's lookups find lands in an entry of the putter's own; the dispatch's turn (`clif_tc_turn`) ORs
    /// each such entry's masks into the key's entry, so no verdict made is lost.
    pub const VERDICTS: i32 = 84;
    pub const HEAD: usize = 128;
    /// A lookup is sampled where its key's slot hash (`h`) has these bits zero: one of 16.
    pub const SAMPLE: u32 = 15;
    pub const SAMPLED: u32 = SAMPLE + 1;
    /// A generation's u32s: the epoch it holds (0 while it is cleared), its entries taken, its arena's bytes taken,
    /// and its writers (threads between taking an entry and completing it); its index after, then its entries'
    /// offsets in its arena (a u32 each, by number), then the arena.
    pub const STAMP: i32 = 0;
    pub const USED: i32 = 4;
    pub const BUMP: i32 = 8;
    pub const WRITERS: i32 = 12;
    pub const INDEX: i32 = 16;
    /// An entry's: its key (a u64), the epoch it was completed in (0 while it is written) and its bytes (header and
    /// payload); its payload after.
    pub const KEY: i32 = 0;
    pub const READY: i32 = 8;
    pub const LEN: i32 = 12;
    pub const PAYLOAD: i32 = 16;
    /// What an open lookup (`cache_lookup` with no fill) found, in its result's low bits (an entry is `ALIGN`-aligned).
    pub const FOUND: i64 = 0;
    /// An entry of the size asked taken, being written: the caller writes its payload, then `cache_done`.
    pub const TAKEN: i64 = 1;
    /// None kept, none taken (a size of 0 asked, past the most, or no room): the dead entry.
    pub const NOT_KEPT: i64 = 2;
    /// Another thread writes the key's entry: the dead entry; read again after that writer's pass.
    pub const PENDING: i64 = 3;
    /// An entry's alignment in its arena.
    pub const ALIGN: usize = 64;
    /// A generation's stamp while the thread that turned it clears it (a spare whose writers were not yet done is
    /// stamped 0 and cleared by a later full head).
    pub const CLEARING: u32 = u32::MAX;
    /// An entry's completion while a writer of that epoch writes it (the epoch's bit 31 set).
    pub const WRITING: u32 = 1 << 31;
    /// A lookup's probes of a generation's index, its tries, and its waits for an entry another thread writes.
    pub const PROBES: u32 = 16;
    pub const TRIES: u32 = 4;
    pub const SPIN: u32 = 1 << 16;
    /// An index slot's u32: its key's tag (16 bits, never 0) above its entry's number + 1 (0 while its writer has
    /// claimed the slot and not yet an entry), so a generation holds at most `NUMBER` entries. A number with no tag
    /// is an entry given back (not filled): its slot no key's.
    pub const TAG_SHIFT: u32 = 16;
    pub const NUMBER: u32 = (1 << TAG_SHIFT) - 1;
    /// Index slots a generation at most: `Spec::new`'s for the most entries. A slot's index is masked by it too, on
    /// every backend, so the offset of a slot's compare-and-swap has a bound the compiler sees. On the M3 Max's GPU a
    /// swap at an index masked only by the header's count did not act on the slot: two threads both won one
    /// (decision 0540).
    pub const SLOTS_MAX: u32 = (2 * NUMBER).next_power_of_two();
    /// The room past the dead entry: an entry's masked loads reach at most an entry and a word past it.
    pub const SLACK: usize = 256;
    /// A guard after the slack, of `GUARD_BYTE`s: no read or write of the cache reaches it (decision 0463), and
    /// `Spec::check` finds it as `init` wrote it, else a writer missed its own memory.
    pub const GUARD: usize = 256;
    pub const GUARD_BYTE: u8 = 0xA5;

    /// A cache's shape.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Spec {
        /// Generations, 3 or more (one is the spare).
        pub gens: u32,
        /// The most entries a generation holds, and its arena's bytes.
        pub entries: u32,
        pub arena: u32,
        /// The most bytes an entry takes (a multiple of `ALIGN`).
        pub max: u32,
        /// Index slots a generation, a power of two of at least twice the entries.
        pub slots: u32,
    }

    impl Spec {
        /// `entries` entries of `entry_bytes` (rounded up to a power of two) a generation: an arena of them, the
        /// smallest index for them.
        pub fn new(gens: u32, entries: u32, entry_bytes: usize) -> Spec {
            let max = entry_bytes.next_power_of_two().max(ALIGN);
            let entries = entries.clamp(1, NUMBER - 1);
            Spec::arena(gens, entries, entries as usize * max, max)
        }
        /// At most `entries` entries a generation in an arena of `arena` bytes, each of at most `max` bytes.
        pub fn arena(gens: u32, entries: u32, arena: usize, max: usize) -> Spec {
            let max = max.next_multiple_of(ALIGN);
            let entries = entries.clamp(1, NUMBER - 1);
            let arena = u32::try_from(arena.max(max).next_multiple_of(ALIGN)).unwrap_or(u32::MAX / ALIGN as u32 * ALIGN as u32);
            Spec { gens: gens.max(3), entries, arena, max: u32::try_from(max).unwrap_or(u32::MAX), slots: (2 * entries).next_power_of_two().max(8) }
        }
        /// A cache for `blocks` blocks of at most `entry` bytes decoded, in at most `budget` bytes (decision 0353
        /// step 4b): three generations, each of four times the blocks (64 at least) where the budget allows, else
        /// as many as it allows. The room past the blocks is the head's: a block promoted from the oldest takes a
        /// second entry (with one entry a block, the device test's batch of five blocks turned 25 times in a pass
        /// and 8 reads found no room).
        pub fn sized(blocks: usize, entry: usize, budget: usize) -> Spec {
            let gens = 3;
            let want = (4 * blocks).max(64);
            let whole = Spec::new(gens, u32::try_from(want).unwrap_or(u32::MAX), entry);
            let fits = (budget / gens as usize).saturating_sub(whole.first_entry()) / whole.entry_bytes();
            Spec::new(gens, u32::try_from(want.min(fits).max(1)).unwrap_or(u32::MAX), entry)
        }
        /// `sized` within the run's budget for a batch's cache (`RERAIL_ZCACHE_MB`, else 48 MB: an eighth of a
        /// chunk's): the views' directory's and the residency table's.
        pub fn configured(blocks: usize, entry: usize) -> Spec {
            let mb = std::env::var("RERAIL_ZCACHE_MB").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(48);
            Spec::sized(blocks, entry, mb << 20)
        }
        /// The most bytes an entry takes.
        pub fn entry_bytes(&self) -> usize {
            self.max as usize
        }
        /// Where a generation's entries' offsets start, and its arena.
        pub fn offsets(&self) -> usize {
            INDEX as usize + 4 * self.slots as usize
        }
        pub fn first_entry(&self) -> usize {
            (self.offsets() + 4 * self.entries as usize).next_multiple_of(ALIGN)
        }
        pub fn gen_stride(&self) -> usize {
            self.first_entry() + self.arena as usize
        }
        pub fn dead(&self) -> usize {
            HEAD + self.gens as usize * self.gen_stride()
        }
        pub fn bytes(&self) -> usize {
            self.dead() + self.entry_bytes() + SLACK + GUARD
        }

        /// The cache in `buf` checked as `init` made it (decision 0463): its shape's words, from which every
        /// address its reads take is made, and its guard. A cache whose threads are done (or a sample while they
        /// run). `Err` says what was overwritten: a write that missed its own memory, never one of the cache's.
        pub fn check(buf: &[u8]) -> Result<Spec, String> {
            let get = |at: i32| buf.get(at as usize..at as usize + 4).map(|b| u32::from_le_bytes(b.try_into().expect("4 bytes")));
            let word = |at: i32| get(at).ok_or_else(|| format!("a cache of {} bytes, shorter than its header", buf.len()));
            let (stride, first) = (word(GEN_STRIDE)? as usize, word(FIRST_ENTRY)? as usize);
            let max = word(MAX)?;
            let mut spec = Spec { gens: word(GENS)?, entries: word(ENTRIES)?, arena: 0, max, slots: word(SLOTS)? };
            spec.arena = u32::try_from(stride.saturating_sub(first)).unwrap_or(0);
            if spec.gens < 3 || max == 0 || !(max as usize).is_multiple_of(ALIGN) || spec.arena < max || !spec.slots.is_power_of_two() || spec.entries == 0 || spec.entries >= NUMBER || spec.slots < 2 * spec.entries || spec.slots > SLOTS_MAX {
                return Err(format!("a cache's shape overwritten: {spec:?}"));
            }
            let stated = [(GEN_STRIDE, spec.gen_stride()), (FIRST_ENTRY, spec.first_entry()), (DEAD, spec.dead())];
            if let Some((at, want)) = stated.into_iter().find(|&(at, want)| word(at).ok().map(|v| v as usize) != Some(want)) {
                return Err(format!("a cache's word at {at} overwritten: {:?}, not {want}", get(at)));
            }
            let guard = buf.get(spec.bytes() - GUARD..spec.bytes()).ok_or_else(|| format!("a cache of {} bytes for {spec:?}", buf.len()))?;
            if let Some(k) = guard.iter().position(|&b| b != GUARD_BYTE) {
                return Err(format!("a cache's guard overwritten at byte {k} of {GUARD} (a write past its slack)"));
            }
            Ok(spec)
        }

        /// `buf` (`bytes()` long, 8-aligned) made an empty cache: its header, each generation stamped (the live
        /// ones at the first epoch, the spare at the next), nothing taken.
        pub fn init(&self, buf: &mut [u8]) -> Result<(), String> {
            if buf.len() >= self.bytes() {
                buf[..self.bytes()].fill(0);
            }
            self.init_zeroed(buf)
        }

        /// `init` of a `buf` whose bytes are zero already (fresh anonymous memory): only the header, the stamps and
        /// the guard written, so the pages of entries never taken are never touched (decision 0478 step 2d).
        pub fn init_zeroed(&self, buf: &mut [u8]) -> Result<(), String> {
            if buf.len() < self.bytes() || !self.slots.is_power_of_two() || self.slots > SLOTS_MAX || self.gens < 3 {
                return Err(format!("a cache of {} bytes for {self:?}", buf.len()));
            }
            let word = |v: usize| u32::try_from(v).map_err(|_| format!("a cache past 4 GiB: {self:?}"));
            let mut put = |at: usize, v: u32| buf[at..at + 4].copy_from_slice(&v.to_le_bytes());
            let epoch = self.gens;
            put(EPOCH as usize, epoch);
            put(GENS as usize, self.gens);
            put(ENTRIES as usize, self.entries);
            put(MAX as usize, self.max);
            put(SLOTS as usize, self.slots);
            put(GEN_STRIDE as usize, word(self.gen_stride())?);
            put(FIRST_ENTRY as usize, word(self.first_entry())?);
            put(DEAD as usize, word(self.dead())?);
            put(FIRST as usize, epoch);
            for k in 0..self.gens {
                // Live at `epoch - k` for k < gens - 1; the spare at `epoch + 1`.
                let stamp = if k + 1 < self.gens { epoch - k } else { epoch + 1 };
                put(HEAD + (stamp % self.gens) as usize * self.gen_stride() + STAMP as usize, stamp);
            }
            buf[self.bytes() - GUARD..self.bytes()].fill(GUARD_BYTE);
            Ok(())
        }
    }

    /// The cache in `buf` (`init` made it) marked as one that holds text tests' verdicts (`VERDICTS`).
    pub fn holds_verdicts(buf: &mut [u8]) {
        buf[VERDICTS as usize..VERDICTS as usize + 4].copy_from_slice(&1u32.to_le_bytes());
    }

    /// A batch begins to read the cache at `cache` (its first byte), kept from an earlier one: a hit on an entry
    /// older than now is carried (`FIRST`). Its counts go on from the earlier batch's.
    ///
    /// # Safety
    /// `cache` is a live cache (`Spec::init`).
    pub unsafe fn begin(cache: *mut u8) {
        use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
        // SAFETY: the header's words, which the caller vouches for.
        let word = |at: i32| unsafe { &*cache.add(at as usize).cast::<AtomicU32>() };
        word(FIRST).store(word(EPOCH).load(SeqCst), SeqCst);
    }

    /// A cache's counts, read from its header (`cache` the cache's first byte): after the threads that use it are
    /// done, or as a sample while they run. The sampled ones as counted, one of 16 (`SAMPLED`).
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct Counts {
        /// Blocks decoded: lookups that took an entry of their own.
        pub misses: u32,
        pub promoted: u32,
        pub rotated: u32,
        pub failed: u32,
        /// Sampled: lookups, hits on a complete entry, and of those, hits carried from an earlier batch.
        pub lookups: u32,
        pub hits: u32,
        pub carried: u32,
        /// Lookups that waited for an entry being written, and blocks decoded twice (a wait run out).
        pub waited: u32,
        pub duplicates: u32,
        /// The bytes the misses' entries took.
        pub bytes: u64,
    }

    impl Counts {
        /// The counts of the cache `buf` (a whole cache), checked first (`Spec::check`): a cache found overwritten
        /// panics, naming what was (decision 0463): memory a writer missed is no state to go on from.
        pub fn checked(buf: &[u8]) -> Counts {
            if let Err(e) = Spec::check(buf) {
                panic!("a 16z block cache (decision 0463): {e}");
            }
            // SAFETY: a cache's header, checked just now, in `buf`.
            unsafe { Counts::read(buf.as_ptr()) }
        }

        /// # Safety
        /// `cache` is a cache's first byte (a `Spec::init`ed buffer), readable for its header.
        pub unsafe fn read(cache: *const u8) -> Counts {
            // SAFETY: the header's words, 4-aligned in a buffer the caller vouches for.
            let word = |at: i32| unsafe { (*cache.add(at as usize).cast::<std::sync::atomic::AtomicU32>()).load(std::sync::atomic::Ordering::Relaxed) };
            Counts {
                misses: word(MISSES),
                promoted: word(PROMOTED),
                rotated: word(ROTATED),
                failed: word(FAILED),
                lookups: word(LOOKUPS),
                hits: word(HITS),
                carried: word(CARRIED),
                waited: word(WAITED),
                duplicates: word(DUPLICATES),
                bytes: u64::from(word(BYTES + 4)) << 32 | u64::from(word(BYTES)),
            }
        }
        /// What was counted since `before` (an earlier read of the same cache): a batch's own counts, where it
        /// reads a cache kept from another (`begin`).
        pub fn since(&self, before: &Counts) -> Counts {
            Counts {
                misses: self.misses.wrapping_sub(before.misses),
                promoted: self.promoted.wrapping_sub(before.promoted),
                rotated: self.rotated.wrapping_sub(before.rotated),
                failed: self.failed.wrapping_sub(before.failed),
                lookups: self.lookups.wrapping_sub(before.lookups),
                hits: self.hits.wrapping_sub(before.hits),
                carried: self.carried.wrapping_sub(before.carried),
                waited: self.waited.wrapping_sub(before.waited),
                duplicates: self.duplicates.wrapping_sub(before.duplicates),
                bytes: self.bytes.wrapping_sub(before.bytes),
            }
        }
        /// Each count by its name in the profile (`zcache.*`): the sampled ones scaled to all lookups (`SAMPLED`
        /// times), the bytes in KiB, and the hit rate in thousandths (`hit_ratio`).
        pub fn named(&self) -> [(&'static str, u64); 11] {
            let all = |n: u32| u64::from(n) * u64::from(SAMPLED);
            [
                ("zcache.misses", self.misses.into()),
                ("zcache.decoded_kb", self.bytes >> 10),
                ("zcache.duplicates", self.duplicates.into()),
                ("zcache.failed", self.failed.into()),
                ("zcache.waited", self.waited.into()),
                ("zcache.promoted", self.promoted.into()),
                ("zcache.rotated", self.rotated.into()),
                ("zcache.lookups", all(self.lookups)),
                ("zcache.hits", all(self.hits)),
                ("zcache.carried", all(self.carried)),
                ("zcache.hit_permille", (self.hit_ratio() * 1000.0).round() as u64),
            ]
        }
        /// Lookups that found their block, complete or waited for, of all lookups: the sampled hits scaled, with the
        /// waits, over the sampled lookups scaled (the exact counts where no lookup was sampled).
        pub fn hit_ratio(&self) -> f64 {
            let found = f64::from(self.hits) * f64::from(SAMPLED) + f64::from(self.waited);
            let all = (f64::from(self.lookups) * f64::from(SAMPLED)).max(found + f64::from(self.misses) + f64::from(self.failed));
            found / all.max(1.0)
        }
    }
}


/// A field's byte offset in a view.
pub mod at {
    use super::TapeView;
    use std::mem::offset_of;
    pub const NODES: i32 = offset_of!(TapeView, nodes) as i32;
    pub const FORMAT: i32 = offset_of!(TapeView, format) as i32;
    pub const WIDTHS: i32 = offset_of!(TapeView, widths) as i32;
    pub const COLUMNS: i32 = offset_of!(TapeView, columns) as i32;
    pub const STRIDE: i32 = offset_of!(TapeView, stride) as i32;
    pub const SIDE: i32 = offset_of!(TapeView, side) as i32;
    pub const PARTS: i32 = offset_of!(TapeView, parts) as i32;
    pub const CUT: i32 = offset_of!(TapeView, cut) as i32;
    pub const PER: i32 = offset_of!(TapeView, per) as i32;
    pub const LINES: i32 = offset_of!(TapeView, lines) as i32;
    pub const LINE_COUNT: i32 = offset_of!(TapeView, line_count) as i32;
    pub const SOURCE_LEN: i32 = offset_of!(TapeView, source_len) as i32;
    pub const PRESENCE: i32 = offset_of!(TapeView, presence) as i32;
    pub const CELLS: i32 = offset_of!(TapeView, cells) as i32;
    pub const TAPE_LEN: i32 = offset_of!(TapeView, tape_len) as i32;
}

#[cfg(test)]
mod ukl_tests {
    /// The UKL lists every field: their words add up to the view's.
    #[test]
    fn the_views_ukl_names_every_word() {
        let msl = super::ukl();
        let words: usize = msl
            .lines()
            .filter_map(|l| l.trim().strip_prefix("uint32_t "))
            .map(|f| f.trim_end_matches(';').split_once('[').map_or(1, |(_, n)| n.trim_end_matches(']').parse::<usize>().unwrap()))
            .sum();
        assert_eq!(4 * words, std::mem::size_of::<super::TapeView>(), "{msl}");
    }
}

/// The auxiliary index's numbers `tape_place` (`reads`) reads by: `aux_index::Kind`'s and `aux_index::K`, which the tape crate
/// holds equal to these (it depends on this crate, not this on it).
pub mod aux {
    /// SIBLINGS' kind and version: every 8th named child.
    pub const SIBLINGS: u16 = 4;
    pub const SIBLINGS_VERSION: u16 = 2;
    /// NAMED's kind and version.
    pub const NAMED: u16 = 7;
    pub const NAMED_VERSION: u16 = 1;
    /// COMMENTS' kind and version: the comment codes, and the comments before each SIBLINGS entry.
    pub const COMMENTS: u16 = 8;
    pub const COMMENTS_VERSION: u16 = 1;
    /// Every `K`-th named child is in SIBLINGS.
    pub const K: u32 = 8;
}

