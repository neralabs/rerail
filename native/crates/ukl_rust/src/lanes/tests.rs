//! Each four-lane read is the compiled scalar read (`rerail_clif::jit::Reads`), lane for lane, on every row of a
//! relation of many chunks: a frozen base, and a frozen delta over it with some of its rows dead, an 8-byte column and
//! a 4-byte one, each row's key's index group, and a bloom filter's verdicts.
use super::*;
use rerail_simd::{LaneCount, SupportedLaneCount};
use rerail_blocks::block::{Block, kind};
use rerail_blocks::bloom::BloomW;
use rerail_blocks::rows::RowsW;
use rerail_blocks::relation::{RelW, Relation, RelationW, Spec, freeze};
use std::sync::Mutex;

#[test]
fn the_lane_reads_are_the_compiled_reads() {
    let reads = rerail_clif::jit::Reads::new();
    type Two = extern "C" fn(*const u8, u32, u32, *const u8) -> u64;
    type One = extern "C" fn(*const u8, u32) -> u32;
    type Group = extern "C" fn(*const u8, u32, u64) -> u64;
    type GroupRow = extern "C" fn(*const u8, u32, u32) -> u32;
    type Mix = extern "C" fn(*const u8, u64, u64) -> u64;
    type Hash = extern "C" fn(*const u8, u64) -> u64;
    type May = extern "C" fn(*const u8, u64) -> u32;
    // SAFETY: each read's signature: its descriptor's address, then its parameters.
    let (rel_get_1, rel_dead_1, rel_group_1, group_row_1): (Two, One, Group, GroupRow) = unsafe {
        (
            std::mem::transmute::<*const u8, Two>(reads.function("rel_get")),
            std::mem::transmute::<*const u8, One>(reads.function("rel_dead")),
            std::mem::transmute::<*const u8, Group>(reads.function("rel_group")),
            std::mem::transmute::<*const u8, GroupRow>(reads.function("rel_group_row")),
        )
    };
    let (mix_1, hash_1, may_1): (Mix, Hash, May) = unsafe {
        (
            std::mem::transmute::<*const u8, Mix>(reads.function("rel_key_mix")),
            std::mem::transmute::<*const u8, Hash>(reads.function("bloom_hash")),
            std::mem::transmute::<*const u8, May>(reads.function("bloom_may")),
        )
    };

    let spec = Spec { widths: vec![8, 4], sort: Some(0), indexes: vec![vec![1]], min_log: 4 };
    let lock = Mutex::new(());
    let base_block = Block::anon(kind::FACTS, 16 << 20);
    let base = Relation::create(&base_block, &spec, None);
    let rows: Vec<i64> = (0..5_000i64).flat_map(|i| [(i * 7919) << 33 | i, i % 37]).collect();
    RelW { block: &base_block, rel: base, lock: &lock }.extend(&rows);
    freeze(&base_block, base, &spec, None);
    let top_block = Block::anon(kind::FACTS, 16 << 20);
    let top = Relation::create(&top_block, &spec, Some(base));
    let w = RelW { block: &top_block, rel: top, lock: &lock };
    for id in (0..base.rows.len()).step_by(13) {
        w.kill(id);
    }
    w.extend(&(0..700i64).flat_map(|i| [-i - 1, 40 + i % 5]).collect::<Vec<_>>());
    freeze(&top_block, top, &spec, Some(base));
    // A far base (decision 0353 step 6): a link in its own block, its ids below the base's rows `base`'s in
    // `base_block`, then its own rows where they lie.
    let link_block = Block::anon(kind::FACTS, 16 << 20);
    let linked = Relation::create(&link_block, &spec, None);
    RelW { block: &link_block, rel: linked, lock: &lock }.extend(&(0..900i64).flat_map(|i| [i * 3 + 1, 50 + i % 7]).collect::<Vec<_>>());
    freeze(&link_block, linked, &spec, None);
    let link = Relation::try_link(&link_block, &spec, Some((&base_block, base)), base.rows.len(), linked, linked.rows.len()).expect("a link");
    assert!(link.flags.load(std::sync::atomic::Ordering::Relaxed) & rerail_blocks::relation::FAR_BASE != 0, "a far base");

    let one = Compiled { rel_get: rel_get_1, rel_dead: rel_dead_1, rel_group: rel_group_1, group_row: group_row_1, mix: mix_1 };
    // A frozen relation, and a delta's own rows (`base_rows` on): its keys' groups, its dead rows.
    for rel in [base, top] {
        let d = std::ptr::from_ref(rel).cast::<u8>();
        let (lo, n, own) = (rel.base_rows, rel.base_rows + rel.rows.len(), rel.rows.len());
        relation_lanes::<4>(d, lo, n, own, std::ptr::null(), &one, true);
        relation_lanes::<8>(d, lo, n, own, std::ptr::null(), &one, true);
        relation_lanes::<16>(d, lo, n, own, std::ptr::null(), &one, true);
    }
    // A chain of continuations (`try_continue`: a fork of a fork): every id read down the chain, each lane walking
    // to its own row's relation.
    let c1 = Relation::try_continue(&base_block, &spec, base, 3_000).unwrap();
    RelW { block: &base_block, rel: c1, lock: &lock }.extend(&(0..900i64).flat_map(|i| [i * 3 + 1, i % 11]).collect::<Vec<_>>());
    let c2 = Relation::try_continue(&base_block, &spec, c1, 3_500).unwrap();
    RelW { block: &base_block, rel: c2, lock: &lock }.extend(&(0..1_300i64).flat_map(|i| [-(i << 20), 7 + i % 3]).collect::<Vec<_>>());
    let d = std::ptr::from_ref(c2).cast::<u8>();
    let n = c2.base_rows + c2.rows.len();
    relation_lanes::<4>(d, 0, n, c2.rows.len(), std::ptr::null(), &one, false);
    relation_lanes::<8>(d, 0, n, c2.rows.len(), std::ptr::null(), &one, false);
    // The far link: every id, the base's read in its block through `far`.
    let (d, far) = (std::ptr::from_ref(link).cast::<u8>(), base_block.base_ptr().cast_const());
    let n = link.base_rows + link.rows.len();
    relation_lanes::<4>(d, 0, n, link.rows.len(), far, &one, false);
    relation_lanes::<8>(d, 0, n, link.rows.len(), far, &one, false);

    // Sealed chunks (decision 0622): a frozen relation's full chunks in the frozen encodings, each column shaped for
    // one of them (a constant, sorted runs, a line, a small range, a few large values, groups of mixed widths, and
    // scattered values), every row read at 4, 8 and 16 lanes against the compiled read.
    let sealed_block = Block::anon(kind::FACTS, 64 << 20).with_free_list();
    let wide = Spec { widths: vec![8, 8, 8, 4, 8, 8, 8], sort: None, indexes: vec![], min_log: 6 };
    let sealed = Relation::create(&sealed_block, &wide, None);
    let col = |c: usize, i: i64| match c {
        0 => 7,
        1 => i / 300 * 5,
        2 => i * 3 + (i * 2_654_435_761) % 4,
        3 => (i * 2_654_435_761) % 1000,
        4 => [1i64 << 40, -3, 1 << 50, 99][(i % 4) as usize] + (i / 1000 % 2),
        5 => if i % 2_000 < 1_000 { i % 3 } else { (i * 7919) % 100_000 },
        _ => (i * 2_654_435_761) ^ (i << 40),
    };
    let n = 20_000i64;
    RelW { block: &sealed_block, rel: sealed, lock: &lock }.extend(&(0..n).flat_map(|i| (0..7).map(move |c| col(c, i))).collect::<Vec<_>>());
    freeze(&sealed_block, sealed, &wide, None);
    // SAFETY: the relation is frozen, no writer holds its rows.
    let (raw, packed) = unsafe { sealed.rows.seal(&sealed_block) };
    assert!(packed < raw && (0..6).all(|c| sealed.rows.is_sealed(c)), "sealed: {packed} bytes for {raw}");
    let mut tags = std::collections::BTreeSet::new();
    for c in 0..7 {
        let d = sealed.rows.col(c);
        (0..sealed.rows.nchunks.load(std::sync::atomic::Ordering::Relaxed) as usize).filter_map(|k| d.sealed(k)).for_each(|ic| {
            tags.insert(ic.tag);
        });
    }
    assert!(tags.len() >= 5, "the encodings sealed: {tags:?}");
    let d = std::ptr::from_ref(sealed).cast::<u8>();
    for i in (0..sealed.rows.len()).step_by(97).chain([63, 64, sealed.rows.len() - 1]) {
        for c in 0..7u32 {
            // The host's read of the sealed chunk (its rows as `freeze` ordered them).
            assert_eq!((one.rel_get)(d, i, c, std::ptr::null()) as i64, sealed.rows.get(i, c as usize), "the compiled read of row {i} column {c}");
        }
    }
    relation_lanes::<4>(d, 0, sealed.rows.len(), sealed.rows.len(), std::ptr::null(), &one, false);
    relation_lanes::<8>(d, 0, sealed.rows.len(), sealed.rows.len(), std::ptr::null(), &one, false);
    relation_lanes::<16>(d, 0, sealed.rows.len(), sealed.rows.len(), std::ptr::null(), &one, false);

    // A bloom filter's hashes and verdicts, for keys it holds and keys it does not.
    use rerail_blocks::bloom::{self, Bloom};
    let keys: Vec<u64> = (0..3_000u64).map(|i| i.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (i << 7)).chain([1, 2, 3, u64::MAX]).collect();
    let block = Block::anon(kind::FACTS, 1 << 20);
    // SAFETY: the filter just made in the block.
    let f: &Bloom = unsafe { &*block.ptr::<Bloom>(Bloom::try_create(&block, 64).unwrap()) };
    for &k in keys.iter().step_by(3) {
        f.add_hashed(bloom::hash(k as i64));
    }
    let fd = std::ptr::from_ref(f).cast::<u8>();
    let probes: Vec<u64> = keys.iter().map(|x| x.wrapping_add(17)).collect();
    for ks in [&keys, &probes] {
        bloom_lanes::<4>(fd, ks, hash_1, may_1);
        bloom_lanes::<8>(fd, ks, hash_1, may_1);
    }
}

