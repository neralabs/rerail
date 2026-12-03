//! The parts, at their old path: the chain (`rerail-jp-chain`), the site (`rerail-join-site`) and each family's
//! crate (`rerail-jp-scan`, `-emit`, `-keyed`, `-agg`, and the text part `TextLen`'s `rerail-jp-text`).

pub use rerail_join_site::*;
pub use rerail_jp_agg::*;
pub use rerail_jp_chain::{Clock, Done, Join, Rest, STEPS_MOST, Source, Step, Then, drive, run_chain};
pub use rerail_jp_emit::*;
pub use rerail_jp_keyed::*;
pub use rerail_jp_scan::*;
pub use rerail_jp_text::{TextLen, TextLenSetup};
#[cfg(test)]
use crate::chunk::CHUNK;
#[cfg(test)]
use crate::rowprog::{RowProg, Src};
#[cfg(test)]
use rerail_blocks::relation::{Relation, RelationW};


#[cfg(test)]
mod tests {
    use super::*;
    use rerail_blocks::block::{Block, kind};
    use rerail_blocks::relation::{RelW, Spec};
    use std::sync::Mutex;

    /// A class is one loop over its chain's types: no part reaches the next through `dyn` (the wiring of 0a12b985c5),
    /// no chain is wired from its parts' names as it runs, and no class or step keeps itself out of the loop
    /// (`#[inline(never)]`: a step's `run` or a source's `each`, or a class's entry).
    #[test]
    fn classes_are_monomorphized_chains_never_wired() {
        let wired = ["dyn FnMut", "dyn Link", "dyn Head", "dyn Step", "dyn Source", "dyn Next", "run_any"];
        let mut srcs: Vec<(String, String)> = [
            ("classes.rs", include_str!("classes.rs")),
            ("jp_chain", include_str!("../../jp_chain/src/lib.rs")),
            ("join_site", include_str!("../../join_site/src/lib.rs")),
            ("jp_scan", include_str!("../../jp_scan/src/lib.rs")),
            ("jp_emit", include_str!("../../jp_emit/src/lib.rs")),
            ("jp_keyed", include_str!("../../jp_keyed/src/lib.rs")),
            ("jp_agg", include_str!("../../jp_agg/src/lib.rs")),
            ("jp_text", include_str!("../../jp_text/src/lib.rs")),
            ("jp_nodes", include_str!("../../jp_nodes/src/lib.rs")),
        ]
        .into_iter()
        .map(|(n, s)| (n.to_owned(), s.to_owned()))
        .collect();
        // The generated class crates (`jc_*`), read where they lie.
        let jc = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../jc");
        let mut classes = 0;
        for e in std::fs::read_dir(&jc).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().starts_with("jc_")) {
            let src = std::fs::read_to_string(e.path().join("src/lib.rs")).unwrap();
            classes += src.matches("rerail_jp_chain::run_chain!(").count();
            srcs.push((e.file_name().to_string_lossy().into_owned(), src));
        }
        assert_eq!(classes, crate::classes::BUILT.len(), "each class in a class crate");
        for (name, src) in &srcs {
            let code: Vec<&str> = src.lines().filter(|l| !l.trim_start().starts_with("//") && !l.contains("let wired")).collect();
            for w in wired {
                assert_eq!(code.iter().filter(|l| l.contains(w)).count(), 0, "{name} wires a chain at run time: {w}");
            }
            for (i, l) in code.iter().enumerate() {
                if l.contains("#[inline(never)]") {
                    let next = code.get(i + 1).map_or("", |n| n.trim_start());
                    let step = next.starts_with("fn run<N: Rest<S>>") || next.starts_with("fn each<N: Rest<S>>");
                    assert!(!name.starts_with("jc_") && !step, "{name} keeps a class or step out of its loop: {next}");
                }
            }
        }
    }

    /// `Distinct::of` over chunks of keys all distinct, then of few keys each shared by many rows: every row's place
    /// holds its key, while it looks for shared keys and while it skips; after the skip it finds the shared ones again.
    #[test]
    fn distinct_places_hold_each_rows_key_whether_it_looks_or_skips() {
        let mut d = Distinct::default();
        let width = 2;
        let (distinct_chunks, shared) = (10usize, 7i64);
        let mut skipped = 0;
        for chunk in 0..(distinct_chunks + 3 * SKIP as usize) {
            let mut kv = vec![0i64; width * CHUNK];
            for j in 0..CHUNK {
                let k = if chunk < distinct_chunks { (chunk * CHUNK + j) as i64 } else { j as i64 % shared };
                kv[j] = k;
                kv[CHUNK + j] = -k - 1;
            }
            let rows = kv.clone();
            let mut of = [0u16; CHUNK];
            let nd = d.of(&mut kv, width, CHUNK, &mut of);
            for j in 0..CHUNK {
                let p = of[j] as usize;
                assert!(p < nd, "chunk {chunk} row {j}: place {p} of {nd}");
                assert_eq!((kv[p], kv[CHUNK + p]), (rows[j], rows[CHUNK + j]), "chunk {chunk} row {j}'s key at its place");
            }
            if chunk >= distinct_chunks && nd == CHUNK {
                skipped += 1;
            }
            // Past the longest a skip that began among the distinct chunks lasts, the shared keys are found.
            if chunk > distinct_chunks + SKIP as usize {
                assert_eq!(nd, shared as usize, "chunk {chunk}: the shared keys, looked for again");
            }
        }
        assert!(skipped <= SKIP as usize, "at most one skip's chunks taken as they come: {skipped}");
    }

    /// A class's rows, row by row.
    fn rows(out: &Out) -> Vec<i64> {
        let cols = out.cols();
        (0..out.len()).flat_map(|r| cols.iter().map(move |c| c[r])).collect()
    }

    /// A relation of `n` rows of 3 columns, `(i, i % 7, i % 5)`.
    fn rel(block: &Block, n: i64) -> &Relation {
        let spec = Spec { widths: vec![8; 3], sort: None, indexes: Vec::new(), min_log: 4 };
        let rel = Relation::create(block, &spec, None);
        let lock = Mutex::new(());
        let flat: Vec<i64> = (0..n).flat_map(|i| [i, i % 7, i % 5]).collect();
        RelW { block, rel, lock: &lock }.extend(&flat);
        rel
    }

    /// `Scan`, `Filter` and `Emit` over more than a chunk: the rows a filter keeps, as the rows themselves say.
    #[test]
    fn a_scan_and_its_tests_emit_the_rows_that_pass() {
        let block = Block::anon(kind::FACTS, 16 << 20);
        let n = 5_000;
        let r = rel(&block, n);
        let out = Out::new(2, 16);
        let scan = ScanSetup::binding(r, &[(0, 0), (1, 1), (2, 2)]);
        // Slot 1 equal to 3, and slot 2 less than slot 1: two compares and their and.
        let read = |src| crate::rowprog::Read { src, doc: false };
        let prog = RowProg {
            cols: vec![read(Src::Slot(1)), read(Src::Slot(2))],
            pars: vec![read(Src::Const(3))],
            ops: vec![[0, 0, 0x8000_0000, 64 << 8], [0, 1, 0, 2 | 64 << 8], [3, 0, 1, 0]],
            last: Some(2),
            passed: vec![Some(0), Some(2)],
            ..RowProg::default()
        };
        let filter = FilterSetup::new(prog);
        let emit = EmitSetup { slots: vec![0, 2], out: &out };
        Join::<(Scan, Filter, Emit)>::run::<3>(&scan, &filter, &emit);
        drop(emit);
        let out = rows(&out);
        let want: Vec<i64> = (0..n).filter(|i| i % 7 == 3 && i % 5 < i % 7).flat_map(|i| [i, i % 5]).collect();
        assert_eq!((out.len(), out[..8.min(out.len())].to_vec()), (want.len(), want[..8].to_vec()));
        assert!(out == want);
        let eq = (0..n).filter(|i| i % 7 == 3).count() as u64;
        assert_eq!(*filter.passed.borrow(), vec![n as u64, eq, want.len() as u64 / 2]);
    }

    /// `Scan`, `Split` and `Emit` over more than a chunk: each row's splits a row each (none, one or two a row here),
    /// its slots carried and its parts bound, in its rows' order, the last chunk's given at the end.
    #[test]
    fn a_split_gives_each_split_a_row() {
        let block = Block::anon(kind::FACTS, 16 << 20);
        let n = 5_000;
        let r = rel(&block, n);
        let out = Out::new(3, 16);
        let scan = ScanSetup::binding(r, &[(0, 0), (1, 1), (2, 2)]);
        // Row `i`'s splits: `i % 3` of them, the `k`th `(k, 10 i + k)`, its second part tested nowhere.
        let call = Box::new(|v: &[i64; 3], out: &mut Vec<[i64; 2]>| out.extend((0..v[0] % 3).map(|k| [k, 10 * v[0] + k])));
        let split = crate::text::SplitSetup::<4>::new([Val::Slot(0), Val::Slot(1), Val::Const(0)], vec![(0, 3), (1, 1)], vec![0, 2], call);
        let emit = EmitSetup { slots: vec![0, 1, 3], out: &out };
        Join::<(Scan, crate::text::Split, Emit)>::run::<4>(&scan, &split, &emit);
        drop(emit);
        let want: Vec<i64> = (0..n).flat_map(|i| (0..i % 3).flat_map(move |k| [i, 10 * i + k, k])).collect();
        assert_eq!(rows(&out), want);
    }

    /// A relation of `rows`, its hashed index on its column 0 built (`node_keyed`'s tests').
    fn indexed<'b>(block: &'b Block, rows: &[[i64; 2]]) -> &'b Relation {
        let spec = Spec { widths: vec![8; 2], sort: None, indexes: Vec::new(), min_log: 4 };
        let rel = Relation::create(block, &spec, None);
        let lock = Mutex::new(());
        RelW { block, rel, lock: &lock }.extend(&rows.iter().flatten().copied().collect::<Vec<_>>());
        let n = rel.rows.len();
        // SAFETY: one thread; the rows are written.
        let room = unsafe { rel.try_reserve_index(block, &[0], n) }.expect("room");
        unsafe {
            rel.build_index(&room);
            rel.index_built(&room);
        }
        rel
    }

    /// A probe's matches, a row each in its bucket's order (the relation's ids'), past chunks' ends; an anti-join's
    /// rows those with none.
    #[test]
    fn a_probe_fans_out_and_an_anti_join_keeps_the_rows_with_no_match() {
        let block = Block::anon(kind::FACTS, 16 << 20);
        let n = 5_000;
        let a = rel(&block, n);
        let bb = Block::anon(kind::FACTS, 16 << 20);
        let b = indexed(&bb, &(0..300).map(|j| [j % 50, j]).collect::<Vec<_>>());
        let cb = Block::anon(kind::FACTS, 16 << 20);
        let c = indexed(&cb, &[[7, 0], [100, 0], [205, 1]]);
        let out = Out::new(2, 16);
        let scan = ScanSetup::binding(a, &[(0, 0), (1, 1), (2, 2)]);
        let probe = ProbeSetup::<4>::binding(b, 0, vec![(Val::Slot(1), 0)], &[(1, 3)]);
        let anti = ProbeSetup::<4>::binding(c, 0, vec![(Val::Slot(3), 0)], &[]);
        let emit = EmitSetup { slots: vec![0, 3], out: &out };
        Join::<(Scan, Probe, Anti, Emit)>::run::<4>(&scan, &probe, &anti, &emit);
        drop(emit);
        let out = rows(&out);
        let bs: Vec<(i64, i64)> = (0..b.rows.len()).map(|r| (b.get(r, 0), b.get(r, 1))).collect();
        let want: Vec<i64> = (0..n)
            .flat_map(|i| bs.iter().filter(move |&&(k, _)| k == i % 7).map(move |&(_, v)| (i, v)))
            .filter(|&(_, v)| ![7, 100, 205].contains(&v))
            .flat_map(|(i, v)| [i, v])
            .collect();
        assert!(want.len() > 2 * CHUNK, "matches past a chunk");
        assert_eq!((out.len(), out[..8.min(out.len())].to_vec()), (want.len(), want[..8].to_vec()));
        assert!(out == want);
    }

    /// `Scan, Agg` over more than a chunk, each key held by many rows (`rel`'s `i % 7`) and key 0 by no match: each
    /// fold (a count, a sum, the least, the most) bound, and a count tested, as each row's own group gives it; each
    /// chunk's distinct keys looked up once (`Agg::by_key`), not a row at a time, and every row's matches counted.
    #[test]
    fn an_aggregate_folds_each_distinct_key_once_and_gives_each_row_its_keys_fold() {
        let block = Block::anon(kind::FACTS, 16 << 20);
        let n = 5_000;
        let a = rel(&block, n);
        // Key k holds k rows, `(k, 10 k + r)`: key 0 none.
        let group: Vec<[i64; 2]> = (0..7).flat_map(|k| (0..k).map(move |r| [k, 10 * k + r])).collect();
        let bb = Block::anon(kind::FACTS, 16 << 20);
        let b = indexed(&bb, &group);
        let fold = |kind: u32, k: i64| -> Option<i64> {
            let vs: Vec<i64> = group.iter().filter(|g| g[0] == k).map(|g| g[1]).collect();
            match kind {
                0 => Some(vs.len() as i64),
                1 => Some(vs.iter().sum()),
                2 => vs.iter().copied().min(),
                _ => vs.iter().copied().max(),
            }
        };
        for (kind, bind) in [(0, true), (1, true), (2, true), (3, true), (0, false)] {
            let out = Out::new(2, 16);
            let scan = ScanSetup::binding(a, &[(0, 0), (1, 1), (2, 2)]);
            // Bound into slot 3; tested against slot 2 (`i % 5`).
            let slot = if bind { 3 } else { 2 };
            let probe = ProbeSetup::<4>::new(b, 0, vec![(Val::Slot(1), 0)], vec![1], RowProg::default());
            probe.lookups.counting();
            let agg = AggSetup { probe, kind, col: (kind != 0).then_some(1), bind, slot, over: Default::default(), bound: None, folds: Default::default() };
            let emit = EmitSetup { slots: vec![0, slot], out: &out };
            Join::<(Scan, Agg, Emit)>::run::<4>(&scan, &agg, &emit);
            drop(emit);
            let want: Vec<i64> = (0..n)
                .filter_map(|i| {
                    let v = fold(kind, i % 7)?;
                    (bind || v == i % 5).then_some([i, v])
                })
                .flatten()
                .collect();
            assert!(rows(&out) == want, "fold {kind}, bind {bind}: {} values against {}", rows(&out).len(), want.len());
            let chunks = (n as usize).div_ceil(CHUNK) as u64;
            assert_eq!(agg.probe.lookups.asks.get(), 7 * chunks, "fold {kind}: a chunk's seven keys looked up once each");
            let matches: u64 = (0..n).map(|i| (i % 7) as u64).sum();
            assert_eq!(agg.probe.lookups.found.get(), matches, "fold {kind}: every row's matches counted");
        }
    }

    /// A document read (`Read::doc`) reads the site's documents (`Docs`), in a map and in a filter: a node cell's
    /// document is its page's, which its value's top half is not (decision 0724 §9). Read as the top half, every cell
    /// of a based chunk was document 0, and `docof($f) < $d` kept rows the walk dropped.
    #[test]
    fn a_document_read_reads_the_sites_documents() {
        use crate::rowprog::{Docs, Read, RowProg, Src};
        let block = Block::anon(kind::FACTS, 16 << 20);
        let n = 1_000;
        let a = rel(&block, n);
        // A page of 100 cells a document, as a chunk's cells number them.
        let docs = Some(Docs(std::sync::Arc::new(|v: i64| v / 100)));
        let doc_of = |k| Read { src: Src::Slot(k), doc: true };
        let out = Out::new(2, 16);
        let scan = ScanSetup::binding(a, &[(0, 0), (1, 1), (2, 2)]);
        let map = MapSetup { binds: vec![(doc_of(0), 3)], docs: docs.clone() };
        // The document of slot 0 below 3.
        let filter = FilterSetup::new(RowProg {
            cols: vec![doc_of(0)],
            pars: vec![Read { src: Src::Const(3), doc: false }],
            ops: vec![[0, 0, 0x8000_0000, (64 << 8) | 2]],
            last: Some(0),
            docs,
            ..RowProg::default()
        });
        let emit = EmitSetup { slots: vec![0, 3], out: &out };
        Join::<(Scan, Map, Filter, Emit)>::run::<4>(&scan, &map, &filter, &emit);
        drop(emit);
        let want: Vec<i64> = (0..300).flat_map(|i| [i, i / 100]).collect();
        assert_eq!(rows(&out), want);
    }

    /// A stage's row program as the program's stages run it: a filter's compare of a slot with a constant, a probe's
    /// compare of its row's column with one, its checked arithmetic bound, its passed counts, and a semi-join's rows
    /// those with a match.
    #[test]
    fn a_row_program_filters_binds_and_counts_as_the_stages_do() {
        use crate::rowprog::{Bind, Read, RowProg, Src};
        let rd = |src| Read { src, doc: false };
        let block = Block::anon(kind::FACTS, 16 << 20);
        let n = 5_000;
        let a = rel(&block, n);
        let bb = Block::anon(kind::FACTS, 16 << 20);
        let b = indexed(&bb, &(0..300).map(|j| [j % 50, j]).collect::<Vec<_>>());
        let cb = Block::anon(kind::FACTS, 16 << 20);
        let hits: Vec<i64> = (0..400).map(|x| x * 13).collect();
        let c = indexed(&cb, &hits.iter().map(|&h| [h, 0]).collect::<Vec<_>>());
        let out = Out::new(2, 16);
        let scan = ScanSetup::binding(a, &[(0, 0), (1, 1), (2, 2)]);
        // Slot 2 (`i % 5`) not 0.
        let filter = FilterSetup::new(RowProg {
            cols: vec![rd(Src::Slot(2))],
            pars: vec![rd(Src::Const(0))],
            ops: vec![[0, 0, 0x8000_0000, (64 << 8) | 1]],
            last: Some(0),
            ..RowProg::default()
        });
        // Its row's column 1 below 150; slot 3 its column 1 plus slot 0.
        let probe = ProbeSetup::<4>::new(
            b,
            0,
            vec![(Val::Slot(1), 0)],
            vec![1],
            RowProg {
                cols: vec![rd(Src::Col(1)), rd(Src::Slot(0))],
                pars: vec![rd(Src::Const(150))],
                ops: vec![[0, 0, 0x8000_0000, (64 << 8) | 2]],
                arith: vec![[0, 0, 1, 0]],
                binds: vec![(Bind::Arith(0), 3)],
                last: Some(0),
                passed: vec![None, Some(0)],
                ..RowProg::default()
            },
        );
        let semi = ProbeSetup::<4>::binding(c, 0, vec![(Val::Slot(3), 0)], &[]);
        let emit = EmitSetup { slots: vec![0, 3], out: &out };
        Join::<(Scan, Filter, Probe, Semi, Emit)>::run::<4>(&scan, &filter, &probe, &semi, &emit);
        drop(emit);
        let out = rows(&out);
        let bs: Vec<(i64, i64)> = (0..b.rows.len()).map(|r| (b.get(r, 0), b.get(r, 1))).collect();
        let matched: Vec<(i64, i64)> = (0..n).filter(|i| i % 5 != 0).flat_map(|i| bs.iter().filter(move |&&(k, _)| k == i % 7).map(move |&(_, v)| (i, v))).collect();
        let kept: Vec<(i64, i64)> = matched.iter().copied().filter(|&(_, v)| v < 150).collect();
        let want: Vec<i64> = kept.iter().map(|&(i, v)| (i, v + i)).filter(|(_, x)| hits.contains(x)).flat_map(|(i, x)| [i, x]).collect();
        assert!(!want.is_empty());
        assert!(out == want, "{} rows, want {}", out.len() / 2, want.len() / 2);
        assert_eq!(*probe.passed.borrow(), vec![matched.len() as u64, matched.len() as u64, kept.len() as u64]);
        // A filter's matches: every row it took.
        assert_eq!(filter.passed.borrow()[0], n as u64);
    }
}

