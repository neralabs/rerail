//! The text parts: a text a row makes, read where its atom's bytes lie, and the tests of it.

use rerail_ukl_rust::join_program::ClassArena;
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
    /// Where `range` holds a `MadeText`'s value: the book it is a place in (else `SubText`'s packed bytes).
    pub book: Option<Texts>,
    /// A constant `y`'s bytes (its address and length; `None` where no run holds it), read once.
    y_text: Option<Option<(*const u8, usize)>>,
}

impl TextIsSetup {
    pub fn new(atoms: *const u8, src: usize, range: usize, y: Val, op: u32, keep: bool) -> TextIsSetup {
        let y_text = match y {
            Val::Const(v) => Some(atom(atoms, v).map(|t| (t.as_ptr(), t.len()))),
            Val::Slot(_) => None,
        };
        TextIsSetup { atoms, src, range, y, op, keep, unheld: Default::default(), book: None, y_text }
    }

    /// Its made text a `MadeText`'s value in `book`.
    pub fn of_book(mut self, book: Texts) -> Self {
        self.book = Some(book);
        self
    }
}

impl<const S: usize> Step<S> for TextIs {
    type Setup<'a> = TextIsSetup;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &TextIsSetup, c: &mut Chunk<S>, next: &mut N) {
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        // A site of atoms' ids: a `y` no atom is equals no text (the walk compares the ids).
        let ids = s.book.as_ref().is_some_and(|b| b.borrow().ids);
        for &r in &at[..n] {
            let r = r as usize;
            let y = match s.y_text {
                // SAFETY: a constant's bytes in the atoms' blocks, mapped while the class runs.
                Some(t) => t.map(|(p, l)| unsafe { core::slice::from_raw_parts(p, l) }),
                None => atom(s.atoms, val(s.y, c, r)),
            };
            let m = c.cols[s.range][r];
            let book = s.book.as_ref().map(|b| b.borrow());
            let x = if let Some(b) = &book {
                // SAFETY: the book's texts are live while its run is (`Book::get`'s).
                Some(unsafe { b.get(m) }.unwrap_or(&[]))
            } else if m >= 0 {
                // SAFETY: `SubText`'s bytes of an atom, where its blocks are mapped while the class runs.
                Some(unsafe { core::slice::from_raw_parts((m >> 16) as usize as *const u8, (m & SHORT as i64) as usize) })
            } else {
                let (a, len) = (((m >> 31) & ((1 << 31) - 1)) as usize, (m & ((1 << 31) - 1)) as usize);
                atom(s.atoms, c.cols[s.src][r]).map(|t| &t[a..a + len])
            };
            let (Some(x), Some(y)) = (x, y) else {
                if ids {
                    if s.keep {
                        c.live[r / 64] &= !(1 << (r % 64));
                    }
                    continue;
                }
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

/// A class run's made texts, one value a content (as the program's canonical arena keeps them, decision 0659): a
/// text's value is its place here; its bytes where its source lies (a node's text, `lying`) or held here (`made`).
/// Or a program's arena's (`in_arena`, a class job's): each text made into it as its stages' are, its value theirs.
#[derive(Default)]
pub struct Book {
    texts: Vec<(*const u8, usize)>,
    held: Vec<Box<[u8]>>,
    by_text: std::collections::HashMap<&'static [u8], i64, foldhash::fast::FixedState>,
    arena: Option<ClassArena>,
    /// A site whose symbols are ids of its atoms, read as its walk reads them (`of_ids`).
    pub ids: bool,
}

/// The book a class's text parts share (`class::parts` makes one a run).
pub type Texts = std::rc::Rc<core::cell::RefCell<Book>>;

impl Book {
    /// The book of a program's arena `ar` (`join_program::arena_text`): its texts made there, as its stages' are.
    ///
    /// # Safety
    ///
    /// `ar`'s arena (and its canonical table, where canonical) is live while the book is.
    pub unsafe fn in_arena(ar: ClassArena) -> Texts {
        std::rc::Rc::new(core::cell::RefCell::new(Book { arena: Some(ar), ..Default::default() }))
    }

    /// The book of a site whose symbols are its atoms' ids, read as its walk reads them (setfix's `with_name`): a
    /// value no atom is reads as no text, where a text is made of it, and equals no text, where one is compared with
    /// it. Nothing is flagged `unheld`: no stratum goes elsewhere for it.
    pub fn of_ids() -> Texts {
        std::rc::Rc::new(core::cell::RefCell::new(Book { ids: true, ..Default::default() }))
    }

    /// Its texts so far (their values `0..`).
    pub fn len(&self) -> usize {
        self.texts.len()
    }

    /// Whether it holds no text.
    pub fn is_empty(&self) -> bool {
        self.texts.is_empty()
    }

    fn put(&mut self, b: &'static [u8]) -> i64 {
        let v = self.texts.len() as i64;
        self.texts.push((b.as_ptr(), b.len()));
        self.by_text.insert(b, v);
        v
    }

    /// The value of text `b`, which lies where it stays while the book is read.
    ///
    /// # Safety
    ///
    /// `b`'s bytes are live, unchanged, while the book is (its run's views').
    pub unsafe fn lying(&mut self, b: &[u8]) -> i64 {
        if self.arena.is_some() {
            return self.made(b);
        }
        // SAFETY: as this function's.
        let b: &'static [u8] = unsafe { core::slice::from_raw_parts(b.as_ptr(), b.len()) };
        match self.by_text.get(b) {
            Some(&v) => v,
            None => self.put(b),
        }
    }

    /// The value of text `b`, its bytes held here where no text of them is yet.
    pub fn made(&mut self, b: &[u8]) -> i64 {
        if let Some(ar) = &self.arena {
            // SAFETY: the arena is live while the book is (`in_arena`'s).
            return unsafe { rerail_ukl_rust::join_program::arena_text(ar, b) };
        }
        if let Some(&v) = self.by_text.get(b) {
            return v;
        }
        let h: Box<[u8]> = b.into();
        // SAFETY: a held text's bytes are boxed: they stay where they are while the book holds them.
        let s: &'static [u8] = unsafe { core::slice::from_raw_parts(h.as_ptr(), h.len()) };
        self.held.push(h);
        self.put(s)
    }

    /// The bytes of text `v`: none for a value it holds no text of.
    ///
    /// # Safety
    ///
    /// The sources its texts lie in are live (`lying`'s).
    pub unsafe fn get<'a>(&self, v: i64) -> Option<&'a [u8]> {
        if let Some(ar) = &self.arena {
            // SAFETY: as `made`'s.
            return unsafe { rerail_ukl_rust::join_program::arena_text_bytes(ar.a, v) };
        }
        let &(p, n) = self.texts.get(usize::try_from(v).ok()?)?;
        // SAFETY: as this function's; a held text's are the book's own.
        Some(if n == 0 { &[] } else { unsafe { core::slice::from_raw_parts(p, n) } })
    }
}

/// A made text's operand (`txt_of`'s kinds): a symbol (0), a cat of two, dotted (1) or not (2), a made text (3), or a
/// node's text (4), read through its stage's node view (the stage's record, live while the class runs).
#[derive(Clone, Copy, Debug)]
pub enum Opnd {
    Sym(Val),
    Cat(Val, Val, bool),
    Made(Val),
    Node(Val, *const rerail_ukl_rust::join_program::Stage),
}

/// How a made text is made of its X (`row_text`'s): a cat of X and Y, dotted where X is not empty (op 0) or not
/// (op 1, `str_concat`); X whole (`TEXTFN_COPY`); a number's digits (`to_string`), zero-padded to a width
/// (`zero_pad`, 0 to 64), the sign first; X less prefix Y and suffix Z (`str_between`), no row where X has not both.
#[derive(Clone, Copy, Debug)]
pub enum Make {
    Cat { dot: bool, y: Opnd },
    Copy,
    Between { y: Opnd, z: Opnd },
    /// `replace_all` of the replacer at `g` (the stage's automaton) in X by Y.
    Replace { g: *const u8, y: Opnd },
    /// `sql_replace`: Y's every place in X (left to right, none overlapping) by Z.
    LitReplace { y: Opnd, z: Opnd },
    Digits { n: Val, width: Option<Val> },
}

/// Slot `to` of each live row: the text made of its X (`make`), its value in the run's book (`Texts`), one a content,
/// as the program's `row_text` makes it into its canonical arena. A symbol no run holds makes its text of none and is
/// counted `unheld` (the program's flag: its stratum is then the host's).
pub struct MadeText;
pub struct MadeTextSetup {
    pub atoms: *const u8,
    pub book: Texts,
    pub x: Opnd,
    pub make: Make,
    pub to: usize,
    /// Kept in the store's rolling cache (`ROW_KEPT`): the cache, its functions' id and the source symbol (key 7).
    pub kept: Option<(*const u8, u32, Val)>,
    /// Found among the atoms (decision 0666, the program's `ROW_FIND`): its value the atom the text is, found in the
    /// atoms' directory by the store's hash of it (this function), and no row where no atom is.
    pub found: Option<fn(&[u8]) -> u64>,
    pub unheld: core::cell::Cell<u64>,
    buf: core::cell::RefCell<Vec<u8>>,
}

impl MadeTextSetup {
    pub fn new(atoms: *const u8, book: Texts, x: Opnd, make: Make, to: usize) -> Self {
        MadeTextSetup { atoms, book, x, make, to, kept: None, found: None, unheld: Default::default(), buf: Default::default() }
    }

    /// Its value the atom its text is, found by the store's hash `hash` (`found`), no row where none is.
    pub fn found(mut self, hash: fn(&[u8]) -> u64) -> Self {
        self.found = Some(hash);
        self
    }

    /// Its texts kept as `kept` says (`MadeTextSetup::kept`'s).
    pub fn kept(mut self, kept: Option<(*const u8, u32, Val)>) -> Self {
        self.kept = kept;
        self
    }

    fn put<const S: usize>(&self, o: Opnd, c: &Chunk<S>, r: usize, out: &mut Vec<u8>) -> bool {
        opnd_bytes(self.atoms, &self.book, o, c, r, out)
    }
}

/// Operand `o` of row `r`, its bytes put after `out`'s (a made text's from `book`); whether every symbol it reads is
/// held (one that is not reads as none, as the program's `sym_text`).
fn opnd_bytes<const S: usize>(atoms: *const u8, book: &Texts, o: Opnd, c: &Chunk<S>, r: usize, out: &mut Vec<u8>) -> bool {
    {
        let sym = |v: Val, out: &mut Vec<u8>| match atom(atoms, val(v, c, r)) {
            Some(b) => {
                out.extend_from_slice(b);
                true
            }
            None => false,
        };
        match o {
            Opnd::Sym(a) => sym(a, out),
            Opnd::Cat(a, b, dot) => {
                let at = out.len();
                let ok = sym(a, out);
                if dot && out.len() > at {
                    out.push(b'.');
                }
                sym(b, out) && ok
            }
            Opnd::Made(v) => {
                // SAFETY: the book's texts are live while its run is (`Book::get`'s).
                if let Some(b) = unsafe { book.borrow().get(val(v, c, r)) } {
                    out.extend_from_slice(b);
                }
                true
            }
            // SAFETY: the stage's node view is live while its run is (`Opnd::Node`'s).
            Opnd::Node(v, st) => match unsafe { rerail_ukl_rust::join_program::node_text(&*st, val(v, c, r)) } {
                Some(b) => {
                    out.extend_from_slice(b);
                    true
                }
                None => false,
            },
        }
    }
}

/// A number's digits (`Make::Digits`'s), `width` its zero-padded width.
fn digits(n: i64, width: Option<i64>, out: &mut Vec<u8>) {
    let s = n.unsigned_abs().to_string();
    let len = s.len() + usize::from(n < 0);
    let pad = width.map_or(0, |w| (w.clamp(0, 64) as usize).saturating_sub(len));
    if n < 0 {
        out.push(b'-');
    }
    out.resize(out.len() + pad, b'0');
    out.extend_from_slice(s.as_bytes());
}

impl<const S: usize> Step<S> for MadeText {
    type Setup<'a> = MadeTextSetup;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &MadeTextSetup, c: &mut Chunk<S>, next: &mut N) {
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        let mut buf = s.buf.borrow_mut();
        let mut yz = Vec::new();
        // A site of atoms' ids: an unheld symbol read as no text (the walk's), nothing flagged.
        let ids = s.book.borrow().ids;
        for &r in &at[..n] {
            let r = r as usize;
            // A text kept by (functions, symbol): copied, not made (`row_text`'s `text_find`).
            let ksym = s.kept.map(|(vc, fns, k)| (vc, fns, val(k, c, r))).filter(|k| (0..=u32::MAX as i64).contains(&k.2));
            // SAFETY: the store's rolling cache, live while the class runs; the bytes copied before it is written.
            if let Some(b) = ksym.and_then(|(vc, fns, sym)| unsafe { rerail_ukl_rust::join_program::kept_text(vc, fns, sym as u32) }) {
                c.cols[s.to][r] = s.book.borrow_mut().made(b);
                continue;
            }
            buf.clear();
            let held_x = s.put(s.x, c, r, &mut buf);
            let mut held = held_x;
            match s.make {
                Make::Copy => {}
                Make::Cat { dot, y } => {
                    if dot && !buf.is_empty() {
                        buf.push(b'.');
                    }
                    held &= s.put(y, c, r, &mut buf);
                }
                Make::Digits { n, width } => {
                    buf.clear();
                    digits(val(n, c, r), width.map(|w| val(w, c, r)), &mut buf);
                }
                Make::Replace { g, y } => {
                    yz.clear();
                    held &= s.put(y, c, r, &mut yz);
                    // SAFETY: the stage's replacer is live while its run is (`Desc::auto`).
                    let made = unsafe { rerail_ukl_rust::join_program::rx_replace(g, &buf, &yz) };
                    buf.clear();
                    buf.extend_from_slice(&made);
                }
                Make::LitReplace { y, z } => {
                    yz.clear();
                    held &= s.put(y, c, r, &mut yz);
                    let ly = yz.len();
                    held &= s.put(z, c, r, &mut yz);
                    let made = rerail_ukl_rust::join_program::lit_replace(&buf, &yz[..ly], &yz[ly..]);
                    buf.clear();
                    buf.extend_from_slice(&made);
                }
                Make::Between { y, z } => {
                    yz.clear();
                    held &= s.put(y, c, r, &mut yz);
                    let ly = yz.len();
                    held &= s.put(z, c, r, &mut yz);
                    let (py, pz) = yz.split_at(ly);
                    // No row: an unheld Y or Z is then not flagged (the program's), an unheld X is (below).
                    if (held_x || ids) && (buf.len() < py.len() + pz.len() || !buf.starts_with(py) || !buf.ends_with(pz)) {
                        c.live[r / 64] &= !(1 << (r % 64));
                        continue;
                    }
                    let keep = buf.len() - pz.len();
                    buf.truncate(keep);
                    buf.drain(..py.len());
                }
            }
            if !held && !ids {
                s.unheld.set(s.unheld.get() + 1);
            } else if let Some((vc, fns, sym)) = ksym {
                // Made: kept for the next reader (`row_text`'s `text_open`), at most 4096 bytes.
                // SAFETY: as the read's.
                unsafe { rerail_ukl_rust::join_program::keep_text(vc, fns, sym as u32, &buf) };
            }
            if let Some(hash) = s.found {
                // SAFETY: the run's atoms' directory, its blocks mapped while the class runs.
                match unsafe { rerail_blocks::atoms::find_in(s.atoms, &buf, hash(&buf)) } {
                    Some(a) => c.cols[s.to][r] = i64::from(a),
                    None => c.live[r / 64] &= !(1 << (r % 64)),
                }
                continue;
            }
            c.cols[s.to][r] = s.book.borrow_mut().made(&buf);
        }
        next(c);
    }
}

/// Slot `to` of each live row: `str_cmp` of X and Y (`f` 0: -1, 0 or 1, by their bytes, then their lengths) or `instr`
/// (`f` 2: where Y first is in X, in characters from 1; 0 where it is not), as the program's `strcmp_value`. A symbol
/// no run holds reads as none and is counted `unheld` (the program's flag: its stratum is then the host's).
pub struct TextCmp;
pub struct TextCmpSetup {
    pub atoms: *const u8,
    pub book: Texts,
    pub f: u32,
    pub x: Opnd,
    pub y: Opnd,
    pub to: usize,
    pub unheld: core::cell::Cell<u64>,
}

impl<const S: usize> Step<S> for TextCmp {
    type Setup<'a> = TextCmpSetup;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &TextCmpSetup, c: &mut Chunk<S>, next: &mut N) {
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        let (mut x, mut y) = (Vec::new(), Vec::new());
        for &r in &at[..n] {
            let r = r as usize;
            x.clear();
            y.clear();
            let held = opnd_bytes(s.atoms, &s.book, s.x, c, r, &mut x) & opnd_bytes(s.atoms, &s.book, s.y, c, r, &mut y);
            if !held {
                s.unheld.set(s.unheld.get() + 1);
            }
            c.cols[s.to][r] = if s.f == 2 {
                // An empty Y is at 0 (the program's first place tried).
                let at = if y.is_empty() { Some(0) } else { x.windows(y.len()).position(|w| w == &y[..]) };
                at.map_or(0, |at| x[..at].iter().filter(|&&b| b & 0xc0 != 0x80).count() as i64 + 1)
            } else {
                x.cmp(&y) as i64
            };
        }
        next(c);
    }
}

/// Each live row kept where the stage's automaton's verdict of its X is `want` (`row_text`'s op 3, a text test of a
/// symbol, a cat or a made text; op 5, `verdict`: a symbol's), by the program's own walk (`TextTest`), its rolling
/// cache of verdicts (a memo) not read. A symbol no run holds is counted `unheld` (the program's flag: its stratum is
/// then the host's), its verdict false, a test's row no row; a verdict's value past a symbol's is no symbol, its
/// verdict false, unflagged, as the program's.
pub struct TextTest;
pub struct TextTestSetup {
    pub atoms: *const u8,
    pub book: Texts,
    pub test: rerail_ukl_rust::join_program::TextTest,
    pub x: Opnd,
    pub want: bool,
    pub verdict: bool,
    /// A verdict's rolling cache and its test's id there (decision 0478 R3): its verdicts read there first and kept
    /// there once made, as the program's.
    pub kept: Option<(*const u8, u32)>,
    pub unheld: core::cell::Cell<u64>,
}

impl<const S: usize> Step<S> for TextTest {
    type Setup<'a> = TextTestSetup;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &TextTestSetup, c: &mut Chunk<S>, next: &mut N) {
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        let mut x = Vec::new();
        for &r in &at[..n] {
            let r = r as usize;
            x.clear();
            // An unheld symbol is not walked: a verdict of it is false, a test's row is no row (the program's).
            let is = match s.x {
                Opnd::Sym(v) if s.verdict && !(0..=u32::MAX as i64).contains(&val(v, c, r)) => Some(false),
                // A verdict kept: read, not walked (`verdict_get`); one walked is kept (`verdict_put`).
                Opnd::Sym(v) if s.verdict && s.kept.is_some() => {
                    let ((vc, test), id) = (s.kept.expect("kept"), val(v, c, r) as u32);
                    // SAFETY: the store's rolling cache, live while the class runs.
                    match unsafe { rerail_ukl_rust::join_program::kept_verdict(vc, test, id) } {
                        0 if !opnd_bytes(s.atoms, &s.book, s.x, c, r, &mut x) => {
                            s.unheld.set(s.unheld.get() + 1);
                            Some(false)
                        }
                        0 => {
                            let passes = s.test.accepts(&x);
                            // SAFETY: as the read's.
                            unsafe { rerail_ukl_rust::join_program::keep_verdict(vc, test, id, if passes { 2 } else { 1 }) };
                            Some(passes)
                        }
                        got => Some(got == 2),
                    }
                }
                o if !opnd_bytes(s.atoms, &s.book, o, c, r, &mut x) => {
                    s.unheld.set(s.unheld.get() + 1);
                    s.verdict.then_some(false)
                }
                _ => Some(s.test.accepts(&x)),
            };
            if is != Some(s.want) {
                c.live[r / 64] &= !(1 << (r % 64));
            }
        }
        next(c);
    }
}

