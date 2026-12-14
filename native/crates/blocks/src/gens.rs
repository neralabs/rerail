//! Generations by reference, and the descriptor table a launch reads them through (decision 0736; *0736: Operations*
//! §2, E2).
//!
//! **References.** A block an operation uses refers to other blocks by **block id and offset** (O§2: "A block refers to
//! another by block id and offset, in its header"), in its reference table, which lies at a fixed place right after
//! the engine's header (`REFS_AT`): the header itself is the engine's, read by every block, and stays as it is. The
//! offset is where, in the block referred to, the structure referred to lies (a layer's header, at `BODY_AT`). A block refers only to frozen blocks, so the one-writer rule holds across references;
//! the host's directory (`rerail_delta_exec::dir`) checks that, keeps a `Frozen` handle for each reference, and read-
//! pins what a block refers to whenever the block is read.
//!
//! **The descriptor table.** For each launch the host writes the table of the device the operation runs on: per block
//! id the operation can reach (its slots, and what they refer to, transitively), the address of that block's version
//! in the device's domain, its length, kind and version. A kernel follows a reference through the table of its own
//! device. On the CPU the table holds host addresses, and `Table` is how a twin follows one: an id gives the bytes of
//! a block pinned for the launch, in place.
//!
//! A device's table is the same format, each row's `addr` the block's reference (decision 0749: its descriptor and its
//! offset, `descriptor::of_address`), never a device address (`device_rows`), in a block of its own bound to the
//! kernel with the blocks themselves, a slot each (`DeviceSlots`, `<ukl/blocks.h>`'s `UKL_BLOCKS`); a kernel finds a
//! block's row by id through `DESC_READS`, `Table::row`'s device half, and reads the block where it lies through its
//! bound slot (`<ukl/delta/op.h>`'s `blk`).
//!
//! **Typed views.** A block's columns are fixed-width integers read where they lie: `words` and `words_mut` give a
//! run of a `Pod` type at a byte offset, checked for bounds and alignment; `atomics` gives atomic words of a block
//! pinned to write, for claims and cells many writers fill at once (host threads or a GPU's).
//!
//! An operation block's body starts at `BODY_AT`. Its first word is the bytes of the body its writer used, so the
//! host trims the block to them when it freezes it (`body_len`), reading that one word and no row.

use crate::Pod;
use crate::region::BlockPin;

// The reference table's format and where a body starts: the floor's one definition (`rerail_delta_core::block`).
pub use rerail_delta_core::block::{BODY_AT, Id, MAX_REFS, REFS_AT, REFS_MAGIC, Ref, refs, write_refs};
// The typed words over a block's bytes: the floor's (`rerail_delta_core::pod`).
pub use rerail_delta_core::pod::{set_word, word, words, words_mut};

/// The bytes of a body its writer used (its first word), from `BODY_AT`: at least the word itself.
pub fn body_len(bytes: &[u8]) -> usize {
    (word::<u64>(bytes, BODY_AT) as usize).max(8)
}

/// An atomic word a block holds (`BlockPin::atomics`).
pub trait Atomic: Pod + Sync {}
impl Atomic for std::sync::atomic::AtomicU32 {}
impl Atomic for std::sync::atomic::AtomicU64 {}
impl Atomic for std::sync::atomic::AtomicI64 {}

// A descriptor table's row and how a read follows a reference through one: the floor's one definition
// (`rerail_delta_core::table`).
pub use rerail_delta_core::table::{Desc, Reach};

/// A descriptor table's bytes: its row count, then its rows, by id ascending.
pub fn table_bytes(rows: &[Desc]) -> usize {
    8 + size_of_val(rows)
}

/// Writes a descriptor table at the start of `bytes` (a table block's body): rows sorted by id.
pub fn write_table(bytes: &mut [u8], rows: &[Desc]) {
    set_word::<u64>(bytes, 0, rows.len() as u64);
    words_mut::<Desc>(bytes, 8, rows.len()).copy_from_slice(rows);
    words_mut::<Desc>(bytes, 8, rows.len()).sort_by_key(|d| d.id);
}