struct Compiled {
    rel_get: extern "C" fn(*const u8, u32, u32, *const u8) -> u64,
    rel_dead: extern "C" fn(*const u8, u32) -> u32,
    rel_group: extern "C" fn(*const u8, u32, u64) -> u64,
    group_row: extern "C" fn(*const u8, u32, u32) -> u32,
    mix: extern "C" fn(*const u8, u64, u64) -> u64,
}

/// Every id `lo..n` of relation `d` (`own` rows of its own), `N` a step from far apart (a chain's lanes in different
/// relations), each read at `N` lanes against the compiled read on each lane; its keys' groups where it has its
/// index (`group`).
fn relation_lanes<const N: usize>(d: *const u8, lo: u32, n: u32, own: u32, far: *const u8, one: &Compiled, group: bool)
where
    LaneCount<N>: SupportedLaneCount,
{
    let m = n - lo;
    for i in 0..m {
        let r: [u32; N] = core::array::from_fn(|l| lo + (i + (l as u32) * (m / N as u32 + 7)) % m);
        let rv = Simd::from_array(r);
        unsafe {
            for c in 0..2u32 {
                let got = rel_get(d, rv, c, far).to_array();
                for l in 0..N {
                    assert_eq!(got[l], (one.rel_get)(d, r[l], c, far), "rel_get row {} column {c} at {N} lanes", r[l]);
                }
            }
            let o = r.map(|x| x % own);
            let dead = rel_dead(d, Simd::from_array(o)).to_array();
            for l in 0..N {
                assert_eq!(dead[l], (one.rel_dead)(d, o[l]) != 0, "rel_dead row {}", o[l]);
            }
            if !group {
                continue;
            }
            let h = r.map(|x| rerail_blocks::key_hash(&[(one.rel_get)(d, x, 1, far) as i64]));
            let (start, len) = rel_group(d, 0, Simd::from_array(h));
            let (start, len) = (start.to_array(), len.to_array());
            for l in 0..N {
                assert_eq!(((start[l] as u64) << 32) | len[l] as u64, (one.rel_group)(d, 0, h[l]), "rel_group of row {}'s key", r[l]);
            }
            let rows = rel_group_row(d, 0, Simd::from_array(start)).to_array();
            for l in 0..N {
                assert_eq!(rows[l], (one.group_row)(d, 0, start[l]), "rel_group_row {}", start[l]);
            }
            let v = r.map(|x| (one.rel_get)(d, x, 0, far));
            let mixed = key_mix(Simd::from_array(h), Simd::from_array(v)).to_array();
            for l in 0..N {
                assert_eq!(mixed[l], (one.mix)(std::ptr::null(), h[l], v[l]), "key_mix");
            }
        }
    }
}

