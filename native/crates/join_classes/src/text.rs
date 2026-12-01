//! The text parts: a text a row makes, read where its atom's bytes lie, and the tests of it.

use crate::chunk::Chunk;
use crate::parts::{Step, Val};
use crate::site::{ProgramSite, Site};
use core::marker::PhantomData;

/// The texts a class's text parts read and make, as its site holds them (`Site::Texts`, the "Drop-in Join Classes"
/// design): a symbol's bytes, a text a part made, a node's text, and the value a made text takes. The program's
/// (`ProgramTexts`): the atoms' directory, its run's book, its node view. Setfix's: the walk's interner.
pub trait TextSite {
    /// `f` of symbol `v`'s bytes: none where no run of the site's holds it (its stratum then the host's: `unheld`).
    fn sym<R>(&self, v: i64, f: impl FnOnce(Option<&[u8]>) -> R) -> R;
    /// Symbol `v`'s bytes where they lie, staying there while the class runs (`SubText`'s, by address): none where
    /// the site holds none so (they are then read again by `sym`).
    fn sym_lying(&self, v: i64) -> Option<(*const u8, usize)>;
    /// `f` of made text `v`'s bytes (a text part's value, `make`'s).
    fn made<R>(&self, v: i64, f: impl FnOnce(Option<&[u8]>) -> R) -> R;
    /// `f` of node `n`'s text: none where it has none.
    fn node<R>(&self, n: i64, f: impl FnOnce(Option<&[u8]>) -> R) -> R;
    /// The value text `b`, made into slot `to`, takes: none where the site's kernel keeps no row of it.
    fn make(&self, to: usize, b: &[u8]) -> Option<i64>;
    /// The value node `n`'s text, into slot `to`, takes: none where it has none.
    fn node_value(&self, to: usize, n: i64) -> Option<i64>;
    /// The text of the site's function `f` (`Make::Func`) of texts `texts` and numbers `nums`, after `out`: whether
    /// it has one (a function's none: no row).
    fn apply(&self, f: u16, texts: &[&[u8]], nums: &[i64], out: &mut Vec<u8>) -> bool;
}

/// A text test as its site makes it (`Site::Test`): the program's automaton (`TextTest`), the walk's matcher.
pub trait TextTester {
    /// Whether text `x` passes.
    fn accepts(&self, x: &[u8]) -> bool;
    /// Symbol `sym`'s verdict where the site keeps one (the walk's rolling cache of verdicts), else none.
    #[inline(always)]
    fn kept(&self, _sym: i64) -> Option<bool> {
        None
    }
    /// Keeps symbol `sym`'s verdict where the site keeps them.
    #[inline(always)]
    fn keep(&self, _sym: i64, _passes: bool) {}
}

impl TextTester for rerail_ukl_rust::join_program::TextTest {
    #[inline(always)]
    fn accepts(&self, x: &[u8]) -> bool {
        rerail_ukl_rust::join_program::TextTest::accepts(self, x)
    }
}

/// Atom `v`'s bytes in the atoms' directory `atoms`: none for a value no run of them holds.
#[inline(always)]
fn atom<'a>(atoms: *const u8, v: i64) -> Option<&'a [u8]> {
    if !(0..=u32::MAX as i64).contains(&v) {
        return None;
    }
    // SAFETY: the launch's atoms' directory, its blocks mapped while the class runs (its setup's maker's).
    unsafe { rerail_blocks::atoms::str_in(atoms, v as u32) }
}

/// The program's texts (`ProgramSite`'s): its symbols in the atoms' directory, its made texts in its run's book (one
/// value a content, or the batch's arena: `Book`), its nodes' texts through a stage's node view.
#[derive(Clone)]
pub struct ProgramTexts {
    pub atoms: *const u8,
    pub book: Texts,
    /// The stage whose node view its nodes' texts are read through (live while the class runs): null where none is.
    pub nodes: *const rerail_ukl_rust::join_program::Stage,
}

impl TextSite for ProgramTexts {
    #[inline(always)]
    fn sym<R>(&self, v: i64, f: impl FnOnce(Option<&[u8]>) -> R) -> R {
        f(atom(self.atoms, v))
    }

    #[inline(always)]
    fn sym_lying(&self, v: i64) -> Option<(*const u8, usize)> {
        atom(self.atoms, v).map(|t| (t.as_ptr(), t.len()))
    }

