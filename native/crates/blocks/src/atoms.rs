//! An atoms block (decision 0401): a run of consecutive atoms, the strings every id names, with everything a reader
//! needs nested inside: each atom's end in the strings, its hash, and an open-addressing table from hash to id. A
//! store keeps its atoms as a chain of these in files beside it, mapped by every process that opens it: a lookup
//! probes the table and compares the string where it lies, and no stored atom is ever copied onto a heap.
//!
//! One process appends (the store's atoms lease holder, `AtomsW`); any number read (`AtomsV`), each up to an end it
//! is told: the end the store's last commit reached. A slot or string past that end may be one being written, or a
//! crashed writer's, and is never read. The regions are fixed when the block is made (its file is sparse, so room
//! not yet written takes no disk): `ends`, `hashes` and `table` first, `strings` last, so that a frozen block gives
//! back the strings' unwritten tail by truncation.
//!
//! The order of an append makes a reader that sees a slot see its atom: the string, its end and its hash are written,
//! then the slot (a release store), then the count. A reader loads a slot with acquire.

use crate::block::{Block, FROZEN, Flush, PAGE, kind};
use rerail_delta_core::flat::RelSpan;
use crate::structure;
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering::*, fence};

structure! {
    /// An atoms block's root.
    pub struct AtomsRoot {
        /// The first id it holds.
        pub first: u64,
        /// Its maker's tag for it, which the store's row of it records too: a block not the row's (a store copied
        /// without its blocks, or a stale file at its path) is refused, not read.
        pub tag: u64,
        /// How many atoms, and string bytes, it has room for.
        pub cap: u64,
        pub bytes_cap: u64,
        /// How many atoms it holds, and their bytes: written by its one writer as it appends. A reader trusts only
        /// the end it is told.
        pub count: AtomicU64,
        pub bytes_len: AtomicU64,
        /// The table's slots less one (a power of two less one).
        pub mask: u64,
        /// Slots taken: each append's, and those a crashed writer's appends left (passed over by every reader, and
        /// never cleared, since a reader may be probing past them). An append refuses at three quarters.
        pub placed: AtomicU64,
        /// Each atom's end in `strings`.
        pub ends: RelSpan<u64>,
        /// Each atom's string's hash, as the store computes it.
        pub hashes: RelSpan<u64>,
        /// The slots: a hash's high half, then the id plus one (`0` is empty).
        pub table: RelSpan<AtomicU64>,
        pub strings: RelSpan<u8>,
    }
}

/// An atoms structure laid out in an open block another made (a directory's block, decision 0736 B5), its root set
/// as the block's: the block must reserve `atoms_bytes(cap, bytes_cap)` past what it holds. Its one writer is then the
/// operation that holds the block to write (`append_in`), and its readers read it where it lies (`find_in`, `name_in`).
pub fn lay_out_in(block: &Block, first: u32, cap: u32, bytes_cap: u64) {
    AtomsW::lay_out(block, first, 0, cap, bytes_cap);
}

/// The bytes an atoms structure of `cap` atoms and `bytes_cap` string bytes takes.
pub fn atoms_bytes(cap: u32, bytes_cap: u64) -> usize {
    AtomsW::need(cap, bytes_cap)
}

/// The atoms root of a block, from its bytes where they lie (a pinned slot's: the block's own mapping).
fn root_in(bytes: &[u8]) -> &AtomsRoot {
    let at = crate::gens::word::<u64>(bytes, std::mem::offset_of!(crate::block::Header, root)) as usize;
    let end = at.checked_add(size_of::<AtomsRoot>());
    assert!(
        at >= size_of::<crate::block::Header>()
            && end.is_some_and(|e| e <= bytes.len())
            && (bytes.as_ptr() as usize + at).is_multiple_of(align_of::<AtomsRoot>()),
        "a block holding atoms (`lay_out_in`)"
    );
    // SAFETY: the root `lay_out_in` set, inside the block's bytes, aligned, which are its mapping: its spans'
    // self-relative offsets reach the block's regions.
    unsafe { &*(bytes.as_ptr().add(at) as *const AtomsRoot) }
}

/// The id of `s` (its hash `h`) in the atoms block `bytes`, if it has one.
pub fn find_in(bytes: &[u8], s: &str, h: u64) -> Option<u32> {
    let r = root_in(bytes);
    let raw = Raw::of_in(bytes, r);
    raw.find(s, h, raw.first.saturating_add(r.count.load(Acquire) as u32))
}

/// The id of the string whose hash is `h` and which `eq` accepts, in the atoms block `bytes` (`find_in` for a string
/// read as it streams, compared where the atom lies).
pub fn find_in_by(bytes: &[u8], h: u64, eq: impl Fn(&str) -> bool) -> Option<u32> {
    let r = root_in(bytes);
    let raw = Raw::of_in(bytes, r);
    raw.find_by(h, eq, raw.first.saturating_add(r.count.load(Acquire) as u32))
}

/// The string of `id` in the atoms block `bytes`.
pub fn name_in(bytes: &[u8], id: u32) -> Option<&str> {
    let r = root_in(bytes);
    let raw = Raw::of_in(bytes, r);
    let s: *const str = raw.str(id, raw.first.saturating_add(r.count.load(Acquire) as u32))?;
    // SAFETY: the string lies in the block `bytes` is, which outlives this borrow of it.
    Some(unsafe { &*s })
}

/// How many atoms the block `bytes` holds.
pub fn count_in(bytes: &[u8]) -> u32 {
    root_in(bytes).count.load(Acquire) as u32
}

/// An atoms block read by ranges: each read brings the bytes `at..at + len` of the block (a host read of a block a
/// device may hold the latest of) and gives them where they lie in the block's own bytes. A lookup reads its root,
/// the slots it probes, and the strings it compares, and no more of the block (AD-003: a host read moves only the
/// bytes it reads).
pub struct Ranged<R> {
    read: R,
    /// Its root's fields, and its regions' offsets in the block.
    first: u32,
    count: u32,
    mask: u64,
    ends: usize,
    table: usize,
    strings: usize,
}

impl<P: AsRef<[u8]>, R: FnMut(usize, usize) -> Result<P, String>> Ranged<R> {
    /// The atoms block that `read` reads: its root read.
    pub fn of(mut read: R) -> Result<Ranged<R>, String> {
        let at = word_of(&read(std::mem::offset_of!(crate::block::Header, root), 8)?)? as usize;
        if at < size_of::<crate::block::Header>() {
            return Err("a block holding no atoms (`lay_out_in`)".into());
        }
        let p = read(at, size_of::<AtomsRoot>())?;
        let bytes = p.as_ref();
        if bytes.len() < size_of::<AtomsRoot>() || !(bytes.as_ptr() as usize).is_multiple_of(align_of::<AtomsRoot>()) {
            return Err("corrupt atoms root slice".into());
        }
        // SAFETY: the root's bytes, read where they lie in the block: its spans' self-relative offsets resolve to the
        // block's regions, whose offsets are taken here, and nothing is read through them.
        let r = unsafe { &*(bytes.as_ptr() as *const AtomsRoot) };
        let base = (bytes.as_ptr() as usize).wrapping_sub(at);
        let off = |p: usize| p.wrapping_sub(base);
        let (first, count, mask) = (r.first as u32, r.count.load(Acquire) as u32, r.mask);
        if !crate::TRUST_MAPPED {
            let slots = mask.checked_add(1).ok_or_else(|| "corrupt atoms table mask".to_string())?;
            if !slots.is_power_of_two() || slots as usize > r.table.len() {
                return Err("corrupt atoms table mask".into());
            }
        }
        let (ends, table, strings) = (off(r.ends.as_ptr() as usize), off(r.table.as_ptr() as usize), off(r.strings.as_ptr() as usize));
        drop(p);
        Ok(Ranged { read, first, count, mask, ends, table, strings })
    }

    /// How many atoms it holds.
    pub fn count(&self) -> u32 {
        self.count
    }

    /// The string of `id`, as `name_in`.
    pub fn name(&mut self, id: u32) -> Result<Option<String>, String> {
        let end = self.first.saturating_add(self.count);
        if id < self.first || id >= end {
            return Ok(None);
        }
        let i = (id - self.first) as usize;
        let (start, stop) = self.span(i)?;
        if stop < start {
            return Err(format!("corrupt atom {id} span: {start}..{stop}"));
        }
        let at = self.strings.checked_add(start).ok_or_else(|| "corrupt atom string offset".to_string())?;
        let p = (self.read)(at, stop - start)?;
        Ok(Some(String::from_utf8_lossy(p.as_ref()).into_owned()))
    }

    /// The id of `s`, whose hash is `h`, as `find_in`: the slots probed and the strings compared, each read alone.
    pub fn find(&mut self, s: &str, h: u64) -> Result<Option<u32>, String> {
        let tag = h & 0xFFFF_FFFF_0000_0000;
        let end = self.first.saturating_add(self.count);
        let max_steps = self.mask.saturating_add(1);
        let mut i = h & self.mask;
        let mut steps = 0u64;
        loop {
            if !crate::TRUST_MAPPED {
                if steps >= max_steps {
                    return Err("corrupt atoms table: probe exceeded table size".into());
                }
                steps += 1;
            }
            let slot_at = (i as usize)
                .checked_mul(8)
                .and_then(|o| self.table.checked_add(o))
                .ok_or_else(|| "corrupt atoms table offset".to_string())?;
            let v = word_of(&(self.read)(slot_at, 8)?)?;
            if v == 0 {
                return Ok(None);
            }
            if v & 0xFFFF_FFFF_0000_0000 == tag {
                let id = (v as u32).wrapping_sub(1);
                if id >= self.first && id < end {
                    let (start, stop) = self.span((id - self.first) as usize)?;
                    if stop < start {
                        return Err(format!("corrupt atom {id} span: {start}..{stop}"));
                    }
                    if stop - start == s.len() {
                        if s.is_empty() {
                            return Ok(Some(id));
                        }
                        let at = self.strings.checked_add(start).ok_or_else(|| "corrupt atom string offset".to_string())?;
                        if (self.read)(at, s.len())?.as_ref() == s.as_bytes() {
                            return Ok(Some(id));
                        }
                    }
                }
            }
            i = (i + 1) & self.mask;
        }
    }

