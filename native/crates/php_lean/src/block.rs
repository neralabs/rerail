//! The text's byte classes, 64 bytes a step, as simdjson's two stages split the work (as in
//! `rerail-ecma-lean`, `rerail-csharp-lean`):
//!
//! - **Stage 1** (`Blocks::of`) reads the whole text once, a 64-byte block a step, and keeps a mask a
//!   class, one bit a byte: a name's bytes, blanks, line ends, and the bytes that may end a string's
//!   or a block comment's run. The classes come
//!   from simdjson's nibble tables (`LO`, `HI`), the rest from compares, written once over
//!   `rerail_simd8`'s operations and compiled for each backend (NEON, AVX2, SSE, the fallback).
//! - **Stage 2** is the lexer: a run's end, or the next byte of a class, is the lowest bit of a
//!   block's mask (`trailing_zeros`), the bits below the start cleared.
//!
//! Past the text's end the runs (names, blanks) stop and the stops are all set, so a scan never
//! reads past the last block; its result is at most the text's length.

use rerail_simd8::Simd8x64;

/// A block's masks, by index.
const WORD: usize = 0; // [A-Za-z0-9_]
const BLANK: usize = 1; // ' ', '\t', '\v', '\f'
const EOL: usize = 2; // '\n', '\r'
const STOP: usize = 3; // a double-quoted string's: '"', '\\', '$', '{', '`'
const STAR: usize = 4; // a block comment's: '*', '/'
const QUOTE: usize = 5; // a single-quoted string's: '\'', '\\'
const LINE: usize = 6; // a line comment's: '\n', '\r', '?'
const MASKS: usize = 7;

// The nibble tables' bits: each is the product of a set of high nibbles and a set of low ones.
const C_AO: u8 = 1; // high 4 or 6, low 1..=15: A-O, a-o
const C_PZ: u8 = 2; // high 5 or 7, low 0..=10: P-Z, p-z
const C_DIGIT: u8 = 4; // high 3, low 0..=9
const C_UNDERSCORE: u8 = 8; // high 5, low 15
const C_SPACE: u8 = 16; // high 2, low 0
const C_TAB_VT_FF: u8 = 32; // high 0, low 9, 11 or 12
const C_EOL: u8 = 64; // high 0, low 10 or 13
const C_QUOTE: u8 = 128; // high 2, low 2 or 7: '"', '\''
const C_WORD: u8 = C_AO | C_PZ | C_DIGIT | C_UNDERSCORE;
const C_BLANK: u8 = C_SPACE | C_TAB_VT_FF;

static LO: [u8; 16] = {
    let mut t = [0u8; 16];
    let mut n = 0;
    while n < 16 {
        let mut b = 0;
        if n >= 1 {
            b |= C_AO;
        }
        if n <= 10 {
            b |= C_PZ;
        }
        if n <= 9 {
            b |= C_DIGIT;
        }
        if n == 15 {
            b |= C_UNDERSCORE;
        }
        if n == 0 {
            b |= C_SPACE;
        }
        if n == 9 || n == 11 || n == 12 {
            b |= C_TAB_VT_FF;
        }
        if n == 10 || n == 13 {
            b |= C_EOL;
        }
        if n == 2 || n == 7 {
            b |= C_QUOTE;
        }
        t[n] = b;
        n += 1;
    }
    t
};

static HI: [u8; 16] = {
    let mut t = [0u8; 16];
    t[0] = C_TAB_VT_FF | C_EOL;
    t[2] = C_SPACE | C_QUOTE;
    t[3] = C_DIGIT;
    t[4] = C_AO;
    t[5] = C_PZ | C_UNDERSCORE;
    t[6] = C_AO;
    t[7] = C_PZ;
    t
};

/// A byte's classes, by the same tables.
#[inline(always)]
fn class(c: u8) -> u8 {
    LO[usize::from(c & 15)] & HI[usize::from(c >> 4)]
}

/// Whether `c` may continue a name (ASCII only: a byte from 0x80 is read as a character).
#[inline(always)]
pub fn is_word(c: u8) -> bool {
    class(c) & C_WORD != 0
}