    #[inline(always)]
    fn made<R>(&self, v: i64, f: impl FnOnce(Option<&[u8]>) -> R) -> R {
        // SAFETY: the book's texts are live while its run is (`Book::get`'s).
        f(unsafe { self.book.borrow().get(v) })
    }

    #[inline(always)]
    fn node<R>(&self, n: i64, f: impl FnOnce(Option<&[u8]>) -> R) -> R {
        if self.nodes.is_null() {
            return f(None);
        }
        // SAFETY: the stage's node view is live while its run is (`ProgramTexts::nodes`).
        f(unsafe { rerail_ukl_rust::join_program::node_text(&*self.nodes, n) })
    }

    #[inline(always)]
    fn make(&self, _to: usize, b: &[u8]) -> Option<i64> {
        Some(self.book.borrow_mut().made(b))
    }

    fn node_value(&self, _to: usize, n: i64) -> Option<i64> {
        if self.nodes.is_null() {
            return None;
        }
        // SAFETY: the stage's node view is live while its run is, and the book is read no longer.
        unsafe {
            let b = rerail_ukl_rust::join_program::node_text(&*self.nodes, n)?;
            Some(self.book.borrow_mut().lying(b))
        }
    }

    fn apply(&self, _f: u16, _texts: &[&[u8]], _nums: &[i64], _out: &mut Vec<u8>) -> bool {
        unreachable!("the program's made texts are its own (`Make`'s), never a site's function")
    }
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

/// The bytes `[a, b)` of `x`'s substring `f` of bounds `n0`, `n1` (`substr_range`'s). A start and a length both past
/// their least (`substr_range`'s 3 from 0, 7 from 1): no count of the whole text's characters, only of those the
/// range reaches.
#[inline(always)]
fn sub_span(f: u32, x: &[u8], n0: i64, n1: i64) -> (usize, usize) {
    match f {
        3 if n0 >= 0 && n1 >= 0 => char_span(x, n0, n0.saturating_add(n1)),
        7 if n0 >= 1 && n1 >= 0 => char_span(x, n0 - 1, (n0 - 1).saturating_add(n1)),
        _ => {
            let ascii = x.is_ascii();
            let nc = if ascii { x.len() } else { x.iter().filter(|&&b| b & 0xc0 != 0x80).count() } as i64;
            let (a, b) = substr_range(f, n0, n1, nc);
            if ascii { (a as usize, b as usize) } else { (char_byte(x, a), char_byte(x, b)) }
        }
    }
}

/// Slot `to` of each live row: the substring of the atom in slot `from` (`substr_range`'s `f`, its bounds `n0` and
/// `n1`), as its bytes where the atom lies (`packed`): never written out. A row whose atom no run holds is no longer
/// live, and `unheld` counts it (the program's stage runs such a stratum on the host).
pub struct SubText<D = ProgramSite>(PhantomData<D>);
pub struct SubTextSetup<'a, D: Site = ProgramSite> {
    pub texts: D::Texts<'a>,
    pub f: u32,
    pub from: usize,
    pub n0: Val,
    pub n1: Val,
    pub to: usize,
    pub unheld: core::cell::Cell<u64>,
}

impl<const S: usize, D: Site> Step<S> for SubText<D> {
    type Setup<'a> = SubTextSetup<'a, D>;
    type Room = ();
    #[inline(always)]
    fn room() {}
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &SubTextSetup<'_, D>, _: &mut Self::Room, c: &mut Chunk<S>, next: &mut N) {
        let at = c.live();
        let n = at.len();
        for &r in &at[..n] {
            let r = r as usize;
            let (n0, n1) = (val(s.n0, c, r), val(s.n1, c, r));
            let sym = c.cols[s.from][r];
            // SAFETY: a symbol's bytes where the site keeps them while the class runs (`TextSite::sym_lying`).
            let lying = s.texts.sym_lying(sym).map(|(p, l)| unsafe { core::slice::from_raw_parts(p, l) });
            // A site that keeps no symbol where it lies (the walk's): the range by its offsets, `TextIs` reading the
            // symbol again.
            let m = match lying {
                Some(x) => {
                    let (a, b) = sub_span(s.f, x, n0, n1);
                    Some(packed(x, a, b))
                }
                None => s.texts.sym(sym, |x| x.map(|x| {
                    let (a, b) = sub_span(s.f, x, n0, n1);
                    assert!(a < 1 << 31 && b - a < 1 << 31, "a text of 2^31 bytes");
                    i64::MIN | ((a as i64) << 31) | (b - a) as i64
                })),
            };
            let Some(m) = m else {
                c.live[r / 64] &= !(1 << (r % 64));
                s.unheld.set(s.unheld.get() + 1);
                continue;
            };
            c.cols[s.to][r] = m;
        }
        next(c);
    }
}

