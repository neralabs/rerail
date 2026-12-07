//! A document's index (decision 0656 step 4): what the engine asks of a tape that the tape alone does not answer
//! cheaply, behind one interface. The engine calls `DocIndex` and nothing under it, so the design that answers can be
//! changed here alone: today every answer is the tape's auxiliary index (`aux_index`), read in place in the tape's home,
//! which every tape's writer lays there.
//!
//! The questions:
//! - **counts**: which codes the document holds and how many nodes of each, and whether its named nodes all hang from
//!   named parents (where they do, a projection of the named nodes numbers every one: its counts are these);
//! - **rare codes**: the nodes of a code that few nodes have, listed, so finding them is no scan of the tape;
//! - **text**: whether a node or span of the document can have a given text (a read of `text` by its string reads only
//!   the documents that can);
//! - **places**: a named node's place among its named siblings (or among those that are no comment, T's shape's), and
//!   a parent's i-th named child;
//! - **terms**: a leaf's text as a number of the document's (equal texts, equal terms), so a reader turns each distinct
//!   text into its own value once, not once a leaf.

use crate::aux_index::{self, AuxIndex, Kind, NONE};
use crate::tape::Tape;

/// The sections the reads below need: an index that lacks one is refused (`DocIndex::read`).
const NEEDS: [Kind; 8] = [Kind::Leaves, Kind::Names, Kind::Vocab, Kind::Siblings, Kind::Counts, Kind::Rare, Kind::Named, Kind::Comments];

/// A document's index, read where its bytes lie.
#[derive(Clone, Copy)]
pub struct DocIndex<'a> {
    aux: AuxIndex<'a>,
}

/// Reusable byte-slice searcher for probing one text across many documents without rebuilding
/// `memchr::memmem::Finder` per document or spending `O(needle.len())` setup on long literals.
/// Short needles (`<= 2` bytes) use `memchr::memchr` directly with zero setup; needles `> 32` bytes
/// build a bounded 32-byte prefix `Finder` (falling back to full `memmem::find` only after repeated
/// prefix collisions, preserving worst-case linear time).
pub struct TextNeedle<'a> {
    needle: &'a [u8],
    finder: Option<memchr::memmem::Finder<'a>>,
}

impl<'a> TextNeedle<'a> {
    #[inline]
    pub fn new(needle: &'a [u8]) -> Self {
        Self { needle, finder: None }
    }

    #[inline]
    pub fn as_bytes(&self) -> &'a [u8] {
        self.needle
    }

    /// First offset of `self.needle` inside `hay`, or `None`.
    #[inline]
    pub fn find_in(&mut self, hay: &[u8]) -> Option<usize> {
        let n = self.needle.len();
        if n == 0 {
            return Some(0);
        }
        if hay.len() < n {
            return None;
        }
        if n == 1 {
            return memchr::memchr(self.needle[0], hay);
        }
        if n == 2 {
            let (b0, b1) = (self.needle[0], self.needle[1]);
            let limit = hay.len() - 1;
            let mut from = 0usize;
            while from < limit {
                let k = memchr::memchr(b0, &hay[from..limit])?;
                let pos = from + k;
                if hay[pos + 1] == b1 {
                    return Some(pos);
                }
                from = pos + 1;
            }
            return None;
        }
        const PREFIX: usize = 32;
        if n <= PREFIX {
            let f = self.finder.get_or_insert_with(|| memchr::memmem::Finder::new(self.needle));
            return f.find(hay);
        }
        let prefix = &self.needle[..PREFIX];
        let tail = &self.needle[PREFIX..];
        let tail_len = n - PREFIX;
        let end = hay.len() - tail_len;
        let f = self.finder.get_or_insert_with(|| memchr::memmem::Finder::new(prefix));
        let mut from = 0usize;
        let mut misses = 0u32;
        while from <= end - PREFIX {
            let k = f.find(&hay[from..end])?;
            let pos = from + k;
            if &hay[pos + PREFIX..pos + n] == tail {
                return Some(pos);
            }
            misses += 1;
            if misses >= 4 {
                return memchr::memmem::find(&hay[pos + 1..], self.needle).map(|o| pos + 1 + o);
            }
            from = pos + 1;
        }
        None
    }
}

/// Where a checked index's sections lie (`DocIndex::at`): kept by the holder of its bytes, which then reads the
/// index with nothing checked or found again (`DocIndex::of`). Made by a `read` alone.
#[derive(Clone, Copy, Debug)]
pub struct IndexAt([u32; 9]);

