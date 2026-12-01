//! A loaded tape's one home (decision 0353 step 4a): a room in a residency slab, a GPU-shareable chunk block, which
//! the store's load writes the tape into once (format 16 and 16z as stored) and every reader reads in place: the
//! host's facts and matchers, the JIT and the kernels. A host without a device, or a pool that refuses the room, keeps
//! the tape in a vector of its own.
//!
//! The placer (`place`, and `placer` as the store's reads take it): moved here from `lang` (decision 0736, B4), so
//! a crate below `lang` places a read as the engine does.

use rerail_tape_format::home::{Home, Room};

/// A slab's room, held: the slab lives as long as a tape placed in it.
struct SlabRoom {
    slab: std::sync::Arc<crate::Slab>,
    at: usize,
    len: usize,
}

impl std::fmt::Debug for SlabRoom {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "SlabRoom {{ slab: {}, at: {}, len: {} }}", self.slab.id, self.at, self.len)
    }
}

impl Room for SlabRoom {
    #[inline]
    fn bytes(&self) -> &[u8] {
        // SAFETY: the room `tape_room` gave this tape alone, written by `place` before the room was shared and never
        // again; the slab is held.
        unsafe { std::slice::from_raw_parts(self.slab.host().add(self.at), self.len) }
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The device the slabs are on, where this run reads tapes on one: the process's, whatever its backend (decision 0440
/// step C), unless the run is bound to the CPU (`rerail_blocks::alloc::run_device` is `No`). A CPU run's tapes and
/// sources are read by the host alone, so they take no room of the device's pool and are copied into none: a CPU run
/// leased the residency's 64 MB slab for them (t57 §8, the cost case `a_cpu_run_leases_no_device_memory`).
pub fn device() -> Option<&'static rerail_device::device::Device> {
    if rerail_blocks::alloc::run_device() == rerail_blocks::alloc::Device::No {
        return None;
    }
    crate::device().ok()
}

/// The home `bytes` lie in, as a views' directory names it (`view_reads::ViewHome`, decision 0353 step 3 on the CPU):
/// its identity (the same for every tape of one slab), its host address, the offset of `bytes` in it, and where a
/// device reads it (its device address and its slab's buffer, which a pass that reads it makes resident). A room that
/// is no slab's, or no room (a tape or lines in a vector of their own), is a home of its own at `bytes`, which no
/// device reads.
pub struct HomeOf {
    pub id: usize,
    pub host: u64,
    pub at: u64,
    pub device: Option<(u64, rerail_device::device::Buffer)>,
}

pub fn home_of(room: Option<&std::sync::Arc<dyn Room>>, bytes: &[u8]) -> HomeOf {
    if let Some(r) = room.and_then(|r| r.as_any().downcast_ref::<SlabRoom>()) {
        let slab = &r.slab;
        let host = slab.host() as usize;
        // Bytes outside the room are no slab's: a home of their own.
        let held = r.bytes().as_ptr_range();
        if let Some(at) = (bytes.as_ptr() as usize).checked_sub(host)
            && bytes.as_ptr() >= held.start
            && bytes.as_ptr_range().end <= held.end
        {
            let buffer = slab.device_buffer();
            let device = buffer.device_address().map(|address| (address, buffer.clone()));
            // A row names this home by its descriptor; reads.rs takes its device base only to measure a cache's offset.
            // address (0740): the slab's device base, never written into a row
            return HomeOf { id: host, host: host as u64, at: at as u64, device };
        }
    }
    let host = bytes.as_ptr() as usize;
    HomeOf {
        id: host,
        host: host as u64,
        at: 0,
        device: None,
    }
}

/// Whether a device reads tapes, so a tape it reads lies in a slab's room (`place`, `rooms`).
pub fn reads_tapes() -> bool {
    device().is_some()
}

/// `len` bytes written by `fill` into their home: a slab's room where the run reads tapes on a device (`device`) and
/// its pool gives one, else a vector.
pub fn place(len: usize, fill: impl FnOnce(&mut [u8]) -> std::io::Result<()>) -> std::io::Result<Home> {
    let mut fill = Some(fill);
    if let Some(home) = place_in_room(len, |out| fill.take().expect("filled once")(out))? {
        return Ok(home);
    }
    // A device that refused the room (its budget spent): the tape is read apart, and a batch of it makes its views
    // (`device_chunk::views_in_place`).
    let mut v = rerail_tape_format::Vector::with_capacity(len);
    v.resize(len, 0);
    fill.take().expect("filled once")(&mut v)?;
    Ok(Home::from(v))
}

/// `len` bytes written by `fill` into a slab's room, where there is a device and its pool gives one; else `None`, and
/// `fill` is not called.
pub fn place_in_room(len: usize, fill: impl FnOnce(&mut [u8]) -> std::io::Result<()>) -> std::io::Result<Option<Home>> {
    if device().is_some() {
        // A word of room past the tape: the device's reads load a whole word where a value ends (`clif_word`).
        let Ok((slab, at)) = crate::tape_room(len + 16) else {
            rerail_prof::code_rule_dsl::prof::count("tape.room_refused", 1);
            return Ok(None);
        };
        // SAFETY: `at..at + len` is this room's alone, inside the slab's mapping; nothing reads it before `fill`
        // returns.
        let out = unsafe { std::slice::from_raw_parts_mut(slab.host().add(at), len) };
        fill(out)?;
        rerail_prof::code_rule_dsl::prof::count("tape.placed", 1);
        return Ok(Some(Home::Placed(std::sync::Arc::new(SlabRoom { slab, at, len }))));
    }
    let _ = (len, fill);
    Ok(None)
}

/// Where a writer writes its tapes where a device reads them (decision 0353 step 4a, row 17): regions of the tape
/// slabs, which a parser writes its tape into as it goes and gives the tape out of where it lies (`Region::give`).
/// `None` without a device: a writer's tape is its own vector, as `place`'s is.
pub fn rooms() -> Option<std::sync::Arc<dyn rerail_tape_format::home::Rooms>> {
    if device().is_some() {
        return Some(std::sync::Arc::new(SlabRooms));
    }
    None
}

struct SlabRooms;

impl rerail_tape_format::home::Rooms for SlabRooms {
    fn region(&self, len: usize) -> Option<Box<dyn rerail_tape_format::home::Region>> {
        // With a word of room past its last tape (`give`).
        match crate::tape_room(len + 16) {
            Ok((slab, at)) => Some(Box::new(SlabRegion { slab, at, len: len + 16, given: 0 })),
            Err(_) => {
                rerail_prof::code_rule_dsl::prof::count("tape.room_refused", 1);
                None
            }
        }
    }
}

/// A writer's region of a tape slab: `len` bytes at `at`, its first `given` given out as rooms, its last 16 the room
/// past its last tape.
struct SlabRegion {
    slab: std::sync::Arc<crate::Slab>,
    at: usize,
    len: usize,
    given: usize,
}

impl rerail_tape_format::home::Region for SlabRegion {
    fn free(&mut self) -> &mut [u8] {
        // SAFETY: the region's bytes past those given out are its writer's alone, inside the slab's mapping.
        unsafe { std::slice::from_raw_parts_mut(self.slab.host().add(self.at + self.given), (self.len - 16).saturating_sub(self.given)) }
    }