fn bloom_lanes<const N: usize>(fd: *const u8, keys: &[u64], hash_1: extern "C" fn(*const u8, u64) -> u64, may_1: extern "C" fn(*const u8, u64) -> u32)
where
    LaneCount<N>: SupportedLaneCount,
{
    for k in keys.as_chunks::<N>().0 {
        let (lo, hi) = bloom_hash(Simd::<u64, N>::from_array(*k));
        let h = joined(lo, hi).to_array();
        // SAFETY: the filter.
        let may = unsafe { bloom_may(fd, lo, hi) }.to_array();
        for l in 0..N {
            assert_eq!(h[l], hash_1(std::ptr::null(), k[l]), "bloom_hash of {:#x}", k[l]);
            assert_eq!(may[l], may_1(fd, h[l]) != 0, "bloom_may of {:#x}", k[l]);
        }
    }
}

/// `chunk` is `clif_col_at`'s arithmetic, lane for lane.
#[test]
fn a_rows_chunk_is_col_ats() {
    for shift in [0u32, 1, 4, 6] {
        for i in (0..70_000u32).step_by(7) {
            let k = ((i as u64) >> shift) + 1;
            let s = 63 - k.leading_zeros() as u64;
            let off = i as u64 - (((1u64 << s) - 1) << shift);
            let e = (shift as u64 + s).wrapping_sub(2);
            let seg = (s << 2) + (off >> (e & 63));
            let within = off & ((1u64 << (e & 63)) - 1);
            let (sv, wv) = chunk::<4>(Simd::splat(i), Simd::splat(shift));
            assert_eq!((sv[0] as u64, wv[0] as u64), (seg, within), "row {i} from {shift}");
        }
    }
}