impl<'a> DocIndex<'a> {
    /// The index whose bytes are `b` (a tape home's auxiliary index), with every section its reads need.
    pub fn read(b: &'a [u8]) -> Result<Self, String> {
        let aux = AuxIndex::read(b)?;
        match NEEDS.iter().find(|&&k| !aux.has(k)) {
            Some(k) => Err(format!("an index without section {}", *k as u16)),
            None => Ok(DocIndex { aux }),
        }
    }
    /// Where its sections lie, for `of`.
    pub fn at(&self) -> IndexAt {
        IndexAt(self.aux.sections_at())
    }
    /// The index in `b` whose sections lie at `at`, the `at` of a `read` of these very bytes: its header and
    /// directory not read again (a reader of the index at every row read them each time).
    pub fn of(b: &'a [u8], at: IndexAt) -> Self {
        DocIndex { aux: AuxIndex::at(b, at.0) }
    }

    /// The nodes the document has.
    pub fn nodes(&self) -> u32 {
        self.aux.nodes()
    }

    // Counts.

    /// The nodes of code `code` (0 where it has none).
    pub fn count(&self, code: u32) -> u32 {
        self.aux.count(code)
    }
    /// Whether the document holds a node of code `code`.
    pub fn holds(&self, code: u32) -> bool {
        self.count(code) > 0
    }
    /// The codes the document holds, ascending, each with its count.
    pub fn counts(&self) -> impl Iterator<Item = (u32, u32)> + 'a {
        let aux = self.aux;
        (0..aux.distinct()).map(move |k| aux.count_at(k))
    }
    /// How many codes the document holds.
    pub fn distinct(&self) -> u32 {
        self.aux.distinct()
    }
    /// Whether code `code` is named, as the index's language says.
    pub fn named(&self, code: u32) -> bool {
        self.aux.named(code)
    }
    /// Whether every named node but the root hangs from a named parent: then a walk that numbers the named nodes
    /// from the root numbers each, and the named codes' counts are its.
    pub fn named_all_rooted(&self) -> bool {
        self.aux.strays() == 0
    }

    // Rare codes.

    /// The nodes of code `code`, in preorder, where the index lists them (a code few nodes have; one the document
    /// lacks, with none): `None` where finding them is a scan.
    pub fn listed(&self, code: u32) -> Option<impl Iterator<Item = u32> + 'a> {
        let aux = self.aux;
        aux.rare_range(code).map(move |(a, b)| (a..b).map(move |k| aux.rare_node(k)))
    }

    // Text.

    /// Whether a node or span of the document can have text `text`: a name the document holds, or else text its
    /// source holds. `false` means none can; `true` that one may.
    pub fn may_have_text(&self, text: &[u8], source: &[u8]) -> bool {
        self.may_have_text_with(&mut TextNeedle::new(text), source)
    }

    /// Like `may_have_text`, reusing a caller-owned `TextNeedle` across documents.
    #[inline]
    pub fn may_have_text_with(&self, needle: &mut TextNeedle<'_>, source: &[u8]) -> bool {
        self.aux.term_of_text(needle.as_bytes(), source) != NONE || needle.find_in(source).is_some()
    }

    /// Like `may_have_text_with`, returning `Some(Some(first_hit))` when the source scan found the first byte
    /// offset (so the caller can resume from `first_hit` without rescanning `source[..first_hit]`),
    /// `Some(None)` when the leaf vocabulary already proved presence, or `None` when absent.
    #[inline]
    pub fn find_text_with(&self, needle: &mut TextNeedle<'_>, source: &[u8]) -> Option<Option<usize>> {
        if self.aux.term_of_text(needle.as_bytes(), source) != NONE {
            Some(None)
        } else {
            needle.find_in(source).map(Some)
        }
    }

    /// The leaves whose text is `text`, in preorder: its term (the vocabulary's hash, then the text compared in
    /// `source`) and the leaves of that term (NAMES, a byte a leaf). None where no leaf has it.
    pub fn leaves_with_text(&self, text: &[u8], source: &[u8]) -> impl Iterator<Item = u32> + '_ {
        let t = self.aux.term_of_text(text, source);
        (t != NONE).then(|| self.aux.nodes_with_term(t)).into_iter().flatten()
    }

    // Terms.

    /// The document's distinct leaf texts: a term is below this.
    pub fn terms(&self) -> u32 {
        self.aux.terms()
    }
    /// Leaf `node`'s term, the same for every leaf of the same text; `None` for a node that is no leaf.
    pub fn term(&self, node: u32) -> Option<u32> {
        Some(self.aux.term_of_node(node)).filter(|&t| t != NONE)
    }

    // Places.

    /// Named node `node`'s place among its parent's named children (0 for the first, and for the root).
    pub fn place<T: Tape + ?Sized>(&self, t: &T, node: u32) -> u32 {
        aux_index::place(t, &self.aux, node)
    }
    /// Named node `node`'s place among its parent's named children that are no comment (0 for the first, and for the
    /// root): a place as T's shape numbers its nodes, which leaves comments out.
    pub fn place_past_comments<T: Tape + ?Sized>(&self, t: &T, node: u32) -> u32 {
        aux_index::place_past_comments(t, &self.aux, node)
    }
    /// `parent`'s named child `i`, or `None`.
    pub fn child<T: Tape + ?Sized>(&self, t: &T, parent: u32, i: u32) -> Option<u32> {
        aux_index::child(t, &self.aux, parent, i)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aux_index::Sections;
    use crate::aux_index::sample;

    /// The facade answers as the document says, from an index with the sections it needs and from one with every
    /// section; one without a section it needs is refused.
    #[test]
    fn a_documents_index_answers_as_the_document_says() {
        let d = sample::Doc::new();
        let named = sample::named();
        let built = aux_index::build(&d, &d.source, 0, &sample::codes(), Sections::of(&NEEDS)).unwrap();
        let full = aux_index::build(&d, &d.source, 0, &sample::codes(), Sections::ALL).unwrap();
        let partial = aux_index::build(&d, &d.source, 0, &sample::codes(), Sections::of(&[Kind::Counts])).unwrap();
        assert!(DocIndex::read(&partial).is_err());
        let is_named = |c: u32| (named[(c / 64) as usize] >> (c % 64)) & 1 != 0;
        for b in [&built, &full] {
            let x = DocIndex::read(b).unwrap();
            let mut by = std::collections::BTreeMap::<u32, Vec<u32>>::new();
            (0..d.len() as u32).for_each(|i| by.entry(d.code(i as usize)).or_default().push(i));
            assert_eq!(x.counts().collect::<Vec<_>>(), by.iter().map(|(c, v)| (*c, v.len() as u32)).collect::<Vec<_>>());
            assert_eq!(x.distinct() as usize, by.len());
            let mut listed = 0;
            for c in 0..70 {
                assert_eq!(x.holds(c), by.contains_key(&c));
                if let Some(nodes) = x.listed(c) {
                    assert_eq!(nodes.collect::<Vec<_>>(), by.get(&c).cloned().unwrap_or_default(), "code {c}");
                    listed += 1;
                }
            }
            assert!(listed > 0);
            assert!(!x.named_all_rooted(), "the sample has named nodes under unnamed ones");
            // Text: every leaf's, and text across leaves, and text the document lacks.
            for i in [3usize, 40, 200] {
                let t = &d.source[d.start(i) as usize..d.end(i) as usize];
                assert!(x.may_have_text(t, &d.source));
            }
            let across = &d.source[d.start(5) as usize..d.end(7) as usize];
            assert!(x.may_have_text(across, &d.source));
            assert!(!x.may_have_text(b"no such text", &d.source));
            // Terms: a leaf's is its text's, the same for equal texts; no other node has one.
            let mut texts = std::collections::HashMap::<&[u8], u32>::new();
            for i in 0..d.len() {
                let leaf = crate::tape::children(&d, i).next().is_none();
                match x.term(i as u32) {
                    Some(t) => {
                        assert!(leaf && t < x.terms());
                        assert_eq!(*texts.entry(&d.source[d.start(i) as usize..d.end(i) as usize]).or_insert(t), t, "node {i}");
                    }
                    None => assert!(!leaf, "leaf {i}"),
                }
            }
            assert_eq!(texts.len() as u32, x.terms());
            // Places among named siblings.
            for p in 0..d.len() as u32 {
                let mut k = 0;
                for c in crate::tape::children(&d, p as usize) {
                    if is_named(d.code(c)) {
                        assert_eq!((x.place(&d, c as u32), x.child(&d, p, k)), (k, Some(c as u32)));
                        k += 1;
                    }
                }
                assert_eq!(x.child(&d, p, k), None);
            }
        }
    }

    #[test]
    fn text_needle_matches_memmem_across_lengths_and_prefix_collisions() {
        let mut hay = Vec::new();
        for _ in 0..8 {
            hay.extend_from_slice(&[b'a'; 40]);
            hay.push(b'b');
        }
        hay.extend_from_slice(b"hello_world_0123456789_abcdefghijklmnopqrstuvwxyz_TAIL!");
        let needles: &[&[u8]] = &[
            b"",
            b"!",
            b"z",
            b"ab",
            b"ba",
            b"zz",
            b"hello_world",
            b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaab",
            b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaac",
            b"hello_world_0123456789_abcdefghijklmnopqrstuvwxyz_TAIL!",
            b"hello_world_0123456789_abcdefghijklmnopqrstuvwxyz_MISS!",
        ];
        for &n in needles {
            let mut tn = TextNeedle::new(n);
            for off in [0usize, 1, 17, 64, hay.len().saturating_sub(10), hay.len()] {
                let slice = &hay[off.min(hay.len())..];
                assert_eq!(tn.find_in(slice), memchr::memmem::find(slice, n), "needle={n:?} off={off}");
            }
        }
    }
}
