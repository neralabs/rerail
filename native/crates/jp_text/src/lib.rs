//! The text parts: a text a row makes, read where its atom's bytes lie, and the tests of it.

use rerail_join_chunk::{CHUNK, Chunk};
use rerail_join_site::Val;
use rerail_jp_chain::{Rest, Step};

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
    packed_at(x[a..].as_ptr() as u64, a, b - a)
}

/// `packed` of the `len` bytes at address `p`, offset `a` in their atom.
#[inline(always)]
fn packed_at(p: u64, a: usize, len: usize) -> i64 {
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
    fn run<N: Rest<S>>(s: &SubTextSetup, c: &mut Chunk<S>, next: &mut N) {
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
        next.take(c);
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
    fn run<N: Rest<S>>(s: &TextIsSetup, c: &mut Chunk<S>, next: &mut N) {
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
        next.take(c);
    }
}




/// Slot `to` of each live row: the characters of the atom slot `from` names (`strlen` of a symbol, the program's
/// `names` stage). An id no run of the atoms holds has none: its row's value is 0 and the setup's `unheld` counts it
/// (the program's stage then runs on the host).
pub struct TextLen;
pub struct TextLenSetup {
    /// The atoms' directory (`rerail_blocks::atoms::str_in`'s), as the launch holds it.
    pub atoms: *const u8,
    pub from: usize,
    pub to: usize,
    pub unheld: core::cell::Cell<u64>,
}

impl<const S: usize> Step<S> for TextLen {
    type Setup<'a> = TextLenSetup;
    fn run<N: Rest<S>>(s: &TextLenSetup, c: &mut Chunk<S>, next: &mut N) {
        let mut unheld = 0;
        for r in 0..c.n {
            let v = c.cols[s.from][r];
            let t = if (0..=u32::MAX as i64).contains(&v) {
                // SAFETY: the launch's atoms directory, its blocks mapped while the class runs (its setup's maker's).
                unsafe { rerail_blocks::atoms::str_in(s.atoms, v as u32) }
            } else {
                None
            };
            c.cols[s.to][r] = match t {
                Some(t) => t.iter().filter(|&&b| b & 0xc0 != 0x80).count() as i64,
                None => {
                    unheld += c.is_live(r) as u64;
                    0
                }
            };
        }
        s.unheld.set(s.unheld.get() + unheld);
        next.take(c);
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
        let long = |m: i64, a: i64, len: i64| m < 0 && ((m >> 31) & ((1 << 31) - 1)) == a && (m & ((1 << 31) - 1)) == len;
        // Short: an address under 2^47 and a length under `SHORT`, the address above the length.
        let m = packed_at(0x7fff_0000_1234, 3, 7);
        assert!(m >= 0 && (m & SHORT as i64) == 7 && m >> 16 == 0x7fff_0000_1234);
        // Long, by its length, or by its address (a mapping past 2^47, as an arm64 Linux allocator may give).
        assert!(long(packed_at(0x1000, 3, 68_997), 3, 68_997));
        assert!(long(packed_at(1 << 47, 3, 7), 3, 7));
        // Of a text's bytes, as made: whichever form its address takes, its length is read back.
        let x = vec![b'a'; 70_000];
        let m = packed(&x, 3, 10);
        assert!(if m >= 0 { m & SHORT as i64 == 7 } else { long(m, 3, 7) });
        assert!(long(packed(&x, 3, 69_000), 3, 68_997));
    }
}

/// A class run's made texts, one value a content (as the program's canonical arena keeps them, decision 0659): a
/// text's value is its place here; its bytes where its source lies (a node's text, `lying`) or held here (`made`).
#[derive(Default)]
pub struct Book {
    texts: Vec<(*const u8, usize)>,
    held: Vec<Box<[u8]>>,
    by_text: std::collections::HashMap<&'static [u8], i64, foldhash::fast::FixedState>,
    /// A site whose symbols are ids of its atoms, read as its walk reads them (`of_ids`).
    pub ids: bool,
}

/// The book a class's text parts share (its site makes one a run).
pub type Texts = std::rc::Rc<core::cell::RefCell<Book>>;

impl Book {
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
        // SAFETY: as this function's.
        let b: &'static [u8] = unsafe { core::slice::from_raw_parts(b.as_ptr(), b.len()) };
        match self.by_text.get(b) {
            Some(&v) => v,
            None => self.put(b),
        }
    }

    /// The value of text `b`, its bytes held here where no text of them is yet.
    pub fn made(&mut self, b: &[u8]) -> i64 {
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
        let &(p, n) = self.texts.get(usize::try_from(v).ok()?)?;
        // SAFETY: as this function's; a held text's are the book's own.
        Some(if n == 0 { &[] } else { unsafe { core::slice::from_raw_parts(p, n) } })
    }
}