/// The layouts the scalar reads take (`ROWS_*`, `INDEX_MARKS`, `KEY_SEED`, the atoms directory's) are
/// `rerail_blocks`' own.
#[test]
fn the_scalar_reads_layouts_are_the_blocks() {
    use crate::join_program::reads::atoms_at as a;
    use rerail_blocks::atoms::{AtomsArgs, AtomsDirRoot, DirEntry};
    use rerail_blocks::relation::Index;
    use rerail_blocks::rows::Rows;
    use std::mem::{offset_of, size_of};
    assert_eq!((ROWS_LEN, ROWS_RESERVED, ROWS_NEEDED, ROWS_NCOLS), (offset_of!(Rows, len) as u64, offset_of!(Rows, reserved) as u64, offset_of!(Rows, needed) as u64, offset_of!(Rows, ncols) as u64));
    assert_eq!((INDEX_MARKS, REL_INDEXES, INDEX_SIZE), (offset_of!(Index, marks) as u64, offset_of!(Relation, indexes) as u64, size_of::<Index>()));
    assert_eq!(
        (REL_FLAGS, REL_BASE_ROWS, REL_BASE_OFF, REL_JUMP_OFF, REL_JUMP_ROWS, FAR_BASE),
        (offset_of!(Relation, flags) as u64, offset_of!(Relation, base_rows) as u64, offset_of!(Relation, base_off) as u64, offset_of!(Relation, jump_off) as u64, offset_of!(Relation, jump_rows) as u64, rerail_blocks::relation::FAR_BASE)
    );
    assert_eq!(KEY_SEED, rerail_blocks::SEED);
    assert_eq!((a::DIR_N, a::DIR_ENTRIES), (offset_of!(AtomsDirRoot, n), offset_of!(AtomsDirRoot, entries)));
    assert_eq!((a::A_N, a::A_DIR, a::A_ROOT, a::A_IDS, a::A_ARGS), (offset_of!(AtomsArgs, n), offset_of!(AtomsArgs, dir), offset_of!(AtomsArgs, root), offset_of!(AtomsArgs, ids), offset_of!(AtomsArgs, args)));
    assert_eq!(
        (a::E_FIRST, a::E_END, a::E_FROM, a::E_DESC, a::E_ENDS, a::E_STRINGS, a::E_TABLE, a::E_SLOTS, a::E_SIZE),
        (offset_of!(DirEntry, first), offset_of!(DirEntry, end), offset_of!(DirEntry, from), offset_of!(DirEntry, desc), offset_of!(DirEntry, ends), offset_of!(DirEntry, strings), offset_of!(DirEntry, table), offset_of!(DirEntry, slots), size_of::<DirEntry>())
    );
}

