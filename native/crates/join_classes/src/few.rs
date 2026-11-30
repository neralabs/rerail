//! A list of at most `N` values held where it is (`Few`): what a part's setup holds of its stage's record (its keys,
//! columns, operations, binds), bounded as the record's fields are, so a class is set up with nothing on the heap.

use core::mem::MaybeUninit;

/// At most `N` values, in place: its first `n` written, the rest never read. One past `N` is a fault: a setup's maker
/// holds its record to the bounds first.
pub struct Few<T, const N: usize> {
    n: usize,
    v: [MaybeUninit<T>; N],
}

impl<T, const N: usize> Few<T, N> {
    #[inline(always)]
    pub const fn new() -> Self {
        // SAFETY: an array of `MaybeUninit`s is itself one, uninit.
        Few { n: 0, v: unsafe { MaybeUninit::<[MaybeUninit<T>; N]>::uninit().assume_init() } }
    }

    /// `x` after its values: a fault past `N` (a setup's caller checks its record's bounds first).
    #[inline(always)]
    pub fn push(&mut self, x: T) {
        assert!(self.n < N, "a list of {N} at most");
        self.v[self.n].write(x);
        self.n += 1;
    }

    /// Whether it holds `N`.
    #[inline(always)]
    pub fn is_full(&self) -> bool {
        self.n == N
    }

    /// Whether `k` more fit.
    #[inline(always)]
    pub fn room_for(&self, k: usize) -> bool {
        self.n + k <= N
    }

    #[inline(always)]
    pub fn clear(&mut self) {
        self.truncate(0);
    }

    #[inline(always)]
    pub fn truncate(&mut self, n: usize) {
        if n >= self.n {
            return;
        }
        let tail: *mut [T] = &mut self[n..];
        self.n = n;
        // SAFETY: values `[n, old n)` were written and are no longer its own.
        unsafe { core::ptr::drop_in_place(tail) };
    }
}

impl<T: Copy, const N: usize> Few<T, N> {
    /// The values of `s`, which has at most `N`.
    #[inline(always)]
    pub fn of(s: &[T]) -> Self {
        let mut f = Self::new();
        f.extend_from_slice(s);
        f
    }

    #[inline(always)]
    pub fn extend_from_slice(&mut self, s: &[T]) {
        assert!(self.n + s.len() <= N, "a list of {N} at most");
        for (d, &x) in self.v[self.n..self.n + s.len()].iter_mut().zip(s) {
            d.write(x);
        }
        self.n += s.len();
    }
}

impl<T, const N: usize> Drop for Few<T, N> {
    #[inline(always)]
    fn drop(&mut self) {
        if core::mem::needs_drop::<T>() {
            self.clear();
        }
    }
}

impl<T, const N: usize> core::ops::Deref for Few<T, N> {
    type Target = [T];
    #[inline(always)]
    fn deref(&self) -> &[T] {
        // SAFETY: its first `n` values are written (`push`, `extend_from_slice`).
        unsafe { core::slice::from_raw_parts(self.v.as_ptr().cast::<T>(), self.n) }
    }
}

impl<T, const N: usize> core::ops::DerefMut for Few<T, N> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut [T] {
        // SAFETY: as `deref`'s.
        unsafe { core::slice::from_raw_parts_mut(self.v.as_mut_ptr().cast::<T>(), self.n) }
    }
}

impl<T: Clone, const N: usize> Clone for Few<T, N> {
    #[inline(always)]
    fn clone(&self) -> Self {
        self.iter().cloned().collect()
    }
}

impl<T, const N: usize> Default for Few<T, N> {
    #[inline(always)]
    fn default() -> Self {
        Self::new()
    }
}

impl<T: core::fmt::Debug, const N: usize> core::fmt::Debug for Few<T, N> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl<T: PartialEq, const N: usize> PartialEq for Few<T, N> {
    fn eq(&self, o: &Self) -> bool {
        **self == **o
    }
}

impl<T: Eq, const N: usize> Eq for Few<T, N> {}

impl<T, const N: usize> FromIterator<T> for Few<T, N> {
    #[inline(always)]
    fn from_iter<I: IntoIterator<Item = T>>(it: I) -> Self {
        let mut f = Self::new();
        f.extend(it);
        f
    }
}

impl<T, const N: usize> Extend<T> for Few<T, N> {
    #[inline(always)]
    fn extend<I: IntoIterator<Item = T>>(&mut self, it: I) {
        for x in it {
            self.push(x);
        }
    }
}

impl<'a, T, const N: usize> IntoIterator for &'a Few<T, N> {
    type Item = &'a T;
    type IntoIter = core::slice::Iter<'a, T>;
    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// Its values, by value, in order (`Few::into_iter`).
pub struct IntoIter<T, const N: usize> {
    f: core::mem::ManuallyDrop<Few<T, N>>,
    at: usize,
}

impl<T, const N: usize> Iterator for IntoIter<T, N> {
    type Item = T;
    #[inline(always)]
    fn next(&mut self) -> Option<T> {
        (self.at < self.f.n).then(|| {
            self.at += 1;
            // SAFETY: value `at` is written, and read once: the iterator owns them past `at`.
            unsafe { self.f.v[self.at - 1].assume_init_read() }
        })
    }
}

impl<T, const N: usize> Drop for IntoIter<T, N> {
    fn drop(&mut self) {
        if core::mem::needs_drop::<T>() {
            let n = self.f.n;
            for x in &mut self.f.v[self.at..n] {
                // SAFETY: the values not yet given are written, and dropped once.
                unsafe { x.assume_init_drop() };
            }
        }
    }
}

impl<T, const N: usize> IntoIterator for Few<T, N> {
    type Item = T;
    type IntoIter = IntoIter<T, N>;
    #[inline(always)]
    fn into_iter(self) -> IntoIter<T, N> {
        IntoIter { f: core::mem::ManuallyDrop::new(self), at: 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Values pushed, collected or extended read back in order; past its bound, a fault.
    #[test]
    fn a_few_holds_its_values_in_order() {
        let mut f: Few<u32, 4> = (1..3).collect();
        f.push(7);
        assert_eq!(&f[..], &[1, 2, 7]);
        assert!(f.room_for(1) && !f.room_for(2));
        f.truncate(1);
        f.extend_from_slice(&[5, 6]);
        assert_eq!(&f[..], &[1, 5, 6]);
        assert!(std::panic::catch_unwind(|| Few::<u32, 2>::of(&[1, 2, 3])).is_err());
    }
}