type Masks = [u64; MASKS];

/// One block's masks, and its NULs' mask.
#[inline(always)]
unsafe fn masks<S: Simd8x64>(b: &[u8; 64]) -> (Masks, u64) {
    unsafe {
        let v = S::load(b);
        let c = S::classify(v, &LO, &HI);
        let is = |x: u8| S::eq(v, S::splat(x));
        let eol = S::to_bitmask(S::test(c, S::splat(C_EOL)));
        let word = S::to_bitmask(S::test(c, S::splat(C_WORD)));
        let blank = S::to_bitmask(S::test(c, S::splat(C_BLANK)));
        let stop = S::to_bitmask(S::or(S::or(S::or(is(b'"'), is(b'\\')), S::or(is(b'$'), is(b'{'))), is(b'`')));
        let star = S::to_bitmask(S::or(is(b'*'), is(b'/')));
        let quote = S::to_bitmask(S::or(is(b'\''), is(b'\\')));
        let line = eol | S::to_bitmask(is(b'?'));
        ([word, blank, eol, stop, star, quote, line], S::to_bitmask(is(0)))
    }
}

/// Stage 1 over `src`: each block's masks, the last block's padded, and its first NUL's offset.
#[inline(always)]
unsafe fn stage1<S: Simd8x64>(src: &[u8]) -> (Vec<Masks>, Option<usize>) {
    let mut out = Vec::with_capacity(src.len().div_ceil(64));
    let mut nul = None;
    let mut at = 0;
    while let Some(b) = src.get(at..at + 64) {
        let (m, z) = unsafe { masks::<S>(b.try_into().expect("64 bytes")) };
        out.push(m);
        if z != 0 && nul.is_none() {
            nul = Some(at + z.trailing_zeros() as usize);
        }
        at += 64;
    }
    if at < src.len() {
        let mut b = [0u8; 64];
        let n = src.len() - at;
        b[..n].copy_from_slice(&src[at..]);
        let (mut m, z) = unsafe { masks::<S>(&b) };
        let past = !0u64 << n;
        if z & !past != 0 && nul.is_none() {
            nul = Some(at + z.trailing_zeros() as usize);
        }
        m[WORD] &= !past;
        m[BLANK] &= !past;
        for v in &mut m[EOL..MASKS] {
            *v |= past;
        }
        out.push(m);
    }
    (out, nul)
}

rerail_simd8::dispatch! {
    fn stage1_best(src: &[u8]) -> (Vec<Masks>, Option<usize>) = stage1, on stage1_on;
}

const LUT128: [u8; 128] = {
    let mut t = [0u8; 128];
    let mut b = 0usize;
    while b < 128 {
        let c = LO[b & 15] & HI[b >> 4];
        let mut m = 0u8;
        if c & C_WORD != 0 { m |= 1 << WORD; }
        if c & C_BLANK != 0 { m |= 1 << BLANK; }
        if c & C_EOL != 0 { m |= 1 << EOL; }
        if b == b'"' as usize || b == b'\\' as usize || b == b'$' as usize || b == b'{' as usize || b == b'`' as usize { m |= 1 << STOP; }
        if b == b'*' as usize || b == b'/' as usize { m |= 1 << STAR; }
        if b == b'\'' as usize || b == b'\\' as usize { m |= 1 << QUOTE; }
        if c & C_EOL != 0 || b == b'?' as usize { m |= 1 << LINE; }
        t[b] = m;
        b += 1;
    }
    t
};

fn stage1_wide(src: &[u8]) -> (Vec<Masks>, Option<usize>) {
    let n_blocks = src.len() / 64;
    let total = src.len().div_ceil(64);
    if n_blocks >= 4 {
        let mut out = vec![[0u64; MASKS]; total];
        if rerail_simd8::slice::try_stage1_ascii128_masks(&mut out[..n_blocks], src, &LUT128, None) {
            let at = n_blocks * 64;
            if at < src.len() {
                let mut b = [0u8; 64];
                let n = src.len() - at;
                b[..n].copy_from_slice(&src[at..]);
                let (mut m, _) = unsafe { masks::<rerail_simd8::Vector>(&b) };
                let past = !0u64 << n;
                m[WORD] &= !past;
                m[BLANK] &= !past;
                for v in &mut m[EOL..MASKS] {
                    *v |= past;
                }
                out[n_blocks] = m;
            }
            return (out, src.iter().position(|&b| b == 0));
        }
    }
    stage1_best(src)
}