/// Each live row kept where the program's `textop_pass` keeps it: X a pattern (or, `split`, a set of them, 0x1f
/// between), Y passing where one is Y (`op` 0), Y's prefix (1) or its suffix (2, 3), the verdict held to `keep`. An
/// unheld operand reads as none and is counted `unheld`, as is a set's separator where `host` (the program's flags:
/// its stratum is then the host's).
pub struct TextOp;
pub struct TextOpSetup {
    pub atoms: *const u8,
    pub book: Texts,
    pub x: Opnd,
    pub y: Opnd,
    pub op: u32,
    pub keep: bool,
    pub split: bool,
    pub host: bool,
    pub unheld: core::cell::Cell<u64>,
}

impl<const S: usize> Step<S> for TextOp {
    type Setup<'a> = TextOpSetup;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &TextOpSetup, c: &mut Chunk<S>, next: &mut N) {
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        let (mut x, mut y) = (Vec::new(), Vec::new());
        // A site of atoms' ids: compared (not `split`), a symbol no atom is equals no text (the walk compares the
        // ids); otherwise, and a cat's part, it reads as no text (the walk's `with_name`); nothing flagged.
        let ids = s.book.borrow().ids;
        for &r in &at[..n] {
            let r = r as usize;
            x.clear();
            y.clear();
            let (hx, hy) = (opnd_bytes(s.atoms, &s.book, s.x, c, r, &mut x), opnd_bytes(s.atoms, &s.book, s.y, c, r, &mut y));
            // A comparison's (not a test's, `split`: its texts read as the walk reads them, none as no text).
            if ids && !s.split {
                let lone = (!hx && matches!(s.x, Opnd::Sym(_))) || (!hy && matches!(s.y, Opnd::Sym(_)));
                if lone && s.keep {
                    c.live[r / 64] &= !(1 << (r % 64));
                }
                if lone {
                    continue;
                }
            }
            let mut flagged = !ids && !(hx & hy);
            let one = |p: &[u8]| match s.op {
                0 => p == &y[..],
                1 => y.starts_with(p),
                _ => y.ends_with(p),
            };
            let is = if s.split {
                flagged |= s.host && x.contains(&0x1f);
                x.split(|&b| b == 0x1f).any(one)
            } else {
                one(&x)
            };
            if flagged {
                s.unheld.set(s.unheld.get() + 1);
            }
            if is != s.keep {
                c.live[r / 64] &= !(1 << (r % 64));
            }
        }
        next(c);
    }
}