/// A launch's blocks bound to its kernels (decision 0749, `<ukl/blocks.h>`'s `UKL_BLOCKS`): a buffer a descriptor, at
/// most `descriptor::BLOCK_SLOTS`, and their row: each slot's descriptor and its buffer's offset from that descriptor's
/// first byte, unused slots 0. A launch reaching more is refused: a wide one is run narrower (`slots_taken`).
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
#[derive(Clone)]
pub struct DeviceSlots {
    pub buffers: Vec<rerail_device::device::Buffer>,
    pub row: [u32; 2 * crate::descriptor::BLOCK_SLOTS],
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
impl Default for DeviceSlots {
    fn default() -> DeviceSlots {
        DeviceSlots { buffers: Vec::new(), row: [0; 2 * crate::descriptor::BLOCK_SLOTS] }
    }
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
impl DeviceSlots {
    /// `buffer`, holding the block of reference `r` from its first byte, bound once a descriptor.
    fn bind(&mut self, r: u64, buffer: rerail_device::device::Buffer) -> Result<(), String> {
        let d = (r >> 32) as u32;
        if (0..self.buffers.len()).any(|k| self.row[2 * k] == d) {
            return Ok(());
        }
        let k = self.buffers.len();
        if k == crate::descriptor::BLOCK_SLOTS {
            return Err(format!("a launch reaching more than the {} blocks a kernel binds (decision 0749)", crate::descriptor::BLOCK_SLOTS));
        }
        // A range of a larger buffer (a chunk of a region, decision 0749 3'a) binds that buffer whole, at the offset
        // its first byte has in the descriptor: every block of the descriptor then resolves within it, whichever was
        // bound first.
        let off = (r as u32 as u64).checked_sub(buffer.offset()).ok_or_else(|| format!("a buffer at {} of its whole, past its block's offset {} in descriptor {d}", buffer.offset(), r as u32))?;
        (self.row[2 * k], self.row[2 * k + 1]) = (d, off as u32);
        self.buffers.push(buffer.whole());
        Ok(())
    }
}

/// How many of a kernel's slots a launch's `rows` (its CPU rows, over `pins`) take: its blocks' descriptors, each once.
/// More than `descriptor::BLOCK_SLOTS` cannot be bound: such a launch runs as narrower ones (decision 0749 rule 2).
pub fn slots_taken(rows: &[Desc], pins: &[&BlockPin]) -> usize {
    let mut ds: Vec<u32> = Vec::new();
    for d in rows.iter().filter_map(|d| pins.iter().find(|p| p.addr() as u64 == d.addr)).filter_map(|p| crate::descriptor::of_address(p.addr())).map(|r| (r >> 32) as u32) {
        if !ds.contains(&d) {
            ds.push(d);
        }
    }
    ds.len()
}

/// A device's descriptor table rows for `rows` (a launch's CPU rows, over `pins`): each block's reference (its
/// descriptor and offset, decision 0749), its buffer the block's own (`Block::device_buffer`: its memory wrapped in
/// place, nothing uploaded), and the length that buffer covers. With the slots that bind those buffers.
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub fn device_rows(rows: &[Desc], pins: &[&BlockPin], device: &rerail_device::device::Device) -> Result<(Vec<Desc>, DeviceSlots), String> {
    let mut out = Vec::with_capacity(rows.len() + 1);
    let mut slots = DeviceSlots::default();
    for d in rows {
        let pin = pins.iter().find(|p| p.addr() as u64 == d.addr).ok_or_else(|| format!("descriptor table row #{} names memory the launch did not pin", d.id))?;
        let b = pin.block();
        let buffer = b.device_buffer(device)?;
        let r = crate::descriptor::of_address(pin.addr()).ok_or_else(|| format!("block #{}: of no descriptor (decision 0740)", d.id))?;
        let len = b.kept_device_buffer(device).map_or(d.len, |(_, n)| (n as u64).min(d.len));
        slots.bind(r, buffer)?;
        out.push(Desc { addr: r, len, ..*d });
    }
    with_work_row(&mut out);
    Ok((out, slots))
}

/// A device table's row of id `WORK_ROW`: the launch's `kind::WORK` block, when it pins one (the validation mode),
/// again under the largest id, so it is the table's last row and a kernel finds it by one load (`<ukl/delta/op.h>`'s
/// `delta_work`). Its own row stays where its id puts it.
pub const WORK_ROW: u32 = u32::MAX;

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
fn with_work_row(rows: &mut Vec<Desc>) {
    if let Some(w) = rows.iter().find(|d| d.kind == crate::block::kind::WORK).copied() {
        rows.push(Desc { id: WORK_ROW, ..w });
    }
}

/// A launch's table rows in memory domain `domain` (a discrete GPU's, 1 and up: decision 0440 §7.2): each block's
/// reference, as on the host's (decision 0749), its slot bound to its replica's buffer there (`Directory::replicate`,
/// `BlockPin::copy_buffer`), its length the block's. Refused when a block the launch reaches has no replica there.
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub fn device_rows_in(rows: &[Desc], pins: &[&BlockPin], domain: u32) -> Result<(Vec<Desc>, DeviceSlots), String> {
    assert_ne!(domain, 0, "the host's memory: the rows as they are (`device_rows` wraps them in place)");
    let mut out = Vec::with_capacity(rows.len() + 1);
    let mut slots = DeviceSlots::default();
    for d in rows {
        let pin = pins.iter().find(|p| p.addr() as u64 == d.addr).ok_or_else(|| format!("descriptor table row #{} names memory the launch did not pin", d.id))?;
        if !pin.has_copy_in(domain) {
            return Err(format!("block #{} has no replica in domain {domain}", d.id));
        }
        let buffer = pin.copy_buffer(domain).ok_or_else(|| format!("block #{}: its replica in domain {domain} has no buffer", d.id))?;
        let r = crate::descriptor::of_address(pin.addr()).ok_or_else(|| format!("block #{}: of no descriptor (decision 0740)", d.id))?;
        slots.bind(r, buffer)?;
        out.push(Desc { addr: r, ..*d });
    }
    with_work_row(&mut out);
    Ok((out, slots))
}

/// A launch's descriptor table on a device (E2: a kernel follows a reference through its own device's table): the same
/// rows as its CPU table, each block's address the device's (`device_rows`), in a block of its own that the kernel
/// binds, and the buffers the kernel reaches through it. It reads the launch's blocks, so it lives no longer than the
/// launch's pins: the caller keeps the launch until the device's work completes.
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub struct DeviceTable<'l> {
    _pins: std::marker::PhantomData<&'l BlockPin>,
    pin: BlockPin,
    /// Where the table lies in its block.
    pub at: u64,
    /// The table block's buffer, to bind.
    pub buffer: rerail_device::device::Buffer,
    /// The blocks' slots, which the kernel binds and resolves its rows' references against.
    pub slots: DeviceSlots,
    /// The memory domain it and the blocks it names lie in (0: the host's).
    pub domain: u32,
    /// Its block's region, when placed in a device's domain (`device_table_in`).
    _placed: Option<crate::region::Shared<u8>>,
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
impl DeviceTable<'_> {
    /// Hands the table's block to the device (E1): read by `op` until `fence` completes, as the launch's slots are
    /// (`Launch::to_fence`, after this: the table reads the launch's pins).
    pub fn to_fence(self, fence: &std::sync::Arc<crate::ledger::Fence>, op: &'static str) -> Result<(), String> {
        // The fence holds the block (its pin's GPU use) and its region with it, its copy there, until it completes.
        let DeviceTable { pin, domain, _placed, .. } = self;
        let r = pin.to_fence(fence, op, domain).map_err(|(_, e)| e);
        if let Some(p) = _placed {
            fence.on_complete(Box::new(move || drop(p)));
        }
        r
    }

