//! A tape's auxiliary index (decision 0656): what the format does not hold yet, made once from a tape and its source, kept
//! beside the tape as its presence is, and read in place: by these reads in Rust, and by the same reads in UKL
//! (`<ukl/reads/aux_index.h>`, `<ukl/reads/aux_index_tape.h>`) on every device and on the CPU's vector path. A test
//! (`rerail-ukl-vec`'s `aux_index_tests`) holds every UKL read equal to these on every node, leaf, term and code.
//!
//! The auxiliary index is generic: each section covers its whole document, whatever the rules are. The rules choose which
//! sections a run needs (`Sections`), never which keys a section holds. Its sections:
//!
//! - **LEAVES**: which nodes are leaves, a bitmap per 256-node block, with the leaves before each block: a node's
//!   leaf rank and a rank's node.
//! - **NAMES**: one byte per leaf, its text's term in the document, the most frequent first (0156 §6's names level).
//!   255 is a prefix: the term is in the escapes, by leaf, a run for each 256 leaves.
//! - **VOCAB**: each term's 64-bit hash (`text_hash`) and where its first occurrence lies in the source (no text is
//!   copied), and the terms in hash order, for a lookup by a string.
//! - **SIBLINGS**: every 8th named child of a family (its 8th, 16th, ...), as (parent, node) in order: a child's
//!   place among its named siblings, and a parent's i-th named child, from one in at most 7 named steps of the tape
//!   (the tokens between stepped over). The places the engine reads are among named children.
//! - **COUNTS**: each code's count in the document, by code; and how many named nodes hang from a parent that is not
//!   (a projection of the named nodes leaves their subtrees out, so where none do it numbers every named node).
//! - **RARE**: the nodes of each rare code (at most one node in 256), by code, in preorder.
//! - **NAMED**: which of the language's codes are named (a bit a code), as the grammar says: the tape holds a code,
//!   not whether its node is named, and SIBLINGS and its reads count named children.
//! - **COMMENTS**: which of the language's codes are comments (a bit a code: a kind named `comment`, as the grammar
//!   names it), and for each SIBLINGS entry the comments among its family's named children before it: a place among
//!   the named children that are no comment (`place_past_comments`, T's shape's), read as a place is.
//!
//! The layout: a header, a directory of sections (kind, version, parameters, offset, length), then each section,
//! 16-byte aligned, starting with four u32s of its own. Every value lies at its own alignment; all are little-endian.
//! A reader finds a section by its kind, and an auxiliary index without it answers `None` (or `NONE`) for its reads; a newer
//! section's kind is skipped by a reader that does not know it. A section is a pure function of the tape, the source
//! and its version, so one can be added to an auxiliary index without the others made again.

use crate::tape::Tape;

pub use rerail_reads::aux::{AuxIndex, BLOCK, CHUNK, ENTRY, ESCAPE, HEADER, K, Kind, MAGIC, NONE, VERSION, text_hash};

/// The sections an auxiliary index is made with. NAMES and VOCAB are made together (a name is a term's number), and both
/// need LEAVES (a leaf's rank); SIBLINGS and COUNTS need NAMED (by which they count); COMMENTS needs SIBLINGS (whose
/// entries it counts at).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sections(u32);

impl Sections {
    pub const NONE: Sections = Sections(0);
    pub const ALL: Sections = Sections((1 << 9) - 2);
    pub fn of(kinds: &[Kind]) -> Sections {
        Sections(kinds.iter().fold(0, |m, k| m | 1 << *k as u32))
    }
    pub fn has(self, k: Kind) -> bool {
        self.0 & (1 << k as u32) != 0
    }
    /// With what each section needs.
    fn closed(self) -> Sections {
        let mut s = self;
        if s.has(Kind::Comments) {
            s = Sections(s.0 | Sections::of(&[Kind::Siblings]).0);
        }
        if s.has(Kind::Names) || s.has(Kind::Vocab) {
            s = Sections(s.0 | Sections::of(&[Kind::Leaves, Kind::Names, Kind::Vocab]).0);
        }
        if s.has(Kind::Siblings) || s.has(Kind::Counts) {
            s = Sections(s.0 | Sections::of(&[Kind::Named]).0);
        }
        s
    }
}

// ---- the writer ------------------------------------------------------------------------------------------

/// The bytes of an auxiliary index of `t` (over `source`, the document's), with `want`'s sections (and those they need).
/// `digest` is the tape's content id, as the store keys it, kept in the header so an auxiliary index is matched to its tape.
/// `codes`: the language's named codes and comment codes (`CodeSets`), which NAMED and COMMENTS hold and SIBLINGS and
/// COMMENTS count by.
/// A test's oracle only: an engine's tape's index is laid from its writer's record (`build_from`, decision 0703), the
/// tape never read back for it.
#[cfg(any(test, feature = "test-hooks"))]
pub fn build<T: Tape + ?Sized>(t: &T, source: &[u8], digest: u64, codes: &CodeSets, want: Sections) -> Result<Vec<u8>, String> {
    let n = t.len();
    if n >= NONE as usize || source.len() >= NONE as usize {
        return Err(format!("a document of {n} nodes and {} bytes: past an auxiliary index's u32s", source.len()));
    }
    let mut nodes = Nodes::default();
    for i in 0..n {
        let (code, end) = t.code_and_end(i);
        let (start, stop) = if end == i + 1 { t.span(i) } else { (0, 0) };
        nodes.push(code, end as u32, start as u32, stop as u32);
    }
    build_from(&nodes, source, digest, codes, want)
}