/// A test of a made text (`SubText`'s, in slot `range`, of the atom in slot `src`) against the text of atom `y`, the
/// program's `textop` (mode 7): `op` 0 the two equal, 1 the made text `y`'s prefix, 2 its suffix; rows whose verdict
/// is not `keep` are no longer live. A row whose `y` no run holds is no longer live (`unheld`). A constant `y` is
/// read once (`new`).
pub struct TextIs<D = ProgramSite>(PhantomData<D>);
pub struct TextIsSetup<'a, D: Site = ProgramSite> {
    pub texts: D::Texts<'a>,
    pub src: usize,
    pub range: usize,
    pub y: Val,
    pub op: u32,
    pub keep: bool,
    pub unheld: core::cell::Cell<u64>,
    /// Whether `range` holds a `MadeText`'s value (`TextSite::made`'s; else `SubText`'s packed bytes).
    pub made: bool,
    /// A constant `y`'s bytes where they lie (its address and length; `None` where the site holds none so), read
    /// once.
    y_text: Option<Option<(*const u8, usize)>>,
}

impl<'a, D: Site> TextIsSetup<'a, D> {
    pub fn new(texts: D::Texts<'a>, src: usize, range: usize, y: Val, op: u32, keep: bool) -> Self {
        use TextSite as _;
        let y_text = match y {
            Val::Const(v) => Some(texts.sym_lying(v)),
            Val::Slot(_) => None,
        };
        TextIsSetup { texts, src, range, y, op, keep, unheld: Default::default(), made: false, y_text }
    }

    /// Its made text a `MadeText`'s value.
    pub fn of_made(mut self) -> Self {
        self.made = true;
        self
    }

    /// `f` of row `r`'s `y`.
    #[inline(always)]
    fn y<const S: usize, R>(&self, c: &Chunk<S>, r: usize, f: impl FnOnce(Option<&[u8]>) -> R) -> R {
        match self.y_text {
            // SAFETY: a constant's bytes where the site keeps them while the class runs (`sym_lying`).
            Some(Some((p, l))) => f(Some(unsafe { core::slice::from_raw_parts(p, l) })),
            _ => self.texts.sym(val(self.y, c, r), f),
        }
    }
}

