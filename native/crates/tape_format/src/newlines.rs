//! A document's line index, part of its format 16 tape (decision 0156 §1.6, 0336 §1): the offset of each line
//! terminator's last byte, the terminators its language's ecosystem reads (`Terminators`, decision 0612), in
//! Elias–Fano form. A byte's line is the rank of its offset among them (`tape_line`), so a terminator's bytes are
//! the line's they end; a line's first byte is the one past the terminator before it (`tape_line_start`); its text
//! ends at that terminator's first byte, `length_ending_at` bytes before. The reads are the tape's, written once in
//! CLIF (`rerail_clif::reads`); this module writes the index and says where its parts lie.
//!
//! The index, all little-endian:
//!
//! - five u32s: the newlines' count `m`, the low parts' width `L` in bits, the zero samples' count, the one samples'
//!   count, and the high bits' length in u64 words;
//! - the zero samples, then the one samples: for every `SAMPLE`-th zero (one) of the high bits, a u32 pair: the word
//!   it lies in, and how many zeros (ones) the words before it hold;
//! - the high bits: newline `i`'s offset `o` sets bit `(o >> L) + i`; bucket `h`'s newlines are the ones before the
//!   `h`-th zero;
//! - the low parts: newline `i`'s low `L` bits at bit `i * L`.
//!
//! A word's load past the low parts reads the region's 8 bytes of room.

/// The line terminators of a language's ecosystem: its compiler's, its linters' and its editors' (decision 0612), the
/// one definition of a line and of every place on it. A `\n\r` is two of them wherever `\r` is one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Terminators {
    /// ESLint's `\r\n|[\r\n\u2028\u2029]` (`astUtils.createGlobalLinebreakMatcher`), TypeScript's: ECMAScript's
    /// line terminators. And a file of no language's.
    Eslint,
    /// `\r\n`, `\r` and `\n`: CPython's tokenizer and Ruff's (`ruff_source_file`), the JVM languages' lexers, PHP's,
    /// clang's, Swift's, HTML's and CommonMark's, and the Language Server Protocol's.
    Newlines,
    /// `\n` alone, a `\r` before it left out of the line's text: rustc's (`SourceFile::lines`) and Go's (`go/token`),
    /// which their linters report on. A lone `\r` stays inside a line.
    Lf,
    /// Roslyn's (`SyntaxFacts::IsNewLine`): `\r\n`, `\r`, `\n`, U+0085, U+2028 and U+2029.
    Roslyn,
    /// CSS Syntax's (§3.3, its preprocessing): `\r\n`, `\r`, `\n` and a form feed.
    Css,
}

impl Terminators {
    /// The sets' number: `COUNT` of them.
    pub const fn index(self) -> usize {
        match self {
            Self::Eslint => 0,
            Self::Newlines => 1,
            Self::Lf => 2,
            Self::Roslyn => 3,
            Self::Css => 4,
        }
    }
    pub const COUNT: usize = 5;

    /// The set numbered `k` (`index`).
    pub const fn of_index(k: usize) -> Option<Self> {
        match k {
            0 => Some(Self::Eslint),
            1 => Some(Self::Newlines),
            2 => Some(Self::Lf),
            3 => Some(Self::Roslyn),
            4 => Some(Self::Css),
            _ => None,
        }
    }

    /// Each terminator of `bytes`, `(at, length)`, in order: a chunked search for their first bytes (`memchr`),
    /// never a byte at a time.
    pub fn each(self, bytes: &[u8], mut each: impl FnMut(usize, usize)) {
        let mut skip = usize::MAX;
        let mut one = |at: usize| {
            if at == skip {
                return;
            }
            let length = match bytes[at] {
                // `\n` alone ends a line there: a `\r` before it is the terminator's, out of the line's text.
                b'\n' if self == Self::Lf && at > 0 && bytes[at - 1] == b'\r' => {
                    each(at - 1, 2);
                    return;
                }
                b'\n' => 1,
                b'\r' if bytes.get(at + 1) == Some(&b'\n') => {
                    skip = at + 1;
                    2
                }
                b'\r' => 1,
                0x0C => 1,
                // U+0085: C2 85.
                0xC2 if bytes.get(at + 1) == Some(&0x85) => 2,
                // U+2028 and U+2029: E2 80 A8 and E2 80 A9.
                0xE2 if bytes.get(at + 1) == Some(&0x80) && matches!(bytes.get(at + 2), Some(0xA8 | 0xA9)) => 3,
                _ => return,
            };
            each(at, length);
        };
        match self {
            Self::Eslint => memchr::memchr3_iter(b'\n', b'\r', 0xE2, bytes).for_each(&mut one),
            Self::Newlines => memchr::memchr2_iter(b'\n', b'\r', bytes).for_each(&mut one),
            Self::Lf => memchr::memchr_iter(b'\n', bytes).for_each(&mut one),
            Self::Css => memchr::memchr3_iter(b'\n', b'\r', 0x0C, bytes).for_each(&mut one),
            // Four first bytes: two searches, merged in order.
            Self::Roslyn => {
                let mut wide = memchr::memchr_iter(0xC2, bytes).peekable();
                for at in memchr::memchr3_iter(b'\n', b'\r', 0xE2, bytes) {
                    while let Some(c) = wide.next_if(|&c| c < at) {
                        one(c);
                    }
                    one(at);
                }
                wide.for_each(&mut one);
            }
        }
    }
}

