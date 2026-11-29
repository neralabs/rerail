//! A projection's numbered nodes and tokens as a rank index over the tape (decision 0353 step 2): no per-node array.
//!
//! A projection numbers some of a document's tape nodes: its nodes (a local id each, in preorder) and, in `Shape::Core`,
//! its tokens (the anonymous children with text of its nodes). Its nodes below the root that hang from their parent
//! under a field are marked too: the `field` view's rows. Which ones is a function of the codes and the parents,
//! derived once by the projection's walk. It is kept as bits, 64 tape nodes a group, with the counts before each group,
//! so:
//! - a local id is a node's rank among the numbered nodes (`rank`), and a tape node's local id is its rank when its bit
//!   is set (`local`);
//! - the tape node of a local id is a select (`select`): a sample gives the group of every `SAMPLE`-th item (16), and the bits from
//!   there;
//! - a pass over the nodes walks the set bits (`iter`).
//!
//! Each group is six words: the nodes', the tokens', the fielded nodes' and the nodes after a sibling's bits, the
//! nodes and tokens before it (low and high 32 bits), and the fielded nodes and nodes after a sibling before it. 48
//! bytes for 64 tape nodes, in the batch's block beside the projection's other cells. `local`, `core`, `up` and `fielded` were up to 16 bytes a node.

use super::cells::{Block, Cells, Desc};
use rerail_clif::ids::{Numbering, Run};
use std::sync::Arc;

/// What a numbered tape node is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Item {
    Node = 0,
    Token = 1,
    /// A node below the root that hangs from its parent under a field (the `field` view's rows).
    Field = 2,
    /// A node after a numbered sibling: its parent's child past the first (the `next_sibling` view's rows, by the
    /// later node).
    Sibling = 3,
    /// A spread node (`granules::SPREAD`: `*args`, `...xs`; the `spread` view's rows).
    Spread = 4,
    /// A lexical token (ESLint's token store, `tokens`): a numbered token, or a numbered node that is a tape leaf with
    /// text and no comment. In tape order their spans only grow.
    Lexeme = 5,
    /// A numbered node or token whose subtree holds a lexeme (`first_token`'s and `last_token`'s rows).
    Leads = 6,
    /// One with a lexeme before it (`token_before`'s rows).
    Follows = 7,
    /// One with a lexeme after its subtree (`token_after`'s rows).
    Precedes = 8,
    /// An anonymous child of a numbered node, of any width (`op`'s rows: a token, or a zero-width child the tape
    /// stores, which no token numbers). A Python two-word operator is one (`not in`, `is not`: the grammar's alias
    /// of the two words, one anonymous node).
    Op = rerail_clif::ids::OP_ITEM as isize,
    /// A numbered node whose tape parent is a numbered node, and the document's root (tape node 0) where it is numbered:
    /// `structural_before`'s and `structural_after`'s rows, and without the root `rr_token_named`'s (`tape_rows`).
    Child = 10,
    /// An outermost anchor of a projection narrowed to anchors (`Projected::anchored`): a child of the root in the
    /// projection, whose place among the root's children is its rank among them (`Projected::idx`).
    Anchor = 11,
    /// A numbered node with text, as the rules read it (`text`'s node rows, `text_view`): of a kind or field whose text
    /// a rule reads, within the inline bound or token-like or of a kind read at any length.
    Text = rerail_clif::ids::TEXT_ITEM as isize,
}

const _: () = assert!(Item::Anchor as i64 == rerail_clif::view_reads::ANCHOR_ITEM && Item::Text as u32 + 1 == rerail_clif::ids::ITEMS);

/// The items, as `Item`'s numbers.
const ITEMS: usize = rerail_clif::ids::ITEMS as usize;
/// A group's words: one of bits a kind of item, then the counts before it.
const WORDS: usize = rerail_clif::ids::WORDS as usize;