impl<const S: usize, D: Site> Step<S> for TextIs<D> {
    type Setup<'a> = TextIsSetup<'a, D>;
    type Room = ();
    #[inline(always)]
    fn room() {}
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &TextIsSetup<'_, D>, _: &mut Self::Room, c: &mut Chunk<S>, next: &mut N) {
        let at = c.live();
        let n = at.len();
        let test = |x: Option<&[u8]>, y: Option<&[u8]>| {
            let (Some(x), Some(y)) = (x, y) else { return None };
            Some(match s.op {
                0 => x == y,
                1 => y.starts_with(x),
                _ => y.ends_with(x),
            })
        };
        for &r in &at[..n] {
            let r = r as usize;
            let m = c.cols[s.range][r];
            let is = if s.made {
                s.texts.made(m, |x| s.y(c, r, |y| test(Some(x.unwrap_or(&[])), y)))
            } else if m >= 0 {
                // SAFETY: `SubText`'s bytes of a symbol, where the site keeps them while the class runs.
                let x = unsafe { core::slice::from_raw_parts((m >> 16) as usize as *const u8, (m & SHORT as i64) as usize) };
                s.y(c, r, |y| test(Some(x), y))
            } else {
                let (a, len) = (((m >> 31) & ((1 << 31) - 1)) as usize, (m & ((1 << 31) - 1)) as usize);
                s.texts.sym(c.cols[s.src][r], |t| s.y(c, r, |y| test(t.map(|t| &t[a..a + len]), y)))
            };
            let Some(is) = is else {
                c.live[r / 64] &= !(1 << (r % 64));
                s.unheld.set(s.unheld.get() + 1);
                continue;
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
        // By address where it fits 47 bits (a Linux arm64 heap's large allocations lie above): else by offset.
        if (x[3..].as_ptr() as u64) >> 47 == 0 {
            assert!(m >= 0 && (m & SHORT as i64) == 7);
        } else {
            assert!(m < 0 && ((m >> 31) & ((1 << 31) - 1)) == 3 && (m & ((1 << 31) - 1)) == 7);
        }
        let m = packed(&x, 3, 69_000);
        assert!(m < 0 && ((m >> 31) & ((1 << 31) - 1)) == 3 && (m & ((1 << 31) - 1)) == 68_997);
    }
}

/// A class run's made texts. In a class job's scatter or grow (`in_arena`), the batch's text arena's, made there as
/// its stages' `row_text` makes them (`TextArena::put`: a text's value its arena value, its canonical one where the
/// arena keeps them so). Else, a count's or a run at the walk's site, its own, one value a content (as the program's
/// canonical arena keeps them, decision 0659): a text's value is its place here; its bytes where its source lies (a
/// node's text, `lying`) or held here (`made`).
#[derive(Default)]
pub struct Book {
    texts: Vec<(*const u8, usize)>,
    /// Its made texts' bytes, in pages that never move (`HELD_PAGE` each, or one text's): a page a page's worth of
    /// texts, not a heap block a text.
    held: Vec<Vec<u8>>,
    by_text: std::collections::HashMap<&'static [u8], i64>,
    arena: Option<rerail_ukl_rust::join_program::TextArena>,
}

/// A book's page of made texts' bytes (`Book::held`).
const HELD_PAGE: usize = 64 << 10;

/// The book a class's text parts share (`class::parts` makes one a run).
pub type Texts = std::rc::Rc<core::cell::RefCell<Book>>;

impl Book {
    /// A book whose texts are made into the batch's arena `x` (`TextArena::holds`), else one of its own.
    pub fn in_arena(x: Option<rerail_ukl_rust::join_program::TextArena>) -> Texts {
        std::rc::Rc::new(core::cell::RefCell::new(Book { arena: x.filter(|x| x.holds()), ..Default::default() }))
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
            // Copied into the arena, as the stage's `row_text` copies a node's text there.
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
        if let Some(x) = &self.arena {
            // SAFETY: a book in an arena is a class job's, its arena live while its program runs (`in_arena`).
            return unsafe { x.put(b) };
        }
        if let Some(&v) = self.by_text.get(b) {
            return v;
        }
        if self.held.last().is_none_or(|p| p.capacity() - p.len() < b.len()) {
            self.held.push(Vec::with_capacity(HELD_PAGE.max(b.len())));
        }
        let page = self.held.last_mut().expect("a page");
        let at = page.len();
        page.extend_from_slice(b);
        // SAFETY: a page is never grown past its room: its bytes stay where they are while the book holds them.
        let s: &'static [u8] = unsafe { core::slice::from_raw_parts(page.as_ptr().add(at), b.len()) };
        self.put(s)
    }