impl Terminators {
    /// The bytes a terminator of the set can end with: a producer's candidates (tier 1's class), each kept where
    /// `ends_at` says it ends one.
    pub const fn last_bytes(self) -> &'static [u8] {
        match self {
            Self::Lf => b"\n",
            Self::Newlines => b"\n\r",
            Self::Eslint => &[b'\n', b'\r', 0xA8, 0xA9],
            Self::Roslyn => &[b'\n', b'\r', 0xA8, 0xA9, 0x85],
            Self::Css => &[b'\n', b'\r', 0x0C],
        }
    }

    /// Whether `bytes[at]`, one of `last_bytes`, is the last byte of one of the set's terminators: a `\r` not before
    /// a `\n`, U+2028's and U+2029's `A8`/`A9` after `E2 80`, U+0085's `85` after `C2`; a `\n` or a form feed alone.
    pub fn ends_at(self, bytes: &[u8], at: usize) -> bool {
        let before = |k: usize| at.checked_sub(k).and_then(|i| bytes.get(i).copied());
        match bytes[at] {
            b'\n' => true,
            b'\r' => self != Self::Lf && bytes.get(at + 1) != Some(&b'\n'),
            0xA8 | 0xA9 => matches!(self, Self::Eslint | Self::Roslyn) && before(1) == Some(0x80) && before(2) == Some(0xE2),
            0x85 => self == Self::Roslyn && before(1) == Some(0xC2),
            0x0C => self == Self::Css,
            _ => false,
        }
    }
}

pub use rerail_reads::lines::{HEAD, count, len_of, length_ending_at, line, start};

/// Every `SAMPLE`-th zero and one of the high bits is sampled.
pub const SAMPLE_SHIFT: u32 = 8;
pub const SAMPLE: usize = 1 << SAMPLE_SHIFT;

/// The index of `source`'s lines as `terminators` end them: its bytes, without the room a region keeps after them.
pub fn index(source: &[u8], terminators: Terminators) -> crate::Vector<u8> {
    let mut out = crate::Vector::new();
    index_into(&mut out, source, terminators);
    out
}

/// `index`, into `out` (its bytes replaced): a scan of the source for its terminators, each one's last byte.
pub fn index_into(out: &mut crate::Vector<u8>, source: &[u8], terminators: Terminators) {
    // One pass of the source: its words of line ends (`end_bits`), kept (a thread's buffer); their count, then their
    // offsets into the index, from the words.
    thread_local! {
        static WORDS: std::cell::RefCell<Vec<u64>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    WORDS.with_borrow_mut(|words| {
        let n_words = source.len().div_ceil(64);
        words.clear();
        let m: u64 = if source.len() >= 1024 && matches!(terminators, Terminators::Lf | Terminators::Newlines) {
            words.resize(n_words, 0);
            let cnt = match terminators {
                Terminators::Lf => rerail_ukl_lanes::wide_ops::find_eq_masks_u8(words, source, b'\n'),
                Terminators::Newlines => rerail_ukl_lanes::wide_ops::find_crlf_masks_u8(words, source),
                _ => unreachable!(),
            };
            cnt as u64
        } else {
            words.extend((0..n_words).map(|w| end_bits(source, 64 * w, terminators)));
            words.iter().map(|w| u64::from(w.count_ones())).sum()
        };
        index_of(out, source.len() as u64, m, Ends { words, word: 0, bits: 0 });
    });
}

/// The bytes of `source[at..at + 64]` that end a line, as bits (bit `j`: byte `at + j`, the last byte of a terminator,
/// `Terminators::ends_at`): 64 bytes compared at once against each byte a terminator can end with; a `\r` before a
/// `\n` (the `\n` ends their terminator) told by the `\n`s' bits shifted, and the rare bytes of a wider terminator
/// (U+0085, U+2028, U+2029) each tested where they are.
#[inline]
fn end_bits(source: &[u8], at: usize, terminators: Terminators) -> u64 {
    use rerail_simd::prelude::*;
    // A whole word one load; only the source's last, short, a byte at a time.
    let chunk = match source.get(at..at + 64) {
        Some(word) => u8x64::from_slice(word),
        None => u8x64::load_or_default(&source[at..]),
    };
    let of = |b: u8| chunk.simd_eq(u8x64::splat(b)).to_bitmask();
    let nl = of(b'\n');
    let mut ends = nl;
    let last = terminators.last_bytes();
    if last.contains(&b'\r') {
        let next_nl = nl >> 1 | u64::from(source.get(at + 64) == Some(&b'\n')) << 63;
        ends |= of(b'\r') & !next_nl;
    }
    for &b in last {
        if b == b'\n' || b == b'\r' {
            continue;
        }
        let mut c = of(b);
        while c != 0 {
            let j = c.trailing_zeros() as usize;
            c &= c - 1;
            if terminators.ends_at(source, at + j) {
                ends |= 1 << j;
            }
        }
    }
    ends
}

/// The offsets of a source's line ends, ascending: its words of `end_bits` read a bit at a time.
struct Ends<'a> {
    words: &'a [u64],
    word: usize,
    bits: u64,
}