/// The scalar reads the join program makes outside its lanes (`one`, `rows_len`, `rows_put`, `rel_group_mark`, and
/// the atoms' `join_program::reads::atoms_len`, `atoms_str`) answer as the compiled reads: every row of a relation with
/// an index and a delta over it, every place of its index's rows and marks, keys in a bloom filter and not; a write
/// of every row and column and some past them into two relations alike, one by each, leaving the same rows and the
/// same overflow count; every id of an atoms directory of two runs with a gap, id 0 and ids past them.
#[test]
fn the_scalar_reads_are_the_compiled_reads() {
    use rerail_blocks::atoms::{AtomsDir, AtomsW};
    use rerail_blocks::bloom::{self, Bloom};
    let reads = rerail_clif::jit::Reads::new();
    let f = |name: &str| reads.function(name);
    // SAFETY (each): the read's signature: its descriptor's address, then its parameters.
    let get = unsafe { std::mem::transmute::<*const u8, extern "C" fn(*const u8, u32, u32, *const u8) -> u64>(f("rel_get")) };
    let dead = unsafe { std::mem::transmute::<*const u8, extern "C" fn(*const u8, u32) -> u32>(f("rel_dead")) };
    let group = unsafe { std::mem::transmute::<*const u8, extern "C" fn(*const u8, u32, u64) -> u64>(f("rel_group")) };
    let row = unsafe { std::mem::transmute::<*const u8, extern "C" fn(*const u8, u32, u32) -> u32>(f("rel_group_row")) };
    let mark = unsafe { std::mem::transmute::<*const u8, extern "C" fn(*const u8, u32, u32) -> u32>(f("rel_group_mark")) };
    let len = unsafe { std::mem::transmute::<*const u8, extern "C" fn(*const u8) -> u32>(f("rows_len")) };
    let put = unsafe { std::mem::transmute::<*const u8, extern "C" fn(*const u8, u32, u32, u64) -> u32>(f("rows_put")) };
    let rows_get = unsafe { std::mem::transmute::<*const u8, extern "C" fn(*const u8, u32, u32) -> u64>(f("rows_get")) };
    let mix = unsafe { std::mem::transmute::<*const u8, extern "C" fn(*const u8, u64, u64) -> u64>(f("rel_key_mix")) };
    let hash = unsafe { std::mem::transmute::<*const u8, extern "C" fn(*const u8, u64) -> u64>(f("bloom_hash")) };
    let may = unsafe { std::mem::transmute::<*const u8, extern "C" fn(*const u8, u64) -> u32>(f("bloom_may")) };
    let atoms_at = unsafe { std::mem::transmute::<*const u8, extern "C" fn(*const u8, u32) -> u64>(f("atoms_at")) };
    let atoms_len = unsafe { std::mem::transmute::<*const u8, extern "C" fn(*const u8, u32) -> u32>(f("atoms_len")) };
    let atoms_find = unsafe { std::mem::transmute::<*const u8, extern "C" fn(*const u8, u64, u32, u32) -> u32>(f("atoms_find")) };

    let spec = Spec { widths: vec![8, 4], sort: Some(0), indexes: vec![vec![1]], min_log: 4 };
    let lock = Mutex::new(());
    let base_block = Block::anon(kind::FACTS, 16 << 20);
    let base = Relation::create(&base_block, &spec, None);
    RelW { block: &base_block, rel: base, lock: &lock }.extend(&(0..3_000i64).flat_map(|i| [(i * 7919) << 33 | i, i % 37]).collect::<Vec<_>>());
    freeze(&base_block, base, &spec, None);
    let top_block = Block::anon(kind::FACTS, 16 << 20);
    let top = Relation::create(&top_block, &spec, Some(base));
    let w = RelW { block: &top_block, rel: top, lock: &lock };
    for id in (0..base.rows.len()).step_by(11) {
        w.kill(id);
    }
    w.extend(&(0..500i64).flat_map(|i| [-i - 1, 40 + i % 5]).collect::<Vec<_>>());
    freeze(&top_block, top, &spec, Some(base));
    let mut tried = 0;
    for rel in [base, top] {
        let d = std::ptr::from_ref(rel).cast::<u8>();
        let rows = std::ptr::from_ref(&rel.rows).cast::<u8>();
        // SAFETY: the relation's descriptor, its rows', in their blocks, held here.
        unsafe {
            assert_eq!(rows_len(rows), len(rows), "rows_len");
            for id in rel.base_rows..rel.base_rows + rel.rows.len() {
                for c in 0..2 {
                    assert_eq!(one::rel_get(d, id, c, std::ptr::null()), get(d, id, c, std::ptr::null()), "rel_get {id} {c}");
                }
                let own = id - rel.base_rows;
                assert_eq!(one::rel_dead(d, own), dead(d, own) != 0, "rel_dead {own}");
                let h = one::key_hash(&[get(d, id, 1, std::ptr::null()) as i64]);
                assert_eq!(h, rerail_blocks::key_hash(&[get(d, id, 1, std::ptr::null()) as i64]), "key_hash");
                assert_eq!(one::key_mix(h, id.into()), mix(std::ptr::null(), h, id.into()), "key_mix");
                let (start, n) = one::rel_group(d, 0, h);
                assert_eq!(u64::from(start) << 32 | u64::from(n), group(d, 0, h), "rel_group of {id}'s key");
                tried += 1;
            }
            let ix = rel.index_at(0);
            for q in 0..ix.rows.len() as u32 {
                assert_eq!(one::rel_group_row(d, 0, q), row(d, 0, q), "rel_group_row {q}");
            }
            for q in 0..ix.marks.len() as u32 {
                assert_eq!(rel_group_mark(d, 0, q), mark(d, 0, q), "rel_group_mark {q}");
            }
        }
    }
    // Writes: two relations alike, one written by each, every row and column and some past them.
    let (ba, bb) = (Block::anon(kind::FACTS, 16 << 20), Block::anon(kind::FACTS, 16 << 20));
    let (ra, rb) = (Relation::create(&ba, &spec, None), Relation::create(&bb, &spec, None));
    for (b, r) in [(&ba, ra), (&bb, rb)] {
        RelW { block: b, rel: r, lock: &lock }.extend(&(0..700i64).flat_map(|i| [i, i]).collect::<Vec<_>>());
    }
    let (pa, pb) = (std::ptr::from_ref(&ra.rows).cast::<u8>(), std::ptr::from_ref(&rb.rows).cast::<u8>());
    let reserved = ra.rows.reserved.load(std::sync::atomic::Ordering::Relaxed);
    for i in 0..reserved + 5 {
        for c in 0..3u32 {
            let v = (u64::from(i) << 40) ^ u64::from(c).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            // SAFETY: the relations' rows, in their blocks, held here.
            unsafe { assert_eq!(rows_put(pa, i, c, v), put(pb, i, c, v), "rows_put {i} {c}") };
        }
    }
    for i in 0..reserved {
        for c in 0..2 {
            assert_eq!(rows_get(pa, i, c), rows_get(pb, i, c), "row {i} {c} as written");
        }
    }
    assert_eq!(ra.rows.needed.load(std::sync::atomic::Ordering::Relaxed), rb.rows.needed.load(std::sync::atomic::Ordering::Relaxed), "the overflow counts");
    // A bloom filter's hashes and verdicts.
    let block = Block::anon(kind::FACTS, 1 << 20);
    // SAFETY: the filter just made in the block.
    let fl: &Bloom = unsafe { &*block.ptr::<Bloom>(Bloom::try_create(&block, 64).unwrap()) };
    let keys: Vec<u64> = (0..2_000u64).map(|i| i.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (i << 7)).collect();
    for &k in keys.iter().step_by(3) {
        fl.add_hashed(bloom::hash(k as i64));
    }
    for &k in &keys {
        let h = one::bloom_hash(k);
        assert_eq!(h, hash(std::ptr::null(), k), "bloom_hash {k}");
        // SAFETY: the filter, held here.
        assert_eq!(unsafe { one::bloom_may(std::ptr::from_ref(fl).cast(), h) }, may(std::ptr::from_ref(fl).cast(), h) != 0, "bloom_may {k}");
    }
    // An atoms directory of two runs, a gap between them.
    let k_hash = |s: &str| s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, c| (h ^ u64::from(c)).wrapping_mul(0x100_0000_01b3));
    let words: Vec<String> = (0..20).map(|k| format!("w{k}{}", "z".repeat(k))).collect();
    let mut a = AtomsW::anon(1, 8, 256);
    for w in &words[..8] {
        a.append(w, k_hash(w)).unwrap();
    }
    let mut b = AtomsW::anon(9, 16, 1024);
    for w in &words[8..] {
        b.append(w, k_hash(w)).unwrap();
    }
    let runs = [(a.run_from(1), a.block().clone()), (b.run_from(12), b.block().clone())];
    let dir = AtomsDir::new(&runs);
    let args = dir.host_args().unwrap();
    let root = args.root();
    for id in 0..=22u32 {
        // SAFETY: a host directory over blocks that live here.
        unsafe {
            assert_eq!(crate::join_program::reads::atoms_len(root, id), atoms_len(root, id), "atoms_len {id}");
            assert_eq!(crate::join_program::reads::atoms_str(root, id) as u64, atoms_at(root, id), "atoms_at {id}");
        }
    }
    // Each word's atoms by its hash (decision 0666's tables), the k-th of them and past them; a hash none has, a
    // length none has.
    let finds = words.iter().map(|w| (k_hash(w), w.len() as u32)).chain([(0x1234_5678_9abc_def0, 3), (k_hash(&words[3]), 99)]);
    for (h, len) in finds {
        for k in 0..3 {
            // SAFETY: as above.
            assert_eq!(unsafe { crate::join_program::reads::atoms_find(root, h, len, k) }, atoms_find(root, h, len, k), "atoms_find {h:#x} {len} {k}");
        }
    }
    assert!(tried > 3_000);
}

/// The store's hash of a text, as the join program computes it to find a made text's atom (`store_hash`, decision
/// 0666), is `rerail_atoms::hash_str`'s: foldhash's quality hasher at its seed, for every length to past its widest
/// loop's (256 bytes) and its branches' bounds.
#[test]
fn the_store_hash_is_the_stores() {
    use std::hash::BuildHasher;
    let state = foldhash::quality::FixedState::with_seed(0x005E_ED71);
    let text: String = (0..700u32).map(|i| char::from(b'!' + (i.wrapping_mul(2_654_435_761) >> 25) as u8 % 90)).collect();
    for len in (0..=300).chain([383, 384, 385, 511, 512, 513, 700]) {
        let s = &text[..len];
        // SAFETY: the text's bytes, held here.
        assert_eq!(unsafe { crate::join_program::store_hash(s.as_ptr(), len as u32) }, state.hash_one(s), "store_hash of {len} bytes");
    }
}
