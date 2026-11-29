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

/// Slot `to` of each live row: the substring of the atom in slot `from` (`substr_range`'s `f`, its bounds `n0` and
/// `n1`), as its bytes' range in that atom, `start << 32 | len`: read where the atom lies, never written out. A row
/// whose atom no run holds is no longer live, and `unheld` counts it (the program's stage runs such a stratum on the
/// host).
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
            let ascii = x.is_ascii();
            let nc = if ascii { x.len() } else { x.iter().filter(|&&b| b & 0xc0 != 0x80).count() } as i64;
            let (a, b) = substr_range(s.f, val(s.n0, c, r), val(s.n1, c, r), nc);
            let (a, b) = if ascii { (a as usize, b as usize) } else { (char_byte(x, a), char_byte(x, b)) };
            c.cols[s.to][r] = ((a as i64) << 32) | (b - a) as i64;
        }
        next(c);
    }
}

/// A test of a made text (`SubText`'s range of the atom in slot `src`, in slot `range`) against the text of atom
/// `y`, the program's `textop` (mode 7): `op` 0 the two equal, 1 the made text `y`'s prefix, 2 its suffix; rows whose
/// verdict is not `keep` are no longer live. A row whose `y` no run holds is no longer live (`unheld`).
pub struct TextIs;
pub struct TextIsSetup {
    pub atoms: *const u8,
    pub src: usize,
    pub range: usize,
    pub y: Val,
    pub op: u32,
    pub keep: bool,
    pub unheld: core::cell::Cell<u64>,
}

impl<const S: usize> Step<S> for TextIs {
    type Setup<'a> = TextIsSetup;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &TextIsSetup, c: &mut Chunk<S>, next: &mut N) {
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        for &r in &at[..n] {
            let r = r as usize;
            let (Some(x), Some(y)) = (atom(s.atoms, c.cols[s.src][r]), atom(s.atoms, val(s.y, c, r))) else {
                c.live[r / 64] &= !(1 << (r % 64));
                s.unheld.set(s.unheld.get() + 1);
                continue;
            };
            let range = c.cols[s.range][r];
            let x = &x[(range >> 32) as usize..][..(range & 0xffff_ffff) as usize];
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
}