impl Iterator for Ends<'_> {
    type Item = u64;
    #[inline]
    fn next(&mut self) -> Option<u64> {
        while self.bits == 0 {
            self.bits = *self.words.get(self.word)?;
            self.word += 1;
        }
        let j = self.bits.trailing_zeros();
        self.bits &= self.bits - 1;
        Some(64 * (self.word as u64 - 1) + u64::from(j))
    }
}

/// The index of `m` newlines at `offsets` (ascending) in a source of `u` bytes, into `out` (its bytes replaced, its
/// room kept): made in place, one pass over the offsets, so a producer that has the newlines (tier 1's bits) needs no
/// scan of the source.
pub fn index_of(out: &mut crate::Vector<u8>, u: u64, m: u64, offsets: impl Iterator<Item = u64>) {
    let len = index_len(u, m);
    out.clear();
    out.resize(len + 8, 0);
    index_in(out, u, m, offsets);
    out.truncate(len);
}

/// The bytes of the index of `m` line ends in a source of `u` bytes (`index_in` takes 8 more: a word's room).
pub fn index_len(u: u64, m: u64) -> usize {
    let (l, words, zs, os) = shape(u, m);
    HEAD + 8 * (zs + os + words) + (m * u64::from(l)).div_ceil(8) as usize
}

/// The index's low parts' width, its high bits' words, and its zero and one samples' counts.
fn shape(u: u64, m: u64) -> (u32, usize, usize, usize) {
    let l = if m == 0 || u <= m { 0 } else { 63 - (u / m).leading_zeros() };
    let buckets = (u >> l) + 1;
    (l, (m + buckets).div_ceil(64) as usize, buckets.div_ceil(SAMPLE as u64) as usize, m.div_ceil(SAMPLE as u64) as usize)
}

/// `index_of`, into `out`: `index_len(u, m) + 8` bytes, zeroed (a room the index is placed in, decision 0612).
pub fn index_in(out: &mut [u8], u: u64, m: u64, offsets: impl Iterator<Item = u64>) {
    let (l, words, zs, os) = shape(u, m);
    let buckets = (u >> l) + 1;
    let bits = m + buckets;
    let low_len = (m * u64::from(l)).div_ceil(8) as usize;
    let (high_at, low_at) = (HEAD + 8 * (zs + os), HEAD + 8 * (zs + os + words));
    debug_assert_eq!(out.len(), low_at + low_len + 8, "an index's room");
    let store = |out: &mut [u8], at: usize, word: u64| out[at..at + 8].copy_from_slice(&word.to_le_bytes());
    // The high bits a word at a time and the low parts a word of bits at a time, each stored once it is whole: the
    // offsets ascend, so every bit of a word comes before the next word's.
    let mask = if l > 0 { (1u64 << l) - 1 } else { 0 };
    let (mut word, mut w_at) = (0u64, 0usize);
    let (mut low, mut low_bits, mut low_byte) = (0u64, 0u32, low_at);
    let mut n = 0u64;
    for o in offsets {
        let at = (o >> l) + n;
        let w = (at / 64) as usize;
        if w != w_at {
            store(out, high_at + 8 * w_at, word);
            (word, w_at) = (0, w);
        }
        word |= 1 << (at % 64);
        if l > 0 {
            let part = o & mask;
            low |= part << low_bits;
            low_bits += l;
            if low_bits >= 32 {
                // Four whole bytes out; the bits past them kept (`l` is at most 32).
                out[low_byte..low_byte + 4].copy_from_slice(&(low as u32).to_le_bytes());
                (low, low_bits, low_byte) = (low >> 32, low_bits - 32, low_byte + 4);
            }
        }
        n += 1;
    }
    debug_assert_eq!(n, m, "the newlines counted are the offsets given");
    if n > 0 {
        store(out, high_at + 8 * w_at, word);
    }
    store(out, low_byte, low);
    // Samples, in one pass over the high words: the word holding every SAMPLE-th zero (one), and the zeros (ones)
    // before that word.
    let word_at = |out: &[u8], at: usize| u64::from_le_bytes(out[at..at + 8].try_into().expect("8 bytes"));
    let (mut kz, mut ko, mut zeros, mut ones) = (0u64, 0u64, 0u64, 0u64);
    let sample = SAMPLE as u64;
    for w in 0..words {
        let x = word_at(out, high_at + 8 * w);
        let valid = if (w + 1) * 64 <= bits as usize { 64 } else { bits - 64 * w as u64 };
        let set = u64::from(x.count_ones());
        let (z_here, o_here) = (valid - set, set);
        while kz * sample < zeros + z_here && kz * sample < buckets {
            let at = HEAD + 8 * kz as usize;
            out[at..at + 4].copy_from_slice(&(w as u32).to_le_bytes());
            out[at + 4..at + 8].copy_from_slice(&(zeros as u32).to_le_bytes());
            kz += 1;
        }
        while ko * sample < ones + o_here && ko * sample < m {
            let at = HEAD + 8 * (zs + ko as usize);
            out[at..at + 4].copy_from_slice(&(w as u32).to_le_bytes());
            out[at + 4..at + 8].copy_from_slice(&(ones as u32).to_le_bytes());
            ko += 1;
        }
        zeros += z_here;
        ones += o_here;
    }
    debug_assert_eq!((kz as usize, ko as usize), (zs, os), "the samples' count");
    for (k, v) in [m as u32, l, zs as u32, os as u32, words as u32].into_iter().enumerate() {
        out[4 * k..4 * k + 4].copy_from_slice(&v.to_le_bytes());
    }
}