    /// The bytes of text `v`: none for a value it holds no text of.
    ///
    /// # Safety
    ///
    /// The sources its texts lie in are live (`lying`'s).
    pub unsafe fn get<'a>(&self, v: i64) -> Option<&'a [u8]> {
        if let Some(x) = &self.arena {
            // SAFETY: as `made`'s.
            return Some(unsafe { x.get(v) });
        }
        let &(p, n) = self.texts.get(usize::try_from(v).ok()?)?;
        // SAFETY: as this function's; a held text's are the book's own.
        Some(if n == 0 { &[] } else { unsafe { core::slice::from_raw_parts(p, n) } })
    }
}

/// A text part's room (`Step::Room`, on its run's stack): its operands' bytes as a row's are made, kept from row to
/// row and chunk to chunk, so a run's buffers grow once.
#[derive(Default)]
pub struct TextRoom {
    x: Vec<u8>,
    y: Vec<u8>,
    /// A site's function's text (`Make::Func`).
    z: Vec<u8>,
}

/// A made text's operand (`txt_of`'s kinds): a symbol (0), a cat of two, dotted (1) or not (2), a made text (3), or a
/// node's text (4), read through its site's node reads (`TextSite::node`).
#[derive(Clone, Copy, Debug)]
pub enum Opnd {
    Sym(Val),
    Cat(Val, Val, bool),
    Made(Val),
    Node(Val),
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
    /// The site's function `f` (`TextSite::apply`): of its texts X then `texts[..nt]`, and its numbers `nums[..nn]`.
    Func { f: u16, texts: [Opnd; 2], nt: u8, nums: [Val; 2], nn: u8 },
}

/// Slot `to` of each live row: the text made of its X (`make`), its value in the run's book (`Texts`), one a content,
/// as the program's `row_text` makes it into its canonical arena. A symbol no run holds makes its text of none and is
/// counted `unheld` (the program's flag: its stratum is then the host's).
pub struct MadeText<D = ProgramSite>(PhantomData<D>);
pub struct MadeTextSetup<'a, D: Site = ProgramSite> {
    pub texts: D::Texts<'a>,
    pub x: Opnd,
    pub make: Make,
    pub to: usize,
    /// Kept in the store's rolling cache (`ROW_KEPT`): the cache, its functions' id and the source symbol (key 7).
    pub kept: Option<(*const u8, u32, Val)>,
    pub unheld: core::cell::Cell<u64>,
}

impl<'a, D: Site> MadeTextSetup<'a, D> {
    pub fn new(texts: D::Texts<'a>, x: Opnd, make: Make, to: usize) -> Self {
        MadeTextSetup { texts, x, make, to, kept: None, unheld: Default::default() }
    }

    /// Its texts kept as `kept` says (`MadeTextSetup::kept`'s).
    pub fn kept(mut self, kept: Option<(*const u8, u32, Val)>) -> Self {
        self.kept = kept;
        self
    }

    fn put<const S: usize>(&self, o: Opnd, c: &Chunk<S>, r: usize, out: &mut Vec<u8>) -> bool {
        opnd_bytes(&self.texts, o, c, r, out)
    }
}