/// A function of a row's values its site computes (setfix's: the walk's `strings::functions::eval`, as its
/// `Step::Func` calls it, or its text test), each row's values those of `reads`. Its value a number, or a text made:
/// its place in the book, or (`found`) the atom it is, no row where none is; bound, compared with a slot, or a test's
/// (`FuncInto`). No value: no row. Rows of the same values as the row before share its value.
pub struct Func;

/// Where a function's value goes: bound into a slot, compared with one (the row kept where equal), or none (a test:
/// the row kept where it has a value).
#[derive(Clone, Copy, Debug)]
pub enum FuncInto {
    Bind(usize),
    Eq(usize),
    Keep,
}

/// A function's value for a row (`FuncSetup`'s site's call).
pub enum FuncOut {
    Num(i64),
    /// A text, its bytes in the call's buffer.
    Text,
    None,
}

/// The site's call of a function: a row's values of its `reads`, and a buffer for a text it makes.
pub type FuncCall<'a> = Box<dyn Fn(&[i64], &mut Vec<u8>) -> FuncOut + 'a>;

pub struct FuncSetup<'a> {
    reads: Vec<Val>,
    into: FuncInto,
    book: Texts,
    found: Option<(*const u8, fn(&[u8]) -> u64)>,
    call: FuncCall<'a>,
    /// The last row's values and its value (none before the first row).
    last: core::cell::RefCell<(Vec<i64>, Option<Option<i64>>)>,
}