    /// The `i`th atom's string's start and end in `strings`.
    fn span(&mut self, i: usize) -> Result<(usize, usize), String> {
        if i == 0 {
            return Ok((0, word_of(&(self.read)(self.ends, 8)?)? as usize));
        }
        let off = (i - 1)
            .checked_mul(8)
            .and_then(|o| self.ends.checked_add(o))
            .ok_or_else(|| "corrupt atoms ends offset".to_string())?;
        let p = (self.read)(off, 16)?;
        let b = p.as_ref();
        if b.len() < 16 {
            return Err("short atoms ends read".into());
        }
        Ok((word_of(&&b[..8])? as usize, word_of(&&b[8..16])? as usize))
    }
}

/// The little-endian word of a read's 8 bytes.
fn word_of(p: &impl AsRef<[u8]>) -> Result<u64, String> {
    let b = p.as_ref();
    if b.len() < 8 {
        return Err("short atoms word read".into());
    }
    Ok(u64::from_le_bytes(b[..8].try_into().expect("a word")))
}

/// Appends `s` (its hash `h`) to the atoms block `bytes`, held to write by its one writer: its id, or `None` when the
/// block is full. As `AtomsW::append`.
pub fn append_in(bytes: &mut [u8], s: &str, h: u64) -> Option<u32> {
    let r = root_in(bytes);
    AtomsW::append_raw(r, &Raw::of_in(bytes, r), s, h)
}

/// Appends a string of `len` bytes (its hash `h`), which `fill` writes where the atom lies, as UTF-8, to the atoms
/// block `bytes` (`append_in` for a string read as it streams): its id, or `None` when the block is full.
pub fn append_in_by(bytes: &mut [u8], len: usize, h: u64, fill: impl FnOnce(&mut [u8])) -> Option<u32> {
    let r = root_in(bytes);
    AtomsW::append_raw_by(r, &Raw::of_in(bytes, r), len, h, fill)
}

/// What reads a run of atoms, wherever it lies: one block, or a store's chain of them.
pub trait AtomRead {
    /// The ids it holds: from its first to the end it reads up to.
    fn ids(&self) -> std::ops::Range<u32>;
    fn str(&self, id: u32) -> Option<&str>;
    fn hash(&self, id: u32) -> Option<u64>;
    /// The id of `s`, whose hash is `h`, if it holds one below `ids().end`.
    fn find(&self, s: &str, h: u64) -> Option<u32>;
}

/// A block's regions as addresses, resolved once from its root.
#[derive(Clone, Copy)]
struct Raw {
    /// Its root (`AtomsRoot`), which a directory's entry names by reference.
    root: *const u8,
    first: u32,
    cap: u32,
    bytes_cap: u64,
    mask: u64,
    ends: *const u64,
    ends_len: usize,
    hashes: *const u64,
    hashes_len: usize,
    table: *const AtomicU64,
    table_len: usize,
    strings: *const u8,
    strings_len: usize,
}

// SAFETY: the addresses are of a mapping its owner keeps alive; reads are of committed atoms only, and slots are
// atomics.
unsafe impl Send for Raw {}
unsafe impl Sync for Raw {}

/// A slot's value: the hash's high half, then the id plus one.
fn slot(h: u64, id: u32) -> u64 {
    (h & 0xFFFF_FFFF_0000_0000) | u64::from(id + 1)
}

impl Raw {
    fn of(b: &Block) -> Raw {
        Raw::of_in(b.extent_bytes(), b.root())
    }

    fn of_in(base: &[u8], r: &AtomsRoot) -> Raw {
        if !crate::TRUST_MAPPED {
            let ends = r.ends.as_slice_in(base);
            let hashes = r.hashes.as_slice_in(base);
            let table = r.table.as_slice_in(base);
            let slots = (r.mask as usize).checked_add(1).expect("AtomsRoot mask overflow");
            assert!(
                slots.is_power_of_two() && slots <= table.len(),
                "AtomsRoot mask {} incompatible with table len {}",
                r.mask,
                table.len()
            );
            let cap = u32::try_from(r.cap).expect("AtomsRoot cap exceeds u32");
            assert!(
                (cap as usize) <= ends.len() && (cap as usize) <= hashes.len(),
                "AtomsRoot cap {cap} exceeds ends/hashes ({}/{})",
                ends.len(),
                hashes.len()
            );
            // Frozen atoms blocks truncate the unwritten tail of `strings` (`AtomsW::freeze`),
            // so `strings` must start inside `base` and its readable length is clipped to `base`'s end.
            let base_start = base.as_ptr() as usize;
            let base_end = base_start + base.len();
            let strings_ptr = r.strings.as_ptr();
            let strings_addr = strings_ptr as usize;
            assert!(
                strings_addr >= base_start && strings_addr <= base_end,
                "AtomsRoot strings pointer outside block extent"
            );
            let mapped_strings = base_end - strings_addr;
            let bytes_cap_usize = usize::try_from(r.bytes_cap).unwrap_or(usize::MAX);
            let strings_len = mapped_strings.min(r.strings.len()).min(bytes_cap_usize);
            return Raw {
                root: std::ptr::from_ref(r).cast(),
                first: r.first as u32,
                cap,
                bytes_cap: r.bytes_cap,
                mask: r.mask,
                ends: ends.as_ptr(),
                ends_len: ends.len(),
                hashes: hashes.as_ptr(),
                hashes_len: hashes.len(),
                table: table.as_ptr(),
                table_len: table.len(),
                strings: strings_ptr,
                strings_len,
            };
        }
        Raw {
            root: std::ptr::from_ref(r).cast(),
            first: r.first as u32,
            cap: r.cap as u32,
            bytes_cap: r.bytes_cap,
            mask: r.mask,
            ends: r.ends.as_ptr(),
            ends_len: r.ends.len(),
            hashes: r.hashes.as_ptr(),
            hashes_len: r.hashes.len(),
            table: r.table.as_ptr(),
            table_len: r.table.len(),
            strings: r.strings.as_ptr(),
            strings_len: r.strings.len(),
        }
    }

    /// The `i`th atom's string (`i` below the end read up to).
    fn str_at(&self, i: usize) -> &str {
        if !crate::TRUST_MAPPED {
            assert!(i < self.ends_len, "atom index {i} out of ends len {}", self.ends_len);
            // SAFETY: `i < self.ends_len`, and `ends` was validated against the block extent in `of_in`.
            let (start_u64, end_u64) = unsafe { (if i == 0 { 0 } else { *self.ends.add(i - 1) }, *self.ends.add(i)) };
            let start = usize::try_from(start_u64).expect("atom start offset overflow");
            let end = usize::try_from(end_u64).expect("atom end offset overflow");
            assert!(
                start <= end && end <= self.strings_len,
                "corrupt atom span {start}..{end} (strings_len {})",
                self.strings_len
            );
            // SAFETY: `start..end` lies strictly within `self.strings[..self.strings_len]`.
            let bytes = unsafe { std::slice::from_raw_parts(self.strings.add(start), end - start) };
            return std::str::from_utf8(bytes).expect("corrupt atoms UTF-8");
        }
        // SAFETY: `i` is below the count the caller read; each string was written whole, from a `&str`, before the
        // count covered it.
        unsafe {
            let start = if i == 0 { 0 } else { *self.ends.add(i - 1) as usize };
            let end = *self.ends.add(i) as usize;
            std::str::from_utf8_unchecked(std::slice::from_raw_parts(self.strings.add(start), end - start))
        }
    }

    fn str(&self, id: u32, end: u32) -> Option<&str> {
        (id >= self.first && id < end).then(|| self.str_at((id - self.first) as usize))
    }

    fn hash(&self, id: u32, end: u32) -> Option<u64> {
        if id < self.first || id >= end {
            return None;
        }
        let i = (id - self.first) as usize;
        if !crate::TRUST_MAPPED {
            assert!(i < self.hashes_len, "atom index {i} out of hashes len {}", self.hashes_len);
        }
        // SAFETY: below `hashes_len` (when `!TRUST_MAPPED`) and below the end read up to.
        Some(unsafe { *self.hashes.add(i) })
    }

    fn find(&self, s: &str, h: u64, end: u32) -> Option<u32> {
        self.find_by(h, |t| t == s, end)
    }

