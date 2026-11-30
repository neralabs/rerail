//! Where a class runs (the "Drop-in Join Classes" design): the data its parts read and where its rows go, as the
//! kernel it replaces holds them. A class is generated once, generic over its site (`Site`); each site implements it
//! over its own form, read where it lies: the join program's (`ProgramSite`: a stage's relation in its block, its
//! hashed index, the class's rows into its consumer's table), and setfix's walk (its own `Site`, in `rerail_setfix`).

use crate::chunk::{CHUNK, Chunk};
use crate::parts::{Keys, Out, Pairs, emit_into, mix_lanes};
use rerail_blocks::relation::Relation;

/// The data a class's parts read and where its rows go, as one site holds them.
pub trait Site {
    /// A relation a step reads, as the site holds it.
    type Rel<'a>: Copy;
    /// An order of it by key columns (an index), as the site built it.
    type Order<'a>: Copy;
    /// Where its rows go.
    type Sink<'a>;
    /// A view a step reads (a view part's, `view::ViewSetup`), its reads where the view lies: the program's
    /// `StageReader`, the walk's own.
    type View<'a>: crate::view::ViewRead;
    /// The texts its text parts read and make (`text::TextSite`), as the site holds them.
    type Texts<'a>: crate::text::TextSite;
    /// A text test as the site makes it (`text::TextTester`).
    type Test<'a>: crate::text::TextTester;

    /// Its rows: those a scan reads are `0..len`.
    fn len(r: Self::Rel<'_>) -> usize;
    /// Its dead rows' bits, rows `64 k..64 k + 64` (0: none dead).
    fn dead(r: Self::Rel<'_>, k: usize) -> u64;
    /// Column `col`'s rows `from..from + out.len()`, where they lie.
    fn read_range(r: Self::Rel<'_>, col: usize, from: u32, out: &mut [i64]);
    /// Row `row`'s column `col`.
    fn get(r: Self::Rel<'_>, row: u32, col: usize) -> i64;
    /// Column `col` of each match's row (`(place, row)`, as `find` gives them) into `out`, as `get` reads each: a site
    /// that reads a batch of rows at once resolves where they lie once for them.
    #[inline(always)]
    fn gather(r: Self::Rel<'_>, rows: &[(u16, u32)], col: usize, out: &mut [i64]) {
        for (o, &(_, p)) in out.iter_mut().zip(rows) {
            *o = Self::get(r, p, col);
        }
    }
    /// The matches in `o` of each of `at`'s rows (a chunk's live rows' places), their keys' values `kv` (key by key,
    /// `CHUNK` a key) matched to the relation's columns `cols`: each `(its place, the match's row)` into `pairs`, in
    /// `at`'s order and each one's in the order's; only each one's first where `first`. Each time `pairs` is full it
    /// is given to `full`, which takes its matches (leaving it empty); the rest are in it after.
    #[allow(clippy::too_many_arguments, reason = "a probe's reads (relation, order, columns, keys, places) and its matches' room and taker, each passed where it lies")]
    fn find<F: FnMut(&mut Pairs)>(r: Self::Rel<'_>, o: Self::Order<'_>, cols: &[usize], kv: &Keys, at: &[u16], first: bool, pairs: &mut Pairs, full: &mut F);
    /// The chunk's live rows `at[..n]`, their slots `slots`, given to the sink in order.
    fn emit<const S: usize>(s: &Self::Sink<'_>, slots: &[usize], c: &Chunk<S>, at: &[u16], n: usize);
}

/// The join program's site: a stage's relation where its block holds it, its hashed index (`Relation::index_at`), and
/// the class's rows into its consumer's table (`Out`).
pub struct ProgramSite;

impl Site for ProgramSite {
    type Rel<'a> = &'a Relation;
    /// The relation's index, by its place among the relation's indexes.
    type Order<'a> = usize;
    type Sink<'a> = &'a Out;
    type View<'a> = rerail_ukl_rust::join_program::StageReader<'a>;
    type Texts<'a> = crate::text::ProgramTexts;
    type Test<'a> = rerail_ukl_rust::join_program::TextTest;

    #[inline(always)]
    fn len(r: &Relation) -> usize {
        r.rows.len() as usize
    }

    #[inline(always)]
    fn dead(r: &Relation, k: usize) -> u64 {
        r.own_dead().get(k).copied().unwrap_or(0)
    }

    #[inline(always)]
    fn read_range(r: &Relation, col: usize, from: u32, out: &mut [i64]) {
        r.rows.read_range(col, from, out)
    }

    #[inline(always)]
    fn get(r: &Relation, row: u32, col: usize) -> i64 {
        r.rows.get(row, col)
    }

    /// The program's probe of a hashed index (`rel_group`, decision 0325): each row's keys' hash (`mix_lanes`, the
    /// blocks' key hash), its bucket's bounds, then each of the bucket's rows whose key columns hold its keys, read
    /// where they lie. A pass over the rows a step, so no row's loads wait on another's.
    #[inline(always)]
    fn find<F: FnMut(&mut Pairs)>(r: &Relation, o: usize, cols: &[usize], kv: &Keys, at: &[u16], first: bool, pairs: &mut Pairs, full: &mut F) {
        let ix = r.index_at(o);
        let offs = ix.offs.as_slice();
        let n = at.len();
        if offs.is_empty() || n == 0 {
            return;
        }
        let rows = ix.rows.as_slice();
        let mut h = [rerail_blocks::SEED; CHUNK];
        for i in 0..cols.len() {
            mix_lanes(&mut h[..n], &kv.col(i)[..n]);
        }
        let mut span = [(0u32, 0u32); CHUNK];
        for (sp, &h) in span[..n].iter_mut().zip(&h[..n]) {
            let b = (h & ix.mask) as usize;
            *sp = (offs[b], offs[b + 1]);
        }
        for (j, (&p, &(lo, hi))) in at.iter().zip(&span[..n]).enumerate() {
            for q in lo..hi {
                let row = rows[q as usize];
                if cols.iter().enumerate().fold(true, |ok, (i, &c)| ok & (r.rows.get(row, c) == kv.get(i, j))) {
                    pairs.push((p, row));
                    if pairs.is_full() {
                        full(pairs);
                    }
                    if first {
                        break;
                    }
                }
            }
        }
    }

    #[inline(always)]
    fn emit<const S: usize>(s: &&Out, slots: &[usize], c: &Chunk<S>, at: &[u16], n: usize) {
        emit_into(s, slots, c, at, n)
    }
}