/// Operand `o` of row `r`, its bytes put after `out`'s, read through the site's texts `t`; whether every symbol it
/// reads is held (one that is not reads as none, as the program's `sym_text`).
fn opnd_bytes<const S: usize, T: TextSite>(t: &T, o: Opnd, c: &Chunk<S>, r: usize, out: &mut Vec<u8>) -> bool {
    let put = |b: Option<&[u8]>, out: &mut Vec<u8>| match b {
        Some(b) => {
            out.extend_from_slice(b);
            true
        }
        None => false,
    };
    match o {
        Opnd::Sym(a) => t.sym(val(a, c, r), |b| put(b, out)),
        Opnd::Cat(a, b, dot) => {
            let at = out.len();
            let ok = t.sym(val(a, c, r), |x| put(x, out));
            if dot && out.len() > at {
                out.push(b'.');
            }
            t.sym(val(b, c, r), |y| put(y, out)) && ok
        }
        Opnd::Made(v) => t.made(val(v, c, r), |b| {
            put(b, out);
            true
        }),
        Opnd::Node(v) => t.node(val(v, c, r), |b| put(b, out)),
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

impl<const S: usize, D: Site> Step<S> for MadeText<D> {
    type Setup<'a> = MadeTextSetup<'a, D>;
    type Room = TextRoom;
    #[inline(always)]
    fn room() -> TextRoom {
        TextRoom::default()
    }
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &MadeTextSetup<'_, D>, room: &mut TextRoom, c: &mut Chunk<S>, next: &mut N) {
        let at = c.live();
        let n = at.len();
        let TextRoom { x: buf, y: yz, z: made } = room;
        for &r in &at[..n] {
            let r = r as usize;
            // A text kept by (functions, symbol): copied, not made (`row_text`'s `text_find`).
            let ksym = s.kept.map(|(vc, fns, k)| (vc, fns, val(k, c, r))).filter(|k| (0..=u32::MAX as i64).contains(&k.2));
            // SAFETY: the store's rolling cache, live while the class runs; the bytes copied before it is written.
            if let Some(b) = ksym.and_then(|(vc, fns, sym)| unsafe { rerail_ukl_rust::join_program::kept_text(vc, fns, sym as u32) }) {
                match s.texts.make(s.to, b) {
                    Some(v) => c.cols[s.to][r] = v,
                    None => c.live[r / 64] &= !(1 << (r % 64)),
                }
                continue;
            }
            buf.clear();
            let held_x = s.put(s.x, c, r, buf);
            let mut held = held_x;
            match s.make {
                Make::Copy => {}
                Make::Cat { dot, y } => {
                    if dot && !buf.is_empty() {
                        buf.push(b'.');
                    }
                    held &= s.put(y, c, r, buf);
                }
                Make::Digits { n, width } => {
                    buf.clear();
                    digits(val(n, c, r), width.map(|w| val(w, c, r)), buf);
                }
                Make::Replace { g, y } => {
                    yz.clear();
                    held &= s.put(y, c, r, yz);
                    // SAFETY: the stage's replacer is live while its run is (`Desc::auto`).
                    let made = unsafe { rerail_ukl_rust::join_program::rx_replace(g, buf, yz) };
                    buf.clear();
                    buf.extend_from_slice(&made);
                }
                Make::LitReplace { y, z } => {
                    yz.clear();
                    held &= s.put(y, c, r, yz);
                    let ly = yz.len();
                    held &= s.put(z, c, r, yz);
                    let made = rerail_ukl_rust::join_program::lit_replace(buf, &yz[..ly], &yz[ly..]);
                    buf.clear();
                    buf.extend_from_slice(&made);
                }
                Make::Between { y, z } => {
                    yz.clear();
                    held &= s.put(y, c, r, yz);
                    let ly = yz.len();
                    held &= s.put(z, c, r, yz);
                    let (py, pz) = yz.split_at(ly);
                    // No row: an unheld Y or Z is then not flagged (the program's), an unheld X is (below).
                    if held_x && (buf.len() < py.len() + pz.len() || !buf.starts_with(py) || !buf.ends_with(pz)) {
                        c.live[r / 64] &= !(1 << (r % 64));
                        continue;
                    }
                    let keep = buf.len() - pz.len();
                    buf.truncate(keep);
                    buf.drain(..py.len());
                }
                Make::Func { f, texts, nt, nums, nn } => {
                    // Its texts X (in `buf`) then the others (in `yz`, their ends in `ends`), its numbers: the site's
                    // function of them, its none no row.
                    yz.clear();
                    let mut ends = [0usize; 2];
                    for (k, &o) in texts[..nt as usize].iter().enumerate() {
                        held &= s.put(o, c, r, yz);
                        ends[k] = yz.len();
                    }
                    let mut args: [&[u8]; 3] = [&[]; 3];
                    args[0] = &buf[..];
                    let mut from = 0;
                    for k in 0..nt as usize {
                        args[1 + k] = &yz[from..ends[k]];
                        from = ends[k];
                    }
                    let nums = [val(nums[0], c, r), val(nums[1], c, r)];
                    made.clear();
                    if !s.texts.apply(f, &args[..1 + nt as usize], &nums[..nn as usize], made) {
                        c.live[r / 64] &= !(1 << (r % 64));
                        continue;
                    }
                    core::mem::swap(buf, made);
                }
            }
            if !held {
                s.unheld.set(s.unheld.get() + 1);
            } else if let Some((vc, fns, sym)) = ksym {
                // Made: kept for the next reader (`row_text`'s `text_open`), at most 4096 bytes.
                // SAFETY: as the read's.
                unsafe { rerail_ukl_rust::join_program::keep_text(vc, fns, sym as u32, buf) };
            }
            match s.texts.make(s.to, buf) {
                Some(v) => c.cols[s.to][r] = v,
                None => c.live[r / 64] &= !(1 << (r % 64)),
            }
        }
        next(c);
    }
}

/// Slot `to` of each live row: `str_cmp` of X and Y (`f` 0: -1, 0 or 1, by their bytes, then their lengths) or `instr`
/// (`f` 2: where Y first is in X, in characters from 1; 0 where it is not), as the program's `strcmp_value`. A symbol
/// no run holds reads as none and is counted `unheld` (the program's flag: its stratum is then the host's).
pub struct TextCmp<D = ProgramSite>(PhantomData<D>);
pub struct TextCmpSetup<'a, D: Site = ProgramSite> {
    pub texts: D::Texts<'a>,
    pub f: u32,
    pub x: Opnd,
    pub y: Opnd,
    pub to: usize,
    pub unheld: core::cell::Cell<u64>,
}