/// Item `item`'s count before group `g` (the words after the bits).
#[inline]
fn before_of(g: &[u64; WORDS], item: Item) -> u32 {
    let i = item as usize;
    (g[ITEMS + i / 2] >> (32 * (i & 1))) as u32
}

/// Items a select sample stands for.
const SAMPLE: u32 = rerail_clif::ids::SAMPLE;

pub struct Ranks {
    /// The first group's number (its first tape node over 64).
    first: u32,
    /// Six words a group: the bits of each item, the nodes before | the tokens before << 32, the fielded nodes
    /// before | the nodes after a sibling before << 32. One group past the last numbered item, so a rank at the end reads a group.
    groups: Cells<[u64; WORDS]>,
    /// The group of item `SAMPLE * k`, by item: item `i`'s are `samples[count[..i]'s samples..]`, one region for all
    /// (`build`).
    samples: Cells<u32>,
    count: [u32; ITEMS],
    /// The descriptor the reads written once take (`rerail_clif::ids::Numbering`), in the same block: its runs point
    /// at `groups` and `samples`, and the granule table's at the table's columns (`granules::Table::new`).
    desc: Desc<Numbering>,
}

/// The bits being set by a projection's walk: `mark`, and `has` for a tape node marked before.
pub struct Marks<'a> {
    first: u32,
    groups: &'a mut [[u64; WORDS]],
}

impl Marks<'_> {
    #[inline]
    pub fn mark(&mut self, item: Item, x: u32) {
        self.groups[(x / 64 - self.first) as usize][item as usize] |= 1 << (x % 64);
    }
    #[inline]
    pub fn has(&self, item: Item, x: u32) -> bool {
        (x / 64).checked_sub(self.first).and_then(|g| self.groups.get(g as usize)).is_some_and(|g| g[item as usize] >> (x % 64) & 1 != 0)
    }
}

impl Marks<'_> {
    /// The token order's items (`Item::Lexeme`, `Leads`, `Follows`, `Precedes`), after the walk has marked the nodes and
    /// tokens: a numbered token is a lexeme, a numbered node one where `leaf` says so; then, back from the last, each
    /// numbered place's: a lexeme in its subtree (up to `subtree_end`), one before it, one past its subtree.
    pub fn token_order(&mut self, leaf: impl Fn(u32) -> bool, subtree_end: impl Fn(u32) -> u32) {
        let (node, token) = (Item::Node as usize, Item::Token as usize);
        let (mut first, mut last) = (None, 0);
        for g in 0..self.groups.len() {
            let base = (self.first + g as u32) * 64;
            let group = self.groups[g];
            let mut lexemes = group[token];
            let mut m = group[node];
            while m != 0 {
                let j = m.trailing_zeros();
                m &= m - 1;
                if leaf(base + j) {
                    lexemes |= 1 << j;
                }
            }
            if lexemes != 0 {
                first.get_or_insert(base + lexemes.trailing_zeros());
                last = base + 63 - lexemes.leading_zeros();
            }
            self.groups[g][Item::Lexeme as usize] = lexemes;
        }
        let Some(first) = first else { return };
        // The first lexeme at or after the place being read, back from the end.
        let mut next = u32::MAX;
        for g in (0..self.groups.len()).rev() {
            let base = (self.first + g as u32) * 64;
            let group = self.groups[g];
            let mut m = group[node] | group[token];
            let (mut leads, mut follows, mut precedes) = (0u64, 0u64, 0u64);
            while m != 0 {
                let j = 63 - m.leading_zeros();
                m &= !(1 << j);
                let x = base + j;
                if group[Item::Lexeme as usize] >> j & 1 != 0 {
                    next = x;
                }
                let end = subtree_end(x);
                leads |= u64::from(next < end) << j;
                follows |= u64::from(first < x) << j;
                precedes |= u64::from(last >= end) << j;
            }
            let w = &mut self.groups[g];
            w[Item::Leads as usize] = leads;
            w[Item::Follows as usize] = follows;
            w[Item::Precedes as usize] = precedes;
        }
    }
}