/// A document's nodes as an auxiliary index is laid from them (`build_from`), in preorder: each one's code, the id
/// just past its subtree, and a leaf's start and end (an inner node's are not read). A format 16 writer keeps them as
/// its ops are given the nodes (`f16::Writer`), so the index of a tape it writes is laid with no read of the tape;
/// `build` reads them off a tape.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Nodes {
    pub code: Vec<u32>,
    pub end: Vec<u32>,
    pub start: Vec<u32>,
    pub stop: Vec<u32>,
}

impl Nodes {
    /// The nodes.
    pub fn len(&self) -> usize {
        self.code.len()
    }
    pub fn is_empty(&self) -> bool {
        self.code.is_empty()
    }
    /// The next node.
    pub fn push(&mut self, code: u32, end: u32, start: u32, stop: u32) {
        self.code.push(code);
        self.end.push(end);
        self.start.push(start);
        self.stop.push(stop);
    }
    /// Room for `n` more nodes.
    pub fn reserve(&mut self, n: usize) {
        self.code.reserve(n);
        self.end.reserve(n);
        self.start.reserve(n);
        self.stop.reserve(n);
    }
    /// No nodes, the room kept.
    pub fn clear(&mut self) {
        self.code.clear();
        self.end.clear();
        self.start.clear();
        self.stop.clear();
    }
}