    fn find_by(&self, h: u64, eq: impl Fn(&str) -> bool, end: u32) -> Option<u32> {
        let tag = h & 0xFFFF_FFFF_0000_0000;
        let max_steps = self.table_len.min((self.mask as usize).saturating_add(1));
        let mut i = h & self.mask;
        let mut steps = 0usize;
        loop {
            if !crate::TRUST_MAPPED {
                if steps >= max_steps || (i as usize) >= self.table_len {
                    return None;
                }
                steps += 1;
            }
            // SAFETY: `i` is masked to the table's slots and checked against `self.table_len`.
            let v = unsafe { (*self.table.add(i as usize)).load(Acquire) };
            if v == 0 {
                return None;
            }
            if v & 0xFFFF_FFFF_0000_0000 == tag {
                let id = (v as u32).wrapping_sub(1);
                if id >= self.first && id < end && eq(self.str_at((id - self.first) as usize)) {
                    return Some(id);
                }
            }
            i = (i + 1) & self.mask;
        }
    }
}

/// The slots a block of `cap` atoms has: at least twice its atoms, a power of two.
fn slots(cap: u64) -> u64 {
    (cap * 2).next_power_of_two().max(16)
}

/// An open atoms block: its one writer. In a file, the store's atoms lease holder's; in anonymous memory, a process's
/// pending atoms (decision 0478 step 2a), never written to a file.
pub struct AtomsW {
    block: std::sync::Arc<Block>,
    raw: Raw,
    /// Where it writes back without a shared mapping (WASI): the block lives in memory there. `None` for a block in
    /// anonymous memory.
    #[cfg(not(any(unix, windows)))]
    file: Option<std::fs::File>,
    /// How its write-backs reach the disk (`sync`, decision 0481).
    flush: Flush,
}

// SAFETY: one writer appends, through `&mut self`; reads through `&self` are of what it wrote.
unsafe impl Send for AtomsW {}
unsafe impl Sync for AtomsW {}

impl AtomsW {
    /// A new block at `path` for ids from `first`, with room for `cap` atoms and `bytes_cap` bytes of strings.
    pub fn create(path: &Path, first: u32, tag: u64, cap: u32, bytes_cap: u64, flush: Flush) -> io::Result<AtomsW> {
        let need = Self::need(cap, bytes_cap);
        #[cfg(any(unix, windows))]
        let block = Block::file(path, kind::ATOMS, need)?;
        #[cfg(not(any(unix, windows)))]
        let block = Block::anon(kind::ATOMS, need);
        let w = AtomsW {
            raw: Self::lay_out(&block, first, tag, cap, bytes_cap),
            block: std::sync::Arc::new(block),
            #[cfg(not(any(unix, windows)))]
            file: Some(std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(true).open(path)?),
            flush,
        };
        w.sync()?;
        Ok(w)
    }

    /// A new block in anonymous memory for ids from `first`, with room for `cap` atoms and `bytes_cap` bytes of
    /// strings: a process's pending atoms (decision 0478 step 2a). Its pages are taken as atoms are appended.
    pub fn anon(first: u32, cap: u32, bytes_cap: u64) -> AtomsW {
        let block = Block::anon(kind::ATOMS, Self::need(cap, bytes_cap));
        AtomsW {
            raw: Self::lay_out(&block, first, 0, cap, bytes_cap),
            block: std::sync::Arc::new(block),
            #[cfg(not(any(unix, windows)))]
            file: None,
            // Never written to a file: nothing to wait for.
            flush: Flush::None,
        }
    }

    /// The bytes a block of `cap` atoms and `bytes_cap` string bytes reserves.
    fn need(cap: u32, bytes_cap: u64) -> usize {
        let cap64 = u64::from(cap.max(1));
        4 * PAGE + (cap64 * 16 + slots(cap64) * 8 + bytes_cap) as usize
    }

    /// `block`'s regions laid out for ids from `first`: its root, set as the block's.
    fn lay_out(block: &Block, first: u32, tag: u64, cap: u32, bytes_cap: u64) -> Raw {
        let cap64 = u64::from(cap.max(1));
        let n = slots(cap64);
        let root: *mut AtomsRoot = block.alloc_t(1);
        let ends: *mut u64 = block.alloc_t(cap64 as usize);
        let hashes: *mut u64 = block.alloc_t(cap64 as usize);
        let (table_at, table_fresh) = block.try_alloc_fresh(n as usize * size_of::<AtomicU64>(), 8).expect("an atoms table within its block's reservation");
        let table: *mut AtomicU64 = block.ptr(table_at);
        // Its slots empty: cleared where the block's memory may hold earlier bytes (fresh memory reads zero).
        // SAFETY: the table's bytes, just taken, this open block's alone.
        unsafe { block.zero_where_used(table_at, n as usize * size_of::<AtomicU64>(), table_fresh) };
        // The strings last, page-aligned: a frozen block truncates their unwritten tail.
        let strings: *mut u8 = block.ptr(block.alloc(bytes_cap as usize, PAGE));
        // SAFETY: every pointer is into this block, which is open and has no other writer.
        unsafe {
            let r = &mut *root;
            r.first = u64::from(first);
            r.tag = tag;
            r.cap = cap64;
            r.bytes_cap = bytes_cap;
            r.mask = n - 1;
            // Nothing held, nothing placed: written, never read from the memory as it was handed over.
            r.count = AtomicU64::new(0);
            r.bytes_len = AtomicU64::new(0);
            r.placed = AtomicU64::new(0);
            block.span(&r.ends, ends, cap64 as usize);
            block.span(&r.hashes, hashes, cap64 as usize);
            block.span(&r.table, table, n as usize);
            block.span(&r.strings, strings, bytes_cap as usize);
        }
        block.set_root(root);
        Raw::of(block)
    }

