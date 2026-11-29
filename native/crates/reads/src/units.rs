//! A node's definition unit (`def_unit(n, u)`, core.rerail), read once in Rust for every Rust reader: the host's
//! facts (`Projected`) and the views' reads (`view_reads::Doc`: the host executor's and the CPU's join program's).
//! Each gives its tree's few steps (`UnitTree`); the unit is read here, never again in either. The CLIF of the same
//! read (`rerail_clif::view_reads`, `view_unit`) is the JIT's and the kernels', in the same steps.
//!
//! A **unit** is a definition (`UNIT_DEF`: a function, a class, …) with the wrapper that claims it (`UNIT_WRAPPER`: a
//! Python decorator's `decorated_definition`), which is the unit's root. A node's unit is the innermost unit whose root
//! is a strict ancestor of it, a wrapper's own children (its decorators, its definition) left to the unit around it:
//! a node inside a decorator is its definition's, the decorator and the definition themselves are not. A node no unit
//! holds is the document root's; the root has none.
//!
//! Where ids are by definition, a definition starts a granule with its wrapper (`granules::cut`), so a node's unit is
//! its granule's definition, the granules of statements climbed past (`unit_on_granules`): a climb of the granules,
//! not of every ancestor. A document whose granules are all folded into its root (one granule), or numbered in
//! preorder (none), is climbed on the tree (`unit_on_tree`), which gives the same unit
//! (`units_on_granules_are_the_climb`).

use crate::ids::{NONE, Numbering};
use crate::views::{UNIT_DEF as DEF, UNIT_WRAPPER as WRAPPER};

/// The numbered tree a unit is read on: its numbered nodes by number (`l`; the root 0).
pub trait UnitTree {
    /// Numbered node `l`'s parent's number: its tape parent's where that is numbered, else the root's (0, a narrowed
    /// projection's anchor); `NONE` for the root.
    fn parent(&self, l: u32) -> u32;
    /// Numbered node `l`'s granule flags (`UNIT_DEF`, `UNIT_WRAPPER`), by its tape code.
    fn flags(&self, l: u32) -> u8;
    /// The first of numbered node `l`'s numbered children for which `f` holds, in order; `NONE` for none.
    fn first_child(&self, l: u32, f: impl FnMut(u32) -> bool) -> u32;
    /// The numbering whose granule table a unit is climbed on where it has one.
    fn numbering(&self) -> &Numbering;
}

/// A `UnitTree` whose unit's nodes are walked (`each_of_unit`).
pub trait UnitSubtrees: UnitTree {
    /// The numbered nodes of numbered node `l`'s subtree, less `l`.
    fn size(&self, l: u32) -> u32;
    /// Each of numbered node `l`'s numbered children, in order.
    fn each_child(&self, l: u32, f: impl FnMut(u32));
}

/// The definition wrapper `w` claims (its first numbered child that is a definition), if it is a wrapper that claims
/// one.
#[inline]
pub fn claimed(t: &impl UnitTree, w: u32) -> Option<u32> {
    if t.flags(w) & WRAPPER == 0 {
        return None;
    }
    let c = t.first_child(w, |c| t.flags(c) & DEF != 0);
    (c != NONE).then_some(c)
}

/// The definition of the unit rooted at `a`, if a unit's root is there: a definition no wrapper claims, or a
/// wrapper's claimed definition.
#[inline]
pub fn unit_at(t: &impl UnitTree, a: u32) -> Option<u32> {
    unit_at_under(t, a, t.parent(a))
}

/// `unit_at`, `a`'s parent `up` given (a climb has it for its next step).
#[inline]
fn unit_at_under(t: &impl UnitTree, a: u32, up: u32) -> Option<u32> {
    if t.flags(a) & DEF != 0 {
        return (up == NONE || claimed(t, up) != Some(a)).then_some(a);
    }
    claimed(t, a)
}