/// A made text's operand (`txt_of`'s kinds): a symbol (0), a cat of two, dotted (1) or not (2), or a made text (3).
#[derive(Clone, Copy, Debug)]
pub enum Opnd {
    Sym(Val),
    Cat(Val, Val, bool),
    Made(Val),
    /// A node's text whole (`rr_node_text_any`), read through its part's node view (`ClassPart::node_view`).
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
    /// `sql_replace`: Y's every place in X (left to right, none overlapping) by Z.
    LitReplace { y: Opnd, z: Opnd },
    Digits { n: Val, width: Option<Val> },
    /// A part of X split at its last "." (`split_dot`'s, the walk's `last_split`): before it (`after` false; "" where X
    /// has none) or after it (X whole where it has none); no row where X's first byte is its last ".".
    LastDot { after: bool },
}

/// A made text's value where it is no atom (`MadeTextSetup::or_none`, `NodeTextSetup::or_none`, the device's
/// `CPT_FOUND_OR_NONE`): no relation holds it (an atom is 32 bits), so a negated atom keyed by it passes.
pub const NO_ATOM: i64 = i64::MIN;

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
    /// Found among the atoms (decision 0666, the program's `ROW_FIND`): its value the atom the text is, found in the
    /// atoms' directory by the store's hash of it (this function), and no row where no atom is.
    pub found: bool,
    /// Found, `NO_ATOM` where no atom is, not no row (a negated atom's key, which no relation holds).
    pub or_none: bool,
    pub unheld: core::cell::Cell<u64>,
    buf: core::cell::RefCell<Vec<u8>>,
}

impl MadeTextSetup {
    pub fn new(atoms: *const u8, book: Texts, x: Opnd, make: Make, to: usize) -> Self {
        MadeTextSetup { atoms, book, x, make, to, found: false, or_none: false, unheld: Default::default(), buf: Default::default() }
    }

    /// Found (`found`), `NO_ATOM` where no atom is.
    pub fn or_none(mut self) -> Self {
        self.or_none = true;
        self
    }