    /// Its rows, by id ascending, as the device reads them.
    pub fn rows(&self) -> &[Desc] {
        let b = self.pin.bytes();
        let n = word::<u64>(b, self.at as usize) as usize;
        words::<Desc>(b, self.at as usize + 8, n)
    }
}

/// A launch's table (`table`, over `pins`: every block it pins) on `device`.
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub fn device_table<'l>(table: &Table<'l>, pins: &[&'l BlockPin], device: &rerail_device::device::Device) -> Result<DeviceTable<'l>, String> {
    use crate::block::{Block, PAGE, kind};
    let (rows, slots) = device_rows(table.rows(), pins, device)?;
    let block = std::sync::Arc::new(Block::anon(kind::DESC, BODY_AT + table_bytes(&rows) + PAGE));
    let at = block.alloc(table_bytes(&rows), 64);
    {
        let mut w = crate::region::pin_block(&block, "device descriptor table", true).expect("a new block is unused");
        write_table(&mut w.bytes_mut().expect("a write pin")[at..], &rows);
    }
    let pin = crate::region::pin_block(&block, "device descriptor table", false).expect("the table is the launch's");
    let buffer = block.device_buffer(device)?;
    Ok(DeviceTable { _pins: std::marker::PhantomData, pin, at: at as u64, buffer, slots, domain: 0, _placed: None })
}

/// A launch's table in memory domain `domain` (a discrete GPU's, 1 and up, on `shared`'s device): its rows each
/// block's replica's address there (`device_rows_in`), its own block placed there too (`region::DeviceCopy`), made on
/// the host and brought to its copy when it is handed to the fence (`DeviceTable::to_fence`), as every block a kernel
/// there reads is. The kernel binds the copy, and reaches the replicas' buffers.
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub fn device_table_in<'l>(table: &Table<'l>, pins: &[&'l BlockPin], domain: u32, shared: &'static rerail_device::shared::Shared) -> Result<DeviceTable<'l>, String> {
    use crate::block::{Block, PAGE, kind};
    let (rows, slots) = device_rows_in(table.rows(), pins, domain)?;
    let block = std::sync::Arc::new(Block::anon(kind::DESC, BODY_AT + table_bytes(&rows) + PAGE));
    let at = block.alloc(table_bytes(&rows), 64);
    {
        let mut w = crate::region::pin_block(&block, "device descriptor table", true).expect("a new block is unused");
        write_table(&mut w.bytes_mut().expect("a write pin")[at..], &rows);
    }
    // The block's region, placed in the domain, lives with the table: its copy is the region's.
    let placed = crate::region::whole(&block);
    let copy = crate::region::DeviceCopy::new(shared, block.reserved());
    let buffer = crate::region::Mirror::device_buffer(&copy).expect("a device copy has its buffer");
    placed.region().mirror_in(domain, Box::new(copy));
    let pin = crate::region::pin_block(&block, "device descriptor table", false).expect("the table is the launch's");
    Ok(DeviceTable { _pins: std::marker::PhantomData, pin, at: at as u64, buffer, slots, domain, _placed: Some(placed) })
}

/// A descriptor table's device reads, in UKL (decision 0440: every backend's): a row as `Desc` lies, its `ref` the
/// block's reference (decision 0749: its descriptor in the top 32 bits, its offset below), resolved against the
/// launch's bound blocks (`<ukl/delta/op.h>`'s `blk`), and the row of an id, found as `Table::row` finds it (the rows
/// by id ascending). After `<ukl/backend.h>`.
pub const DESC_READS: &str = r#"
#include <ukl/clif.h>
typedef struct DescRow { uint32_t id; uint32_t kind; uint64_t version; uint64_t ref; uint64_t len; } DescRow;
// The id of the row naming a launch's count of its state reads (`gens::WORK_ROW`): the last row, when there is one.
#define DESC_WORK_ROW 0xFFFFFFFFu
UKL_STATIC_ASSERT(sizeof(DescRow) == 32, "DescRow: gens::Desc's size");
// Block `id`'s row in the table at `t` (its row count, then its rows), or none (0) when the launch cannot reach it.
// The search is of 32 bits (a launch's rows are far fewer than 2^32; the count's low word, every device little-endian):
// of 64, a lane's search was 64-bit operations in vector code.
UKL_INLINE CLIF_BLOCK_SPACE const DescRow* desc_row(CLIF_BLOCK_SPACE const uint8_t* t, uint32_t id) {
    uint32_t n = *(CLIF_BLOCK_SPACE const uint32_t*)t;
    CLIF_BLOCK_SPACE const DescRow* rows = (CLIF_BLOCK_SPACE const DescRow*)(t + 8);
    uint32_t lo = 0u, hi = n;
    while (lo < hi) {
        uint32_t m = (lo + hi) / 2u;
        if (rows[m].id < id) lo = m + 1u; else hi = m;
    }
    return lo < n && rows[lo].id == id ? rows + lo : 0;
}
"#;

/// The CPU's descriptor table of one launch, as a twin follows it: an id gives the bytes of a block pinned for the
/// launch, where they lie. Made over the table's own pinned block and the pins of every block it names; each row is
/// checked to be one of those pins, so a row cannot name memory the launch has not pinned.
pub struct Table<'a> {
    rows: &'a [Desc],
    pins: &'a [BlockPin],
    written: &'a [u64],
    /// Where the launch's state reads are counted (`Reach::reads`): the executor's validation mode's.
    reads: Option<&'a core::sync::atomic::AtomicU64>,
    walked: Option<&'a core::sync::atomic::AtomicU64>,
    unfolded: Option<&'a core::sync::atomic::AtomicU64>,
}

