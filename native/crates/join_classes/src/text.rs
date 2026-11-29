//! The text parts: a text a row makes, read where its atom's bytes lie, and the tests of it.

use crate::chunk::{CHUNK, Chunk};
use crate::parts::{Step, Val};

/// Atom `v`'s bytes in the atoms' directory `atoms`: none for a value no run of them holds.
#[inline(always)]
fn atom<'a>(atoms: *const u8, v: i64) -> Option<&'a [u8]> {
    if !(0..=u32::MAX as i64).contains(&v) {
        return None;
    }
    // SAFETY: the launch's atoms' directory, its blocks mapped while the class runs (its setup's maker's).
    unsafe { rerail_blocks::atoms::str_in(atoms, v as u32) }
}

#[inline(always)]
fn val<const S: usize>(v: Val, c: &Chunk<S>, r: usize) -> i64 {
    match v {
        Val::Slot(k) => c.cols[k][r],
        Val::Const(x) => x,
    }
}

/// A substring's characters `[a, b)` of a text of `nc` characters, as the program's `substr_range` gives them:
/// `f` 3 a start from 0 and a length, 4 a slice's bounds (negatives from the end), 7 a start from 1 and a length.
pub fn substr_range(f: u32, n0: i64, n1: i64, nc: i64) -> (i64, i64) {
    if f == 4 {
        let a = (if n0 < 0 { nc.wrapping_add(n0) } else { n0 }).clamp(0, nc);
        let b = (if n1 < 0 { nc.wrapping_add(n1) } else { n1 }).clamp(0, nc);
        return (a, b.max(a));
    }
    let (mut p1, mut p2) = (if f == 3 { n0.wrapping_add(1) } else { n0 }, n1);
    let neg = p2 < 0;
    if neg {
        p2 = p2.wrapping_neg();
    }
    if p1 < 0 {
        p1 = p1.wrapping_add(nc);
        if p1 < 0 {
            p2 = p2.wrapping_add(p1).max(0);
            p1 = 0;
        }
    } else if p1 > 0 {
        p1 -= 1;
    } else if p2 > 0 {
        p2 -= 1;
    }
    if neg {
        p1 = p1.wrapping_sub(p2);
        if p1 < 0 {
            p2 = p2.wrapping_add(p1);
            p1 = 0;
        }
    }
    let a = p1.clamp(0, nc);
    (a, p1.wrapping_add(p2).clamp(a, nc))
}

/// The byte where character `k` of `x` starts (its length past its last).
fn char_byte(x: &[u8], k: i64) -> usize {
    let mut seen = 0;
    for (i, &b) in x.iter().enumerate() {
        if b & 0xc0 != 0x80 {
            if seen == k {
                return i;
            }
            seen += 1;
        }
    }
    x.len()
}

/// A made text as a slot holds it (`SubText`'s): short, its bytes' address `<< 16 | len` (the address under 2^47, the
/// length under 2^16: never negative); else long, `i64::MIN | offset << 31 | len` (each under 2^31) of the bytes in the
/// atom in the source slot, which `TextIs` reads again.
const SHORT: usize = 0xffff;

#[inline(always)]
fn packed(x: &[u8], a: usize, b: usize) -> i64 {
    let p = x[a..].as_ptr() as u64;
    let len = b - a;
    if p >> 47 == 0 && len < SHORT {
        ((p as i64) << 16) | len as i64
    } else {
        assert!(a < 1 << 31 && len < 1 << 31, "a text of 2^31 bytes");
        i64::MIN | ((a as i64) << 31) | len as i64
    }
}

/// The bytes of characters `[a, b)` of `x` (`b >= a >= 0`), clamped to its end: only the bytes before character `b`
/// read (a first character's one byte, where it is ASCII).
#[inline(always)]
fn char_span(x: &[u8], a: i64, b: i64) -> (usize, usize) {
    let (a, b) = (a as usize, b as usize);
    // ASCII up to `b`: characters are bytes.
    let end = b.min(x.len());
    if x[..end].is_ascii() && (end == x.len() || end == b) {
        return (a.min(end), end);
    }
    (char_byte(x, a as i64), char_byte(x, b as i64))
}

/// Slot `to` of each live row: the substring of the atom in slot `from` (`substr_range`'s `f`, its bounds `n0` and
/// `n1`), as its bytes where the atom lies (`packed`): never written out. A row whose atom no run holds is no longer
/// live, and `unheld` counts it (the program's stage runs such a stratum on the host).
pub struct SubText;
pub struct SubTextSetup {
    pub atoms: *const u8,
    pub f: u32,
    pub from: usize,
    pub n0: Val,
    pub n1: Val,
    pub to: usize,
    pub unheld: core::cell::Cell<u64>,
}

impl<const S: usize> Step<S> for SubText {
    type Setup<'a> = SubTextSetup;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &SubTextSetup, c: &mut Chunk<S>, next: &mut N) {
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        for &r in &at[..n] {
            let r = r as usize;
            let Some(x) = atom(s.atoms, c.cols[s.from][r]) else {
                c.live[r / 64] &= !(1 << (r % 64));
                s.unheld.set(s.unheld.get() + 1);
                continue;
            };
            let (n0, n1) = (val(s.n0, c, r), val(s.n1, c, r));
            // A start and a length both past their least (`substr_range`'s 3 from 0, 7 from 1): no count of the whole
            // text's characters, only of those the range reaches.
            let (a, b) = match s.f {
                3 if n0 >= 0 && n1 >= 0 => char_span(x, n0, n0.saturating_add(n1)),
                7 if n0 >= 1 && n1 >= 0 => char_span(x, n0 - 1, (n0 - 1).saturating_add(n1)),
                _ => {
                    let ascii = x.is_ascii();
                    let nc = if ascii { x.len() } else { x.iter().filter(|&&b| b & 0xc0 != 0x80).count() } as i64;
                    let (a, b) = substr_range(s.f, n0, n1, nc);
                    if ascii { (a as usize, b as usize) } else { (char_byte(x, a), char_byte(x, b)) }
                }
            };
            c.cols[s.to][r] = packed(x, a, b);
        }
        next(c);
    }
}