    /// Its value the atom its text is, found by the atoms' hash (`atoms::text_hash`), no row where none is.
    pub fn found(mut self) -> Self {
        self.found = true;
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
            // The device's alone (`CPO_NODE`): the CPU's classes read a node's text through their walk's source
            // (setfix's `NodeText` part), never as an operand. None held.
            Opnd::Node(_) => false,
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

/// `sql_replace`'s literal replacement: each place of `y` in `x`, left to right and none overlapping, by `z`; an
/// empty `y` replaces nothing.
pub fn lit_replace(x: &[u8], y: &[u8], z: &[u8]) -> Vec<u8> {
    if y.is_empty() {
        return x.to_vec();
    }
    let mut out = Vec::with_capacity(x.len());
    let mut pos = 0;
    while let Some(m) = x[pos..].windows(y.len()).position(|w| w == y) {
        out.extend_from_slice(&x[pos..pos + m]);
        out.extend_from_slice(z);
        pos += m + y.len();
    }
    out.extend_from_slice(&x[pos..]);
    out
}

impl<const S: usize> Step<S> for MadeText {
    type Setup<'a> = MadeTextSetup;
    fn run<N: Rest<S>>(s: &MadeTextSetup, c: &mut Chunk<S>, next: &mut N) {
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        let mut buf = s.buf.borrow_mut();
        let mut yz = Vec::new();
        // A site of atoms' ids: an unheld symbol read as no text (the walk's), nothing flagged.
        let ids = s.book.borrow().ids;
        for &r in &at[..n] {
            let r = r as usize;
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
                Make::LitReplace { y, z } => {
                    yz.clear();
                    held &= s.put(y, c, r, &mut yz);
                    let ly = yz.len();
                    held &= s.put(z, c, r, &mut yz);
                    let made = lit_replace(&buf, &yz[..ly], &yz[ly..]);
                    buf.clear();
                    buf.extend_from_slice(&made);
                }
                Make::LastDot { after } => match buf.iter().rposition(|&b| b == b'.') {
                    // An unheld X is no text here: it has no "." (below, flagged).
                    Some(0) => {
                        c.live[r / 64] &= !(1 << (r % 64));
                        continue;
                    }
                    Some(p) if after => drop(buf.drain(..=p)),
                    Some(p) => buf.truncate(p),
                    None if after => {}
                    None => buf.clear(),
                },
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
            }
            if s.found {
                // SAFETY: the run's atoms' directory, its blocks mapped while the class runs.
                match unsafe { rerail_blocks::atoms::find_through(s.atoms, &buf, rerail_blocks::atoms::text_hash(&buf)) } {
                    Some(a) => c.cols[s.to][r] = i64::from(a),
                    None if s.or_none => c.cols[s.to][r] = NO_ATOM,
                    None => c.live[r / 64] &= !(1 << (r % 64)),
                }
                continue;
            }
            c.cols[s.to][r] = s.book.borrow_mut().made(&buf);
        }
        next.take(c);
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
    fn run<N: Rest<S>>(s: &TextCmpSetup, c: &mut Chunk<S>, next: &mut N) {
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
        next.take(c);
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
    fn run<N: Rest<S>>(s: &TextOpSetup, c: &mut Chunk<S>, next: &mut N) {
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
        next.take(c);
    }
}

/// Numeric text functions executed by `Func` (`caps::Names`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumOp {
    Cmp,
    Len,
    Instr,
}

/// Text-producing functions executed by `Func` (`caps::DeviceFn::Text` / `RegexReplace`).
#[derive(Clone, Copy, Debug)]
pub enum TextFnOp {
    Lower,
    Head,
    Dir,
    Substr,
    Slice,
    SqlSubstr,
    AsciiLower,
    AsciiUpper,
    PkgUp,
    Trim,
    LTrim,
    TrimSet,
    LTrimSet,
    RTrimSet,
    /// `text::table::Replacer` automata bytes in the automata block.
    RxReplace { tab: *const u8 },
    /// `text::table::GroupProgram` bytes in the automata block.
    RxGroup { prog: *const u8 },
}

/// Operation executed by `Func` (monomorphic enum dispatch over pure block/slice data, zero `dyn` or fn pointers).
#[derive(Clone, Copy, Debug)]
pub enum FuncOp {
    /// Compiled DFA text test (`text::table::Table` parts at `tab` in the automata block).
    Test { x: Opnd, tab: *const u8, parts: u32, want: bool, test_id: Option<u32> },
    /// Function of text(s) to integer (`str_cmp`, `rr_strlen`, `sql_instr`).
    Num { f: NumOp, x: Opnd, y: Option<Opnd>, to: usize, test_val: Option<Val> },
    /// Function of text(s)/number(s) to text (`TextFnOp`).
    Text {
        f: TextFnOp,
        x: Opnd,
        y: Option<Opnd>,
        n0: Option<Val>,
        n1: Option<Val>,
        to: usize,
        found: bool,
        test_val: Option<Val>,
        kept_fn: Option<u32>,
    },
}

/// A function/test step (`Kind::Func`) over a chunk's live rows.
pub struct Func;
pub struct FuncSetup {
    pub atoms: *const u8,
    /// Store's rolling verdict & text cache (`atoms.kept().cache()`, decision 0478 steps 2d/2e), or null.
    pub kept: *const u8,
    pub book: Texts,
    pub op: FuncOp,
    pub unheld: core::cell::Cell<u64>,
    xbuf: core::cell::RefCell<Vec<u8>>,
    ybuf: core::cell::RefCell<Vec<u8>>,
    obuf: core::cell::RefCell<Vec<u8>>,
    rxs: core::cell::RefCell<Vec<u32>>,
}

impl FuncSetup {
    pub fn new(atoms: *const u8, kept: *const u8, book: Texts, op: FuncOp) -> Self {
        FuncSetup {
            atoms,
            kept,
            book,
            op,
            unheld: Default::default(),
            xbuf: Default::default(),
            ybuf: Default::default(),
            obuf: Default::default(),
            rxs: Default::default(),
        }
    }
}

#[inline]
unsafe fn read_u32_le(p: *const u8, word: usize) -> u32 {
    unsafe { core::ptr::read_unaligned(p.add(word * 4).cast::<u32>()) }.to_le()
}

/// Compiled DFA text test (`text::table::Table` layout: `parts` tables back-to-back).
#[inline]
unsafe fn run_dfa_test(tab: *const u8, parts: u32, bytes: &[u8]) -> bool {
    let mut part = tab;
    for _ in 0..parts {
        let ns = unsafe { read_u32_le(part, 0) } as usize;
        let nc = unsafe { read_u32_le(part, 1) } as usize;
        let mut st = unsafe { read_u32_le(part, 2) } as usize;
        let size = unsafe { read_u32_le(part, 3) } as usize;
        let cls = unsafe { core::slice::from_raw_parts(part.add(16), 256) };
        let next = unsafe { core::slice::from_raw_parts(part.add(16 + 256), ns * nc) };
        let eoi = unsafe { core::slice::from_raw_parts(part.add(16 + 256 + ns * nc), ns) };
        let acc = unsafe { core::slice::from_raw_parts(part.add(16 + 256 + ns * nc + ns), ns) };
        for &b in bytes {
            st = next[st * nc + cls[b as usize] as usize] as usize;
        }
        if acc[eoi[st] as usize] != 0 {
            return true;
        }
        part = unsafe { part.add(size) };
    }
    false
}

/// Forward+reverse DFA regex `replace_all` (`parts.uglykl`'s `cp_rx_replace`).
unsafe fn run_rx_replace(g: *const u8, x: &[u8], z: &[u8], out: &mut Vec<u8>) {
    const NONE: usize = usize::MAX;
    let fs = unsafe { read_u32_le(g, 0) } as usize;
    let fc = unsafe { read_u32_le(g, 1) } as usize;
    let fstart0 = unsafe { read_u32_le(g, 2) } as usize;
    let fstart1 = unsafe { read_u32_le(g, 3) } as usize;
    let fdead = unsafe { read_u32_le(g, 4) } as usize;
    let rs_cnt = unsafe { read_u32_le(g, 5) } as usize;
    let rc = unsafe { read_u32_le(g, 6) } as usize;
    let rstart0 = unsafe { read_u32_le(g, 7) } as usize;
    let rstart1 = unsafe { read_u32_le(g, 8) } as usize;
    let rdead = unsafe { read_u32_le(g, 9) } as usize;
    let ft_ptr = unsafe { g.add(read_u32_le(g, 10) as usize) };
    let rt_ptr = unsafe { g.add(read_u32_le(g, 11) as usize) };
    let ft = unsafe { core::slice::from_raw_parts(ft_ptr, 256) };
    let fnext = unsafe { core::slice::from_raw_parts(ft_ptr.add(256), fs * fc) };
    let feoi = unsafe { core::slice::from_raw_parts(ft_ptr.add(256 + fs * fc), fs) };
    let facc = unsafe { core::slice::from_raw_parts(ft_ptr.add(256 + fs * fc + fs), fs) };
    let rt = unsafe { core::slice::from_raw_parts(rt_ptr, 256) };
    let rnext = unsafe { core::slice::from_raw_parts(rt_ptr.add(256), rs_cnt * rc) };
    let reoi = unsafe { core::slice::from_raw_parts(rt_ptr.add(256 + rs_cnt * rc), rs_cnt) };
    let racc = unsafe { core::slice::from_raw_parts(rt_ptr.add(256 + rs_cnt * rc + rs_cnt), rs_cnt) };
    let n = x.len();
    let mut pos = 0usize;
    while pos < n {
        let mut st = if pos == 0 { fstart0 } else { fstart1 };
        let mut last = NONE;
        let mut dead = false;
        for i in pos..n {
            let q = fnext[st * fc + ft[x[i] as usize] as usize] as usize;
            if q == fdead {
                dead = true;
                break;
            }
            if facc[q] != 0 {
                last = i;
            }
            st = q;
        }
        if !dead && facc[feoi[st] as usize] != 0 {
            last = n;
        }
        if last == NONE {
            break;
        }
        let e = last;
        let lo = pos.saturating_sub(1);
        let mut first = NONE;
        let mut rs = if e == n { rstart0 } else { rstart1 };
        let mut rd = false;
        let mut k = e;
        while k > lo {
            let q = rnext[rs * rc + rt[x[k - 1] as usize] as usize] as usize;
            if q == rdead {
                rd = true;
                break;
            }
            if racc[q] != 0 {
                first = k;
            }
            rs = q;
            k -= 1;
        }
        if !rd && pos == 0 && racc[reoi[rs] as usize] != 0 {
            first = 0;
        }
        if first == NONE || first < pos {
            break;
        }
        out.extend_from_slice(&x[pos..first]);
        out.extend_from_slice(z);
        pos = e;
    }
    out.extend_from_slice(&x[pos..]);
}

/// Pike VM capture-group extraction (`parts.uglykl`'s `cp_rx_group`).
unsafe fn run_rx_group(g: *const u8, x: &[u8], scratch: &mut Vec<u32>) -> Option<(usize, usize)> {
    const NONE: u32 = u32::MAX;
    let s_cnt = unsafe { read_u32_le(g, 0) } as usize;
    let start_id = unsafe { read_u32_le(g, 2) };
    let cap = unsafe { read_u32_le(g, 3) } as usize;
    let st_off = unsafe { read_u32_le(g, 4) } as usize;
    let seek = unsafe { read_u32_le(g, 5) } != 0;
    let need = 8 * s_cnt + 2 * cap + 4;
    if scratch.len() < need {
        scratch.resize(need, 0);
    }
    let closure = |list_base: usize, count: &mut usize, stack_base: usize, m: &mut [u32], sid: u32, pos: u32, n: u32, c0: u32, c1: u32| {
        let mut cur = [c0, c1];
        m[stack_base] = sid;
        m[stack_base + 1] = 0;
        let mut sp = 1usize;
        for _ in 0..(2 * cap + 2) {
            if sp == 0 {
                break;
            }
            sp -= 1;
            let a = m[stack_base + 2 * sp];
            let old = m[stack_base + 2 * sp + 1];
            if (a & 0x8000_0000) != 0 {
                cur[(a & 1) as usize] = old;
                continue;
            }
            let au = a as usize;
            let sparse_idx = m[list_base + s_cnt + au] as usize;
            if sparse_idx < *count && m[list_base + sparse_idx] == a {
                continue;
            }
            m[list_base + s_cnt + au] = *count as u32;
            m[list_base + *count] = a;
            m[list_base + 2 * s_cnt + 2 * *count] = cur[0];
            m[list_base + 2 * s_cnt + 2 * *count + 1] = cur[1];
            *count += 1;
            let at = st_off + 4 * au;
            let kind = unsafe { read_u32_le(g, at) };
            let s1 = unsafe { read_u32_le(g, at + 1) };
            let s2 = unsafe { read_u32_le(g, at + 2) };
            if kind == 3 {
                let mut k = s1 as usize;
                while k > 0 && sp < cap {
                    m[stack_base + 2 * sp] = unsafe { read_u32_le(g, s2 as usize + k - 1) };
                    m[stack_base + 2 * sp + 1] = 0;
                    sp += 1;
                    k -= 1;
                }
            } else if kind == 4 && sp + 2 <= cap {
                if s1 < 2 {
                    m[stack_base + 2 * sp] = 0x8000_0000 | s1;
                    m[stack_base + 2 * sp + 1] = cur[s1 as usize];
                    sp += 1;
                    cur[s1 as usize] = pos;
                }
                m[stack_base + 2 * sp] = s2;
                m[stack_base + 2 * sp + 1] = 0;
                sp += 1;
            } else if kind == 5 && ((s1 == 0 && pos == 0) || (s1 == 1 && pos == n)) && sp < cap {
                m[stack_base + 2 * sp] = s2;
                m[stack_base + 2 * sp + 1] = 0;
                sp += 1;
            }
        }
    };
    let n = x.len() as u32;
    let bases = [0usize, 4 * s_cnt];
    let stack_base = 8 * s_cnt;
    let mut counts = [0usize, 0usize];
    let mut c = 0usize;
    let mut got0 = NONE;
    let mut got1 = NONE;
    let mut matched = false;
    closure(bases[0], &mut counts[0], stack_base, scratch, start_id, 0, n, NONE, NONE);
    let mut pos = 0u32;
    while pos <= n && (counts[c] > 0 || (seek && !matched)) {
        counts[1 - c] = 0;
        let b = if pos < n { u32::from(x[pos as usize]) } else { 0 };
        let cur_base = bases[c];
        let next_base = bases[1 - c];
        for i in 0..counts[c] {
            let sid = scratch[cur_base + i] as usize;
            let at = st_off + 4 * sid;
            let kind = unsafe { read_u32_le(g, at) };
            let c0 = scratch[cur_base + 2 * s_cnt + 2 * i];
            let c1 = scratch[cur_base + 2 * s_cnt + 2 * i + 1];
            if kind == 6 {
                got0 = c0;
                got1 = c1;
                matched = true;
                break;
            }
            if pos == n {
                continue;
            }
            let mut next = NONE;
            if kind == 1 {
                let lo = unsafe { read_u32_le(g, at + 1) };
                let hi = unsafe { read_u32_le(g, at + 2) };
                if lo <= b && b <= hi {
                    next = unsafe { read_u32_le(g, at + 3) };
                }
            } else if kind == 2 {
                let nr = unsafe { read_u32_le(g, at + 1) } as usize;
                let rs = unsafe { read_u32_le(g, at + 2) } as usize;
                for k in 0..nr {
                    let lo = unsafe { read_u32_le(g, rs + 3 * k) };
                    let hi = unsafe { read_u32_le(g, rs + 3 * k + 1) };
                    if lo <= b && b <= hi {
                        next = unsafe { read_u32_le(g, rs + 3 * k + 2) };
                        break;
                    }
                }
            }
            if next != NONE {
                closure(next_base, &mut counts[1 - c], stack_base, scratch, next, pos + 1, n, c0, c1);
            }
        }
        if seek && !matched && pos < n {
            closure(next_base, &mut counts[1 - c], stack_base, scratch, start_id, pos + 1, n, NONE, NONE);
        }
        c = 1 - c;
        pos += 1;
    }
    if got0 != NONE && got1 != NONE && got0 <= got1 && (got1 as usize) <= x.len() {
        Some((got0 as usize, got1 as usize))
    } else {
        None
    }
}

#[inline]
fn utf8_char_count(x: &[u8]) -> usize {
    x.iter().filter(|&&b| b & 0xc0 != 0x80).count()
}

#[inline]
fn utf8_char_byte(x: &[u8], target: usize) -> usize {
    let mut chars = 0usize;
    let mut i = 0usize;
    while i < x.len() && chars < target {
        let c = x[i];
        let step = if c < 0x80 { 1 } else if c < 0xe0 { 2 } else if c < 0xf0 { 3 } else { 4 };
        i = (i + step).min(x.len());
        chars += 1;
    }
    i
}

#[inline]
fn utf8_char_len(x: &[u8], i: usize) -> usize {
    let c = x[i];
    let k = if c < 0x80 { 1 } else if c < 0xe0 { 2 } else if c < 0xf0 { 3 } else { 4 };
    k.min(x.len() - i)
}

#[inline]
fn trim_has(ch: &[u8], y: &[u8], space: bool) -> bool {
    if space {
        return ch == b" ";
    }
    let mut j = 0usize;
    while j < y.len() {
        let m = utf8_char_len(y, j);
        if &y[j..j + m] == ch {
            return true;
        }
        j += m;
    }
    false
}

impl<const S: usize> Step<S> for Func {
    type Setup<'a> = FuncSetup;
    fn run<N: Rest<S>>(s: &FuncSetup, c: &mut Chunk<S>, next: &mut N) {
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        if n == 0 {
            next.take(c);
            return;
        }
        let mut xb = s.xbuf.borrow_mut();
        let mut yb = s.ybuf.borrow_mut();
        let mut ob = s.obuf.borrow_mut();
        let mut rxs = s.rxs.borrow_mut();
        let ids = s.book.borrow().ids;
        match s.op {
            FuncOp::Test { x, tab, parts, want, test_id } => {
                use rerail_reads::view::cache as vcache;
                for &r in &at[..n] {
                    let r = r as usize;
                    let cached_sym = match (x, test_id) {
                        (Opnd::Sym(v), Some(tid)) if !s.kept.is_null() => u32::try_from(val(v, c, r)).ok().map(|sym| (tid, sym)),
                        _ => None,
                    };
                    let ok = if let Some((tid, sym)) = cached_sym {
                        // SAFETY: `s.kept` points to the store's rolling verdict cache for the run.
                        match unsafe { vcache::verdict_get(s.kept, tid, sym) } {
                            vcache::PASSES => true,
                            vcache::FAILS => false,
                            _ => {
                                xb.clear();
                                let held = opnd_bytes(s.atoms, &s.book, x, c, r, &mut xb);
                                if !held && !ids {
                                    s.unheld.set(s.unheld.get() + 1);
                                }
                                // SAFETY: `tab` points into the run's automata block, kept alive across the run.
                                let res = unsafe { run_dfa_test(tab, parts, &xb) };
                                // SAFETY: `s.kept` is the store's rolling verdict cache.
                                unsafe { vcache::verdict_put(s.kept, tid, sym, if res { vcache::PASSES } else { vcache::FAILS }) };
                                res
                            }
                        }
                    } else {
                        xb.clear();
                        let held = opnd_bytes(s.atoms, &s.book, x, c, r, &mut xb);
                        if !held && !ids {
                            s.unheld.set(s.unheld.get() + 1);
                        }
                        // SAFETY: `tab` points into the run's automata block, kept alive across the run.
                        unsafe { run_dfa_test(tab, parts, &xb) }
                    };
                    if ok != want {
                        c.live[r / 64] &= !(1 << (r % 64));
                    }
                }
            }
            FuncOp::Num { f, x, y, to, test_val } => {
                for &r in &at[..n] {
                    let r = r as usize;
                    xb.clear();
                    let mut held = opnd_bytes(s.atoms, &s.book, x, c, r, &mut xb);
                    if let Some(yo) = y {
                        yb.clear();
                        held &= opnd_bytes(s.atoms, &s.book, yo, c, r, &mut yb);
                    }
                    if !held && !ids {
                        s.unheld.set(s.unheld.get() + 1);
                    }
                    let res: i64 = match f {
                        NumOp::Cmp => xb.cmp(&yb) as i64,
                        NumOp::Len => utf8_char_count(&xb) as i64,
                        NumOp::Instr => {
                            let found = if yb.is_empty() { Some(0) } else { xb.windows(yb.len()).position(|w| w == &yb[..]) };
                            found.map_or(0, |idx| utf8_char_count(&xb[..idx]) as i64 + 1)
                        }
                    };
                    if let Some(tv) = test_val {
                        if val(tv, c, r) != res {
                            c.live[r / 64] &= !(1 << (r % 64));
                        }
                    } else {
                        c.cols[to][r] = res;
                    }
                }
            }
            FuncOp::Text { f, x, y, n0, n1, to, found, test_val, kept_fn } => {
                use rerail_reads::view::cache as vcache;
                const TEXT_MOST: usize = 4096;
                for &r in &at[..n] {
                    let r = r as usize;
                    let keep_key = match (x, kept_fn) {
                        (Opnd::Sym(v), Some(fns)) if !s.kept.is_null() => u32::try_from(val(v, c, r)).ok().map(|sym| (fns, sym)),
                        _ => None,
                    };
                    ob.clear();
                    let cached_hit = if let Some((fns, sym)) = keep_key {
                        // SAFETY: `s.kept` is the store's rolling text cache for the run.
                        unsafe {
                            let res = vcache::text_find(s.kept, fns, sym);
                            if res & 3 == 0 {
                                let e = (res & !3) as *const u8;
                                let len = e.add(vcache::LEN as usize).cast::<u32>().read() as usize - vcache::PAYLOAD as usize;
                                ob.extend_from_slice(core::slice::from_raw_parts(e.add(vcache::PAYLOAD as usize), len));
                                true
                            } else {
                                false
                            }
                        }
                    } else {
                        false
                    };
                    let out_slice: &[u8] = if cached_hit {
                        &ob
                    } else {
                    xb.clear();
                    let mut held = opnd_bytes(s.atoms, &s.book, x, c, r, &mut xb);
                    if let Some(yo) = y {
                        yb.clear();
                        held &= opnd_bytes(s.atoms, &s.book, yo, c, r, &mut yb);
                    }
                    if !held && !ids {
                        s.unheld.set(s.unheld.get() + 1);
                    }
                    let slice: &[u8] = match f {
                        TextFnOp::Lower => {
                            if let Ok(st) = core::str::from_utf8(&xb) {
                                ob.extend_from_slice(st.to_lowercase().as_bytes());
                            } else {
                                ob.extend_from_slice(&xb);
                            }
                            &ob
                        }
                        TextFnOp::AsciiLower => {
                            ob.extend(xb.iter().map(u8::to_ascii_lowercase));
                            &ob
                        }
                        TextFnOp::AsciiUpper => {
                            ob.extend(xb.iter().map(u8::to_ascii_uppercase));
                            &ob
                        }
                        TextFnOp::Head => {
                            let end = xb.iter().position(|&b| b == b'.').unwrap_or(xb.len());
                            &xb[..end]
                        }
                        TextFnOp::Dir => {
                            let end = xb.iter().rposition(|&b| b == b'/').unwrap_or(0);
                            &xb[..end]
                        }
                        TextFnOp::Substr | TextFnOp::Slice | TextFnOp::SqlSubstr => {
                            let a0 = n0.map_or(0, |v| val(v, c, r));
                            let a1 = n1.map_or(0, |v| val(v, c, r));
                            let nc = utf8_char_count(&xb) as i64;
                            let code = match f {
                                TextFnOp::Substr => 3,
                                TextFnOp::Slice => 4,
                                _ => 7,
                            };
                            let (ca, cb) = substr_range(code, a0, a1, nc);
                            let ba = utf8_char_byte(&xb, ca as usize);
                            let bb = utf8_char_byte(&xb, cb as usize);
                            &xb[ba..bb]
                        }
                        TextFnOp::PkgUp => {
                            let k = n0.map_or(0, |v| val(v, c, r));
                            let mut end = xb.len();
                            if k > 0 {
                                let mut seen = 0i64;
                                end = 0;
                                for i in (0..xb.len()).rev() {
                                    if xb[i] == b'.' {
                                        seen += 1;
                                        if seen == k {
                                            end = i;
                                            break;
                                        }
                                    }
                                }
                            }
                            &xb[..end]
                        }
                        TextFnOp::Trim | TextFnOp::LTrim | TextFnOp::TrimSet | TextFnOp::LTrimSet | TextFnOp::RTrimSet => {
                            let space = matches!(f, TextFnOp::Trim | TextFnOp::LTrim);
                            let mut from = 0usize;
                            let mut end = xb.len();
                            if !matches!(f, TextFnOp::RTrimSet) {
                                while from < end {
                                    let k = utf8_char_len(&xb, from);
                                    if !trim_has(&xb[from..from + k], &yb, space) {
                                        break;
                                    }
                                    from += k;
                                }
                            }
                            if matches!(f, TextFnOp::Trim | TextFnOp::TrimSet | TextFnOp::RTrimSet) {
                                while end > from {
                                    let mut i = end - 1;
                                    while i > from && (xb[i] & 0xc0) == 0x80 {
                                        i -= 1;
                                    }
                                    if !trim_has(&xb[i..end], &yb, space) {
                                        break;
                                    }
                                    end = i;
                                }
                            }
                            &xb[from..end]
                        }
                        TextFnOp::RxReplace { tab } => {
                            unsafe { run_rx_replace(tab, &xb, &yb, &mut ob) };
                            &ob
                        }
                        TextFnOp::RxGroup { prog } => {
                            let Some((a, b)) = (unsafe { run_rx_group(prog, &xb, &mut rxs) }) else {
                                c.live[r / 64] &= !(1 << (r % 64));
                                continue;
                            };
                            &xb[a..b]
                        }
                    };
                    if let Some((fns, sym)) = keep_key && slice.len() <= TEXT_MOST && core::str::from_utf8(slice).is_ok() {
                        // SAFETY: `s.kept` is the store's rolling text cache; an entry taken is this thread's to write.
                        unsafe {
                            let res = vcache::text_open(s.kept, fns, sym, slice.len() as u32);
                            if res & 3 == vcache::TAKEN as u64 {
                                let e = (res & !3) as *mut u8;
                                core::ptr::copy_nonoverlapping(slice.as_ptr(), e.add(vcache::PAYLOAD as usize), slice.len());
                                vcache::done(s.kept, res);
                            }
                        }
                    }
                    slice
                    };
                    if let Some(tv) = test_val {
                        let ok = atom(s.atoms, val(tv, c, r)).is_some_and(|want| want == out_slice);
                        if !ok {
                            c.live[r / 64] &= !(1 << (r % 64));
                        }
                    } else if found {
                        // SAFETY: atoms directory is mapped for the run.
                        match unsafe { rerail_blocks::atoms::find_through(s.atoms, out_slice, rerail_blocks::atoms::text_hash(out_slice)) } {
                            Some(a) => c.cols[to][r] = i64::from(a),
                            None => c.live[r / 64] &= !(1 << (r % 64)),
                        }
                    } else {
                        c.cols[to][r] = s.book.borrow_mut().made(out_slice);
                    }
                }
            }
        }
        next.take(c);
    }
}