impl<'a> FuncSetup<'a> {
    /// A function of `reads` by the site's `call`, its value `into`, a text made into `book`.
    pub fn new(reads: Vec<Val>, call: FuncCall<'a>, into: FuncInto, book: Texts) -> Self {
        FuncSetup { reads, into, book, found: None, call, last: Default::default() }
    }

    /// Its text the atom it is, found in the atoms' directory `atoms` by the store's hash `hash`, no row where none is.
    pub fn found(mut self, atoms: *const u8, hash: fn(&[u8]) -> u64) -> Self {
        self.found = Some((atoms, hash));
        self
    }

    /// The value of a row of values `vals`.
    fn value(&self, vals: &[i64], buf: &mut Vec<u8>) -> Option<i64> {
        buf.clear();
        match (self.call)(vals, buf) {
            FuncOut::Num(n) => Some(n),
            FuncOut::None => None,
            FuncOut::Text => match self.found {
                // SAFETY: the run's atoms' directory, its blocks mapped while the class runs (`found`'s caller's).
                Some((atoms, hash)) => unsafe { rerail_blocks::atoms::find_in(atoms, buf, hash(buf)) }.map(i64::from),
                None => Some(self.book.borrow_mut().made(buf)),
            },
        }
    }
}

impl<const S: usize> Step<S> for Func {
    type Setup<'a> = FuncSetup<'a>;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &FuncSetup<'_>, c: &mut Chunk<S>, next: &mut N) {
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        let mut buf = Vec::new();
        let mut vals = Vec::with_capacity(s.reads.len());
        let last = &mut *s.last.borrow_mut();
        for &r in &at[..n] {
            let r = r as usize;
            vals.clear();
            vals.extend(s.reads.iter().map(|&v| val(v, c, r)));
            let v = match &last.1 {
                Some(v) if last.0 == vals => *v,
                _ => {
                    let v = s.value(&vals, &mut buf);
                    last.0.clone_from(&vals);
                    last.1 = Some(v);
                    v
                }
            };
            match (v, s.into) {
                (Some(v), FuncInto::Bind(to)) => c.cols[to][r] = v,
                (Some(v), FuncInto::Eq(to)) if c.cols[to][r] == v => {}
                (Some(_), FuncInto::Keep) => {}
                _ => c.live[r / 64] &= !(1 << (r % 64)),
            }
        }
        next(c);
    }
}