/// The offsets of the set bits of a bitmap of `u` bytes, bit `i + delay` of word `w` (`word(w)`) byte `64 w + i`: a
/// producer's newline bits as `index_of` takes them, and their count.
pub fn bits_of(u: u64, delay: u32, words: usize, word: impl Fn(usize) -> u64 + Copy) -> (u64, impl Iterator<Item = u64>) {
    let d = u64::from(delay);
    let inside = move |w: usize| {
        let x = word(w);
        // Bits before the source (the delay's) and past its end are none of its bytes.
        let lo = if w == 0 { !0u64 << d.min(63) & if d >= 64 { 0 } else { !0 } } else { !0 };
        let end = u + d;
        let hi = if (w as u64 + 1) * 64 <= end { !0 } else if (w as u64) * 64 >= end { 0 } else { (1u64 << (end - w as u64 * 64)) - 1 };
        x & lo & hi
    };
    let m = (0..words).map(|w| u64::from(inside(w).count_ones())).sum();
    let offsets = (0..words).flat_map(move |w| {
        let mut x = inside(w);
        std::iter::from_fn(move || {
            (x != 0).then(|| {
                let b = u64::from(x.trailing_zeros());
                x &= x - 1;
                w as u64 * 64 + b - d
            })
        })
    });
    (m, offsets)
}

/// The lines of a text no tape holds (a rule file, a preprocessor's input): an index of its own in the tape's format,
/// read by the tape's reads (`reads::f16::line`, `line_start`), so its lines are a tape's lines (decision 0612).
pub struct Lines {
    /// The index, then a word's room, in the run's room (a block).
    index: crate::Vector<u8>,
    len: u32,
}

impl Lines {
    pub fn of(source: &[u8], terminators: Terminators) -> Self {
        let mut index = crate::Vector::new();
        index_into(&mut index, source, terminators);
        index.resize(index.len() + 8, 0);
        Self { index, len: u32::try_from(source.len()).expect("a text within 4 GB") }
    }

    /// The index, then its word's room: what the reads take (`line`, the CLIF `lines_line`).
    pub fn bytes(&self) -> &[u8] {
        &self.index
    }

    /// The 0-based line holding `byte` (the source's length: its last line); a terminator's bytes belong to the line
    /// they end.
    pub fn line(&self, byte: usize) -> usize {
        line(&self.index, byte.min(self.len as usize) as u32) as usize
    }

    /// Line `line`'s (0-based) first byte.
    pub fn start(&self, line: usize) -> usize {
        rerail_reads::lines::start(&self.index, line as u32) as usize
    }

    /// The lines, the empty one after a final terminator too.
    pub fn count(&self) -> usize {
        count(&self.index).expect("an index") as usize + 1
    }
}