/// A test of a made text (`SubText`'s, in slot `range`, of the atom in slot `src`) against the text of atom `y`, the
/// program's `textop` (mode 7): `op` 0 the two equal, 1 the made text `y`'s prefix, 2 its suffix; rows whose verdict
/// is not `keep` are no longer live. A row whose `y` no run holds is no longer live (`unheld`). A constant `y` is
/// read once (`new`).
pub struct TextIs;
pub struct TextIsSetup {
    pub atoms: *const u8,
    pub src: usize,
    pub range: usize,
    pub y: Val,
    pub op: u32,
    pub keep: bool,
    pub unheld: core::cell::Cell<u64>,
    /// A constant `y`'s bytes (its address and length; `None` where no run holds it), read once.
    y_text: Option<Option<(*const u8, usize)>>,
}

impl TextIsSetup {
    pub fn new(atoms: *const u8, src: usize, range: usize, y: Val, op: u32, keep: bool) -> TextIsSetup {
        let y_text = match y {
            Val::Const(v) => Some(atom(atoms, v).map(|t| (t.as_ptr(), t.len()))),
            Val::Slot(_) => None,
        };
        TextIsSetup { atoms, src, range, y, op, keep, unheld: Default::default(), y_text }
    }
}

impl<const S: usize> Step<S> for TextIs {
    type Setup<'a> = TextIsSetup;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &TextIsSetup, c: &mut Chunk<S>, next: &mut N) {
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        for &r in &at[..n] {
            let r = r as usize;
            let y = match s.y_text {
                // SAFETY: a constant's bytes in the atoms' blocks, mapped while the class runs.
                Some(t) => t.map(|(p, l)| unsafe { core::slice::from_raw_parts(p, l) }),
                None => atom(s.atoms, val(s.y, c, r)),
            };
            let m = c.cols[s.range][r];
            let x = if m >= 0 {
                // SAFETY: `SubText`'s bytes of an atom, where its blocks are mapped while the class runs.
                Some(unsafe { core::slice::from_raw_parts((m >> 16) as usize as *const u8, (m & SHORT as i64) as usize) })
            } else {
                let (a, len) = (((m >> 31) & ((1 << 31) - 1)) as usize, (m & ((1 << 31) - 1)) as usize);
                atom(s.atoms, c.cols[s.src][r]).map(|t| &t[a..a + len])
            };
            let (Some(x), Some(y)) = (x, y) else {
                c.live[r / 64] &= !(1 << (r % 64));
                s.unheld.set(s.unheld.get() + 1);
                continue;
            };
            let is = match s.op {
                0 => x == y,
                1 => y.starts_with(x),
                _ => y.ends_with(x),
            };
            if is != s.keep {
                c.live[r / 64] &= !(1 << (r % 64));
            }
        }
        next(c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `substr_range`: `f` 3 a start from 0 and a length (SQL's `substr` of the start plus one), a negative start from
    /// the end; `f` 4 a slice's bounds, negatives from the end.
    #[test]
    fn a_substrings_range_is_the_programs() {
        assert_eq!(substr_range(3, 1, 3, 10), (1, 4));
        assert_eq!(substr_range(3, 4, 100, 10), (4, 10));
        assert_eq!(substr_range(3, -3, 2, 10), (8, 10));
        assert_eq!(substr_range(3, 0, 2, 10), (0, 2));
        assert_eq!(substr_range(4, 2, -1, 10), (2, 9));
    }

    /// A text's characters past ASCII counted and cut by character, not byte.
    #[test]
    fn a_character_is_cut_whole() {
        let x = "aé😀b".as_bytes();
        assert_eq!((char_byte(x, 1), char_byte(x, 2), char_byte(x, 3), char_byte(x, 4)), (1, 3, 7, 8));
    }

    /// A range read only as far as it reaches (`char_span`) is the one `substr_range` gives over the whole count.
    #[test]
    fn a_range_read_to_its_end_is_the_whole_counts() {
        for t in ["", "abc", "abcdefgh", "aé😀b", "éé", "abé"] {
            let x = t.as_bytes();
            let nc = t.chars().count() as i64;
            for n0 in 0..6 {
                for n1 in 0..6 {
                    let (a, b) = substr_range(3, n0, n1, nc);
                    assert_eq!(char_span(x, n0, n0 + n1), (char_byte(x, a), char_byte(x, b)), "{t} 3 {n0} {n1}");
                    if n0 >= 1 {
                        let (a, b) = substr_range(7, n0, n1, nc);
                        assert_eq!(char_span(x, n0 - 1, n0 - 1 + n1), (char_byte(x, a), char_byte(x, b)), "{t} 7 {n0} {n1}");
                    }
                }
            }
        }
    }

    /// A made text's slot: short ones by address, long ones by their atom's offset (`TextIs` reads both back).
    #[test]
    fn a_made_text_packs_short_and_long() {
        let x = vec![b'a'; 70_000];
        let m = packed(&x, 3, 10);
        assert!(m >= 0 && (m & SHORT as i64) == 7);
        let m = packed(&x, 3, 69_000);
        assert!(m < 0 && ((m >> 31) & ((1 << 31) - 1)) == 3 && (m & ((1 << 31) - 1)) == 68_997);
    }
}
