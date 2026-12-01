//! References inside a block: each one relative to its own address (Boost's `offset_ptr`, MLDB's `MappedPtr`).
//! A range that holds both a reference and its target can be moved by `memcpy` with nothing to fix up.

use crate::KernelField;
use std::marker::PhantomData;
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering::Relaxed};

/// One `T`, or none (offset 0: a reference never points at itself).
#[repr(C)]
pub struct Ptr<T> {
    pub off: AtomicI64,
    _t: PhantomData<fn() -> T>,
}

crate::pod_struct!(Ptr<T> where [T: 'static] { off, _t });

impl<T> Ptr<T> {
    #[inline]
    pub fn is_null(&self) -> bool {
        self.off.load(Relaxed) == 0
    }

    #[inline]
    pub fn get(&self) -> Option<&T> {
        let off = self.off.load(Relaxed);
        if off == 0 {
            return None;
        }
        Some(unsafe { &*((self as *const Self as *const u8).offset(off as isize) as *const T) })
    }

    /// # Safety
    /// `this` and `target` are in the same mapping.
    pub unsafe fn set(this: *const Self, target: *const T) {
        unsafe { (*this).off.store(target as isize as i64 - this as isize as i64, Relaxed) };
    }
}

impl<T: KernelField> KernelField for Ptr<T> {
    fn ty() -> String {
        "Ptr".into()
    }
    fn empty() -> Self {
        Ptr { off: AtomicI64::new(0), _t: PhantomData }
    }
    fn deps(out: &mut Vec<String>) {
        T::deps(out);
        let s = "typedef struct Ptr {\n    int64_t off;\n} Ptr;\nUKL_STATIC_ASSERT(sizeof(Ptr) == 8, \"Ptr: size\");\n".to_string();
        if !out.contains(&s) {
            out.push(s);
        }
    }
}

/// `len` items of `T`, starting `off` bytes from the span's own address.
#[repr(C)]
pub struct Span<T> {
    pub off: AtomicI64,
    pub len: AtomicU64,
    _t: PhantomData<fn() -> T>,
}

crate::pod_struct!(Span<T> where [T: 'static] { off, len, _t });

impl<T> Span<T> {
    #[inline]
    pub fn len(&self) -> usize {
        self.len.load(Relaxed) as usize
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline]
    pub fn as_ptr(&self) -> *const T {
        unsafe { (self as *const Self as *const u8).offset(self.off.load(Relaxed) as isize) as *const T }
    }

    #[inline]
    pub fn as_slice(&self) -> &[T] {
        let n = self.len();
        if n == 0 {
            return &[];
        }
        unsafe { std::slice::from_raw_parts(self.as_ptr(), n) }
    }

    /// The items, writable: for the one writer of an open block.
    ///
    /// # Safety
    /// The block is open, and no other thread writes these items.
    #[allow(clippy::mut_from_ref)]
    #[inline]
    pub unsafe fn as_mut_slice(&self) -> &mut [T] {
        let n = self.len();
        if n == 0 {
            return &mut [];
        }
        unsafe { std::slice::from_raw_parts_mut(self.as_ptr() as *mut T, n) }
    }

    /// # Safety
    /// `this` and `target` are in the same mapping.
    pub unsafe fn set(this: *const Self, target: *const T, len: usize) {
        unsafe {
            (*this).off.store(target as isize as i64 - this as isize as i64, Relaxed);
            (*this).len.store(len as u64, Relaxed);
        }
    }
}

impl<T: KernelField> KernelField for Span<T> {
    fn ty() -> String {
        "Span".into()
    }
    fn empty() -> Self {
        Span { off: AtomicI64::new(0), len: AtomicU64::new(0), _t: PhantomData }
    }
    fn deps(out: &mut Vec<String>) {
        T::deps(out);
        let s = "typedef struct Span {\n    int64_t off;\n    uint64_t len;\n} Span;\nUKL_STATIC_ASSERT(sizeof(Span) == 16, \"Span: size\");\n".to_string();
        if !out.contains(&s) {
            out.push(s);
        }
    }
}

/// A reference into another slab than the one it lies in (decision 0749): that slab's slot among those the reading
/// launch binds, and a byte offset in it. One 64-bit word, the slot in its top 8 bits; 0 is none (slot 0 is the
/// launch's own block, whose offset 0 is its header, never a target). A kernel resolves it against its bound slots
/// into a pointer it holds in a register (`ukl_slab_at`), once, before its inner loops; nothing stores the pointer.
/// No device address is a `SlabRef`, or can be made one: the only way to another slab is its slot.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SlabRef(u64);

crate::pod_struct!(SlabRef(0));
rerail_device::pod_struct!(SlabRef(0));

impl SlabRef {
    /// The most slots a launch binds (`UKL_SLAB_SLOTS`), and so a slot's bound.
    pub const SLOTS: u32 = 8;
    /// The most bytes into a slab a `SlabRef` reaches.
    pub const MAX_OFFSET: u64 = (1 << 56) - 1;

    pub const NONE: SlabRef = SlabRef(0);

    /// `offset` bytes into the slab bound at `slot`.
    pub fn new(slot: u32, offset: u64) -> SlabRef {
        assert!(slot < Self::SLOTS, "slab slot {slot}: past {}", Self::SLOTS);
        assert!(offset <= Self::MAX_OFFSET, "offset {offset} past a slab's reach");
        assert!(slot != 0 || offset != 0, "slot 0's offset 0 is none");
        SlabRef(u64::from(slot) << 56 | offset)
    }

    pub fn is_none(self) -> bool {
        self.0 == 0
    }

    pub fn slot(self) -> u32 {
        (self.0 >> 56) as u32
    }

    pub fn offset(self) -> u64 {
        self.0 & Self::MAX_OFFSET
    }
}

impl KernelField for SlabRef {
    fn ty() -> String {
        "SlabRef".into()
    }
    fn empty() -> Self {
        SlabRef(0)
    }
    fn deps(out: &mut Vec<String>) {
        let s = "typedef uint64_t SlabRef;\n".to_string();
        if !out.contains(&s) {
            out.push(s);
        }
    }
}