/// `build` of the nodes `nodes` (`Nodes`): the same bytes as of a tape that holds them.
pub fn build_from(nodes: &Nodes, source: &[u8], digest: u64, codes: &CodeSets, want: Sections) -> Result<Vec<u8>, String> {
    let named: &[u64] = &codes.named;
    let n = nodes.len();
    if n >= NONE as usize || source.len() >= NONE as usize {
        return Err(format!("a document of {n} nodes and {} bytes: past an auxiliary index's u32s", source.len()));
    }
    let want = want.closed();
    let blocks = n.div_ceil(BLOCK as usize);
    let (code, end) = (&nodes.code, &nodes.end);
    let subtree_end = |i: usize| end[i] as usize;
    let is_named = |i: usize| bit(named, code[i]);
    let leaves: Vec<u32> = (0..n).filter(|&i| subtree_end(i) == i + 1).map(|i| i as u32).collect();
    let mut count = vec![0u32; code.iter().max().map_or(0, |&c| c as usize + 1)];
    code.iter().for_each(|&c| count[c as usize] += 1);
    // The codes of the document's nodes, ascending, with their counts.
    let counted = || count.iter().enumerate().filter(|&(_, &x)| x > 0).map(|(c, &x)| (c as u32, x));
    let mut sections: Vec<(Kind, u32, Vec<u8>)> = Vec::new();
    let mut terms_count = 0u32;
    if want.has(Kind::Leaves) {
        let mut s = head([blocks as u32, (16 + blocks * 32) as u32, 0, 0]);
        let mut words = vec![[0u64; 4]; blocks];
        for &i in &leaves {
            let i = i as usize;
            words[i / BLOCK as usize][(i % 256) / 64] |= 1 << (i % 64);
        }
        let mut bases = Vec::with_capacity(blocks + 1);
        let mut before = 0u32;
        for w in &words {
            bases.push(before);
            before += w.iter().map(|x| x.count_ones()).sum::<u32>();
            w.iter().for_each(|x| s.extend_from_slice(&x.to_le_bytes()));
        }
        bases.push(before);
        bases.iter().for_each(|x| s.extend_from_slice(&x.to_le_bytes()));
        sections.push((Kind::Leaves, 0, s));
    }
    if want.has(Kind::Names) {
        // Each leaf's text, by its first occurrence; then numbered by count, the most frequent first (ties by first).
        let mut first: rustc_hash::FxHashMap<&[u8], u32> = rustc_hash::FxHashMap::default();
        let mut terms: Vec<(u32, u32, u32)> = Vec::new(); // (count, start, len) by first occurrence
        let mut of_leaf = Vec::with_capacity(leaves.len());
        for &i in &leaves {
            let (s, e) = (nodes.start[i as usize] as usize, nodes.stop[i as usize] as usize);
            let text = source.get(s..e).ok_or_else(|| format!("leaf {i}'s span {s}..{e} past the source's {} bytes", source.len()))?;
            let k = *first.entry(text).or_insert_with(|| {
                terms.push((0, s as u32, (e - s) as u32));
                terms.len() as u32 - 1
            });
            terms[k as usize].0 += 1;
            of_leaf.push(k);
        }
        let mut order: Vec<u32> = (0..terms.len() as u32).collect();
        // Keys end in the term's own number, so no two are equal: unstable sorts give the stable order.
        order.sort_unstable_by_key(|&k| (std::cmp::Reverse(terms[k as usize].0), k));
        let mut number = vec![0u32; terms.len()];
        order.iter().enumerate().for_each(|(r, &k)| number[k as usize] = r as u32);
        terms_count = terms.len() as u32;
        // NAMES.
        let chunks = leaves.len().div_ceil(CHUNK as usize);
        let bases_at = 16 + leaves.len().next_multiple_of(4);
        let escapes_at = bases_at + 4 * (chunks + 1);
        let escaped: Vec<(u32, u32)> =
            of_leaf.iter().enumerate().map(|(l, &k)| (l as u32, number[k as usize])).filter(|&(_, x)| x >= u32::from(ESCAPE)).collect();
        let mut s = head([chunks as u32, bases_at as u32, escapes_at as u32, escaped.len() as u32]);
        s.extend(of_leaf.iter().map(|&k| number[k as usize].min(u32::from(ESCAPE)) as u8));
        s.resize(bases_at, 0);
        for c in 0..=chunks {
            let x = escaped.partition_point(|&(l, _)| l < c as u32 * CHUNK);
            s.extend_from_slice(&(x as u32).to_le_bytes());
        }
        escaped.iter().for_each(|&(l, x)| {
            s.extend_from_slice(&l.to_le_bytes());
            s.extend_from_slice(&x.to_le_bytes());
        });
        sections.push((Kind::Names, 0, s));
        // VOCAB.
        let hashes: Vec<u64> = order.iter().map(|&k| text_hash(&source[terms[k as usize].1 as usize..][..terms[k as usize].2 as usize])).collect();
        let by_hash_at = 16 + 16 * order.len();
        let mut s = head([order.len() as u32, 16, by_hash_at as u32, 0]);
        for (r, &k) in order.iter().enumerate() {
            s.extend_from_slice(&hashes[r].to_le_bytes());
            s.extend_from_slice(&terms[k as usize].1.to_le_bytes());
            s.extend_from_slice(&terms[k as usize].2.to_le_bytes());
        }
        let mut by_hash: Vec<u32> = (0..order.len() as u32).collect();
        by_hash.sort_unstable_by_key(|&r| (hashes[r as usize], r));
        by_hash.iter().for_each(|r| s.extend_from_slice(&r.to_le_bytes()));
        sections.push((Kind::Vocab, 0, s));
    }
    // SIBLINGS' entries, and before each the comments among its family's named children (COMMENTS).
    let mut pairs = Vec::new();
    let mut comments_before = Vec::new();
    if want.has(Kind::Siblings) {
        for p in 0..n {
            let end = subtree_end(p);
            let (mut c, mut k, mut q) = (p + 1, 0u32, 0u32);
            while c < end {
                if is_named(c) {
                    if k > 0 && k % K == 0 {
                        pairs.push((p as u32, c as u32));
                        comments_before.push(q);
                    }
                    k += 1;
                    q += u32::from(bit(&codes.comments, code[c]));
                }
                c = subtree_end(c);
            }
        }
        let mut s = head([pairs.len() as u32, 0, 0, 0]);
        pairs.iter().for_each(|&(p, c)| {
            s.extend_from_slice(&p.to_le_bytes());
            s.extend_from_slice(&c.to_le_bytes());
        });
        sections.push((Kind::Siblings, 0, s));
    }
    if want.has(Kind::Counts) {
        // The named nodes under a parent that is not: a projection of the named leaves their subtrees out.
        let named_children = |p: usize| {
            let (mut c, mut k) = (p + 1, 0u32);
            while c < subtree_end(p) {
                k += u32::from(is_named(c));
                c = subtree_end(c);
            }
            k
        };
        let strays = (0..n).filter(|&p| !is_named(p)).map(named_children).sum();
        let mut s = head([counted().count() as u32, strays, 0, 0]);
        counted().for_each(|(c, x)| {
            s.extend_from_slice(&c.to_le_bytes());
            s.extend_from_slice(&x.to_le_bytes());
        });
        sections.push((Kind::Counts, 0, s));
    }
    if want.has(Kind::Rare) {
        let limit = rare_limit(n);
        let rare: Vec<(u32, u32)> = counted().filter(|&(_, x)| x <= limit).collect();
        // Each rare code's next slot among the nodes; `NONE` a code that is not rare.
        let mut at = vec![NONE; count.len()];
        let mut start = 0u32;
        for &(c, x) in &rare {
            at[c as usize] = start;
            start += x;
        }
        let mut nodes = vec![0u32; start as usize];
        for (i, &c) in code.iter().enumerate() {
            let a = &mut at[c as usize];
            if *a != NONE {
                nodes[*a as usize] = i as u32;
                *a += 1;
            }
        }
        let nodes_at = 16 + 8 * (rare.len() + 1);
        let mut s = head([rare.len() as u32, limit, nodes_at as u32, 0]);
        let mut start = 0u32;
        for &(c, x) in &rare {
            s.extend_from_slice(&c.to_le_bytes());
            s.extend_from_slice(&start.to_le_bytes());
            start += x;
        }
        s.extend_from_slice(&NONE.to_le_bytes());
        s.extend_from_slice(&start.to_le_bytes());
        nodes.iter().for_each(|x| s.extend_from_slice(&x.to_le_bytes()));
        sections.push((Kind::Rare, limit, s));
    }
    if want.has(Kind::Named) {
        let mut s = head([named.len() as u32, 0, 0, 0]);
        named.iter().for_each(|w| s.extend_from_slice(&w.to_le_bytes()));
        sections.push((Kind::Named, 0, s));
    }
    if want.has(Kind::Comments) {
        let words = codes.comments.len();
        let mut s = head([words as u32, comments_before.len() as u32, (16 + 8 * words) as u32, 0]);
        codes.comments.iter().for_each(|w| s.extend_from_slice(&w.to_le_bytes()));
        comments_before.iter().for_each(|q| s.extend_from_slice(&q.to_le_bytes()));
        sections.push((Kind::Comments, 0, s));
    }
    // The header, the directory, the sections.
    let mut out = Vec::new();
    out.extend_from_slice(&MAGIC.to_le_bytes());
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&(sections.len() as u16).to_le_bytes());
    out.extend_from_slice(&(n as u32).to_le_bytes());
    out.extend_from_slice(&(leaves.len() as u32).to_le_bytes());
    out.extend_from_slice(&(blocks as u32).to_le_bytes());
    out.extend_from_slice(&terms_count.to_le_bytes());
    out.extend_from_slice(&digest.to_le_bytes());
    let mut at = (HEADER + ENTRY * sections.len()).next_multiple_of(16);
    for (k, params, s) in &sections {
        out.extend_from_slice(&(*k as u16).to_le_bytes());
        out.extend_from_slice(&k.version().to_le_bytes());
        out.extend_from_slice(&params.to_le_bytes());
        out.extend_from_slice(&(at as u32).to_le_bytes());
        out.extend_from_slice(&(s.len() as u32).to_le_bytes());
        at = (at + s.len()).next_multiple_of(16);
    }
    for (_, _, s) in &sections {
        out.resize(out.len().next_multiple_of(16), 0);
        out.extend_from_slice(s);
    }
    out.resize(out.len().next_multiple_of(16), 0);
    Ok(out)
}

