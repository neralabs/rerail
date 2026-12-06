//! A region that grows without moving (decision 0173 §3): at most 32 extents, each twice the one before, so an item,
//! once placed, keeps its address while the region grows. An index is found in its extent with one count of leading
//! zeros. A built image is laid out as one extent a region (`Writer`); this form is for regions growing in memory.

pub struct Extents<T> {
    /// The first extent holds `1 << shift` items.
    shift: u32,
    ext: Vec<Vec<T>>,
    len: usize,
}

impl<T: Copy> Clone for Extents<T> {
    fn clone(&self) -> Self {
        // Each extent k holds `1 << (shift + k)` items: `Vec::clone` shrinks capacity to `len`, which would cause
        // `push` to spill early into extent k+1 and disagree with `place(i)`. Preserve each extent's full capacity.
        let ext = self
            .ext
            .iter()
            .enumerate()
            .map(|(k, e)| {
                let mut copy = Vec::with_capacity(1usize << (self.shift as usize + k));
                copy.extend_from_slice(e);
                copy
            })
            .collect();
        Extents { shift: self.shift, ext, len: self.len }
    }
}

pub const MAX_EXTENTS: usize = 32;

impl<T: Copy> Extents<T> {
    pub fn new(shift: u32) -> Extents<T> {
        Extents { shift, ext: Vec::new(), len: 0 }
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    fn last_cap(&self) -> usize {
        1usize << (self.shift as usize + self.ext.len() - 1)
    }
    fn grow(&mut self) {
        let k = self.ext.len();
        assert!(k < MAX_EXTENTS, "a region of more than {MAX_EXTENTS} extents");
        self.ext.push(Vec::with_capacity(1 << (self.shift as usize + k)));
    }
    pub fn push(&mut self, x: T) {
        if self.ext.is_empty() || self.ext.last().expect("an extent").len() == self.last_cap() {
            self.grow();
        }
        self.ext.last_mut().expect("an extent").push(x);
        self.len += 1;
    }
    /// Appends `xs`, filling the last extent, then new ones: never a copy of what is held.
    pub fn extend(&mut self, mut xs: &[T]) {
        while !xs.is_empty() {
            if self.ext.is_empty() || self.ext.last().expect("an extent").len() == self.last_cap() {
                self.grow();
            }
            let cap = self.last_cap();
            let last = self.ext.last_mut().expect("an extent");
            let n = (cap - last.len()).min(xs.len());
            last.extend_from_slice(&xs[..n]);
            xs = &xs[n..];
            self.len += n;
        }
    }
    /// Drops the items from `n` on (a write abandoned part way); what is left keeps its addresses.
    pub fn truncate(&mut self, n: usize) {
        while self.len > n {
            let last = self.ext.last_mut().expect("an extent");
            let cut = (self.len - n).min(last.len());
            last.truncate(last.len() - cut);
            self.len -= cut;
            if last.is_empty() {
                self.ext.pop();
            }
        }
    }
    /// Extent and offset of index `i`: extent k holds [(2^k − 1)·first, (2^(k+1) − 1)·first).
    #[inline]
    fn place(&self, i: usize) -> (usize, usize) {
        let q = (i >> self.shift) + 1;
        let k = (usize::BITS - 1 - q.leading_zeros()) as usize;
        (k, i - (((1usize << k) - 1) << self.shift))
    }
    #[inline]
    pub fn get(&self, i: usize) -> T {
        assert!(i < self.len, "index {i} of {}", self.len);
        let (k, at) = self.place(i);
        self.ext[k][at]
    }
    pub fn set(&mut self, i: usize, x: T) {
        assert!(i < self.len, "index {i} of {}", self.len);
        let (k, at) = self.place(i);
        self.ext[k][at] = x;
    }
    /// The extents in order: a reader walks these, not indexes.
    pub fn extents(&self) -> impl Iterator<Item = &[T]> {
        self.ext.iter().map(Vec::as_slice)
    }
    pub fn extent_count(&self) -> usize {
        self.ext.len()
    }
    /// The address of item `i`: stable for as long as the region lives.
    pub fn address(&self, i: usize) -> *const T {
        let (k, at) = self.place(i);
        &self.ext[k][at]
    }
}