/// Numbered node `l`'s unit (its definition's number), the root (0) where no unit holds it; `None` for the root. On
/// the granules where the numbering has more than one, else climbed on the tree.
#[inline]
pub fn unit_of(t: &impl UnitTree, l: u32) -> Option<u32> {
    if l == 0 {
        return None;
    }
    Some(if t.numbering().granules > 1 { unit_on_granules(t, l) } else { unit_on_tree(t, l) })
}

/// `unit_of` on the granule table: the node's granule, or the one around it where the node is the granule's start
/// or a wrapper start's child; then up the granules to the first whose start roots a unit.
fn unit_on_granules(t: &impl UnitTree, l: u32) -> u32 {
    let n = t.numbering();
    // SAFETY: the tree's numbering, its runs set to its projection's granule table, which `granules` counts.
    let Some((mut g, _)) = (unsafe { n.granule(0, l) }) else { return 0 };
    // SAFETY: as above; `g` one of its granules.
    let (s, up) = unsafe { n.granule_start_up(0, g) };
    if s == l || (t.flags(s) & WRAPPER != 0 && t.parent(l) == s) {
        if up == NONE {
            return 0;
        }
        g = up;
    }
    loop {
        // SAFETY: as above.
        let (s, up) = unsafe { n.granule_start_up(0, g) };
        if let Some(u) = unit_at(t, s) {
            return u;
        }
        if up == NONE {
            return 0;
        }
        g = up;
    }
}

/// `unit_of` climbed on the tree: the first strict ancestor that roots a unit, past a wrapper whose own child the
/// node is. Each ancestor's parent is walked once (`unit_at_under`).
pub fn unit_on_tree(t: &impl UnitTree, l: u32) -> u32 {
    let p0 = t.parent(l);
    let mut a = p0;
    while a != NONE && a != 0 {
        let up = t.parent(a);
        if let Some(u) = unit_at_under(t, a, up) {
            // A wrapper's own children are the unit around it's.
            if !(a == p0 && t.flags(a) & WRAPPER != 0) {
                return u;
            }
        }
        a = up;
    }
    0
}

/// The root of unit `u`'s walk (`each_of_unit`): `u` where a unit is rooted there (the document's root, 0, is the
/// unit of the nodes no other holds), its wrapper where `u` is a claimed definition; `None` where `u` is no unit.
pub fn unit_root(t: &impl UnitTree, u: u32) -> Option<u32> {
    if u == 0 || unit_at(t, u) == Some(u) {
        return Some(u);
    }
    // A claimed definition's root is its wrapper.
    let up = t.parent(u);
    (up != NONE && t.flags(u) & DEF != 0 && claimed(t, up) == Some(u)).then_some(up)
}

/// The nodes whose unit is `u` (`unit_of`'s inverse), in preorder: `u`'s root's subtree, less the root and a wrapper
/// root's own children, each nested unit's root (and a wrapper's children) kept and the rest of it skipped. Nothing
/// where `u` is no unit.
pub fn each_of_unit(t: &impl UnitSubtrees, u: u32, mut f: impl FnMut(u32)) {
    each_of_unit_while(t, u, |l| {
        f(l);
        true
    });
}

/// `each_of_unit`, until `f` returns false (a probe's walk that has what it needs); whether it went to the end.
pub fn each_of_unit_while(t: &impl UnitSubtrees, u: u32, mut f: impl FnMut(u32) -> bool) -> bool {
    let Some(root) = unit_root(t, u) else { return true };
    // A wrapper root's own children are the unit around it's: its children's subtrees are walked, not they.
    if root != 0 && t.flags(root) & WRAPPER != 0 {
        let mut go = true;
        t.each_child(root, |c| go = go && walk_unit(t, c + 1, c + 1 + t.size(c), &mut f));
        go
    } else {
        walk_unit(t, root + 1, root + 1 + t.size(root), &mut f)
    }
}