/// The index checked against itself and its source's length: O(1) header check only.
/// Sample-table entries and high-bit bounds are enforced at read time against `TapeView::tape_len`
/// so mapped files remain safe even under TOCTOU post-load mutation.
pub fn check(index: &[u8], source_len: u64) -> Result<(), String> {
    let field = |k: usize| index.get(4 * k..4 * k + 4).map(|b| u64::from(u32::from_le_bytes(b.try_into().expect("4 bytes"))));
    let bad = || "a newline index that does not fit its tape".to_owned();
    let (m, l, zs, os, words) = (field(0).ok_or_else(bad)?, field(1).ok_or_else(bad)?, field(2).ok_or_else(bad)?, field(3).ok_or_else(bad)?, field(4).ok_or_else(bad)?);
    if l >= 32 || m > source_len {
        return Err(bad());
    }
    let buckets = (source_len >> l) + 1;
    let total_words = zs.checked_add(os).and_then(|x| x.checked_add(words)).ok_or_else(bad)?;
    let low_bytes = m.checked_mul(l).ok_or_else(bad)?.div_ceil(8);
    let len = (HEAD as u64)
        .checked_add(total_words.checked_mul(8).ok_or_else(bad)?)
        .and_then(|x| x.checked_add(low_bytes))
        .ok_or_else(bad)?;
    if len != index.len() as u64 || words != (m + buckets).div_ceil(64) || zs != buckets.div_ceil(SAMPLE as u64) || os != m.div_ceil(SAMPLE as u64) {
        return Err(bad());
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// The index made from the line ends' bits (`end_bits`, 64 bytes at a time) is the one made from each terminator
    /// (`Terminators::each`), for every set: terminators' bytes dense, across the 64-byte words' edges, at the end.
    #[test]
    fn index_from_bits_is_each_terminators() {
        let pieces: [&[u8]; 9] = [b"\n", b"\r", b"\r\n", b"\n\r", b"\x0c", b"\xc2\x85", b"\xe2\x80\xa8", b"\xe2\x80\xa9", b"ab"];
        let mut cases = sources();
        let mut x = 0x9e37_79b9_7f4a_7c15u64;
        for len in [1usize, 63, 64, 65, 127, 128, 129, 700, 3000] {
            let mut s = Vec::new();
            while s.len() < len {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                s.extend_from_slice(pieces[(x % 9) as usize]);
            }
            cases.push(s);
        }
        for (k, s) in cases.iter().enumerate() {
            for t in (0..Terminators::COUNT).filter_map(Terminators::of_index) {
                let mut ends = Vec::new();
                t.each(s, |at, length| ends.push((at + length - 1) as u64));
                let mut want = crate::Vector::new();
                index_of(&mut want, s.len() as u64, ends.len() as u64, ends.iter().copied());
                assert_eq!(&index(s, t)[..], &want[..], "source {k}, {t:?}");
            }
        }
    }

    /// Sources whose newlines are dense, sparse, bunched and absent.
    pub(crate) fn sources() -> Vec<Vec<u8>> {
        let mut out = vec![Vec::new(), b"no newline".to_vec(), b"\n".to_vec(), b"a\nb\n".to_vec(), vec![b'\n'; 700]];
        let mut long = Vec::new();
        for k in 0..3_000 {
            long.extend(std::iter::repeat_n(b'x', (k * 37) % 150));
            long.push(b'\n');
            if k % 400 == 0 {
                long.extend(vec![b'\n'; 300]);
            }
        }
        out.push(long);
        out
    }

    /// The index from a bitmap of the newlines (`bits_of`, at any delay) is the source scan's, byte for byte.
    #[test]
    fn an_index_from_bits_is_the_scans() {
        for s in sources() {
            let want = index(&s, Terminators::Lf);
            for delay in [0u32, 1, 5, 63] {
                let total = s.len() + delay as usize;
                let words = total.div_ceil(64) + 1;
                let mut bits = vec![0u64; words];
                for (i, &b) in s.iter().enumerate() {
                    if b == b'\n' {
                        let at = i + delay as usize;
                        bits[at / 64] |= 1 << (at % 64);
                    }
                }
                // Bits outside the source are not its newlines.
                bits[words - 1] |= 1 << 63;
                if delay > 0 {
                    bits[0] |= 1;
                }
                let (m, offsets) = bits_of(s.len() as u64, delay, words, |w| bits[w]);
                let mut got = crate::Vector::from([0xa5u8; 3]);
                index_of(&mut got, s.len() as u64, m, offsets);
                assert_eq!(got, want, "{} bytes, delay {delay}", s.len());
            }
        }
    }

    /// Each set's terminators (decision 0612), and each one's length read back off its last byte, the index's
    /// offset, by the bytes alone: what a line's end is found from.
    #[test]
    fn a_terminator_is_known_by_its_last_byte() {
        let source = "a\r\nb\rc\n\rd\u{85}e\u{2028}f\u{2029}g\x0ch\n".as_bytes();
        let sets = [Terminators::Eslint, Terminators::Newlines, Terminators::Lf, Terminators::Roslyn, Terminators::Css];
        let mut all = Vec::new();
        for set in sets {
            let mut found = Vec::new();
            set.each(source, |at, length| found.push((at, length)));
            for &(at, length) in &found {
                assert_eq!(length_ending_at(source, at + length - 1), length, "{set:?}: the terminator at {at}");
            }
            // The candidates a producer marks (`last_bytes`), kept by `ends_at`, are the terminators' last bytes.
            let kept: Vec<usize> = (0..source.len()).filter(|&p| set.last_bytes().contains(&source[p]) && set.ends_at(source, p)).collect();
            assert_eq!(kept, found.iter().map(|&(at, l)| at + l - 1).collect::<Vec<_>>(), "{set:?}: the candidates kept");
            let index = index(source, set);
            check(&index, source.len() as u64).unwrap();
            assert_eq!(count(&index), Some(found.len() as u32), "{set:?}");
            all.push(found.into_iter().map(|(at, l)| std::str::from_utf8(&source[at..at + l]).unwrap().to_owned()).collect::<Vec<_>>());
        }
        let s = |t: &[&str]| t.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>();
        assert_eq!(all[0], s(&["\r\n", "\r", "\n", "\r", "\u{2028}", "\u{2029}", "\n"]), "ESLint's");
        assert_eq!(all[1], s(&["\r\n", "\r", "\n", "\r", "\n"]), "the newlines");
        assert_eq!(all[2], s(&["\r\n", "\n", "\n"]), "rustc's and Go's");
        assert_eq!(all[3], s(&["\r\n", "\r", "\n", "\r", "\u{85}", "\u{2028}", "\u{2029}", "\n"]), "Roslyn's");
        assert_eq!(all[4], s(&["\r\n", "\r", "\n", "\r", "\x0c", "\n"]), "CSS's");
    }

    /// The line index's reads in UglyKL, as their generated Rust (rerail-reads' `lanes`, what kernels' Rust calls),
    /// are the Rust reads' (`lines`), a byte or a line each lane and one for every lane. The CLIF's reads count lines
    /// from 1 (a byte's line, and the count of lines), the Rust's from 0 (its newlines before).
    #[test]
    fn the_reads_generic_rust_is_the_rust_reads() {
        use rerail_reads::lanes::{clif_lines_count, clif_lines_line, clif_lines_start};
        use rerail_ukl_lanes::{L, V, every, u};
        for s in sources() {
            // The index with its word's room after it, as the reads take it.
            let lines = Lines::of(&s, Terminators::Lf);
            let index = lines.bytes();
            let t = u::<usize, 8>(index.as_ptr() as usize);
            let n = count(index).unwrap();
            // SAFETY: each read is of the index, within it (its room after it included).
            unsafe {
                // The lines' count: a line more than the newlines.
                assert_eq!(clif_lines_count(every::<8>(), t, u(0u32)).0, n + 1);
                // A byte of the source's (the Rust's `line` reads no further).
                for base in (0..s.len() as u32).step_by(97) {
                    let x: [u32; 8] = core::array::from_fn(|i| (base + 13 * i as u32).min(s.len() as u32 - 1));
                    let got = clif_lines_line(every::<8>(), t, u(0u32), V::<u32, L, 8>(x)).lanes();
                    for i in 0..8 {
                        assert_eq!(got[i], line(index, x[i]) + 1, "{} bytes: the line of {}", s.len(), x[i]);
                    }
                    let one: u32 = clif_lines_line(every::<8>(), t, u(0u32), u(x[3])).0;
                    assert_eq!(one, line(index, x[3]) + 1);
                }
                for base in (0..=n).step_by(31) {
                    let k: [u32; 8] = core::array::from_fn(|i| (base + i as u32).min(n));
                    let got = clif_lines_start(every::<8>(), t, u(0u32), V::<u32, L, 8>(k)).lanes();
                    for i in 0..8 {
                        assert_eq!(got[i], start(index, k[i]), "{} bytes: line {}'s start", s.len(), k[i]);
                    }
                }
            }
        }
    }

    #[test]
    fn every_index_checks_against_its_source() {
        for s in sources() {
            let index = index(&s, Terminators::Lf);
            check(&index, s.len() as u64).unwrap();
            assert_eq!(count(&index), Some(s.iter().filter(|&&b| b == b'\n').count() as u32));
            assert!(check(&index[..index.len() - 1], s.len() as u64).is_err(), "a short index");
        }
    }
}

/// The line index made by phases (decision 0726's tier 2 as phases), its newlines from their producer's: the lexer's
/// count pass gives `m` and each chunk's first rank (a prefix sum), its write pass each newline's high bit and low part
/// at its rank (`put`), and `finish` the samples, from a prefix sum of the high words' zeros and ones, and the head.
/// The index is `index_of`'s byte for byte.
pub struct LineSink {
    at: usize,
    u: u64,
    m: u64,
    l: u32,
    high_at: usize,
    low_at: usize,
}

impl LineSink {
    /// The index of `m` newlines in a source of `u` bytes, begun in `out` (its room: `index_len + 8` bytes, zeroed,
    /// as `index_of`'s). `out` stays where it is until `finish`.
    pub fn begin(out: &mut crate::Vector<u8>, u: u64, m: u64) -> LineSink {
        let (l, _, zs, os) = shape(u, m);
        let words = shape(u, m).1;
        out.clear();
        out.resize(index_len(u, m) + 8, 0);
        LineSink { at: out.as_mut_ptr() as usize, u, m, l, high_at: HEAD + 8 * (zs + os), low_at: HEAD + 8 * (zs + os + words) }
    }

    /// The index's words and their shape, for a producer that puts its newlines itself (a lexer's, as a device's):
    /// the words from the index's start, and `[L, the high bits' first word, the low parts' first word, 1]`.
    pub fn words(&self) -> (*mut u32, [u32; 4]) {
        assert!(self.at.is_multiple_of(4) && self.high_at.is_multiple_of(4) && self.low_at.is_multiple_of(4), "the index's words aligned");
        (self.at as *mut u32, [self.l, (self.high_at / 4) as u32, (self.low_at / 4) as u32, 1])
    }

    /// Newline `i` (its rank) at offset `off`: its high bit at `(off >> L) + i`, its low part at bit `i * L`. Each bit
    /// is its newline's alone, ORed in (a device's: an atomic OR).
    ///
    /// # Safety
    /// `out` (`begin`'s) is where `begin` left it; `i < m`, `off < u`, the newlines' ranks in their offsets' order.
    #[inline]
    pub unsafe fn put(&self, i: u64, off: u64) {
        let or = |byte: usize, v: u8| {
            // SAFETY: the caller's: inside the index's room.
            unsafe { *((self.at + byte) as *mut u8) |= v };
        };
        let h = (off >> self.l) + i;
        or(self.high_at + (h / 8) as usize, 1 << (h % 8));
        if self.l > 0 {
            let part = off & ((1u64 << self.l) - 1);
            let bit = i * u64::from(self.l);
            let mut rest = part;
            while rest != 0 {
                let p = bit + u64::from(rest.trailing_zeros());
                or(self.low_at + (p / 8) as usize, 1 << (p % 8));
                rest &= rest - 1;
            }
        }
    }

    /// The index's samples and head, every newline `put`: the high words in chunks of `size`, each word's zeros and
    /// ones counted, their prefix sum placing each sample in its word; each phase's chunks in `order`'s order.
    pub fn finish(self, out: &mut crate::Vector<u8>, size: usize, order: crate::phases::Order<'_>) {
        use crate::phases::{each, prefix};
        assert_eq!(out.as_ptr() as usize, self.at, "the index's room moved");
        let LineSink { u, m, l, high_at, .. } = self;
        let (_, words, zs, os) = shape(u, m);
        let size = size.max(1);
        let buckets = (u >> l) + 1;
        let bits = m + buckets;
        let o: &mut [u8] = out;
        let word_at = |w: usize| u64::from_le_bytes(o[high_at + 8 * w..high_at + 8 * w + 8].try_into().expect("8 bytes"));
        let wc = words.div_ceil(size).max(1);
        let wb = |c: usize| (c * size, ((c + 1) * size).min(words));
        let zo = |w: usize| {
            let valid = if (w + 1) * 64 <= bits as usize { 64 } else { bits - 64 * w as u64 };
            let set = u64::from(word_at(w).count_ones());
            (valid - set, set)
        };
        let sums: Vec<(u64, u64)> = each(wc, order, |c| (wb(c).0..wb(c).1).map(zo).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1)));
        let (before, _) = prefix(&sums, (0, 0), order, |a, b| (a.0 + b.0, a.1 + b.1));
        let sample = SAMPLE as u64;
        // Each chunk's samples: those whose zero (one) lies in its words, the k with k · SAMPLE in a word's range.
        let put: Vec<Vec<(usize, u32, u32)>> = each(wc, order, |c| {
            let (mut zeros, mut ones) = before[c];
            let mut put = Vec::new();
            for w in wb(c).0..wb(c).1 {
                let (z_here, o_here) = zo(w);
                let mut kz = zeros.div_ceil(sample);
                while kz * sample < zeros + z_here && kz * sample < buckets {
                    put.push((HEAD + 8 * kz as usize, w as u32, zeros as u32));
                    kz += 1;
                }
                let mut ko = ones.div_ceil(sample);
                while ko * sample < ones + o_here && ko * sample < m {
                    put.push((HEAD + 8 * (zs + ko as usize), w as u32, ones as u32));
                    ko += 1;
                }
                zeros += z_here;
                ones += o_here;
            }
            put
        });
        for (p, w, n) in put.into_iter().flatten() {
            o[p..p + 4].copy_from_slice(&w.to_le_bytes());
            o[p + 4..p + 8].copy_from_slice(&n.to_le_bytes());
        }
        for (k, v) in [m as u32, l, zs as u32, os as u32, words as u32].into_iter().enumerate() {
            o[4 * k..4 * k + 4].copy_from_slice(&v.to_le_bytes());
        }
        out.truncate(index_len(u, m));
    }
}

