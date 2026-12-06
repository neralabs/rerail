//! The forest's kernels on the device, launched from their declared rows (decision 0731): each kernel specializes
//! against its function, and one level of training, kernel by kernel, matches the kernels' host forms.

use crate::randomforest_kernels_metal::{declared, kernel};
use crate::randomforest_types::{WIndexed, W};

/// The sizes the kernels' `TUNE` rows divide their threadgroup budget by (`randomforest_kernels_ukl.h`:
/// `maxLocalBuckets` is `localBucketMem / 12`, `wLocalSize` is `localBucketMem / 16`).
#[test]
fn the_tune_rows_sizes_are_the_types() {
    assert_eq!(std::mem::size_of::<W>(), 12);
    assert_eq!(std::mem::size_of::<WIndexed>(), 16);
    let row = |k: &str, r: &str| declared::KERNELS.iter().find(|d| d.name == k).and_then(|d| d.row(r)).unwrap().bounds;
    assert_eq!(row("testFeatureKernel", "maxLocalBuckets"), "localBucketMem / 12");
    assert_eq!(row("updateBucketsKernel", "maxLocalBuckets"), "localBucketMem / 12");
    assert_eq!(row("getPartitionSplitsKernel", "wLocalSize"), "localBucketMem / 16");
}

/// A tree's levels (`randomforest_train.scm`) check against the kernels' declared rows: each call passes every buffer
/// row of its kernel a parameter, of the row's type, and every scalar its launch facts use; a parameter is a buffer or
/// a scalar, and the loop reads scalars only. Its launches stay within the bound its loop gives, seven a level.
#[test]
fn the_training_program_checks_against_the_kernels() {
    let c = crate::randomforest::train_levels().unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(c.sites.len(), 7);
    assert!(!c.device(), "the host decides every launch");
    assert_eq!(c.launches.to_string(), "(* levels 7)");
    let scalars: Vec<&str> = c.program.params.iter().zip(&c.kinds).filter(|(_, k)| **k == rerail_uglycl::Kind::Scalar).map(|(p, _)| p.as_str()).collect();
    assert_eq!(scalars, ["levels", "num-rows", "num-active-features", "num-active-buckets"]);
    assert!(c.kinds.iter().all(|k| *k != rerail_uglycl::Kind::Unused), "every parameter is used");
    struct Count(Vec<String>);
    impl rerail_uglycl::Launcher for Count {
        fn launch(&mut self, l: &rerail_uglycl::Launch) -> Result<(), String> {
            assert_eq!(l.buffers.len(), l.kernel.rows.iter().filter(|r| rerail_uglycl::binds(r.access).is_some()).count(), "{}", l.kernel.name);
            assert!(l.gated.is_none() && l.pre.is_empty() && l.buffers.iter().all(|(_, a)| matches!(a, rerail_uglycl::Arg::Param(_))));
            self.0.push(format!("{} {:?}", l.kernel.name, l.scalars));
            Ok(())
        }
    }
    let mut n = Count(Vec::new());
    let r = rerail_uglycl::run(c, &[("levels", 3), ("num-rows", 10), ("num-active-features", 2), ("num-active-buckets", 8)], &mut n).unwrap();
    assert_eq!((r.launches, r.bound), (7 + 7 + 2, 21));
    assert_eq!(n.0[3..7], [r#"clearBucketsKernel [("numActiveBuckets", 8)]"#, r#"updatePartitionNumbersKernel [("numRows", 10)]"#, r#"updateBucketsKernel [("numRows", 10), ("numActiveFeatures", 2)]"#, r#"fixupBucketsKernel [("numActiveBuckets", 8)]"#]);
    assert_eq!(n.0[14..], [r#"getPartitionSplitsKernel [("numActiveFeatures", 2)]"#, "bestPartitionSplitKernel []"]);
}

/// The full outer forest training program (`train-forest` in `randomforest_train.scm`) checks cleanly against the
/// kernels' declared rows, and every declared buffer struct size matches Rust's `size_of`.
#[test]
fn the_forest_training_program_checks_against_the_kernels() {
    let structs = crate::randomforest::forest_structs();
    let check_size = |name: &str, expected: usize| {
        let s = structs.iter().find(|s| s.name == name).unwrap_or_else(|| panic!("missing struct {name}"));
        assert_eq!(s.size(), Some(expected as u32), "struct {name} size mismatch");
    };
    check_size("W32", std::mem::size_of::<W>());
    check_size("WIndexed", std::mem::size_of::<WIndexed>());
    check_size("PartitionIndex", std::mem::size_of::<PartitionIndex>());
    check_size("PartitionInfo", std::mem::size_of::<PartitionInfo>());
    check_size("RowPartitionInfo", std::mem::size_of::<RowPartitionInfo>());
    check_size("UpdateWorkEntry", std::mem::size_of::<UpdateWorkEntry>());
    check_size("TreeDepthInfo", std::mem::size_of::<TreeDepthInfo>());
    check_size("TreeTrainingInfo", std::mem::size_of::<TreeTrainingInfo>());
    check_size("PartitionSplit", std::mem::size_of::<PartitionSplit>());
    check_size("IndexedPartitionSplit", std::mem::size_of::<IndexedPartitionSplit>());
    check_size("CompactPartitionSplit", std::mem::size_of::<CompactPartitionSplit>());
    check_size("CompactIndexedSplit", std::mem::size_of::<CompactIndexedSplit>());
    check_size("LevelSplitRange", std::mem::size_of::<LevelSplitRange>());
    check_size("SplitChildren", std::mem::size_of::<SplitChildren>());
    check_size("FlatTreeMeta", std::mem::size_of::<FlatTreeMeta>());
    check_size("PredictNode", std::mem::size_of::<crate::randomforest_predict::PredictNode>());
    check_size("ForestCursors", 8);
    let c = crate::randomforest::train_forest_program().unwrap_or_else(|e| panic!("{e}"));
    assert!(c.kinds.iter().all(|k| *k != rerail_uglycl::Kind::Unused), "every parameter of train-forest is used");
    assert!(!c.buffers.is_empty(), "train-forest owns its working buffers");
    assert_eq!(c.words.len(), 2, "train-forest has batch-state and forest-cursors words");
}

/// Every kernel's template is made from its rows, and has a parameter for each buffer and threadgroup row and each
/// field of its `ARGS` structures.
#[test]
fn every_kernel_is_its_declared_rows() {
    use crate::compute_kernel_grid::GridComputeKernelTemplate;
    for k in declared::KERNELS {
        let t = GridComputeKernelTemplate::from_declared(k, declared::STRUCTS).unwrap_or_else(|e| panic!("{e}"));
        for row in k.rows {
            match row.access {
                "ARGS" => {
                    for f in declared::STRUCTS.iter().find(|s| s.name == row.ty).unwrap().fields {
                        assert!(t.params.iter().any(|p| p.name == *f), "{}: no parameter for {}.{f}", k.name, row.name);
                    }
                }
                "ROBUFFER" | "CONSTBUFFER" | "RWBUFFER" | "WOBUFFER" | "RWLOCAL" => {
                    let p = t.params.iter().find(|p| p.name == row.name).unwrap_or_else(|| panic!("{}: no parameter for row {}", k.name, row.name));
                    assert_eq!(p.ty.bound.is_some(), row.bounds.starts_with('['), "{}: {}", k.name, row.name);
                }
                _ => {}
            }
        }
        assert!(t.grid_expression.is_some() && t.block_expression.is_some(), "{}: no GRID rows", k.name);
    }
}

/// Every declared kernel specializes against its function: each reflected argument finds its parameter, its
/// `args` structure's fields, or its threadgroup length.
#[test]
fn grid_kernels_specialize_on_the_device() {
    if crate::gpu::shared::get().is_none() {
        eprintln!("no Metal device: skipped");
        return;
    }
    for name in declared::KERNELS.iter().map(|k| k.name) {
        let k = kernel(name).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(!k.bind_actions.is_empty(), "{name}");
    }
}

use crate::bucket::WritableBucketList;
use crate::compute_kernel_grid::ComputeKernelArgument::{self, Buffer as B, Float, Int};
use crate::device::ComputeQueue;
use crate::memory_region::{MemorySerializer, Pod};
use crate::randomforest_kernels as host;
use crate::randomforest_types::*;

fn buf<T: Pod>(v: &[T]) -> crate::device::Buffer {
    let shared = crate::gpu::shared::get().unwrap();
    let n = std::mem::size_of_val(v).max(16);
    let b = crate::device::alloc_uninitialized_array_sync::<u8>(&shared.device, n);
    unsafe { std::ptr::copy_nonoverlapping(v.as_ptr().cast::<u8>(), b.contents().cast::<u8>(), std::mem::size_of_val(v)) };
    b
}

fn read<T: Pod + Clone>(b: &crate::device::Buffer, n: usize) -> Vec<T> {
    unsafe { std::slice::from_raw_parts(b.contents().cast::<T>(), n).to_vec() }
}

fn run(name: &str, args: &[(&str, ComputeKernelArgument)], grid: &[u32]) {
    let shared = crate::gpu::shared::get().unwrap();
    let k = kernel(name).unwrap_or_else(|e| panic!("{e}"));
    let q = ComputeQueue::new(&shared.queue);
    {
        let mut ctx = q.new_bind_context(k.function);
        k.enqueue(args, grid, &mut ctx).unwrap_or_else(|e| panic!("{e}"));
    }
    q.finish().unwrap_or_else(|e| panic!("{name}: {e}"));
}

/// One level of training on Metal, through the nine grid kernels, checked after each against the kernels' host
/// forms over the same inputs: the decoded rows, the root's buckets, the splits per feature and the best one,
/// the partition numbering, the rows' new partitions (the tree evaluated on the rows) with the work list of
/// the rows that moved, and the children's buckets after the transfer and the fixup.
#[test]
fn one_level_on_the_device_matches_the_host_kernels() {
    one_level_on_the_device(false);
}

/// The same for a regression: soft labels (each row's weights to false and true from its target) and the
/// variance criterion.
#[test]
fn one_regression_level_on_the_device_matches_the_host_kernels() {
    one_level_on_the_device(true);
}

fn one_level_on_the_device(regression: bool) {
    if crate::gpu::shared::get().is_none() {
        eprintln!("no Metal device: skipped");
        return;
    }
    // Mostly feature 0's bucket (r % 8), as the labels are, with noise.
    let target = |r: u32| ((r % 8) * 12 + (r * 37) % 13) as f32 / 100.0;
    let mut s = MemorySerializer;
    let nr = 1000u32;
    let label = |r: u32| r % 8 >= 3 || r.is_multiple_of(13);
    let feature_nb = [8u32, 3, 50];
    let bucket_of = |f: usize, r: u32| match f {
        0 => r % 8,
        1 => r % 3,
        _ => (r * 7) % 50,
    };
    // Weights as an int multiple: the device's decodeWeight takes every weight as one (`|| true` upstream), and
    // its label mask is 32 bits wide, so a 32-bit float weight would lose the label.
    let multiplier = 1.0 / 1024.0;
    let enc = WeightEncoder { weight_format: WeightFormat::WfIntMultiple, weight_bits: 5, weight_multiplier: multiplier, ..Default::default() };
    let mut w = RowWriter::new(&enc, nr as usize, nr as usize, &mut s, true, 1.0);
    for r in 0..nr {
        if regression {
            w.add_row_target(target(r), 1.0 / 1024.0, r).unwrap();
        } else {
            w.add_row_values(label(r), 1.0 / 1024.0, r).unwrap();
        }
    }
    let rows = w.freeze(&mut s);
    let targets: Vec<f32> = rows.targets.as_deref().cloned().unwrap_or_default();
    let nf = feature_nb.len();

    // decodeRows.
    let decoded = host::decode_rows(&rows);
    let d_decoded = buf(&vec![[5f32; 2]; nr as usize]);
    let row_data = buf(rows.row_data.data());
    let weight_data = buf(&[0f32; 4]);
    let d_targets = buf(if targets.is_empty() { &[0f32][..] } else { &targets[..] });
    run("decompressRowsKernel", &[("rowData", B(&row_data)), ("rowDataLength", Int(rows.row_data.length() as i64)), ("weightBits", Int(5)), ("exampleNumBits", Int(0)), ("numRows", Int(nr as i64)), ("weightFormat", Int(WeightFormat::WfIntMultiple as i64)), ("weightMultiplier", Float(multiplier as f64)), ("weightData", B(&weight_data)), ("numTargets", Int(targets.len() as i64)), ("targets", B(&d_targets)), ("decodedRowsOut", B(&d_decoded))], &[nr]);
    assert_eq!(read::<[f32; 2]>(&d_decoded, nr as usize), decoded, "decodeRows");
    if regression {
        assert!(decoded.iter().any(|d| d[0] != 0.0 && d[1] != 0.0), "soft labels");
    }

    let mut all_bucket_data: Vec<u32> = Vec::new();
    let (mut offsets, mut numbers, mut entry_bits) = (vec![0u32], vec![0u32], vec![]);
    for (f, &nb) in feature_nb.iter().enumerate() {
        let mut bl = WritableBucketList::new(nr as usize, nb, &mut s);
        for r in 0..nr {
            bl.write(bucket_of(f, r));
        }
        let frozen = bl.freeze(&mut s);
        entry_bits.push(frozen.entry_bits as u32);
        all_bucket_data.extend_from_slice(frozen.storage.data());
        offsets.push(all_bucket_data.len() as u32);
        numbers.push(numbers.last().unwrap() + nb);
    }
    let total = *numbers.last().unwrap();
    let active: Vec<u32> = (0..nf as u32).collect();
    let ordinal = vec![1u32, crate::randomforest_types::FEATURE_KIND_SUBSETS, 1];
    let max_parts = 8usize;
    let tti = [TreeTrainingInfo { num_rows: nr, max_depth: 4, num_active_features: nf as u16, num_features: nf as u16, max_num_active_partitions: max_parts as u16, num_active_buckets: total, max_num_finished_partitions: u32::MAX, split_criterion: if regression { SplitCriterion::Variance } else { SplitCriterion::Sqrt }.0, ..Default::default() }];
    let mut tdi = [TreeDepthInfo::default()];
    let (d_bucket_data, d_offsets, d_numbers, d_entry_bits, d_active, d_ordinal) = (buf(&all_bucket_data), buf(&offsets), buf(&numbers), buf(&entry_bits), buf(&active), buf(&ordinal));
    let d_tti = buf(&tti);

    // testFeature: the root's buckets.
    let mut buckets = vec![W::default(); max_parts * total as usize];
    for fidx in 0..nf as u32 {
        host::test_feature_kernel_host(fidx, nf as u32, 0..nr, &decoded, nr, &all_bucket_data, &offsets, &numbers, &entry_bits, &active, &mut buckets);
    }
    let d_buckets = buf(&vec![W::default(); max_parts * total as usize]);
    run("testFeatureKernel", &[("decodedRows", B(&d_decoded)), ("numRows", Int(nr as i64)), ("bucketData", B(&d_bucket_data)), ("bucketDataOffsets", B(&d_offsets)), ("bucketNumbers", B(&d_numbers)), ("bucketEntryBits", B(&d_entry_bits)), ("activeFeatureList", B(&d_active)), ("partitionBuckets", B(&d_buckets))], &[nf as u32, nr]);
    assert_eq!(read::<W>(&d_buckets, total as usize), buckets[..total as usize], "testFeature");

    let mut w_all = vec![W::default(); max_parts];
    for &d in &decoded {
        w_all[0].add_weights(d);
    }
    let d_w_all = buf(&w_all);
    let d_tdi = buf(&tdi);

    // getPartitionSplits.
    let mut splits = vec![PartitionSplit::default(); max_parts * nf];
    for fidx in 0..nf as u32 {
        host::get_partition_splits_kernel(fidx, nf as u32, &tti, &numbers, &active, &ordinal, &buckets, &w_all, &mut splits, &tdi);
    }
    let d_splits = buf(&vec![PartitionSplit::default(); max_parts * nf]);
    run("getPartitionSplitsKernel", &[("treeTrainingInfo", B(&d_tti)), ("bucketNumbers", B(&d_numbers)), ("activeFeatureList", B(&d_active)), ("featureIsOrdinal", B(&d_ordinal)), ("buckets", B(&d_buckets)), ("wAll", B(&d_w_all)), ("featurePartitionSplits", B(&d_splits)), ("treeDepthInfo", B(&d_tdi))], &[nf as u32]);
    assert_eq!(read::<PartitionSplit>(&d_splits, nf), splits[..nf], "getPartitionSplits");

    // bestPartitionSplit.
    let mut all_splits = vec![IndexedPartitionSplit::default(); 64];
    host::best_partition_split_kernel(&tti, &tdi, &active, &splits, &[PartitionIndex::root()], &mut all_splits);
    let d_indexes = buf(&vec![PartitionIndex::none(); max_parts]);
    let d_all_splits = buf(&vec![IndexedPartitionSplit::default(); 64]);
    run("bestPartitionSplitKernel", &[("treeTrainingInfo", B(&d_tti)), ("treeDepthInfo", B(&d_tdi)), ("activeFeatureList", B(&d_active)), ("featurePartitionSplits", B(&d_splits)), ("partitionIndexes", B(&d_indexes)), ("allPartitionSplits", B(&d_all_splits))], &[]);
    assert_eq!(read::<IndexedPartitionSplit>(&d_all_splits, 1), all_splits[..1], "bestPartitionSplit");
    assert_eq!(all_splits[0].split.feature, 0);

    // assignPartitionNumbers.
    let mut indexes = vec![PartitionIndex::none(); max_parts];
    let mut info = vec![PartitionInfo::default(); max_parts];
    let mut ssi = vec![0u8; max_parts];
    let mut ssi2p = vec![0u16; 256];
    host::assign_partition_numbers_kernel(&tti, &mut tdi, &all_splits, &mut indexes, &mut info, &mut ssi, &mut ssi2p);
    let (d_info, d_ssi, d_ssi2p) = (buf(&vec![PartitionInfo::default(); max_parts]), buf(&vec![0u8; max_parts]), buf(&vec![0u16; 256]));
    run("assignPartitionNumbersKernel", &[("treeTrainingInfo", B(&d_tti)), ("treeDepthInfo", B(&d_tdi)), ("allPartitionSplits", B(&d_all_splits)), ("partitionIndexes", B(&d_indexes)), ("partitionInfo", B(&d_info)), ("smallSideIndexes", B(&d_ssi)), ("smallSideIndexToPartition", B(&d_ssi2p))], &[]);
    assert_eq!(read::<TreeDepthInfo>(&d_tdi, 1), tdi, "assignPartitionNumbers: treeDepthInfo");
    let nap = tdi[0].num_active_partitions as usize;
    assert_eq!(read::<PartitionIndex>(&d_indexes, nap), indexes[..nap], "partitionIndexes");
    assert_eq!(read::<PartitionInfo>(&d_info, 1), info[..1], "partitionInfo");
    assert_eq!(read::<u8>(&d_ssi, nap), ssi[..nap], "smallSideIndexes");

    // clearBuckets.
    let mut nndi = [0u32];
    host::clear_buckets_kernel(0..total, &tti, &tdi, &mut buckets, &mut w_all, &mut nndi, &ssi);
    let d_nndi = buf(&[7u32]);
    run("clearBucketsKernel", &[("treeTrainingInfo", B(&d_tti)), ("treeDepthInfo", B(&d_tdi)), ("buckets", B(&d_buckets)), ("wAll", B(&d_w_all)), ("numNonZeroDirectionIndices", B(&d_nndi)), ("smallSideIndexes", B(&d_ssi))], &[total]);
    assert_eq!(read::<W>(&d_buckets, nap * total as usize), buckets[..nap * total as usize], "clearBuckets: buckets");
    assert_eq!(read::<W>(&d_w_all, nap), w_all[..nap], "clearBuckets: wAll");
    assert_eq!(read::<u32>(&d_nndi, 1), nndi, "clearBuckets: numNonZeroDirectionIndices");

    // updatePartitionNumbers: the split applied to every row.
    let mut partitions = vec![RowPartitionInfo::default(); nr as usize];
    let mut work = vec![UpdateWorkEntry::default(); nr as usize / 2 + 2];
    host::update_partition_numbers_kernel(0..nr, &tti, &tdi, &mut partitions, &mut [], &mut nndi, &mut work, &ssi, &all_splits, &info, &all_bucket_data, &offsets, &numbers, &entry_bits, &ordinal, &decoded);
    let (d_partitions, d_directions, d_work) = (buf(&vec![RowPartitionInfo::default(); nr as usize]), buf(&vec![0u32; nr.div_ceil(32) as usize]), buf(&vec![UpdateWorkEntry::default(); nr as usize / 2 + 2]));
    run("updatePartitionNumbersKernel", &[("treeTrainingInfo", B(&d_tti)), ("treeDepthInfo", B(&d_tdi)), ("partitions", B(&d_partitions)), ("directions", B(&d_directions)), ("numNonZeroDirectionIndices", B(&d_nndi)), ("nonZeroDirectionIndices", B(&d_work)), ("smallSideIndexes", B(&d_ssi)), ("allPartitionSplits", B(&d_all_splits)), ("partitionInfo", B(&d_info)), ("bucketData", B(&d_bucket_data)), ("bucketDataOffsets", B(&d_offsets)), ("bucketNumbers", B(&d_numbers)), ("bucketEntryBits", B(&d_entry_bits)), ("featureIsOrdinal", B(&d_ordinal)), ("decodedRows", B(&d_decoded))], &[nr]);
    assert_eq!(read::<RowPartitionInfo>(&d_partitions, nr as usize), partitions, "updatePartitionNumbers: partitions");
    assert_eq!(read::<u32>(&d_nndi, 1), nndi, "updatePartitionNumbers: count");
    let n = nndi[0] as usize;
    let key = |e: &UpdateWorkEntry| (e.row, e.partition, e.small_side_index, e.decoded_row.map(f32::to_bits));
    let mut dw: Vec<_> = read::<UpdateWorkEntry>(&d_work, n).iter().map(key).collect();
    let mut hw: Vec<_> = work[..n].iter().map(key).collect();
    dw.sort();
    hw.sort();
    assert_eq!(dw, hw, "updatePartitionNumbers: work (unordered)");

    // updateBuckets and fixupBuckets.
    for fidxp1 in 0..=nf as u32 {
        host::update_buckets_kernel(0..nr, fidxp1, nf as u32 + 1, &tti, &tdi, &partitions, &[], &nndi, &work, &mut buckets, &mut w_all, &ssi, &ssi2p, &decoded, &all_bucket_data, &offsets, &numbers, &entry_bits, &active, &ordinal);
    }
    run("updateBucketsKernel", &[("treeTrainingInfo", B(&d_tti)), ("treeDepthInfo", B(&d_tdi)), ("partitions", B(&d_partitions)), ("directions", B(&d_directions)), ("numNonZeroDirectionIndices", B(&d_nndi)), ("nonZeroDirectionIndices", B(&d_work)), ("buckets", B(&d_buckets)), ("wAll", B(&d_w_all)), ("smallSideIndexes", B(&d_ssi)), ("smallSideIndexToPartition", B(&d_ssi2p)), ("decodedRows", B(&d_decoded)), ("bucketData", B(&d_bucket_data)), ("bucketDataOffsets", B(&d_offsets)), ("bucketNumbers", B(&d_numbers)), ("bucketEntryBits", B(&d_entry_bits)), ("activeFeatureList", B(&d_active)), ("featureIsOrdinal", B(&d_ordinal))], &[nr, nf as u32 + 1]);
    assert_eq!(read::<W>(&d_buckets, nap * total as usize), buckets[..nap * total as usize], "updateBuckets: buckets");
    assert_eq!(read::<W>(&d_w_all, nap), w_all[..nap], "updateBuckets: wAll");
    host::fixup_buckets_kernel(0..total, &tti, &tdi, &mut buckets, &mut w_all, &info, &ssi);
    run("fixupBucketsKernel", &[("treeTrainingInfo", B(&d_tti)), ("treeDepthInfo", B(&d_tdi)), ("buckets", B(&d_buckets)), ("wAll", B(&d_w_all)), ("partitionInfo", B(&d_info)), ("smallSideIndexes", B(&d_ssi))], &[total]);
    assert_eq!(read::<W>(&d_buckets, nap * total as usize), buckets[..nap * total as usize], "fixupBuckets: buckets");
    assert_eq!(read::<W>(&d_w_all, nap), w_all[..nap], "fixupBuckets: wAll");
}