impl<const S: usize, D: Site> Step<S> for TextCmp<D> {
    type Setup<'a> = TextCmpSetup<'a, D>;
    type Room = TextRoom;
    #[inline(always)]
    fn room() -> TextRoom {
        TextRoom::default()
    }
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &TextCmpSetup<'_, D>, room: &mut TextRoom, c: &mut Chunk<S>, next: &mut N) {
        let at = c.live();
        let n = at.len();
        let TextRoom { x, y, .. } = room;
        for &r in &at[..n] {
            let r = r as usize;
            x.clear();
            y.clear();
            let held = opnd_bytes(&s.texts, s.x, c, r, x) & opnd_bytes(&s.texts, s.y, c, r, y);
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
pub struct TextTest<D = ProgramSite>(PhantomData<D>);
pub struct TextTestSetup<'a, D: Site = ProgramSite> {
    pub texts: D::Texts<'a>,
    pub test: D::Test<'a>,
    pub x: Opnd,
    pub want: bool,
    pub verdict: bool,
    /// A verdict's rolling cache and its test's id there (decision 0478 R3): its verdicts read there first and kept
    /// there once made, as the program's.
    pub kept: Option<(*const u8, u32)>,
    pub unheld: core::cell::Cell<u64>,
}

impl<const S: usize, D: Site> Step<S> for TextTest<D> {
    type Setup<'a> = TextTestSetup<'a, D>;
    type Room = TextRoom;
    #[inline(always)]
    fn room() -> TextRoom {
        TextRoom::default()
    }
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &TextTestSetup<'_, D>, room: &mut TextRoom, c: &mut Chunk<S>, next: &mut N) {
        let at = c.live();
        let n = at.len();
        let x = &mut room.x;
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
                        0 if !opnd_bytes(&s.texts, s.x, c, r, x) => {
                            s.unheld.set(s.unheld.get() + 1);
                            Some(false)
                        }
                        0 => {
                            let passes = s.test.accepts(x);
                            // SAFETY: as the read's.
                            unsafe { rerail_ukl_rust::join_program::keep_verdict(vc, test, id, if passes { 2 } else { 1 }) };
                            Some(passes)
                        }
                        got => Some(got == 2),
                    }
                }
                // A verdict the site keeps (the walk's rolling cache): read, else made and kept.
                Opnd::Sym(v) if s.verdict && let Some(kept) = s.test.kept(val(v, c, r)) => Some(kept),
                o if !opnd_bytes(&s.texts, o, c, r, x) => {
                    s.unheld.set(s.unheld.get() + 1);
                    s.verdict.then_some(false)
                }
                Opnd::Sym(v) if s.verdict => {
                    let passes = s.test.accepts(x);
                    s.test.keep(val(v, c, r), passes);
                    Some(passes)
                }
                _ => Some(s.test.accepts(x)),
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
pub struct TextOp<D = ProgramSite>(PhantomData<D>);
pub struct TextOpSetup<'a, D: Site = ProgramSite> {
    pub texts: D::Texts<'a>,
    pub x: Opnd,
    pub y: Opnd,
    pub op: u32,
    pub keep: bool,
    pub split: bool,
    pub host: bool,
    pub unheld: core::cell::Cell<u64>,
}

impl<const S: usize, D: Site> Step<S> for TextOp<D> {
    type Setup<'a> = TextOpSetup<'a, D>;
    type Room = TextRoom;
    #[inline(always)]
    fn room() -> TextRoom {
        TextRoom::default()
    }
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &TextOpSetup<'_, D>, room: &mut TextRoom, c: &mut Chunk<S>, next: &mut N) {
        let at = c.live();
        let n = at.len();
        let TextRoom { x, y, .. } = room;
        for &r in &at[..n] {
            let r = r as usize;
            x.clear();
            y.clear();
            let mut flagged = !(opnd_bytes(&s.texts, s.x, c, r, x) & opnd_bytes(&s.texts, s.y, c, r, y));
            let one = |p: &[u8]| match s.op {
                0 => p == &y[..],
                1 => y.starts_with(p),
                _ => y.ends_with(p),
            };
            let is = if s.split {
                flagged |= s.host && x.contains(&0x1f);
                x.split(|&b| b == 0x1f).any(one)
            } else {
                one(x)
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
