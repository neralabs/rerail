//! A chunk of bindings: `CHUNK` rows, a column for each of a class's `S` slots, and a live mask.

/// Rows a chunk holds (`rowcode::CHUNK`'s size).
pub const CHUNK: usize = 1024;
/// The live mask's words.
pub const WORDS: usize = CHUNK / 64;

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

    /// Its live rows' places, in order, into `at`: how many.
    #[inline(always)]
    pub fn live_rows(&self, at: &mut [u16; CHUNK]) -> usize {
        let mut n = 0;
        for (k, &w) in self.live[..self.n.div_ceil(64)].iter().enumerate() {
            let mut w = w;
            while w != 0 {
                at[n] = (k * 64 + w.trailing_zeros() as usize) as u16;
                n += 1;
                w &= w - 1;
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