/// The nodes `lo..end` (a subtree's, in preorder) of the unit around them: each nested unit's root and a wrapper
/// root's children, the rest of the nested unit skipped; until `f` returns false.
fn walk_unit(t: &impl UnitSubtrees, lo: u32, end: u32, f: &mut impl FnMut(u32) -> bool) -> bool {
    let mut l = lo;
    while l < end {
        if !f(l) {
            return false;
        }
        if unit_at(t, l).is_some() {
            if t.flags(l) & WRAPPER != 0 {
                let mut go = true;
                t.each_child(l, |c| go = go && f(c));
                if !go {
                    return false;
                }
            }
            l += 1 + t.size(l);
        } else {
            l += 1;
        }
    }
    true
}

/// Where `l`'s parent is a wrapper rooting a unit, the definition it claims (that unit), else `None`: `l` is one of
/// the wrapper's own children, which are the unit around the wrapper's (`unit_next`'s case).
pub fn unit_wrapped(t: &impl UnitTree, l: u32) -> Option<u32> {
    let up = t.parent(l);
    if up == NONE {
        return None;
    }
    claimed(t, up)
}

/// The node after `l` in a walk of unit `u`'s nodes (`each_of_unit`'s order), with no state but `l` and `u`: the
/// kernels' step (`view_unit_wrapped`, `view_unit_step`), each of whose candidates is its row alone. The walk is the
/// nodes from its root's next (`unit_root` + 1) while below the root's end, those `unit_skipped` left out.
/// - `l`'s parent a wrapper claiming `u` (the walk's root's own children, the unit around it's): into `l`'s subtree;
/// - its parent a wrapper rooting another unit (a nested wrapper's own children, walked, their subtrees not): past
///   `l`'s subtree (the wrapper's children lie one after another, so the last one's end is the wrapper's);
/// - `l` rooting a nested unit: its first child where it is a wrapper (its own children walked next), else past it;
/// - else the next node.
///
/// `unit_walk_is_its_steps` holds it to `each_of_unit`.
pub fn unit_next(t: &impl UnitSubtrees, l: u32, u: u32) -> u32 {
    match unit_wrapped(t, l) {
        Some(d) if d == u => l + 1,
        Some(_) => l + 1 + t.size(l),
        None => unit_step(t, l),
    }
}

/// `unit_next` where `l`'s parent is no wrapper rooting a unit: past a nested unit's root (into a wrapper's own
/// children), else the next node.
pub fn unit_step(t: &impl UnitSubtrees, l: u32) -> u32 {
    if unit_at(t, l).is_some() {
        return if t.flags(l) & WRAPPER != 0 { l + 1 } else { l + 1 + t.size(l) };
    }
    l + 1
}

/// Whether node `l` of a walk of unit `u` (`unit_next`) is left out: the walk's root's own children, which it steps
/// into but which are the unit around the root's.
pub fn unit_skipped(t: &impl UnitTree, l: u32, u: u32) -> bool {
    unit_wrapped(t, l) == Some(u)
}

/// A `UnitTree` whose units are walked in preorder (`UnitWalk`): each numbered node's tape span, whether every
/// numbered node but the root has a numbered tape parent, and a unit's id's low bits, which the walk holds.
pub trait UnitSpans: UnitTree {
    /// Numbered node `l`'s tape node, and its subtree's end on the tape.
    fn span(&self, l: u32) -> (u32, u32);
    /// Every numbered node but the root has a numbered tape parent (`ViewDoc::parented`).
    fn parented(&self) -> bool;
    /// Numbered node `u`'s id's low 32 bits, its tape node `x` given (`NONE`: not in hand).
    fn id_low(&self, u: u32, x: u32) -> u32;
}

/// The open nodes a `UnitWalk` keeps (the last read's numbered ancestors, it last): more are climbed to again.
const OPEN: usize = 16;

/// `Open::end`'s top bit: the open node is a wrapper. Tape positions are below it.
const WRAPS: u32 = 1 << 31;

