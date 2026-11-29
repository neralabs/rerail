//! A chunk of bindings: `CHUNK` rows, a column for each of a class's `S` slots, and a live mask.

/// Rows a chunk holds (`rowcode::CHUNK`'s size).
pub const CHUNK: usize = 1024;
/// The live mask's words.
pub const WORDS: usize = CHUNK / 64;

/// Each byte's set bits' places, lowest first (the rest 0).
const BYTE_PLACES: [[u8; 8]; 256] = {
    let mut t = [[0u8; 8]; 256];
    let mut b = 0;
    while b < 256 {
        let (mut i, mut k) = (0, 0);
        while i < 8 {
            if b >> i & 1 != 0 {
                t[b][k] = i as u8;
                k += 1;
            }
            i += 1;
        }
        b += 1;
    }
    t
};

/// `n` rows of `S` slots, column by column, and which of them are live (bit `i % 64` of word `i / 64`).
pub struct Chunk<const S: usize> {
    pub n: usize,
    pub live: [u64; WORDS],
    pub cols: [[i64; CHUNK]; S],
}

impl<const S: usize> Chunk<S> {
    /// An empty chunk, on the heap (`S` columns of `CHUNK` values are too big for a stack).
    pub fn boxed() -> Box<Chunk<S>> {
        // SAFETY: every field is plain integers, any bit pattern a value; `n` is 0 so no row is read before written.
        unsafe { Box::<Chunk<S>>::new_uninit().assume_init() }
    }

    /// Rows [0, n) live, none after.
    pub fn set_all_live(&mut self, n: usize) {
        self.n = n;
        let full = n / 64;
        self.live[..full].fill(!0);
        if full < WORDS {
            self.live[full] = if n % 64 == 0 { 0 } else { (1u64 << (n % 64)) - 1 };
            self.live[full + 1..].fill(0);
        }
    }

    /// Whether row `i` is live.
    #[inline(always)]
    pub fn is_live(&self, i: usize) -> bool {
        self.live[i / 64] >> (i % 64) & 1 != 0
    }

    /// The live rows' count.
    pub fn live_count(&self) -> usize {
        self.live[..self.n.div_ceil(64)].iter().map(|w| w.count_ones() as usize).sum()
    }

    /// Its live rows' places, in order, into `at`: how many. A byte of the mask at a time: its set bits' places
    /// (`BYTE_PLACES`) widened and offset as one 8-lane vector, stored whole and kept as far as the byte's count; a
    /// word all live, its 64 places in one pass.
    #[inline(always)]
    pub fn live_rows(&self, at: &mut [u16; CHUNK]) -> usize {
        let mut n = 0;
        for (k, &w) in self.live[..self.n.div_ceil(64)].iter().enumerate() {
            let base = (k * 64) as u16;
            if w == !0 {
                for (i, a) in at[n..n + 64].iter_mut().enumerate() {
                    *a = base + i as u16;
                }
                n += 64;
                continue;
            }
            for j in 0..8 {
                let b = (w >> (8 * j)) as u8;
                if b == 0 {
                    continue;
                }
                let (p, m) = (&BYTE_PLACES[b as usize], b.count_ones() as usize);
                let off = base + 8 * j as u16;
                if n + 8 <= CHUNK {
                    let lanes: [u16; 8] = core::array::from_fn(|i| off + p[i] as u16);
                    at[n..n + 8].copy_from_slice(&lanes);
                } else {
                    for i in 0..m {
                        at[n + i] = off + p[i] as u16;
                    }
                }
                n += m;
            }
        }
        n
    }

    /// Each live row, in order.
    #[inline(always)]
    pub fn each_live(&self, mut f: impl FnMut(usize)) {
        for (k, &w) in self.live[..self.n.div_ceil(64)].iter().enumerate() {
            let mut w = w;
            while w != 0 {
                f(k * 64 + w.trailing_zeros() as usize);
                w &= w - 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A mask's live rows listed a byte at a time are its set bits, in order.
    #[test]
    fn a_chunks_live_rows_are_its_set_bits() {
        let mut c = Chunk::<1>::boxed();
        c.set_all_live(CHUNK);
        let mut x = 0x9e37_79b9_7f4a_7c15u64;
        for w in c.live.iter_mut().skip(1) {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            *w = x;
        }
        c.live[5] = 0;
        c.live[WORDS - 1] = !0;
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        let want: Vec<u16> = (0..CHUNK).filter(|&i| c.is_live(i)).map(|i| i as u16).collect();
        assert_eq!(&at[..n], &want[..]);
    }
}