#[cfg(test)]
mod by_phases {
    use super::*;
    use crate::phases::{Order, each, prefix};

    /// The ends (each terminator's last byte) in `source[a..b]`, to `f`: the terminators found in the bytes from 4
    /// before `a` to 4 past `b`, those ending inside kept. A producer of newlines by chunks, as a lexer's.
    fn ends_in(source: &[u8], terminators: Terminators, a: usize, b: usize, mut f: impl FnMut(u64)) {
        let (lo, hi) = (a.saturating_sub(4), (b + 4).min(source.len()));
        terminators.each(&source[lo..hi], |at, length| {
            let end = lo + at + length - 1;
            if (a..b).contains(&end) {
                f(end as u64);
            }
        });
    }

    /// The index by `LineSink`, its newlines by chunks of `size` bytes (`ends_in`): counted, a prefix sum their ranks,
    /// each `put` at its rank; then `finish`.
    fn index_by_phases(out: &mut crate::Vector<u8>, source: &[u8], terminators: Terminators, size: usize, order: Order<'_>) {
        let size = size.max(1);
        let chunks = source.len().div_ceil(size).max(1);
        let bounds = |c: usize| (c * size, ((c + 1) * size).min(source.len()));
        let counts: Vec<u64> = each(chunks, order, |c| {
            let mut k = 0u64;
            ends_in(source, terminators, bounds(c).0, bounds(c).1, |_| k += 1);
            k
        });
        let (ranks, m) = prefix(&counts, 0, order, |a, b| a + b);
        let lines = LineSink::begin(out, source.len() as u64, m);
        each(chunks, order, |c| {
            let mut i = ranks[c];
            ends_in(source, terminators, bounds(c).0, bounds(c).1, |off| {
                // SAFETY: `out` stays put; the ranks are the prefix sum's.
                unsafe { lines.put(i, off) };
                i += 1;
            });
        });
        lines.finish(out, size, order);
    }