const LUT128: [u8; 128] = {
    let mut t = [0u8; 128];
    let mut b = 0usize;
    while b < 128 {
        let c = LO[b & 15] & HI[b >> 4];
        let mut m = 0u8;
        if c & C_WORD != 0 { m |= 1 << WORD; }
        if c & C_BLANK != 0 { m |= 1 << BLANK; }
        if c & C_EOL != 0 { m |= 1 << EOL; }
        if b == b'"' as usize || b == b'\\' as usize || b == b'$' as usize || b == b'{' as usize || b == b'`' as usize { m |= 1 << STOP; }
        if b == b'*' as usize || b == b'/' as usize { m |= 1 << STAR; }
        if b == b'\'' as usize || b == b'\\' as usize { m |= 1 << QUOTE; }
        if c & C_EOL != 0 || b == b'?' as usize { m |= 1 << LINE; }
        t[b] = m;
        b += 1;
    }
    t
};

fn stage1_wide(src: &[u8]) -> Vec<Masks> {
    let n_blocks = src.len() / 64;
    let total = src.len().div_ceil(64);
    if n_blocks >= 4 {
        let mut out = vec![[0u64; MASKS]; total];
        if rerail_simd8::slice::try_stage1_ascii128_masks(&mut out[..n_blocks], src, &LUT128, None) {
            let at = n_blocks * 64;
            if at < src.len() {
                let mut b = [0u8; 64];
                let n = src.len() - at;
                b[..n].copy_from_slice(&src[at..]);
                let mut m = unsafe { masks::<rerail_simd8::Vector>(&b) };
                let past = !0u64 << n;
                m[WORD] &= !past;
                m[BLANK] &= !past;
                for v in &mut m[EOL..MASKS] {
                    *v |= past;
                }
                out[n_blocks] = m;
            }
            return out;
        }
    }
    stage1_best(src)
}

/// The text's masks (stage 1), for the lexer's scans (stage 2).
pub struct Blocks {
    m: rerail_simd8::blocks::Masks<MASKS>,
    nul: Option<usize>,
}

impl Blocks {
    /// Stage 1 over `src`, on the best backend the CPU runs.
    pub fn of(src: &[u8]) -> Self {
        let (masks, nul) = stage1_wide(src);
        Blocks { m: rerail_simd8::blocks::Masks::new(src.len(), masks), nul }
    }

    /// The first NUL byte's offset, if `src` contains one.
    #[inline]
    pub fn first_nul(&self) -> Option<usize> {
        self.nul
    }

    /// The first byte from `at` on whose bit in mask `k` is `set`.
    #[inline(always)]
    fn next(&self, at: usize, k: usize, set: bool) -> usize {
        self.m.next(at, k, set)
    }

    /// The end of a run of `[A-Za-z0-9_$]` from `at`.
    #[inline]
    pub fn word_end(&self, at: usize) -> usize {
        self.next(at, WORD, false)
    }

    /// The end of a run of blanks (`' '`, `'\t'`, `'\v'`, `'\f'`) from `at`.
    #[inline]
    pub fn blank_end(&self, at: usize) -> usize {
        self.next(at, BLANK, false)
    }

    /// The end of a run of line ends (`\n`, `\r`) from `at`.
    #[inline]
    pub fn eol_end(&self, at: usize) -> usize {
        self.next(at, EOL, false)
    }

    /// The first `\n` or `\r` from `at` (or the text's length): a line comment's end.
    #[inline]
    pub fn eol(&self, at: usize) -> usize {
        self.next(at, EOL, true)
    }

    /// The first `"`, `\`, `$`, `{` or `` ` `` from `at`: where a double-quoted string's (or a
    /// heredoc's, a shell command's) text may end.
    #[inline]
    pub fn string_stop(&self, at: usize) -> usize {
        self.next(at, STOP, true)
    }