    fn give(&mut self, len: usize) -> std::sync::Arc<dyn Room> {
        let room = SlabRoom { slab: std::sync::Arc::clone(&self.slab), at: self.at + self.given, len };
        // A word of room past the tape, as `place` leaves it: the device's reads load a whole word where a value ends
        // (`clif_word`). The next room starts aligned.
        self.given = (self.given + crate::aligned(len + 16)).min(self.len);
        rerail_prof::code_rule_dsl::prof::count("tape.placed", 1);
        rerail_prof::code_rule_dsl::prof::count("tape.written_in_place", 1);
        std::sync::Arc::new(room)
    }
}

impl Drop for SlabRegion {
    /// The bytes never given out, given back where no room came after the region's.
    fn drop(&mut self) {
        if self.given < self.len {
            self.slab.give_back(self.at, self.len, self.given);
        }
    }
}

/// `range` of the bytes of `room`, where it is a slab's: a room within it, read where it lies (decision 0353 step 4a).
pub fn sub_room(room: &std::sync::Arc<dyn Room>, range: std::ops::Range<usize>) -> Option<std::sync::Arc<dyn Room>> {
    let r = room.as_any().downcast_ref::<SlabRoom>()?;
    (range.end <= r.len).then(|| std::sync::Arc::new(SlabRoom { slab: std::sync::Arc::clone(&r.slab), at: r.at + range.start, len: range.len() }) as std::sync::Arc<dyn Room>)
}

/// `place` as the store's reads take it (`snapshot::Placer`): a file read straight into its home.
pub fn placer(len: usize, fill: &mut dyn FnMut(&mut [u8]) -> std::io::Result<()>) -> std::io::Result<Home> {
    place(len, fill)
}

/// The slab, offset and length of `room`, where it is a slab's (`place`'s): where the device reads its bytes.
pub fn slab_room(room: &std::sync::Arc<dyn Room>) -> Option<(std::sync::Arc<crate::Slab>, usize, usize)> {
    room.as_any().downcast_ref::<SlabRoom>().map(|r| (std::sync::Arc::clone(&r.slab), r.at, r.len))
}