/// An open numbered node of a `UnitWalk`, 16 bytes: its number; its subtree's end on the tape, `WRAPS` set where it
/// is a wrapper; the unit of a node whose parent it is (`r`; `NONE`: not known, a wrapper root whose own unit's
/// parent was not climbed to); and the unit climbed from it, it included (`c`: a wrapper's own children rule left
/// out). A unit is held as its id's low bits (`UnitSpans::id_low`), read once where the unit is found, its tape node
/// in hand: a read's answer is its id with no select.
#[derive(Clone, Copy)]
struct Open {
    l: u32,
    end: u32,
    r: u32,
    c: u32,
}

impl Open {
    #[inline]
    fn end(self) -> u32 {
        self.end & !WRAPS
    }
    #[inline]
    fn wrapper(self) -> bool {
        self.end & WRAPS != 0
    }
}

/// A walk of a document's units in preorder (a scan's rows read in order), read state as a read's, kept by the
/// reader beside the document's reads (the join program's `Found`), not in them: a `Doc` made for a probe makes
/// none: the last node read and its numbered ancestors, each with its units (`Open`), the nearest `OPEN` of
/// them in a ring. A node read after the last one's number has its parent among them (in preorder a node's parent is
/// the node before it or one of its ancestors): the ones its span is past are closed, the innermost left is its
/// parent, whose `r` is its unit; no parent is walked. Any other read climbs (`unit_on_tree`'s), and the climb's
/// ancestors are the walk's from it on. Nothing is kept but the ring; its entries are written before they are read.
/// A read leaves the node read selected (`span`), so the reader's next row is the next after it.
#[derive(Clone)]
pub struct UnitWalk {
    last: u32,
    /// Its entries are `from..top`, entry `i` at `i % OPEN`.
    from: u32,
    top: u32,
    open: [core::mem::MaybeUninit<Open>; OPEN],
}

impl Default for UnitWalk {
    #[inline(always)]
    fn default() -> Self {
        Self::new()
    }
}

/// The unit rooted at `a` (`unit_at_under`'s answer `at`), as its id's low bits: `a`'s, its tape node `xa` in hand,
/// or the claimed definition's, which the claim's walk of `a`'s children has just selected.
#[inline]
fn unit_low(t: &impl UnitSpans, a: u32, xa: u32, at: Option<u32>) -> Option<u32> {
    at.map(|u| t.id_low(u, if u == a { xa } else { NONE }))
}

impl UnitWalk {
    /// Nothing read yet: its ring not written.
    #[inline(always)]
    pub const fn new() -> Self {
        UnitWalk { last: NONE, from: 0, top: 0, open: [const { core::mem::MaybeUninit::uninit() }; OPEN] }
    }
    /// Nothing read yet, in place (another document's walk from here): three words written, not the ring.
    #[inline(always)]
    pub fn reset(&mut self) {
        (self.last, self.from, self.top) = (NONE, 0, 0);
    }
    fn push(&mut self, o: Open) {
        self.open[self.top as usize % OPEN].write(o);
        self.top += 1;
        self.from = self.from.max(self.top.saturating_sub(OPEN as u32));
    }
    fn peek(&self) -> Open {
        // SAFETY: `from..top` are written (`push`), and the caller has `from < top`.
        unsafe { self.open[(self.top - 1) as usize % OPEN].assume_init() }
    }

    /// Numbered node `l`'s unit (`unit_of`'s), `l` not the root, as its id's low bits (`UnitSpans::id_low`).
    pub fn unit_of(&mut self, t: &impl UnitSpans, l: u32) -> u32 {
        if !t.parented() {
            return t.id_low(unit_on_tree(t, l), NONE);
        }
        let (x, end) = t.span(l);
        if self.last != NONE && l == self.last.wrapping_add(1) {
            // The open nodes `x` is past are closed: the innermost left is `l`'s parent.
            while self.from < self.top && self.peek().end() <= x {
                self.top -= 1;
            }
            if self.from < self.top && self.peek().r != NONE {
                let p = self.peek();
                self.open_node(t, l, x, end, p);
                self.last = l;
                return p.r;
            }
        }
        let u = self.climb(t, l, x, end);
        self.last = l;
        u
    }