    /// A random order of `n` chunks, from `seed`.
    fn shuffled(seed: u64) -> impl Fn(usize) -> Vec<usize> {
        move |n| {
            let mut v: Vec<usize> = (0..n).collect();
            let mut x = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
            for i in (1..n).rev() {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                v.swap(i, (x % (i as u64 + 1)) as usize);
            }
            v
        }
    }

    /// The index by `LineSink` is `index_into`'s, byte for byte: every terminator set, sources of every terminator and
    /// none, chunks of 1 to 64 bytes, in order and at random.
    #[test]
    fn the_index_by_phases_is_the_serial_index() {
        let mut x = 0x1234_5678_9abc_def1u64;
        let mut next = |m: u64| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x % m
        };
        let pieces: [&[u8]; 9] = [b"a", b"bc", b"\n", b"\r", b"\r\n", b"\n\r", "\u{2028}".as_bytes(), "\u{85}".as_bytes(), b"\x0c"];
        let mut sources: Vec<Vec<u8>> = vec![Vec::new(), b"x".to_vec(), b"\n".to_vec(), b"\r\n\r\n".to_vec()];
        for len in [3usize, 17, 64, 65, 300, 2000, 9000] {
            for _ in 0..4 {
                let mut s = Vec::new();
                while s.len() < len {
                    let p = pieces[next(pieces.len() as u64) as usize];
                    let reps = if next(4) == 0 { 1 } else { 1 + next(20) as usize };
                    for _ in 0..if p.len() == 1 && p[0].is_ascii_alphabetic() { reps } else { 1 } {
                        s.extend_from_slice(p);
                    }
                }
                sources.push(s);
            }
        }
        let mut checked = 0;
        for (k, src) in sources.iter().enumerate() {
            for t in (0..Terminators::COUNT).filter_map(Terminators::of_index) {
                let mut want = crate::Vector::new();
                index_into(&mut want, src, t);
                for size in [1usize, 2, 3, 7, 64, 1000] {
                    for seed in [0u64, 1, 2] {
                        let random = shuffled(k as u64 * 7 + size as u64 + seed);
                        let order: crate::phases::Order<'_> = if seed == 0 { &crate::phases::in_order } else { &random };
                        let mut got = crate::Vector::new();
                        index_by_phases(&mut got, src, t, size, order);
                        assert!(got[..] == want[..], "source {k} ({} bytes), {t:?}, chunks of {size}, order {seed}: differs at byte {:?}", src.len(), got.iter().zip(want.iter()).position(|(a, b)| a != b));
                        checked += 1;
                    }
                }
            }
        }
        eprintln!("{checked} indexes by phases, each the serial index");
    }

    #[test]
    fn a3_bulk_newline_scan_matches_end_bits_and_bench() {
        use std::hint::black_box;
        use std::time::Instant;

        // Build a realistic 1 MiB source file (~45 bytes/line, mixed LF & CRLF + boundary \r\n at 64B offsets).
        let mut src = Vec::with_capacity(1 << 20);
        let line = b"    let result = compute_value(alpha, beta) + 42;\n";
        while src.len() < (1 << 20) {
            src.extend_from_slice(line);
            if src.len() % 192 < 50 {
                src.pop();
                src.extend_from_slice(b"\r\n");
            }
        }
        src.truncate((1 << 20) + 17); // odd tail past 64B boundary

        let n_words = src.len().div_ceil(64);
        for term in [Terminators::Lf, Terminators::Newlines] {
            let mut want_words = Vec::with_capacity(n_words);
            want_words.extend((0..n_words).map(|w| end_bits(&src, 64 * w, term)));
            let mut got_words = vec![0u64; n_words];
            let got_cnt = match term {
                Terminators::Lf => rerail_ukl_lanes::wide_ops::find_eq_masks_u8(&mut got_words, &src, b'\n'),
                Terminators::Newlines => rerail_ukl_lanes::wide_ops::find_crlf_masks_u8(&mut got_words, &src),
                _ => unreachable!(),
            };
            let want_cnt: usize = want_words.iter().map(|w| w.count_ones() as usize).sum();
            assert_eq!(got_cnt, want_cnt, "{term:?} count mismatch");
            assert_eq!(got_words, want_words, "{term:?} word mask mismatch");

            let iters = 60usize;
            let t0 = Instant::now();
            let mut sum_old = 0usize;
            for _ in 0..iters {
                want_words.clear();
                want_words.extend((0..n_words).map(|w| end_bits(black_box(&src), 64 * w, term)));
                sum_old += want_words.iter().map(|w| w.count_ones() as usize).sum::<usize>();
            }
            let dt_old = t0.elapsed().as_secs_f64();

            let t1 = Instant::now();
            let mut sum_new = 0usize;
            for _ in 0..iters {
                sum_new += match term {
                    Terminators::Lf => rerail_ukl_lanes::wide_ops::find_eq_masks_u8(&mut got_words, black_box(&src), b'\n'),
                    Terminators::Newlines => rerail_ukl_lanes::wide_ops::find_crlf_masks_u8(&mut got_words, black_box(&src)),
                    _ => unreachable!(),
                };
            }
            let dt_new = t1.elapsed().as_secs_f64();
            assert_eq!(sum_old, sum_new);
            let gb = (src.len() as f64 * iters as f64) / 1e9;
            eprintln!(
                "BENCH [tape_format::newlines A3] {term:?} (1MiB x {iters}, backend={:?}): end_bits={:.2} GB/s  wide_ops={:.2} GB/s  speedup={:.2}x",
                rerail_ukl_lanes::wide_ops::wide_backend(),
                gb / dt_old,
                gb / dt_new,
                dt_old / dt_new,
            );
        }
    }
}