    /// The open block at `path`, for its next writer, which continues from `end` (the end the store's last commit
    /// reached, `resume`).
    pub fn reopen(path: &Path, end: u32, flush: Flush) -> io::Result<AtomsW> {
        let block = Block::map_file(path, kind::ATOMS, true)?;
        if block.header().state == FROZEN {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, format!("{}: frozen, not appended to", path.display())));
        }
        let raw = Raw::of(&block);
        let mut w = AtomsW {
            block: std::sync::Arc::new(block),
            raw,
            #[cfg(not(any(unix, windows)))]
            file: Some(std::fs::OpenOptions::new().read(true).write(true).open(path)?),
            flush,
        };
        w.resume(end)?;
        Ok(w)
    }

    /// Continues from `end`, the end the store's last commit reached in this block: what was appended past it (by a
    /// writer that crashed or rolled back before its commit) is taken back. Its slots stay, passed over by every
    /// reader until an atom of its id is appended again (a slot's string is compared, so a stale one never answers):
    /// clearing them would end a probe early for a reader that is probing past them now.
    pub fn resume(&mut self, end: u32) -> io::Result<()> {
        let r: &AtomsRoot = self.block.root();
        let held = r.count.load(Acquire);
        let first = u64::from(self.raw.first);
        if u64::from(end) < first || u64::from(end) > first + held {
            return Err(io::Error::new(io::ErrorKind::InvalidData, format!("the store's end {end} is not within a block's atoms {}..{}", first, first + held)));
        }
        let keep = u64::from(end) - first;
        // Always reconcile `bytes_len` with `ends[keep - 1]`, even when `keep == held`: a writer killed between
        // storing `bytes_len` and storing `count` in `append_raw_by` leaves `bytes_len` ahead of `ends[keep - 1]`,
        // which would otherwise shift the next appended string past `ends[keep - 1]` and corrupt its hash check.
        // SAFETY: `keep <= held`, so `keep - 1` is below the count held.
        let bytes = if keep == 0 { 0 } else { unsafe { *self.raw.ends.add(keep as usize - 1) } };
        if r.bytes_len.load(Acquire) != bytes {
            r.bytes_len.store(bytes, Release);
        }
        if keep < held {
            r.count.store(keep, Release);
        }
        Ok(())
    }

    /// Its first id, and the room it was made with (atoms, string bytes).
    pub fn first(&self) -> u32 {
        self.raw.first
    }
    pub fn tag(&self) -> u64 {
        self.block.root::<AtomsRoot>().tag
    }
    /// Whether it was frozen since this writer opened it (by another holder of its file): no more appends.
    pub fn frozen(&self) -> bool {
        // SAFETY: a read of the header's state, which a freeze writes once.
        unsafe { std::ptr::read_volatile(&self.block.header().state) == FROZEN }
    }
    pub fn cap(&self) -> u32 {
        self.raw.cap
    }
    pub fn bytes_cap(&self) -> u64 {
        self.raw.bytes_cap
    }

    fn place(raw: &Raw, h: u64, v: u64) {
        let max_steps = raw.table_len.min((raw.mask as usize).saturating_add(1));
        let mut i = h & raw.mask;
        let mut steps = 0usize;
        loop {
            if !crate::TRUST_MAPPED {
                assert!(steps < max_steps && (i as usize) < raw.table_len, "corrupt atoms table: full during place");
                steps += 1;
            }
            // SAFETY: masked to the slots and checked against `raw.table_len`.
            let s = unsafe { &*raw.table.add(i as usize) };
            if s.load(Relaxed) == 0 {
                s.store(v, Release);
                return;
            }
            i = (i + 1) & raw.mask;
        }
    }

    /// Appends `s` (its hash `h`): its id, or `None` when the block is full (the caller starts the next).
    pub fn append(&mut self, s: &str, h: u64) -> Option<u32> {
        let raw = self.raw;
        Self::append_raw(self.block.root(), &raw, s, h)
    }

    fn append_raw(r: &AtomsRoot, raw: &Raw, s: &str, h: u64) -> Option<u32> {
        Self::append_raw_by(r, raw, s.len(), h, |to| to.copy_from_slice(s.as_bytes()))
    }

    /// `append_raw` of a string `fill` writes, `len` bytes of UTF-8, where the atom lies.
    fn append_raw_by(r: &AtomsRoot, raw: &Raw, len: usize, h: u64, fill: impl FnOnce(&mut [u8])) -> Option<u32> {
        let n = r.count.load(Relaxed);
        let at = r.bytes_len.load(Relaxed);
        let end = at.checked_add(len as u64)?;
        let cap_limit = u64::from(raw.cap).min(raw.ends_len.min(raw.hashes_len) as u64);
        let bytes_limit = raw.bytes_cap.min(raw.strings_len as u64);
        let placed_limit = (raw.mask.saturating_add(1) / 4).saturating_mul(3);
        if n >= cap_limit || end > bytes_limit || r.placed.load(Relaxed) >= placed_limit {
            return None;
        }
        let id = raw.first.checked_add(n as u32)?;
        // SAFETY: within the regions' room, checked above; this writer is the block's only one, and no reader reads
        // past the end it is told, which this atom is not below yet.
        unsafe {
            let to = std::slice::from_raw_parts_mut(raw.strings.add(at as usize) as *mut u8, len);
            fill(to);
            assert!(std::str::from_utf8(to).is_ok(), "an atom's bytes are UTF-8");
            *(raw.ends.add(n as usize) as *mut u64) = end;
            *(raw.hashes.add(n as usize) as *mut u64) = h;
        }
        fence(Release);
        r.placed.fetch_add(1, Relaxed);
        Self::place(raw, h, slot(h, id));
        r.bytes_len.store(end, Release);
        r.count.store(n + 1, Release);
        Some(id)
    }

    /// The bytes its block has written (its pages taken).
    pub fn used(&self) -> usize {
        self.block.used()
    }

    /// The string bytes of ids `from..to` (within its atoms appended).
    pub fn bytes_of(&self, from: u32, to: u32) -> u64 {
        let end = self.end();
        let (from, to) = (from.clamp(self.raw.first, end), to.clamp(self.raw.first, end));
        if from >= to {
            return 0;
        }
        let at = |id: u32| {
            let i = (id - self.raw.first) as usize;
            // SAFETY: `i` is below the count appended.
            if i == 0 { 0 } else { unsafe { *self.raw.ends.add(i - 1) } }
        };
        at(to) - at(from)
    }

    /// Its block's memory: its first byte and its reservation's end.
    pub fn region(&self) -> (usize, usize) {
        (self.block.base_ptr() as usize, self.block.base_ptr() as usize + self.block.reserved())
    }

    /// One past the last id appended.
    pub fn end(&self) -> u32 {
        self.raw.first + self.block.root::<AtomsRoot>().count.load(Acquire) as u32
    }

    /// Every append so far written back for the commit that names them, as its `Flush` says (decision 0481): with
    /// `Synced`, on the disk (the dirty pages written back, then the file flushed: a barrier on macOS, `fdatasync`
    /// elsewhere); otherwise the OS's to write. Without shared mappings, the block's bytes are written to its file.
    pub fn sync(&self) -> io::Result<()> {
        #[cfg(any(unix, windows))]
        return self.block.sync_mapped(self.flush);
        #[cfg(not(any(unix, windows)))]
        {
            use std::io::{Seek, Write};
            let Some(mut f) = self.file.as_ref() else { return Ok(()) };
            f.seek(io::SeekFrom::Start(0))?;
            let bytes = self.block.bytes(0, self.block.used());
            // The kernel reads and writes a reservation's pages without faulting them in (Windows: `crate::windows`).
            crate::mem::commit(bytes.as_ptr().cast_mut(), bytes.len())?;
            f.write_all(bytes)?;
            if self.flush.waits() { f.sync_data() } else { Ok(()) }
        }
    }

    /// Freezes the block: no more appends. Its strings' unwritten tail is given back (the file truncated), and its
    /// header says frozen, with its length.
    pub fn freeze(self) -> io::Result<()> {
        let r: &AtomsRoot = self.block.root();
        let strings_at = self.block.offset_of(self.raw.strings);
        let len = (strings_at as u64 + r.bytes_len.load(Acquire)).div_ceil(PAGE as u64) * PAGE as u64;
        // SAFETY: the block is open and this is its one writer.
        unsafe {
            let h = self.block.header_mut();
            h.length = len;
            fence(Release);
            std::ptr::write_volatile(&mut h.state, FROZEN);
        }
        self.sync()?;
        // The file cut once this writer's view is gone: Windows cuts no file a view maps (`block::cut`).
        #[cfg(any(unix, windows))]
        if let Some(f) = self.block.mapped_file().map(std::fs::File::try_clone).transpose()? {
            drop(self);
            crate::block::cut(&f, len)?;
            // Frozen: read-only on disk too (`mapped`, decision 0574).
            crate::mapped::mark_frozen(&f)?;
        }
        #[cfg(not(any(unix, windows)))]
        if let Some(f) = &self.file {
            f.set_len(len)?;
        }
        Ok(())
    }
}

impl AtomRead for AtomsW {
    fn ids(&self) -> std::ops::Range<u32> {
        self.raw.first..self.end()
    }
    fn str(&self, id: u32) -> Option<&str> {
        self.raw.str(id, self.end())
    }
    fn hash(&self, id: u32) -> Option<u64> {
        self.raw.hash(id, self.end())
    }
    fn find(&self, s: &str, h: u64) -> Option<u32> {
        self.raw.find(s, h, self.end())
    }
}

/// An atoms block mapped read-only, read up to an end it is told (the store's committed end within it). Each atom is
/// checked as it is first read up to (`check`): a block whose bytes are not what its root says is refused, never read
/// as strings. A store of a layout its format did not name (a root of 16-byte references read as 8-byte ones, before
/// format 3) read an atom's string out of its block's `ends`, and its appends wrote there.
pub struct AtomsV {
    _block: std::sync::Arc<Block>,
    raw: Raw,
    end: u32,
    /// The store's hash of a string, which each atom's kept hash must be.
    hash: fn(&str) -> u64,
    /// Ids below this are checked.
    checked: u32,
}

// SAFETY: read-only; reads are of atoms below `end`, written before it was told.
unsafe impl Send for AtomsV {}
unsafe impl Sync for AtomsV {}

impl AtomsV {
    /// The block at `path`, read up to `end` (at most what it holds).
    /// The block at `path`, read up to `end` (at most what it holds); `hash` the store's hash of a string.
    pub fn open(path: &Path, end: u32, hash: fn(&str) -> u64) -> io::Result<AtomsV> {
        let block = Block::map_file(path, kind::ATOMS, false)?;
        let raw = Raw::of(&block);
        let mut v = AtomsV { _block: std::sync::Arc::new(block), raw, end: raw.first, hash, checked: raw.first };
        v.extend(end)?;
        Ok(v)
    }

    /// Checks the atoms from `checked` to `end`, each read where it lies before any is read as a string: its end
    /// past the one before and within the strings, its bytes UTF-8, its kept hash its string's. `InvalidData` names
    /// the first that is not.
    fn check(&mut self, end: u32) -> io::Result<()> {
        let bad = |id: u32, what: &str| io::Error::new(io::ErrorKind::InvalidData, format!("atom {id} {what}: the block's bytes are not what its root says"));
        let raw = &self.raw;
        // The strings' room, at most what the file maps (a frozen block's is truncated past its strings).
        let room = raw.bytes_cap.min((self._block.reserved() - self._block.offset_of(raw.strings)) as u64);
        for id in self.checked.max(raw.first)..end {
            let i = (id - raw.first) as usize;
            // SAFETY: `i` is below the block's room (`extend` checked `end` against its cap); the regions are mapped.
            let (start, stop, kept) = unsafe { (if i == 0 { 0 } else { *raw.ends.add(i - 1) }, *raw.ends.add(i), *raw.hashes.add(i)) };
            if stop < start || stop > room {
                return Err(bad(id, &format!("ends at {stop}, after {start} (room for {room})")));
            }
            // SAFETY: within the strings' room, checked above.
            let bytes = unsafe { std::slice::from_raw_parts(raw.strings.add(start as usize), (stop - start) as usize) };
            let Ok(text) = std::str::from_utf8(bytes) else { return Err(bad(id, "is not UTF-8")) };
            if (self.hash)(text) != kept {
                return Err(bad(id, "is not the string its hash was kept for"));
            }
        }
        self.checked = self.checked.max(end);
        Ok(())
    }

    /// Reads up to `end` now: a later commit of the block's writer.
    pub fn extend(&mut self, end: u32) -> io::Result<()> {
        if end < self.raw.first || end - self.raw.first > self.raw.cap {
            return Err(io::Error::new(io::ErrorKind::InvalidData, format!("an end of {end} for atoms from {} (room for {})", self.raw.first, self.raw.cap)));
        }
        // What the writer wrote before the commit that named `end` is visible once its count is.
        let _ = self._block.root::<AtomsRoot>().count.load(Acquire);
        self.check(end)?;
        self.end = self.end.max(end);
        Ok(())
    }

    /// Reads up to `end` now, nearer than before too: the end a transaction that appended and rolled back went back
    /// to (a fork's own appends, read inside the transaction that made them, decision 0170).
    pub fn set_end(&mut self, end: u32) -> io::Result<()> {
        self.end = self.raw.first;
        self.extend(end)
    }