/// The most nodes a rare code has in a document of `n` nodes.
pub fn rare_limit(n: usize) -> u32 {
    (n as u32 / 256).max(1)
}

/// Bit `code` of `words` (0 past them).
fn bit(words: &[u64], code: u32) -> bool {
    words.get((code / 64) as usize).is_some_and(|w| (w >> (code % 64)) & 1 != 0)
}

/// The code sets an index is built with (`build`): the language's named codes (NAMED) and its comments (COMMENTS), a
/// bit a code (`named_codes`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CodeSets {
    pub named: Vec<u64>,
    pub comments: Vec<u64>,
}

/// The named codes of a code table whose entry `c` is named where `named(c)`: a bit a code, as `build` takes them.
pub fn named_codes(codes: usize, named: impl Fn(u32) -> bool) -> Vec<u64> {
    let mut w = vec![0u64; codes.div_ceil(64)];
    (0..codes as u32).filter(|&c| named(c)).for_each(|c| w[(c / 64) as usize] |= 1 << (c % 64));
    w
}

fn head(w: [u32; 4]) -> Vec<u8> {
    w.iter().flat_map(|x| x.to_le_bytes()).collect()
}

/// `node`'s place among its named siblings: the named children of its parent before it (0 for the first, and for
/// the root). From the last every-K-th named sibling at or before it, the tape's siblings stepped to it, at most K - 1
/// named ones and the tokens between. `ukl_aux_place` is the same in UKL.
pub fn place<T: Tape + ?Sized>(t: &T, aux: &AuxIndex, node: u32) -> u32 {
    if let Some(p) = t.held_place(node as usize) {
        return p;
    }
    let Some(p) = t.parent(node as usize) else { return 0 };
    let (k, from) = match aux.eighth_at_or_before(p as u32, node) {
        (_, NONE) => (0, p as u32 + 1),
        (k, e) => (k * K, e),
    };
    let (mut c, mut i) = (from as usize, k);
    let target = (node as usize).min(t.len());
    while c < target {
        i += u32::from(aux.named(t.code(c)));
        let next = t.subtree_end(c);
        if next <= c {
            break;
        }
        c = next;
    }
    i
}

/// `node`'s place among its named siblings that are no comment (T's shape's places, which number no comment): as
/// `place`, the comments before the every-K-th named sibling taken off, and the steps after it counting no comment.
/// `ukl_aux_place_past_comments` is the same in UKL.
pub fn place_past_comments<T: Tape + ?Sized>(t: &T, aux: &AuxIndex, node: u32) -> u32 {
    let Some(p) = t.parent(node as usize) else { return 0 };
    let (k, from) = match aux.eighth_past_comments(p as u32, node) {
        None => (0, p as u32 + 1),
        Some((k, e, q)) => (k * K - q, e),
    };
    let (mut c, mut i) = (from as usize, k);
    let target = (node as usize).min(t.len());
    while c < target {
        let code = t.code(c);
        i += u32::from(aux.named(code) && !aux.comment(code));
        let next = t.subtree_end(c);
        if next <= c {
            break;
        }
        c = next;
    }
    i
}

/// `parent`'s named child `i`, or `None`: from its every-K-th named child, the siblings stepped past at most K - 1
/// named ones. `ukl_aux_child` is the same in UKL.
pub fn child<T: Tape + ?Sized>(t: &T, aux: &AuxIndex, parent: u32, i: u32) -> Option<u32> {
    let end = t.subtree_end(parent as usize);
    let mut c = if i < K { parent as usize + 1 } else { aux.eighth(parent, i / K) as usize };
    if c == NONE as usize {
        return None;
    }
    let mut left = i % K;
    while c < end {
        if aux.named(t.code(c)) {
            if left == 0 {
                return Some(c as u32);
            }
            left -= 1;
        }
        c = t.subtree_end(c);
    }
    None
}