impl<'a> Table<'a> {
    /// The table written at `at` in `table`'s bytes, over `pins` (read), and `written`, the addresses of the
    /// launch's slots pinned to write: their rows are in the table (O§2: "per block id it can reach (its slots, and
    /// what they refer to, transitively)"), and a host read of one through it finds none (its writer reads it through
    /// its own slot). Panics on a row neither holds.
    pub fn new(table: &'a BlockPin, at: usize, pins: &'a [BlockPin], written: &'a [u64]) -> Table<'a> {
        let rows = rerail_delta_core::table::rows_at(table.bytes(), at);
        for d in rows {
            assert!(
                pins.iter().any(|p| p.addr() as u64 == d.addr && p.len() as u64 == d.len) || written.contains(&d.addr),
                "descriptor table row #{} names memory the launch did not pin",
                d.id
            );
        }
        Table { rows, pins, written, reads: None, walked: None, unfolded: None }
    }

    /// The same table, every state chained through it counting its reads into `reads`.
    pub fn counting(self, reads: &'a core::sync::atomic::AtomicU64) -> Table<'a> {
        Table { reads: Some(reads), ..self }
    }

    /// The same table, the rows its launch's probes and walks examine counted into `walked` (P1's touched rows).
    pub fn walking(self, walked: &'a core::sync::atomic::AtomicU64) -> Table<'a> {
        Table { walked: Some(walked), ..self }
    }

    /// The same table, its probes' reads of versions no fold has removed yet counted into `unfolded` (the trace's
    /// log-structured work, `Reach::unfolded`).
    pub fn unfolding(self, unfolded: &'a core::sync::atomic::AtomicU64) -> Table<'a> {
        Table { unfolded: Some(unfolded), ..self }
    }

    /// `n` rows walked, where the table counts them (a walk of a relation's rows that is no probe of a state: a
    /// change's ids, a round's runs).
    pub fn walk(&self, n: u64) {
        if let Some(r) = self.walked {
            r.fetch_add(n, core::sync::atomic::Ordering::Relaxed);
        }
    }

    /// `n` reads counted, where the table counts them (a read of a block that is no trace's state: a cache's
    /// probes, `rerail_delta_twins::cache::find_probed`).
    pub fn touch(&self, n: u64) {
        if let Some(r) = self.reads {
            r.fetch_add(n, core::sync::atomic::Ordering::Relaxed);
        }
    }

    /// Whether block `id` is a slot of the launch pinned to write.
    pub fn is_written(&self, id: Id) -> bool {
        self.row(id).is_some_and(|d| self.written.contains(&d.addr))
    }

    /// Its rows, by id ascending.
    pub fn rows(&self) -> &'a [Desc] {
        self.rows
    }

    /// Block `id`'s row.
    pub fn row(&self, id: Id) -> Option<&'a Desc> {
        rerail_delta_core::table::row(self.rows, id)
    }

    /// Block `id`'s bytes, in place: `None` when the launch cannot reach it.
    pub fn block(&self, id: Id) -> Option<&'a [u8]> {
        let d = self.row(id)?;
        self.pins.iter().find(|p| p.addr() as u64 == d.addr).map(|p| p.bytes())
    }
}

/// The host's table as a read follows a reference (`Reach`): a block it pinned for the launch, in place.
impl Reach for Table<'_> {
    fn block(&self, id: Id) -> Option<&[u8]> {
        Table::block(self, id)
    }
    fn reads(&self) -> Option<&core::sync::atomic::AtomicU64> {
        self.reads
    }
    fn walked(&self) -> Option<&core::sync::atomic::AtomicU64> {
        self.walked
    }
    fn unfolded(&self) -> Option<&core::sync::atomic::AtomicU64> {
        self.unfolded
    }
}