    /// Its first id, and its maker's tag (`AtomsRoot::tag`).
    pub fn first(&self) -> u32 {
        self.raw.first
    }
    pub fn tag(&self) -> u64 {
        self._block.root::<AtomsRoot>().tag
    }

    /// Mapped bytes, for the profile (none of them heap).
    pub fn mapped(&self) -> usize {
        self._block.reserved()
    }
}

impl AtomRead for AtomsV {
    fn ids(&self) -> std::ops::Range<u32> {
        self.raw.first..self.end
    }
    fn str(&self, id: u32) -> Option<&str> {
        self.raw.str(id, self.end)
    }
    fn hash(&self, id: u32) -> Option<u64> {
        self.raw.hash(id, self.end)
    }
    fn find(&self, s: &str, h: u64) -> Option<u32> {
        self.raw.find(s, h, self.end)
    }
}

/// A run of atoms where a block holds it, as a directory lists it (decision 0478 step 2b): ids `first..end` are read
/// in it; its atom `id`'s string ends at `ends[id - from]`, and begins where the one before ends (`0` for `from`'s).
#[derive(Clone, Copy, Debug)]
pub struct Run {
    /// Its block's root (`AtomsRoot`), at the host's address: a directory names it by its reference (decision 0740).
    pub root: *const u8,
    pub first: u32,
    pub end: u32,
    /// The block's first id, which its `ends` count from.
    pub from: u32,
    pub ends: *const u64,
    pub strings: *const u8,
    /// How many atoms and string bytes the block has room for (its spans' lengths).
    pub cap: u32,
    pub bytes_cap: u64,
    /// The block's table from hash to id (`AtomsRoot::table`) and its slots (a power of two): a find by a string's
    /// hash (`find_in`, the CLIF's `atoms_find`) probes it.
    pub table: *const u64,
    pub slots: u64,
}

impl Raw {
    fn run(&self, first: u32, end: u32) -> Run {
        Run { root: self.root, first, end, from: self.first, ends: self.ends, strings: self.strings, cap: self.cap, bytes_cap: self.bytes_cap, table: self.table.cast(), slots: self.mask + 1 }
    }
}

impl AtomsW {
    /// Its atoms from `first` (at least its own first) as a directory's run: those appended until now.
    pub fn run_from(&self, first: u32) -> Run {
        self.raw.run(first.max(self.raw.first), self.end())
    }
    /// Its block, shared (a command buffer that reads it keeps it).
    pub fn block(&self) -> &std::sync::Arc<Block> {
        &self.block
    }
}

impl AtomsV {
    /// Its atoms below `end` (at most what it is read up to) as a directory's run.
    pub fn run_upto(&self, end: u32) -> Run {
        self.raw.run(self.raw.first, end.min(self.end))
    }
    /// Its block, shared (a command buffer that reads it keeps it).
    pub fn block(&self) -> &std::sync::Arc<Block> {
        &self._block
    }
}

structure! {
    /// A directory's entry (decision 0478 step 2b): a run of atoms, `first..end`, and its block's root (`AtomsRoot`)
    /// as a reference (decision 0740: its descriptor and its offset from the block's base), the same for every
    /// reader. A reader resolves it through its own table of bases; the root's spans to its `ends`, `hashes`, `table`
    /// and `strings` are within its block.
    pub struct DirEntry {
        pub first: u32,
        pub end: u32,
        pub run: u64,
    }
}

structure! {
    /// A directory of runs of atoms (decision 0478 step 2b), sorted by first id and not overlapping: the store's chain
    /// below the process's pending atoms, then theirs. The atoms reads (in CLIF) take its address: the directory's
    /// (`atoms_run`, `atoms_runs`, `atoms_run_at`, `atoms_run_ids`) find a run's reference, and the run's
    /// (`atoms_len`, `atoms_at`, `atoms_find`) read at its root, which the caller resolves.
    pub struct AtomsDirRoot {
        pub n: u32,
        pub pad: u32,
        pub entries: RelSpan<DirEntry>,
    }
}

/// A directory of runs of atoms in a block of its own (decision 0478 step 2b): references, no address, so the host
/// and every device read the same bytes.
pub struct AtomsDir {
    block: Block,
}

// SAFETY: written when made, before any reader is given it; after, only its runs' ends, which only grow (`grow`).
unsafe impl Send for AtomsDir {}
unsafe impl Sync for AtomsDir {}

impl AtomsDir {
    /// `runs` (sorted by first id, not overlapping) as a directory. Panics where a run's root is in no live block (a
    /// run is always its block's, which its caller holds).
    pub fn new(runs: &[Run]) -> AtomsDir {
        assert!(runs.windows(2).all(|w| w[0].end <= w[1].first), "a directory's runs sorted and apart");
        let block = Block::anon(kind::ATOMS, 4 * PAGE + std::mem::size_of_val(runs) + 256);
        let root: *mut AtomsDirRoot = block.alloc_t(1);
        let entries: *mut DirEntry = block.alloc_t(runs.len().max(1));
        // SAFETY: the pointers are into this block, which no reader has yet.
        unsafe {
            (*root).n = runs.len() as u32;
            block.span(&raw const (*root).entries, entries, runs.len());
            for (k, run) in runs.iter().enumerate() {
                let e = &mut *entries.add(k);
                e.first = run.first;
                e.end = run.end;
                e.run = crate::descriptor::of_address(run.root as usize).expect("a run's root in its block, which has a descriptor (decision 0740)");
            }
        }
        block.set_root(root);
        AtomsDir { block }
    }

    /// The directory's address on the host: what the atoms reads take.
    pub fn root(&self) -> *const u8 {
        std::ptr::from_ref(self.block.root::<AtomsDirRoot>()).cast()
    }

    /// Its block (a device binds its wrap at `root`'s offset).
    pub fn block(&self) -> &Block {
        &self.block
    }

    /// Its runs' ends moved up to `runs`', where `runs` are its runs (each from the same first id, in the same block)
    /// ending no earlier: true. Atoms are only appended, each written before its run's end passes it, so a reader of
    /// it, before or after (a launch already running), finds every atom it found and those appended since, in the
    /// blocks it binds already. Otherwise false, and it is as it was: a reader keeps a directory made apart.
    /// A batch's stages each made a directory of their own as the store's atoms grew, a block each, which a program of
    /// them all bound: 11 of a launch's 20 block slots, past them on the dead-code run (decision 0749).
    pub fn grow(&self, runs: &[Run]) -> bool {
        let root = self.block.root::<AtomsDirRoot>();
        let entries = root.entries.as_ptr().cast_mut();
        let same = root.n as usize == runs.len()
            && runs.iter().enumerate().all(|(k, r)| {
                // SAFETY: entry `k` of its `n`, written when it was made.
                let e = unsafe { &*entries.add(k) };
                e.first == r.first && e.end <= r.end && Some(e.run) == crate::descriptor::of_address(r.root as usize)
            });
        if same {
            for (k, r) in runs.iter().enumerate() {
                // SAFETY: entry `k`'s end, a word readers load as a whole; it only grows.
                unsafe { std::sync::atomic::AtomicU32::from_ptr(&raw mut (*entries.add(k)).end).store(r.end, std::sync::atomic::Ordering::Release) };
            }
        }
        same
    }

    /// The root's offset in its block.
    pub fn root_at(&self) -> usize {
        self.block.offset_of(self.root())
    }
}

/// Entry `e`'s run's root, resolved through the host's table of bases.
///
/// # Safety
/// `e` is a live directory's entry, whose run's block lives.
unsafe fn run_root<'a>(e: &DirEntry) -> &'a AtomsRoot {
    let (d, off) = crate::descriptor::split(e.run);
    // SAFETY: the caller's: the run's block lives, so its descriptor's word is its base.
    unsafe { &*((crate::descriptor::host_base(d) + u64::from(off)) as *const AtomsRoot) }
}

/// Atom `id`'s string in run root `r` (one of its ids).
///
/// # Safety
/// `id` is one of the run's, below what its block holds.
unsafe fn str_of<'a>(r: &AtomsRoot, id: u32) -> &'a [u8] {
    let i = (id - r.first as u32) as usize;
    // SAFETY: the caller's: atom `i` is written.
    unsafe {
        let ends = r.ends.as_ptr();
        let end = *ends.add(i) as usize;
        let start = if i == 0 { 0 } else { *ends.add(i - 1) as usize };
        std::slice::from_raw_parts(r.strings.as_ptr().add(start), end - start)
    }
}

/// The string of `id` in the directory at `dir`, its runs resolved through the host's table, as the CLIF's atoms
/// reads read it (the kernels' and the JIT's): the last run whose first id is at most `id`, if `id` is below its end
/// (`atoms_run`); its string ends at `ends[id - from]` and begins where the one before ends (`0` for the run's first:
/// `atoms_len`, `atoms_at`). Id 0 is the empty string; `None` for an id none of its runs holds.
///
/// # Safety
/// `dir` is a live directory (`AtomsDir::new`), whose runs' blocks are mapped.
pub unsafe fn str_in<'a>(dir: *const u8, id: u32) -> Option<&'a [u8]> {
    if id == 0 {
        return Some(&[]);
    }
    // SAFETY: the caller's: a live directory, its spans in this address space, its runs' blocks mapped.
    unsafe {
        let root = &*dir.cast::<AtomsDirRoot>();
        let entries = std::slice::from_raw_parts(root.entries.as_ptr(), root.n as usize);
        let k = entries.partition_point(|e| e.first <= id);
        let e = entries.get(k.checked_sub(1)?)?;
        if id >= e.end {
            return None;
        }
        Some(str_of(run_root(e), id))
    }
}