/// A document for the auxiliary index's tests, here and in the UKL reads' (`rerail-ukl-vec`): nodes `(code, start, end,
/// subtree end)` in preorder over its source. Families of every width (to 300 children, so SIBLINGS has entries,
/// nested), leaves named from a vocabulary of 700 identifiers at Zipf-like frequencies (so some escape), and rare
/// and common codes.
#[cfg(any(test, feature = "test-hooks"))]
pub mod sample {
    use crate::tape::{CodeTable, Entry, Tape};

    pub struct Doc {
        pub nodes: Vec<(u32, u64, u64, usize)>,
        pub source: Vec<u8>,
        pub table: CodeTable,
    }

    impl Doc {
        fn empty() -> Doc {
            let entries: Vec<Entry> = (0..64u16).map(|k| Entry { kind: k, field: 0, flags: 0, alias: None, classes: Vec::new() }).collect();
            Doc { nodes: Vec::new(), source: Vec::new(), table: CodeTable::new(entries) }
        }

        /// The reader fuzzer's input language. Uppercase bytes open a node, ')' closes it,
        /// whitespace leaves a gap and any other byte makes a leaf.
        pub fn from_shape(input: &[u8]) -> Doc {
            let mut d = Self::empty();
            d.source = input.to_vec();
            d.nodes.push((0, 0, input.len() as u64, 0));
            let mut open = vec![0usize];
            for (i, &byte) in input.iter().enumerate() {
                if byte == b')' {
                    if open.len() > 1 {
                        let k = open.pop().unwrap();
                        d.nodes[k].2 = (i + 1) as u64;
                        d.nodes[k].3 = d.nodes.len();
                    }
                } else if !byte.is_ascii_whitespace() {
                    let k = d.nodes.len();
                    d.nodes.push((1 + u32::from(byte) % 63, i as u64, (i + 1) as u64, k + 1));
                    if byte.is_ascii_uppercase() { open.push(k); }
                }
            }
            for k in open {
                d.nodes[k].2 = input.len() as u64;
                d.nodes[k].3 = d.nodes.len();
            }
            d
        }

        /// Replay a libFuzzer tape corpus through device and vector readers.
        pub fn fuzz_corpus() -> Option<Vec<Doc>> {
            let dir = std::env::var_os("RERAIL_FUZZ_TAPE_CORPUS")?;
            let mut paths: Vec<_> = std::fs::read_dir(dir).unwrap()
                .map(|entry| entry.unwrap().path()).filter(|p| p.is_file()).collect();
            paths.sort();
            assert!(!paths.is_empty(), "empty tape corpus");
            Some(paths.iter().map(|p| Self::from_shape(&std::fs::read(p).unwrap())).collect())
        }

        /// A valid preorder tree for reader parity. Sizes include partial groups, whole groups
        /// and adjacent compressed blocks. Whitespace gaps exercise the span side lists.
        pub fn generated(seed: u32, nodes: usize) -> Doc {
            assert!(nodes > 0);
            let mut state = seed.wrapping_mul(0x9e3779b9) | 1;
            let mut draw = || {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                state
            };
            let mut d = Self::empty();
            let mut open = vec![d.open(0)];
            for _ in 1..nodes {
                let choice = draw();
                if choice % 17 == 0 {
                    d.source.resize(d.source.len() + (draw() % 512) as usize, b' ');
                }
                if open.len() < 12 && choice % 5 == 0 {
                    open.push(d.open(draw() % 8));
                } else {
                    d.leaf(&mut draw);
                    while open.len() > 1 && draw() % 3 == 0 {
                        d.close(open.pop().unwrap());
                    }
                }
            }
            while let Some(parent) = open.pop() { d.close(parent); }
            d
        }

        pub fn new() -> Doc {
            let mut d = Self::empty();
            let mut x = 0x2545_F491u32;
            let mut rnd = move || {
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                x
            };
            let at = d.open(0);
            for f in 0..60u32 {
                let width = [1, 3, 7, 8, 9, 15, 16, 17, 40, 300][(f % 10) as usize];
                let fam = d.open(1 + f % 5);
                for c in 0..width {
                    if c % 23 == 5 {
                        let inner = d.open(6 + c % 3);
                        for _ in 0..(c % 11) {
                            d.leaf(&mut rnd);
                        }
                        d.close(inner);
                    } else {
                        d.leaf(&mut rnd);
                    }
                }
                d.close(fam);
            }
            d.close(at);
            d
        }
        fn open(&mut self, code: u32) -> usize {
            self.nodes.push((code, self.source.len() as u64, 0, 0));
            self.nodes.len() - 1
        }
        fn close(&mut self, i: usize) {
            self.nodes[i].2 = self.source.len() as u64;
            self.nodes[i].3 = self.nodes.len();
            self.source.push(b'\n');
        }
        fn leaf(&mut self, rnd: &mut impl FnMut() -> u32) {
            // A term from 700, the low ones far more often; its code by the term (some codes rare).
            let r = rnd();
            let term = if r.is_multiple_of(4) { (r >> 8) % 700 } else { (r >> 8) % 40 };
            let code = if term % 97 == 3 { 40 + term % 7 } else { 10 + term % 20 };
            let start = self.source.len() as u64;
            let name = format!("n{}_{}", term, "x".repeat((term % 13) as usize));
            self.source.extend_from_slice(name.as_bytes());
            self.nodes.push((code, start, self.source.len() as u64, self.nodes.len() + 1));
            self.source.push(b' ');
        }
    }