    /// Opens `l` (tape node `x`, its subtree ending at `end`) under its parent `p`: its unit at it (`unit_at_under`'s,
    /// `p`'s claim read only where `p` is a wrapper), its `r` (that, but past a wrapper: `p`'s `c`) and its `c` (that,
    /// else `p`'s `c`).
    fn open_node(&mut self, t: &impl UnitSpans, l: u32, x: u32, end: u32, p: Open) {
        let f = t.flags(l);
        let at = if f & DEF != 0 {
            (!(p.wrapper() && claimed(t, p.l) == Some(l))).then(|| t.id_low(l, x))
        } else if f & WRAPPER != 0 {
            unit_low(t, l, x, claimed(t, l))
        } else {
            None
        };
        let wrapper = f & WRAPPER != 0;
        let r = match at {
            Some(u) if !wrapper => u,
            _ => p.c,
        };
        self.push(Open { l, end: end | if wrapper { WRAPS } else { 0 }, r, c: at.unwrap_or(p.c) });
    }

    /// `unit_on_tree`'s climb from `l`'s parent, returning `l`'s unit, its ancestors (the nearest `OPEN`, and the
    /// root's where the climb reached it with all of them kept) made the walk's open nodes, then `l` opened under
    /// its parent. An ancestor's `c` is its unit at it, else its parent's `c`; its `r` the same, but past a wrapper.
    /// Past the kept ones lies: the root's `c` (0); past `OPEN` of them, the climb's unit (none between had one); or,
    /// the climb having ended at the outermost kept one, nothing climbed: its `r`, were it a wrapper, is not known.
    fn climb(&mut self, t: &impl UnitSpans, l: u32, x: u32, end: u32) -> u32 {
        self.from = 0;
        self.top = 0;
        // Each kept ancestor: its number, its `Open::end` (wrapper bit set), its unit at it.
        let mut chain = [const { core::mem::MaybeUninit::<(u32, u32, Option<u32>)>::uninit() }; OPEN];
        let p0 = t.parent(l);
        let (mut a, mut n, mut root, mut found) = (p0, 0usize, false, None);
        while a != NONE {
            if a == 0 {
                root = true;
                break;
            }
            // Its span and flags first: its tape node is in hand from the step to it.
            let (xa, enda) = t.span(a);
            let wrapper = t.flags(a) & WRAPPER != 0;
            let up = t.parent(a);
            let at = unit_low(t, a, xa, unit_at_under(t, a, up));
            if n < OPEN {
                chain[n].write((a, enda | if wrapper { WRAPS } else { 0 }, at));
            }
            n += 1;
            // A wrapper's own children are the unit around it's.
            if let Some(u) = at
                && !(a == p0 && wrapper)
            {
                found = Some(u);
                break;
            }
            a = up;
        }
        let unit = match found {
            Some(u) => u,
            None => t.id_low(0, NONE),
        };
        let kept = n.min(OPEN);
        let mut past = if n > OPEN {
            unit
        } else if root {
            let (x0, end0) = t.span(0);
            let r = t.id_low(0, x0);
            self.push(Open { l: 0, end: end0, r, c: r });
            r
        } else {
            NONE
        };
        for i in (0..kept).rev() {
            // SAFETY: `chain[..kept]` are written above.
            let (a, end, at) = unsafe { chain[i].assume_init() };
            let r = match at {
                Some(u) if end & WRAPS == 0 => u,
                _ => past,
            };
            let c = at.unwrap_or(past);
            self.push(Open { l: a, end, r, c });
            past = c;
        }
        // `l` opened selects it again (its flags): the reader's next row is the next after it.
        if self.from < self.top {
            let p = self.peek();
            debug_assert_eq!(p.l, p0, "the innermost open node is the parent");
            self.open_node(t, l, x, end, p);
        }
        unit
    }
}