/// The atoms' hash of a text (the store's tables' key, `rerail_atoms::hash_str`): what `find_through` finds a text's
/// atom by. A text that is not UTF-8 hashes to 0 (no atom is one).
#[inline]
pub fn text_hash(s: &[u8]) -> u64 {
    use core::hash::BuildHasher;
    core::str::from_utf8(s).map_or(0, |s| foldhash::quality::FixedState::with_seed(0x005E_ED71).hash_one(s))
}

/// The id of string `s`, whose hash (the store's, `hash_str`) is `h`, in the directory at `dir` (its runs resolved
/// through the host's table), as
/// the CLIF's `atoms_find` finds it with its caller's compare (the kernels'): each run's table probed from `h`, a slot
/// of `h`'s high half naming an atom of the run's own ids (`first..end`: one its block holds below them is another
/// run's) whose string is `s`. Id 0 is the empty string; `None` where no run holds `s`.
///
/// # Safety
/// As `str_in`'s.
pub unsafe fn find_through(dir: *const u8, s: &[u8], h: u64) -> Option<u32> {
    if s.is_empty() {
        return Some(0);
    }
    // SAFETY: the caller's: a live directory, its spans in this address space, its runs' blocks mapped.
    unsafe {
        let root = &*dir.cast::<AtomsDirRoot>();
        let entries = std::slice::from_raw_parts(root.entries.as_ptr(), root.n as usize);
        let tag = h & 0xFFFF_FFFF_0000_0000;
        for e in entries {
            let r = run_root(e);
            let (table, slots) = (r.table.as_ptr(), r.mask + 1);
            let mut i = h & r.mask;
            for _ in 0..slots {
                let v = (*table.add(i as usize)).load(Acquire);
                if v == 0 {
                    break;
                }
                let id = (v as u32).wrapping_sub(1);
                if v & 0xFFFF_FFFF_0000_0000 == tag && id >= e.first && id < e.end && str_of(r, id) == s {
                    return Some(id);
                }
                i = (i + 1) & r.mask;
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    /// Decision 0478 step 2b: an id's string read through the directory, by the host's read (`str_in`, the CLIF's
    /// `atoms_at` and `atoms_len` written directly), is the block's own, in every run: a run that begins past its block's first id (a pending
    /// block whose first atoms were stored since) too. Id 0 is the empty string; an id no run holds has none.
    #[test]
    fn the_directorys_reads_find_every_atom_where_its_block_holds_it() {
        use super::{AtomRead, AtomsDir, AtomsW, str_in};
        let a = AtomsW::anon(1, 8, 256);
        let mut a = a;
        let words: Vec<String> = (0..20).map(|k| format!("w{k}{}", "z".repeat(k))).collect();
        for w in &words[..8] {
            a.append(w, k_hash(w)).unwrap();
        }
        let mut b = AtomsW::anon(9, 16, 1024);
        for w in &words[8..] {
            b.append(w, k_hash(w)).unwrap();
        }
        // The second block's first three atoms stored since: its run begins at 12, the store's run covers them.
        let runs = [a.run_from(1), b.run_from(12)];
        let dir = AtomsDir::new(&runs);
        for id in 1..=20u32 {
            // SAFETY: a host directory over blocks that live here.
            let got = unsafe { str_in(dir.root(), id) };
            let want = if (9..12).contains(&id) { None } else { [&a, &b].iter().find_map(|w| w.str(id)).map(str::as_bytes) };
            assert_eq!(got, want, "id {id}");
        }
        // SAFETY: as above.
        unsafe {
            assert_eq!(str_in(dir.root(), 0), Some(&b""[..]), "id 0, the empty string");
            assert_eq!(str_in(dir.root(), 21), None, "past every run");
        }
        // Found by its hash in its run's table: an id the directory holds; one below the second run's first, in its
        // block but no run's, is not found there; a string no block holds is not.
        for (k, w) in words.iter().enumerate() {
            let id = k as u32 + 1;
            // SAFETY: as above.
            let got = unsafe { super::find_through(dir.root(), w.as_bytes(), k_hash(w)) };
            assert_eq!(got, (!(9..12).contains(&id)).then_some(id), "{w}");
        }
        // SAFETY: as above.
        unsafe {
            assert_eq!(super::find_through(dir.root(), b"", 0), Some(0), "the empty string");
            assert_eq!(super::find_through(dir.root(), b"absent", k_hash("absent")), None);
            assert_eq!(super::find_through(dir.root(), b"w1", k_hash("w2z")), None, "another string's hash");
        }
    }

    /// AD-003: the atoms read by ranges find, name and count what the block read whole does, each lookup reading its
    /// root, the slots it probes and the strings it compares, and no more.
    #[test]
    fn the_atoms_read_by_ranges_are_the_block_read_whole() {
        use super::{AtomsW, Ranged, count_in, find_in, name_in};
        let mut a = AtomsW::anon(1, 64, 4096);
        let words: Vec<String> = (0..40).map(|k| format!("w{k}{}", "z".repeat(k % 7))).collect();
        for w in &words {
            a.append(w, k_hash(w)).unwrap();
        }
        let b = a.block().clone();
        let whole = b.bytes(0, b.used());
        let read = std::cell::Cell::new(0usize);
        let mut r = Ranged::of(|at, len| {
            read.set(read.get() + len);
            Ok::<_, String>(b.bytes(at, at + len))
        })
        .unwrap();
        assert_eq!(r.count(), count_in(whole));
        for w in words.iter().map(String::as_str).chain(["absent", ""]) {
            assert_eq!(r.find(w, k_hash(w)).unwrap(), find_in(whole, w, k_hash(w)), "{w:?}");
        }
        for id in 0..=42 {
            assert_eq!(r.name(id).unwrap().as_deref(), name_in(whole, id), "id {id}");
        }
        assert!(read.get() < whole.len() / 4, "{} bytes read of {}", read.get(), whole.len());
    }

    /// A directory grown in place (`AtomsDir::grow`): its runs appended to read their new atoms through the same
    /// root, which a launch already bound reads too; other runs (another block, another first id) are refused, and it
    /// reads as it did.
    #[test]
    fn a_directory_grows_in_place_over_its_runs_appended_and_refuses_other_runs() {
        use super::{AtomsDir, AtomsW, find_through, str_in};
        let mut a = AtomsW::anon(1, 16, 1024);
        a.append("one", k_hash("one")).unwrap();
        let dir = AtomsDir::new(&[a.run_from(1)]);
        let root = dir.root();
        a.append("two", k_hash("two")).unwrap();
        // SAFETY: a host directory over a block that lives here.
        unsafe { assert_eq!(str_in(root, 2), None, "appended, not yet in the directory") };
        assert!(dir.grow(&[a.run_from(1)]), "its own run, appended");
        assert_eq!(dir.root(), root, "the same directory");
        // SAFETY: as above.
        unsafe {
            assert_eq!(str_in(root, 2), Some(&b"two"[..]));
            assert_eq!(find_through(root, b"two", k_hash("two")), Some(2));
        }
        let mut b = AtomsW::anon(3, 16, 1024);
        b.append("three", k_hash("three")).unwrap();
        assert!(!dir.grow(&[a.run_from(1), b.run_from(3)]), "a run more");
        assert!(!dir.grow(&[b.run_from(3)]), "another block's run");
        assert!(!dir.grow(&[a.run_from(2)]), "from another first id");
        // SAFETY: as above.
        unsafe { assert_eq!(str_in(root, 3), None, "refused: as it was") };
    }

    fn k_hash(s: &str) -> u64 {
        s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, c| (h ^ u64::from(c)).wrapping_mul(0x100_0000_01b3))
    }

    use super::*;

    fn h(s: &str) -> u64 {
        use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
        BuildHasherDefault::<DefaultHasher>::default().hash_one(s)
    }

    fn dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("rerail-atoms-block-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        crate::mapped::make_folder(&d).unwrap();
        d
    }

    /// A-R1: appended strings are found, read and hashed; one not appended is not found; a full block refuses.
    #[test]
    fn an_atoms_block_finds_what_it_holds() {
        let d = dir("finds");
        let mut w = AtomsW::create(&d.join("d0.blk"), 10, 7, 1000, 1 << 16, Flush::Synced).unwrap();
        let words: Vec<String> = (0..1000).map(|i| format!("word-{i}")).chain(["".to_owned()]).collect();
        for (i, s) in words[..1000].iter().enumerate() {
            assert_eq!(w.append(s, h(s)), Some(10 + i as u32));
        }
        assert_eq!(w.append("one more", h("one more")), None, "full at its cap");
        assert_eq!(w.ids(), 10..1010);
        for (i, s) in words[..1000].iter().enumerate() {
            let id = 10 + i as u32;
            assert_eq!(w.find(s, h(s)), Some(id), "{s}");
            assert_eq!(w.str(id), Some(s.as_str()));
            assert_eq!(w.hash(id), Some(h(s)));
        }
        assert_eq!(w.find("absent", h("absent")), None);
        assert_eq!(w.str(9), None);
        assert_eq!(w.str(1010), None);
        // Two strings of one hash (a collision): each found by comparing the string at the slot.
        let mut c = AtomsW::create(&d.join("d2.blk"), 0, 7, 16, 1024, Flush::Synced).unwrap();
        assert_eq!((c.append("x", 42), c.append("y", 42)), (Some(0), Some(1)));
        assert_eq!((c.find("y", 42), c.find("x", 42), c.find("z", 42)), (Some(1), Some(0), None));
        // Room for bytes runs out too.
        let mut small = AtomsW::create(&d.join("d1.blk"), 0, 7, 100, 8, Flush::Synced).unwrap();
        assert_eq!(small.append("12345678", h("12345678")), Some(0));
        assert_eq!(small.append("9", h("9")), None, "full at its bytes");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A-R2: a view reads and finds only below the end it is told; after `extend` it reads further. A writer that
    /// reopens at a committed end takes back what was appended past it.
    #[test]
    fn a_reader_reads_only_the_committed_end() {
        let d = dir("end");
        let path = d.join("d0.blk");
        let mut w = AtomsW::create(&path, 0, 7, 64, 4096, Flush::Synced).unwrap();
        for s in ["a", "b", "c"] {
            w.append(s, h(s));
        }
        w.sync().unwrap();
        let mut v = AtomsV::open(&path, 2, h).unwrap();
        assert_eq!(v.find("b", h("b")), Some(1));
        assert_eq!(v.find("c", h("c")), None, "past the end it was told");
        assert_eq!(v.str(2), None);
        v.extend(3).unwrap();
        assert_eq!(v.find("c", h("c")), Some(2));
        assert_eq!(v.str(2), Some("c"));
        // A writer that crashed after appending "d": the store's end is 3.
        w.append("d", h("d"));
        drop(w);
        let mut again = AtomsW::reopen(&path, 3, Flush::Synced).unwrap();
        assert_eq!(again.end(), 3);
        assert_eq!(again.find("d", h("d")), None, "an append past the committed end is taken back");
        assert_eq!(again.append("e", h("e")), Some(3), "its id is the next writer's");
        assert_eq!(again.find("e", h("e")), Some(3));
        // A view at the old end still finds what it read before (the stale slot of "d" is passed over).
        let old = AtomsV::open(&path, 3, h).unwrap();
        assert_eq!(old.find("c", h("c")), Some(2));
        assert_eq!(old.find("e", h("e")), None);
        for (s, id) in [("a", 0), ("b", 1), ("c", 2)] {
            assert_eq!(again.find(s, h(s)), Some(id));
        }
        // (Windows cuts no file a view maps: the readers' views go first.)
        drop((v, old));
        // Frozen: the file is what it holds, and still reads. A mapped file (Unix, Windows) is the whole reservation
        // until then, so it shrinks; elsewhere the file was written only to the block's end (`sync`).
        again.sync().unwrap();
        let before = std::fs::metadata(&path).unwrap().len();
        again.freeze().unwrap();
        let after = std::fs::metadata(&path).unwrap().len();
        let frozen = AtomsV::open(&path, 4, h).unwrap();
        assert_eq!(after, frozen._block.header().length, "the frozen file is its header's length");
        #[cfg(any(unix, windows))]
        assert!(after < before, "the mapping's unwritten tail is given back");
        let _ = before;
        assert_eq!(frozen.find("e", h("e")), Some(3));
        assert_eq!(frozen.str(0), Some("a"));
        assert!(AtomsW::reopen(&path, 4, Flush::Synced).is_err(), "a frozen block takes no appends");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A writer killed between updating `bytes_len` and `count` in `append_raw_by` leaves `keep == held` with
    /// `bytes_len` ahead of `ends[keep - 1]`; `resume` must still roll `bytes_len` back so the next append starts
    /// right at `ends[keep - 1]` and passes `AtomsV::open`'s hash check.
    #[test]
    fn resume_repairs_bytes_len_when_killed_before_count_update() {
        let d = dir("resume-bytes-len");
        let path = d.join("d0.blk");
        let mut w = AtomsW::create(&path, 0, 7, 64, 4096, Flush::Synced).unwrap();
        for s in ["alpha", "beta"] {
            w.append(s, h(s));
        }
        // Simulate a kill right after `r.bytes_len.store(end, Release)` and before `r.count.store(n + 1, Release)`.
        let r: &AtomsRoot = w.block.root();
        r.bytes_len.store(r.bytes_len.load(Acquire) + 17, Release);
        w.sync().unwrap();
        drop(w);

        let mut again = AtomsW::reopen(&path, 2, Flush::Synced).unwrap();
        assert_eq!(again.append("gamma", h("gamma")), Some(2));
        again.sync().unwrap();
        let v = AtomsV::open(&path, 3, h).unwrap();
        assert_eq!(v.str(0), Some("alpha"));
        assert_eq!(v.str(1), Some("beta"));
        assert_eq!(v.str(2), Some("gamma"));
        assert_eq!(v.find("gamma", h("gamma")), Some(2));
        drop((v, again));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A block whose bytes are not what its root says is refused as it is read up to, never read as strings: an atom's
    /// end lost (zero), a string's bytes not UTF-8, or not its hash's.
    #[cfg(unix)]
    #[test]
    fn a_damaged_block_is_refused_as_it_is_read() {
        use std::os::unix::fs::FileExt;
        let d = dir("damaged");
        let path = d.join("d0.blk");
        let mut w = AtomsW::create(&path, 0, 7, 64, 4096, Flush::Synced).unwrap();
        for s in ["alpha", "beta", "gamma"] {
            w.append(s, h(s));
        }
        w.sync().unwrap();
        let (ends, strings) = (w.block.offset_of(w.raw.ends) as u64, w.block.offset_of(w.raw.strings) as u64);
        drop(w);
        let f = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
        let write = |at: u64, bytes: &[u8]| f.write_all_at(bytes, at).unwrap();
        assert!(AtomsV::open(&path, 3, h).is_ok(), "whole, it reads");
        // The end of "beta" lost: "gamma" would read from 0 back to its end.
        write(ends + 8, &0u64.to_le_bytes());
        assert!(AtomsV::open(&path, 1, h).is_ok(), "below the damage it reads");
        let mut v = AtomsV::open(&path, 1, h).unwrap();
        let e = v.extend(3).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::InvalidData, "{e}");
        assert_eq!(v.str(2), None, "a refused extension reads no further");
        assert!(AtomsV::open(&path, 3, h).is_err());
        write(ends + 8, &9u64.to_le_bytes());
        // A string's bytes lost or changed: not UTF-8, or not the string its hash was kept for.
        write(strings + 5, &[0xFF]);
        assert!(AtomsV::open(&path, 3, h).is_err(), "not UTF-8");
        write(strings + 5, b"B");
        assert!(AtomsV::open(&path, 3, h).is_err(), "not its hash's string");
        write(strings + 5, &[0; 4]);
        assert!(AtomsV::open(&path, 3, h).is_err(), "a page read as zeros");
        write(strings + 5, b"beta");
        assert_eq!(AtomsV::open(&path, 3, h).unwrap().str(1), Some("beta"), "mended, it reads");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[cfg(not(feature = "trust-mapped"))]
    #[test]
    fn atoms_full_table_find_and_ranged_terminate() {
        let mut w = AtomsW::anon(0, 16, 1024);
        w.append("alpha", h("alpha")).unwrap();
        // Fill every hash table slot with a non-zero dummy entry (simulates full/corrupt table).
        let slots = (w.raw.mask + 1) as usize;
        for i in 0..slots {
            unsafe { (*w.raw.table.add(i)).store(0xdead_beef_0000_9999, Release) };
        }
        // `Raw::find_by` must terminate within `slots` steps and return `None` instead of looping forever.
        assert_eq!(w.find("missing", h("missing")), None);

        // `Ranged::find` over the same full table must return an error instead of looping forever.
        let bytes = w.block.extent_bytes();
        let mut ranged = Ranged::of(|at, len| {
            bytes.get(at..at + len).ok_or_else(|| "oob".to_string())
        })
        .expect("ranged open");
        assert!(ranged.find("missing", h("missing")).is_err(), "full table must error, not hang");
    }

    #[cfg(not(feature = "trust-mapped"))]
    #[test]
    fn atoms_toctou_corrupt_utf8_and_ends_panics_cleanly() {
        let mut w = AtomsW::anon(0, 16, 1024);
        w.append("alpha", h("alpha")).unwrap();
        w.append("beta", h("beta")).unwrap();

        // 1. Corrupt "beta"'s string bytes to invalid UTF-8 after load: must panic cleanly, never UB.
        unsafe { *(w.raw.strings.add(5) as *mut u8) = 0xff };
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = w.str(1);
        }));
        assert!(r.is_err(), "corrupt UTF-8 must panic cleanly when !TRUST_MAPPED");

        // 2. Restore valid UTF-8, then invert `ends[1] < ends[0]`: must panic cleanly (no underflow/OOB).
        unsafe {
            *(w.raw.strings.add(5) as *mut u8) = b'b';
            *(w.raw.ends.add(1) as *mut u64) = 2;
        }
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = w.str(1);
        }));
        assert!(r.is_err(), "inverted atom span must panic cleanly");

        // 3. Corrupt `ends[1]` past `strings_len`: must panic cleanly instead of reading OOB/guard page.
        unsafe { *(w.raw.ends.add(1) as *mut u64) = u64::MAX };
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = w.str(1);
        }));
        assert!(r.is_err(), "OOB atom end must panic cleanly");
    }

    #[cfg(all(not(feature = "trust-mapped"), any(target_os = "macos", target_os = "linux", windows)))]
    #[test]
    fn device_delta_ukl_hardening_survives_full_tables() {
        if rerail_gpu::shared::get().is_none() {
            eprintln!("no GPU device: skipping device_delta_ukl_hardening_survives_full_tables");
            return;
        }
        use rerail_gpu::kernels::{alloc, buffer_of, launch, read};

        const DELTA_GPU_PRELUDE: &str = r#"
typedef struct PhaseP { uint32_t k; uint32_t group; uint32_t w; uint32_t ns; uint32_t ps; uint32_t pad; } PhaseP;
UKL_REFLECT_STRUCT(PhaseP, k, group, w, ns, ps, pad)
typedef struct BatchP { uint32_t w; uint32_t ns; uint32_t launch; uint32_t map_at; } BatchP;
UKL_REFLECT_STRUCT(BatchP, w, ns, launch, map_at)
typedef struct GuardP { uint32_t ctl; uint32_t n; uint32_t negated; uint32_t w; uint32_t w0; uint32_t w1; uint32_t w2; uint32_t w3; uint32_t w4; uint32_t w5; uint32_t w6; uint32_t w7; } GuardP;
UKL_REFLECT_STRUCT(GuardP, ctl, n, negated, w, w0, w1, w2, w3, w4, w5, w6, w7)
"#;

        const DELTA_GPU_HARDEN_KERNEL: &str = r#"
#include <ukl/delta/atoms.h>
#include <ukl/delta/cache.h>
#include <ukl/delta/runs.h>
#include <ukl/delta/trace.h>

typedef struct DeltaHardenArgs {
    uint32_t n;
} DeltaHardenArgs;
UKL_REFLECT_STRUCT(DeltaHardenArgs, n)

UKL_DEFINE_KERNEL(hardening_tests, delta_harden_tables,
                  ARGS,     DeltaHardenArgs, args, ,
                  RWBUFFER, uint8_t,  atoms_blk, "[atoms_bytes]",
                  RWBUFFER, uint8_t,  cache_blk, "[cache_bytes]",
                  RWBUFFER, uint8_t,  runs_blk,  "[runs_bytes]",
                  RWBUFFER, uint32_t, out,       "[n * 4]",
                  GID0,     uint32_t, i,         )
{
    if (i >= args.n)
        return;
    Atoms a = atoms_of(atoms_blk);
    Text empty_txt;
    empty_txt.s = atoms_blk;
    empty_txt.at = 0u;
    empty_txt.end = 0u;
    empty_txt.esc = false;
    // 1. Full atoms hash table: `atoms_find` and `atoms_place` must terminate in <= mask+1 steps (no GPU hang).
    uint32_t aid = atoms_find(a, empty_txt, 0x123456789abcdef0ull + (uint64_t)i);
    atoms_place(a, i, 0xfeedfacecafebeefull + (uint64_t)i);

    // 2. Full cache hash table: `cache_find` must terminate in <= slots steps (no GPU hang).
    uint32_t cols[4] = {0u, 1u, 2u, 3u};
    uint32_t cid = cache_find(cache_blk, i + 1u, 1u, cols);

    // 3. Full runs hash table: `runs_index` and `delta_net_of` must terminate in <= mask+1 steps (no GPU hang).
    if (i == 0u) {
        runs_index(runs_blk, 0u, 1);
    }
    Layer dl;
    dl.rows = runs_blk;
    dl.parts = runs_blk;
    dl.gone = runs_blk;
    dl.order = runs_blk;
    dl.enc = (CBlk)0;
    dl.encoding = ENC_OPEN;
    dl.start = 0u;
    dl.end = 2u;
    dl.below = NONE;
    dl.arity = 1u;
    dl.pcol = NONE;
    dl.delta = true;
    dl.work = (CLIF_BLOCK_SPACE uint32_t*)0;
    int32_t net = delta_net_of(dl, dl, 0u);

    out[4u * i + 0u] = aid;
    out[4u * i + 1u] = cid;
    out[4u * i + 2u] = (uint32_t)net;
    out[4u * i + 3u] = 1u;
}
"#;
        #[repr(C)]
        #[derive(Clone, Copy)]
        struct DeltaHardenArgs {
            n: u32,
        }
        rerail_gpu::pod_struct!(DeltaHardenArgs { n });

        let shared = rerail_gpu::shared::get().expect("a GPU device");
        let full_src = format!(
            "#include <ukl/backend.h>\n{}{DELTA_GPU_PRELUDE}{DELTA_GPU_HARDEN_KERNEL}",
            crate::gens::DESC_READS
        );
        let program = rerail_gpu::kernels::program("delta_harden_tables.uglykl", Box::leak(full_src.into_boxed_str()))
            .unwrap_or_else(|e| panic!("compile DELTA_GPU_HARDEN_KERNEL: {e}"));

        // 1. Build valid Atoms block, then fill EVERY slot in its hash table with a non-zero dummy entry.
        let mut aw = AtomsW::anon(0, 16, 1024);
        aw.append("alpha", h("alpha")).unwrap();
        let slots = (aw.raw.mask + 1) as usize;
        for s in 0..slots {
            unsafe { (*aw.raw.table.add(s)).store(0xdead_beef_0000_9999, Release) };
        }
        let atoms_bytes = aw.block.extent_bytes()[..aw.block.used()].to_vec();

        // 2. Build a Cache block whose index (`CACHE_INDEX_AT = 360`) at offset 512 has 16 slots,
        //    ALL filled with non-zero offsets pointing to a non-matching entry at offset 64.
        let mut cache_bytes = vec![0u8; 4096];
        let ix_at = 512usize;
        cache_bytes[360..368].copy_from_slice(&(ix_at as u64).to_le_bytes()); // CACHE_INDEX_AT
        cache_bytes[ix_at..ix_at + 4].copy_from_slice(&0u32.to_le_bytes()); // layer
        cache_bytes[ix_at + 4..ix_at + 8].copy_from_slice(&5u32.to_le_bytes()); // CACHE_INDEX_COLS
        cache_bytes[ix_at + 24..ix_at + 28].copy_from_slice(&16u32.to_le_bytes()); // n = 16 slots
        for k in 0..16usize {
            let slot_at = ix_at + 32 + 4 * k;
            cache_bytes[slot_at..slot_at + 4].copy_from_slice(&64u32.to_le_bytes());
        }
        cache_bytes[64..68].copy_from_slice(&0xDEAD_BEEFu32.to_le_bytes()); // non-matching layer at entry 64

        // 3. Build a valid Runs block, then fill EVERY slot of `keys_at` with `1` (full hash table).
        let mut runs_bytes = vec![0u8; 4096];
        let mut types = [0u8; crate::layer::MAX_COLS];
        types[0] = 1;
        let shape = crate::layer::ShapeW {
            arity: 1,
            partition: crate::layer::NONE,
            levels: 0,
            encoding: 0,
            placement: 0,
            retention: 0,
            nidx: 0,
            pad: 0,
            types,
            order: [0; crate::layer::MAX_COLS],
            indexes: [crate::layer::IndexW { kind: 0, ncols: 0, cols: [0; crate::layer::MAX_KEY] }; crate::layer::MAX_IX],
        };
        crate::layer::init_runs(&mut runs_bytes, &shape, 4);
        let first = crate::layer::runs_claim_in(&mut runs_bytes, 2).unwrap();
        crate::layer::runs_set_in(&mut runs_bytes, first, &[100], 1);
        crate::layer::runs_set_in(&mut runs_bytes, first + 1, &[200], 1);
        let head: crate::layer::RunsHead = crate::gens::word(&runs_bytes, crate::gens::BODY_AT);
        let rslots = (head.mask + 1) as usize;
        let keys_at = head.keys_at as usize;
        for s in 0..rslots {
            // Point every slot at row 1 (`200`), while GPU thread 0 tries to index row 0 (`100`) -> never matches!
            runs_bytes[keys_at + 4 * s..keys_at + 4 * s + 4].copy_from_slice(&2u32.to_le_bytes());
        }

        let n = 32u32;
        let atoms_buf = buffer_of(&atoms_bytes).unwrap();
        let cache_buf = buffer_of(&cache_bytes).unwrap();
        let runs_buf = buffer_of(&runs_bytes).unwrap();
        let out_buf = alloc::<u32>(n as usize * 4).unwrap();
        let mut q = rerail_gpu::device::ComputeQueue::new(&shared.queue);
        let started = std::time::Instant::now();
        launch(&q, program.function("delta_harden_tables").unwrap())
            .value("args", &DeltaHardenArgs { n })
            .buffer("atoms_blk", &atoms_buf)
            .buffer("cache_blk", &cache_buf)
            .buffer("runs_blk", &runs_buf)
            .buffer("out", &out_buf)
            .run(&[1], &[32])
            .unwrap_or_else(|e| panic!("delta_harden_tables GPU launch failed: {e}"));
        q.flush().await_().unwrap_or_else(|e| panic!("delta_harden_tables GPU await failed: {e}"));
        let elapsed = started.elapsed();
        assert!(elapsed.as_secs_f64() < 2.0, "delta_harden_tables took {elapsed:?} (GPU hang!)");
        let out: Vec<u32> = read(&out_buf, n as usize * 4);
        for i in 0..n as usize {
            assert_eq!(out[4 * i], u32::MAX, "full atoms table must return NONE");
            assert_eq!(out[4 * i + 1], u32::MAX, "full cache table must return NONE");
            assert_eq!(out[4 * i + 2], 0, "full runs table delta_net_of must return 0");
            assert_eq!(out[4 * i + 3], 1, "GPU thread {i} must complete");
        }
    }
}