    /// The sample's named codes: all but those `c % 5 == 2` (leaves among them, so families hold tokens a place
    /// steps over, and inner nodes too).
    pub fn named() -> Vec<u64> {
        super::named_codes(64, |c| c % 5 != 2)
    }
    /// The sample's code sets: its named codes, and as comments the named ones `c % 7 == 4` (leaves among them).
    pub fn codes() -> super::CodeSets {
        super::CodeSets { named: named(), comments: super::named_codes(64, |c| c % 5 != 2 && c % 7 == 4) }
    }
    /// `codes` as a tape numbers the codes (`number[c]`, the language's number of the sample's code `c`).
    pub fn renumbered(codes: &super::CodeSets, number: &[u32]) -> super::CodeSets {
        let n = number.iter().max().map_or(0, |&m| m as usize + 1);
        let by = |w: &[u64]| super::named_codes(n, |x| number.iter().position(|&y| y == x).is_some_and(|c| super::bit(w, c as u32)));
        super::CodeSets { named: by(&codes.named), comments: by(&codes.comments) }
    }

    impl Default for Doc {
        fn default() -> Self {
            Doc::new()
        }
    }

    impl Tape for Doc {
        fn len(&self) -> usize {
            self.nodes.len()
        }
        fn table(&self) -> &CodeTable {
            &self.table
        }
        fn code(&self, i: usize) -> u32 {
            self.nodes[i].0
        }
        fn subtree_end(&self, i: usize) -> usize {
            self.nodes[i].3
        }
        fn parent(&self, i: usize) -> Option<usize> {
            (0..i).rev().find(|&p| self.nodes[p].3 > i)
        }
        fn start(&self, i: usize) -> u64 {
            self.nodes[i].1
        }
        fn end(&self, i: usize) -> u64 {
            self.nodes[i].2
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every read answers as the document says: each node's leaf rank and back, each leaf's term and its text, each
    /// term found by its text and its leaves, each node's place and each parent's children, each code's count and
    /// its rare nodes.
    #[test]
    fn the_aux_index_reads_every_node_as_the_document_says() {
        let d = sample::Doc::new();
        let b = build(&d, &d.source, 7, &sample::codes(), Sections::ALL).unwrap();
        let aux = AuxIndex::read(&b).unwrap();
        assert_eq!((aux.nodes() as usize, aux.digest()), (d.len(), 7));
        assert!(Kind::ALL.iter().all(|&k| aux.has(k)));
        let mut rank = 0;
        let mut seen: std::collections::HashMap<&[u8], u32> = std::collections::HashMap::new();
        let mut per_term: std::collections::HashMap<u32, Vec<u32>> = std::collections::HashMap::new();
        for i in 0..d.len() as u32 {
            if d.subtree_end(i as usize) == i as usize + 1 {
                assert_eq!(aux.leaf_rank(i), rank, "node {i}'s rank");
                assert_eq!(aux.leaf_node(rank), i, "leaf {rank}'s node");
                let text = &d.source[d.start(i as usize) as usize..d.end(i as usize) as usize];
                let t = aux.term_of_node(i);
                assert_eq!(aux.term_text(t, &d.source), Some(text), "node {i}'s term");
                assert_eq!(*seen.entry(text).or_insert(t), t, "one term a text");
                per_term.entry(t).or_default().push(i);
                rank += 1;
            } else {
                assert_eq!((aux.leaf_rank(i), aux.term_of_node(i)), (NONE, NONE), "inner node {i}");
            }
        }
        assert_eq!(aux.leaves(), rank);
        assert!(aux.terms() > 300 && aux.terms() as usize == seen.len(), "{} terms: some escape", aux.terms());
        // Most frequent first.
        let counts: Vec<usize> = (0..aux.terms()).map(|t| per_term[&t].len()).collect();
        assert!(counts.windows(2).all(|w| w[0] >= w[1]), "terms by frequency");
        for (&text, &t) in &seen {
            assert_eq!(aux.term_of_text(text, &d.source), t);
            assert_eq!(aux.term_by_hash(text_hash(text)), t);
            assert_eq!(aux.nodes_with_term(t).collect::<Vec<_>>(), per_term[&t], "term {t}'s nodes");
        }
        assert_eq!(aux.term_of_text(b"absent", &d.source), NONE);
        // Places and children, among the named: a token's place is the named siblings before it.
        let named = sample::named();
        let (mut wide, mut tokens) = (0, 0);
        for p in 0..d.len() as u32 {
            let mut c = p as usize + 1;
            let mut k = 0;
            while c < d.subtree_end(p as usize) {
                assert_eq!(place(&d, &aux, c as u32), k, "node {c}'s place");
                if bit(&named, d.code(c)) {
                    assert_eq!(child(&d, &aux, p, k), Some(c as u32), "{p}'s child {k}");
                    k += 1;
                } else {
                    tokens += 1;
                }
                c = d.subtree_end(c);
            }
            assert_eq!(child(&d, &aux, p, k), None, "{p} has {k} named children");
            wide += usize::from(k > 200);
        }
        assert!(wide > 0 && tokens > 100, "{wide} wide families, {tokens} tokens");
        assert_eq!(place(&d, &aux, 0), 0);
        // Places among the named children that are no comment (T's shape's): every node, comments past eighths too.
        let codes = sample::codes();
        let mut past = 0;
        for p in 0..d.len() {
            let mut k = 0;
            for c in crate::tape::children(&d, p) {
                assert_eq!(place_past_comments(&d, &aux, c as u32), k, "node {c}'s place past comments");
                let code = d.code(c);
                assert_eq!(aux.comment(code), bit(&codes.comments, code));
                if bit(&named, code) && !bit(&codes.comments, code) {
                    k += 1;
                } else if bit(&codes.comments, code) && k >= 2 * K {
                    past += 1;
                }
            }
        }
        assert!(past > 10, "comments after an eighth: {past}");
        assert_eq!(place_past_comments(&d, &aux, 0), 0);
        assert!((0..64).all(|c| aux.named(c) == bit(&named, c)));
        // Counts and rare codes.
        let mut by_code = std::collections::BTreeMap::<u32, Vec<u32>>::new();
        (0..d.len() as u32).for_each(|i| by_code.entry(d.code(i as usize)).or_default().push(i));
        assert_eq!(aux.counts().collect::<Vec<_>>(), by_code.iter().map(|(c, v)| (*c, v.len() as u32)).collect::<Vec<_>>());
        let strays = (1..d.len()).filter(|&i| bit(&named, d.code(i)) && !bit(&named, d.code(d.parent(i).unwrap()))).count() as u32;
        assert!(strays > 0 && aux.strays() == strays, "{} strays, want {strays}", aux.strays());
        let limit = rare_limit(d.len());
        let mut rare = 0;
        for c in 0..64 {
            let want = by_code.get(&c).cloned().unwrap_or_default();
            match aux.rare(c) {
                Some(it) => {
                    assert!(want.len() as u32 <= limit);
                    assert_eq!(it.collect::<Vec<_>>(), want, "code {c}'s rare nodes");
                    rare += usize::from(!want.is_empty());
                }
                None => assert!(want.len() as u32 > limit, "code {c} of {} nodes is rare", want.len()),
            }
        }
        assert!(rare > 0);
    }

    /// An auxiliary index of a format 16 tape is the same bytes as one of the document it was written from: the auxiliary index is a
    /// function of what the tape reads, whatever the tape's format.
    #[test]
    fn a_format_16_tapes_aux_index_is_its_documents() {
        let d = sample::Doc::new();
        let lang = crate::f16::Lang::new(d.table.clone(), [1, 1, 1], 1).unwrap();
        let number: Vec<u32> = crate::f16::numbers(&lang, &d.table).unwrap();
        let Ok(crate::f16::Written::F16(t)) = crate::f16::write_from(&lang, &d, &number, &d.source, crate::newlines::Terminators::Lf, 0, false) else { panic!("format 16") };
        let r = t.reader(&lang).unwrap();
        // The tape's codes are the language's numbers: the same where the table is in order.
        assert!((0..d.len()).all(|i| r.code(i) == number[d.code(i) as usize]));
        let identity = number.iter().enumerate().all(|(k, &x)| k as u32 == x);
        // The code sets, as the tape numbers them.
        let named = sample::codes();
        let named_r = sample::renumbered(&named, &number);
        let (a, b) = (build(&d, &d.source, 1, &named, Sections::ALL).unwrap(), build(&r, &d.source, 1, &named_r, Sections::ALL).unwrap());
        if identity {
            assert_eq!(a, b);
        } else {
            let only = Sections::of(&[Kind::Leaves, Kind::Names, Kind::Vocab]);
            assert_eq!(build(&d, &d.source, 1, &named, only).unwrap(), build(&r, &d.source, 1, &named_r, only).unwrap());
            let (a, b) = (AuxIndex::read(&a).unwrap(), AuxIndex::read(&b).unwrap());
            assert!((0..d.len() as u32).all(|p| (1..40).all(|k| a.eighth(p, k) == b.eighth(p, k))), "the same every-8th named children");
        }
    }

    /// Decision 0656 step 3: a tape's auxiliary index is laid in its home after its presence, and a home read back
    /// (format 16 and 16z) holds the same tape, the same presence and the same auxiliary index, read in place. One
    /// is laid once, after a presence; a home whose index does not read is refused.
    #[test]
    fn a_tapes_home_holds_its_aux_index_after_its_presence() {
        use crate::f16::{Tape16, Tape16Z, Written};
        let d = sample::Doc::new();
        let lang = crate::f16::Lang::new(d.table.clone(), [1, 1, 1], 1).unwrap();
        let number: Vec<u32> = crate::f16::numbers(&lang, &d.table).unwrap();
        for z in [false, true] {
            let mut w = crate::f16::write_from_present(&lang, &d, &number, &d.source, crate::newlines::Terminators::Lf, 0, z).unwrap();
            let (tape, presence) = (match &w { Written::F16(t) => t.as_bytes().to_vec(), Written::F16Z(t) => t.as_bytes().to_vec(), Written::F17(_) => unreachable!("17 was not asked for") }, w.presence_bytes().unwrap().to_vec());
            assert!(w.aux_bytes().is_none());
            let aux = build(&d, &d.source, 7, &sample::codes(), Sections::ALL).unwrap();
            w.lay_aux(&aux).unwrap();
            assert!(w.lay_aux(&aux).is_err(), "laid once");
            let home = w.extent().to_vec();
            // A tape's bytes, its presence and its auxiliary index, as read back from its home.
            type Parts = (Vec<u8>, Vec<u8>, Option<Vec<u8>>);
            type Held = Box<dyn Fn(&[u8]) -> Result<Parts, String>>;
            let held: Held = if z {
                Box::new(|b| Tape16Z::from_bytes(crate::Vector::from(b)).map(|t| (t.as_bytes().to_vec(), t.presence_bytes().unwrap().to_vec(), t.aux_bytes().map(<[u8]>::to_vec))))
            } else {
                Box::new(|b| Tape16::from_bytes(crate::Vector::from(b)).map(|t| (t.as_bytes().to_vec(), t.presence_bytes().unwrap().to_vec(), t.aux_bytes().map(<[u8]>::to_vec))))
            };
            let (t, p, a) = held(&home).unwrap();
            assert_eq!(t, tape, "z {z}: the tape");
            assert_eq!(p[..presence.len()], presence[..], "z {z}: the presence");
            assert!(p[presence.len()..].iter().all(|&b| b == 0) && p.len() - presence.len() < 16 && p.len() % 16 == 0);
            assert_eq!(a.as_deref(), Some(&aux[..]), "z {z}: the auxiliary index");
            // The presence alone reads as before; a broken index is refused.
            let at = home.len() - aux.len();
            assert!(held(&home[..at - (p.len() - presence.len())]).is_ok());
            let mut bad = home.clone();
            bad[at] ^= 1;
            assert!(held(&bad).is_err(), "z {z}: a home whose index does not read");
        }
    }

    /// Decision 0656 step 4: the CLIF read of a place (`tape_place`, which the views' reads call, through the JIT here)
    /// is `place`, every node of a format 16 home holding its auxiliary index; a tape without presence reads `NONE`.
    #[test]
    fn the_clif_read_of_a_place_is_the_rust_read() {
        let d = sample::Doc::new();
        let lang = crate::f16::Lang::new(d.table.clone(), [1, 1, 1], 1).unwrap();
        let number: Vec<u32> = crate::f16::numbers(&lang, &d.table).unwrap();
        let named_r = sample::renumbered(&sample::codes(), &number);
        let mut w = crate::f16::write_from_present(&lang, &d, &number, &d.source, crate::newlines::Terminators::Lf, 0, false).unwrap();
        let crate::f16::Written::F16(t) = &w else { panic!("format 16") };
        let aux = build(&t.reader(&lang).unwrap(), &d.source, 7, &named_r, Sections::ALL).unwrap();
        w.lay_aux(&aux).unwrap();
        let home = w.extent().to_vec();
        let t = crate::f16::Tape16::from_bytes(crate::Vector::from(&home[..])).unwrap();
        let r = t.reader(&lang).unwrap();
        let x = AuxIndex::read(t.aux_bytes().unwrap()).unwrap();
        let v = crate::f16::placement(&home).unwrap().view(&lang, 0).unwrap();
        let jit = rerail_clif::jit::Reads::new();
        let mut far = 0;
        for i in 0..r.len() {
            let want = place(&r, &x, i as u32);
            assert_eq!(jit.one("tape_place", &home, &v, std::ptr::null(), i), want, "node {i}'s place");
            far += usize::from(want >= 2 * K);
        }
        assert!(far > 100, "places past the every-8th: {far}");
        let bare = crate::f16::write_from(&lang, &d, &number, &d.source, crate::newlines::Terminators::Lf, 0, false).unwrap();
        let crate::f16::Written::F16(bare) = bare else { panic!("format 16") };
        let v = crate::f16::placement(bare.as_bytes()).unwrap().view(&lang, 0).unwrap();
        assert_eq!(jit.one("tape_place", bare.as_bytes(), &v, std::ptr::null(), 5), NONE, "no presence");
    }

    /// Sections are chosen: one made without others reads `NONE` for theirs; names bring their vocabulary and leaves.
    #[test]
    fn an_aux_index_without_a_section_answers_none_for_it() {
        let d = sample::Doc::new();
        let b = build(&d, &d.source, 0, &sample::codes(), Sections::of(&[Kind::Names])).unwrap();
        let aux = AuxIndex::read(&b).unwrap();
        assert!(aux.has(Kind::Leaves) && aux.has(Kind::Vocab) && !aux.has(Kind::Siblings) && !aux.has(Kind::Counts));
        assert_eq!((aux.eighth(0, 1), aux.count(10)), (NONE, NONE));
        assert!(aux.rare(40).is_none());
        let b = build(&d, &d.source, 0, &sample::codes(), Sections::of(&[Kind::Counts])).unwrap();
        let aux = AuxIndex::read(&b).unwrap();
        assert_eq!((aux.leaf_rank(1), aux.term_of_text(b"n0_", &d.source)), (NONE, NONE));
        assert!(AuxIndex::read(&b[..8]).is_err());
    }
}