impl Ranks {
    /// Numbered `item`s before tape node `x`, `x` anywhere past the index too (its count there).
    #[inline]
    pub fn rank_to(&self, item: Item, x: u32) -> u32 {
        if x / 64 >= self.first + self.groups.len() as u32 - 1 { self.count(item) } else if x < self.first * 64 { 0 } else { self.rank(item, x) }
    }

    /// The numbered items among tape nodes `a..b`, marked by `walk`, in `block`.
    pub fn build(block: &Arc<Block>, a: u32, b: u32, walk: impl FnOnce(&mut Marks<'_>)) -> Self {
        let first = a / 64;
        let n = (b.div_ceil(64).max(first) - first) as usize + 1;
        let mut count = [0u32; ITEMS];
        let groups = Cells::build(block, n, |groups: &mut [[u64; WORDS]]| {
            // The walk sets marks one by one: each group's written clear first (its memory holds what was there).
            for g in groups.iter_mut() {
                g[..ITEMS].fill(0);
            }
            walk(&mut Marks { first, groups });
            for g in groups.iter_mut() {
                for (k, c) in count.iter().enumerate() {
                    if k & 1 == 0 {
                        g[ITEMS + k / 2] = 0;
                    }
                    g[ITEMS + k / 2] |= u64::from(*c) << (32 * (k & 1));
                }
                for (c, bits) in count.iter_mut().zip(&g[..ITEMS]) {
                    *c += bits.count_ones();
                }
            }
            n
        })
        .expect("a batch's block holds its projection");
        // Each item's samples, one after another in one region.
        const ORDER: [Item; ITEMS] = [Item::Node, Item::Token, Item::Field, Item::Sibling, Item::Spread, Item::Lexeme, Item::Leads, Item::Follows, Item::Precedes, Item::Op, Item::Child, Item::Anchor, Item::Text];
        let mut at = [0usize; ITEMS + 1];
        for (i, item) in ORDER.iter().enumerate() {
            at[i + 1] = at[i] + count[*item as usize].div_ceil(SAMPLE) as usize;
        }
        // How many each item's are (up to its room).
        let mut lens = [0usize; ITEMS];
        let samples = Cells::build(block, at[ITEMS], |all| {
            for (i, &item) in ORDER.iter().enumerate() {
                let out = &mut all[at[i]..at[i + 1]];
                let mut k = 0;
                for (j, g) in groups.iter().enumerate() {
                    let before = before_of(g, item);
                    let after = before + g[item as usize].count_ones();
                    while k < out.len() && (SAMPLE * k as u32) < after {
                        out[k] = j as u32;
                        k += 1;
                    }
                }
                lens[i] = k;
            }
            at[ITEMS]
        })
        .expect("a batch's block holds its projection");
        let desc = Desc::<Numbering>::new(block);
        let d = desc.as_ptr();
        // SAFETY: the descriptor is this build's alone, and the runs point at cells of the same block, which live
        // as long as it.
        unsafe {
            (*d).first = first;
            (*d).count = count;
            Run::set(&raw mut (*d).groups, groups.as_ptr(), groups.len());
            for i in 0..ITEMS {
                Run::set(&raw mut (*d).samples[i], samples.as_ptr().add(at[i]), lens[i]);
            }
        }
        Ranks { first, groups, samples, count, desc }
    }

    /// The descriptor's address, for the reads in CLIF (the JIT's, the kernels').
    #[inline]
    pub fn desc(&self) -> *const u8 {
        self.desc.as_ptr().cast()
    }

    /// The descriptor, whose reads (`Numbering::is`, …) answer this index's and its granule table's points.
    #[inline]
    pub fn numbering(&self) -> &Numbering {
        // SAFETY: this index's descriptor, in its block, which lives as long as the index.
        unsafe { &*self.desc.as_ptr() }
    }

    /// The descriptor, for the granule table to fill its runs (before the projection is shared).
    pub(super) fn desc_mut(&self) -> *mut Numbering {
        self.desc.as_ptr()
    }

    /// The numbered items of `item`.
    #[inline]
    pub fn count(&self, item: Item) -> u32 {
        self.count[item as usize]
    }

    /// Whether tape node `x` is a numbered `item` (`Numbering::is`; the CLIF's `num_is`).
    #[inline]
    pub fn is(&self, item: Item, x: u32) -> bool {
        // SAFETY: this index's descriptor, whose runs point at its cells.
        unsafe { self.numbering().is(item as u32, x) }
    }

    /// Numbered `item`s before tape node `x` (`num_rank`).
    #[inline]
    pub fn rank(&self, item: Item, x: u32) -> u32 {
        // SAFETY: as `is`.
        unsafe { self.numbering().rank(item as u32, x) }
    }

    /// Tape node `x`'s number among the `item`s, if it is one.
    #[inline]
    pub fn local(&self, item: Item, x: u32) -> Option<u32> {
        self.is(item, x).then(|| self.rank(item, x))
    }

    /// The tape node of `item` number `r`: from the sample's group, forward (`num_select`).
    #[inline]
    pub fn select(&self, item: Item, r: u32) -> Option<u32> {
        // SAFETY: as `is`.
        let x = unsafe { self.numbering().select(item as u32, r) };
        (x != rerail_clif::ids::NONE).then_some(x)
    }

    /// `select`, from the group in `hint` where it is near (`num_select`'s `Numbering::select_near`): probes in key
    /// order.
    #[inline]
    pub fn select_near(&self, item: Item, r: u32, hint: &mut u32) -> Option<u32> {
        // SAFETY: as `is`.
        let x = unsafe { self.numbering().select_near(item as u32, r, hint) };
        (x != rerail_clif::ids::NONE).then_some(x)
    }

    /// Every `item`, in order: `(number, tape node)`.
    pub fn iter(&self, item: Item) -> Iter<'_> {
        Iter { groups: &self.groups, item: item as usize, g: 0, base: self.first * 64, bits: 0, k: 0 }
    }