    /// The first `'` or `\` from `at`: where a single-quoted string's text may end.
    #[inline]
    pub fn quote_stop(&self, at: usize) -> usize {
        self.next(at, QUOTE, true)
    }

    /// The first `\n`, `\r` or `?` from `at`: where a line comment may end (`?>` ends one).
    #[inline]
    pub fn line_stop(&self, at: usize) -> usize {
        self.next(at, LINE, true)
    }

    /// The first `*` or `/` from `at`: where a block comment may end or another open.
    #[inline]
    pub fn star(&self, at: usize) -> usize {
        self.next(at, STAR, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The masks one byte at a time.
    fn scalar(src: &[u8]) -> Vec<Masks> {
        let mut out = vec![[0u64; MASKS]; src.len().div_ceil(64)];
        for (b, o) in out.iter_mut().enumerate() {
            for i in 0..64 {
                let at = b * 64 + i;
                let Some(&c) = src.get(at) else {
                    for m in &mut o[EOL..] {
                        *m |= 1 << i;
                    }
                    continue;
                };
                let bit = |x: bool| u64::from(x) << i;
                o[WORD] |= bit(c.is_ascii_alphanumeric() || c == b'_');
                o[BLANK] |= bit(matches!(c, b' ' | b'\t' | 0x0b | 0x0c));
                o[EOL] |= bit(matches!(c, b'\n' | b'\r'));
                o[STOP] |= bit(matches!(c, b'"' | b'\\' | b'$' | b'{' | b'`'));
                o[STAR] |= bit(matches!(c, b'*' | b'/'));
                o[QUOTE] |= bit(matches!(c, b'\'' | b'\\'));
                o[LINE] |= bit(matches!(c, b'\n' | b'\r' | b'?'));
            }
        }
        out
    }

    #[test]
    fn every_backend_gives_the_byte_tests_masks() {
        let mut x = 0x9e37_79b9_7f4a_7c15u64;
        let alphabet = b"aZ_9$ \t\x0b\n\r\x0c'\"`\\{}#.(@[]/*<>&\x7f";
        for len in [0usize, 1, 63, 64, 65, 200, 1000] {
            for _ in 0..20 {
                let src: Vec<u8> = (0..len)
                    .map(|_| {
                        x ^= x << 13;
                        x ^= x >> 7;
                        x ^= x << 17;
                        if x.is_multiple_of(3) { (x >> 16) as u8 } else { alphabet[(x >> 8) as usize % alphabet.len()] }
                    })
                    .collect();
                let want = scalar(&src);
                for be in rerail_simd8::Backend::ALL {
                    if let Some((got, nul)) = stage1_on(be, &src) {
                        assert_eq!(got, want, "{be:?}, {len} bytes");
                        assert_eq!(nul, src.iter().position(|&b| b == 0), "{be:?}, {len} bytes");
                    }
                }
            }
        }
        for c in 0..=255u8 {
            assert_eq!(is_word(c), c.is_ascii_alphanumeric() || c == b'_', "{c}");
        }
    }

    #[test]
    fn runs_end_where_they_should() {
        let s = b"abc_9 \t x";
        let b = Blocks::of(s);
        assert_eq!(b.word_end(0), 5);
        assert_eq!(b.blank_end(5), 8);
        let long = [b'a'; 200];
        assert_eq!(Blocks::of(&long).word_end(3), 200);
        assert_eq!(Blocks::of(b"// x\r\n").eol(0), 4);
        assert_eq!(Blocks::of(b"// x\r\n\ny").eol_end(4), 7);
        assert_eq!(Blocks::of(b"ab\\c\"").string_stop(0), 2);
        assert_eq!(Blocks::of(b"ab$c").string_stop(0), 2);
        assert_eq!(Blocks::of(b"ab'c").quote_stop(0), 2);
        assert_eq!(Blocks::of(b"// a ?> b").line_stop(2), 5);
        assert_eq!(Blocks::of(b"/* a */").star(2), 5);
    }
}