    /// Both items in tape order: `(tape node, item)`.
    pub fn iter_both(&self) -> impl Iterator<Item = (u32, Item)> + '_ {
        let first = self.first;
        self.groups.iter().enumerate().flat_map(move |(g, group)| {
            let base = (first + g as u32) * 64;
            let (nodes, mut m) = (group[0], group[0] | group[1]);
            std::iter::from_fn(move || {
                (m != 0).then(|| {
                    let j = m.trailing_zeros();
                    m &= m - 1;
                    (base + j, if nodes >> j & 1 != 0 { Item::Node } else { Item::Token })
                })
            })
        })
    }

    /// The bytes the index takes.
    pub fn bytes(&self) -> usize {
        8 * WORDS * self.groups.len() + 4 * self.samples.len()
    }

    /// The block the index is in.
    pub fn block(&self) -> &Arc<Block> {
        self.groups.block()
    }
}

/// `Ranks::iter`: the set bits of one item, group by group.
pub struct Iter<'a> {
    groups: &'a [[u64; WORDS]],
    item: usize,
    /// The next group to read.
    g: usize,
    /// The tape node of the current group's bit 0.
    base: u32,
    /// The current group's bits not yet given.
    bits: u64,
    /// The next item's number.
    k: u32,
}

impl Iterator for Iter<'_> {
    type Item = (u32, u32);
    #[inline]
    fn next(&mut self) -> Option<(u32, u32)> {
        while self.bits == 0 {
            let group = self.groups.get(self.g)?;
            if self.g > 0 {
                self.base += 64;
            }
            self.bits = group[self.item];
            self.g += 1;
        }
        let x = self.base + self.bits.trailing_zeros();
        self.bits &= self.bits - 1;
        self.k += 1;
        Some((self.k - 1, x))
    }
}
